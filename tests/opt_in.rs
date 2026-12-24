//! § 102 EEG 2027: an older plant opts into §§ 51 and 51a for 0.6 ct/kWh. BGBl. 2026 I Nr. 426,
//! page 46.

use eeg::rust_decimal::Decimal;
use eeg::{
    Date, Error, Extension, Fact, Fuel, Granularity, Kilowatt, Law, Plant, Price, Provision, QuarterHour,
    Regime, SmartMeter, Solar, Status, Technology, Tender,
};
use rust_decimal_macros::dec;

const ROOF: Solar = Solar::Building { full_feed_in: false };
const METER: SmartMeter = SmartMeter::InstalledBefore(2026);

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn ct(v: Decimal) -> Price {
    Price::ct_per_kwh(v)
}

fn roof(kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(ROOF, Kilowatt::new(kw).unwrap(), commissioned)
}

fn p(para: &'static str) -> Provision {
    Provision { law: Law::Eeg2027, fassung: None, para }
}

fn difference(a: Price, b: Price) -> Price {
    ct(a.as_ct_per_kwh() - b.as_ct_per_kwh())
}

const REFUSED: Error =
    Error::NotEntitled { basis: Provision { law: Law::Eeg2027, fassung: None, para: "§ 102" } };

#[test]
fn value_rule_and_hold_begin_together() {
    let effective = d(2027, 1, 1);
    let eve = d(2026, 12, 31);
    // One plant of each rule § 102 is open to, all below that rule's size threshold or not.
    for (start, regime) in [
        (d(2014, 9, 1), Regime::NotApplicable),
        (d(2018, 6, 1), Regime::SixHours),
        (d(2021, 9, 1), Regime::FourHours),
        (d(2023, 6, 1), Regime::YearlyHours),
        (d(2025, 2, 24), Regime::YearlyHours),
    ] {
        for kw in [dec!(1.5), dec!(9.8), dec!(300), dec!(700)] {
            let plain = roof(kw, start).with_smart_meter(METER);
            let opted = plain.with_opt_in(effective);
            assert_eq!(opted.regime(), Ok(regime), "the cohort stays");

            let (value, raised) = (plain.applicable_value(effective), opted.applicable_value(effective));
            let (value, raised) = (value.unwrap(), raised.unwrap());
            assert_eq!(difference(*raised.value(), *value.value()), ct(dec!(0.6)));
            assert!(raised.basis().cites(Law::Eeg2027, "§ 102"));
            assert_eq!((value.held(), raised.held()), (None, Some(p("§ 104 Abs. 1"))));
            assert_eq!(opted.applicable_value(eve), plain.applicable_value(eve));

            let (old, rule) = (plain.negative_price_rule().unwrap(), opted.negative_price_rule().unwrap());
            assert_eq!((rule.regime_on(eve), rule.regime_on(effective)), (regime, Regime::Eeg2027));
            assert_eq!((rule.held_on(eve), rule.held_on(effective)), (None, Some(p("§ 104 Abs. 1"))));
            assert_eq!(rule.granularity_on(eve), old.granularity_on(eve));
            assert_eq!(rule.basis_on(eve), old.basis_on(eve));
            // Only the exemption under 2 kW is left.
            let (granularity, basis) = if kw < dec!(2) {
                (Granularity::NotApplicable, "§ 51 Abs. 2 S. 1 Nr. 2 EEG 2027")
            } else {
                (Granularity::PerQuarterHour, "§ 102 EEG 2027 · § 51 Abs. 1 Nr. 1 EEG 2027")
            };
            assert_eq!(rule.granularity_on(effective), Ok(granularity));
            assert_eq!(rule.basis_on(effective).unwrap().to_string(), basis);
        }
    }
}

type Pay<'a> = dyn Fn(&Plant, Date) -> Result<eeg::Cited<Price>, Error> + 'a;

#[test]
fn every_payment_on_the_value_is_raised() {
    let (eve, day) = (d(2027, 12, 31), d(2028, 1, 1));
    let raised = |plant: Plant, pay: &Pay| {
        let plant = plant.with_smart_meter(SmartMeter::Installed(d(2027, 5, 1))).with_opt_in(day);
        let (before, after) = (pay(&plant, eve).unwrap(), pay(&plant, day).unwrap());
        assert_eq!((before.held(), after.held()), (None, Some(p("§ 104 Abs. 1"))));
        difference(after.into_value(), before.into_value())
    };
    let tariff = |plant: &Plant, on| plant.feed_in_tariff(on);
    assert_eq!(raised(roof(dec!(9.8), d(2023, 6, 1)), &tariff), ct(dec!(0.6)));
    assert_eq!(raised(roof(dec!(9.8), d(2015, 6, 1)), &tariff), ct(dec!(0.6)));
    assert_eq!(
        raised(roof(dec!(300), d(2023, 6, 1)), &|plant, on| plant.market_premium(on, ct(dec!(4)))),
        ct(dec!(0.6))
    );
    // The Ausfallvergütung is 80 % of the raised value.
    assert_eq!(
        raised(roof(dec!(300), d(2018, 6, 1)), &|plant, on| plant.fallback_tariff(on)),
        ct(dec!(0.48))
    );
    // A stated value and an award are raised too; the tenant supplement has a value of its own.
    let stated = Plant::new(Technology::Hydro, Kilowatt::new(dec!(700)).unwrap(), d(2012, 6, 1));
    assert_eq!(
        raised(stated.with_value(ct(dec!(8))), &|plant, on| plant.applicable_value(on)),
        ct(dec!(0.6))
    );
    let bid = d(2022, 3, 1);
    let awarded = roof(dec!(900), d(2023, 6, 1)).with_tender(Tender::awarded(bid, bid, ct(dec!(8.1))));
    assert_eq!(raised(awarded, &|plant, on| plant.applicable_value(on)), ct(dec!(0.6)));
    let tenants = roof(dec!(10), d(2023, 6, 1)).with_smart_meter(METER);
    assert_eq!(tenants.with_opt_in(day).tenant_supplement(), tenants.tenant_supplement());
}

/// The longest chain of provisions is kept: grouped, across bands, opted in.
#[test]
fn no_provision_is_dropped() {
    for start in [d(2018, 6, 1), d(2021, 9, 1), d(2022, 10, 1), d(2024, 6, 1)] {
        let plant = roof(dec!(30), start)
            .with_threshold_capacity(Kilowatt::new(dec!(60)).unwrap())
            .with_smart_meter(METER)
            .with_opt_in(d(2027, 1, 1));
        let premium = plant.market_premium(d(2027, 1, 1), ct(dec!(4))).unwrap();
        let last = if start < d(2023, 1, 1) { "§ 100 Abs. 43" } else { "Anlage 1 Nr. 2" };
        assert!(premium.basis().cites(Law::Eeg2023, last), "{premium}");
        assert!(premium.basis().cites(Law::Eeg2027, "§ 102"), "{premium}");
        let tariff = plant.feed_in_tariff(d(2027, 1, 1)).unwrap();
        assert!(tariff.basis().iter().any(|p| p.para.starts_with("§ 53")), "{tariff}");
    }
}

#[test]
fn who_cannot_opt_in() {
    let day = d(2028, 1, 1);
    let kw = Kilowatt::new(dec!(500)).unwrap();
    let bid = Tender::awarded(d(2025, 4, 1), d(2025, 6, 1), ct(dec!(18)));
    // Their rule already reduces the value at once: § 51 since 25.02.2025, § 51b, EEG 2027.
    for plant in [
        roof(dec!(300), d(2025, 2, 25)),
        roof(dec!(300), d(2027, 1, 1)),
        Plant::new(Technology::Biomass(Fuel::Biogas), kw, d(2026, 6, 1)).with_tender(bid),
    ] {
        let opted = plant.with_smart_meter(METER).with_opt_in(day);
        assert_eq!(opted.applicable_value(day), Err(REFUSED));
        assert_eq!(opted.negative_price_rule(), Err(REFUSED));
        assert_eq!(opted.extension(&[]), Err(REFUSED));
    }
}

/// "frühestens zum Ablauf des Kalenderjahres, in dem die Anlage mit einem intelligenten
/// Messsystem ausgestattet wird"
#[test]
fn the_smart_meter_sets_the_earliest_day() {
    let plant = roof(dec!(300), d(2023, 6, 1));
    let from = |meter, day| plant.with_smart_meter(meter).with_opt_in(day).applicable_value(day).map(|_| ());
    assert_eq!(from(SmartMeter::Installed(d(2027, 1, 1)), d(2027, 12, 31)), Err(REFUSED));
    assert_eq!(from(SmartMeter::Installed(d(2027, 12, 31)), d(2028, 1, 1)), Ok(()));
    assert_eq!(from(SmartMeter::InstalledBefore(2028), d(2027, 6, 1)), Err(REFUSED));
    assert_eq!(from(SmartMeter::InstalledBefore(2028), d(2028, 1, 1)), Ok(()));
    assert_eq!(from(SmartMeter::None, d(2028, 1, 1)), Err(REFUSED));
    // Not before the Act.
    assert_eq!(from(METER, d(2026, 12, 31)), Err(REFUSED));

    let unstated = plant.with_opt_in(d(2028, 1, 1));
    let missing = Error::MissingFact { fact: Fact::SmartMeter, basis: p("§ 102") };
    assert_eq!(unstated.negative_price_rule(), Err(missing));
    assert!(unstated.missing_facts().any(|fact| fact == Fact::SmartMeter));
}

/// A run across the first day: its old hours count the whole run, its new quarter hours count
/// for themselves.
#[test]
fn a_run_across_the_first_day() {
    let day = d(2028, 1, 1);
    // Four hours are needed (§ 51 EEG 2021).
    let plant = roof(dec!(700), d(2021, 9, 1)).with_smart_meter(METER).with_opt_in(day);
    let rule = plant.negative_price_rule().unwrap();
    let midnight = QuarterHour::start_of(day);
    // Negative for `before` quarter hours of the old year and `after` of the new, in 8 + 8 hours.
    let zeroed = |before: i64, after: i64| {
        let prices: Vec<_> = (-32..32)
            .map(|i| (midnight + i, ct(if (-before..after).contains(&i) { dec!(-1) } else { dec!(1) })))
            .collect();
        let view = rule.apply(&prices).unwrap();
        assert_eq!(view.undetermined_quarter_hours(), 0);
        assert_eq!(view.status(midnight + after), Some(Status::Paid));
        (view.within_day(d(2027, 12, 31)).zeroed_quarter_hours(), view.within_day(day).zeroed_quarter_hours())
    };
    assert_eq!(zeroed(8, 8), (8, 8));
    assert_eq!(zeroed(8, 4), (0, 4));
    assert_eq!(zeroed(0, 1), (0, 1));
    assert_eq!(rule.zeroes(midnight, ct(dec!(-0.01))), Ok(Some(true)));
    assert_eq!(rule.zeroes(midnight + -1, ct(dec!(-0.01))), Ok(None));
}

#[test]
fn support_is_extended_from_the_opt_in() {
    let counts = [(2026, 5000), (2027, 960)];
    let opt = |plant: Plant| plant.with_smart_meter(METER).with_opt_in(d(2027, 1, 1));
    // Without the opt-in a plant with a statutory value has no extension.
    let solar = roof(dec!(700), d(2023, 6, 1));
    assert_eq!(solar.extension(&counts).unwrap().into_value(), Extension::None);
    let extension = opt(solar).extension(&counts).unwrap();
    assert_eq!(
        extension.to_string(),
        "480 Volllastviertelstunden — § 102 EEG 2027 · § 51a Abs. 1 EEG 2027 · § 51a Abs. 2 EEG 2027, \
         held by § 104 Abs. 1 EEG 2027"
    );
    let hydro = Plant::new(Technology::Hydro, Kilowatt::new(dec!(700)).unwrap(), d(2021, 9, 1));
    assert_eq!(opt(hydro).extension(&counts).unwrap().into_value(), Extension::Days(10));

    // The 19 calendar years after commissioning still bound it.
    let old = opt(roof(dec!(700), d(2010, 6, 1)));
    assert_eq!(
        old.extension(&[(2029, 4), (2030, 400)]).unwrap().into_value(),
        Extension::FullLoadQuarterHours(2)
    );
}
