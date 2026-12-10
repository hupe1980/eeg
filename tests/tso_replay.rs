//! Replays the day-ahead prices since January 2025 through every version of § 51 and compares
//! each slot with the transmission system operators' published tables (netztransparenz.de).
//! `just refresh` downloads both and rewrites the site's scoreboard.

use std::collections::BTreeMap;
use std::fmt::Write;

use eeg::rust_decimal::Decimal;
use eeg::{Date, Fuel, Kilowatt, Plant, Price, QuarterHour, Regime, Rule, Solar, Status, Technology, Tender};
use rust_decimal_macros::dec;

fn date(s: &str) -> Date {
    s.parse().unwrap()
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

type Series = Vec<(QuarterHour, Price)>;

/// The prices, split where the source lacks a day: a series has no gaps.
fn series() -> Vec<Series> {
    let mut out: Vec<Series> = Vec::new();
    for (day, rest) in lines("prices.csv") {
        let start = QuarterHour::start_of(day);
        let follows = |s: &Series| s.last().is_some_and(|(q, _)| q.next() == start);
        if !out.last().is_some_and(follows) {
            out.push(Vec::new());
        }
        let prices = rest.split(';').enumerate();
        out.last_mut().unwrap().extend(
            prices.map(|(i, p)| (start + i as i64, Price::eur_per_mwh(p.parse::<Decimal>().unwrap()))),
        );
    }
    out
}

/// The first unbroken stretch: 2024-12-31 to 2026-11-20.
fn prices() -> Series {
    series().swap_remove(0)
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

/// A version of the rule with a plant it governs and the TSOs' table for it.
struct Version {
    name: &'static str,
    table: &'static str,
    plant: Plant,
    file: &'static str,
    minutes: i64,
}

/// Those with published days.
fn versions() -> Vec<Version> {
    let rooftop = |kw: Decimal, commissioned: &str| {
        let kw = Kilowatt::new(kw).unwrap();
        Plant::solar(Solar::Building { full_feed_in: false }, kw, date(commissioned))
    };
    let biogas =
        Plant::new(Technology::Biomass(Fuel::Biogas), Kilowatt::new(dec!(800)).unwrap(), date("2025-09-01"))
            .with_tender(Tender {
                bid_date: date("2025-04-01"),
                award_date: date("2025-06-01"),
                value: Price::ct_per_kwh(dec!(19.5)),
            });
    let v = |name, table, plant, file, minutes| Version { name, table, plant, file, minutes };
    let mut versions = vec![
        v("Six hours", "6 Stunden", rooftop(dec!(600), "2018-05-01"), "nt_h_6h.txt", 60),
        v("Four hours", "4 Stunden", rooftop(dec!(600), "2022-05-01"), "nt_h_4h.txt", 60),
        v("Yearly, 2025: three hours", "3 Stunden", rooftop(dec!(750), "2023-06-01"), "nt_h_3h.txt", 60),
        v("Yearly, 2026: two hours", "2 Stunden", rooftop(dec!(750), "2023-06-01"), "nt_h_2h.txt", 60),
        v("Yearly, from 2027: one hour", "1 Stunde", rooftop(dec!(750), "2023-06-01"), "nt_h_1h.txt", 60),
        v("Every quarter hour", "1 Viertelstunde", rooftop(dec!(500), "2025-06-01"), "nt_qh_logic0.txt", 15),
        v("Two cents, § 51b", "2ct Logik", biogas, "nt_qh_logic1.txt", 15),
    ];
    versions.retain(|v| lines(v.file).next().is_some());
    versions
}

/// Quarter hours of one table, or of one month of it.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Score {
    compared: u32,
    zeroed: u32,
    differing: u32,
    /// No price at the source, or a run that reaches into hours without one.
    without_price: u32,
}

/// The score of every month, (year, month).
fn score(rule: Rule, version: &Version, series: &[Series]) -> BTreeMap<(i32, u8), Score> {
    let views: Vec<_> = series.iter().map(|s| rule.apply(s).unwrap()).collect();
    let mut months: BTreeMap<_, Score> = BTreeMap::new();
    for (q, published) in table(version.file, version.minutes) {
        let day = q.berlin_date();
        let month = months.entry((day.year(), day.month())).or_default();
        match views.iter().find_map(|v| v.status(q)) {
            None | Some(Status::Undetermined) => month.without_price += 1,
            Some(status) => {
                let zeroed = status == Status::Zeroed;
                month.compared += 1;
                month.zeroed += u32::from(zeroed);
                month.differing += u32::from(zeroed != published);
            }
        }
    }
    months
}

fn total(months: &BTreeMap<(i32, u8), Score>) -> Score {
    months.values().fold(Score::default(), |a, b| Score {
        compared: a.compared + b.compared,
        zeroed: a.zeroed + b.zeroed,
        differing: a.differing + b.differing,
        without_price: a.without_price + b.without_price,
    })
}

/// The plant's rule, and the rule of its regime alone, against the same table.
#[test]
fn every_published_slot_is_reproduced() {
    let series = series();
    for version in versions() {
        let rule = version.plant.negative_price_rule().unwrap();
        for rule in [rule, rule.regime().rule_without_exemptions()] {
            let months = score(rule, &version, &series);
            let wrong: Vec<_> = months.iter().filter(|(_, s)| s.differing > 0).collect();
            assert!(wrong.is_empty(), "{}: {wrong:?}", version.name);
            let total = total(&months);
            assert!(total.zeroed > 0, "{}: nothing is zeroed", version.name);
            // A few days without prices at the source; more would be no replay.
            assert!(total.without_price * 100 < total.compared, "{}: {total:?}", version.name);
        }
    }
}

/// The site's "Scoreboard" page, generated from the same comparison. Run with `EEG_BLESS=1` to
/// rewrite it, as `just refresh` does.
#[test]
fn the_scoreboard_page_is_what_eeg_computes() {
    let series = series();
    let scores: Vec<_> =
        versions().iter().map(|v| score(v.plant.negative_price_rule().unwrap(), v, &series)).collect();
    let number = |n: u32| {
        let digits = n.to_string();
        let groups: Vec<_> = digits.as_bytes().rchunks(3).rev().collect();
        groups.iter().map(|g| std::str::from_utf8(g).unwrap()).collect::<Vec<_>>().join(" ")
    };
    let mut out = String::from("\n## By version\n\n");
    out.push_str("| Version | TSO table | From | To | Compared | Zeroed | Differing | Without price |\n");
    out.push_str("|---|---|---|---|---:|---:|---:|---:|\n");
    for (v, months) in versions().iter().zip(&scores) {
        let published = table(v.file, v.minutes);
        let day = |q: Option<(&QuarterHour, _)>| q.unwrap().0.berlin_date();
        let t = total(months);
        writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | **{}** | {} |",
            v.name,
            v.table,
            day(published.first_key_value()),
            day(published.last_key_value()),
            number(t.compared),
            number(t.zeroed),
            number(t.differing),
            number(t.without_price)
        )
        .unwrap();
    }
    out.push_str("\n## Zeroed quarter hours by month\n\n| Month |");
    for v in versions() {
        write!(out, " {} |", v.name).unwrap();
    }
    out.push_str("\n|---|");
    out.push_str(&"---:|".repeat(scores.len()));
    out.push('\n');
    let mut months: Vec<_> = scores.iter().flat_map(|s| s.keys().copied()).collect();
    months.sort_unstable();
    months.dedup();
    for month in months.iter().rev() {
        write!(out, "| {}-{:02} |", month.0, month.1).unwrap();
        for scores in &scores {
            match scores.get(month) {
                None => out.push_str(" – |"),
                Some(s) if s.differing > 0 => {
                    write!(out, " {} ({} differ) |", s.zeroed, s.differing).unwrap()
                }
                Some(s) => write!(out, " {} |", number(s.zeroed)).unwrap(),
            }
        }
        out.push('\n');
    }
    out.push('\n');

    let path = format!("{}/site/content/docs/scoreboard.md", env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(&path).unwrap();
    let (head, rest) = page.split_once("<!-- scoreboard:begin -->").unwrap();
    let (current, tail) = rest.split_once("<!-- scoreboard:end -->").unwrap();
    if std::env::var_os("EEG_BLESS").is_some() {
        let page = format!("{head}<!-- scoreboard:begin -->{out}<!-- scoreboard:end -->{tail}");
        std::fs::write(&path, page).unwrap();
    } else {
        assert_eq!(current, out, "the scoreboard is stale: run EEG_BLESS=1 cargo test --test tso_replay");
    }
}

/// One month of one regime, classified before any plant is known.
#[test]
fn march_2026_has_136_quarter_hours_under_the_two_hour_rule() {
    let prices = prices();
    let view = Regime::YearlyHours.rule_without_exemptions().apply(&prices).unwrap();
    let march = view.within_month(date("2026-03-01"));
    assert_eq!((march.zeroed_quarter_hours(), march.undetermined_quarter_hours()), (136, 0));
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
    let view = versions()[3].plant.negative_price_rule().unwrap().apply(&prices).unwrap();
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
