use anyhow::{bail, Result};
use mysql::{prelude::Queryable, Row, TxOpts};
use serde::{Deserialize, Serialize};

use crate::{
    promo::{
        category,
        store::{self as promo, LeafletOffer},
        text::fold,
    },
    storage::db::{now, today, Db},
};

const MAX_QUANTITY: i64 = 999;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSummary {
    pub id: i64,
    pub name: String,
    pub updated_at: String,
    pub item_count: u64,
    pub checked_count: u64,
    /// Items with an offer that has not ended.
    pub promo_count: u64,
}

/// The offer shown with a list item.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemOffer {
    /// Offer wording read from the leaflet, such as "Drugi 50% taniej".
    pub label: String,
    pub price_cents: Option<i64>,
    pub regular_cents: Option<i64>,
    /// Needs the loyalty card or app.
    pub card: bool,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    /// The offer has not started yet.
    pub upcoming: bool,
    /// The offer's end date is past.
    pub expired: bool,
    /// Where it is printed, while the leaflet is still published.
    pub leaflet_uuid: Option<String>,
    pub page: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ListItem {
    pub id: i64,
    pub name: String,
    pub category: String,
    /// The file name of the product picture; empty without one.
    pub picture: String,
    pub quantity: i64,
    pub note: String,
    pub checked: bool,
    /// None for items typed in by hand.
    pub offer: Option<ItemOffer>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShoppingList {
    pub id: i64,
    pub name: String,
    pub updated_at: String,
    pub items: Vec<ListItem>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct ItemPatch {
    pub quantity: Option<i64>,
    pub note: Option<String>,
    pub checked: Option<bool>,
}

fn clean(value: &str, limit: usize) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(limit).collect()
}

/// How a product name is compared: leaflets differ in capitals and punctuation.
fn key(name: &str) -> String {
    fold(name).chars().filter(|c| c.is_alphanumeric()).collect()
}

fn touch(conn: &mut impl Queryable, list_id: i64) -> Result<()> {
    conn.exec_drop("UPDATE lists SET updated_at = ? WHERE id = ?", (now(), list_id))?;
    Ok(())
}

/// A stored item and the offer it was added with.
fn item(mut row: Row, today: &str) -> ListItem {
    let label: String = row.take(7).unwrap_or_default();
    let price_cents: Option<i64> = row.take(8).unwrap_or_default();
    let valid_to: Option<String> = row.take(9).unwrap_or_default();
    let valid_from: Option<String> = row.take(10).unwrap_or_default();
    let offered = !label.is_empty() || price_cents.is_some() || valid_to.is_some();
    ListItem {
        id: row.take(0).unwrap_or_default(),
        name: row.take(1).unwrap_or_default(),
        category: row.take(2).unwrap_or_default(),
        picture: row.take(3).unwrap_or_default(),
        quantity: row.take(4).unwrap_or(1),
        note: row.take(5).unwrap_or_default(),
        checked: row.take(6).unwrap_or_default(),
        offer: offered.then(|| ItemOffer {
            expired: valid_to.as_deref().is_some_and(|to| to < today),
            upcoming: valid_from.as_deref().is_some_and(|from| from > today),
            label,
            price_cents,
            valid_from,
            valid_to,
            ..ItemOffer::default()
        }),
    }
}

const ITEM_COLUMNS: &str =
    "id, name, category, image_url, quantity, note, checked, offer_label, price_cents, offer_until, offer_from";

/// Replaces what an item remembers of its offer with the same product's offer
/// in the current leaflets, so a list used again shows today's price.
fn bring_up_to_date(item: &mut ListItem, offers: &[LeafletOffer]) {
    if item.offer.is_none() {
        return;
    }
    let wanted = key(&item.name);
    // The very offer the item was added with, while it is there: the same
    // product may also be on sale at another price on other days.
    let chosen = |offer: &LeafletOffer| {
        item.offer.as_ref().is_some_and(|had| {
            (had.price_cents, &had.valid_from, &had.valid_to) == (offer.price_cents, &offer.valid_from, &offer.valid_to)
        })
    };
    // Failing that, offers arrive running ones first; one with a price says the most.
    let current = offers
        .iter()
        .filter(|offer| key(&offer.title) == wanted)
        .min_by_key(|offer| (!chosen(offer), offer.upcoming, offer.price_cents.is_none()));
    if let Some(offer) = current {
        if !offer.picture.is_empty() {
            item.picture.clone_from(&offer.picture);
        }
        item.offer = Some(ItemOffer {
            label: offer.label.clone(),
            price_cents: offer.price_cents,
            regular_cents: offer.regular_cents,
            card: offer.card,
            valid_from: offer.valid_from.clone(),
            valid_to: offer.valid_to.clone(),
            upcoming: offer.upcoming,
            expired: false,
            leaflet_uuid: Some(offer.leaflet_uuid.clone()),
            page: Some(offer.page),
        });
    }
}

pub fn all(db: &Db) -> Result<Vec<ListSummary>> {
    let mut conn = db.conn()?;
    let lists: Vec<(i64, String, String)> =
        conn.query("SELECT id, name, updated_at FROM lists ORDER BY created_at, id")?;
    let rows: Vec<Row> = conn.query(format!("SELECT {ITEM_COLUMNS}, list_id FROM list_items"))?;
    drop(conn);

    let offers = promo::current_offers(db, &[], Vec::new())?;
    let today = today();
    let items: Vec<(i64, ListItem)> = rows
        .into_iter()
        .map(|mut row| {
            let list_id: i64 = row.take(11).unwrap_or_default();
            let mut found = item(row, &today);
            bring_up_to_date(&mut found, &offers);
            (list_id, found)
        })
        .collect();

    Ok(lists
        .into_iter()
        .map(|(id, name, updated_at)| {
            let own = || items.iter().filter(move |item| item.0 == id).map(|item| &item.1);
            ListSummary {
                item_count: own().count() as u64,
                checked_count: own().filter(|item| item.checked).count() as u64,
                promo_count: own().filter(|item| item.offer.as_ref().is_some_and(|offer| !offer.expired)).count()
                    as u64,
                id,
                name,
                updated_at,
            }
        })
        .collect())
}

/// A list with its items in the order a shop is walked.
pub fn get(db: &Db, id: i64) -> Result<ShoppingList> {
    let mut conn = db.conn()?;
    let Some((name, updated_at)) =
        conn.exec_first::<(String, String), _, _>("SELECT name, updated_at FROM lists WHERE id = ?", (id,))?
    else {
        bail!("this shopping list no longer exists");
    };
    let rows: Vec<Row> =
        conn.exec(format!("SELECT {ITEM_COLUMNS} FROM list_items WHERE list_id = ? ORDER BY name, id"), (id,))?;
    drop(conn);

    let offers = promo::current_offers(db, &[], Vec::new())?;
    let today = today();
    let mut items: Vec<ListItem> = rows.into_iter().map(|row| item(row, &today)).collect();
    for item in &mut items {
        bring_up_to_date(item, &offers);
    }
    items.sort_by_key(|item| category::position(&item.category));
    Ok(ShoppingList { id, name, updated_at, items })
}

/// The picture files list items use.
pub fn pictures(db: &Db) -> Result<Vec<String>> {
    Ok(db.conn()?.query("SELECT image_url FROM list_items WHERE image_url <> ''")?)
}

pub fn create(db: &Db, name: &str) -> Result<i64> {
    let name = clean(name, 120);
    if name.is_empty() {
        bail!("a list needs a name");
    }
    let mut conn = db.conn()?;
    let time = now();
    conn.exec_drop("INSERT INTO lists (name, created_at, updated_at) VALUES (?, ?, ?)", (name, &time, &time))?;
    Ok(conn.last_insert_id() as i64)
}

pub fn rename(db: &Db, id: i64, name: &str) -> Result<()> {
    let name = clean(name, 120);
    if name.is_empty() {
        bail!("a list needs a name");
    }
    db.conn()?.exec_drop("UPDATE lists SET name = ?, updated_at = ? WHERE id = ?", (name, now(), id))?;
    Ok(())
}

/// Copies a list with all its items unchecked, for the next shopping trip.
pub fn duplicate(db: &Db, id: i64, name: &str) -> Result<i64> {
    let copy = create(db, name)?;
    db.conn()?.exec_drop(
        "INSERT INTO list_items
            (list_id, name, category, image_url, quantity, note, offer_label, price_cents, offer_until, offer_from)
         SELECT ?, name, category, image_url, quantity, note, offer_label, price_cents, offer_until, offer_from
         FROM list_items WHERE list_id = ?",
        (copy, id),
    )?;
    Ok(copy)
}

pub fn delete(db: &Db, id: i64) -> Result<()> {
    db.conn()?.exec_drop("DELETE FROM lists WHERE id = ?", (id,))?;
    Ok(())
}

/// Puts a leaflet offer on a list, keeping its price, picture and dates so
/// they stay after the leaflet is gone. Adding it again raises the quantity.
pub fn add_offer(db: &Db, list_id: i64, offer: &LeafletOffer, quantity: i64) -> Result<()> {
    let quantity = quantity.clamp(1, MAX_QUANTITY);
    let name = clean(&offer.title, 300);
    let mut conn = db.conn()?;
    let mut tx = conn.start_transaction(TxOpts::default())?;
    let existing: Option<i64> =
        tx.exec_first("SELECT id FROM list_items WHERE list_id = ? AND name = ? LIMIT 1", (list_id, &name))?;
    match existing {
        Some(id) => tx.exec_drop(
            "UPDATE list_items SET quantity = LEAST(quantity + ?, ?), checked = FALSE,
                category = ?, image_url = ?, offer_label = ?, price_cents = ?, offer_until = ?, offer_from = ?
             WHERE id = ?",
            mysql::Params::Positional(vec![
                quantity.into(),
                MAX_QUANTITY.into(),
                offer.category.as_str().into(),
                offer.picture.as_str().into(),
                offer.label.as_str().into(),
                offer.price_cents.into(),
                offer.valid_to.clone().into(),
                offer.valid_from.clone().into(),
                id.into(),
            ]),
        )?,
        None => tx.exec_drop(
            "INSERT INTO list_items
                (list_id, name, category, image_url, offer_label, price_cents, offer_until, offer_from, quantity)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            mysql::Params::Positional(vec![
                list_id.into(),
                name.into(),
                offer.category.as_str().into(),
                offer.picture.as_str().into(),
                offer.label.as_str().into(),
                offer.price_cents.into(),
                offer.valid_to.clone().into(),
                offer.valid_from.clone().into(),
                quantity.into(),
            ]),
        )?,
    }
    touch(&mut tx, list_id)?;
    tx.commit()?;
    Ok(())
}

/// Puts something typed by hand on a list.
pub fn add_custom(db: &Db, list_id: i64, name: &str) -> Result<()> {
    let name = clean(name, 300);
    if name.is_empty() {
        bail!("an item needs a name");
    }
    let category = category::of(&name);
    let mut conn = db.conn()?;
    conn.exec_drop("INSERT INTO list_items (list_id, name, category) VALUES (?, ?, ?)", (list_id, name, category))?;
    touch(&mut conn, list_id)
}

/// Puts back an item that was just removed, as it was.
pub fn restore(db: &Db, list_id: i64, item: &ListItem) -> Result<()> {
    let offer = item.offer.clone().unwrap_or_default();
    let mut conn = db.conn()?;
    conn.exec_drop(
        "INSERT INTO list_items
            (list_id, name, category, image_url, quantity, note, checked, offer_label, price_cents, offer_until,
             offer_from)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        mysql::Params::Positional(vec![
            list_id.into(),
            clean(&item.name, 300).into(),
            clean(&item.category, 120).into(),
            Some(item.picture.as_str()).filter(|name| crate::promo::pictures::is_name(name)).unwrap_or("").into(),
            item.quantity.clamp(1, MAX_QUANTITY).into(),
            clean(&item.note, 200).into(),
            item.checked.into(),
            clean(&offer.label, 80).into(),
            offer.price_cents.into(),
            offer.valid_to.map(|date| clean(&date, 10)).into(),
            offer.valid_from.map(|date| clean(&date, 10)).into(),
        ]),
    )?;
    touch(&mut conn, list_id)
}

fn list_of(conn: &mut impl Queryable, item_id: i64) -> Result<i64> {
    match conn.exec_first("SELECT list_id FROM list_items WHERE id = ?", (item_id,))? {
        Some(list_id) => Ok(list_id),
        None => bail!("this item is no longer on the list"),
    }
}

pub fn update_item(db: &Db, item_id: i64, patch: &ItemPatch) -> Result<()> {
    let mut conn = db.conn()?;
    let list_id = list_of(&mut conn, item_id)?;
    if let Some(quantity) = patch.quantity {
        conn.exec_drop("UPDATE list_items SET quantity = ? WHERE id = ?", (quantity.clamp(1, MAX_QUANTITY), item_id))?;
    }
    if let Some(note) = &patch.note {
        conn.exec_drop("UPDATE list_items SET note = ? WHERE id = ?", (clean(note, 200), item_id))?;
    }
    if let Some(checked) = patch.checked {
        conn.exec_drop("UPDATE list_items SET checked = ? WHERE id = ?", (checked, item_id))?;
    }
    touch(&mut conn, list_id)
}

pub fn delete_item(db: &Db, item_id: i64) -> Result<()> {
    let mut conn = db.conn()?;
    let list_id = list_of(&mut conn, item_id)?;
    conn.exec_drop("DELETE FROM list_items WHERE id = ?", (item_id,))?;
    touch(&mut conn, list_id)
}

/// Removes everything already ticked off.
pub fn clear_checked(db: &Db, list_id: i64) -> Result<()> {
    let mut conn = db.conn()?;
    conn.exec_drop("DELETE FROM list_items WHERE list_id = ? AND checked", (list_id,))?;
    touch(&mut conn, list_id)
}
