//! EEG 2027 payments (BT-Drs. 21/9691, Beschlüsse des 9. Ausschusses): §§ 21, 21b, 21d, 23b,
//! 25, 48, 49, 51, 51a, 53, Anlage 1, each held by § 104 Abs. 1 until the EU approval.

use eeg::rust_decimal::Decimal;
use eeg::{
    Date, Error, Extension, Fact, Fuel, Kilowatt, Law, Plant, Price, Provision, RefinancingContribution,
    Regime, SmartMeter, Solar, Subject, Technology, Tender,
};
use rust_decimal_macros::dec;

const ROOF: Solar = Solar::Building { full_feed_in: false };
const FULL: Solar = Solar::Building { full_feed_in: true };

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn ct(v: Decimal) -> Price {
    Price::ct_per_kwh(v)
}

fn solar(kind: Solar, kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(kind, Kilowatt::new(kw).unwrap(), commissioned)
}

fn p(para: &'static str) -> Provision {
    Provision { law: Law::Eeg2027, fassung: None, para }
}

fn value(plant: &Plant, day: Date) -> Decimal {
    plant.applicable_value(day).unwrap().into_value().as_ct_per_kwh()
}

fn tariff(plant: &Plant, day: Date) -> Decimal {
    plant.feed_in_tariff(day).unwrap().into_value().as_ct_per_kwh()
}

/// Mid-year days of 2027 – 2030.
fn years() -> [Date; 4] {
    [d(2027, 10, 1), d(2028, 6, 1), d(2029, 6, 1), d(2030, 6, 1)]
}

/// § 48 Abs. 2 S. 1 Nr. 1: 8 ct/kWh in 2027 and 2028, 7.5 in 2029, 7.4 after; § 53 Abs. 2 takes
/// 1, 0.5 and 0.4 ct/kWh off, so the tariff stays 7 ct/kWh.
#[test]
fn a_roof_of_march_2027_year_by_year() {
    let roof = solar(ROOF, dec!(9.8), d(2027, 3, 1));
    assert_eq!(years().map(|day| value(&roof, day)), [dec!(8.00), dec!(8.00), dec!(7.50), dec!(7.40)]);
    assert_eq!(years().map(|day| tariff(&roof, day)), [dec!(7.00); 4]);
    assert_eq!(
        roof.feed_in_tariff(d(2029, 6, 1)).unwrap().to_string(),
        "7.00 ct/kWh — § 48 Abs. 2 S. 1 Nr. 1 lit. b EEG 2027 · § 21 Abs. 1 S. 1 Nr. 1 EEG 2027 · § 53 Abs. 2 Nr. 2 EEG 2027, held by § 104 Abs. 1 EEG 2027"
    );
}

/// § 49 S. 1 names "§ 48 Absatz 1 und 2": 1 % from 2027-08-01 on the table, unrounded and
/// rounded once.
#[test]
fn the_degression_reaches_the_roof_table() {
    let roof = solar(ROOF, dec!(9.8), d(2027, 9, 1));
    assert_eq!(years().map(|day| value(&roof, day)), [dec!(7.92), dec!(7.92), dec!(7.43), dec!(7.33)]);
    assert_eq!(years().map(|day| tariff(&roof, day)), [dec!(6.92), dec!(6.92), dec!(6.93), dec!(6.93)]);
    assert!(roof.applicable_value(d(2027, 10, 1)).unwrap().basis().cites(Law::Eeg2027, "§ 49 S. 1"));

    let of_2029 = solar(ROOF, dec!(9.8), d(2029, 3, 1));
    assert_eq!(value(&of_2029, d(2029, 6, 1)), dec!(6.72));
    assert_eq!(value(&of_2029, d(2030, 6, 1)), dec!(6.63));
    assert_eq!(value(&solar(ROOF, dec!(9.8), d(2030, 3, 1)), d(2031, 6, 1)), dec!(6.03));
    // Commissioned on the day of the first step: degressed.
    assert_eq!(value(&solar(ROOF, dec!(9.8), d(2027, 8, 1)), d(2027, 10, 1)), dec!(7.92));
    assert_eq!(value(&solar(ROOF, dec!(9.8), d(2027, 7, 31)), d(2027, 10, 1)), dec!(8.00));
}

/// § 48 Abs. 1: 6.20 ct/kWh for everything else up to 1 MW; § 21 Abs. 1 S. 1 Nr. 1: a tariff
/// only under 20 kW.
#[test]
fn everything_else_is_six_twenty() {
    let day = d(2027, 6, 1);
    let roof = solar(ROOF, dec!(30), d(2027, 3, 1));
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1));
    assert_eq!(value(&roof, day), dec!(6.20));
    assert_eq!(value(&park, day), dec!(6.20));
    assert_eq!(park.applicable_value(day).unwrap().basis().to_string(), "§ 48 Abs. 1 EEG 2027");
    assert_eq!(roof.feed_in_tariff(day), Err(Error::NotEntitled { basis: p("§ 21 Abs. 1 S. 1 Nr. 1") }));
    assert_eq!(tariff(&solar(Solar::Other, dec!(15), d(2027, 3, 1)), day), dec!(5.80));
    // Degressed like the roof table.
    assert_eq!(value(&solar(Solar::Other, dec!(750), d(2027, 9, 1)), day), dec!(6.14));
    // Above 1 MW the value comes from a tender (§ 22 Abs. 3).
    let big = solar(Solar::Other, dec!(1000.1), d(2027, 3, 1));
    assert_eq!(
        big.applicable_value(day),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, basis: p("§ 22 Abs. 3") })
    );
    // A roof grouped to 20 kW or more is under Abs. 1 (§ 48 Abs. 2 S. 2, § 24 Abs. 1).
    let grouped = roof_of(dec!(9.8)).with_threshold_capacity(Kilowatt::new(dec!(20)).unwrap());
    assert_eq!(value(&grouped, day), dec!(6.20));
}

fn roof_of(kw: Decimal) -> Plant {
    solar(ROOF, kw, d(2027, 3, 1))
}

/// Garden plants up to 20 kW (§ 48 Abs. 1 S. 1 Nr. 1a), the house need not be unsuitable until
/// the ordinance of § 95 Nr. 3 (S. 4).
#[test]
fn garden_plants() {
    let garden = |kw| solar(Solar::Garden, kw, d(2027, 3, 1));
    let v = garden(dec!(20)).applicable_value(d(2027, 6, 1)).unwrap();
    assert_eq!(v.value(), &ct(dec!(6.20)));
    assert_eq!(v.basis().to_string(), "§ 48 Abs. 1 S. 1 Nr. 1a EEG 2027 · § 48 Abs. 1 S. 4 EEG 2027");
    assert!(matches!(
        garden(dec!(20.1)).applicable_value(d(2027, 6, 1)),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
}

/// § 48 Abs. 2a survives as printed: neither amended nor repealed, it adds to "Absatz 2".
#[test]
fn the_full_feed_in_bonus_survives_as_printed() {
    let day = d(2027, 6, 1);
    let small = solar(FULL, dec!(9.8), d(2027, 3, 1));
    let v = small.applicable_value(day).unwrap();
    assert_eq!(v.value(), &ct(dec!(12.80)));
    assert!(v.basis().cites(Law::Eeg2027, "§ 48 Abs. 2a"));
    assert_eq!(tariff(&small, day), dec!(11.80));
    // 10 kW at 4.8 and 5 kW at 3.8, weighted (§ 23c); the roof value is the table's.
    let fifteen = solar(FULL, dec!(15), d(2027, 3, 1));
    assert_eq!(value(&fifteen, day), dec!(8.00) + dec!(67) / dec!(15));
    // Not degressed: § 49 names Abs. 1 and 2 only.
    assert_eq!(value(&solar(FULL, dec!(9.8), d(2027, 9, 1)), day), dec!(12.72));
    // From 20 kW Abs. 2 does not apply, nor its bonus.
    assert_eq!(value(&solar(FULL, dec!(20), d(2027, 3, 1)), day), dec!(6.20));
}

/// § 104 Abs. 1: computed as the law reads, held until the approval is announced.
#[test]
fn every_answer_is_held() {
    let held = Some(p("§ 104 Abs. 1"));
    let day = d(2027, 6, 1);
    let roof = roof_of(dec!(9.8));
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1)).with_direct_marketing(true);
    let thirty = roof_of(dec!(30)).with_smart_meter(SmartMeter::None);
    assert_eq!(roof.applicable_value(day).unwrap().held(), held);
    assert_eq!(roof.feed_in_tariff(day).unwrap().held(), held);
    assert_eq!(thirty.pass_through(day, ct(dec!(4.508)), ct(dec!(0.4))).unwrap().held(), held);
    assert_eq!(park.market_premium(day, ct(dec!(4.508))).unwrap().held(), held);
    assert_eq!(park.refinancing_contribution(day, ct(dec!(7.5))).unwrap().held(), held);
    assert_eq!(park.support_end().unwrap().held(), held);
    assert_eq!(park.extension(&[]).unwrap().held(), held);
    // Earlier plants are not held.
    let old = solar(ROOF, dec!(9.8), d(2026, 12, 31));
    assert_eq!(old.applicable_value(day).unwrap().held(), None);
}

/// The commissioning year before the plant runs; the year of the electricity after.
#[test]
fn a_day_before_commissioning_is_the_commissioning_year() {
    let roof = solar(ROOF, dec!(9.8), d(2029, 3, 1));
    assert_eq!(value(&roof, d(2020, 1, 1)), value(&roof, d(2029, 6, 1)));
}

/// § 21 Abs. 1 S. 1 Nr. 3, § 23b, § 53 Abs. 3.
#[test]
fn pass_through() {
    let day = d(2027, 6, 1);
    let (jw, deduction) = (ct(dec!(4.508)), ct(dec!(0.4)));
    let thirty = roof_of(dec!(30));
    assert_eq!(
        thirty.pass_through(day, jw, deduction),
        Err(Error::MissingFact { fact: Fact::SmartMeter, basis: p("§ 53 Abs. 3") })
    );
    let paid = |plant: Plant, jw| plant.pass_through(day, jw, deduction).unwrap().into_value();
    assert_eq!(paid(thirty.with_smart_meter(SmartMeter::None), jw), ct(dec!(4.108)));
    assert_eq!(paid(thirty.with_smart_meter(SmartMeter::Installed(d(2027, 4, 1))), jw), ct(dec!(4.308)));
    assert_eq!(paid(thirty.with_smart_meter(SmartMeter::Installed(d(2027, 7, 1))), jw), ct(dec!(4.108)));
    assert_eq!(paid(thirty.with_smart_meter(SmartMeter::None), ct(dec!(12))), ct(dec!(9.60)));
    assert_eq!(paid(thirty.with_smart_meter(SmartMeter::None), ct(dec!(0.1))), Price::ZERO);
    assert_eq!(
        thirty
            .with_smart_meter(SmartMeter::None)
            .pass_through(day, jw, deduction)
            .unwrap()
            .basis()
            .to_string(),
        "§ 21 Abs. 1 S. 1 Nr. 3 EEG 2027 · § 23b EEG 2027 · § 53 Abs. 3 EEG 2027"
    );
    let not_open = Err(Error::NotEntitled { basis: p("§ 21 Abs. 1 S. 1 Nr. 3") });
    assert_eq!(
        roof_of(dec!(9.8)).with_smart_meter(SmartMeter::None).pass_through(day, jw, deduction),
        not_open
    );
    assert_eq!(
        roof_of(dec!(50)).with_smart_meter(SmartMeter::None).pass_through(day, jw, deduction),
        not_open
    );
    // § 21 Abs. 1 S. 2 bars plug-in devices from Nr. 1 only: they keep the pass-through of Nr. 3.
    let plug_in = solar(ROOF, dec!(0.8), d(2031, 3, 1)).with_plug_in().with_smart_meter(SmartMeter::None);
    assert_eq!(plug_in.pass_through(d(2031, 6, 1), jw, deduction).unwrap().into_value(), ct(dec!(4.108)));
    let of_2031 = solar(ROOF, dec!(9.8), d(2031, 1, 1)).with_smart_meter(SmartMeter::None);
    assert_eq!(of_2031.pass_through(d(2031, 6, 1), jw, deduction).unwrap().into_value(), ct(dec!(4.108)));
    assert_eq!(
        of_2031.feed_in_tariff(d(2031, 6, 1)),
        Err(Error::NotEntitled { basis: p("§ 21 Abs. 1 S. 1 Nr. 1") })
    );
    // A plant of EEG 2023 keeps its own claims; it is no post-support plant.
    let of_2026 = solar(ROOF, dec!(30), d(2026, 6, 1)).with_smart_meter(SmartMeter::None);
    assert_eq!(of_2026.pass_through(day, jw, deduction), Err(Error::NotEntitled { basis: p("§ 3 Nr. 3a") }));
}

/// § 100 Abs. 5 EEG 2027: a plant commissioned before 2021 whose support has ended and that had a
/// feed-in tariff claim on 2020-12-31 is paid the pass-through of § 21 Abs. 1 S. 1 Nr. 3 lit. c
/// until 2032-12-31 (§ 25 Abs. 2).
#[test]
fn post_support_plants() {
    let (jw, deduction) = (ct(dec!(4.508)), ct(dec!(0.4)));
    let ü20 = |kw, commissioned| {
        solar(ROOF, kw, commissioned).with_tariff_on_2020_12_31(true).with_smart_meter(SmartMeter::None)
    };
    let of_2004 = ü20(dec!(5), d(2004, 6, 1));
    assert_eq!(of_2004.support_end().unwrap().to_string(), "2024-12-31 — § 9 Abs. 1 EEG 2000");
    let paid = of_2004.pass_through(d(2027, 6, 1), jw, deduction).unwrap();
    assert_eq!(*paid.value(), ct(dec!(4.108)));
    assert_eq!(paid.held(), None, "support ended before EEG 2027: nothing new to approve");
    assert_eq!(
        paid.basis().to_string(),
        "§ 100 Abs. 5 EEG 2027 · § 21 Abs. 1 S. 1 Nr. 3 lit. c EEG 2027 · § 23b EEG 2027 · § 53 Abs. 3 EEG 2027 · § 25 Abs. 2 EEG 2027"
    );
    let at = |plant: &Plant, jw| plant.pass_through(d(2027, 6, 1), jw, deduction).unwrap().into_value();
    assert_eq!(at(&of_2004, ct(dec!(12))), ct(dec!(9.60)));
    let metered = of_2004.with_smart_meter(SmartMeter::Installed(d(2025, 1, 1)));
    assert_eq!(at(&metered, jw), ct(dec!(4.308)));

    // Support of a roof of 2008 runs to 2028-12-31; the pass-through after it is new, and held.
    let of_2008 = ü20(dec!(9.8), d(2008, 5, 1));
    let not_post_support = Err(Error::NotEntitled { basis: p("§ 3 Nr. 3a") });
    assert_eq!(of_2008.pass_through(d(2027, 6, 1), jw, deduction), not_post_support);
    let later = of_2008.pass_through(d(2029, 6, 1), jw, deduction).unwrap();
    assert_eq!((*later.value(), later.held()), (ct(dec!(4.108)), Some(p("§ 104 Abs. 1"))));

    // Support ending on 2026-12-31 starts the claim on 2027-01-01: held.
    let of_2006 = ü20(dec!(9.8), d(2006, 3, 1)).pass_through(d(2027, 1, 1), jw, deduction).unwrap();
    assert_eq!(of_2006.held(), Some(p("§ 104 Abs. 1")));

    // Until 2032-12-31.
    assert_eq!(
        of_2004.pass_through(d(2033, 1, 1), jw, deduction),
        Err(Error::NotEntitled { basis: p("§ 25 Abs. 2") })
    );
    // Not onshore wind, not after 2020, not above 100 kW.
    let wind = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(80)).unwrap(), d(2002, 1, 1))
        .with_tariff_on_2020_12_31(true);
    assert_eq!(wind.pass_through(d(2027, 6, 1), jw, deduction), not_post_support);
    assert_eq!(ü20(dec!(101), d(2004, 6, 1)).pass_through(d(2027, 6, 1), jw, deduction), not_post_support);
    assert_eq!(ü20(dec!(9.8), d(2021, 1, 1)).pass_through(d(2041, 6, 1), jw, deduction), not_post_support);
    // The tariff claim on 2020-12-31 is a fact the caller states, and a form asks for it.
    let bare = solar(ROOF, dec!(5), d(2004, 6, 1));
    assert_eq!(bare.missing_facts().collect::<Vec<_>>(), [Fact::TariffAtEndOf2020, Fact::SmartMeter]);
    assert_eq!(of_2004.missing_facts().count(), 0);
    let unstated = bare.with_smart_meter(SmartMeter::None);
    assert_eq!(
        unstated.pass_through(d(2027, 6, 1), jw, deduction),
        Err(Error::MissingFact { fact: Fact::TariffAtEndOf2020, basis: p("§ 100 Abs. 5") })
    );
    // A plant direct-marketed on 2020-12-31 is not moved by § 100 Abs. 5.
    let marketed = of_2004.with_tariff_on_2020_12_31(false);
    assert_eq!(
        marketed.pass_through(d(2027, 6, 1), jw, deduction),
        Err(Error::NoData { subject: Subject::PassThrough, date: d(2027, 6, 1) })
    );
    // EEG 2023 pays the days from 2023 alike (§ 100 Abs. 7), law in force; EEG 2021 those before.
    let in_force = |para| Provision { law: Law::Eeg2023, fassung: None, para };
    let of_2026 = of_2004.pass_through(d(2026, 6, 1), jw, deduction).unwrap();
    assert_eq!((*of_2026.value(), of_2026.held()), (ct(dec!(4.108)), None));
    assert_eq!(
        of_2026.basis().to_string(),
        "§ 100 Abs. 7 EEG 2023 · § 21 Abs. 1 S. 1 Nr. 4 EEG 2023 · § 23b EEG 2023 · § 53 Abs. 4 EEG 2023 · § 25 Abs. 2 EEG 2023"
    );
    assert_eq!(metered.pass_through(d(2026, 6, 1), jw, deduction).unwrap().into_value(), ct(dec!(4.308)));
    assert_eq!(
        of_2008.pass_through(d(2026, 6, 1), jw, deduction),
        Err(Error::NotEntitled { basis: in_force("§ 3 Nr. 3a") })
    );
    assert_eq!(
        unstated.pass_through(d(2025, 6, 1), jw, deduction),
        Err(Error::MissingFact { fact: Fact::TariffAtEndOf2020, basis: in_force("§ 100 Abs. 7") })
    );
    let unmetered = solar(ROOF, dec!(5), d(2004, 6, 1)).with_tariff_on_2020_12_31(true);
    assert_eq!(
        unmetered.pass_through(d(2025, 6, 1), jw, deduction),
        Err(Error::MissingFact { fact: Fact::SmartMeter, basis: in_force("§ 53 Abs. 4") })
    );
    assert_eq!(
        of_2004.pass_through(d(2022, 6, 1), jw, deduction),
        Err(Error::NoData { subject: Subject::PassThrough, date: d(2022, 6, 1) })
    );
}

/// Before 2014 each law ran 20 years past the commissioning year; a plant older than the EEG
/// counts as commissioned in 2000 (§ 9 Abs. 1 EEG 2000).
#[test]
fn support_before_2014() {
    let end = |commissioned| solar(ROOF, dec!(5), commissioned).support_end().unwrap().to_string();
    assert_eq!(end(d(1995, 3, 1)), "2020-12-31 — § 9 Abs. 1 EEG 2000");
    assert_eq!(end(d(2004, 7, 31)), "2024-12-31 — § 9 Abs. 1 EEG 2000");
    assert_eq!(end(d(2004, 8, 1)), "2024-12-31 — § 12 Abs. 3 EEG 2004");
    assert_eq!(end(d(2010, 1, 1)), "2030-12-31 — § 21 Abs. 2 EEG 2009");
    assert_eq!(end(d(2014, 7, 31)), "2034-12-31 — § 21 Abs. 2 EEG 2012");
    let hydro = Plant::new(Technology::Hydro, Kilowatt::new(dec!(80)).unwrap(), d(2005, 1, 1));
    assert_eq!(
        hydro.support_end(),
        Err(Error::NoData { subject: Subject::SupportPeriod, date: d(2005, 1, 1) })
    );
}

/// § 21b Abs. 6: a roof under 20 kW first assigned to the market premium by 2028-12-31 has no
/// tariff from that day.
#[test]
fn the_market_premium_is_a_one_way_street() {
    let roof = roof_of(dec!(9.8)).with_market_premium_since(d(2027, 6, 1));
    assert_eq!(tariff(&roof, d(2027, 5, 31)), dec!(7.00));
    assert_eq!(roof.feed_in_tariff(d(2027, 6, 1)), Err(Error::NotEntitled { basis: p("§ 21b Abs. 6") }));
    let later = roof_of(dec!(9.8)).with_market_premium_since(d(2029, 1, 1));
    assert_eq!(tariff(&later, d(2029, 6, 1)), dec!(7.00));
}

/// § 21 Abs. 1 S. 2, § 20 Abs. 1 S. 3; § 21 Abs. 1 has no Ausfallvergütung.
#[test]
fn plug_in_devices_and_the_fallback() {
    let day = d(2027, 6, 1);
    let device = roof_of(dec!(0.8)).with_plug_in();
    assert_eq!(device.feed_in_tariff(day), Err(Error::NotEntitled { basis: p("§ 21 Abs. 1 S. 2") }));
    assert_eq!(
        device.market_premium(day, ct(dec!(4))),
        Err(Error::NotEntitled { basis: p("§ 20 Abs. 1 S. 3") })
    );
    assert_eq!(value(&device, day), dec!(8.00));
    let big = solar(Solar::Other, dec!(150), d(2027, 3, 1));
    assert_eq!(big.fallback_tariff(), Err(Error::NotEntitled { basis: p("§ 21 Abs. 1") }));
}

/// Anlage 1 Nr. 3 and 4.
#[test]
fn premium_and_refinancing_contribution() {
    let day = d(2027, 6, 1);
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1)).with_direct_marketing(true);
    let premium = park.market_premium(day, ct(dec!(4.508))).unwrap();
    assert_eq!(premium.value(), &ct(dec!(1.692)));
    assert_eq!(
        premium.basis().to_string(),
        "§ 48 Abs. 1 EEG 2027 · Anlage 1 Nr. 3 EEG 2027 · Anlage 1 Nr. 2 EEG 2027"
    );
    assert_eq!(park.market_premium(day, ct(dec!(7.5))).unwrap().into_value(), Price::ZERO);
    let rb = park.refinancing_contribution(day, ct(dec!(7.5))).unwrap().into_value();
    assert_eq!(rb, RefinancingContribution { yearly: ct(dec!(1.30)), minimum_revenue: ct(dec!(0.5)) });
    assert_eq!(rb.at(ct(dec!(1.00))), Ok(ct(dec!(0.50))));
    assert_eq!(rb.at(ct(dec!(0.30))), Ok(Price::ZERO));
    assert_eq!(rb.at(ct(dec!(1.80))), Ok(ct(dec!(1.30))));
    assert_eq!(rb.at(ct(dec!(5.00))), Ok(ct(dec!(1.30))));
    assert_eq!(rb.to_string(), "1.30 ct/kWh a year, minimum revenue 0.5 ct/kWh");
    let low = park.refinancing_contribution(day, ct(dec!(4))).unwrap().into_value();
    assert_eq!(low.yearly, Price::ZERO);
}

/// § 21d Abs. 1, 2: from 200 kW, with an award or in direct marketing; not biomass other than
/// sewage and landfill gas.
#[test]
fn who_owes_the_contribution() {
    let day = d(2027, 6, 1);
    let jw = ct(dec!(9));
    let plant =
        |tech, kw| Plant::new(tech, Kilowatt::new(kw).unwrap(), d(2027, 3, 1)).with_value(ct(dec!(8)));
    let owes = |p: Plant| p.refinancing_contribution(day, jw).map(|c| c.into_value().yearly);
    let abs_1 = Err(Error::NotEntitled { basis: p("§ 21d Abs. 1") });
    assert_eq!(owes(solar(Solar::Other, dec!(150), d(2027, 3, 1)).with_direct_marketing(true)), abs_1);
    assert_eq!(owes(solar(Solar::Other, dec!(500), d(2027, 3, 1)).with_direct_marketing(false)), abs_1);
    assert_eq!(
        owes(plant(Technology::Biomass(Fuel::Biogas), dec!(500)).with_direct_marketing(true)),
        Err(Error::NotEntitled { basis: p("§ 21d Abs. 2") })
    );
    assert_eq!(owes(plant(Technology::Gas, dec!(500)).with_direct_marketing(true)), Ok(ct(dec!(1))));
    assert_eq!(
        owes(solar(Solar::Other, dec!(500), d(2027, 3, 1))),
        Err(Error::MissingFact { fact: Fact::DirectMarketing, basis: p("§ 21d Abs. 1") })
    );
    let awarded = Plant::new(Technology::WindOffshore, Kilowatt::new(dec!(500000)).unwrap(), d(2030, 3, 1))
        .with_tender(Tender::awarded(d(2027, 8, 1), d(2027, 10, 1), ct(dec!(6))));
    let rb = awarded.refinancing_contribution(day, jw).unwrap().into_value();
    assert_eq!(rb, RefinancingContribution { yearly: ct(dec!(3)), minimum_revenue: ct(dec!(1.5)) });
    let old = solar(Solar::Other, dec!(750), d(2026, 6, 1)).with_direct_marketing(true);
    assert_eq!(owes(old), abs_1);
}

/// § 51 Abs. 1 Nr. 1, Abs. 2 EEG 2027.
#[test]
fn negative_prices_for_the_new_cohort() {
    let day = d(2027, 6, 1);
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1));
    let rule = park.negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::Eeg2027);
    assert_eq!(rule.basis_on(day).unwrap().to_string(), "§ 51 Abs. 1 Nr. 1 EEG 2027");

    let fifty = solar(Solar::Other, dec!(50), d(2027, 3, 1)).with_smart_meter(SmartMeter::None);
    let exempt = |p: Plant| p.negative_price_rule().and_then(|r| r.exemption_on(day));
    assert_eq!(exempt(fifty.with_direct_marketing(false)), Ok(Some(p("§ 51 Abs. 2 S. 1 Nr. 1"))));
    assert_eq!(exempt(fifty.with_direct_marketing(true)), Ok(None));
    assert_eq!(
        exempt(fifty),
        Err(Error::MissingFact { fact: Fact::DirectMarketing, basis: p("§ 51 Abs. 2 S. 1 Nr. 1") })
    );
    // Until the end of the year the smart meter is installed.
    let metered = fifty.with_direct_marketing(false).with_smart_meter(SmartMeter::Installed(d(2027, 3, 1)));
    assert_eq!(exempt(metered), Ok(Some(p("§ 51 Abs. 2 S. 1 Nr. 1"))));
    assert_eq!(metered.negative_price_rule().unwrap().exemption_on(d(2028, 1, 1)), Ok(None));
    // A direct-marketed plant needs no smart-meter statement.
    let unmetered = solar(Solar::Other, dec!(50), d(2027, 3, 1)).with_direct_marketing(true);
    assert_eq!(exempt(unmetered), Ok(None));
    // Under 2 kW until the Festlegung (Abs. 2 Nr. 2).
    assert_eq!(exempt(roof_of(dec!(1.5))), Ok(Some(p("§ 51 Abs. 2 S. 1 Nr. 2"))));
}

/// § 51 Abs. 1 Nr. 2: from 2030 also the intraday reference price, which awaits its ordinance.
#[test]
fn from_2030_the_intraday_price_awaits_its_ordinance() {
    let late = solar(Solar::Other, dec!(750), d(2030, 1, 1));
    assert_eq!(
        late.regime(),
        Err(Error::NoData { subject: Subject::IntradayReferencePrice, date: d(2030, 1, 1) })
    );
    let bid_2029 = solar(Solar::Other, dec!(5000), d(2031, 6, 1)).with_tender(Tender::awarded(
        d(2029, 12, 1),
        d(2030, 2, 1),
        ct(dec!(5)),
    ));
    assert_eq!(bid_2029.regime(), Ok(Regime::Eeg2027));
}

/// § 51b EEG 2027: tendered biogas, zero at or below 2 ct/kWh.
#[test]
fn tendered_biogas_keeps_two_cents() {
    let biogas =
        Plant::new(Technology::Biomass(Fuel::Biogas), Kilowatt::new(dec!(500)).unwrap(), d(2028, 6, 1))
            .with_tender(Tender::awarded(d(2027, 4, 1), d(2027, 6, 1), ct(dec!(19))));
    let rule = biogas.negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::TwoCents);
    assert_eq!(rule.basis_on(d(2028, 7, 1)).unwrap().to_string(), "§ 51b EEG 2027");
    assert_eq!(biogas.extension(&[]).unwrap().basis().to_string(), "§ 51b EEG 2027");
}

/// § 25 Abs. 1, § 51a EEG 2027.
#[test]
fn support_period_and_extension() {
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1));
    let end = park.support_end().unwrap();
    assert_eq!(end.value(), &d(2047, 12, 31));
    assert_eq!(end.basis().to_string(), "§ 25 Abs. 1 EEG 2027");
    let ext = park.extension(&[(2027, 2000)]).unwrap();
    assert_eq!(ext.value(), &Extension::FullLoadQuarterHours(1000));
    assert_eq!(ext.basis().to_string(), "§ 51a Abs. 1 EEG 2027 · § 51a Abs. 2 EEG 2027");
    let wind = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(750)).unwrap(), d(2027, 3, 1))
        .with_value(ct(dec!(7)))
        .with_direct_marketing(true);
    assert_eq!(wind.extension(&[(2027, 200)]).unwrap().into_value(), Extension::Days(3));
}

/// What EEG 2027 rewrites and the crate does not build.
#[test]
fn rewritten_provisions_are_not_guessed() {
    let day = d(2027, 6, 1);
    assert_eq!(
        roof_of(dec!(9.8)).tenant_supplement(),
        Err(Error::NoData { subject: Subject::TenantSupplement, date: d(2027, 3, 1) })
    );
    let wind = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(5600)).unwrap(), d(2028, 6, 1))
        .with_tender(Tender::awarded(d(2027, 2, 1), d(2027, 4, 1), ct(dec!(7))));
    assert_eq!(
        wind.applicable_value(day),
        Err(Error::NoData { subject: Subject::WindCorrection, date: d(2027, 2, 1) })
    );
}

/// § 21e: a waiver ends premium and contribution on 1 January of the second year after the
/// notice; notified after the ninth calendar year after commissioning, it has no effect.
#[test]
fn the_premium_waiver() {
    let park = solar(Solar::Other, dec!(750), d(2027, 3, 1)).with_direct_marketing(true);
    let waived = park.with_premium_waiver(d(2027, 5, 1));
    let jw = ct(dec!(7.5));
    assert!(waived.market_premium(d(2028, 12, 31), ct(dec!(4))).is_ok());
    assert!(waived.refinancing_contribution(d(2028, 12, 31), jw).is_ok());
    let gone = Err(Error::NotEntitled { basis: p("§ 21e Abs. 1") });
    assert_eq!(waived.market_premium(d(2029, 1, 1), ct(dec!(4))).map(|_| ()), gone);
    assert_eq!(waived.refinancing_contribution(d(2029, 1, 1), jw).map(|_| ()), gone);
    // The tariff of a small plant is untouched.
    let roof = roof_of(dec!(9.8)).with_premium_waiver(d(2027, 5, 1));
    assert_eq!(tariff(&roof, d(2030, 6, 1)), dec!(7.00));
    // Too late: 2037 is the tenth calendar year after 2027.
    let late = park.with_premium_waiver(d(2037, 1, 1));
    assert!(late.market_premium(d(2040, 1, 1), ct(dec!(4))).is_ok());
    assert!(park.with_premium_waiver(d(2036, 12, 31)).market_premium(d(2038, 1, 1), ct(dec!(4))).is_err());
}
