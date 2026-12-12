//! Properties over random input: no panic, more prices only resolve what was undetermined,
//! windows add up, classification stays linear, and the source has no floating point.

use eeg::rust_decimal::Decimal;
use eeg::{
    Date, Exemptions, Fact, Fuel, Kilowatt, Law, Plant, Price, QuarterHour, Regime, Region, SiteQuality,
    SmartMeter, Solar, Status, Technology, Tender,
};
use proptest::prelude::*;

fn plants() -> impl Strategy<Value = Plant> {
    let commissioned =
        prop_oneof![Just((2015, 6)), Just((2018, 6)), Just((2022, 6)), Just((2023, 6)), Just((2025, 6)),];
    (commissioned, 1u32..5000, any::<bool>(), any::<bool>()).prop_map(|((y, m), kw, biogas, meter)| {
        let date = Date::ymd(y, m, 1).unwrap();
        let kw = Kilowatt::new(Decimal::from(kw)).unwrap();
        let plant = if biogas {
            let tender =
                Tender::awarded(Date::ymd(2025, 4, 1).unwrap(), date, Price::ct_per_kwh(Decimal::TEN));
            Plant::new(Technology::Biomass(Fuel::Biogas), kw, Date::ymd(2025, 6, 1).unwrap())
                .with_tender(tender)
        } else {
            Plant::solar(Solar::Other, kw, date)
        };
        if meter {
            plant.with_smart_meter(SmartMeter::Installed(Date::ymd(2026, 3, 1).unwrap()))
        } else {
            plant.with_smart_meter(SmartMeter::None)
        }
    })
}

fn price() -> impl Strategy<Value = Price> {
    prop_oneof![
        8 => (-20i64..20).prop_map(|p| Price::eur_per_mwh(Decimal::from(p))),
        1 => Just(Price::ct_per_kwh(Decimal::MAX)),
        1 => Just(Price::ct_per_kwh(Decimal::MIN)),
        1 => Just(Price::ct_per_kwh(Decimal::new(-1, 28))),
    ]
}

/// Ordinary values, the bounds of a decimal and its finest steps.
fn decimal() -> impl Strategy<Value = Decimal> {
    prop_oneof![
        8 => (-1000i64..50_000).prop_map(|n| Decimal::new(n, 2)),
        4 => (any::<i64>(), 0u32..=28).prop_map(|(n, scale)| Decimal::new(n, scale)),
        1 => Just(Decimal::MAX),
        1 => Just(Decimal::MIN),
        1 => Just(Decimal::new(1, 28)),
        1 => Just(Decimal::ZERO),
    ]
}

/// A valid series: quarter hours from a start around the 2025-10-01 switch, hourly before it
/// when `hourly`.
fn series() -> impl Strategy<Value = Vec<(QuarterHour, Price)>> {
    (-200i64..200, any::<bool>(), prop::collection::vec(price(), 0..300)).prop_map(
        |(offset_h, hourly, prices)| {
            let switch = QuarterHour::start_of(Date::ymd(2025, 10, 1).unwrap());
            let mut q = switch + 4 * offset_h;
            let mut out = Vec::new();
            for p in prices {
                out.push((q, p));
                q = if hourly && q < switch { q + 4 } else { q.next() };
            }
            out
        },
    )
}

fn technology() -> impl Strategy<Value = Technology> {
    prop_oneof![
        Just(Technology::Solar(Solar::Other)),
        Just(Technology::WindOnshore),
        Just(Technology::WindOffshore),
        Just(Technology::Biomass(Fuel::Biogas)),
    ]
}

fn smart_meter() -> impl Strategy<Value = Option<SmartMeter>> {
    prop_oneof![
        Just(None),
        Just(Some(SmartMeter::None)),
        (2015i32..2030).prop_map(|y| Some(SmartMeter::Installed(Date::ymd(y, 6, 1).unwrap()))),
        (2015i32..2030).prop_map(|y| Some(SmartMeter::InstalledBefore(y))),
        Just(Some(SmartMeter::InstalledBefore(i32::MIN))),
        Just(Some(SmartMeter::InstalledBefore(i32::MAX))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// SR-003: the rule from stated facts answers as the plant's rule, on every day.
    #[test]
    fn the_rule_from_facts_is_the_plants_rule(
        technology in technology(), (y, m) in (2014i32..2027, 1u8..=12), own in 1u32..6000, extra in 0u32..3000,
        meter in smart_meter(), pilot in any::<bool>(), demo in any::<bool>(), bid in prop::option::of(2014i32..2027),
        days in prop::collection::vec((2015i32..2031, 1u8..=12, 1u8..=28), 1..20),
    ) {
        let capacity = Kilowatt::new(Decimal::from(own)).unwrap();
        let grouped = Kilowatt::new(Decimal::from(own + extra)).unwrap();
        let mut plant = Plant::new(technology, capacity, Date::ymd(y, m, 1).unwrap()).with_threshold_capacity(grouped);
        if let Some(b) = bid { plant = plant.with_tender(Tender::bid(Date::ymd(b, 3, 1).unwrap())); }
        if let Some(meter) = meter { plant = plant.with_smart_meter(meter); }
        if pilot { plant = plant.with_pilot_wind(); }
        if demo { plant = plant.with_demonstration(); }
        let Ok(regime) = plant.regime() else { return Ok(()) };
        let facts = Exemptions { technology, capacity, grouped_capacity: grouped, smart_meter: meter, pilot_wind: pilot, demonstration: demo };
        let (a, b) = (plant.negative_price_rule(), regime.rule(facts));
        prop_assert_eq!(a, b);
        let Ok(rule) = a else { return Ok(()) };
        for (y, m, d) in days {
            let day = Date::ymd(y, m, d).unwrap();
            prop_assert_eq!(rule.exemption_on(day), b.unwrap().exemption_on(day));
            prop_assert_eq!(rule.basis_on(day).is_ok(), rule.granularity_on(day).is_ok());
        }
    }

    /// SR-005: extreme facts never panic.
    #[test]
    fn extreme_facts_never_panic(technology in technology(), meter in smart_meter(), (y, m, d) in (1900i32..=2200, 1u8..=12, 1u8..=28), prices in series()) {
        let max = Kilowatt::new(Decimal::MAX).unwrap();
        let facts = Exemptions { technology, capacity: max, grouped_capacity: max, smart_meter: meter, pilot_wind: true, demonstration: true };
        for regime in [Regime::NotApplicable, Regime::SixHours, Regime::FourHours, Regime::YearlyHours, Regime::EveryQuarterHour, Regime::TwoCents] {
            if let Ok(rule) = regime.rule(facts) {
                let day = Date::ymd(y, m, d).unwrap();
                let _ = (rule.exemption_on(day), rule.basis_on(day), rule.granularity_on(day));
                let view = rule.apply(&prices).unwrap();
                let _ = view.undetermined_quarter_hours();
            }
        }
    }

    #[test]
    fn nothing_panics(plant in plants(), prices in series(), quantities in prop::collection::vec(any::<i64>(), 0..300)) {
        let Ok(rule) = plant.negative_price_rule() else { return Ok(()) };
        let view = rule.apply(&prices).unwrap();
        let _ = (view.zeroed_quarter_hours(), view.undetermined_quarter_hours(), view.affected_days(), view.runs().count());
        let q = view.iter().map(|(q, _)| q).zip(quantities.iter().map(|n| if n % 7 == 0 { Decimal::MAX } else { Decimal::from(*n) }));
        let _ = view.sum_over(q);
        for (q, p) in &prices { let _ = rule.zeroes(*q, *p); }
        let _ = (plant.applicable_value(), plant.feed_in_tariff(), plant.fallback_tariff(), plant.market_premium(Price::ct_per_kwh(Decimal::MIN)));
        let _ = plant.extension(&[(2025, u32::MAX), (2026, u32::MAX)]).map(|e| e.into_value().end_after(Date::ymd(2045, 12, 31).unwrap()));
    }

    #[test]
    fn any_site_award_and_date_is_answered_or_refused(
        percent in decimal(), award in decimal(), south in any::<bool>(), group in decimal(),
        (y, m, day) in (1900i32..=2200, 1u8..=12, 1u8..=28), (by, bm) in (1900i32..=2200, 1u8..=12),
    ) {
        let commissioned = Date::ymd(y, m, day).unwrap();
        let bid = Date::ymd(by, bm, 1).unwrap();
        let region = if south { Region::South } else { Region::Other };
        let tender = Tender::awarded(bid, bid, Price::ct_per_kwh(award));
        let kw = Kilowatt::new(Decimal::from(750)).unwrap();
        let group = Kilowatt::new(group).unwrap_or(kw);
        let mut wind = Plant::new(Technology::WindOnshore, kw, commissioned).with_tender(tender);
        if let Ok(quality) = SiteQuality::percent(percent, region) {
            wind = wind.with_site_quality(quality);
            if let Ok(value) = wind.applicable_value() {
                prop_assert!(award.is_zero() || value.value().as_ct_per_kwh().scale() <= 2);
            }
        }
        let roof = Plant::solar(Solar::Building { full_feed_in: false }, group, commissioned);
        for plant in [wind, roof, roof.with_tender(tender), roof.with_threshold_capacity(kw)] {
            let _ = (plant.applicable_value(), plant.feed_in_tariff(), plant.fallback_tariff(), plant.tenant_supplement());
            let _ = (plant.missing_facts().count(), plant.support_end());
            let _ = plant.extension(&[(y, u32::MAX), (i32::MAX, 1), (i32::MIN, 1)]);
        }
    }

    /// Every solar plant since EEG 2014 up to the statute's size limit has a value, its bases all
    /// fit, and the rates relate as the law has them.
    #[test]
    fn solar_rates_since_2014(
        month in 0i32..149, day in 1u8..=28, watts in 1i64..12_000_000, before in 0i64..200_000, kind in 0..3,
    ) {
        let (y, m) = (2014 + (month + 7) / 12, ((month + 7) % 12) as u8 + 1);
        let commissioned = Date::ymd(y, m, day).unwrap();
        let kw = |w| Kilowatt::new(Decimal::new(w, 3)).unwrap();
        let plant = |kind| Plant::solar(kind, kw(watts), commissioned).with_threshold_capacity(kw(watts + before));
        let (partial, full) = (Solar::Building { full_feed_in: false }, Solar::Building { full_feed_in: true });
        let plant_of_kind = plant([partial, full, Solar::Other][kind as usize]);
        let Ok(value) = plant_of_kind.applicable_value() else {
            let asks = plant_of_kind.missing_facts().any(|f| f == Fact::ApplicableValue);
            prop_assert!(asks);
            return Ok(());
        };
        let ct = value.value().as_ct_per_kwh();
        prop_assert!(Decimal::from(4) < ct && ct < Decimal::from(14), "{}", value);
        if let (Ok(partial), Ok(full)) = (plant(partial).applicable_value(), plant(full).applicable_value()) {
            prop_assert!(partial.value() <= full.value());
        }
        if let Ok(tariff) = plant_of_kind.feed_in_tariff() {
            let deducted = ct - tariff.value().as_ct_per_kwh();
            prop_assert!((Decimal::new(35, 2)..=Decimal::new(40, 2)).contains(&deducted), "{}", deducted);
        }
        // Anlage 1 is cited last: nothing was dropped.
        let premium = plant_of_kind.market_premium(Price::ZERO).unwrap();
        prop_assert!(premium.basis().cites(Law::Eeg2023, "Anlage 1 Nr. 2"));
        prop_assert!(y >= 2023 || premium.basis().cites(Law::Eeg2023, "§ 100 Abs. 43"));
    }

    #[test]
    fn malformed_input_is_an_error_not_a_panic(plant in plants(), raw in prop::collection::vec((-3i64..3, price()), 0..50)) {
        let Ok(rule) = plant.negative_price_rule() else { return Ok(()) };
        let mut q = QuarterHour::start_of(Date::ymd(2025, 9, 30).unwrap());
        let prices: Vec<_> = raw.into_iter().map(|(step, p)| { q = q + step; (q, p) }).collect();
        let _ = rule.apply(&prices).map(|v| v.zeroed_quarter_hours());
    }

    #[test]
    fn more_prices_only_resolve_the_undetermined(plant in plants(), prices in series(), cut in 0usize..300) {
        let Ok(rule) = plant.negative_price_rule() else { return Ok(()) };
        let cut = cut.min(prices.len());
        let short = rule.apply(&prices[..cut]).unwrap();
        let long = rule.apply(&prices).unwrap();
        for (q, s) in short.iter() {
            if s != Status::Undetermined {
                prop_assert_eq!(long.status(q), Some(s), "{}", q);
            }
        }
    }

    #[test]
    fn windows_add_up(plant in plants(), prices in series(), split in 0i64..1200) {
        let Ok(rule) = plant.negative_price_rule() else { return Ok(()) };
        let view = rule.apply(&prices).unwrap();
        let Some(&(first, _)) = prices.first() else { return Ok(()) };
        let mid = first + split;
        let far = first + 2000;
        let (a, b) = (view.within(first..mid), view.within(mid..far));
        prop_assert_eq!(a.zeroed_quarter_hours() + b.zeroed_quarter_hours(), view.zeroed_quarter_hours());
        prop_assert_eq!(a.quarter_hours() + b.quarter_hours(), view.quarter_hours());
    }
}

#[test]
fn a_year_is_classified_in_linear_time() {
    // One long negative run is the worst case for an hour-run rule.
    let start = QuarterHour::start_of(Date::ymd(2026, 1, 1).unwrap());
    let prices: Vec<_> = (0..35_040)
        .map(|i| (start + i, Price::eur_per_mwh(Decimal::from(if i % 9000 < 8000 { -1 } else { 1 }))))
        .collect();
    let plant = Plant::solar(
        Solar::Other,
        Kilowatt::new(Decimal::from(750)).unwrap(),
        Date::ymd(2023, 6, 1).unwrap(),
    );
    let view = plant.negative_price_rule().unwrap().apply(&prices).unwrap();
    let t = std::time::Instant::now();
    assert!(view.zeroed_quarter_hours() > 30_000);
    assert!(t.elapsed().as_millis() < 2_000, "{:?}", t.elapsed());
}

#[test]
fn no_floating_point_in_the_source() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for word in code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                assert!(word != "f32" && word != "f64", "{}:{}: {line}", path.display(), i + 1);
            }
        }
    }
}
