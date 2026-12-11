//! Turns the recognized text of a leaflet page into offers. A page is a
//! picture, so an offer is rebuilt from layout: a price badge or discount label
//! and the product headline printed closest to it.

use crate::promo::{
    ocr::Line,
    text::{amounts, fold, words},
};

/// Page width divided by page height, so distances compare in both directions.
pub const ASPECT: f64 = 0.64;
/// Nothing in the grocery leaflets costs more; bigger numbers are not prices.
const MAX_PRICE_CENTS: i64 = 60_000;
/// How far a headline may be from its badge, in page heights.
const REACH: f64 = 0.11;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Offer {
    /// The product headline as printed.
    pub title: String,
    pub price_cents: Option<i64>,
    /// Price before the discount or outside the promotion.
    pub regular_cents: Option<i64>,
    /// Such as "52% taniej", "2+2 gratis" or "Drugi za 1 zł".
    pub label: String,
    /// Price per kilogram or litre as printed.
    pub unit_price: String,
    /// Needs the loyalty card or app.
    pub card: bool,
    /// The price agrees with another number printed next to it.
    pub verified: bool,
    /// The part of the page that shows the product: left, top, width and
    /// height as fractions of the page.
    pub crop: [f64; 4],
    /// The part of the page holding the whole offer, product and price.
    pub area: [f64; 4],
    /// Where the price badge is printed, and where the name is: what says
    /// which dated part of the page the offer belongs to.
    pub badge: [f64; 4],
    pub headline: [f64; 4],
}

#[derive(Debug, Clone, Copy)]
struct Area {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Area {
    fn of(line: &Line) -> Self {
        Self { left: line.x, top: line.y, right: line.x + line.w, bottom: line.y + line.h }
    }

    fn join(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    /// Gap between two rectangles, zero when they touch.
    fn distance(self, other: Self) -> f64 {
        let dx = (self.left - other.right).max(other.left - self.right).max(0.0) * ASPECT;
        let dy = (self.top - other.bottom).max(other.top - self.bottom).max(0.0);
        dx.hypot(dy)
    }

    fn overlaps(self, other: Self) -> bool {
        self.left < other.right && other.left < self.right && self.top < other.bottom && other.top < self.bottom
    }

    fn shares_column(self, other: Self) -> bool {
        let overlap = self.right.min(other.right) - self.left.max(other.left);
        overlap > 0.4 * (self.right - self.left).min(other.right - other.left)
    }
}

/// A big price without a decimal separator: "849" is 8,49 zł.
fn badge_price(line: &Line) -> Option<i64> {
    // "6.12" on a date banner.
    let is_date = line.text.trim().split_once('.').is_some_and(|(day, month)| {
        (1..=2).contains(&day.len()) && day.chars().all(|c| c.is_ascii_digit()) && ["11", "12", "01"].contains(&month)
    });
    if is_date {
        return None;
    }
    let text = line.text.trim().trim_end_matches('*').trim_end_matches("/szt.").replace([' ', ',', '.'], "");
    let digits = (3..=5).contains(&text.len()) && text.chars().all(|c| c.is_ascii_digit());
    // Under one złoty there is a single leading zero: "069" is 0,69 zł.
    (line.h >= 0.022 && digits && (!text.starts_with('0') || text.len() == 3 && !text.starts_with("00")))
        .then(|| text.parse().ok())
        .flatten()
        .filter(|price| *price <= MAX_PRICE_CENTS)
}

/// A price written with a decimal comma, such as "17,79".
fn decimal_price(text: &str) -> Option<i64> {
    let text = text.trim().trim_end_matches('*').trim_end_matches("zł").trim();
    let (whole, cents) = text.split_once(',')?;
    let valid = (1..=4).contains(&whole.len())
        && cents.len() == 2
        && whole.chars().chain(cents.chars()).all(|c| c.is_ascii_digit());
    valid.then(|| format!("{whole}{cents}").parse().ok()).flatten()
}

/// A price printed beside its caption, where the comma is now and then read as
/// a full stop. "6.12" is a date, so such a price must end as prices do.
fn captioned_price(text: &str) -> Option<i64> {
    let dotted = || text.trim_end_matches('*').ends_with(['9', '5', '0']).then(|| text.replacen('.', ",", 1));
    decimal_price(text).or_else(|| decimal_price(&dotted()?))
}

fn compact(text: &str) -> String {
    fold(text).chars().filter(|c| !c.is_whitespace()).collect()
}

/// Whether a line says "1+1", "2+2" and the like. A deal has one digit on each
/// side; "1+96 listków" or "12+550 ml" are printed on packages.
fn is_multibuy(text: &str) -> bool {
    text.match_indices('+').any(|(plus, _)| {
        let single = |side: &mut dyn Iterator<Item = char>| side.take_while(char::is_ascii_digit).count() == 1;
        single(&mut text[..plus].trim_end().chars().rev()) && single(&mut text[plus + 1..].trim_start().chars())
    })
}

/// Percent written in a line, such as 52 in "52% TANIEJ".
fn percent(text: &str) -> Option<u32> {
    let before = text.split_once('%')?.0.trim_end();
    let digits: String = before.chars().rev().take_while(char::is_ascii_digit).collect();
    digits.chars().rev().collect::<String>().parse().ok().filter(|value| (1..=99).contains(value))
}

/// Whole złoty written in a badge, such as 5 in "5zł" of "Drugi za 5 zł". The
/// big "1" is often read as "T" or "l" and the "ł" as "t" or "k".
fn whole_zloty(text: &str) -> Option<u32> {
    let text = compact(text);
    let text = text.trim_end_matches('*');
    let amount = ["zl", "zt", "z1", "zk"].iter().find_map(|unit| text.strip_suffix(unit))?.replace(['t', 'l'], "1");
    ((1..=2).contains(&amount.len()) && amount.chars().all(|c| c.is_ascii_digit()))
        .then(|| amount.parse().ok())
        .flatten()
        .filter(|value| *value > 0)
}

/// Words of badges and of the captions telling how many must be bought.
const BADGE_WORDS: &[&str] = &[
    "gratis",
    "taniej",
    "drugi",
    "trzeci",
    "supercena",
    "hitcenowy",
    "przyzakupie",
    "zakupie",
    "kazdaz",
    "kazdez",
    "kazoaz",
    "produktza",
    "zlzakg",
];

/// Lines that make up an offer badge.
fn is_badge(line: &Line) -> bool {
    let text = compact(&line.text);
    // A stray bullet is often read in front of "Limit dzienny".
    let limit = text.trim_start_matches(|c: char| !c.is_alphanumeric()).starts_with("limit");
    // "gratis na kartę MB" ends the note on a daily limit, and "50 ml GRATIS"
    // is printed on packaging: neither announces an offer.
    let aside = ["gratisnakart", "gratisnakonto", "mlgratis", "%gratis"].iter().any(|part| text.contains(part));
    if limit || aside || text.starts_with('*') || text.len() > 40 {
        return false;
    }
    badge_price(line).is_some()
        || (line.h >= 0.022 && whole_zloty(&line.text).is_some())
        // "-27%-" between dashes is printed on packaging.
        || (percent(&line.text).is_some()
            && (line.h >= 0.022 || (text.starts_with('-') && !text.ends_with(['-', '–', '—']))))
        || BADGE_WORDS.iter().any(|word| text.contains(word))
        || is_multibuy(&line.text)
}

/// The first word of the "Mieszaj dowolnie" sticker, whose "J" is sometimes
/// lost. "Mieszanka" and the like are products.
fn is_mix_sticker(text: &str) -> bool {
    let text = compact(text);
    text.contains("mieszaj") || text.trim_matches(|c: char| !c.is_alphabetic()).ends_with("miesza")
}

/// Small print and slogans that are never part of a product headline.
fn is_boilerplate(line: &Line) -> bool {
    // Bullet points describe a product, they do not name it. A capital after
    // one is a name with a stray mark read in front of it.
    let bullet = line.text.trim_start().strip_prefix('•');
    if bullet.is_some_and(|rest| !rest.trim_start().starts_with(char::is_uppercase)) {
        return true;
    }
    // "Czwartek – niedziela 3.12-13.12" above an offer.
    const DAYS: &[&str] = &["poniedzial", "wtorek", "sroda", "czwartek", "piatek", "sobota", "niedziela"];
    let dated = compact(&line.text);
    if DAYS.iter().any(|day| dated.contains(day)) && dated.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    // "Oferta od 30.11 do 2.12" is often read without its first word.
    if compact(&line.text).strip_prefix("od").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())) {
        return true;
    }
    // Icons are often read as stray symbols in front of a slogan.
    let text = compact(&line.text);
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '*' | '/'));
    const STARTS: &[&str] = &[
        "*",
        "/",
        "limit",
        "cena",
        "iszt",
        "poza",
        "zkarta",
        "apka",
        "mieszaj",
        "dowolnie",
        "tylko",
        "najtansz",
        "najnizsza",
        "z30dni",
        "obnizka",
        "regulamin",
        "oferta",
        "dowyboru",
        "grafika",
    ];
    const ANYWHERE: &[&str] = &[
        // The first letter is often not read.
        "rzedobniz",
        "pozapromocj",
        "wybranychsklepach",
        "produktygratis",
        "gratisnakart",
        "sprzedawaneoddzielnie",
        "dojednegoopakowania",
        "ofertaobowiazuje",
        "rabatzostanie",
        "ladytradycyjnej",
        "zuzyciemai",
        "zyciemal",
    ];
    STARTS.iter().any(|start| text.starts_with(start))
        || is_mix_sticker(&line.text)
        || text.contains("dowolni")
        || ANYWHERE.iter().any(|part| text.contains(part))
        // "lub" alone is a line of the card sticker; names continue "lub …".
        || matches!(text, "lub" | "lubapka" | "moja" | "biedronka" | "mb" | "/szt." | "/opak." | "/kg")
        || !text.chars().any(char::is_alphabetic)
}

fn is_unit_price(text: &str) -> bool {
    let text = compact(text);
    // The "ł" is often misread, so the amount and the unit are what count.
    text.contains(',') && ["/kg", "/l", "/100", "/szt"].iter().any(|unit| text.contains(unit))
}

fn has_size(title: &str) -> bool {
    // Foil and paper are sold by the metre: "30 M".
    let words: Vec<&str> = title.split_whitespace().collect();
    let metres = words.windows(2).any(|pair| {
        pair[0].chars().all(|c| c.is_ascii_digit()) && pair[1].trim_end_matches([':', ',']).eq_ignore_ascii_case("m")
    });
    // Tea, tights, paper and capsules are sold by the count.
    const COUNTED: &[&str] = &["szt", "torebek", "torebki", "piramidek", "rolek", "rolki", "kapsulek", "tabletek"];
    let text = compact(title);
    metres || !amounts(title).is_empty() || COUNTED.iter().any(|unit| text.contains(unit))
}

/// How many must be bought for the price, from "Każda z 2 sztuk" and the like.
fn condition(texts: &[&str]) -> Option<u32> {
    let all = compact(&texts.join(" "));
    ["przyzakupie", "kazdaz", "kazdez", "kazoaz"].iter().find_map(|marker| {
        let rest = all.split(marker).nth(1)?;
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok().filter(|count| (2..=12).contains(count))
    })
}

struct Group {
    lines: Vec<usize>,
    area: Area,
}

/// Joins lines that belong together according to `touches`.
fn group(lines: &[Line], wanted: Vec<usize>, touches: impl Fn(&Group, &Line) -> bool) -> Vec<Group> {
    let mut sorted = wanted;
    sorted.sort_by(|a, b| lines[*a].y.total_cmp(&lines[*b].y));
    let mut groups: Vec<Group> = Vec::new();
    for index in sorted {
        let line = &lines[index];
        match groups.iter_mut().find(|group| touches(group, line)) {
            Some(group) => {
                group.lines.push(index);
                group.area = group.area.join(Area::of(line));
            }
            None => groups.push(Group { lines: vec![index], area: Area::of(line) }),
        }
    }
    groups
}

/// Beginnings of descriptions, sizes and price captions.
const NOT_NAMES: &[&str] = &[
    "poj.",
    "moc",
    "min.",
    "max",
    "rozm",
    "srednica",
    "sr.",
    "wys.",
    "wym.",
    "dl.",
    "zl/",
    "zi/",
    "z/",
    "opak",
    "rozne",
    "roznerodzaje",
    "wzory",
    "kolory",
    "dostepn",
    "megapaczka",
    "redukcja",
    "swietnazabawa",
    "2-pak",
];
/// Words that only appear in footnotes and captions.
const FOOTNOTE_WORDS: &[&str] = &[
    "obniz",
    "sklepach",
    "wklepach",
    "grafika",
    "regulamin",
    "dostepny",
    "aplikacj",
    "sprzedawaneoddzielnie",
    "zanimzdecydujesz",
    "kupjednorazowo",
    "paragon",
    "pozytywnaopinia",
    "niskieceny",
    "inspiracje",
    "darmowadostawa",
    "poniedzialek",
    "czwartek",
    "znajdziesz",
    "www.",
    "oeko",
    "przyzakupie",
    "kazdez",
    "sklepinternetowy",
    "zapraszamy",
];
/// Stickers and slogans that are not names on their own, though names may
/// contain them.
const NOT_ALONE: &[&str] = &[
    "megapaka",
    "produktpolski",
    "mniejcukru",
    "kupdwiewybrane",
    "kup2produktypromocyjne",
    "kup2produktypromocyjne,",
    "polskiemleczny",
    "polskiemlyny",
];

/// Where a price such as "39,99 zł" starts inside a headline.
fn price_start(title: &str) -> Option<usize> {
    let mut start = 0;
    let words: Vec<&str> = title.split(' ').collect();
    for (index, word) in words.iter().enumerate() {
        if decimal_price(word).is_some() && words.get(index + 1).is_some_and(|next| next.starts_with('z')) {
            return Some(start);
        }
        start += word.len() + 1;
    }
    None
}

/// The product name in a block of text, or nothing when the block is a
/// footnote, a description or a piece of a sentence.
fn product_name(text: &str) -> Option<String> {
    // Some Latin letters are read as the Cyrillic ones that look the same.
    let text: String = text
        .chars()
        .map(|c| match c {
            'а' => 'a',
            'е' => 'e',
            'о' => 'o',
            'р' => 'p',
            'с' => 'c',
            'к' => 'k',
            other => other,
        })
        .collect();
    let mut name = text.trim_start_matches(|c: char| !c.is_alphanumeric());
    for lead in ["lopak.", "opak.", "/szt.", "szt."] {
        name = name.strip_prefix(lead).map_or(name, str::trim_start);
    }
    // What follows a bullet, a footnote or a price describes the product.
    let end = [
        name.find('•'),
        name.find(" * "),
        name.find("Do wyboru"),
        name.find(" różne rodzaje"),
        name.find(" RÓŻNE RODZAJE"),
        name.find("Średnica"),
        name.find("Srednica"),
        price_start(name),
    ]
    .into_iter()
    .flatten()
    .min()
    .unwrap_or(name.len());
    // A star right after a word only points to a footnote.
    let name = name[..end].replace('*', "").replace(" .", " ");
    let name = name.trim().trim_end_matches([':', ',', '-', '–']).trim();

    // Text read off a drawing or a photo comes out with odd characters.
    let garbled = name.matches('|').count() > 1 || name.chars().any(|c| ('\u{0370}'..='\u{04FF}').contains(&c));
    // "130 g/min" or "37,5 x 27 cm" are measurements.
    let measurement = name
        .split_whitespace()
        .next()
        .is_some_and(|word| word.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '.')));

    // Names start with a capital; sentence fragments do not.
    let first = name.chars().find(|c| c.is_alphabetic())?;
    let folded = compact(name);
    // "Wszystkie" on its own has lost the words saying all of what.
    let rejected = matches!(folded.as_str(), "wszystkie" | "wszystkieprodukty")
        || NOT_ALONE.contains(&folded.as_str())
        || first.is_lowercase()
        || garbled
        || measurement
        || NOT_NAMES.iter().any(|start| folded.starts_with(start))
        || FOOTNOTE_WORDS.iter().any(|word| folded.contains(word));
    (!rejected).then(|| name.to_string())
}

struct Headline {
    title: String,
    unit_price: String,
    area: Area,
    sized: bool,
}

/// The second word of the "Mieszaj dowolnie" sticker, which is often misread
/// beyond recognition: whatever stands right under "Mieszaj".
fn in_sticker(line: &Line, lines: &[Line]) -> bool {
    lines.iter().any(|top| {
        let gap = line.y - (top.y + top.h);
        is_mix_sticker(&top.text)
            && (-top.h..top.h * 0.8).contains(&gap)
            && line.y > top.y
            && (line.x + line.w / 2.0 - top.x - top.w / 2.0).abs() < 0.04
    })
}

fn headlines(lines: &[Line]) -> Vec<Headline> {
    let wanted: Vec<usize> = (0..lines.len())
        .filter(|index| {
            let line = &lines[*index];
            // Crowded pages print product names very small.
            (0.0057..=0.030).contains(&line.h) && !is_boilerplate(line) && !is_badge(line) && !in_sticker(line, lines)
        })
        .collect();
    let groups = group(lines, wanted, |group, line| {
        let area = group.area;
        // A name keeps about one size from line to line. A far larger line
        // under it is something else, such as a misread sticker.
        let tallest = group.lines.iter().map(|index| lines[*index].h).fold(0.0, f64::max);
        if line.h > 0.022 && line.h > 1.65 * tallest {
            return false;
        }
        let gap = line.y - area.bottom;
        // Names are set flush left, flush right or centred. Text on a package
        // under a wide headline starts far to the side of all three.
        let indent = (line.x - area.left).abs();
        // Once two lines share their left edge, the name is set flush left.
        let left_set = group.lines.len() >= 2 && group.lines.iter().all(|index| lines[*index].x - area.left < 0.02);
        let flush_right = !left_set && (line.x + line.w - area.right).abs() < 0.02;
        let centred = (line.x + line.w / 2.0 - (area.left + area.right) / 2.0).abs() < 0.03;
        let aligned =
            indent < 0.02 || (area.shares_column(Area::of(line)) && (indent < 0.07 || flush_right || centred));
        // Prices per kilogram are set a little apart from the name above them.
        let reach = if is_unit_price(&line.text) { 1.3 } else { 0.8 };
        aligned && gap < line.h * reach && gap > -line.h
    });

    groups
        .into_iter()
        .filter_map(|group| {
            let (unit, name): (Vec<&Line>, Vec<&Line>) =
                group.lines.iter().map(|index| &lines[*index]).partition(|line| is_unit_price(&line.text));
            let title = name.iter().map(|line| line.text.trim()).collect::<Vec<_>>().join(" ");
            // Only products come in "różne rodzaje", whatever their name looks like.
            let varieties = compact(&title).contains("roznerodzaje");
            let title = product_name(&title)?;
            let title: String = title.chars().take(160).collect();
            // "Wszystkie" of "Wszystkie produkty …" is sometimes not read.
            let whole_range = ["wszystki", "produkty ", "wybrane "].iter().any(|start| fold(&title).starts_with(start));
            let sized = has_size(&title) || !unit.is_empty() || whole_range || varieties;
            // Without a size, only take what reads like a name in sentence case.
            // Without a size, only take what reads like a name in sentence
            // case, or capitals set as a headline: several lines of large
            // print. Packaging and slogans are mostly single or small lines.
            let headline_print = name.len() >= 2 && name.iter().all(|line| line.h >= 0.0125);
            let named = words(&title).iter().filter(|word| word.len() > 2).count() >= 2
                && (headline_print || title.chars().any(char::is_lowercase));
            let readable = words(&title).iter().filter(|word| word.len() > 2).count() >= 1;
            // Product names do not exclaim; slogans do.
            let slogan = title.ends_with('!');
            let product = (sized && readable && title.chars().filter(|c| c.is_alphabetic()).count() > 3) || named;
            (product && !slogan).then(|| Headline {
                title,
                unit_price: unit
                    .first()
                    .map(|line| line.text.trim_start_matches(|c: char| !c.is_ascii_digit()))
                    .map(|text| ["z1/", "zt/", "z+/", "zl/"].iter().fold(text.to_string(), |t, m| t.replace(m, "zł/")))
                    .unwrap_or_default(),
                area: group.area,
                sized,
            })
        })
        .collect()
}

fn label_of(texts: &[&str]) -> String {
    let all = compact(&texts.join(" "));
    if let Some(multibuy) = texts.iter().find(|text| is_multibuy(text)) {
        let compact = compact(multibuy);
        let plus = compact.find('+').unwrap_or(1);
        return format!("{} gratis", &compact[plus.saturating_sub(1)..(plus + 2).min(compact.len())]);
    }
    let discount = texts.iter().find_map(|text| percent(text));
    if all.contains("drugi") || all.contains("trzeci") {
        let which = if all.contains("trzeci") { "Trzeci" } else { "Drugi" };
        // Either written out in one line or as a big amount under "za".
        let written = all.split("za").skip(1).find_map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            rest[digits.len()..].starts_with("zl").then(|| digits.parse::<u32>().ok()).flatten()
        });
        // Weighed goods say "5 zł za kg", the amount before the "za".
        let weighed = || {
            let before = all.split_once("zlzakg")?.0;
            let digits: Vec<char> = before.chars().rev().take_while(char::is_ascii_digit).collect();
            digits.into_iter().rev().collect::<String>().parse::<u32>().ok()
        };
        let fixed = written.or_else(|| texts.iter().find_map(|text| whole_zloty(text))).or_else(weighed);
        return match (fixed, discount) {
            (Some(price), _) => format!("{which} za {price} zł"),
            (None, Some(value)) => format!("{which} {value}% taniej"),
            (None, None) => format!("{which} taniej"),
        };
    }
    if let Some(value) = discount {
        return format!("{value}% taniej");
    }
    if all.contains("gratis") {
        return "Gratis".into();
    }
    if all.contains("teraztaniej") {
        return "Teraz taniej".into();
    }
    if all.contains("supercena") {
        return "Supercena".into();
    }
    if all.contains("hitcenowy") {
        return "Hit cenowy".into();
    }
    String::new()
}

fn within(value: i64, expected: f64, tolerance: f64) -> bool {
    (value as f64 - expected).abs() <= (expected * tolerance).max(2.0)
}

fn verify(offer: &Offer) -> bool {
    let Some(price) = offer.price_cents else {
        return false;
    };
    let discounted = offer.regular_cents.zip(percent(&offer.label)).is_some_and(|(regular, off)| {
        !offer.label.starts_with("Drugi")
            && !offer.label.starts_with("Trzeci")
            && within(price, regular as f64 * (100 - off) as f64 / 100.0, 0.025)
    });
    let per_unit = decimal_price(offer.unit_price.split("zł").next().unwrap_or_default())
        .zip(amounts(&offer.title).last().copied())
        .is_some_and(|(unit, grams)| {
            let per = if offer.unit_price.contains("/100") { 100.0 } else { 1000.0 };
            within(price, unit as f64 * grams / per, 0.01)
        });
    discounted || per_unit
}

/// Grows the badge and headline of an offer into its tile on the page, up to
/// the neighbouring offers, so that the product photo beside them is included.
fn tile(own: Area, others: &[Area]) -> [f64; 4] {
    const STEP: f64 = 0.005;
    // Crowded pages have smaller tiles, so less of the neighbours is shown.
    let (max_width, max_height) = if others.len() > 3 { (0.4, 0.23) } else { (0.5, 0.3) };
    let mut area = own;
    loop {
        let mut grew = false;
        for side in 0..4 {
            let mut next = area;
            match side {
                0 => next.left = (next.left - STEP).max(0.0),
                1 => next.right = (next.right + STEP).min(1.0),
                2 => next.top = (next.top - STEP).max(0.0),
                _ => next.bottom = (next.bottom + STEP).min(1.0),
            }
            let (width, height) = (next.right - next.left, next.bottom - next.top);
            let changed = width > area.right - area.left || height > area.bottom - area.top;
            let fits = (side > 1 || width <= max_width) && (side < 2 || height <= max_height);
            let blocked = others.iter().any(|other| next.overlaps(*other) && !area.overlaps(*other));
            if changed && fits && !blocked {
                area = next;
                grew = true;
            }
        }
        if !grew {
            return [area.left, area.top, area.right - area.left, area.bottom - area.top];
        }
    }
}

/// A photo this far from an offer is not its product, in page heights.
const PHOTO_REACH: f64 = 0.09;

fn boxed(area: Area) -> [f64; 4] {
    [area.left, area.top, area.right - area.left, area.bottom - area.top]
}

fn size_of(area: Area) -> f64 {
    (area.right - area.left).max(0.0) * (area.bottom - area.top).max(0.0)
}

fn shared(a: Area, b: Area) -> f64 {
    size_of(Area {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    })
}

/// Whether this is the chain's own emblem, which stands out on many pages the
/// way a product does.
fn is_emblem(lines: &[Line], area: Area) -> bool {
    let inside: Vec<String> = lines
        .iter()
        .filter(|line| {
            let (x, y) = (line.x + line.w / 2.0, line.y + line.h / 2.0);
            (area.left..=area.right).contains(&x) && (area.top..=area.bottom).contains(&y)
        })
        .map(|line| line.text.trim().to_lowercase())
        .collect();
    let says = |words: &str| inside.iter().any(|text| text == words);
    // Anything larger holds products beside the emblem.
    size_of(area) < 0.2 && (says("biedronki") || says("codziennie") && says("niskie"))
}

/// The product photos among the things found standing out on the page: not
/// badges, captions or emblems, not specks and not backdrops.
fn product_photos(lines: &[Line], found: &[[f64; 4]]) -> Vec<Area> {
    // Badges and captions are flat boxes somewhat larger than their text.
    let printed: Vec<Area> = lines
        .iter()
        .filter(|line| is_badge(line) || is_boilerplate(line) && line.text.chars().any(char::is_alphabetic))
        .map(|line| {
            let area = Area::of(line);
            Area {
                left: area.left - 0.012,
                top: area.top - 0.006,
                right: area.right + 0.012,
                bottom: area.bottom + 0.006,
            }
        })
        .collect();
    found
        .iter()
        .map(|[left, top, width, height]| Area { left: *left, top: *top, right: left + width, bottom: top + height })
        .filter(|photo| {
            let size = size_of(*photo);
            let narrow = photo.right - photo.left < 0.04 || photo.bottom - photo.top < 0.025;
            // Overlapping captions are counted twice, which only errs towards
            // calling a box of text what it is.
            let text: f64 = printed.iter().map(|line| shared(*line, *photo)).sum();
            !narrow && (0.003..=0.3).contains(&size) && text < 0.5 * size && !is_emblem(lines, *photo)
        })
        .collect()
}

/// Whether a find is the products of several offers taken for one: it spans the
/// middle of two offers, and the same things were also found one by one.
fn is_run_together(photo: Area, offers: &[Area], photos: &[Area]) -> bool {
    let spans = |offer: &&Area| {
        let (x, y) = ((offer.left + offer.right) / 2.0, (offer.top + offer.bottom) / 2.0);
        (photo.left..=photo.right).contains(&x) && (photo.top..=photo.bottom).contains(&y)
    };
    let within =
        |other: &&Area| size_of(**other) < 0.7 * size_of(photo) && shared(**other, photo) > 0.8 * size_of(**other);
    offers.iter().filter(spans).count() >= 2 && photos.iter().filter(within).count() >= 2
}

/// For each offer, the box around its product photos, when any were found. Every
/// photo goes to the offer it is closest to, counted from the offer's badge and
/// name.
fn pictures(offers: &[Area], photos: &[Area]) -> Vec<Option<Area>> {
    let mut owned: Vec<Vec<(f64, Area)>> = vec![Vec::new(); offers.len()];
    for photo in photos.iter().filter(|photo| !is_run_together(**photo, offers, photos)) {
        let owner = offers
            .iter()
            .enumerate()
            .map(|(index, offer)| {
                let gap = offer.distance(*photo);
                // A photo wholly above an offer more often ends the one over it.
                let above = photo.bottom <= offer.top + 0.01;
                (index, gap, gap + if above { 0.025 } else { 0.0 })
            })
            .filter(|(_, gap, _)| *gap <= PHOTO_REACH)
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((index, _, cost)) = owner {
            owned[index].push((cost, *photo));
        }
    }
    owned
        .into_iter()
        .map(|mut found| {
            // Start from the closest, largest photo and add what stands by it,
            // such as the other flavours of the same product.
            found.sort_by(|a, b| a.0.total_cmp(&b.0).then(size_of(b.1).total_cmp(&size_of(a.1))));
            let mut area = found.first()?.1;
            let mut rest: Vec<Area> = found.into_iter().skip(1).map(|(_, photo)| photo).collect();
            while let Some(index) = rest.iter().position(|photo| {
                let joined = area.join(*photo);
                area.distance(*photo) <= 0.02 && joined.right - joined.left <= 0.7 && joined.bottom - joined.top <= 0.45
            }) {
                area = area.join(rest.swap_remove(index));
            }
            Some(area)
        })
        .collect()
}

/// Prices written beside "before the discount" or "outside the promotion",
/// for each badge and headline. A price goes to the closest offer only, and
/// never to one printed below it.
fn printed_prices(lines: &[Line], offers: &[(&Group, &Headline)]) -> Vec<Vec<i64>> {
    let marks = price_captions(lines);
    let mut found = vec![Vec::new(); offers.len()];
    for line in lines.iter().filter(|line| line.h < 0.022 || is_captioned_price(line, &marks)) {
        let own = Area::of(line);
        // The caption may be read in one line together with the price.
        let Some(price) = line.text.split_whitespace().last().and_then(captioned_price) else {
            continue;
        };
        if !marks.iter().any(|mark| mark.distance(own) <= 0.03) {
            continue;
        }
        // The caption left of the price is part of its box, and often reaches
        // much closer to the offer than the number does.
        let area = marks
            .iter()
            .filter(|mark| mark.distance(own) <= 0.015 && mark.left < own.left)
            .fold(own, |area, mark| area.join(*mark));
        let owner = offers
            .iter()
            .enumerate()
            .filter(|(_, (badge, headline))| own.top >= badge.area.top.min(headline.area.top) - 0.015)
            .filter_map(|(index, (badge, headline))| {
                let (to_headline, to_badge) = (headline.area.distance(area), badge.area.distance(area));
                (to_headline <= 0.07 || to_badge <= 0.05).then_some((index, to_headline.min(to_badge)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, _)) = owner {
            found[index].push(price);
        }
    }
    found
}

/// The price to show with an offer, and the price it is compared with. Deals on
/// further items ("1+1 gratis", "Drugi za 5 zł") show what one item costs. A
/// price that only holds when buying several says so in the label.
fn one_item(
    label: &mut String,
    texts: &[&str],
    price: Option<i64>,
    regular: Option<i64>,
) -> (Option<i64>, Option<i64>) {
    let free = label.ends_with("gratis") && label.contains('+');
    // With "gratis" the big price is an average over all items taken.
    if free && regular.is_some() {
        return (regular, None);
    }
    let further = label.starts_with("Drugi") || label.starts_with("Trzeci");
    if further && price.is_none() {
        return (regular, None);
    }
    // A big price on such a badge is what each item costs when buying all of
    // them, whether or not "Każda z …" could be read.
    let all = match label.split_once('+') {
        Some((buy, rest)) if free => buy
            .parse::<u32>()
            .ok()
            .zip(rest.split(' ').next().and_then(|n| n.parse().ok()))
            .map(|(a, b): (u32, u32)| a + b),
        _ => further.then(|| if label.starts_with("Trzeci") { 3 } else { 2 }),
    };
    let count = condition(texts).or_else(|| price.and(all));
    if let Some(count) = count {
        let note = format!("przy {count} szt.");
        *label = if label.is_empty() { note } else { format!("{label}, {note}") };
    }
    (price, regular.filter(|regular| price.is_none_or(|price| *regular > price)))
}

/// Where the captions of regular and earlier prices are.
fn price_captions(lines: &[Line]) -> Vec<Area> {
    lines
        .iter()
        .filter(|line| {
            let text = compact(&line.text);
            ["przedobnizk", "pozapromocj", "cenaza", "obnizka"].iter().any(|mark| text.contains(mark))
        })
        .map(Area::of)
        .collect()
}

/// A price with a comma beside such a caption. On pages with large print it is
/// as big as a badge.
fn is_captioned_price(line: &Line, captions: &[Area]) -> bool {
    line.text.contains(',')
        && decimal_price(&line.text).is_some()
        && captions.iter().any(|caption| caption.distance(Area::of(line)) <= 0.03)
}

/// Whether the page is headed as the online shop's own offer, which cannot be
/// had in a physical shop. "Zamów online" beside a single product is not that.
fn is_online_shop(lines: &[Line]) -> bool {
    lines.iter().any(|line| line.y < 0.2 && compact(&line.text).starts_with("sklepinternetowy"))
}

/// The offers on one page. `photos` are boxes around the things standing out on
/// it, which give each offer the picture of its product.
pub fn page(lines: &[Line], photos: &[[f64; 4]]) -> Vec<Offer> {
    if is_online_shop(lines) {
        return Vec::new();
    }
    let captions = price_captions(lines);
    let badge_lines =
        (0..lines.len()).filter(|i| is_badge(&lines[*i]) && !is_captioned_price(&lines[*i], &captions)).collect();
    let badges = group(lines, badge_lines, |group, line| {
        let area = group.area;
        let gap = line.y - area.bottom;
        area.shares_column(Area::of(line)) && gap < 0.038 && gap > -0.06
    });
    let headlines = headlines(lines);

    // Pair each badge with its headline, closest pairs first.
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (b, badge) in badges.iter().enumerate() {
        for (h, headline) in headlines.iter().enumerate() {
            let distance = badge.area.distance(headline.area);
            if distance <= REACH {
                // "Wszystkie …" is always the printed name, never text read
                // off the packaging beside it.
                let folded = fold(&headline.title);
                let range = folded.starts_with("wszystki") || folded.starts_with("wybrane ");
                let bonus = if headline.sized { 0.04 } else { 0.0 } + if range { 0.02 } else { 0.0 };
                // Names are printed under or beside their badge. One directly
                // above belongs to the badge over it.
                let above = headline.area.bottom <= badge.area.top + 0.005
                    && headline.area.left < badge.area.right
                    && badge.area.left < headline.area.right;
                let penalty = if above { 0.02 } else { 0.0 };
                pairs.push((distance + penalty - bonus, b, h));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut chosen = Vec::new();
    let mut used_badges = vec![false; badges.len()];
    let mut used_headlines = vec![false; headlines.len()];
    for (_, b, h) in pairs {
        if used_badges[b] || used_headlines[h] {
            continue;
        }
        used_badges[b] = true;
        used_headlines[h] = true;
        chosen.push((&badges[b], &headlines[h]));
    }
    let printed = printed_prices(lines, &chosen);

    let mut offers = Vec::new();
    let mut areas = Vec::new();
    for ((badge, headline), before) in chosen.into_iter().zip(printed) {
        let texts: Vec<&str> = badge.lines.iter().map(|index| lines[*index].text.as_str()).collect();
        let near = |line: &Line, area: Area, reach: f64| Area::of(line).distance(area) <= reach;
        let card = lines.iter().any(|line| {
            let text = compact(&line.text);
            (text.contains("zkarta") && near(line, badge.area, 0.07))
                || (text.contains("kartemb") && near(line, headline.area, 0.07))
        });

        let price_cents = badge.lines.iter().find_map(|index| badge_price(&lines[*index]));
        let mut label = label_of(&texts);
        // With several printed, the one the discount was worked out from wins,
        // otherwise the highest: that is the price without any promotion.
        let regular_cents = percent(&label)
            .zip(price_cents)
            .and_then(|(off, price)| {
                before
                    .iter()
                    .copied()
                    .find(|regular| within(price, *regular as f64 * (100 - off) as f64 / 100.0, 0.025))
            })
            .or_else(|| before.iter().copied().max());
        let big = price_cents;
        let (price_cents, regular_cents) = one_item(&mut label, &texts, price_cents, regular_cents);
        // A price taken from its caption can be for a kilogram, not a pack:
        // "Cena za 1 kg … 15,49" beside "1+1 opakowanie gratis".
        let weighed = price_cents.is_some()
            && price_cents != big
            && lines.iter().any(|line| {
                compact(&line.text).contains("cenaza1kg")
                    && (near(line, badge.area, 0.03) || near(line, headline.area, 0.03))
            });
        if weighed {
            label.push_str(", za 1 kg");
        }

        let mut offer = Offer {
            title: headline.title.clone(),
            price_cents,
            regular_cents,
            label,
            unit_price: headline.unit_price.clone(),
            card,
            verified: false,
            crop: [0.0; 4],
            area: [0.0; 4],
            badge: boxed(badge.area),
            headline: boxed(headline.area),
        };
        // A badge that is neither a price nor an offer says nothing.
        if offer.price_cents.is_none() && offer.label.is_empty() {
            continue;
        }
        offer.verified = verify(&offer);
        offers.push(offer);
        areas.push(badge.area.join(headline.area));
    }
    let found = pictures(&areas, &product_photos(lines, photos));
    for (index, (offer, picture)) in offers.iter_mut().zip(found).enumerate() {
        let others: Vec<Area> = areas.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, area)| *area).collect();
        let around = tile(areas[index], &others);
        // Without a photo the picture is the offer's tile of the page.
        offer.crop = picture.map_or(around, |photo| {
            const MARGIN: f64 = 0.006;
            boxed(Area {
                left: (photo.left - MARGIN).max(0.0),
                top: (photo.top - MARGIN).max(0.0),
                right: (photo.right + MARGIN).min(1.0),
                bottom: (photo.bottom + MARGIN).min(1.0),
            })
        });
        offer.area = boxed(picture.map_or(areas[index], |photo| areas[index].join(photo)));
    }
    offers
}
