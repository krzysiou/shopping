use chrono::NaiveDate;
use shopping_lib::promo::{
    ocr::Line,
    offers::Offer,
    validity::{self, Period},
};

fn day(day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(2026, 12, day)
}

fn november(day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(2026, 11, day)
}

fn today() -> NaiveDate {
    day(5).expect("date")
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

/// An offer whose price badge starts here, with its name under the badge.
fn offer(x: f64, y: f64) -> Offer {
    Offer {
        badge: [x, y, 0.08, 0.08],
        headline: [x, y + 0.09, 0.15, 0.02],
        area: [x, y, 0.15, 0.11],
        ..Offer::default()
    }
}

const WEEK: Period = (None, None);

/// The days each offer runs, on a page that runs 3-9 December.
fn periods(lines: &[Line], offers: &[Offer]) -> Vec<Period> {
    validity::periods(lines, offers, today(), (day(3), day(9)), (day(3), day(9)))
}

#[test]
fn gives_a_row_under_its_own_banner_that_banners_days() {
    let lines = [
        line(0.34, 0.18, 0.33, 0.019, "PIĄTEK - NIEDZIELA 4.12-6.12"),
        line(0.36, 0.38, 0.27, 0.021, "TYLKO W NIEDZIELĘ 6.12"),
        line(0.34, 0.55, 0.33, 0.019, "PIĄTEK - NIEDZIELA 4.12-6.12"),
    ];
    let offers = [offer(0.04, 0.24), offer(0.35, 0.43), offer(0.51, 0.60)];

    assert_eq!(
        periods(&lines, &offers),
        [(day(4), day(6)), (day(6), day(6)), (day(4), day(6))]
    );
    assert_eq!(validity::printed(&lines, today()), day(4).zip(day(6)));
    // A page for one day only is not given its leaflet's week.
    let sunday = [line(0.20, 0.02, 0.31, 0.026, "TYLKO W NIEDZIELĘ 6.12")];
    assert_eq!(validity::printed(&sunday, today()), day(6).zip(day(6)));
}

#[test]
fn gives_a_note_beside_an_offer_to_that_offer_alone() {
    let lines = [
        line(
            0.45,
            0.02,
            0.47,
            0.028,
            "PONIEDZIAŁEK - NIEDZIELA 30.11-6.12",
        ),
        // Under one badge, over two lines.
        line(0.59, 0.41, 0.05, 0.009, "OFERTA"),
        line(0.57, 0.425, 0.09, 0.009, "TYLKO 30.11"),
        // Under another, as one.
        line(0.07, 0.46, 0.12, 0.010, "OD 30.11 DO 2.12"),
        // Above a badge, with the date set large.
        line(0.06, 0.61, 0.17, 0.010, "TYLKO W PONIEDZIAŁEK"),
        line(0.09, 0.621, 0.11, 0.018, "7.12.2026"),
    ];
    let offers = [
        offer(0.57, 0.31),
        offer(0.07, 0.36),
        offer(0.07, 0.66),
        offer(0.57, 0.66),
    ];
    let all = (november(30), day(6));

    assert_eq!(
        validity::periods(&lines, &offers, today(), all, all),
        [
            (november(30), november(30)),
            (november(30), day(2)),
            (day(7), day(7)),
            all
        ]
    );
}

#[test]
fn keeps_a_banner_over_one_column_to_that_column() {
    let header = line(0.44, 0.02, 0.45, 0.025, "CZWARTEK - NIEDZIELA 3.12-6.12");
    let offers = [offer(0.06, 0.64), offer(0.53, 0.64)];
    let page = (day(3), day(13));

    // A box inside the right half.
    let lines = [
        header.clone(),
        line(0.54, 0.59, 0.27, 0.015, "CZWARTEK - NIEDZIELA 3.12-13.12"),
    ];
    assert_eq!(
        validity::periods(&lines, &offers, today(), page, page),
        [(day(3), day(6)), (day(3), day(13))]
    );

    // At the end of a strip across the page, printed over two lines.
    let lines = [
        header.clone(),
        line(0.76, 0.55, 0.19, 0.017, "TYLKO W CZWARTEK"),
        line(0.82, 0.57, 0.06, 0.019, "3.12"),
    ];
    assert_eq!(
        validity::periods(&lines, &offers, today(), page, page),
        [(day(3), day(3)), (day(3), day(3))]
    );

    // Two side by side.
    let lines = [
        line(0.05, 0.60, 0.28, 0.019, "od poniedziałku 7.12"),
        line(0.53, 0.60, 0.22, 0.018, "od czwartku 3.12"),
    ];
    assert_eq!(
        periods(&lines, &offers),
        [(day(7), day(9)), (day(3), day(9))]
    );
}

#[test]
fn reads_the_other_ways_dates_are_headed() {
    let printed = |text: &str| validity::printed(&[line(0.2, 0.02, 0.6, 0.03, text)], today());
    assert_eq!(printed("OFERTA WAŻNA 3-10.12"), day(3).zip(day(10)));
    assert_eq!(printed("OFERTA WAŻNA 3-6.12.2026"), day(3).zip(day(6)));
    assert_eq!(
        printed("od soboty 5.12 do piątku 11.12"),
        day(5).zip(day(11))
    );
    assert_eq!(printed("PIĄTEK 4.12"), day(4).zip(day(4)));

    let note = [line(0.07, 0.44, 0.07, 0.009, "OD 7.12")];
    assert_eq!(periods(&note, &[offer(0.07, 0.34)]), [(day(7), day(9))]);
}

#[test]
fn takes_no_dates_from_decorations() {
    let lines = [
        line(0.20, 0.10, 0.08, 0.028, "6.12"),
        line(0.15, 0.13, 0.20, 0.030, "MIKOŁAJKI"),
        line(
            0.04,
            0.23,
            0.91,
            0.022,
            "ZAPRASZAMY NA ZAKUPY W NIEDZIELE HANDLOWE 6.12, 13.12",
        ),
        // A voucher can be used that day; nothing is on sale for it.
        line(0.21, 0.84, 0.14, 0.012, "W SOBOTĘ 5.12"),
        line(0.30, 0.50, 0.20, 0.009, "Mleko 1.5 l"),
    ];

    assert_eq!(validity::printed(&lines, today()), None);
    assert_eq!(
        validity::periods(&lines, &[offer(0.2, 0.35)], today(), WEEK, WEEK),
        [WEEK]
    );
}

#[test]
fn finds_the_offer_a_sticker_over_the_picture_is_about() {
    let lines = [
        line(0.78, 0.205, 0.08, 0.012, "DOSTĘPNY"),
        line(0.78, 0.22, 0.10, 0.016, "OD 10.12"),
    ];
    // The name reaches towards the sticker; the other offer is far below.
    let mut bedding = offer(0.07, 0.07);
    bedding.headline = [0.26, 0.10, 0.46, 0.04];
    let offers = [bedding, offer(0.08, 0.61)];

    // The page ends on the 9th, so the sticker's start has a week from then.
    assert_eq!(
        periods(&lines, &offers),
        [(day(10), day(16)), (day(3), day(9))]
    );
}
