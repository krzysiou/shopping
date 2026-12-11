use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use anyhow::{bail, Result};
use chrono::NaiveDate;

use crate::{
    lists::store as lists,
    promo::{
        fetch::{parallel, Http},
        leaflet, ocr,
        offers::{self, Offer},
        pictures,
        store::{self, NewLeaflet, NewOffer, NewPage, StoredPage},
        validity,
    },
    storage::{db, db::Db, paths, settings},
};

const OVERVIEW: &str = "https://www.biedronka.pl/pl/gazetki";
/// Raised when offers are worked out differently, so that stored pages are read
/// into offers again.
pub const OFFERS_VERSION: &str = "7";
pub const OFFERS_VERSION_KEY: &str = "offersVersion";
pub const LAST_REFRESHED: &str = "lastRefreshed";
const API: &str = "https://leaflet-api.prod.biedronka.cloud/api/leaflets";

struct Found {
    uuid: String,
    title: String,
    url: String,
    slug_start: Option<NaiveDate>,
    images: Vec<String>,
}

/// A page after this refresh looked at it.
struct Done {
    page: StoredPage,
    offers: Vec<Offer>,
    /// The page could not be downloaded or read.
    failed: bool,
}

fn read_leaflet(http: &Http, link: &leaflet::LeafletLink, today: NaiveDate) -> Option<Found> {
    let html = http.text(&link.url).ok()?;
    let uuid = leaflet::uuid(&html)?;
    let images = leaflet::page_images(&http.text(&format!("{API}/{uuid}?ctx=web")).ok()?);
    (!images.is_empty()).then(|| Found {
        title: leaflet::title(&html).unwrap_or_else(|| link.slug.replace('-', " ")),
        url: link.url.clone(),
        slug_start: leaflet::start_from_slug(&link.slug, today),
        uuid,
        images,
    })
}

/// Cuts the product pictures of a page's offers that are not saved yet.
#[cfg(target_os = "macos")]
fn save_pictures(url: &str, bytes: &[u8], offers: &[Offer], folder: &Path) -> Result<()> {
    let image = crate::promo::image::decode(bytes)?;
    for offer in offers {
        let destination = folder.join(pictures::name(url, offer.crop));
        if !destination.exists() {
            pictures::save(&image, offer.crop, &destination)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn read_page(bytes: &[u8]) -> Result<StoredPage> {
    let image = crate::promo::image::decode(bytes)?;
    Ok(StoredPage { lines: ocr::recognize(&image)?, photos: crate::promo::photos::detect(&image)?, current: true })
}

#[cfg(not(target_os = "macos"))]
fn read_page(_bytes: &[u8]) -> Result<StoredPage> {
    bail!("leaflet reading needs macOS")
}

#[cfg(not(target_os = "macos"))]
fn save_pictures(_url: &str, _bytes: &[u8], _offers: &[Offer], _folder: &Path) -> Result<()> {
    Ok(())
}

/// Reads a page if it has not been read the current way, works out its offers
/// and makes sure their pictures exist. A page that cannot be read keeps what
/// was known about it; without anything known it is left out.
fn process(http: &Http, url: &str, stored: Option<&StoredPage>, folder: &Path) -> Option<Done> {
    let mut bytes = None;
    let mut failed = false;
    let page = match stored {
        Some(page) if page.current => page.clone(),
        _ => match http.bytes(url).and_then(|downloaded| Ok((read_page(&downloaded)?, downloaded))) {
            Ok((page, downloaded)) => {
                bytes = Some(downloaded);
                page
            }
            Err(_) => {
                failed = true;
                stored?.clone()
            }
        },
    };
    let offers = offers::page(&page.lines, &page.photos);
    if offers.iter().any(|offer| !folder.join(pictures::name(url, offer.crop)).exists()) {
        if let Some(bytes) = bytes.or_else(|| http.bytes(url).ok()) {
            // A picture that cannot be cut is shown as missing and tried again.
            let _ = save_pictures(url, &bytes, &offers, folder);
        }
    }
    Some(Done { page, offers, failed })
}

/// Downloads the current leaflets and reads their offers. Pages read earlier
/// are not downloaded again unless recognition has changed. `step` reports the
/// stage and how far it is; `saved` says new data can be shown.
pub fn run(db: &Db, step: &(dyn Fn(&str, usize, usize) + Sync), saved: &dyn Fn()) -> Result<()> {
    let http = Http::default();
    let today = chrono::Local::now().date_naive();
    step("leaflets", 0, 0);
    let links = leaflet::links(&http.text(OVERVIEW)?);
    let total = links.len();
    let found: Vec<Found> =
        parallel(&links, |link| read_leaflet(&http, link, today), |done| step("leaflets", done, total))
            .into_iter()
            .flatten()
            .collect();
    if found.is_empty() {
        bail!("no leaflets found; keeping the current offers");
    }

    let folder = paths::pictures_dir();
    std::fs::create_dir_all(&folder)?;
    let mut read: HashMap<String, StoredPage> = store::read_pages(db)?;

    // Leaflets are saved one by one, so offers appear while the rest loads.
    let total: usize = found.iter().map(|leaflet| leaflet.images.len()).sum();
    let mut done = 0;
    let mut attempted = 0;
    let mut failed = 0;
    for (position, entry) in found.iter().enumerate() {
        let before = done;
        let results = parallel(
            &entry.images,
            |url| process(&http, url, read.get(url), &folder),
            |finished| step("pages", before + finished, total),
        );
        done += entry.images.len();
        attempted += entry.images.iter().filter(|url| !read.get(*url).is_some_and(|page| page.current)).count();
        failed += results.iter().filter(|result| result.as_ref().is_none_or(|result| result.failed)).count();

        let ranges: Vec<Option<(NaiveDate, NaiveDate)>> =
            results.iter().map(|result| validity::printed(&result.as_ref()?.page.lines, today)).collect();
        let valid_from = entry.slug_start.or_else(|| ranges.iter().flatten().map(|range| range.0).min());
        let valid_to =
            ranges.iter().flatten().map(|range| range.1).max().or_else(|| valid_from.map(leaflet::assumed_end));
        let date = |value: NaiveDate| value.format("%Y-%m-%d").to_string();

        let mut pages = Vec::new();
        for (index, ((url, result), range)) in entry.images.iter().zip(results).zip(&ranges).enumerate() {
            let Some(Done { page, offers, .. }) = result else { continue };
            read.insert(url.clone(), page.clone());
            let page_from = range.map(|range| range.0).or(valid_from);
            let page_to = range.map(|range| range.1).or(valid_to);
            let periods = validity::periods(&page.lines, &offers, today, (page_from, page_to), (valid_from, valid_to));
            pages.push(NewPage {
                page: index as u32 + 1,
                image_url: url.clone(),
                offers: offers
                    .into_iter()
                    .zip(periods)
                    .map(|(offer, (from, to))| NewOffer {
                        picture: pictures::name(url, offer.crop),
                        offer,
                        valid_from: from.map(date),
                        valid_to: to.map(date),
                    })
                    .collect(),
                reading: page,
                valid_from: page_from.map(date),
                valid_to: page_to.map(date),
            });
        }

        store::save_leaflet(
            db,
            &NewLeaflet {
                uuid: entry.uuid.clone(),
                title: entry.title.clone(),
                url: entry.url.clone(),
                valid_from: valid_from.map(date),
                valid_to: valid_to.map(date),
                position: position as i32,
            },
            &pages,
        )?;
        saved();
    }

    store::keep_only(db, &found.iter().map(|leaflet| leaflet.uuid.clone()).collect::<Vec<_>>())?;
    // List items keep their pictures after the leaflet is gone.
    let mut wanted: HashSet<String> = store::pictures(db)?;
    wanted.extend(lists::pictures(db)?);
    pictures::keep_only(&folder, &wanted)?;
    if failed > 0 && failed >= attempted.max(1) {
        bail!("the leaflet pages could not be read");
    }
    settings::write_value(db, OFFERS_VERSION_KEY, OFFERS_VERSION)?;
    settings::write_value(db, LAST_REFRESHED, &db::now())?;
    saved();
    Ok(())
}
