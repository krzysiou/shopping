//! Runs against a real private MySQL server in a temporary folder.

use mysql::prelude::Queryable;
use shopping_lib::{
    lists::store::{self as lists, ItemPatch},
    promo::{
        offers::Offer,
        store::{self as promo, NewLeaflet, NewOffer, NewPage, OfferFilter, StoredPage},
    },
    storage::{db::Db, server::MysqlServer, settings},
};

#[test]
fn stores_catalogue_offers_lists_and_settings() {
    // A short path: Unix socket names are limited to about 100 bytes.
    let temp = tempfile::Builder::new()
        .prefix("tc")
        .tempdir_in("/tmp")
        .unwrap();
    let server = MysqlServer::start(temp.path()).expect("MySQL starts");
    let db = Db::open(server.socket()).expect("database opens");

    let saved = settings::save(
        &db,
        settings::Settings {
            theme: "dark".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(settings::load(&db).unwrap().theme, saved.theme);

    let leaflet = NewLeaflet {
        uuid: "00000000-0000-0000-0000-000000000001".into(),
        title: "Gazetka".into(),
        url: "https://www.biedronka.pl/pl/press".into(),
        valid_from: Some("2000-01-01".into()),
        valid_to: Some("2999-01-01".into()),
        position: 0,
    };
    let offer = Offer {
        title: "Ser żółty".into(),
        price_cents: Some(399),
        label: "35% taniej".into(),
        area: [0.1, 0.2, 0.5, 0.3],
        ..Offer::default()
    };
    let page = NewPage {
        page: 1,
        image_url: "https://images.biedronka.cloud/1.png".into(),
        reading: StoredPage {
            current: true,
            ..StoredPage::default()
        },
        offers: vec![NewOffer {
            offer,
            picture: "0123456789abcdef.jpg".into(),
            valid_from: None,
            valid_to: None,
        }],
        valid_from: leaflet.valid_from.clone(),
        valid_to: leaflet.valid_to.clone(),
    };
    promo::save_leaflet(&db, &leaflet, &[page]).unwrap();

    // Text stored by an earlier version of recognition is read again.
    let current =
        |db: &Db| promo::read_pages(db).unwrap()["https://images.biedronka.cloud/1.png"].current;
    assert!(current(&db));
    db.conn()
        .unwrap()
        .query_drop("UPDATE leaflet_pages SET ocr = '[]'")
        .unwrap();
    assert!(!current(&db));

    // Search ignores Polish letters; offers are counted by category.
    let find = |search: &str, category: &str| {
        let filter = OfferFilter {
            search: search.into(),
            category: category.into(),
            limit: 10,
            ..Default::default()
        };
        promo::search_offers(&db, &filter).unwrap()
    };
    assert_eq!(find("zolty", "").total, 1);
    assert_eq!(find("100%", "").total, 0);
    assert_eq!(find("", "drinks").total, 0);
    assert_eq!(find("", "drinks").categories[0].key, "dairy");
    let offers = find("", "dairy");
    assert_eq!(offers.items[0].category, "dairy");
    assert_eq!(offers.items[0].picture, "0123456789abcdef.jpg");
    assert_eq!(offers.items[0].area, [0.1, 0.2, 0.5, 0.3]);
    assert!(promo::pictures(&db)
        .unwrap()
        .contains("0123456789abcdef.jpg"));
    assert_eq!(promo::pages(&db, &leaflet.uuid).unwrap()[0].offers.len(), 1);
    assert_eq!(promo::list(&db).unwrap()[0].offer_count, 1);

    // The same deal printed twice is listed once, with the fuller reading.
    let mut vague = offers.items[0].clone();
    vague.price_cents = None;
    let merged = promo::distinct(vec![vague.clone(), offers.items[0].clone()]);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].price_cents, Some(399));
    vague.label = "1+1 gratis".into();
    assert_eq!(
        promo::distinct(vec![vague, offers.items[0].clone()]).len(),
        2
    );

    let list = lists::create(&db, "  Sobota  ").unwrap();
    lists::add_offer(&db, list, &offers.items[0], 1).unwrap();
    lists::add_offer(&db, list, &offers.items[0], 1).unwrap();
    lists::add_custom(&db, list, "Chleb").unwrap();
    let stored = lists::get(&db, list).unwrap();
    assert_eq!(stored.name, "Sobota");
    // Items come in the order a shop is walked: bakery before dairy.
    let names: Vec<&str> = stored.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["Chleb", "Ser żółty"]);
    assert!(stored.items[0].offer.is_none());
    let cheese = &stored.items[1];
    assert_eq!((cheese.quantity, cheese.category.as_str()), (2, "dairy"));
    assert_eq!(cheese.picture, "0123456789abcdef.jpg");
    // The offer is read from the current leaflets while it is in them.
    let current = cheese.offer.clone().unwrap();
    assert_eq!(current.price_cents, Some(399));
    assert_eq!(current.page, Some(1));
    assert_eq!(lists::all(&db).unwrap()[0].promo_count, 1);

    // A removed item can be put back as it was.
    lists::delete_item(&db, cheese.id).unwrap();
    lists::restore(&db, list, cheese).unwrap();
    assert_eq!(lists::get(&db, list).unwrap().items.len(), 2);

    // Once the leaflet is gone the item keeps its price and picture.
    promo::keep_only(&db, &["other".to_string()]).unwrap();
    let kept = lists::get(&db, list).unwrap().items.remove(1);
    let remembered = kept.offer.unwrap();
    assert_eq!(remembered.price_cents, Some(399));
    assert_eq!(remembered.page, None);
    assert!(!remembered.expired);
    assert_eq!(remembered.valid_from.as_deref(), Some("2000-01-01"));
    assert_eq!(remembered.valid_to.as_deref(), Some("2999-01-01"));
    assert_eq!(lists::pictures(&db).unwrap(), ["0123456789abcdef.jpg"]);

    let first = lists::get(&db, list).unwrap().items[0].id;
    lists::update_item(
        &db,
        first,
        &ItemPatch {
            checked: Some(true),
            quantity: Some(5000),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(lists::all(&db).unwrap()[0].checked_count, 1);
    let copy = lists::duplicate(&db, list, "Kopia").unwrap();
    assert!(lists::get(&db, copy)
        .unwrap()
        .items
        .iter()
        .all(|item| !item.checked));
    lists::clear_checked(&db, list).unwrap();
    assert_eq!(lists::get(&db, list).unwrap().items.len(), 1);
    lists::delete(&db, list).unwrap();
    assert!(lists::get(&db, list).is_err());

    // An offer for one day runs on that day only, whatever its page says.
    let one_day = |day: &str| NewPage {
        page: 1,
        image_url: "https://images.biedronka.cloud/2.png".into(),
        reading: StoredPage::default(),
        offers: vec![NewOffer {
            offer: Offer {
                title: "Pomarańcze".into(),
                price_cents: Some(349),
                ..Offer::default()
            },
            picture: "fedcba9876543210.jpg".into(),
            valid_from: Some(day.into()),
            valid_to: Some(day.into()),
        }],
        valid_from: Some("2000-01-01".into()),
        valid_to: Some("2999-01-01".into()),
    };
    promo::save_leaflet(&db, &leaflet, &[one_day("2998-06-06")]).unwrap();
    let sunday = find("pomarancze", "").items.remove(0);
    assert_eq!(sunday.valid_from.as_deref(), Some("2998-06-06"));
    assert_eq!(sunday.valid_to.as_deref(), Some("2998-06-06"));
    assert!(sunday.upcoming);
    let later = lists::create(&db, "Niedziela").unwrap();
    lists::add_offer(&db, later, &sunday, 1).unwrap();
    // Gone the day after, and the list still says which day it was.
    promo::save_leaflet(&db, &leaflet, &[one_day("2000-06-06")]).unwrap();
    assert_eq!(find("pomarancze", "").total, 0);
    promo::keep_only(&db, &["other".to_string()]).unwrap();
    let kept = lists::get(&db, later).unwrap().items.remove(0);
    let remembered = kept.offer.unwrap();
    assert_eq!(remembered.valid_from.as_deref(), Some("2998-06-06"));
    assert!(remembered.upcoming);

    drop(db);
    server.stop();
}
