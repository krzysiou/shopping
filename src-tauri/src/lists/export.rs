use crate::{
    lists::store::{ListItem, ShoppingList},
    promo::category,
};

struct Words {
    promo: &'static str,
    from: &'static str,
    only: &'static str,
    done: &'static str,
    categories: [&'static str; 15],
}

fn words(language: &str) -> Words {
    // The categories follow the order of `promo::category::CATEGORIES`.
    if language == "pl" {
        Words {
            promo: "promocja",
            from: "od",
            only: "tylko",
            done: "Kupione",
            categories: [
                "Warzywa i owoce",
                "Pieczywo",
                "Nabiał i jajka",
                "Mięso i ryby",
                "Mrożonki i dania",
                "Spiżarnia",
                "Słodycze i przekąski",
                "Napoje",
                "Kosmetyki i higiena",
                "Dom",
                "Dla dziecka",
                "Dla zwierząt",
                "Odzież",
                "Zabawki i dekoracje",
                "Inne",
            ],
        }
    } else {
        Words {
            promo: "on sale",
            from: "from",
            only: "only on",
            done: "Already bought",
            categories: [
                "Fruit & vegetables",
                "Bakery",
                "Dairy & eggs",
                "Meat & fish",
                "Frozen & ready meals",
                "Pantry",
                "Sweets & snacks",
                "Drinks",
                "Health & beauty",
                "Household",
                "Baby",
                "Pets",
                "Clothing",
                "Toys & decorations",
                "Other",
            ],
        }
    }
}

/// `2026-12-07` as `7.12`.
fn short_date(date: &str) -> String {
    let mut parts = date.split('-').skip(1).map(|part| part.trim_start_matches('0'));
    match (parts.next(), parts.next()) {
        (Some(month), Some(day)) => format!("{day}.{month:0>2}"),
        _ => date.to_string(),
    }
}

/// 849 as "8,49 zł, ".
fn price(cents: i64) -> String {
    format!("{},{:02} zł, ", cents / 100, cents % 100)
}

fn line(item: &ListItem, words: &Words) -> String {
    let mut line = format!("{} ", if item.checked { "☑" } else { "☐" });
    if item.quantity > 1 {
        line.push_str(&format!("{}× ", item.quantity));
    }
    line.push_str(&item.name);
    if !item.note.is_empty() {
        line.push_str(&format!(" ({})", item.note));
    }
    // An offer that has ended would only mislead in the shop.
    if let Some(offer) = item.offer.as_ref().filter(|offer| !offer.expired) {
        let label = if offer.label.is_empty() { words.promo } else { offer.label.as_str() };
        line.push_str(&format!(" — 🏷 {}{label}", offer.price_cents.map(price).unwrap_or_default()));
        // A single day is always said: the next day the price is gone.
        let one_day = offer.valid_from.as_deref().filter(|from| offer.valid_to.as_deref() == Some(*from));
        if let Some(date) = one_day {
            line.push_str(&format!(", {} {}", words.only, short_date(date)));
        } else if let Some(date) = offer.valid_from.as_deref().filter(|_| offer.upcoming) {
            line.push_str(&format!(", {} {}", words.from, short_date(date)));
        }
    }
    line
}

/// The list as plain text, grouped by category, that reads well on a phone.
pub fn text(list: &ShoppingList, language: &str) -> String {
    let words = words(language);
    let mut out = format!("🛒 {}\n", list.name);
    let mut aisle: Option<usize> = None;

    // Items arrive ordered by category.
    for item in list.items.iter().filter(|item| !item.checked) {
        let own = category::position(&item.category);
        if aisle != Some(own) {
            aisle = Some(own);
            out.push_str(&format!("\n{}\n", words.categories[own].to_uppercase()));
        }
        out.push_str(&line(item, &words));
        out.push('\n');
    }

    let done: Vec<&ListItem> = list.items.iter().filter(|item| item.checked).collect();
    if !done.is_empty() {
        out.push_str(&format!("\n{}\n", words.done.to_uppercase()));
        for item in done {
            out.push_str(&line(item, &words));
            out.push('\n');
        }
    }
    out
}

/// A safe file name for the list.
pub fn file_name(list_name: &str) -> String {
    let cleaned: String = list_name
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { ' ' })
        .collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    // A leading dot would hide the file, and dots alone are not a name.
    let cleaned: String = cleaned.trim_start_matches(['.', ' ']).chars().take(60).collect();
    let stem = if cleaned.trim().is_empty() { "Shopping" } else { cleaned.trim() };
    format!("{stem}.txt")
}
