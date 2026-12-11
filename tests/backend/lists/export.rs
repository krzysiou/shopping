use shopping_lib::lists::{
    export::{file_name, text},
    store::{ItemOffer, ListItem, ShoppingList},
};

fn item(name: &str, category: &str) -> ListItem {
    ListItem {
        id: 1,
        name: name.into(),
        category: category.into(),
        picture: String::new(),
        quantity: 1,
        note: String::new(),
        checked: false,
        offer: None,
    }
}

#[test]
fn writes_a_list_grouped_by_category() {
    let mut milk = item("Mleko 3,2%", "dairy");
    milk.quantity = 2;
    milk.note = "bez laktozy".into();
    milk.offer = Some(ItemOffer {
        label: "2+2 gratis".into(),
        price_cents: Some(349),
        card: true,
        valid_from: Some("2026-12-07".into()),
        upcoming: true,
        ..ItemOffer::default()
    });
    let mut ham = item("Szynka", "meat");
    ham.offer = Some(ItemOffer {
        price_cents: Some(999),
        expired: true,
        ..ItemOffer::default()
    });
    let mut oranges = item("Pomarańcze", "produce");
    oranges.offer = Some(ItemOffer {
        price_cents: Some(349),
        valid_from: Some("2026-12-06".into()),
        valid_to: Some("2026-12-06".into()),
        ..ItemOffer::default()
    });
    let mut bread = item("Chleb", "bakery");
    bread.checked = true;
    let list = ShoppingList {
        id: 1,
        name: "Sobota".into(),
        updated_at: String::new(),
        items: vec![oranges, milk, ham, bread],
    };

    assert_eq!(
        text(&list, "pl"),
        "🛒 Sobota\n\nWARZYWA I OWOCE\n☐ Pomarańcze — 🏷 3,49 zł, promocja, tylko 6.12\n\nNABIAŁ I JAJKA\n☐ 2× Mleko 3,2% (bez laktozy) — 🏷 3,49 zł, 2+2 gratis, od 7.12\n\nMIĘSO I RYBY\n☐ Szynka\n\nKUPIONE\n☑ Chleb\n"
    );
}

#[test]
fn makes_safe_file_names() {
    assert_eq!(
        file_name("Zakupy: piątek/sobota"),
        "Zakupy piątek sobota.txt"
    );
    assert_eq!(file_name("../.."), "Shopping.txt");
}
