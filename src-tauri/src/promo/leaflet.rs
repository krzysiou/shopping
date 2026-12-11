use chrono::{Datelike, Days, NaiveDate};

/// Leaflets that hold no groceries: homeware, toys, alcohol and the delivery
/// app's own advertising.
const SKIPPED: &[&str] = &["home-", "zabawek", "pressadult", "title,biek-"];

#[derive(Debug, Clone, PartialEq)]
pub struct LeafletLink {
    pub url: String,
    pub slug: String,
}

/// Grocery leaflets linked from the leaflet overview page, in page order.
pub fn links(html: &str) -> Vec<LeafletLink> {
    let mut links: Vec<LeafletLink> = Vec::new();
    for part in html.split("href=\"").skip(1) {
        let Some(url) = part.split(['"', '#', '?']).next() else { continue };
        if !url.starts_with("https://www.biedronka.pl/pl/press,id,") {
            continue;
        }
        let Some((_, slug)) = url.split_once(",title,") else { continue };
        if SKIPPED.iter().any(|skip| url.contains(skip)) || links.iter().any(|link| link.url == url) {
            continue;
        }
        links.push(LeafletLink { url: url.to_string(), slug: slug.to_string() });
    }
    links
}

/// The identifier the leaflet viewer on a leaflet page is started with.
pub fn uuid(html: &str) -> Option<String> {
    let rest = html.split("galleryLeaflet.init(\"").nth(1)?;
    let uuid = rest.split('"').next()?;
    (uuid.len() == 36 && uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-')).then(|| uuid.to_string())
}

/// The leaflet's name, without the site's suffixes.
pub fn title(html: &str) -> Option<String> {
    let title = html.split("<title>").nth(1)?.split("</title>").next()?;
    let title = title.trim().trim_end_matches("- Biedronka.pl").trim().trim_end_matches("- Gazetka").trim();
    let title = title.replace("&amp;", "&").replace("&quot;", "\"").replace("&#039;", "'");
    (!title.is_empty()).then_some(title)
}

/// Page image addresses from the leaflet API, in reading order.
pub fn page_images(json: &str) -> Vec<String> {
    let Ok(data) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let mut spreads: Vec<&serde_json::Value> = data["images_desktop"].as_array().into_iter().flatten().collect();
    spreads.sort_by_key(|spread| spread["page"].as_i64().unwrap_or(0));

    let mut images: Vec<String> = Vec::new();
    for image in spreads.iter().flat_map(|spread| spread["images"].as_array().into_iter().flatten()) {
        match image.as_str() {
            Some(url) if !url.is_empty() && !images.iter().any(|known| known == url) => images.push(url.to_string()),
            _ => {}
        }
    }
    images
}

/// The date with this day and month closest to `today`, so that leaflets
/// printed around New Year get the right year.
pub(crate) fn nearest(day: u32, month: u32, today: NaiveDate) -> Option<NaiveDate> {
    [-1, 0, 1]
        .iter()
        .filter_map(|offset| NaiveDate::from_ymd_opt(today.year() + offset, month, day))
        .min_by_key(|date| (*date - today).num_days().abs())
}

/// Start date from a leaflet address ending in `od-04-12` or `od-3-12`.
pub fn start_from_slug(slug: &str, today: NaiveDate) -> Option<NaiveDate> {
    let mut parts = slug.rsplit('-');
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    (parts.next()? == "od").then(|| nearest(day, month, today)).flatten()
}

/// Reads `d.mm` at the start of `text`, returning the date parts and the rest.
fn day_month(text: &str) -> Option<(u32, u32, &str)> {
    let digits = |text: &str| text.chars().take_while(char::is_ascii_digit).count();
    let day_length = digits(text);
    let rest = text.get(day_length..)?.strip_prefix('.')?;
    let month_length = digits(rest);
    if !(1..=2).contains(&day_length) || !(1..=2).contains(&month_length) {
        return None;
    }
    let day = text[..day_length].parse().ok()?;
    let month = rest[..month_length].parse().ok()?;
    Some((day, month, &rest[month_length..]))
}

fn strip_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let start = text.get(..word.len())?;
    start.eq_ignore_ascii_case(word).then(|| &text[word.len()..])
}

/// When a page's offers run. A page header such as "3.12-6.12" counts for the
/// whole page. Pages without one date each offer with "od … do …"; the page
/// then runs from the earliest of those to the latest.
pub fn page_range<'a>(lines: impl Iterator<Item = &'a str>, today: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let mut banners: Option<(NaiveDate, NaiveDate)> = None;
    for line in lines {
        let Some((from, to)) = range_in_text(line, today) else { continue };
        if !line.to_lowercase().contains(" do ") {
            return Some((from, to));
        }
        banners = Some(banners.map_or((from, to), |(first, last)| (first.min(from), last.max(to))));
    }
    banners
}

/// Validity printed on a page, such as "3.12-6.12".
pub fn range_in_text(text: &str, today: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let mut previous = ' ';
    for (index, c) in text.char_indices() {
        let starts_number = c.is_ascii_digit() && !previous.is_ascii_digit() && previous != '.' && previous != ',';
        previous = c;
        if !starts_number {
            continue;
        }
        let Some((from_day, from_month, rest)) = day_month(&text[index..]) else { continue };
        let rest = rest.trim_start_matches(['.', ' ']);
        // "3.12-6.12", or "od 3.12 do 6.12" beside a single offer.
        let Some(rest) = rest.strip_prefix(['-', '–', '—']).or_else(|| strip_word(rest, "do")) else { continue };
        let Some((to_day, to_month, _)) = day_month(rest.trim_start()) else { continue };
        let (Some(from), Some(to)) = (nearest(from_day, from_month, today), nearest(to_day, to_month, today)) else {
            continue;
        };
        if from <= to && (to - from).num_days() <= 45 {
            return Some((from, to));
        }
    }
    None
}

/// How long an offer is assumed to run when no page says.
pub fn assumed_end(from: NaiveDate) -> NaiveDate {
    from.checked_add_days(Days::new(6)).unwrap_or(from)
}
