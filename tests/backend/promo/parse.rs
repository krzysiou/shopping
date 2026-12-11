use chrono::NaiveDate;
use shopping_lib::promo::{
    leaflet,
    ocr::Line,
    offers::{self, Offer},
};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("date")
}

fn line(x: f64, y: f64, w: f64, h: f64, text: &str) -> Line {
    Line {
        x,
        y,
        w,
        h,
        text: text.into(),
    }
}

#[test]
fn lists_grocery_leaflets_only() {
    let html = r##"
        <a href="https://www.biedronka.pl/pl/press,id,aaa,title,tani-weekend-od-04-12#page=1">a</a>
        <a href="https://www.biedronka.pl/pl/press,id,aaa,title,tani-weekend-od-04-12">again</a>
        <a href="https://www.biedronka.pl/pl/press,id,bbb,title,home-od-5-12">home</a>
        <a href="https://www.biedronka.pl/pl/pressadult,id,ccc,title,czas-na-toast">alcohol</a>
    "##;
    let links = leaflet::links(html);

    assert_eq!(links.len(), 1);
    assert_eq!(links[0].slug, "tani-weekend-od-04-12");
}

#[test]
fn reads_the_viewer_id_title_and_page_images() {
    let html = r#"<title>Tani weekend od 04.12 - Gazetka - Biedronka.pl</title>
        <script>window.galleryLeaflet.init("9a089666-467b-4e8d-ac84-b9e26b7e0df5");</script>"#;
    assert_eq!(
        leaflet::uuid(html).as_deref(),
        Some("9a089666-467b-4e8d-ac84-b9e26b7e0df5")
    );
    assert_eq!(
        leaflet::title(html).as_deref(),
        Some("Tani weekend od 04.12")
    );

    let json = r#"{"images_desktop":[{"page":1,"images":["b","c"]},{"page":0,"images":["","a"]}]}"#;
    assert_eq!(leaflet::page_images(json), ["a", "b", "c"]);
}

#[test]
fn works_out_validity_dates_across_new_year() {
    let today = date(2026, 12, 29);
    assert_eq!(
        leaflet::start_from_slug("oferta-od-3-01", today),
        Some(date(2027, 1, 3))
    );
    assert_eq!(
        leaflet::range_in_text("CZWARTEK - ŚRODA 31.12-6.01", today),
        Some((date(2026, 12, 31), date(2027, 1, 6)))
    );
    assert_eq!(leaflet::range_in_text("Cena 3,12-6,12", today), None);

    // A cover dates each offer instead of the page.
    let banners = ["OFERTA", "OD 3.12 DO 6.12", "OD 4.12 DO 6.12"];
    assert_eq!(
        leaflet::page_range(banners.into_iter(), date(2026, 12, 5)),
        Some((date(2026, 12, 3), date(2026, 12, 6)))
    );
}

#[test]
fn builds_an_offer_with_its_regular_price() {
    let lines = [
        line(0.08, 0.07, 0.06, 0.012, "Z KARTĄ"),
        line(0.08, 0.12, 0.16, 0.020, "52% TANIEJ"),
        line(0.11, 0.17, 0.11, 0.044, "849"),
        line(0.26, 0.07, 0.19, 0.019, "Twaróg sernikowy"),
        line(0.26, 0.09, 0.15, 0.015, "Président, 1 kg"),
        line(0.27, 0.11, 0.08, 0.009, "Cenaza 1 szt."),
        line(0.27, 0.12, 0.10, 0.013, "przed obniżką/"),
        line(0.38, 0.12, 0.05, 0.015, "17,79"),
        line(0.26, 0.15, 0.22, 0.013, "Limit dzienny 3 szt. na kartę MB."),
    ];

    let found = offers::page(&lines, &[]);
    let [left, top, width, height] = found[0].crop;
    // The tile reaches beyond the text, to where the product photo is.
    assert!(left <= 0.08 && top <= 0.07 && left + width >= 0.48 && top + height >= 0.28);

    assert_eq!(
        found,
        [Offer {
            crop: found[0].crop,
            area: found[0].area,
            badge: found[0].badge,
            headline: found[0].headline,
            title: "Twaróg sernikowy Président, 1 kg".into(),
            price_cents: Some(849),
            regular_cents: Some(1779),
            label: "52% taniej".into(),
            unit_price: String::new(),
            card: true,
            verified: true,
        }]
    );
}

#[test]
fn checks_a_price_against_the_price_per_kilogram() {
    let lines = [
        line(0.52, 0.08, 0.12, 0.013, "SUPERCENA"),
        line(0.53, 0.12, 0.11, 0.033, "1999"),
        line(0.51, 0.16, 0.14, 0.010, "Mus czekoladowy"),
        line(0.52, 0.17, 0.12, 0.012, "E.Wedel, 400 g"),
        line(0.51, 0.19, 0.07, 0.009, "49,98 z1/kg"),
    ];
    let found = offers::page(&lines, &[]);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Mus czekoladowy E.Wedel, 400 g");
    assert_eq!(found[0].label, "Supercena");
    assert_eq!(found[0].unit_price, "49,98 zł/kg");
    assert!(found[0].verified);
}

#[test]
fn keeps_the_condition_of_a_multibuy_price() {
    let lines = [
        line(0.08, 0.54, 0.13, 0.013, "PRZY ZAKUPIE 3"),
        line(0.07, 0.52, 0.16, 0.021, "35% TANIEJ"),
        line(0.09, 0.56, 0.12, 0.009, "KAŻDA Z 3 SZTUK"),
        line(0.09, 0.57, 0.11, 0.045, "399"),
        line(0.25, 0.52, 0.10, 0.018, "Ser żółty"),
        line(0.25, 0.53, 0.13, 0.013, "w plastrach"),
        line(0.25, 0.55, 0.18, 0.017, "Rycki Edam, 135 g"),
    ];
    let found = offers::page(&lines, &[]);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Ser żółty w plastrach Rycki Edam, 135 g");
    assert_eq!(found[0].label, "35% taniej, przy 3 szt.");
}

#[test]
fn ignores_pages_without_offers() {
    let lines = [
        line(0.11, 0.08, 0.77, 0.084, "WESOŁYCH ŚWIĄT"),
        line(0.2, 0.3, 0.3, 0.015, "Zapraszamy na zakupy"),
    ];
    assert!(offers::page(&lines, &[]).is_empty());
}

#[test]
fn drops_footnotes_and_descriptions_that_look_like_names() {
    let offer = |name: &str| {
        let lines = [
            line(0.08, 0.12, 0.16, 0.020, "50% TANIEJ"),
            line(0.09, 0.15, 0.11, 0.044, "349"),
            line(0.26, 0.13, 0.19, 0.015, name),
        ];
        offers::page(&lines, &[]).pop().map(|offer| offer.title)
    };

    for junk in [
        "rzed obniżką/ 24,90",
        "wklepach bez lady tradycyjnej.",
        "Grafika stworzona z użyciem AI",
        "Do wyboru: • brytfanna • tortownica",
        "• • poj. 500 ml - 39,99 zł/szt.",
        "poj. 900 ml",
        "zł/szt.",
    ] {
        assert_eq!(offer(junk), None, "{junk}");
    }
    assert_eq!(
        offer("PIWO ŻUBR JASNE**, 500 ML").as_deref(),
        Some("PIWO ŻUBR JASNE, 500 ML")
    );
    assert_eq!(
        offer("Czekoladki Merci, 250 g * różne").as_deref(),
        Some("Czekoladki Merci, 250 g")
    );
    assert_eq!(
        offer("Żurawina, орак. 250 g").as_deref(),
        Some("Żurawina, opak. 250 g")
    );
}

#[test]
fn shows_the_price_of_one_item_on_deals_for_further_items() {
    let deal = |badge: &str, amount: &str| {
        let lines = [
            line(0.68, 0.45, 0.07, 0.012, badge),
            line(0.68, 0.465, 0.08, 0.038, amount),
            line(
                0.67,
                0.507,
                0.17,
                0.0075,
                "Paluszki z dorsza Marinero, 300 g",
            ),
            line(0.67, 0.525, 0.05, 0.0074, "Cena za 1 szt."),
            line(0.74, 0.527, 0.03, 0.0075, "19,99"),
        ];
        let offer = offers::page(&lines, &[]).remove(0);
        (offer.price_cents, offer.regular_cents, offer.label)
    };

    assert_eq!(
        deal("DRUGI ZA", "5zl"),
        (Some(1999), None, "Drugi za 5 zł".into())
    );
    // The big "1" is often read as "T".
    assert_eq!(
        deal("DRUGI ZA", "Tzł"),
        (Some(1999), None, "Drugi za 1 zł".into())
    );
    assert_eq!(
        deal("1+1", "GRATIS"),
        (Some(1999), None, "1+1 gratis".into())
    );
}

// The layouts below are how leaflets arrange offers, whatever the products.

#[test]
fn reads_small_all_capitals_names_of_a_crowded_grid() {
    let lines = [
        line(0.04, 0.72, 0.08, 0.026, "2+2"),
        line(0.04, 0.75, 0.08, 0.018, "GRATIS"),
        line(0.125, 0.696, 0.07, 0.0073, "WSZYSTKIE"),
        line(0.123, 0.704, 0.06, 0.0073, "PRODUKTY"),
        line(0.123, 0.712, 0.05, 0.0073, "LUDWIK"),
    ];
    assert_eq!(
        offers::page(&lines, &[])[0].title,
        "WSZYSTKIE PRODUKTY LUDWIK"
    );
}

#[test]
fn reads_headlines_in_capitals_without_a_pack_size() {
    let lines = [
        line(0.066, 0.078, 0.116, 0.039, "2+1"),
        line(0.062, 0.118, 0.130, 0.025, "GRATIS"),
        line(0.208, 0.071, 0.082, 0.0131, "WORKI"),
        line(0.208, 0.086, 0.121, 0.0148, "NA ŚMIECI"),
        line(0.205, 0.105, 0.073, 0.0131, "ZOSIA"),
    ];
    assert_eq!(offers::page(&lines, &[])[0].title, "WORKI NA ŚMIECI ZOSIA");
}

#[test]
fn does_not_take_a_large_regular_price_for_the_badge() {
    // Pages with one product print everything large.
    let lines = [
        line(0.580, 0.564, 0.274, 0.060, "6+6"),
        line(0.580, 0.640, 0.274, 0.050, "GRATIS"),
        line(0.566, 0.725, 0.34, 0.019, "Woda Nałęczowianka, 1,5 l"),
        line(0.566, 0.745, 0.30, 0.019, "delikatnie gazowana,"),
        line(0.566, 0.765, 0.20, 0.019, "niegazowana"),
        line(0.584, 0.850, 0.15, 0.016, "Cena za 1 szt."),
        line(0.769, 0.849, 0.07, 0.023, "2,89"),
    ];
    let found = offers::page(&lines, &[]);
    assert_eq!(found[0].label, "6+6 gratis");
    assert_eq!(found[0].price_cents, Some(289));
}

#[test]
fn reads_prices_under_one_zloty_and_ignores_date_banners() {
    let lines = [
        line(0.52, 0.47, 0.13, 0.016, "16% TANIEJ"),
        line(0.55, 0.49, 0.09, 0.040, "069"),
        line(0.52, 0.54, 0.20, 0.010, "Bułka poranna, 65 g"),
        line(0.74, 0.10, 0.08, 0.030, "6.12"),
        line(0.54, 0.59, 0.36, 0.0147, "CZWARTEK - NIEDZIELA 3.12-13.12"),
    ];
    let found = offers::page(&lines, &[]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].price_cents, Some(69));
}

#[test]
fn leaves_the_mix_and_match_sticker_out_of_names() {
    let lines = [
        line(0.05, 0.50, 0.10, 0.026, "1+1"),
        line(0.05, 0.53, 0.10, 0.018, "GRATIS"),
        line(0.24, 0.494, 0.16, 0.016, "WSZYSTKIE"),
        line(0.24, 0.516, 0.20, 0.015, "KAWY MIELONE"),
        // The sticker, misread beyond recognition.
        line(0.24, 0.537, 0.12, 0.027, "CIMNONIE D"),
    ];
    assert_eq!(offers::page(&lines, &[])[0].title, "WSZYSTKIE KAWY MIELONE");
}

#[test]
fn gives_a_printed_price_to_the_offer_its_caption_box_reaches() {
    let lines = [
        // A tile with its name low on the left, and the price right of it.
        line(0.041, 0.314, 0.075, 0.028, "2+2"),
        line(0.036, 0.340, 0.085, 0.018, "GRATIS"),
        line(0.121, 0.395, 0.114, 0.0074, "Poinsencja 3-pędowa, 1 szt."),
        line(0.241, 0.403, 0.049, 0.0070, "przed obniżką/"),
        line(0.292, 0.403, 0.025, 0.0073, "11,99"),
        // Its neighbour's badge is closer to the number than that name is.
        line(0.345, 0.330, 0.071, 0.025, "1+1"),
        line(0.340, 0.354, 0.082, 0.016, "GRATIS"),
        line(0.340, 0.385, 0.071, 0.0074, "Tańszy produkt gratis"),
        line(0.429, 0.301, 0.107, 0.0087, "WSZYSTKIE PRALINY"),
        line(0.429, 0.310, 0.121, 0.0074, "MARKI LINDOR"),
    ];
    let found = offers::page(&lines, &[]);
    let price = |name: &str| {
        let offer = found.iter().find(|offer| offer.title.contains(name));
        offer.expect(name).price_cents
    };
    assert_eq!(price("Poinsencja"), Some(1199));
    assert_eq!(price("LINDOR"), None);
}

#[test]
fn ignores_figures_and_banners_printed_on_packaging() {
    let lines = [
        line(0.70, 0.655, 0.15, 0.029, "Meltie"),
        line(0.70, 0.683, 0.14, 0.0089, "CHOCOLATIER"),
        line(0.75, 0.699, 0.05, 0.0090, "-25% -"),
        line(0.205, 0.110, 0.071, 0.025, "1664"),
        line(0.295, 0.103, 0.089, 0.0087, "MEGA PACZKA"),
        line(0.283, 0.115, 0.112, 0.0206, "HARIBO"),
        line(0.290, 0.139, 0.091, 0.0133, "Złote Misie"),
    ];
    assert!(offers::page(&lines, &[]).is_empty());
}

#[test]
fn leaves_the_list_of_flavours_out_of_names() {
    let lines = [
        line(0.08, 0.12, 0.10, 0.038, "399"),
        line(
            0.08,
            0.17,
            0.20,
            0.0090,
            "Nektar Tymbark, 1 l różne rodzaje",
        ),
        line(0.08, 0.10, 0.11, 0.016, "SUPERCENA"),
    ];
    assert_eq!(offers::page(&lines, &[])[0].title, "Nektar Tymbark, 1 l");
}

#[test]
fn takes_capitals_with_a_count_or_varieties_for_a_product() {
    let tile = |name: &str, more: &str| {
        let lines = [
            line(0.67, 0.80, 0.13, 0.039, "2+2"),
            line(0.67, 0.84, 0.13, 0.023, "GRATIS"),
            line(0.667, 0.879, 0.19, 0.0090, name),
            line(0.667, 0.890, 0.17, 0.0100, more),
        ];
        offers::page(&lines, &[]).pop().map(|offer| offer.title)
    };
    assert_eq!(
        tile("HERBATKA OWOCOWA", "LIPTON, 20 TOREBEK").as_deref(),
        Some("HERBATKA OWOCOWA LIPTON, 20 TOREBEK")
    );
    assert_eq!(
        tile("WKŁAD DO DZBANKÓW DAFI", "RÓŻNE RODZAJE").as_deref(),
        Some("WKŁAD DO DZBANKÓW DAFI")
    );
}

#[test]
fn leaves_out_pages_of_the_online_shop() {
    let page = |header: &str, y: f64| {
        offers::page(
            &[
                line(0.40, y, 0.30, 0.012, header),
                line(0.08, 0.40, 0.11, 0.044, "999"),
                line(0.08, 0.38, 0.11, 0.016, "SUPERCENA"),
                line(0.08, 0.46, 0.20, 0.010, "Odkurzacz pionowy, 1 szt."),
            ],
            &[],
        )
    };
    assert!(page("SKLEP INTERNETOWY | HOME.BIEDRONKA.PL", 0.11).is_empty());
    // A product that can also be ordered online is still sold in shops.
    assert_eq!(page("ZAMÓW ONLINE", 0.11).len(), 1);
}

#[test]
fn reads_the_amount_of_a_deal_on_weighed_goods() {
    let lines = [
        line(0.07, 0.231, 0.19, 0.025, "DRUGI ZA"),
        line(0.16, 0.313, 0.10, 0.025, "zł/kg"),
        line(0.07, 0.358, 0.19, 0.013, "DRUGIE OPAKOWANIE"),
        // The big figure is not read; the small print repeats it.
        line(0.11, 0.385, 0.10, 0.015, "5 ZŁ ZA KG"),
        line(0.06, 0.413, 0.28, 0.0145, "SZYNKA WIEPRZOWA"),
        line(0.06, 0.432, 0.28, 0.0145, "BEZ KOŚCI, 1 KG"),
    ];
    assert_eq!(offers::page(&lines, &[])[0].label, "Drugi za 5 zł");
}

#[test]
fn leaves_text_on_a_package_beside_a_name_out_of_it() {
    let lines = [
        line(0.07, 0.07, 0.12, 0.039, "3+2"),
        line(0.07, 0.11, 0.12, 0.025, "GRATIS"),
        line(0.203, 0.063, 0.365, 0.0147, "WSZYSTKIE DANIA INSTANT"),
        line(0.203, 0.083, 0.121, 0.0149, "CULINEO"),
        line(0.457, 0.099, 0.096, 0.0160, "Culineo"),
        line(0.470, 0.124, 0.064, 0.0160, "SEROWA"),
    ];
    assert_eq!(
        offers::page(&lines, &[])[0].title,
        "WSZYSTKIE DANIA INSTANT CULINEO"
    );
}

#[test]
fn joins_a_name_set_flush_right() {
    let lines = [
        line(0.71, 0.04, 0.17, 0.064, "1+1"),
        line(0.70, 0.12, 0.20, 0.036, "GRATIS"),
        line(0.792, 0.160, 0.148, 0.0145, "WSZYSTKIE"),
        line(0.710, 0.179, 0.233, 0.0146, "KOSMETYKI GLISS"),
    ];
    assert_eq!(
        offers::page(&lines, &[])[0].title,
        "WSZYSTKIE KOSMETYKI GLISS"
    );
}

#[test]
fn reads_one_zloty_however_the_figure_comes_out() {
    for amount in ["1zł", "Tzł", "lzł"] {
        let lines = [
            line(0.37, 0.806, 0.10, 0.015, "TRZECI ZA"),
            line(0.38, 0.824, 0.11, 0.055, amount),
            line(0.36, 0.888, 0.25, 0.010, "ORZESZKI W CZEKOLADZIE, 280 G"),
        ];
        assert_eq!(
            offers::page(&lines, &[])[0].label,
            "Trzeci za 1 zł",
            "{amount}"
        );
    }
}

#[test]
fn keeps_names_that_only_look_like_notes() {
    let title = |first: &str, second: &str| {
        let lines = [
            line(0.08, 0.38, 0.12, 0.016, "40% TANIEJ"),
            line(0.08, 0.42, 0.10, 0.032, "1199"),
            line(0.064, 0.467, 0.15, 0.010, first),
            line(0.064, 0.479, 0.14, 0.012, second),
        ];
        offers::page(&lines, &[]).pop().map(|offer| offer.title)
    };
    // Not the "Mieszaj dowolnie" sticker.
    assert_eq!(
        title("Mieszanka ciastek", "kruchych, 900 g").as_deref(),
        Some("Mieszanka ciastek kruchych, 900 g")
    );
    // A stray bullet in front of a name.
    assert_eq!(
        title("• Czekoladowy", "miś, 200 g").as_deref(),
        Some("Czekoladowy miś, 200 g")
    );
    // A note under a name is not part of it.
    assert_eq!(
        title(
            "Wszystkie cukierki na wagę",
            "Produkty sprzedawane oddzielnie."
        )
        .as_deref(),
        Some("Wszystkie cukierki na wagę")
    );
}

#[test]
fn does_not_give_a_name_to_the_badge_printed_under_it() {
    let lines = [
        line(0.466, 0.647, 0.130, 0.035, "2799"),
        line(0.466, 0.690, 0.192, 0.013, "Praliny Raffaello,"),
        line(0.466, 0.704, 0.044, 0.011, "125 g"),
        // The next badge starts closer to that name than its own does.
        line(0.626, 0.726, 0.119, 0.013, "SUPERCENA"),
        line(0.626, 0.763, 0.121, 0.033, "2999"),
        line(0.616, 0.807, 0.281, 0.013, "Praliny Rocher, 150 g"),
    ];
    let found = offers::page(&lines, &[]);
    let price = |name: &str| {
        let offer = found.iter().find(|offer| offer.title.contains(name));
        offer.expect(name).price_cents
    };
    assert_eq!(price("Raffaello"), Some(2799));
    assert_eq!(price("Rocher"), Some(2999));
}

#[test]
fn ignores_figures_added_up_on_a_package() {
    let lines = [
        line(0.45, 0.30, 0.048, 0.018, "1 + 96 LISTKÓW"),
        line(0.45, 0.32, 0.12, 0.016, "Ręczniki kuchenne, 2 szt."),
    ];
    assert!(offers::page(&lines, &[]).is_empty());
}

#[test]
fn pictures_the_product_standing_by_an_offer() {
    let lines = [
        line(0.10, 0.20, 0.14, 0.040, "399"),
        line(0.10, 0.25, 0.25, 0.012, "Ser Gouda Światowid, 400 g"),
        line(0.60, 0.20, 0.14, 0.040, "599"),
        line(0.60, 0.25, 0.25, 0.012, "Masło Mleczna Dolina, 200 g"),
    ];
    let photos = [
        // The cheese, in two parts, and the butter.
        [0.08, 0.28, 0.18, 0.12],
        [0.25, 0.29, 0.12, 0.10],
        [0.62, 0.28, 0.25, 0.12],
        // A badge picked up as a subject, and a backdrop.
        [0.09, 0.195, 0.16, 0.05],
        [0.0, 0.0, 1.0, 0.9],
    ];
    let found = offers::page(&lines, &photos);
    let of = |name: &str| {
        let offer = found.iter().find(|o| o.title.starts_with(name)).unwrap();
        offer.crop
    };
    // Pictures keep a small margin around the photo.
    let near = |a: f64, b: f64| (a - b).abs() < 0.015;

    let [left, top, width, height] = of("Ser");
    assert!(near(left, 0.08) && near(top, 0.28), "{left} {top}");
    assert!(near(left + width, 0.37) && near(top + height, 0.40));
    let [left, top, width, _] = of("Masło");
    assert!(near(left, 0.62) && near(top, 0.28) && near(width, 0.25));
}

#[test]
fn pictures_the_offers_tile_when_no_product_stands_out() {
    let lines = [
        line(0.10, 0.20, 0.14, 0.040, "399"),
        line(0.10, 0.25, 0.25, 0.012, "Ser Gouda Światowid, 400 g"),
    ];
    let offer = offers::page(&lines, &[[0.8, 0.8, 0.1, 0.1]]).remove(0);
    let [left, top, width, height] = offer.crop;
    assert!(left <= 0.10 && top <= 0.20 && left + width >= 0.35 && top + height >= 0.26);
}

#[test]
fn never_pictures_the_chains_emblem_as_a_product() {
    let lines = [
        line(0.60, 0.33, 0.14, 0.040, "599"),
        line(0.60, 0.38, 0.30, 0.012, "Świeży filet z łososia, 200 g"),
        // The emblem printed above the offer.
        line(0.66, 0.09, 0.20, 0.030, "CODZIENNIE"),
        line(0.70, 0.13, 0.12, 0.030, "NISKIE"),
        line(0.70, 0.17, 0.12, 0.030, "CENY"),
    ];
    let emblem = [0.57, 0.04, 0.39, 0.25];
    let fish = [0.60, 0.41, 0.30, 0.12];
    let [_, top, _, _] = offers::page(&lines, &[emblem, fish]).remove(0).crop;
    assert!(top > 0.38, "{top}");
}

#[test]
fn makes_no_offer_of_the_small_print_about_free_items() {
    let lines = [
        // The end of the daily limit note, beside lettering on a package.
        line(0.25, 0.16, 0.14, 0.010, "gratis na kartę MB.."),
        line(0.30, 0.21, 0.16, 0.012, "POLECANA PRZEZ BARISTÓW"),
        // Printed on a bottle.
        line(0.57, 0.50, 0.14, 0.012, "50 ml GRATIS!"),
        line(0.57, 0.53, 0.14, 0.012, "Balsam do ciała"),
    ];
    assert!(offers::page(&lines, &[]).is_empty());
}

#[test]
fn does_not_picture_two_offers_products_as_one() {
    let lines = [
        line(0.05, 0.25, 0.08, 0.040, "1499"),
        line(0.05, 0.30, 0.14, 0.012, "Filet z kurczaka, 1 kg"),
        line(0.36, 0.25, 0.08, 0.040, "499"),
        line(0.36, 0.30, 0.12, 0.012, "Mandarynka na wagę"),
    ];
    let photos = [
        // Both products found as one, and each by itself.
        [0.04, 0.20, 0.63, 0.17],
        [0.12, 0.22, 0.21, 0.15],
        [0.46, 0.25, 0.20, 0.11],
    ];
    let offers = offers::page(&lines, &photos);
    let chicken = offers
        .iter()
        .find(|o| o.title.starts_with("Filet"))
        .unwrap()
        .crop;
    let fruit = offers
        .iter()
        .find(|o| o.title.starts_with("Mandarynka"))
        .unwrap()
        .crop;
    assert!(chicken[0] + chicken[2] < 0.36, "{chicken:?}");
    assert!(fruit[0] > 0.44, "{fruit:?}");
}

#[test]
fn reads_a_regular_price_whose_comma_came_out_as_a_full_stop() {
    let lines = [
        line(0.05, 0.43, 0.07, 0.023, "1+1"),
        line(0.04, 0.46, 0.07, 0.015, "GRATIS"),
        line(0.13, 0.487, 0.04, 0.006, "Cena za 1 kg"),
        line(0.13, 0.492, 0.05, 0.006, "przed obniżką/"),
        line(0.18, 0.490, 0.025, 0.006, "15.49"),
        line(0.03, 0.507, 0.14, 0.009, "Szynka wieprzowa bez kości"),
    ];

    let found = offers::page(&lines, &[]);
    assert_eq!(found[0].price_cents, Some(1549));
    // The price is for a kilogram, not for one of the two packs.
    assert_eq!(found[0].label, "1+1 gratis, za 1 kg");
}
