use shopping_lib::promo::category::{of, CATEGORIES};

#[test]
fn reads_the_category_from_what_a_name_says_first() {
    for (name, category) in [
        ("Ser żółty w plastrach Królewski, 400 g", "dairy"),
        ("Masło Ekstra Mleczna Dolina, 200 g", "dairy"),
        ("Czekolada truskawkowa E.Wedel, 100 g", "sweets"),
        ("Banany na wagę", "produce"),
        ("Chleb orkiszowy z ziarnami, 410 g", "bakery"),
        ("Kiełbasa krakowska sucha Krakus, 300 g", "meat"),
        ("Kawa ziarnista Jacobs, 1 kg", "pantry"),
        ("Napój izotoniczny 4Move, 750 ml", "drinks"),
        ("Płyn micelarny Garnier, 400 ml", "care"),
        ("Płyn do płukania jamy ustnej Listerine", "care"),
        ("Płyn do płukania tkanin Silan", "household"),
        ("Ręczniki papierowe Queen Strong", "household"),
        ("WSZYSTKIE PRODUKTY PERSIL", "household"),
        ("JAJKO KINDER NIESPODZIANKA, 20 G", "sweets"),
        ("Karma dla kota Whiskas", "pets"),
        ("Piżama damska lub męska", "clothing"),
        ("Samochodzik Hot Wheels", "leisure"),
        ("Cukierki Trufle Wawel na wagę", "sweets"),
        ("Herbatniki Maltanki, 80 g", "sweets"),
        ("Szpinak rozdrobniony Mroźna Kraina, 450 g", "frozen"),
        ("Płatki kosmetyczne Be Beauty, 100 szt.", "care"),
        ("Balsam do naczyń Frosch, 500 ml", "household"),
        ("Naczynia żeliwne z pokrywą", "household"),
        ("Świeże tortellini Rana, 250 g", "pantry"),
        ("WSZYSTKIE KARMY SUCHE PEDIGREE", "pets"),
        ("Butka poranna, 65 g", "bakery"),
        ("Legginsy damskie", "clothing"),
        ("Pasta Colgate Max White Expert, 75 ml", "care"),
        ("Coś zupełnie nieznanego", "other"),
    ] {
        assert_eq!(of(name), category, "{name}");
    }
}

#[test]
fn only_names_known_categories() {
    assert!(CATEGORIES.contains(&of("")));
}
