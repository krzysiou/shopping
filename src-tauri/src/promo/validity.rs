//! When each offer on a page runs. A banner dates everything under it, such as
//! "TYLKO W NIEDZIELĘ 6.12" over one row of a page, and a small note dates the
//! offer it is printed with, such as "OFERTA OD 30.11 DO 2.12".

use chrono::NaiveDate;

use crate::promo::{
    leaflet,
    ocr::Line,
    offers::{Offer, ASPECT},
    text::fold,
};

/// A first and last day, either of which may be unknown.
pub type Period = (Option<NaiveDate>, Option<NaiveDate>);

/// How far a note may be from the offer it dates, in page heights.
const NOTE_REACH: f64 = 0.06;
/// A "dostępny od" sticker is set anywhere over the product, further off.
const STICKER_REACH: f64 = 0.16;

const DAYS: [&str; 17] = [
    "poniedzialek",
    "poniedzialku",
    "wtorek",
    "wtorku",
    "sroda",
    "srode",
    "srody",
    "czwartek",
    "czwartku",
    "piatek",
    "piatku",
    "sobota",
    "sobote",
    "soboty",
    "niedziela",
    "niedziele",
    "niedzieli",
];

/// Words that may stand beside the dates. Anything else means the line is
/// about something other than when an offer runs.
const FILLERS: [&str; 13] = [
    "oferta",
    "wazna",
    "dostepny",
    "dostepna",
    "dostepne",
    "w",
    "we",
    "r",
    "od",
    "do",
    "tylko",
    "wyczerpania",
    "zapasow",
];

#[derive(Debug, PartialEq)]
enum Token<'a> {
    Date(u32, u32),
    /// The "3" of "3-10.12".
    Day(u32),
    Dash,
    Word(&'a str),
}

/// `6.12`, with or without a year.
fn date_token(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.trim_end_matches('.').split('.');
    let (day, month) = (parts.next()?, parts.next()?);
    let year = parts.next();
    let digits =
        |part: &str, lengths: &[usize]| lengths.contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(day, &[1, 2]) || !digits(month, &[2]) || year.is_some_and(|year| !digits(year, &[2, 4])) {
        return None;
    }
    let (day, month) = (day.parse().ok()?, month.parse().ok()?);
    (parts.next().is_none() && (1..=31).contains(&day) && (1..=12).contains(&month)).then_some((day, month))
}

/// The folded text with dashes and glued words set apart.
fn spaced(text: &str) -> String {
    let mut out = String::new();
    let mut previous = ' ';
    for c in fold(text).chars() {
        match c {
            '-' | '–' | '—' => out.push_str(" - "),
            '*' | ':' | '!' | ',' => out.push(' '),
            c => {
                if (c.is_ascii_digit() && previous.is_alphabetic()) || (c.is_alphabetic() && previous.is_ascii_digit())
                {
                    out.push(' ');
                }
                out.push(c);
            }
        }
        previous = c;
    }
    out
}

/// The words of a line that holds nothing but dates and words about them.
fn tokens(spaced: &str) -> Option<Vec<Token<'_>>> {
    let words: Vec<&str> = spaced.split_whitespace().collect();
    words
        .iter()
        .enumerate()
        .map(|(index, word)| {
            if let Some((day, month)) = date_token(word) {
                return Some(Token::Date(day, month));
            }
            let bare = word.trim_end_matches('.');
            if *word == "-" {
                Some(Token::Dash)
            } else if DAYS.contains(&bare) || FILLERS.contains(&bare) {
                Some(Token::Word(bare))
            } else if words.get(index + 1) == Some(&"-") && bare.len() <= 2 {
                bare.parse().ok().filter(|day| (1..=31).contains(day)).map(Token::Day)
            } else {
                None
            }
        })
        .collect()
}

/// The period a line states, if that is all it says.
fn period(tokens: &[Token], today: NaiveDate) -> Option<Period> {
    let on = |day: u32, month: u32| leaflet::nearest(day, month, today);
    let dates: Vec<(usize, u32, u32)> = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| match token {
            Token::Date(day, month) => Some((index, *day, *month)),
            _ => None,
        })
        .collect();
    let first_day = tokens.iter().find_map(|token| match token {
        Token::Day(day) => Some(*day),
        _ => None,
    });
    match (first_day, dates.as_slice()) {
        (Some(day), [(_, to_day, month)]) => range(on(day, *month)?, on(*to_day, *month)?),
        (None, [(start, from_day, from_month), (end, to_day, to_month)]) => {
            let joined = tokens[*start..*end].iter().any(|t| matches!(t, Token::Dash | Token::Word("do")));
            joined.then(|| range(on(*from_day, *from_month)?, on(*to_day, *to_month)?)).flatten()
        }
        (None, [(at, day, month)]) => {
            let date = on(*day, *month)?;
            let names_day = tokens.iter().any(|token| matches!(token, Token::Word(word) if DAYS.contains(word)));
            if tokens[..*at].contains(&Token::Word("od")) {
                Some((Some(date), None))
            } else if tokens[..*at].contains(&Token::Word("do")) {
                Some((None, Some(date)))
            } else {
                (tokens.contains(&Token::Word("tylko")) || names_day).then_some((Some(date), Some(date)))
            }
        }
        _ => None,
    }
}

fn range(from: NaiveDate, to: NaiveDate) -> Option<Period> {
    (from <= to && (to - from).num_days() <= 120).then_some((Some(from), Some(to)))
}

/// A printed statement of when something runs.
struct Mark {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    period: Period,
    /// A heading over part of the page, not a note beside one offer.
    banner: bool,
    /// How far off the offer it dates may be printed.
    reach: f64,
}

impl Mark {
    fn distance(&self, [x, y, width, height]: [f64; 4]) -> f64 {
        let dx = (self.left - (x + width)).max(x - self.right).max(0.0) * ASPECT;
        let dy = (self.top - (y + height)).max(y - self.bottom).max(0.0);
        dx.hypot(dy)
    }

    /// Which half of the page the mark lies in: -1, 1, or 0 for across both.
    fn half(&self) -> i8 {
        if self.right <= 0.52 {
            -1
        } else if self.left >= 0.48 {
            1
        } else {
            0
        }
    }
}

fn mark(lines: &[&Line], text: &str, today: NaiveDate) -> Option<Mark> {
    let tokens = tokens(text)?;
    let period = period(&tokens, today)?;
    let left = lines.iter().map(|line| line.x).fold(1.0, f64::min);
    let right = lines.iter().map(|line| line.x + line.w).fold(0.0, f64::max);
    let top = lines.iter().map(|line| line.y).fold(1.0, f64::min);
    let bottom = lines.iter().map(|line| line.y + line.h).fold(0.0, f64::max);
    let (height, width) = (lines[0].h, right - left);
    let names_day = tokens.iter().any(|token| matches!(token, Token::Word(word) if DAYS.contains(word)));
    let banner = (names_day && height >= 0.0125) || width >= 0.4 || (height >= 0.018 && width >= 0.2);
    // A weekday alone beside a small date is about something else, such as
    // the day a voucher can be used.
    let one_day = period.0 == period.1;
    let says_so = !one_day || tokens.contains(&Token::Word("tylko"));
    let sticker = tokens.iter().any(|token| matches!(token, Token::Word(word) if word.starts_with("dostepn")));
    let reach = if sticker { STICKER_REACH } else { NOTE_REACH };
    (banner || says_so).then_some(Mark { left, top, right, bottom, period, banner, reach })
}

/// Every statement of dates on a page, including those printed over two lines
/// such as "TYLKO W CZWARTEK" above "3.12".
fn marks(lines: &[Line], today: NaiveDate) -> Vec<Mark> {
    let texts: Vec<String> = lines.iter().map(|line| spaced(&line.text)).collect();
    let dated = |text: &str| text.split_whitespace().any(|word| date_token(word).is_some());
    let mut used = vec![false; lines.len()];
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        // Words waiting for their date on the line below.
        if dated(&texts[index]) || !tokens(&texts[index]).is_some_and(|tokens| !tokens.is_empty()) {
            continue;
        }
        let below = (0..lines.len()).find(|other| {
            let next = &lines[*other];
            let gap = next.y - (line.y + line.h);
            next.y > line.y
                && (-0.025..0.02).contains(&gap)
                && next.x < line.x + line.w
                && line.x < next.x + next.w
                && dated(&texts[*other])
        });
        if let Some(below) = below {
            let joined = format!("{} {}", texts[index], texts[below]);
            if let Some(mark) = mark(&[line, &lines[below]], &joined, today) {
                used[below] = true;
                found.push(mark);
            }
        }
    }
    for (index, line) in lines.iter().enumerate() {
        if !used[index] && dated(&texts[index]) {
            found.extend(mark(&[line], &texts[index], today));
        }
    }
    found
}

/// The dates a page as a whole states: its banners, or failing those whatever
/// range is printed on it.
pub fn printed(lines: &[Line], today: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let banners = marks(lines, today)
        .into_iter()
        .filter(|mark| mark.banner)
        .filter_map(|mark| Some((mark.period.0?, mark.period.1?)))
        .reduce(|(first, last), (from, to)| (first.min(from), last.max(to)));
    banners.or_else(|| leaflet::page_range(lines.iter().map(|line| line.text.as_str()), today))
}

/// Fills in the end an open period leaves out.
fn closed(period: Period, around: Period) -> Period {
    let from = period.0.or(around.0);
    let to = period.1.or_else(|| match (from, around.1) {
        (Some(from), Some(to)) if to < from => Some(leaflet::assumed_end(from)),
        (Some(from), None) => Some(leaflet::assumed_end(from)),
        (_, to) => to,
    });
    (from, to)
}

/// When each of a page's offers runs. `page` and `leaflet` are the dates to
/// fall back on.
pub fn periods(lines: &[Line], offers: &[Offer], today: NaiveDate, page: Period, leaflet: Period) -> Vec<Period> {
    let (banners, notes): (Vec<Mark>, Vec<Mark>) = marks(lines, today).into_iter().partition(|mark| mark.banner);
    // A banner within one half, away from the page's edge or beside another,
    // covers that half alone.
    let column = |banner: &Mark| {
        let half = banner.half();
        let edge = if half < 0 { banner.left } else { 1.0 - banner.right };
        let paired = banners.iter().any(|other| other.half() == -half && (other.top - banner.top).abs() < 0.04);
        (half != 0 && banner.top > 0.12 && (edge > 0.12 || paired)).then_some(half)
    };

    // Each note dates the one offer it is nearest to.
    let mut noted: Vec<Option<(f64, Period)>> = vec![None; offers.len()];
    for note in &notes {
        // The picture counts too, but less than the price and the name.
        let from = |offer: &Offer| {
            note.distance(offer.badge).min(note.distance(offer.headline) + 0.01).min(note.distance(offer.area) + 0.02)
        };
        let nearest =
            offers.iter().enumerate().map(|(index, offer)| (from(offer), index)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((distance, index)) = nearest.filter(|(distance, _)| *distance <= note.reach) {
            if noted[index].is_none_or(|(known, _)| distance < known) {
                noted[index] = Some((distance, note.period));
            }
        }
    }

    offers
        .iter()
        .zip(noted)
        .map(|(offer, note)| {
            let [x, y, width, height] = offer.badge;
            let (centre, middle) = (x + width / 2.0, y + height / 2.0);
            let section = banners
                .iter()
                .filter(|banner| banner.bottom <= middle)
                .filter(|banner| column(banner).is_none_or(|half| (centre < 0.5) == (half < 0)))
                .max_by(|a, b| a.top.total_cmp(&b.top));
            let around = match section {
                Some(banner) => closed(banner.period, page),
                // Above the first banner the page's dates are not known.
                None if !banners.is_empty() => leaflet,
                None => page,
            };
            note.map_or(around, |(_, period)| closed(period, around))
        })
        .collect()
}
