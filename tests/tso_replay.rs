//! Replays 22 months of day-ahead prices through every version of § 51 and compares each slot
//! with the transmission system operators' published tables (netztransparenz.de).

use std::collections::BTreeMap;

use eeg::rust_decimal::Decimal;
use eeg::{Date, Fuel, Kilowatt, Plant, Price, QuarterHour, Solar, Status, Technology, Tender};
use rust_decimal_macros::dec;

fn date(s: &str) -> Date {
    let p: Vec<i32> = s.split('-').map(|x| x.parse().unwrap()).collect();
    Date::ymd(p[0], p[1] as u8, p[2] as u8).unwrap()
}

fn lines(file: &str) -> impl Iterator<Item = (Date, String)> {
    let text = std::fs::read_to_string(format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let (d, rest) = l.split_once(';').unwrap();
            (date(d), rest.to_owned())
        })
        .collect::<Vec<_>>()
        .into_iter()
}

fn prices() -> Vec<(QuarterHour, Price)> {
    let mut out = Vec::new();
    for (day, rest) in lines("prices.csv") {
        let start = QuarterHour::start_of(day);
        for (i, p) in rest.split(';').enumerate() {
            out.push((start + i as i64, Price::eur_per_mwh(p.parse::<Decimal>().unwrap())));
        }
    }
    out
}

/// The published table: quarter hour → zeroed.
fn table(file: &str, minutes: i64) -> BTreeMap<QuarterHour, bool> {
    let per = minutes / 15;
    let mut out = BTreeMap::new();
    for (day, flags) in lines(file) {
        let start = QuarterHour::start_of(day);
        for (i, f) in flags.chars().enumerate() {
            for k in 0..per {
                out.insert(start + i as i64 * per + k, f == 'N');
            }
        }
    }
    out
}

fn replay(plant: Plant, file: &str, minutes: i64) {
    let prices = prices();
    let rule = plant.negative_price_rule().unwrap();
    let view = rule.apply(&prices).unwrap();
    let published = table(file, minutes);
    let mut mismatches = Vec::new();
    for (qh, zeroed) in &published {
        let status = view.status(*qh).unwrap_or_else(|| panic!("{qh} not in the price series"));
        assert_ne!(status, Status::Undetermined, "{qh} undetermined inside the series");
        if (status == Status::Zeroed) != *zeroed {
            mismatches.push((*qh, status, *zeroed));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{file}: {} of {} slots differ, first: {:?}",
        mismatches.len(),
        published.len(),
        &mismatches[..mismatches.len().min(5)]
    );
    assert!(published.values().any(|z| *z), "{file}: the table zeroes nothing");
}

fn rooftop(kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(kw).unwrap(), commissioned)
}

#[test]
fn six_hours() {
    replay(rooftop(dec!(600), date("2018-05-01")), "nt_h_6h.txt", 60);
}

#[test]
fn four_hours() {
    replay(rooftop(dec!(600), date("2022-05-01")), "nt_h_4h.txt", 60);
}

#[test]
fn three_hours_in_2025_for_a_2023_plant() {
    replay(rooftop(dec!(750), date("2023-06-01")), "nt_h_3h.txt", 60);
}

#[test]
fn two_hours_in_2026_for_a_2023_plant() {
    replay(rooftop(dec!(750), date("2023-06-01")), "nt_h_2h.txt", 60);
}

#[test]
fn every_quarter_hour() {
    replay(rooftop(dec!(500), date("2025-06-01")), "nt_qh_logic0.txt", 15);
}

#[test]
fn two_cents_for_tendered_biogas() {
    let tender = Tender {
        bid_date: date("2025-04-01"),
        award_date: date("2025-06-01"),
        value: Price::ct_per_kwh(dec!(19.5)),
    };
    let plant =
        Plant::new(Technology::Biomass(Fuel::Biogas), Kilowatt::new(dec!(800)).unwrap(), date("2025-09-01"))
            .with_tender(tender);
    replay(plant, "nt_qh_logic1.txt", 15);
}

/// The hour a float mean gets wrong: 0.87, 0, −0.06, −0.81 €/MWh average to exactly zero.
#[test]
fn zero_mean_hour_is_paid() {
    let prices = prices();
    let hour = QuarterHour::start_of(date("2026-03-01")) + 40; // 10:00 Berlin
    let four: Vec<_> =
        prices.iter().filter(|(q, _)| *q >= hour && *q < hour + 4).map(|(_, p)| p.as_eur_per_mwh()).collect();
    assert_eq!(four, [dec!(0.87), dec!(0), dec!(-0.06), dec!(-0.81)]);
    // A one-hour rule (F. 24.02.2025 from 2027) would zero it with
    // a float mean; with the exact mean the two-hour table pays it.
    let view = rooftop(dec!(750), date("2023-06-01")).negative_price_rule().unwrap().apply(&prices).unwrap();
    assert_eq!(view.status(hour), Some(Status::Paid));
}

#[test]
fn the_landing_page_day_is_what_eeg_computes() {
    // site/content/_index.md draws 3 May 2026 for three 750 kW plants; its strip must be ours.
    let page =
        std::fs::read_to_string(format!("{}/site/content/_index.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let drawn: Vec<&str> =
        page.lines().filter_map(|l| l.strip_prefix("slots = \"")).map(|l| l.trim_end_matches('"')).collect();
    let prices = prices();
    let day = date("2026-05-03");
    let kw = Kilowatt::new(dec!(750)).unwrap();
    let computed: Vec<String> = ["2018-06-01", "2023-06-01", "2025-06-01"]
        .iter()
        .map(|c| {
            let plant = Plant::solar(Solar::Other, kw, date(c)).with_smart_meter(eeg::SmartMeter::None);
            let view = plant.negative_price_rule().unwrap().apply(&prices).unwrap();
            view.within_day(day)
                .iter()
                .map(|(_, s)| match s {
                    Status::Zeroed => 'Z',
                    Status::Paid => '.',
                    Status::Undetermined => '?',
                })
                .collect()
        })
        .collect();
    assert_eq!(drawn, computed);
}
