//! § 46 EEG 2023. Bundesnetzagentur, EEG-Förderung und -Fördersätze, section
//! "Anzulegende Werte für nicht ausschreibungspflichtige Windenergieanlagen an Land".
//! 2025 is in the archive and 2026 on the main page (retrieved 2026-12-13).
//! https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/Archiv_VergSaetze/start.html
//! https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/start.html
//! Highest successful bids in February, May, August and November, independently published in
//! each BNetzA auction result (Wind_Onshore/BeendeteAusschreibungen/2023/Gebotstermin1MM2023).

use eeg::{
    Date, Error, Fact, Kilowatt, Law, Plant, Price, Region, SiteQuality, StatutoryWind, Subject, Technology,
    Tender,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn turbine(commissioned: Date, kw: Decimal) -> Plant {
    Plant::new(Technology::WindOnshore, Kilowatt::new(kw).unwrap(), commissioned)
}

fn plant(year: i32) -> Plant {
    turbine(Date::ymd(year, 1, 1).unwrap(), dec!(100)).with_statutory_wind(StatutoryWind::Conventional)
}

fn at_site(plant: Plant, percent: Decimal, region: Region) -> Plant {
    plant.with_site_quality(SiteQuality::percent(percent, region).unwrap())
}

fn rate(plant: Plant) -> Decimal {
    plant.applicable_value(Date::ymd(2027, 5, 1).unwrap()).unwrap().into_value().as_ct_per_kwh()
}

#[test]
fn both_annual_notices_match_their_rounds() {
    for (commissioned, auction_year, rounds, published) in [
        (Date::ymd(2025, 12, 31).unwrap(), 2023, [dec!(7.35); 4], dec!(7.35)),
        (Date::ymd(2026, 1, 1).unwrap(), 2024, [dec!(7.35), dec!(7.35), dec!(7.35), dec!(7.23)], dec!(7.32)),
    ] {
        let p = turbine(commissioned, dec!(100)).with_statutory_wind(StatutoryWind::Conventional);
        let reference = p.wind_reference().unwrap().into_value();
        assert_eq!(reference.auction_year, auction_year);
        assert!(reference.source.starts_with("https://www.bundesnetzagentur.de/"));
        assert_eq!(reference.source.contains("Archiv_VergSaetze"), auction_year == 2023);
        assert_eq!(reference.to_string(), format!("{published} ct/kWh ({auction_year} auctions)"));
        assert_eq!(rounds.into_iter().sum::<Decimal>() / dec!(4), published);
        assert_eq!(reference.value.as_ct_per_kwh(), published);
        let p = at_site(p, dec!(100), Region::Other);
        assert_eq!(rate(p), published);
        let answer = p.applicable_value(commissioned).unwrap();
        assert_eq!(answer.value(), &reference.value);
        assert_eq!(answer.held(), None);
        for para in ["§ 46 Abs. 1", "§ 46 Abs. 2", "§ 36h Abs. 1"] {
            assert!(answer.basis().cites(Law::Eeg2023, para));
        }
    }
}

#[test]
fn regional_correction_and_rounding_reach_the_payment() {
    let wind = plant(2026);
    for (percent, region, expected) in [
        (dec!(90), Region::Other, dec!(7.83)),
        (dec!(95), Region::Other, dec!(7.58)),
        (dec!(50), Region::South, dec!(11.35)),
        (dec!(50), Region::Other, dec!(10.39)),
    ] {
        let p = at_site(wind, percent, region);
        assert_eq!(rate(p), expected);
        let tariff = p.feed_in_tariff(p.commissioned()).unwrap();
        assert_eq!(tariff.value().as_ct_per_kwh(), expected - dec!(0.40));
        assert!(tariff.basis().cites(Law::Eeg2023, "§ 46 Abs. 1"));
    }
}

#[test]
fn no_inference_from_size_or_absence_of_an_award() {
    let date = Date::ymd(2025, 3, 1).unwrap();
    let bare = turbine(date, dec!(50.001));
    assert!(matches!(bare.applicable_value(date), Err(Error::MissingFact { fact: Fact::StatutoryWind, .. })));
    let facts: Vec<_> = bare.missing_facts().collect();
    assert!(facts.contains(&Fact::StatutoryWind));
    assert!(facts.contains(&Fact::SiteQuality));
    let qualified = bare.with_statutory_wind(StatutoryWind::Conventional);
    assert!(matches!(
        qualified.applicable_value(date),
        Err(Error::MissingFact { fact: Fact::SiteQuality, .. })
    ));
    for p in [
        turbine(date, dec!(50)).with_statutory_wind(StatutoryWind::Conventional),
        bare.with_statutory_wind(StatutoryWind::Airborne),
        plant(2024),
        plant(2027),
    ] {
        assert_eq!(
            p.applicable_value(date),
            Err(Error::NoData { subject: Subject::StatutoryWind, date: p.commissioned() })
        );
        assert!(!p.missing_facts().any(|f| f == Fact::SiteQuality));
        assert_eq!(rate(p.with_value(Price::ct_per_kwh(dec!(6)))), dec!(6));
    }
    let tendered = qualified.with_tender(Tender::bid(date));
    assert!(matches!(tendered.applicable_value(date), Err(Error::MissingFact { fact: Fact::Award, .. })));
    let won = tendered.with_tender(Tender::awarded(date, date, Price::ct_per_kwh(dec!(7))));
    assert_eq!(rate(at_site(won, dec!(95), Region::Other)), dec!(7.25));
    assert_eq!(rate(won.with_value(Price::ct_per_kwh(dec!(8)))), dec!(8));
}

#[test]
fn interpolation_never_rounds_a_near_tie_to_a_tie() {
    // At 118% the factor is exactly 0.9, giving 6.615. Just above, it is strictly less.
    let p = plant(2025);
    assert_eq!(rate(at_site(p, dec!(118), Region::Other)), dec!(6.62));
    assert_eq!(rate(at_site(p, dec!(118.00000000000000000000000001), Region::Other)), dec!(6.61));
    let date = p.commissioned();
    let tender = |x| p.with_tender(Tender::awarded(date, date, Price::ct_per_kwh(x)));
    assert_eq!(rate(at_site(tender(dec!(-7.35)), dec!(118), Region::Other)), dec!(-6.62));
    assert_eq!(rate(at_site(tender(Decimal::MAX), dec!(100), Region::Other)), Decimal::MAX);
    assert_eq!(
        at_site(tender(Decimal::MAX), dec!(50), Region::South).applicable_value(date),
        Err(Error::Overflow)
    );
}

/// The same § 36h correction applies to an award. Use illustrative bases to exercise a
/// half-cent tie, both regional floors and the shared correction without changing § 46 data.
#[test]
fn shared_correction_on_known_bases() {
    let wind = plant(2026);
    let date = wind.commissioned();
    for (base, percent, region, expected) in [
        (dec!(6), dec!(100), Region::Other, dec!(6)),
        (dec!(7), dec!(100), Region::Other, dec!(7)),
        (dec!(7), dec!(90), Region::Other, dec!(7.49)),
        (dec!(7), dec!(95), Region::Other, dec!(7.25)),
        (dec!(7), dec!(50), Region::South, dec!(10.85)),
        (dec!(7), dec!(50), Region::Other, dec!(9.94)),
    ] {
        let tender = Tender::awarded(date, date, Price::ct_per_kwh(base));
        let p = at_site(wind.with_tender(tender), percent, region);
        assert!(matches!(p.wind_reference(), Err(Error::NotEntitled { .. })));
        assert_eq!(rate(p), expected);
        let value = p.applicable_value(date).unwrap();
        assert!(!value.basis().cites(Law::Eeg2023, "§ 46 Abs. 1"));
    }
}
