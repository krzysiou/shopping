//! Combines several readings of one page into one. Text recognition misses or
//! misreads different lines at different magnifications, so a line is taken
//! from whichever readings agree on it.

use std::collections::HashMap;

use crate::promo::ocr::Line;

/// How many of the other readings must see a line that the first one missed.
const SUPPORT: usize = 2;

const POLISH: &str = "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ";

/// Every place where text was seen, with what each reading made of it.
struct Seen {
    place: Line,
    texts: Vec<String>,
    /// Which readings saw it, by index.
    readings: Vec<usize>,
}

fn overlap(a: &Line, b: &Line) -> f64 {
    let width = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let height = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    width.max(0.0) * height.max(0.0)
}

fn same_place(a: &Line, b: &Line) -> bool {
    let shared = overlap(a, b);
    shared > 0.6 * (a.w * a.h + b.w * b.h - shared)
}

/// A word without the marks recognition tends to lose or invent, so that
/// different spellings of it can be compared.
fn skeleton(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        // Lowercasing a dotted capital I leaves its dot behind.
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'ą' | 'ä' | 'å' | 'á' => 'a',
            'ć' | 'č' => 'c',
            'ę' | 'é' | 'è' | 'ě' => 'e',
            'í' => 'i',
            // A crossed l is most often mistaken for a t.
            'ł' | 'l' => 't',
            'ń' | 'ň' => 'n',
            'ó' | 'ö' | 'ő' => 'o',
            'ś' | 'š' | 'ş' => 's',
            'ú' | 'ů' | 'ü' | 'ű' => 'u',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .collect()
}

/// Higher for a spelling with Polish letters, lower for one with foreign marks.
fn quality(word: &str) -> i32 {
    word.chars()
        .map(|c| match c {
            c if POLISH.contains(c) => 1,
            c if c.is_alphabetic() && !c.is_ascii() => -1,
            _ => 0,
        })
        .sum()
}

/// The text most readings agree on, preferring the first, with each word in its
/// best spelling.
fn agreed(texts: &[String]) -> String {
    let bare = |text: &str| text.replace(' ', "");
    let mut votes: HashMap<String, usize> = HashMap::new();
    for text in texts {
        *votes.entry(bare(text)).or_default() += 1;
    }
    let most = votes.values().copied().max().unwrap_or(0);
    let mut chosen = &texts[0];
    if most >= 2 && most > votes[&bare(chosen)] {
        chosen = texts.iter().find(|text| votes[&bare(text)] == most).unwrap_or(chosen);
    }
    let words: Vec<&str> = texts.iter().flat_map(|text| text.split_whitespace()).collect();
    let seen = |word: &str| words.iter().filter(|other| **other == word).count();
    chosen
        .split_whitespace()
        .map(|word| {
            let key = skeleton(word);
            // A better spelling must be seen as often: a single reading also
            // invents marks, such as "Mlęczna".
            words
                .iter()
                .filter(|other| skeleton(other) == key && seen(other) >= seen(word))
                .fold(word, |best, other| if quality(other) > quality(best) { other } else { best })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Merges readings of the same page. The first is the base: its lines are kept,
/// and lines it missed are added when enough other readings see them.
pub fn merge(readings: Vec<Vec<Line>>) -> Vec<Line> {
    let mut seen: Vec<Seen> = Vec::new();
    for (index, reading) in readings.into_iter().enumerate() {
        for line in reading {
            match seen.iter_mut().find(|s| !s.readings.contains(&index) && same_place(&s.place, &line)) {
                Some(found) => {
                    found.texts.push(line.text);
                    found.readings.push(index);
                }
                None => seen.push(Seen { texts: vec![line.text.clone()], place: line, readings: vec![index] }),
            }
        }
    }

    let (mut kept, mut spare): (Vec<Seen>, Vec<Seen>) = seen.into_iter().partition(|s| s.readings.contains(&0));
    spare.retain(|s| s.readings.len() >= SUPPORT);
    spare.sort_by_key(|s| std::cmp::Reverse(s.readings.len()));
    for candidate in spare {
        let a = &candidate.place;
        let covers = |other: &Seen| {
            let b = &other.place;
            overlap(a, b) > 0.2 * (a.w * a.h).min(b.w * b.h)
        };
        // A line only the base reading saw gives way to one the others agree on.
        let doubtful = |other: &Seen| other.readings == [0];
        if kept.iter().filter(|k| covers(k)).all(doubtful) {
            kept.retain(|k| !covers(k));
            kept.push(candidate);
        }
    }

    kept.into_iter().map(|s| Line { text: agreed(&s.texts), ..s.place }).collect()
}
