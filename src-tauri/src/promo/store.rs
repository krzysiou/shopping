use std::collections::{HashMap, HashSet};

use anyhow::Result;
use mysql::{prelude::Queryable, Params, Row, TxOpts, Value};
use serde::{Deserialize, Serialize};

use crate::{
    promo::{
        category,
        ocr::{self, Line},
        offers::Offer,
        text::fold,
    },
    storage::db::{today, Db},
};

pub struct NewLeaflet {
    pub uuid: String,
    pub title: String,
    pub url: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub position: i32,
}

pub struct NewOffer {
    pub offer: Offer,
    /// The file name of the product picture.
    pub picture: String,
    /// When this offer runs, which can be less than its whole page.
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
}

pub struct NewPage {
    pub page: u32,
    pub image_url: String,
    pub reading: StoredPage,
    pub offers: Vec<NewOffer>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Leaflet {
    pub uuid: String,
    pub title: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub upcoming: bool,
    pub expired: bool,
    pub cover_url: String,
    pub page_count: u64,
    pub offer_count: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeafletPage {
    pub page: u32,
    pub image_url: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub offers: Vec<LeafletOffer>,
}

/// An offer read from a leaflet page.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct LeafletOffer {
    pub id: u64,
    pub leaflet_uuid: String,
    pub leaflet_title: String,
    pub page: u32,
    /// The file name of the product picture.
    pub picture: String,
    /// Where on the page the offer is: left, top, width and height.
    pub area: [f64; 4],
    pub title: String,
    pub category: String,
    pub price_cents: Option<i64>,
    pub regular_cents: Option<i64>,
    pub label: String,
    pub unit_price: String,
    pub card: bool,
    pub verified: bool,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub upcoming: bool,
}

#[derive(Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct OfferFilter {
    pub search: String,
    pub leaflet_uuid: String,
    pub category: String,
    pub limit: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCount {
    pub key: String,
    pub count: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferPage {
    pub items: Vec<LeafletOffer>,
    pub total: u64,
    /// How many offers each category has, ignoring the category filter.
    pub categories: Vec<CategoryCount>,
}

const OFFER_FROM: &str = "FROM leaflet_offers o
    JOIN leaflet_pages g ON g.leaflet_uuid = o.leaflet_uuid AND g.page = o.page
    JOIN leaflets l ON l.uuid = o.leaflet_uuid";

/// An offer's own dates; offers stored before they were read have its page's.
const FROM_DAY: &str = "COALESCE(o.valid_from, g.valid_from)";
const TO_DAY: &str = "COALESCE(o.valid_to, g.valid_to)";

fn area(stored: &str) -> [f64; 4] {
    let mut parts = stored.split(',').map(|part| part.parse().unwrap_or(0.0));
    std::array::from_fn(|_| parts.next().unwrap_or(0.0))
}

fn read_offers(db: &Db, condition: &str, params: Vec<Value>, limit: u32) -> Result<Vec<LeafletOffer>> {
    let today = today();
    let query = format!(
        "SELECT o.id, o.leaflet_uuid, l.title, o.page, p.picture, p.area, o.title, o.price_cents, o.regular_cents,
                o.label, o.unit_price, o.card, o.verified, {FROM_DAY}, {TO_DAY}
         {OFFER_FROM} LEFT JOIN offer_pictures p ON p.offer_id = o.id WHERE {condition}
         ORDER BY {FROM_DAY} > ?, l.position, o.page, o.id LIMIT {limit}"
    );
    let mut query_params = params;
    query_params.push(Value::from(today.as_str()));
    let rows: Vec<Row> = db.conn()?.exec(query, Params::Positional(query_params))?;

    Ok(rows
        .into_iter()
        .map(|mut row| {
            let title: String = row.take(6).unwrap_or_default();
            let valid_from: Option<String> = row.take(13).unwrap_or_default();
            let picture: Option<String> = row.take(4).unwrap_or_default();
            let place: Option<String> = row.take(5).unwrap_or_default();
            LeafletOffer {
                id: row.take(0).unwrap_or_default(),
                leaflet_uuid: row.take(1).unwrap_or_default(),
                leaflet_title: row.take(2).unwrap_or_default(),
                page: row.take(3).unwrap_or_default(),
                picture: picture.unwrap_or_default(),
                area: area(place.as_deref().unwrap_or_default()),
                category: category::of(&title).to_string(),
                title,
                price_cents: row.take(7).unwrap_or_default(),
                regular_cents: row.take(8).unwrap_or_default(),
                label: row.take(9).unwrap_or_default(),
                unit_price: row.take(10).unwrap_or_default(),
                card: row.take(11).unwrap_or_default(),
                verified: row.take(12).unwrap_or_default(),
                upcoming: valid_from.as_deref().is_some_and(|from| from > today.as_str()),
                valid_to: row.take(14).unwrap_or_default(),
                valid_from,
            }
        })
        .collect())
}

/// Whether two readings are the same deal. A deal is often printed twice, for
/// example on the cover and again on an inside page, or in two leaflets.
fn same_deal(a: &LeafletOffer, b: &LeafletOffer) -> bool {
    let name = |offer: &LeafletOffer| fold(&offer.title).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    // "Drugi taniej" is a "Drugi …" badge whose amount could not be read.
    let covers = |vague: &str, exact: &str| vague == "Drugi taniej" && exact.starts_with("Drugi ");
    let label = a.label == b.label || covers(&a.label, &b.label) || covers(&b.label, &a.label);
    let price = a.price_cents.zip(b.price_cents).is_none_or(|(a, b)| a == b);
    let starts_in_time =
        |from: &Option<String>, to: &Option<String>| from.as_ref().zip(to.as_ref()).is_none_or(|(from, to)| from <= to);
    label
        && price
        && a.card == b.card
        && starts_in_time(&a.valid_from, &b.valid_to)
        && starts_in_time(&b.valid_from, &a.valid_to)
        && name(a) == name(b)
}

/// How much a reading tells. Between equals the one ending sooner wins: a page
/// without printed dates is given its leaflet's, which can run longer.
fn detail(offer: &LeafletOffer) -> (bool, bool, bool, bool, std::cmp::Reverse<String>) {
    (
        offer.price_cents.is_some(),
        offer.regular_cents.is_some(),
        offer.label != "Drugi taniej",
        !offer.picture.is_empty(),
        std::cmp::Reverse(offer.valid_to.clone().unwrap_or_else(|| "9999".into())),
    )
}

/// Each deal once, in the place where it first appears.
pub fn distinct(offers: Vec<LeafletOffer>) -> Vec<LeafletOffer> {
    let mut kept: Vec<LeafletOffer> = Vec::new();
    for offer in offers {
        match kept.iter_mut().find(|known| same_deal(known, &offer)) {
            Some(known) => {
                if detail(&offer) > detail(known) {
                    *known = offer;
                }
            }
            None => kept.push(offer),
        }
    }
    kept
}

/// Every running and upcoming offer once, running ones first.
pub fn current_offers(db: &Db, clauses: &[String], params: Vec<Value>) -> Result<Vec<LeafletOffer>> {
    let mut all = vec![format!("({TO_DAY} IS NULL OR {TO_DAY} >= ?)")];
    all.extend_from_slice(clauses);
    let mut values = vec![Value::from(today())];
    values.extend(params);
    Ok(distinct(read_offers(db, &all.join(" AND "), values, 10_000)?))
}

pub fn search_offers(db: &Db, filter: &OfferFilter) -> Result<OfferPage> {
    let mut clauses = Vec::new();
    let mut params = Vec::new();
    for word in fold(&filter.search).split_whitespace().take(8) {
        clauses.push("o.search_text LIKE ?".into());
        let escaped = word.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        params.push(Value::from(format!("%{escaped}%")));
    }
    if !filter.leaflet_uuid.is_empty() {
        clauses.push("o.leaflet_uuid = ?".into());
        params.push(Value::from(filter.leaflet_uuid.as_str()));
    }
    // Duplicates are dropped before counting and cutting to the limit.
    let mut items = current_offers(db, &clauses, params)?;
    let categories = category::CATEGORIES
        .iter()
        .map(|key| CategoryCount {
            key: key.to_string(),
            count: items.iter().filter(|offer| offer.category == *key).count() as u64,
        })
        .filter(|entry| entry.count > 0)
        .collect();
    if !filter.category.is_empty() {
        items.retain(|offer| offer.category == filter.category);
    }
    let total = items.len() as u64;
    items.truncate(filter.limit.clamp(1, 600) as usize);
    Ok(OfferPage { items, total, categories })
}

pub fn offer(db: &Db, id: u64) -> Result<Option<LeafletOffer>> {
    Ok(read_offers(db, "o.id = ?", vec![Value::from(id)], 1)?.pop())
}

/// What was read from one page and the version of recognition that read it.
#[derive(Serialize, Deserialize)]
struct Reading {
    version: u32,
    lines: Vec<Line>,
    #[serde(default)]
    photos: Vec<[f64; 4]>,
}

/// A page read earlier. `current` says it needs no second reading.
#[derive(Clone, Default)]
pub struct StoredPage {
    pub lines: Vec<Line>,
    /// Boxes around the things standing out on the page.
    pub photos: Vec<[f64; 4]>,
    pub current: bool,
}

fn stored_page(json: &str) -> Option<StoredPage> {
    if let Ok(reading) = serde_json::from_str::<Reading>(json) {
        let current = reading.version == ocr::VERSION;
        return Some(StoredPage { current, lines: reading.lines, photos: reading.photos });
    }
    // The first version stored the lines alone.
    Some(StoredPage { lines: serde_json::from_str(json).ok()?, ..StoredPage::default() })
}

/// Pages read earlier, by image address.
pub fn read_pages(db: &Db) -> Result<HashMap<String, StoredPage>> {
    let rows: Vec<(String, String)> = db.conn()?.query("SELECT image_url, ocr FROM leaflet_pages")?;
    Ok(rows.into_iter().filter_map(|(url, json)| Some((url, stored_page(&json)?))).collect())
}

pub fn save_leaflet(db: &Db, leaflet: &NewLeaflet, pages: &[NewPage]) -> Result<()> {
    let mut conn = db.conn()?;
    let mut tx = conn.start_transaction(TxOpts::default())?;
    // Deleting the leaflet removes its pages and offers with it.
    tx.exec_drop("DELETE FROM leaflets WHERE uuid = ?", (&leaflet.uuid,))?;
    tx.exec_drop(
        "INSERT INTO leaflets (uuid, title, url, valid_from, valid_to, position) VALUES (?, ?, ?, ?, ?, ?)",
        (&leaflet.uuid, &leaflet.title, &leaflet.url, &leaflet.valid_from, &leaflet.valid_to, leaflet.position),
    )?;
    for page in pages {
        tx.exec_drop(
            "INSERT INTO leaflet_pages (leaflet_uuid, page, image_url, ocr, valid_from, valid_to)
             VALUES (?, ?, ?, ?, ?, ?)",
            (
                &leaflet.uuid,
                page.page,
                &page.image_url,
                serde_json::to_string(&Reading {
                    version: if page.reading.current { ocr::VERSION } else { 0 },
                    lines: page.reading.lines.clone(),
                    photos: page.reading.photos.clone(),
                })?,
                &page.valid_from,
                &page.valid_to,
            ),
        )?;
        for NewOffer { offer, picture, valid_from, valid_to } in &page.offers {
            let title: String = offer.title.chars().take(200).collect();
            let search: String = fold(&title).chars().take(400).collect();
            tx.exec_drop(
                "INSERT INTO leaflet_offers (leaflet_uuid, page, title, search_text, price_cents, regular_cents,
                    label, unit_price, card, verified, valid_from, valid_to)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                Params::Positional(vec![
                    Value::from(leaflet.uuid.as_str()),
                    Value::from(page.page),
                    Value::from(title),
                    Value::from(search),
                    Value::from(offer.price_cents),
                    Value::from(offer.regular_cents),
                    Value::from(offer.label.as_str()),
                    Value::from(offer.unit_price.chars().take(60).collect::<String>()),
                    Value::from(offer.card),
                    Value::from(offer.verified),
                    Value::from(valid_from.as_deref()),
                    Value::from(valid_to.as_deref()),
                ]),
            )?;
            let id = tx.last_insert_id();
            let place = offer.area.map(|value| format!("{value:.3}")).join(",");
            tx.exec_drop(
                "INSERT INTO offer_pictures (offer_id, picture, area) VALUES (?, ?, ?)",
                (id, picture, place),
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Forgets leaflets the shop no longer shows.
pub fn keep_only(db: &Db, uuids: &[String]) -> Result<()> {
    if uuids.is_empty() {
        return Ok(());
    }
    db.conn()?.exec_drop(
        format!("DELETE FROM leaflets WHERE uuid NOT IN ({})", vec!["?"; uuids.len()].join(", ")),
        Params::Positional(uuids.iter().map(|uuid| Value::from(uuid.as_str())).collect()),
    )?;
    Ok(())
}

pub fn list(db: &Db) -> Result<Vec<Leaflet>> {
    let today = today();
    type Row = (String, String, Option<String>, Option<String>, Option<String>, u64, u64);
    let rows: Vec<Row> = db.conn()?.query(
        "SELECT l.uuid, l.title, l.valid_from, l.valid_to,
                (SELECT image_url FROM leaflet_pages g WHERE g.leaflet_uuid = l.uuid ORDER BY page LIMIT 1),
                (SELECT COUNT(*) FROM leaflet_pages g WHERE g.leaflet_uuid = l.uuid),
                (SELECT COUNT(*) FROM leaflet_offers o WHERE o.leaflet_uuid = l.uuid)
         FROM leaflets l ORDER BY l.position",
    )?;
    let mut leaflets: Vec<Leaflet> = rows
        .into_iter()
        .map(|(uuid, title, valid_from, valid_to, cover, page_count, offer_count)| Leaflet {
            upcoming: valid_from.as_deref().is_some_and(|from| from > today.as_str()),
            expired: valid_to.as_deref().is_some_and(|to| to < today.as_str()),
            cover_url: cover.unwrap_or_default(),
            uuid,
            title,
            valid_from,
            valid_to,
            page_count,
            offer_count,
        })
        .collect();
    leaflets.sort_by_key(|leaflet| leaflet.expired);
    Ok(leaflets)
}

pub fn pages(db: &Db, uuid: &str) -> Result<Vec<LeafletPage>> {
    let rows: Vec<(u32, String, Option<String>, Option<String>)> = db.conn()?.exec(
        "SELECT page, image_url, valid_from, valid_to FROM leaflet_pages WHERE leaflet_uuid = ? ORDER BY page",
        (uuid,),
    )?;
    let offers = read_offers(db, "o.leaflet_uuid = ?", vec![Value::from(uuid)], 600)?;

    Ok(rows
        .into_iter()
        .map(|(page, image_url, valid_from, valid_to)| LeafletPage {
            offers: distinct(offers.iter().filter(|offer| offer.page == page).cloned().collect()),
            page,
            image_url,
            valid_from,
            valid_to,
        })
        .collect())
}

/// The picture files the stored offers use.
pub fn pictures(db: &Db) -> Result<HashSet<String>> {
    Ok(db.conn()?.query::<String, _>("SELECT picture FROM offer_pictures")?.into_iter().collect())
}

/// The web address of a stored leaflet.
pub fn url(db: &Db, uuid: &str) -> Result<Option<String>> {
    Ok(db.conn()?.exec_first("SELECT url FROM leaflets WHERE uuid = ?", (uuid,))?)
}
