//! § 51, § 51b and § 51a: worked cases for each version and the edge cases.

use eeg::rust_decimal::Decimal;
use eeg::{
    Date, Error, Exemptions, Extension, Fact, Fuel, Granularity, Kilowatt, Law, Plant, Price, QuarterHour,
    Regime, SmartMeter, Solar, Status, Technology, Tender,
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

fn rooftop(kw: Decimal, commissioned: Date) -> Plant {
    Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(kw).unwrap(), commissioned)
}

/// Quarter-hour prices in €/MWh from `start`.
fn quarter_hours(start: QuarterHour, eur: &[i64]) -> Vec<(QuarterHour, Price)> {
    eur.iter().enumerate().map(|(i, p)| (start + i as i64, Price::eur_per_mwh(Decimal::from(*p)))).collect()
}

/// Hourly prices in €/MWh from `start`, one entry per hour.
fn hours(start: QuarterHour, eur: &[i64]) -> Vec<(QuarterHour, Price)> {
    eur.iter()
        .enumerate()
        .map(|(i, p)| (start + 4 * i as i64, Price::eur_per_mwh(Decimal::from(*p))))
        .collect()
}

/// Hourly prices expanded to quarter hours.
fn hours_as_quarter_hours(start: QuarterHour, eur: &[i64]) -> Vec<(QuarterHour, Price)> {
    let qh: Vec<i64> = eur.iter().flat_map(|p| [*p; 4]).collect();
    quarter_hours(start, &qh)
}

fn at(day: Date, hour: i64) -> QuarterHour {
    QuarterHour::start_of(day) + 4 * hour
}

fn statuses(view: &eeg::Classification<'_>) -> String {
    view.iter()
        .map(|(_, s)| match s {
            Status::Paid => '.',
            Status::Zeroed => 'Z',
            Status::Undetermined => '?',
        })
        .collect()
}

#[test]
fn two_hours_in_2026_by_the_hour_mean() {
    let rule = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::YearlyHours);
    assert_eq!(rule.granularity_on(d(2026, 3, 1)), Ok(Granularity::HourRuns { hours: 2 }));
    // 10:00 positive; 11:00 and 12:00 negative on average (12:15 is positive); 13:00 positive;
    // 14:00 negative alone.
    let prices = quarter_hours(
        at(d(2026, 3, 8), 10),
        &[5, 5, 5, 5, -10, -10, -10, -10, -10, 8, -10, -10, 1, 1, 1, 1, -3, -3, -3, -3, 2, 2, 2, 2],
    );
    let view = rule.apply(&prices).unwrap();
    assert_eq!(statuses(&view), "....ZZZZZZZZ............");
    // Cut after 14:00, its one-hour run touches the series end and may still grow.
    let open = rule.apply(&prices[..20]).unwrap();
    assert_eq!(statuses(&open), "....ZZZZZZZZ....????");
}

#[test]
fn three_hours_in_2024() {
    let rule = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(rule.granularity_on(d(2024, 5, 12)), Ok(Granularity::HourRuns { hours: 3 }));
    // Hourly prices, 2024: a two-hour run is paid, a three-hour run zeroed.
    let prices = hours(at(d(2024, 5, 12), 9), &[5, -1, -1, 5, -1, -1, -1, 5]);
    let view = rule.apply(&prices).unwrap();
    assert_eq!(statuses(&view), "................ZZZZZZZZZZZZ....");
}

#[test]
fn no_rule_before_2016() {
    let plant = rooftop(dec!(750), d(2015, 12, 31));
    let rule = plant.negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::NotApplicable);
    assert!(rule.basis_on(d(2026, 3, 1)).unwrap().cites(Law::Eeg2014, "§ 24 Abs. 3 Nr. 1"));
    let prices = hours_as_quarter_hours(at(d(2026, 3, 1), 0), &[-50; 24]);
    assert_eq!(rule.apply(&prices).unwrap().zeroed_quarter_hours(), 0);
    assert_eq!(plant.extension(&[(2026, 400)]).unwrap().into_value(), Extension::None);
}

#[test]
fn smart_meter_exemption_ends_with_the_year() {
    let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(80)).unwrap(), d(2025, 6, 1))
        .with_smart_meter(SmartMeter::Installed(d(2026, 3, 10)));
    let rule = plant.negative_price_rule().unwrap();
    let neg = Price::eur_per_mwh(dec!(-1));
    assert_eq!(rule.zeroes(at(d(2026, 12, 31), 23) + 3, neg), Ok(Some(false)));
    assert_eq!(rule.zeroes(at(d(2027, 1, 1), 0), neg), Ok(Some(true)));
    assert!(rule.basis_on(d(2026, 6, 1)).unwrap().cites(Law::Eeg2023, "§ 51 Abs. 2 Nr. 1"));
    // Across New Year in one series.
    let prices = quarter_hours(at(d(2026, 12, 31), 23), &[-1, -1, -1, -1, -1, -1, -1, -1]);
    assert_eq!(statuses(&rule.apply(&prices).unwrap()), "....ZZZZ");
}

#[test]
fn missing_smart_meter_is_named() {
    let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(80)).unwrap(), d(2025, 6, 1));
    let err = plant.negative_price_rule().unwrap_err();
    let Error::MissingFact { fact, basis } = err else { panic!("{err:?}") };
    assert_eq!(fact, Fact::SmartMeter);
    assert_eq!(basis.to_string(), "§ 51 Abs. 2 Nr. 1 EEG 2023");
    // § 9 EEG 2023 asks the sale form and the control test too.
    assert_eq!(
        plant.missing_facts().collect::<Vec<_>>(),
        [Fact::SmartMeter, Fact::DirectMarketing, Fact::ControlTest]
    );
    // A 2018 plant of the same size is never asked.
    assert_eq!(
        rooftop(dec!(80), d(2018, 6, 1)).with_value(Price::ct_per_kwh(dec!(11))).missing_facts().count(),
        0
    );
    // Not below 2 kW: those are exempt until a Festlegung that has not been made.
    assert!(rooftop(dec!(1.8), d(2025, 6, 1)).negative_price_rule().is_ok());
}

#[test]
fn open_runs_are_undetermined() {
    let rule = rooftop(dec!(600), d(2018, 5, 1)).negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::SixHours);
    let day = d(2026, 5, 3);
    let mut eur = vec![10; 19];
    eur.extend([-5; 5]);
    let prices = hours_as_quarter_hours(at(day, 0), &eur);
    let view = rule.apply(&prices).unwrap();
    assert_eq!(view.undetermined_quarter_hours(), 20);
    assert_eq!(view.zeroed_quarter_hours(), 0);
    // Two more negative hours resolve them, nothing else changes.
    let before: Vec<_> = view.iter().collect();
    let mut longer = prices.clone();
    longer.extend(hours_as_quarter_hours(at(day, 24), &[-5, -5]));
    let longer = rule.apply(&longer).unwrap();
    assert_eq!(longer.zeroed_quarter_hours(), 28);
    for (qh, s) in before {
        let now = longer.status(qh).unwrap();
        if s != Status::Undetermined {
            assert_eq!(now, s, "{qh}");
        } else {
            assert_eq!(now, Status::Zeroed, "{qh}");
        }
    }
}

#[test]
fn windows_count_inside_judge_outside() {
    let rule = rooftop(dec!(600), d(2022, 5, 1)).negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::FourHours);
    // 30 April 22:00 – 1 May 02:00 Berlin: four negative hours across the month boundary.
    let start = at(d(2026, 4, 30), 0);
    let mut eur = vec![10; 22];
    eur.extend([-5; 4]);
    eur.extend([10; 22]);
    let prices = hours_as_quarter_hours(start, &eur);
    let view = rule.apply(&prices).unwrap();
    let may = view.within_month(d(2026, 5, 17));
    assert_eq!(may.zeroed_quarter_hours(), 8);
    assert_eq!(may.affected_days(), 1);
    assert_eq!(view.zeroed_quarter_hours(), 16);
    assert_eq!(view.affected_days(), 2);
    let runs: Vec<_> = may.runs().collect();
    assert_eq!(runs.len(), 1);
    assert_eq!((runs[0].start, runs[0].quarter_hours()), (QuarterHour::start_of(d(2026, 5, 1)), 8));
    // Σ kWh in zeroed quarter hours of May only.
    let kwh = prices.iter().map(|(q, _)| (*q, dec!(1.5)));
    assert_eq!(may.sum_over(kwh).unwrap(), dec!(12.0));
}

#[test]
fn resolution_changes_only_at_the_switch() {
    let rule = rooftop(dec!(600), d(2022, 5, 1)).negative_price_rule().unwrap();
    let mut prices = hours(at(d(2025, 9, 30), 20), &[1, 2, 3, 4]);
    prices.extend(quarter_hours(QuarterHour::start_of(d(2025, 10, 1)), &[1; 8]));
    assert!(rule.apply(&prices).is_ok());
    let mut early = hours(at(d(2025, 5, 31), 20), &[1, 2, 3, 4]);
    early.extend(quarter_hours(QuarterHour::start_of(d(2025, 6, 1)), &[1; 8]));
    let at_switch = QuarterHour::start_of(d(2025, 6, 1)).next();
    assert_eq!(rule.apply(&early).unwrap_err(), Error::Resolution { at: at_switch });
    let mut late = quarter_hours(at(d(2025, 10, 1), 0), &[1; 4]);
    late.extend(hours(at(d(2025, 10, 1), 1), &[1, 2]));
    assert!(matches!(rule.apply(&late), Err(Error::Gap { .. } | Error::Resolution { .. })));
}

#[test]
fn two_cents_at_or_below() {
    let tender = Tender::awarded(d(2025, 4, 1), d(2025, 6, 1), Price::ct_per_kwh(dec!(19)));
    let plant =
        Plant::new(Technology::Biomass(Fuel::Biogas), Kilowatt::new(dec!(800)).unwrap(), d(2025, 9, 1))
            .with_tender(tender);
    let rule = plant.negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::TwoCents);
    let q = at(d(2026, 5, 1), 12);
    assert_eq!(rule.zeroes(q, Price::eur_per_mwh(dec!(20.00))), Ok(Some(true)));
    assert_eq!(rule.zeroes(q, Price::eur_per_mwh(dec!(20.01))), Ok(Some(false)));
    // § 100 Abs. 37: a bid of 2024 stays under § 51 F. 24.02.2025.
    let older = Tender { bid_date: d(2024, 10, 1), ..tender };
    let rule = plant.with_tender(older).negative_price_rule().unwrap();
    assert_eq!(rule.regime(), Regime::YearlyHours);
    // Biomethane is not § 51b.
    let methane =
        Plant::new(Technology::Biomass(Fuel::Biomethane), Kilowatt::new(dec!(800)).unwrap(), d(2025, 9, 1))
            .with_tender(tender);
    assert_eq!(methane.negative_price_rule().unwrap().regime(), Regime::EveryQuarterHour);
}

#[test]
fn a_regime_alone_has_its_threshold_and_no_exemption() {
    let hours_on = |regime: Regime, day| match regime.rule_without_exemptions().granularity_on(day) {
        Ok(Granularity::HourRuns { hours }) => hours,
        other => panic!("{regime:?}: {other:?}"),
    };
    let days =
        [d(2023, 12, 31), d(2024, 1, 1), d(2025, 12, 31), d(2026, 1, 1), d(2026, 12, 31), d(2027, 1, 1)];
    assert_eq!(days.map(|day| hours_on(Regime::YearlyHours, day)), [4, 3, 3, 2, 2, 1]);
    assert_eq!(days.map(|day| hours_on(Regime::SixHours, day)), [6; 6]);
    assert_eq!(days.map(|day| hours_on(Regime::FourHours, day)), [4; 6]);

    let q = at(d(2026, 5, 1), 12);
    let two_cents = Regime::TwoCents.rule_without_exemptions();
    assert_eq!(two_cents.zeroes(q, Price::ct_per_kwh(dec!(2.000))), Ok(Some(true)));
    assert_eq!(two_cents.zeroes(q, Price::ct_per_kwh(dec!(2.001))), Ok(Some(false)));
    let series = [(q, Price::ct_per_kwh(dec!(2.000))), (q.next(), Price::ct_per_kwh(dec!(2.001)))];
    assert_eq!(statuses(&two_cents.apply(&series).unwrap()), "Z.");

    let current = Regime::EveryQuarterHour.rule_without_exemptions();
    assert_eq!(current.zeroes(q, Price::ct_per_kwh(dec!(0))), Ok(Some(false)));
    assert_eq!(current.zeroes(q, Price::ct_per_kwh(dec!(-0.001))), Ok(Some(true)));
    let none = Regime::NotApplicable.rule_without_exemptions();
    assert_eq!(none.granularity_on(d(2026, 5, 1)), Ok(Granularity::NotApplicable));

    // An exempt plant is paid; its regime alone still classifies, and cites the rule.
    let small = rooftop(dec!(300), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(small.granularity_on(d(2026, 5, 1)), Ok(Granularity::NotApplicable));
    assert_eq!(
        small.exemption_on(d(2026, 5, 1)).unwrap().unwrap().to_string(),
        "§ 51 Abs. 2 EEG 2023 (F. 24.02.2025)"
    );
    let alone = small.regime().rule_without_exemptions();
    assert_eq!(alone.exemption_on(d(2026, 5, 1)), Ok(None));
    // No exemption from a rule that does not exist.
    let old = rooftop(dec!(5), d(2015, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(old.exemption_on(d(2026, 5, 1)), Ok(None));
    // Exempt until the end of the year the smart meter comes.
    let metered = rooftop(dec!(50), d(2025, 6, 1)).with_smart_meter(SmartMeter::Installed(d(2026, 3, 1)));
    let metered = metered.negative_price_rule().unwrap();
    assert_eq!(metered.exemption_on(d(2026, 12, 31)).unwrap().unwrap().para, "§ 51 Abs. 2 Nr. 1");
    assert_eq!(metered.exemption_on(d(2027, 1, 1)), Ok(None));
    assert!(alone.basis_on(d(2026, 5, 1)).unwrap().cites(Law::Eeg2023, "§ 51 Abs. 1"));
    let prices =
        quarter_hours(at(d(2026, 5, 1), 12), &[5, 5, 5, 5, -1, -1, -1, -1, -1, -1, -1, -1, 5, 5, 5, 5]);
    assert_eq!(statuses(&small.apply(&prices).unwrap()), "................");
    assert_eq!(statuses(&alone.apply(&prices).unwrap()), "....ZZZZZZZZ....");
}

#[test]
fn run_across_new_year_takes_the_threshold_of_its_start() {
    let rule = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap();
    // 2025-12-31 23:00 – 2026-01-01 01:00: two hours, starting in 2025 (three hours needed).
    let prices = hours_as_quarter_hours(at(d(2025, 12, 31), 22), &[5, -1, -1, 5]);
    assert_eq!(statuses(&rule.apply(&prices).unwrap()), "................");
    // One year later the same two hours start in 2026 (two hours needed).
    let prices =
        quarter_hours(at(d(2026, 12, 31), 22), &[5, 5, 5, 5, -1, -1, -1, -1, -1, -1, -1, -1, 5, 5, 5, 5]);
    assert_eq!(statuses(&rule.apply(&prices).unwrap()), "....ZZZZZZZZ....");
}

#[test]
fn a_2022_bid_commissioned_2024_stays_in_its_law() {
    let tender = Tender::awarded(d(2022, 6, 1), d(2022, 8, 1), Price::ct_per_kwh(dec!(5.5)));
    let plant = rooftop(dec!(900), d(2024, 3, 1)).with_tender(tender);
    assert_eq!(plant.negative_price_rule().unwrap().regime(), Regime::FourHours);
    assert_eq!(plant.version(), eeg::Version::Eeg2021);
}

#[test]
fn a_zero_mean_hour_is_not_negative() {
    // The prices of 2026-03-01 10:00 Berlin: their mean is exactly zero.
    let rule = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap();
    let start = at(d(2026, 3, 1), 9);
    let eur = [
        dec!(-1),
        dec!(-1),
        dec!(-1),
        dec!(-1),
        dec!(0.87),
        dec!(0),
        dec!(-0.06),
        dec!(-0.81),
        dec!(-1),
        dec!(-1),
        dec!(-1),
        dec!(-1),
    ];
    let prices: Vec<_> =
        eur.iter().enumerate().map(|(i, p)| (start + i as i64, Price::eur_per_mwh(*p))).collect();
    let view = rule.apply(&prices).unwrap();
    assert_eq!(view.status(start + 4), Some(Status::Paid));
}

#[test]
fn daylight_saving_days_have_92_and_100_quarter_hours() {
    let rule = rooftop(dec!(500), d(2025, 6, 1)).negative_price_rule().unwrap();
    for (day, n) in [(d(2026, 3, 29), 92), (d(2026, 10, 25), 100)] {
        let prices = quarter_hours(QuarterHour::start_of(day), &vec![-1; n]);
        let view = rule.apply(&prices).unwrap();
        assert_eq!(view.within_day(day).zeroed_quarter_hours(), n as u32);
        assert_eq!(view.affected_days(), 1);
    }
}

#[test]
fn malformed_series_are_refused_by_position() {
    let rule = rooftop(dec!(500), d(2025, 6, 1)).negative_price_rule().unwrap();
    let start = at(d(2026, 3, 1), 10);
    let mut gap = quarter_hours(start, &[1, 2, 3, 4]);
    gap.remove(1);
    assert_eq!(rule.apply(&gap).unwrap_err(), Error::Gap { after: start });
    let mut dup = quarter_hours(start, &[1, 2, 3]);
    dup[2].0 = dup[1].0;
    assert_eq!(rule.apply(&dup).unwrap_err(), Error::Duplicate { at: start.next() });
    let mut unsorted = quarter_hours(start, &[1, 2, 3]);
    unsorted.swap(0, 1);
    assert_eq!(rule.apply(&unsorted).unwrap_err(), Error::Unsorted { index: 1 });
    let misaligned = hours(at(d(2025, 5, 1), 0) + 1, &[1, 2, 3]);
    assert_eq!(rule.apply(&misaligned).unwrap_err(), Error::Misaligned { index: 0 });
    assert!(rule.apply(&[]).unwrap().iter().next().is_none());
}

#[test]
fn six_hour_exemptions() {
    let wind = |kw: Decimal| Plant::new(Technology::WindOnshore, Kilowatt::new(kw).unwrap(), d(2019, 3, 1));
    let day = d(2026, 5, 3);
    assert_eq!(
        wind(dec!(2990)).negative_price_rule().unwrap().granularity_on(day),
        Ok(Granularity::NotApplicable)
    );
    assert_eq!(
        wind(dec!(3000)).negative_price_rule().unwrap().granularity_on(day),
        Ok(Granularity::HourRuns { hours: 6 })
    );
    assert_eq!(
        wind(dec!(3000)).with_pilot_wind().negative_price_rule().unwrap().granularity_on(day),
        Ok(Granularity::NotApplicable)
    );
    // Grouped under § 24 Abs. 1: two 300 kW plants count as 600 kW.
    let grouped =
        rooftop(dec!(300), d(2019, 3, 1)).with_threshold_capacity(Kilowatt::new(dec!(600)).unwrap());
    assert_eq!(
        grouped.negative_price_rule().unwrap().granularity_on(day),
        Ok(Granularity::HourRuns { hours: 6 })
    );
    assert_eq!(
        rooftop(dec!(300), d(2019, 3, 1)).negative_price_rule().unwrap().granularity_on(day),
        Ok(Granularity::NotApplicable)
    );
    // The paragraph moves with the event: EEG 2014 in 2016, EEG 2017 to 2020, EEG 2021 after.
    let rule = rooftop(dec!(600), d(2016, 3, 1)).negative_price_rule().unwrap();
    assert!(rule.basis_on(d(2016, 6, 1)).unwrap().cites(Law::Eeg2014, "§ 24 Abs. 1"));
    assert!(rule.basis_on(d(2018, 6, 1)).unwrap().cites(Law::Eeg2017, "§ 51 Abs. 1"));
    assert!(rule.basis_on(d(2026, 6, 1)).unwrap().cites(Law::Eeg2021, "§ 100 Abs. 2 Nr. 13"));
    let demo = rooftop(dec!(600), d(2016, 3, 1)).with_demonstration().negative_price_rule().unwrap();
    assert_eq!(demo.granularity_on(d(2016, 6, 1)), Ok(Granularity::NotApplicable));
    assert_eq!(demo.granularity_on(d(2017, 6, 1)), Ok(Granularity::HourRuns { hours: 6 }));
}

#[test]
fn opt_in_is_refused_until_approved() {
    let plant = rooftop(dec!(750), d(2012, 6, 1)).with_opt_in(d(2026, 1, 1));
    let Err(Error::AwaitsStateAid { basis }) = plant.negative_price_rule() else { panic!() };
    assert_eq!(basis.to_string(), "§ 100 Abs. 47 EEG 2023");
}

#[test]
fn hour_rules_need_the_series() {
    let rule = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(rule.zeroes(at(d(2026, 5, 1), 12), Price::eur_per_mwh(dec!(-1))), Ok(None));
    let small = rooftop(dec!(300), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(small.zeroes(at(d(2026, 5, 1), 12), Price::eur_per_mwh(dec!(-1))), Ok(Some(false)));
}

#[test]
fn sums_that_overflow_are_errors() {
    let rule = rooftop(dec!(500), d(2025, 6, 1)).negative_price_rule().unwrap();
    let prices = quarter_hours(at(d(2026, 5, 1), 12), &[-1, -1]);
    let view = rule.apply(&prices).unwrap();
    let huge = prices.iter().map(|(q, _)| (*q, Decimal::MAX));
    assert_eq!(view.sum_over(huge), Err(Error::Overflow));
}

#[test]
fn four_plants_at_the_exemption_edges() {
    let day = d(2026, 6, 1);
    // 2015: before any negative-price rule.
    let old = rooftop(dec!(750), d(2015, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(old.regime(), Regime::NotApplicable);
    // 2018 at 300 kW: under the six-hour rule, but below its 500 kW exemption.
    let small = rooftop(dec!(300), d(2018, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(
        (small.regime(), small.granularity_on(day)),
        (Regime::SixHours, Ok(Granularity::NotApplicable))
    );
    // 2023 at 500 kW: the 2023 version exempts only below 400 kW, so two hours in 2026.
    let mid = rooftop(dec!(500), d(2023, 6, 1)).negative_price_rule().unwrap();
    assert_eq!(
        (mid.regime(), mid.granularity_on(day)),
        (Regime::YearlyHours, Ok(Granularity::HourRuns { hours: 2 }))
    );
    // 2025 at 80 kW: the smart meter decides, from the year after it is installed.
    let new = rooftop(dec!(80), d(2025, 6, 1));
    assert!(matches!(new.negative_price_rule(), Err(Error::MissingFact { fact: Fact::SmartMeter, .. })));
    let without = new.with_smart_meter(SmartMeter::None).negative_price_rule().unwrap();
    assert_eq!(without.granularity_on(day), Ok(Granularity::NotApplicable));
    let with = new.with_smart_meter(SmartMeter::Installed(d(2025, 9, 1))).negative_price_rule().unwrap();
    assert_eq!(with.granularity_on(day), Ok(Granularity::PerQuarterHour));
}

#[test]
fn calendar_windows() {
    let rule = rooftop(dec!(500), d(2025, 6, 1)).negative_price_rule().unwrap();
    let start = QuarterHour::start_of(d(2025, 12, 31));
    let prices = quarter_hours(start, &vec![-1; 96 * 33]);
    let view = rule.apply(&prices).unwrap();
    assert_eq!(view.within_year(2025).quarter_hours(), 96);
    assert_eq!(view.within_year(2026).zeroed_quarter_hours(), 96 * 32);
    assert_eq!(view.within_month(d(2026, 1, 31)).quarter_hours(), 96 * 31);
    assert_eq!(view.within_day(d(2026, 2, 1)).zeroed_quarter_hours(), 96);
    assert_eq!(view.within_year(1899).quarter_hours(), 0);
    assert_eq!(d(2026, 2, 28).next(), d(2026, 3, 1));
}

#[test]
fn edges_found_in_review() {
    // The last day of the range keeps its quarter hours, and a run there ends after it.
    let rule = rooftop(dec!(500), d(2025, 6, 1)).negative_price_rule().unwrap();
    let last = d(2200, 12, 31);
    let prices = quarter_hours(QuarterHour::start_of(last), &vec![-1; 96]);
    let view = rule.apply(&prices).unwrap();
    assert_eq!(view.within_day(last).quarter_hours(), 96);
    assert_eq!(view.within_year(2200).zeroed_quarter_hours(), 96);
    assert_eq!(view.within_month(last).quarter_hours(), 96);
    assert_eq!(view.runs().map(|r| r.quarter_hours()).sum::<u32>(), 96);
    assert!(QuarterHour::containing(i64::MIN).is_err());

    // The exact sum decides even where the partial sums overflow: mean −0.25 ct/kWh.
    let one_hour = rooftop(dec!(750), d(2023, 6, 1)).negative_price_rule().unwrap(); // 1 h from 2027
    let start = at(d(2030, 6, 1), 12);
    let p = [Decimal::MAX - Decimal::ONE, Decimal::MAX, Decimal::MIN, Decimal::MIN];
    let prices: Vec<_> =
        p.iter().enumerate().map(|(i, v)| (start + i as i64, Price::ct_per_kwh(*v))).collect();
    assert_eq!(one_hour.apply(&prices).unwrap().status(start), Some(Status::Zeroed));

    // A 2015 bid does not take a plant commissioned in 2017 out of § 51.
    let tender = Tender::awarded(d(2015, 8, 1), d(2015, 9, 1), Price::ct_per_kwh(dec!(8.49)));
    let pilot =
        Plant::solar(Solar::Other, Kilowatt::new(dec!(5000)).unwrap(), d(2017, 3, 1)).with_tender(tender);
    assert_eq!(pilot.negative_price_rule().unwrap().regime(), Regime::SixHours);

    // The group includes the plant itself: a smaller grouped capacity changes nothing.
    let big = Plant::solar(Solar::Other, Kilowatt::new(dec!(5000)).unwrap(), d(2026, 8, 15))
        .with_threshold_capacity(Kilowatt::new(dec!(10)).unwrap());
    assert!(matches!(
        big.applicable_value(billed()),
        Err(Error::MissingFact { fact: Fact::ApplicableValue, .. })
    ));
}

fn kw(v: Decimal) -> Kilowatt {
    Kilowatt::new(v).unwrap()
}

fn facts(technology: Technology, capacity: Decimal, smart_meter: Option<SmartMeter>) -> Exemptions {
    Exemptions {
        technology,
        capacity: kw(capacity),
        grouped_capacity: kw(capacity),
        smart_meter,
        direct_marketing: Some(false),
        pilot_wind: false,
        demonstration: false,
    }
}

const SOLAR: Technology = Technology::Solar(Solar::Other);

#[test]
fn cohort_2023_from_the_bid_round_alone() {
    // Commissioned after 24.02.2025 from a 2023 round: § 100 Abs. 46 keeps it on F. 24.02.2025.
    let day = d(2025, 6, 1);
    for (kilowatts, exempt) in [(dec!(399), true), (dec!(400), false)] {
        let plant =
            Plant::solar(Solar::Other, kw(kilowatts), d(2025, 4, 1)).with_tender(Tender::bid(d(2023, 6, 1)));
        assert_eq!(plant.regime(), Ok(Regime::YearlyHours));
        let rule = plant.negative_price_rule().unwrap();
        assert_eq!(rule.exemption_on(day).unwrap().is_some(), exempt, "{kilowatts} kW");
        // The same from the qualified facts.
        let from_facts = Regime::YearlyHours.rule(facts(SOLAR, kilowatts, None)).unwrap();
        assert_eq!(from_facts.exemption_on(day), rule.exemption_on(day));
    }
    // Without the bid round the plant falls under the current rule.
    let alone = Plant::solar(Solar::Other, kw(dec!(400)), d(2025, 4, 1));
    assert_eq!(alone.regime(), Ok(Regime::EveryQuarterHour));
}

#[test]
fn cohort_needs_no_exemption_facts() {
    let plant = rooftop(dec!(50), d(2025, 6, 1));
    assert_eq!(plant.regime(), Ok(Regime::EveryQuarterHour));
    assert!(matches!(plant.negative_price_rule(), Err(Error::MissingFact { fact: Fact::SmartMeter, .. })));
    assert!(matches!(
        Regime::EveryQuarterHour.rule(facts(SOLAR, dec!(50), None)),
        Err(Error::MissingFact { fact: Fact::SmartMeter, .. })
    ));
    let opted = rooftop(dec!(50), d(2023, 6, 1)).with_opt_in(d(2025, 6, 1));
    assert!(matches!(opted.regime(), Err(Error::AwaitsStateAid { .. })));
}

#[test]
fn qualified_demonstration_project_by_billing_year() {
    let demo = Exemptions { demonstration: true, ..facts(SOLAR, dec!(800), None) };
    let rule = Regime::SixHours.rule(demo).unwrap();
    assert_eq!(rule.basis_on(d(2016, 6, 1)).unwrap().to_string(), "§ 24 Abs. 3 EEG 2014");
    assert_eq!(rule.exemption_on(d(2017, 6, 1)), Ok(None));
}

#[test]
fn qualified_smart_meter_installed_before_a_year() {
    let rule = Regime::EveryQuarterHour
        .rule(facts(SOLAR, dec!(50), Some(SmartMeter::InstalledBefore(2026))))
        .unwrap();
    assert_eq!(rule.exemption_on(d(2026, 1, 1)), Ok(None));
    assert!(matches!(
        rule.exemption_on(d(2025, 12, 31)),
        Err(Error::MissingFact { fact: Fact::SmartMeter, .. })
    ));
    assert!(rule.basis_on(d(2025, 6, 1)).is_err());
    assert!(rule.granularity_on(d(2025, 6, 1)).is_err());
    // A price paid either way needs no fact; a negative one does.
    let q = QuarterHour::start_of(d(2025, 12, 1)) + 48;
    assert_eq!(rule.zeroes(q, Price::eur_per_mwh(dec!(1))), Ok(Some(false)));
    assert!(rule.zeroes(q, Price::eur_per_mwh(dec!(-1))).is_err());
    let q = QuarterHour::start_of(d(2026, 12, 1)) + 48;
    assert_eq!(rule.zeroes(q, Price::eur_per_mwh(dec!(-1))), Ok(Some(true)));
}

#[test]
fn qualified_series_across_the_year() {
    let rule = Regime::EveryQuarterHour
        .rule(facts(SOLAR, dec!(50), Some(SmartMeter::InstalledBefore(2026))))
        .unwrap();
    // 31.12.2025 23:00 – 01.01.2026 01:00, Berlin: negative, positive, negative, positive per hour.
    let start = QuarterHour::start_of(d(2025, 12, 31)) + 92;
    let eur: Vec<i64> = (0..8).map(|i| if i % 2 == 0 { -5 } else { 5 }).collect();
    let prices = quarter_hours(start, &eur);
    let view = rule.apply(&prices).unwrap();
    let statuses: Vec<Status> = view.iter().map(|(_, s)| s).collect();
    use Status::{Paid, Undetermined, Zeroed};
    assert_eq!(statuses, [Undetermined, Paid, Undetermined, Paid, Zeroed, Paid, Zeroed, Paid]);
    assert_eq!(view.within_year(2026).zeroed_quarter_hours(), 2);
    assert_eq!(view.within_year(2025).undetermined_quarter_hours(), 2);
}

#[test]
fn qualified_pilot_wind_only_for_wind() {
    let day = d(2024, 6, 1);
    for (technology, exempt) in
        [(Technology::WindOnshore, true), (Technology::WindOffshore, true), (SOLAR, false)]
    {
        let pilot = Exemptions { pilot_wind: true, ..facts(technology, dec!(5000), None) };
        assert_eq!(Regime::YearlyHours.rule(pilot).unwrap().exemption_on(day).unwrap().is_some(), exempt);
    }
    // The current rule exempts no pilot.
    let pilot = Exemptions { pilot_wind: true, ..facts(Technology::WindOnshore, dec!(5000), None) };
    assert_eq!(Regime::EveryQuarterHour.rule(pilot).unwrap().exemption_on(d(2026, 6, 1)), Ok(None));
}

#[test]
fn eeg_2021_groups_only_from_27_july_2021() {
    // 300 kW of its own, 600 kW grouped: § 51 Abs. 2 EEG 2021 referred to § 24 Abs. 1 only from
    // 27.07.2021 (Art. 11 of the Act of 16.07.2021).
    let plant = rooftop(dec!(300), d(2021, 3, 1)).with_threshold_capacity(kw(dec!(600)));
    let rule = plant.negative_price_rule().unwrap();
    assert_eq!(rule.exemption_on(d(2021, 7, 26)).unwrap().unwrap().to_string(), "§ 51 Abs. 2 EEG 2021");
    assert_eq!(rule.exemption_on(d(2021, 7, 27)), Ok(None));
}

#[test]
fn a_tendered_plant_without_award_asks_for_it() {
    let award = |r: Result<_, Error>| matches!(r, Err(Error::MissingFact { fact: Fact::Award, .. }));
    let solar =
        Plant::solar(Solar::Other, kw(dec!(750)), d(2025, 4, 1)).with_tender(Tender::bid(d(2024, 6, 1)));
    assert!(award(solar.applicable_value(billed()).map(|_| ())));
    assert!(award(solar.market_value_basis().map(|_| ())));
    assert!(solar.support_end().is_ok());
    assert_eq!(solar.missing_facts().collect::<Vec<_>>(), [Fact::Award]);
    // A stated value needs no award.
    assert!(solar.with_value(Price::ct_per_kwh(dec!(5))).applicable_value(billed()).is_ok());
    let wind = Plant::new(Technology::WindOnshore, kw(dec!(4200)), d(2024, 6, 1))
        .with_tender(Tender::bid(d(2023, 5, 1)));
    assert!(award(wind.support_end().map(|_| ())));
    // Commissioned before 2023: the monthly market value whatever the award.
    let older =
        Plant::solar(Solar::Other, kw(dec!(750)), d(2022, 6, 1)).with_tender(Tender::bid(d(2022, 3, 1)));
    assert!(older.market_value_basis().is_ok());
}

/// The day billed: no value before 2027 changes with it.
fn billed() -> Date {
    Date::ymd(2026, 12, 31).unwrap()
}
