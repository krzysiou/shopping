use shopping_lib::promo::{merge, ocr::Line};

fn line(x: f64, y: f64, text: &str) -> Line {
    Line {
        x,
        y,
        w: 0.1,
        h: 0.01,
        text: text.into(),
    }
}

fn texts(readings: Vec<Vec<Line>>) -> Vec<String> {
    merge::merge(readings)
        .into_iter()
        .map(|line| line.text)
        .collect()
}

#[test]
fn takes_what_most_readings_agree_on() {
    let reading = |price: &str| vec![line(0.1, 0.1, price)];
    assert_eq!(
        texts(vec![reading("10,45"), reading("10,49"), reading("10,49")]),
        ["10,49"]
    );
    // Without a majority the first reading stands.
    assert_eq!(texts(vec![reading("2,69"), reading("2,89")]), ["2,69"]);
}

#[test]
fn keeps_each_word_with_its_polish_letters() {
    let reading = |name: &str| vec![line(0.1, 0.1, name)];
    assert_eq!(
        texts(vec![
            reading("Butka poranna na wage"),
            reading("Bułka poranna na wagę")
        ]),
        ["Bułka poranna na wagę"]
    );
    // A mark that only one of several readings sees is not trusted.
    assert_eq!(
        texts(vec![
            reading("Mleczna Dolina"),
            reading("Mleczna Dolina"),
            reading("Mlęczna Dolina")
        ]),
        ["Mleczna Dolina"]
    );
    // A foreign mark seen once is a misreading; one seen every time is a brand.
    assert_eq!(
        texts(vec![
            reading("PRODUKTY PÉRWOLL"),
            reading("PRODUKTY PERWOLL")
        ]),
        ["PRODUKTY PERWOLL"]
    );
    assert_eq!(
        texts(vec![reading("Meltié"), reading("Meltié")]),
        ["Meltié"]
    );
}

#[test]
fn adds_a_missed_line_only_when_two_readings_see_it() {
    let base = vec![line(0.1, 0.1, "Mleko")];
    let more = vec![line(0.1, 0.1, "Mleko"), line(0.5, 0.5, "11,99")];
    assert_eq!(texts(vec![base.clone(), more.clone()]), ["Mleko"]);
    assert_eq!(texts(vec![base, more.clone(), more]), ["Mleko", "11,99"]);
}

#[test]
fn replaces_a_line_only_the_first_reading_saw() {
    let garbled = vec![line(0.1, 0.1, "Conn malent")];
    let clear = vec![line(0.13, 0.1, "Cena za 1 szt.")];
    assert_eq!(
        texts(vec![garbled, clear.clone(), clear]),
        ["Cena za 1 szt."]
    );
}
