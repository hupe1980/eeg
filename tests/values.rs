//! The anzulegender Wert, its deductions and the market premium, against every rate the
//! Bundesnetzagentur has published since 08/2014 (to 12/2022 from its archive,
//! `data/bnetza/solar-archive.csv`; from 2023 the tables below, read from
//! `VergSaetzeAug26bisDez26.xlsx`) and the worked cases.

use eeg::rust_decimal::Decimal;
use eeg::{
    Date, Error, Fact, Kilowatt, Law, Period, Plant, Price, QuarterHour, Region, Series, SiteQuality, Solar,
    Subject, Technology, Tender,
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn kw(v: Decimal) -> Kilowatt {
    Kilowatt::new(v).unwrap()
}

fn ct(v: Decimal) -> Price {
    Price::ct_per_kwh(v)
}

/// Bundesnetzagentur, anzulegende Werte, by commissioning period: bands up to 10, 40, 100, 400,
/// 1000 kW; partial feed-in (plus "other solar"), full feed-in.
/// Commissioning period (year, month it starts), partial feed-in by band plus other solar, full
/// feed-in by band.
type Row = ((i32, u8), [Decimal; 6], [Decimal; 5]);

const PUBLISHED: [Row; 7] = [
    (
        (2023, 1),
        [dec!(8.60), dec!(7.50), dec!(6.20), dec!(6.20), dec!(6.20), dec!(7.00)],
        [dec!(13.40), dec!(11.30), dec!(11.30), dec!(9.40), dec!(8.10)],
    ),
    (
        (2024, 2),
        [dec!(8.51), dec!(7.43), dec!(6.14), dec!(6.14), dec!(6.14), dec!(6.93)],
        [dec!(13.27), dec!(11.19), dec!(11.19), dec!(9.31), dec!(8.02)],
    ),
    (
        (2024, 8),
        [dec!(8.43), dec!(7.35), dec!(6.08), dec!(6.08), dec!(6.08), dec!(6.86)],
        [dec!(13.13), dec!(11.08), dec!(11.08), dec!(9.21), dec!(7.94)],
    ),
    (
        (2025, 2),
        [dec!(8.34), dec!(7.28), dec!(6.02), dec!(6.02), dec!(6.02), dec!(6.79)],
        [dec!(13.00), dec!(10.96), dec!(10.96), dec!(9.12), dec!(7.86)],
    ),
    (
        (2025, 8),
        [dec!(8.26), dec!(7.20), dec!(5.96), dec!(5.96), dec!(5.96), dec!(6.72)],
        [dec!(12.87), dec!(10.85), dec!(10.85), dec!(9.03), dec!(7.78)],
    ),
    (
        (2026, 2),
        [dec!(8.18), dec!(7.13), dec!(5.90), dec!(5.90), dec!(5.90), dec!(6.66)],
        [dec!(12.74), dec!(10.75), dec!(10.75), dec!(8.94), dec!(7.70)],
    ),
    (
        (2026, 8),
        [dec!(8.10), dec!(7.06), dec!(5.84), dec!(5.84), dec!(5.84), dec!(6.59)],
        [dec!(12.62), dec!(10.64), dec!(10.64), dec!(8.85), dec!(7.63)],
    ),
];

/// The value of a band, asked for as a plant that lies wholly in the band's first kilowatt
/// above the one before — i.e. the band value itself for the first band, and for the others
/// recovered from the § 23c blend of two plants.
fn band_value(kind: Solar, band: usize, commissioned: Date) -> Decimal {
    let upper = [10, 40, 100, 400, 1000][band];
    let lower = [0, 10, 40, 100, 400][band];
    let value = |cap: Decimal| {
        Plant::solar(kind, kw(cap), commissioned)
            .applicable_value(billed())
            .unwrap()
            .into_value()
            .as_ct_per_kwh()
    };
    if band == 0 {
        return value(Decimal::from(upper));
    }
    // V(upper)·upper − V(lower)·lower = band value · (upper − lower)
    let (u, l) = (Decimal::from(upper), Decimal::from(lower));
    ((value(u) * u - value(l) * l) / (u - l)).round_dp(10).normalize()
}

#[test]
fn reproduces_every_published_value() {
    for ((y, m), partial, full) in PUBLISHED {
        let last = match (y, m) {
            (2023, _) => d(2024, 1, 31),
            (2026, 8) => d(2026, 12, 31),
            (_, 2) => d(y, 7, 31),
            _ => d(y + 1, 1, 31),
        };
        for day in [d(y, m, 1), d(y, m, 15), last] {
            for band in 0..5 {
                assert_eq!(
                    band_value(Solar::Building { full_feed_in: false }, band, day),
                    partial[band].normalize(),
                    "{day} band {band} partial"
                );
                assert_eq!(
                    band_value(Solar::Building { full_feed_in: true }, band, day),
                    full[band].normalize(),
                    "{day} band {band} full"
                );
            }
            let other = Plant::solar(Solar::Other, kw(dec!(750)), day).applicable_value(billed()).unwrap();
            assert_eq!(other.value().as_ct_per_kwh(), partial[5], "{day} other");
        }
    }
}

#[test]
fn every_published_feed_in_tariff() {
    // The Bundesnetzagentur's table "feste Einspeisevergütung": bands up to 10, 40 and 100 kW of
    // building plants and other solar up to 100 kW, the value less 0.4 ct/kWh.
    for ((y, m), partial, full) in PUBLISHED {
        let day = d(y, m, 1);
        let fit = |kind, cap| {
            Plant::solar(kind, kw(cap), day).feed_in_tariff(billed()).unwrap().into_value().as_ct_per_kwh()
        };
        assert_eq!(fit(Solar::Building { full_feed_in: false }, dec!(10)), partial[0] - dec!(0.4), "{day}");
        assert_eq!(fit(Solar::Building { full_feed_in: true }, dec!(10)), full[0] - dec!(0.4), "{day}");
        assert_eq!(fit(Solar::Other, dec!(100)), partial[5] - dec!(0.4), "{day}");
    }
}

#[test]
fn feed_in_tariffs_as_published() {
    // Bundesnetzagentur, feste Einspeisevergütung, 01.08. – 31.12.2026.
    let p = |kind, cap| {
        Plant::solar(kind, kw(cap), d(2026, 8, 15)).feed_in_tariff(billed()).unwrap().into_value()
    };
    assert_eq!(p(Solar::Building { full_feed_in: false }, dec!(9.8)), ct(dec!(7.70)));
    assert_eq!(p(Solar::Building { full_feed_in: true }, dec!(9.8)), ct(dec!(12.22)));
    assert_eq!(p(Solar::Other, dec!(80)), ct(dec!(6.19)));
    // 100 kWp partial feed-in: the blended value less 0.4.
    assert_eq!(p(Solar::Building { full_feed_in: false }, dec!(100)), ct(dec!(6.032)));
}

#[test]
fn small_rooftop() {
    let plant = |full| Plant::solar(Solar::Building { full_feed_in: full }, kw(dec!(9.8)), d(2026, 8, 15));
    assert_eq!(plant(false).applicable_value(billed()).unwrap().into_value(), ct(dec!(8.10)));
    assert_eq!(plant(false).feed_in_tariff(billed()).unwrap().into_value(), ct(dec!(7.70)));
    assert_eq!(plant(true).applicable_value(billed()).unwrap().into_value(), ct(dec!(12.62)));
    assert_eq!(plant(true).feed_in_tariff(billed()).unwrap().into_value(), ct(dec!(12.22)));
}

#[test]
fn blend_across_bands() {
    let v = Plant::solar(Solar::Building { full_feed_in: false }, kw(dec!(100)), d(2026, 8, 15))
        .applicable_value(billed())
        .unwrap();
    // 10/100 × 8.10 + 30/100 × 7.06 + 60/100 × 5.84, unrounded.
    assert_eq!(v.value().as_ct_per_kwh(), dec!(6.432));
    assert!(v.basis().cites(Law::Eeg2023, "§ 23c"));
    // Not 6.4303 — the Bundesnetzagentur's worked example weights unrounded band values.
}

#[test]
fn fallback_tariff() {
    let plant = Plant::solar(Solar::Building { full_feed_in: true }, kw(dec!(300)), d(2026, 8, 15));
    // (10 × 12.62 + 30 × 10.64 + 60 × 10.64 + 200 × 8.85) / 300 = 9.51266…; × 0.8 = 7.6101…
    assert_eq!(plant.fallback_tariff().unwrap().into_value(), ct(dec!(7.61)));
    assert_eq!(
        plant.feed_in_tariff(billed()),
        Err(Error::NotEntitled {
            basis: eeg::Provision { law: Law::Eeg2023, fassung: None, para: "§ 21 Abs. 1 Nr. 1" }
        })
    );
}

#[test]
fn the_fallback_tariff_is_for_plants_above_100_kw() {
    let refused = |commissioned, capacity, group: Option<Decimal>| {
        let mut plant = Plant::solar(Solar::Other, kw(capacity), commissioned).with_value(ct(dec!(7)));
        if let Some(group) = group {
            plant = plant.with_threshold_capacity(kw(group));
        }
        match plant.fallback_tariff() {
            Ok(_) => None,
            Err(Error::NotEntitled { basis }) => Some(basis.to_string()),
            Err(e) => panic!("{e}"),
        }
    };
    assert_eq!(refused(d(2026, 3, 1), dec!(100), None).unwrap(), "§ 21 Abs. 1 Nr. 3 EEG 2023");
    assert_eq!(refused(d(2021, 3, 1), dec!(9.8), None).unwrap(), "§ 21 Abs. 1 Nr. 2 EEG 2021");
    assert_eq!(refused(d(2018, 3, 1), dec!(9.8), None).unwrap(), "§ 21 Abs. 1 Nr. 2 EEG 2017");
    assert_eq!(refused(d(2026, 3, 1), dec!(100.01), None), None);
    // Grouped with earlier plants, the sum decides.
    assert_eq!(refused(d(2026, 3, 1), dec!(60), Some(dec!(120))), None);
}

fn wind(bid: Date, award: Decimal) -> Plant {
    let tender = Tender::awarded(bid, bid, ct(award));
    Plant::new(Technology::WindOnshore, kw(dec!(4200)), d(2026, 3, 1)).with_tender(tender)
}

fn at_site(bid: Date, award: Decimal, percent: Decimal, region: Region) -> Decimal {
    let quality = SiteQuality::percent(percent, region).unwrap();
    wind(bid, award)
        .with_site_quality(quality)
        .applicable_value(billed())
        .unwrap()
        .into_value()
        .as_ct_per_kwh()
}

/// § 36h Abs. 1: Gütefaktor and Korrekturfaktor as printed in each version, and the factors
/// beyond both ends. An award of 100 ct/kWh shows the factor with all its digits.
#[test]
fn every_wind_correction_factor() {
    let shared = [
        (70, dec!(1.29)),
        (80, dec!(1.16)),
        (90, dec!(1.07)),
        (100, dec!(1)),
        (110, dec!(0.94)),
        (120, dec!(0.89)),
        (130, dec!(0.85)),
        (140, dec!(0.81)),
        (150, dec!(0.79)),
        (151, dec!(0.79)),
        (400, dec!(0.79)),
    ];
    type Points<'a> = &'a [(i64, Decimal)];
    let versions: [(Date, Region, Points); 5] = [
        (d(2018, 2, 1), Region::Other, &[(60, dec!(1.29)), (10, dec!(1.29))]),
        (d(2022, 2, 1), Region::Other, &[(60, dec!(1.35)), (59, dec!(1.35)), (10, dec!(1.35))]),
        (d(2022, 2, 1), Region::South, &[(60, dec!(1.35)), (50, dec!(1.35))]),
        (d(2024, 2, 1), Region::Other, &[(60, dec!(1.42)), (59, dec!(1.42)), (50, dec!(1.42))]),
        (d(2024, 2, 1), Region::South, &[(60, dec!(1.42)), (50, dec!(1.55)), (49, dec!(1.55))]),
    ];
    for (bid, region, low) in versions {
        for (percent, factor) in low.iter().chain(&shared) {
            let value = at_site(bid, dec!(100), Decimal::from(*percent), region);
            assert_eq!(value, factor * dec!(100), "bid {bid}, {region:?}, {percent} %");
        }
    }
}

#[test]
fn an_onshore_wind_award_is_corrected_by_the_site() {
    // 75 % lies halfway between 1.29 and 1.16: 6.00 × 1.225 = 7.35.
    assert_eq!(at_site(d(2024, 2, 1), dec!(6.00), dec!(75), Region::Other), dec!(7.35));
    // 55 %: halfway between 1.55 and 1.42 in the Südregion, 1.42 elsewhere.
    assert_eq!(at_site(d(2024, 2, 1), dec!(6.00), dec!(55), Region::South), dec!(8.91));
    assert_eq!(at_site(d(2024, 2, 1), dec!(6.00), dec!(55), Region::Other), dec!(8.52));
    // Rounded once, half away from zero: 7.35 × 0.79 = 5.8065 and 6.5 × 1.225 = 7.9625.
    assert_eq!(at_site(d(2024, 2, 1), dec!(7.35), dec!(160), Region::Other), dec!(5.81));
    assert_eq!(at_site(d(2024, 2, 1), dec!(6.5), dec!(75), Region::Other), dec!(7.96));

    let quality = SiteQuality::percent(dec!(75), Region::Other).unwrap();
    let plant = wind(d(2024, 2, 1), dec!(6.00)).with_site_quality(quality);
    assert_eq!(
        plant.applicable_value(billed()).unwrap().to_string(),
        "7.35 ct/kWh — § 22 EEG 2023 · § 36h Abs. 1 EEG 2023"
    );
    assert_eq!(plant.market_premium(billed(), ct(dec!(7))).unwrap().into_value(), ct(dec!(0.35)));
    // A stated value is final.
    assert_eq!(
        plant.with_value(ct(dec!(7.4))).applicable_value(billed()).unwrap().into_value(),
        ct(dec!(7.4))
    );
}

#[test]
fn an_onshore_wind_award_needs_its_site_quality() {
    let plant = wind(d(2024, 2, 1), dec!(6));
    let Err(Error::MissingFact { fact: Fact::SiteQuality, basis }) = plant.applicable_value(billed()) else {
        panic!()
    };
    assert_eq!(basis.to_string(), "§ 36h Abs. 1 EEG 2023");
    assert_eq!(plant.missing_facts().collect::<Vec<_>>(), [Fact::SiteQuality]);
    assert_eq!(plant.with_value(ct(dec!(7))).missing_facts().count(), 0);
    // No onshore wind tender ran before EEG 2017.
    let early = wind(d(2016, 6, 1), dec!(6));
    let error = Error::NoData { subject: Subject::WindCorrection, date: d(2016, 6, 1) };
    assert_eq!(early.applicable_value(billed()), Err(error));

    // A ratio is not percent.
    for ratio in [dec!(0.75), dec!(1.5), dec!(2), dec!(0), dec!(-80)] {
        assert_eq!(SiteQuality::percent(ratio, Region::Other), Err(Error::InvalidSiteQuality));
    }
    let quality = SiteQuality::percent(dec!(2.01), Region::South).unwrap();
    assert_eq!((quality.as_percent(), quality.region()), (dec!(2.01), Region::South));
}

/// Bundesnetzagentur, Mieterstromzuschlag, by commissioning period: bands up to 10, 40, 1000 kW.
const TENANT_SUPPLEMENTS: [((i32, u8), [Decimal; 3]); 7] = [
    ((2023, 1), [dec!(2.67), dec!(2.48), dec!(1.67)]),
    ((2024, 2), [dec!(2.64), dec!(2.45), dec!(1.65)]),
    ((2024, 8), [dec!(2.62), dec!(2.43), dec!(1.64)]),
    ((2025, 2), [dec!(2.59), dec!(2.41), dec!(1.62)]),
    ((2025, 8), [dec!(2.56), dec!(2.38), dec!(1.60)]),
    ((2026, 2), [dec!(2.54), dec!(2.36), dec!(1.59)]),
    ((2026, 8), [dec!(2.51), dec!(2.33), dec!(1.57)]),
];

#[test]
fn every_published_tenant_supplement() {
    let building = Solar::Building { full_feed_in: false };
    for ((y, m), bands) in TENANT_SUPPLEMENTS {
        // Grouped (§ 24 Abs. 1) so that each plant lies in one band.
        for ((capacity, group), published) in [(10, 10), (30, 40), (960, 1000)].into_iter().zip(bands) {
            let plant = Plant::solar(building, kw(Decimal::from(capacity)), d(y, m, 1))
                .with_threshold_capacity(kw(Decimal::from(group)));
            assert_eq!(plant.tenant_supplement().unwrap().into_value(), ct(published), "{y}-{m} {group} kW");
        }
    }
    // 20 kW: 10 × 2.51 and 10 × 2.33.
    let plant = Plant::solar(building, kw(dec!(20)), d(2026, 8, 15));
    assert_eq!(
        plant.tenant_supplement().unwrap().to_string(),
        "2.42 ct/kWh — § 21 Abs. 3 EEG 2023 · § 48a EEG 2023 · § 49 Abs. 1 EEG 2023 · § 23c EEG 2023"
    );
}

#[test]
fn plants_without_a_tenant_supplement() {
    let error = |kind, capacity, commissioned| {
        Plant::solar(kind, kw(capacity), commissioned).tenant_supplement().unwrap_err().to_string()
    };
    let building = Solar::Building { full_feed_in: false };
    let day = d(2026, 3, 1);
    assert_eq!(error(Solar::Other, dec!(10), day), "not entitled under § 21 Abs. 3 EEG 2023");
    assert_eq!(
        error(Solar::Building { full_feed_in: true }, dec!(10), day),
        "not entitled under § 21 Abs. 3 EEG 2023"
    );
    assert_eq!(error(building, dec!(1000.1), day), "not entitled under § 48a EEG 2023");
    // EEG 2021 stopped at 100 kW, EEG 2023 stops at 1 MW.
    assert_eq!(error(building, dec!(100.1), d(2022, 12, 31)), "not entitled under § 21 Abs. 3 EEG 2021");
    assert_eq!(error(Solar::Other, dec!(10), d(2022, 12, 31)), "not entitled under § 21 Abs. 3 EEG 2021");
    assert!(Plant::solar(building, kw(dec!(100.1)), d(2023, 1, 1)).tenant_supplement().is_ok());
    assert_eq!(
        Plant::solar(building, kw(dec!(10)), d(2020, 12, 31)).tenant_supplement(),
        Err(Error::NoData { subject: Subject::TenantSupplement, date: d(2020, 12, 31) })
    );
}

#[test]
fn garden_plants_are_paid_the_ground_value() {
    let garden = |kw_, c| Plant::solar(Solar::Garden, kw(kw_), c).applicable_value(billed());
    let v = garden(dec!(12), d(2024, 8, 1)).unwrap();
    assert_eq!(
        v.value().as_ct_per_kwh(),
        Plant::solar(Solar::Other, kw(dec!(12)), d(2024, 8, 1))
            .applicable_value(billed())
            .unwrap()
            .value()
            .as_ct_per_kwh()
    );
    assert!(v.basis().cites(Law::Eeg2023, "§ 48 Abs. 1 S. 1 Nr. 1a"));
    // No ordinance under § 95 Nr. 3 is issued: the house need not be unsuitable (§ 100 Abs. 21).
    assert!(v.basis().cites(Law::Eeg2023, "§ 100 Abs. 21"));
    // Above 20 kW it is no garden plant; before Solarpaket I no provision named one.
    assert!(matches!(
        garden(dec!(25), d(2024, 8, 1)),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
    // Before it, the value is the caller's, asked under the plant's own law.
    let asked = |c| match garden(dec!(12), c) {
        Err(Error::MissingFact { fact: Fact::ApplicableValue, basis }) => basis.law,
        other => panic!("{other:?}"),
    };
    assert_eq!(asked(d(2015, 6, 1)), Law::Eeg2014);
    assert_eq!(asked(d(2018, 6, 1)), Law::Eeg2017);
    assert_eq!(asked(d(2022, 6, 1)), Law::Eeg2021);
    assert!(matches!(
        garden(dec!(12), d(2024, 5, 15)),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
}

#[test]
fn ground_mounted_from_solarpaket_cites_section_48_1_unheld() {
    // § 101 Abs. 1 holds § 48 Abs. 1b, 2 and 4 S. 2 of Solarpaket I, not Abs. 1.
    let v = Plant::solar(Solar::Other, kw(dec!(500)), d(2025, 6, 1)).applicable_value(billed()).unwrap();
    assert!(v.basis().cites(Law::Eeg2023, "§ 48 Abs. 1"));
    assert!(!v.basis().cites(Law::Eeg2023, "§ 101 Abs. 1"));
    assert!(v.basis().iter().all(|p| p.fassung.is_none()));
}

#[test]
fn large_solar_needs_its_value() {
    let plant = Plant::solar(Solar::Other, kw(dec!(2000)), d(2026, 3, 1));
    assert!(matches!(
        plant.applicable_value(billed()),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
    assert_eq!(plant.missing_facts().collect::<Vec<_>>(), [Fact::ApplicableValue]);
    let stated = plant.with_value(ct(dec!(4.6)));
    assert_eq!(stated.applicable_value(billed()).unwrap().into_value(), ct(dec!(4.6)));
}

/// Every solar value, feed-in tariff and Mieterstromzuschlag published for commissioning 08/2014 to
/// 12/2022, on the first and the last day it applies.
#[test]
fn every_rate_of_the_archive() {
    let (mut cells, mut refused) = (0, 0);
    for line in include_str!("data/bnetza/solar-archive.csv").lines().skip(1) {
        let [table, feed_in, from, band, published] = line.split(',').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        let from: Date = from.parse().unwrap();
        let published: Decimal = published.parse().unwrap();
        let building = Solar::Building { full_feed_in: feed_in == "full" };
        let kind = if band == "other" { Solar::Other } else { building };
        // One kilowatt at the top of the band: the plants before it fill the rest (§ 24 Abs. 1).
        let top = band.parse().unwrap_or(Decimal::ONE);
        // EEG 2021 published the third supplement up to 750 kW but paid it up to 100 kW.
        let top = if table == "supplement" { top.min(dec!(100)) } else { top };
        let month_end = QuarterHour::start_of(if from.month() == 12 {
            d(from.year() + 1, 1, 1)
        } else {
            d(from.year(), from.month() + 1, 1)
        }) + -1;
        let last = if (from.year(), from.month(), from.day()) == (2022, 7, 1) {
            d(2022, 7, 29)
        } else {
            month_end.berlin_date()
        };
        for day in [from, last] {
            let plant = Plant::solar(kind, kw(Decimal::ONE), day).with_threshold_capacity(kw(top));
            let computed = match table {
                "value" => plant.applicable_value(billed()),
                "tariff" => plant.feed_in_tariff(billed()),
                "supplement" => plant.tenant_supplement(),
                _ => panic!("{line}"),
            };
            // Still published for plants on other structures; ground-mounted ones had lost it.
            if kind == Solar::Other && (d(2015, 9, 1)..d(2017, 1, 1)).contains(&day) {
                assert!(computed.is_err(), "{day}: {line}");
                refused += 1;
            } else {
                assert_eq!(computed.unwrap().into_value(), ct(published), "{day}: {line}");
                cells += 1;
            }
        }
    }
    assert_eq!((cells, refused), (2 * 918, 2 * 32));
}

#[test]
fn earlier_laws_are_cited_as_they_stood() {
    let roof = |cap, day| Plant::solar(Solar::Building { full_feed_in: false }, kw(cap), day);
    let plant = roof(dec!(30), d(2015, 6, 1)).with_threshold_capacity(kw(dec!(35)));
    assert_eq!(
        plant.applicable_value(billed()).unwrap().basis().to_string(),
        "§ 51 Abs. 2 EEG 2014 · § 31 EEG 2014 · § 32 Abs. 1 EEG 2014 · § 23 Abs. 2 Nr. 1 EEG 2014"
    );
    let cite = |day: Date| roof(dec!(60), day).applicable_value(billed()).unwrap().to_string();
    assert_eq!(cite(d(2018, 3, 1)), "11.9050 ct/kWh — § 48 Abs. 2 EEG 2017 · § 49 EEG 2017 · § 23c EEG 2017");
    // The Bundesnetzagentur's example for 100 kW on 01.01.2021: 7.327.
    assert_eq!(
        roof(dec!(100), d(2021, 1, 1)).applicable_value(billed()).unwrap().to_string(),
        "7.3270 ct/kWh — § 48 Abs. 2 EEG 2021 · § 23d EEG 2021"
    );
    assert_eq!(
        roof(dec!(10), d(2022, 7, 30)).applicable_value(billed()).unwrap().to_string(),
        "8.60 ct/kWh — § 100 Abs. 14 EEG 2021"
    );
    assert_eq!(
        roof(dec!(9), d(2015, 1, 1)).feed_in_tariff(billed()).unwrap().to_string(),
        "12.56 ct/kWh — § 51 Abs. 2 EEG 2014 · § 31 EEG 2014 · § 37 Abs. 2 EEG 2014 · § 37 Abs. 3 EEG 2014"
    );
    for (day, law, paragraphs) in [
        (d(2015, 6, 1), Law::Eeg2014, ["§ 51 Abs. 2", "§ 37 Abs. 2", "§ 37 Abs. 3"]),
        (d(2018, 6, 1), Law::Eeg2017, ["§ 48 Abs. 2", "§ 21 Abs. 1 Nr. 1", "§ 53 Abs. 1"]),
        (d(2021, 6, 1), Law::Eeg2021, ["§ 48 Abs. 2", "§ 21 Abs. 1 Nr. 1", "§ 53 Abs. 1"]),
        (d(2022, 8, 1), Law::Eeg2021, ["§ 100 Abs. 14", "§ 21 Abs. 1 Nr. 1", "§ 53 Abs. 1"]),
    ] {
        let tariff = roof(dec!(10), day).feed_in_tariff(billed()).unwrap();
        assert!(paragraphs.iter().all(|para| tariff.basis().cites(law, para)), "{day}: {tariff}");
        assert!(tariff.basis().iter().all(|p| p.law == law), "{day}: {tariff}");
    }
    assert_eq!(
        roof(dec!(10), d(2021, 2, 1)).tenant_supplement().unwrap().to_string(),
        "3.74 ct/kWh — § 21 Abs. 3 EEG 2021 · § 48a EEG 2021 · § 49 EEG 2021"
    );
}

/// Each law's size limit, on both sides and on the days it changes.
#[test]
fn statutory_solar_values_end_where_the_law_ends_them() {
    let building = Solar::Building { full_feed_in: false };
    let needs = |kind, cap, day| match Plant::solar(kind, kw(cap), day).applicable_value(billed()) {
        Ok(_) => None,
        Err(Error::MissingFact { fact: Fact::ApplicableValue, basis }) => Some(basis.to_string()),
        Err(e) => panic!("{e}"),
    };
    for (day, limit, basis) in [
        (d(2014, 8, 1), dec!(10000), "§ 51 EEG 2014"),
        (d(2016, 12, 31), dec!(10000), "§ 51 EEG 2014"),
        (d(2017, 1, 1), dec!(750), "§ 22 Abs. 3 EEG 2017"),
        (d(2020, 12, 31), dec!(750), "§ 22 Abs. 3 EEG 2017"),
        (d(2021, 1, 1), dec!(750), "§ 22 Abs. 3 EEG 2021"),
        (d(2022, 12, 31), dec!(750), "§ 22 Abs. 3 EEG 2021"),
        (d(2023, 1, 1), dec!(1000), "§ 22 Abs. 3 EEG 2023"),
    ] {
        for full_feed_in in [false, true] {
            let kind = Solar::Building { full_feed_in };
            assert_eq!(needs(kind, limit, day), None, "{day}");
            assert_eq!(needs(kind, limit + dec!(0.01), day).as_deref(), Some(basis), "{day}");
        }
    }
    // Ground-mounted plants lost the statutory value with the first tender and regained it in 2017.
    assert_eq!(needs(Solar::Other, dec!(10000), d(2015, 8, 31)), None);
    for day in [d(2015, 9, 1), d(2016, 12, 31)] {
        assert_eq!(needs(Solar::Other, dec!(1), day).as_deref(), Some("§ 55 Abs. 3 EEG 2014"));
    }
    assert_eq!(needs(Solar::Other, dec!(750), d(2017, 1, 1)), None);

    let early = Plant::solar(building, kw(dec!(9.8)), d(2014, 7, 31));
    let error = Error::NoData { subject: Subject::SolarValue, date: d(2014, 7, 31) };
    assert_eq!(early.applicable_value(billed()), Err(error));
}

#[test]
fn non_solar_values_are_the_callers() {
    let hydro = Plant::new(Technology::Hydro, kw(dec!(80)), d(2024, 5, 1));
    assert!(matches!(
        hydro.applicable_value(billed()),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
    let hydro = hydro.with_value(ct(dec!(12.0)));
    // § 53 Abs. 1: 0.2 ct/kWh for hydro.
    assert_eq!(hydro.feed_in_tariff(billed()).unwrap().into_value(), ct(dec!(11.8)));
}

#[test]
fn tendered_plants_get_no_feed_in_tariff() {
    let tender = Tender::awarded(d(2024, 6, 1), d(2024, 8, 1), ct(dec!(4.9)));
    let plant = Plant::solar(Solar::Other, kw(dec!(50)), d(2025, 6, 1)).with_tender(tender);
    assert_eq!(plant.applicable_value(billed()).unwrap().into_value(), ct(dec!(4.9)));
    assert!(matches!(plant.feed_in_tariff(billed()), Err(Error::NotEntitled { .. })));
}

#[test]
fn eeg_2014_tariffs_come_from_the_statutory_value_only() {
    let roof = |cap, day| Plant::solar(Solar::Building { full_feed_in: false }, kw(cap), day);
    let day = d(2015, 6, 1);
    let no_data = |date| Err(Error::NoData { subject: Subject::Tariff, date });
    // The deduction precedes the degression, so a stated value does not give the tariff.
    assert_eq!(roof(dec!(9.8), day).with_value(ct(dec!(12.56))).feed_in_tariff(billed()), no_data(day));
    let hydro = Plant::new(Technology::Hydro, kw(dec!(80)), day).with_value(ct(dec!(12)));
    assert_eq!(hydro.feed_in_tariff(billed()), no_data(day));
    let ground = Plant::solar(Solar::Other, kw(dec!(80)), d(2015, 9, 1));
    assert_eq!(ground.feed_in_tariff(billed()), no_data(d(2015, 9, 1)));
    assert_eq!(roof(dec!(600), day).fallback_tariff(), no_data(day));

    // § 37 Abs. 2: 500 kW until the end of 2015, 100 kW after.
    let refused = |cap, day| match roof(cap, day).feed_in_tariff(billed()) {
        Ok(_) => false,
        Err(Error::NotEntitled { basis }) => basis.to_string() == "§ 37 Abs. 2 EEG 2014",
        Err(e) => panic!("{e}"),
    };
    assert!(!refused(dec!(500), d(2015, 12, 31)) && refused(dec!(500.1), d(2015, 12, 31)));
    assert!(!refused(dec!(100), d(2016, 1, 1)) && refused(dec!(100.1), d(2016, 1, 1)));
}

#[test]
fn opt_in_awaits_state_aid() {
    let plant = Plant::solar(Solar::Building { full_feed_in: false }, kw(dec!(9.8)), d(2026, 8, 15))
        .with_opt_in(d(2026, 12, 1));
    assert!(matches!(plant.applicable_value(billed()), Err(Error::AwaitsStateAid { .. })));
}

#[test]
fn monthly_or_annual() {
    let basis = |c| Plant::solar(Solar::Other, kw(dec!(500)), c).market_value_basis().unwrap().into_value();
    assert_eq!(basis(d(2024, 3, 1)).period, Period::Annual);
    assert_eq!(basis(d(2024, 3, 1)).series, Series::Solar);
    assert_eq!(basis(d(2022, 3, 1)).period, Period::Monthly);
}

#[test]
fn award_before_2023_keeps_the_monthly_value() {
    let tender = Tender::awarded(d(2022, 6, 1), d(2022, 8, 1), ct(dec!(5.0)));
    let plant = Plant::new(Technology::WindOnshore, kw(dec!(4200)), d(2023, 9, 1)).with_tender(tender);
    let basis = plant.market_value_basis().unwrap().into_value();
    assert_eq!((basis.period, basis.series), (Period::Monthly, Series::WindOnshore));
}

#[test]
fn premium() {
    let plant = Plant::solar(Solar::Building { full_feed_in: false }, kw(dec!(9.8)), d(2026, 8, 15));
    // JW Solar 2025, published: 4.508 ct/kWh.
    assert_eq!(plant.market_premium(billed(), ct(dec!(4.508))).unwrap().into_value(), ct(dec!(3.592)));
    assert_eq!(plant.market_premium(billed(), ct(dec!(9.00))).unwrap().into_value(), Price::ZERO);
}

#[test]
fn versions_by_key_date() {
    use eeg::Version;
    let v = |c, bid: Option<Date>| {
        let p = Plant::solar(Solar::Other, kw(dec!(5000)), c);
        let p = match bid {
            Some(b) => p.with_tender(Tender::awarded(b, b, ct(dec!(5)))),
            None => p,
        };
        p.version()
    };
    assert_eq!(v(d(2014, 7, 31), None), Version::Before2014);
    assert_eq!(v(d(2016, 6, 1), None), Version::Eeg2014);
    assert_eq!(v(d(2021, 3, 1), Some(d(2020, 6, 1))), Version::Eeg2017);
    assert_eq!(v(d(2024, 3, 1), Some(d(2022, 6, 1))), Version::Eeg2021);
    assert_eq!(v(d(2027, 3, 1), Some(d(2026, 6, 1))), Version::Eeg2023);
}

#[test]
fn grouped_plants_take_their_slice_of_the_bands() {
    // Clearingstelle EEG|KWKG, FAQ 24: 10 kWp from July 2024, 12 kWp added in September 2024 on
    // the same building. The 10 kWp are paid 8.11 ct/kWh, the 12 kWp 6.95 ct/kWh.
    let building = Solar::Building { full_feed_in: false };
    let first = Plant::solar(building, kw(dec!(10)), d(2024, 7, 10));
    assert_eq!(*first.feed_in_tariff(billed()).unwrap().value(), ct(dec!(8.11)));
    let added = Plant::solar(building, kw(dec!(12)), d(2024, 9, 10)).with_threshold_capacity(kw(dec!(22)));
    let tariff = added.feed_in_tariff(billed()).unwrap();
    assert_eq!(*tariff.value(), ct(dec!(6.95)));
    assert!(tariff.basis().cites(Law::Eeg2023, "§ 24 Abs. 1"));
    assert!(!tariff.basis().cites(Law::Eeg2023, "§ 23c"));

    // FAQ 24, second example: 8 kW, then 5 kW in March 2025 — 2 kW in the first band, 3 kW in
    // the second, at the March 2025 values (8.34 and 7.28).
    let march = Plant::solar(building, kw(dec!(5)), d(2025, 3, 5)).with_threshold_capacity(kw(dec!(13)));
    let value = march.applicable_value(billed()).unwrap();
    assert_eq!(*value.value(), ct(dec!(7.704)));
    assert!(value.basis().cites(Law::Eeg2023, "§ 23c"));

    // Grouped beyond 1 MW, the value comes from a tender.
    let big = Plant::solar(building, kw(dec!(200)), d(2025, 3, 5)).with_threshold_capacity(kw(dec!(1100)));
    assert!(matches!(
        big.applicable_value(billed()),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
}

/// A table of one year: a row from each start to the day before the next, runs of equal rows merged.
fn year_table(columns: &str, starts: &[Date], row: impl Fn(Date) -> Vec<String>) -> String {
    let mut rows: Vec<(Date, Vec<String>)> = Vec::new();
    for day in starts {
        let cells = row(*day);
        if rows.last().is_none_or(|(_, last)| *last != cells) {
            rows.push((*day, cells));
        }
    }
    let day_month = |x: Date| format!("{:02}.{:02}.", x.day(), x.month());
    let mut out = format!("| Commissioned | {columns} |\n|{}\n", "---|".repeat(rows[0].1.len() + 1));
    for (i, (from, cells)) in rows.iter().enumerate() {
        let to = match rows.get(i + 1) {
            Some((next, _)) => (QuarterHour::start_of(*next) + -1).berlin_date(),
            None => d(from.year(), 12, 31),
        };
        out += &format!("| {} – {} | {} |\n", day_month(*from), day_month(to), cells.join(" | "));
    }
    out
}

/// The rates page before 2023, by year.
fn archive_tables() -> String {
    let building = Solar::Building { full_feed_in: false };
    let full = Solar::Building { full_feed_in: true };
    // One kilowatt at the top of a band.
    let plant = |kind, top: i64, day| {
        Plant::solar(kind, kw(Decimal::ONE), day).with_threshold_capacity(kw(Decimal::from(top)))
    };
    let cell = |rate: Result<eeg::Cited<Price>, Error>| {
        rate.map_or("—".to_string(), |v| v.value().as_ct_per_kwh().to_string())
    };
    let value = |kind, top, day| cell(plant(kind, top, day).applicable_value(billed()));
    let tariff = |kind, top, day| cell(plant(kind, top, day).feed_in_tariff(billed()));
    let mut out = String::new();
    for year in (2014..=2022).rev() {
        let mut starts: Vec<Date> =
            (if year == 2014 { 8 } else { 1 }..=12).map(|month| d(year, month, 1)).collect();
        let (limit, size) = if year < 2017 { (1000, "1 MW") } else { (750, "750 kW") };
        out += &format!("\n## Commissioned in {year}\n\n");
        if year == 2022 {
            starts.insert(7, d(2022, 7, 30));
        }
        let columns = format!(
            "Tariff, building ≤ 10 kW | ≤ 40 kW | ≤ 100 kW | Other | Value, building ≤ 10 kW | ≤ 40 kW | ≤ {size} | Other"
        );
        out += &year_table(&columns, &starts, |day| {
            let tariffs = [(building, 10), (building, 40), (building, 100), (Solar::Other, 1)];
            let values = [(building, 10), (building, 40), (building, limit), (Solar::Other, 1)];
            let tariffs = tariffs.map(|(kind, top)| tariff(kind, top, day));
            tariffs.into_iter().chain(values.map(|(kind, top)| value(kind, top, day))).collect()
        });
        if year == 2022 {
            out += "\nFull feed-in, from 30 July 2022:\n\n";
            let columns = "Tariff ≤ 10 kW | ≤ 100 kW | Value ≤ 10 kW | ≤ 100 kW | ≤ 300 kW | ≤ 750 kW";
            out += &year_table(columns, &starts[7..], |day| {
                let values = [10, 100, 300, 750].map(|top| value(full, top, day));
                [10, 100].map(|top| tariff(full, top, day)).into_iter().chain(values).collect()
            });
        }
        if year >= 2021 {
            out += "\nMieterstromzuschlag, up to 100 kW:\n\n";
            out += &year_table("Building ≤ 10 kW | ≤ 40 kW | ≤ 100 kW", &starts, |day| {
                [10, 40, 100].map(|top| cell(plant(building, top, day).tenant_supplement())).into()
            });
        }
    }
    out
}

/// The tables of the site's "Solar rates" page, generated from the crate. Run with
/// `EEG_BLESS=1` to rewrite the page after a deliberate change.
#[test]
fn the_rates_page_is_what_eeg_computes() {
    use std::fmt::Write;
    let periods = [
        (d(2023, 1, 1), d(2024, 1, 31)),
        (d(2024, 2, 1), d(2024, 7, 31)),
        (d(2024, 8, 1), d(2025, 1, 31)),
        (d(2025, 2, 1), d(2025, 7, 31)),
        (d(2025, 8, 1), d(2026, 1, 31)),
        (d(2026, 2, 1), d(2026, 7, 31)),
        (d(2026, 8, 1), d(2026, 12, 31)),
    ];
    // Each band as a plant grouped (§ 24 Abs. 1) so that it lies exactly in that band.
    let bands = [(10, 0), (30, 40), (60, 100), (300, 400), (600, 1000)];
    let band = |kind, (cap, group): (i64, i64), day, fit: bool| {
        let mut plant = Plant::solar(kind, kw(Decimal::from(cap)), day);
        if group > 0 {
            plant = plant.with_threshold_capacity(kw(Decimal::from(group)));
        }
        let v = if fit { plant.feed_in_tariff(billed()) } else { plant.applicable_value(billed()) };
        v.unwrap().into_value().as_ct_per_kwh().round_dp(2).to_string()
    };
    let date = |x: Date| format!("{:02}.{:02}.{}", x.day(), x.month(), x.year());
    let mut out = String::new();
    out.push_str("\n## Anzulegender Wert 2023 – 2026\n\n");
    out.push_str("| Commissioned | Building ≤ 10 kW | ≤ 40 kW | ≤ 100 kW | ≤ 400 kW | ≤ 1 MW | Full feed-in ≤ 10 kW | ≤ 40 kW | ≤ 100 kW | ≤ 400 kW | ≤ 1 MW | Other ≤ 1 MW |\n");
    out.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (from, to) in periods {
        write!(out, "| {} – {} |", date(from), date(to)).unwrap();
        for full in [false, true] {
            for b in bands {
                write!(out, " {} |", band(Solar::Building { full_feed_in: full }, b, from, false)).unwrap();
            }
        }
        writeln!(out, " {} |", band(Solar::Other, (100, 0), from, false)).unwrap();
    }
    out.push_str("\n## Einspeisevergütung 2023 – 2026 (feed-in tariff, up to 100 kW)\n\n");
    out.push_str("| Commissioned | Building ≤ 10 kW | ≤ 40 kW | ≤ 100 kW | Full feed-in ≤ 10 kW | ≤ 40 kW | ≤ 100 kW | Other ≤ 100 kW |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for (from, to) in periods {
        write!(out, "| {} – {} |", date(from), date(to)).unwrap();
        for full in [false, true] {
            for b in &bands[..3] {
                write!(out, " {} |", band(Solar::Building { full_feed_in: full }, *b, from, true)).unwrap();
            }
        }
        writeln!(out, " {} |", band(Solar::Other, (100, 0), from, true)).unwrap();
    }
    out.push_str("\n## Mieterstromzuschlag 2023 – 2026\n\n");
    out.push_str("| Commissioned | Building ≤ 10 kW | ≤ 40 kW | ≤ 1 MW |\n|---|---|---|---|\n");
    for (from, to) in periods {
        write!(out, "| {} – {} |", date(from), date(to)).unwrap();
        for (cap, group) in &[(10, 10), (30, 40), (600, 1000)] {
            let plant = Plant::solar(Solar::Building { full_feed_in: false }, kw(Decimal::from(*cap)), from)
                .with_threshold_capacity(kw(Decimal::from(*group)));
            write!(out, " {} |", plant.tenant_supplement().unwrap().into_value().as_ct_per_kwh()).unwrap();
        }
        out.push('\n');
    }
    out.push_str(&archive_tables());
    out.push('\n');

    let path = format!("{}/site/content/docs/solar-rates.md", env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(&path).unwrap();
    let (head, rest) = page.split_once("<!-- rates:begin -->").unwrap();
    let (current, tail) = rest.split_once("<!-- rates:end -->").unwrap();
    if std::env::var_os("EEG_BLESS").is_some() {
        std::fs::write(&path, format!("{head}<!-- rates:begin -->{out}<!-- rates:end -->{tail}")).unwrap();
    } else {
        assert_eq!(current, out, "the rates page is stale: run EEG_BLESS=1 cargo test --test values");
    }
}

/// The day billed: no value before 2027 changes with it.
fn billed() -> Date {
    Date::ymd(2026, 12, 31).unwrap()
}
