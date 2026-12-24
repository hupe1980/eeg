//! Properties over random input: no panic, more prices only resolve what was undetermined,
//! windows add up, classification stays linear, and the source has no floating point.

use eeg::rust_decimal::Decimal;
use eeg::{
    CapGroup, ControlTest, Date, Error, Exemptions, Fact, FeedInCap, Fuel, GridArea, Kilowatt, Law, Plant,
    Price, QuarterHour, Regime, Region, SiteQuality, SmartMeter, Solar, Status, SweptArea, Technology,
    Tender, WindPermit,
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
        technology in technology(), (y, m) in (2014i32..2031, 1u8..=12), own in 1u32..6000, extra in 0u32..3000,
        meter in smart_meter(), pilot in any::<bool>(), demo in any::<bool>(), bid in prop::option::of(2014i32..2031),
        direct in prop::option::of(any::<bool>()),
        days in prop::collection::vec((2015i32..2031, 1u8..=12, 1u8..=28), 1..20),
    ) {
        let capacity = Kilowatt::new(Decimal::from(own)).unwrap();
        let grouped = Kilowatt::new(Decimal::from(own + extra)).unwrap();
        let mut plant = Plant::new(technology, capacity, Date::ymd(y, m, 1).unwrap()).with_threshold_capacity(grouped);
        if let Some(b) = bid { plant = plant.with_tender(Tender::bid(Date::ymd(b, 3, 1).unwrap())); }
        if let Some(meter) = meter { plant = plant.with_smart_meter(meter); }
        if pilot { plant = plant.with_pilot_wind(); }
        if demo { plant = plant.with_demonstration(); }
        if let Some(direct) = direct { plant = plant.with_direct_marketing(direct); }
        let Ok(regime) = plant.regime() else { return Ok(()) };
        let facts = Exemptions { technology, capacity, grouped_capacity: grouped, smart_meter: meter, direct_marketing: direct, pilot_wind: pilot, demonstration: demo };
        let (a, b) = (plant.negative_price_rule(), regime.rule(facts));
        // Equal but for the citation of § 51b, which only the plant can date to EEG 2027.
        prop_assert_eq!(a.map(|r| r.regime()), b.map(|r| r.regime()));
        let (Ok(rule), Ok(other)) = (a, b) else { return Ok(()) };
        for (y, m, d) in days {
            let day = Date::ymd(y, m, d).unwrap();
            prop_assert_eq!(rule.exemption_on(day), other.exemption_on(day));
            prop_assert_eq!(rule.basis_on(day).is_ok(), rule.granularity_on(day).is_ok());
        }
    }

    /// SR-007 (005), SR-005 (008): the § 9 cap never panics, a zero-feed-in declaration in force
    /// always wins, a stated fact never turns an answer into a refusal, a plant of 2027 (or of
    /// 2023 – 2026 from 2025-02-25) refuses only for a missing fact, and EEG 2023 caps at 60 % only.
    #[test]
    fn the_cap_is_total(
        kind in prop_oneof![Just(Solar::Building { full_feed_in: false }), Just(Solar::Garden), Just(Solar::Other)],
        size in prop_oneof![1u32..250, Just(20), Just(100)], site_extra in 0u32..150, op_extra in 0u32..150,
        (y, m) in (2012i32..2029, 1u8..=12), on in (1900i32..=2200, 1u8..=12),
        direct in prop::option::of(any::<bool>()), test in prop::option::of(prop::option::of(2020i32..2035)),
        zero in prop::option::of(2020i32..2035), kept in prop::option::of(0i32..9), plug in any::<bool>(), group in any::<bool>(), max in any::<bool>(),
    ) {
        let own = if max { Kilowatt::new(Decimal::MAX).unwrap() } else { Kilowatt::new(Decimal::from(size)).unwrap() };
        let mut plant = Plant::solar(kind, own, Date::ymd(y, m, 1).unwrap());
        if y < 2023 { plant = plant.with_legacy_control(eeg::LegacyControl::Limit70); }
        if group {
            let site = Kilowatt::new(own.get().saturating_add(Decimal::from(site_extra + op_extra))).unwrap();
            let operator = Kilowatt::new(own.get().saturating_add(Decimal::from(op_extra))).unwrap();
            plant = plant.with_cap_group(CapGroup::new(site, operator).unwrap());
        }
        if let Some(direct) = direct { plant = plant.with_direct_marketing(direct); }
        if let Some(test) = test {
            plant = plant.with_control_test(test.map_or(ControlTest::Pending, |y| ControlTest::Passed(Date::ymd(y, 1, 1).unwrap())));
        }
        if let Some(z) = zero { plant = plant.with_zero_feed_in(Date::ymd(z, 1, 1).unwrap(), kept.map(|k| Date::ymd(z + k, 1, 1).unwrap())); }
        if plug { plant = plant.with_plug_in(); }
        let day = Date::ymd(on.0, on.1, 1).unwrap();
        let cap = plant.feed_in_cap(day);
        let covered = day >= plant.commissioned() && day >= Date::ymd(2025, 2, 25).unwrap();
        if !covered {
            prop_assert!(matches!(cap, Err(Error::NoData { .. })), "{:?}", cap);
        } else if zero.is_some_and(|z| Date::ymd(z, 1, 1).unwrap() <= day && kept.is_none_or(|k| day.year() < z + k) && day >= Date::ymd(2027, 1, 1).unwrap()) {
            prop_assert_eq!(cap.map(|c| c.into_value()), Ok(FeedInCap::ZERO));
        } else {
            prop_assert!(matches!(cap, Ok(_) | Err(Error::MissingFact { .. })), "{:?}", cap);
        }
        // EEG 2023 has no 50 %: only 60 % and zero.
        if let Ok(c) = &cap {
            let share = c.value().share;
            prop_assert!(share.is_none() || [0, 50, 60, 70].map(Decimal::from).contains(&share.unwrap()));
            if share == Some(Decimal::from(70)) {
                prop_assert!((y, m) <= (2022, 9));
                let ceiling = if y < 2021 { 30 } else { 25 };
                prop_assert!(size <= ceiling);
            }
            if (2023..2027).contains(&y) && share.is_some_and(|s| !s.is_zero()) {
                prop_assert_eq!(share, Some(Decimal::from(60)));
            }
        }
        let stated = plant.with_direct_marketing(direct.unwrap_or(false)).with_control_test(ControlTest::Pending);
        if covered {
            prop_assert!(stated.feed_in_cap(day).is_ok());
        }
        let _ = plant.missing_facts().count();
    }

    /// SR-005: extreme facts never panic.
    #[test]
    fn extreme_facts_never_panic(technology in technology(), meter in smart_meter(), (y, m, d) in (1900i32..=2200, 1u8..=12, 1u8..=28), prices in series()) {
        let max = Kilowatt::new(Decimal::MAX).unwrap();
        let facts = Exemptions { technology, capacity: max, grouped_capacity: max, smart_meter: meter, direct_marketing: Some(false), pilot_wind: true, demonstration: true };
        for regime in [Regime::NotApplicable, Regime::SixHours, Regime::FourHours, Regime::YearlyHours, Regime::EveryQuarterHour, Regime::TwoCents, Regime::Eeg2027] {
            if let Ok(rule) = regime.rule(facts) {
                let day = Date::ymd(y, m, d).unwrap();
                let _ = (rule.exemption_on(day), rule.basis_on(day), rule.granularity_on(day));
                let view = rule.apply(&prices).unwrap();
                let _ = view.undetermined_quarter_hours();
            }
        }
    }

    /// § 102: an opt-in is refused or asks for the smart meter, or raises the value by 0.6 ct/kWh
    /// and zeroes every negative quarter hour from its day on; earlier days stay as they were.
    #[test]
    fn an_opt_in_changes_only_its_own_days(
        plant in plants(), meter in smart_meter(), (y, m) in (2025i32..2032, 1u8..=12),
        on in (2025i32..2035, 1u8..=12), price in price(),
    ) {
        let plain = meter.map_or(plant, |meter| plant.with_smart_meter(meter));
        let from = Date::ymd(y, m, 1).unwrap();
        let day = Date::ymd(on.0, on.1, 1).unwrap();
        let opted = plain.with_opt_in(from);
        let _ = (opted.missing_facts().count(), opted.extension(&[(2030, u32::MAX)]));
        let (Ok(before), Ok(after)) = (plain.negative_price_rule(), opted.negative_price_rule()) else {
            return Ok(());
        };
        if day < from {
            prop_assert_eq!(after.basis_on(day), before.basis_on(day));
            prop_assert_eq!(opted.applicable_value(day), plain.applicable_value(day));
        } else {
            let zeroed = after.zeroes(QuarterHour::start_of(day), price);
            let exempt = after.exemption_on(day).unwrap().is_some();
            prop_assert_eq!(zeroed, Ok(Some(price < Price::ZERO && !exempt)));
            prop_assert!(after.held_on(day).is_some());
            if let (Ok(old), Ok(new)) = (plain.applicable_value(day), opted.applicable_value(day)) {
                if let Some(rise) = new.value().as_ct_per_kwh().checked_sub(old.value().as_ct_per_kwh()) {
                    prop_assert_eq!(rise, Decimal::new(6, 1));
                }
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
        let _ = (plant.applicable_value(billed()), plant.feed_in_tariff(billed()), plant.fallback_tariff(billed()), plant.market_premium(billed(), Price::ct_per_kwh(Decimal::MIN)));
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
            if let Ok(value) = wind.applicable_value(billed()) {
                prop_assert!(award.is_zero() || value.value().as_ct_per_kwh().scale() <= 2);
            }
        }
        let roof = Plant::solar(Solar::Building { full_feed_in: false }, group, commissioned);
        for plant in [wind, roof, roof.with_tender(tender), roof.with_threshold_capacity(kw)] {
            let _ = (plant.applicable_value(billed()), plant.feed_in_tariff(billed()), plant.fallback_tariff(billed()), plant.tenant_supplement());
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
        let Ok(value) = plant_of_kind.applicable_value(billed()) else {
            let asks = plant_of_kind.missing_facts().any(|f| f == Fact::ApplicableValue);
            prop_assert!(asks);
            return Ok(());
        };
        let ct = value.value().as_ct_per_kwh();
        prop_assert!(Decimal::from(4) < ct && ct < Decimal::from(14), "{}", value);
        if let (Ok(partial), Ok(full)) = (plant(partial).applicable_value(billed()), plant(full).applicable_value(billed())) {
            prop_assert!(partial.value() <= full.value());
        }
        if let Ok(tariff) = plant_of_kind.feed_in_tariff(billed()) {
            let deducted = ct - tariff.value().as_ct_per_kwh();
            prop_assert!((Decimal::new(35, 2)..=Decimal::new(40, 2)).contains(&deducted), "{}", deducted);
        }
        // Anlage 1 is cited last: nothing was dropped.
        let premium = plant_of_kind.market_premium(billed(), Price::ZERO).unwrap();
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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// SR-007 (006): EEG 2027 payments never panic on any plant, day or price; each is held;
    /// the tariff is below the value, the pass-through at most 10 ct/kWh, and a quarter hour's
    /// contribution between zero and the yearly one.
    #[test]
    fn eeg_2027_payments_are_total(
        kind in prop_oneof![Just(Solar::Building { full_feed_in: false }), Just(Solar::Building { full_feed_in: true }), Just(Solar::Garden), Just(Solar::Other)],
        kw in prop_oneof![1u32..2000, Just(20), Just(50), Just(200)], extra in 0u32..30, max in any::<bool>(),
        (y, m) in (2027i32..2032, 1u8..=12), on in (1900i32..=2200, 1u8..=12),
        meter in smart_meter(), direct in prop::option::of(any::<bool>()), premium in prop::option::of(2027i32..2032),
        market in price(), deduction in price(), spot in price(), plug in any::<bool>(), waiver in prop::option::of(1900i32..=2200),
    ) {
        let own = if max { Decimal::MAX } else { Decimal::from(kw) / Decimal::TEN };
        let own = Kilowatt::new(own).unwrap();
        let mut plant = Plant::solar(kind, own, Date::ymd(y, m, 1).unwrap());
        if let Some(group) = own.get().checked_add(Decimal::from(extra)) {
            plant = plant.with_threshold_capacity(Kilowatt::new(group).unwrap());
        }
        if let Some(meter) = meter { plant = plant.with_smart_meter(meter); }
        if let Some(direct) = direct { plant = plant.with_direct_marketing(direct); }
        if let Some(first) = premium { plant = plant.with_market_premium_since(Date::ymd(first, 6, 1).unwrap()); }
        if plug { plant = plant.with_plug_in(); }
        if let Some(w) = waiver { plant = plant.with_premium_waiver(Date::ymd(w, 12, 31).unwrap()); }
        let day = Date::ymd(on.0, on.1, 1).unwrap();
        let held = Some(eeg::Provision { law: Law::Eeg2027, fassung: None, para: "§ 104 Abs. 1" });
        let value = plant.applicable_value(day);
        if let Ok(v) = &value { prop_assert_eq!(v.held(), held); }
        if let (Ok(v), Ok(t)) = (&value, plant.feed_in_tariff(day)) {
            prop_assert!(t.value() < v.value());
            prop_assert_eq!(t.held(), held);
        }
        if let Ok(paid) = plant.pass_through(day, market, deduction) {
            prop_assert!(*paid.value() >= Price::ZERO || deduction < Price::ZERO);
            prop_assert!(paid.value().as_ct_per_kwh() <= Decimal::TEN || deduction < Price::ZERO);
        }
        let _ = (plant.market_premium(day, market), plant.fallback_tariff(day), plant.tenant_supplement());
        if let Ok(rb) = plant.refinancing_contribution(day, market) {
            let rb = rb.into_value();
            if let Ok(q) = rb.at(spot) {
                prop_assert!(q >= Price::ZERO && q <= rb.yearly);
            }
        }
        let _ = (plant.support_end(), plant.extension(&[(y, u32::MAX)]), plant.missing_facts().count());
        if let Ok(rule) = plant.negative_price_rule() {
            let _ = (rule.exemption_on(day), rule.basis_on(day), rule.granularity_on(day));
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// Post-support plants (§ 100 Abs. 7 EEG 2023, § 100 Abs. 5 EEG 2027): never a panic; paid
    /// only from 2023 to 2032, after support ends, at most 10 ct/kWh; held exactly when paid from
    /// 2027 on a claim that starts in 2027 or later.
    #[test]
    fn post_support_pass_through_is_total(
        technology in prop_oneof![Just(Technology::Solar(Solar::Building { full_feed_in: false })), Just(Technology::WindOnshore), Just(Technology::Hydro), Just(Technology::Biomass(Fuel::Biogas))],
        (y, m) in (1950i32..2021, 1u8..=12), kw in 1u32..2000, on in (1900i32..=2200, 1u8..=12),
        claim in prop::option::of(any::<bool>()), meter in smart_meter(), market in price(), deduction in price(),
    ) {
        let mut plant = Plant::new(technology, Kilowatt::new(Decimal::from(kw) / Decimal::TEN).unwrap(), Date::ymd(y, m, 1).unwrap());
        if let Some(claim) = claim { plant = plant.with_tariff_on_2020_12_31(claim); }
        if let Some(meter) = meter { plant = plant.with_smart_meter(meter); }
        let day = Date::ymd(on.0, on.1, 1).unwrap();
        let _ = plant.missing_facts().count();
        if let Ok(paid) = plant.pass_through(day, market, deduction) {
            let end = plant.support_end().unwrap().into_value();
            prop_assert!(day > end && (2023..=2032).contains(&day.year()));
            prop_assert!(paid.value().as_ct_per_kwh() <= Decimal::TEN || deduction < Price::ZERO);
            prop_assert_eq!(paid.held().is_some(), day.year() >= 2027 && end.year() >= 2026);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// SR-001 (014): § 8 never panics. A limit exists only under EEG 2027 for first-segment solar
    /// and onshore wind, is lower in a capacity-limited area, is never held, and a missing fact is
    /// one the intake names.
    #[test]
    fn connection_limits_are_total(
        technology in prop_oneof![Just(Technology::Solar(Solar::Other)), Just(Technology::Solar(Solar::Garden)), Just(Technology::WindOnshore), Just(Technology::Hydro)],
        (y, m) in (2025i32..2033, 1u8..=12), watts in 1i64..=i64::MAX, area in prop::option::of(1i64..=i64::MAX),
        permit in prop::option::of(prop::option::of((2024i32..2031, 1u8..=12))),
    ) {
        let mut plant = Plant::new(technology, Kilowatt::new(Decimal::new(watts, 3)).unwrap(), Date::ymd(y, m, 1).unwrap());
        if let Some(area) = area { plant = plant.with_swept_area(SweptArea::square_metres(Decimal::from(area)).unwrap()); }
        if let Some(permit) = permit {
            plant = plant.with_wind_permit(permit.map_or(WindPermit::None, |(y, m)| WindPermit::Granted(Date::ymd(y, m, 1).unwrap())));
        }
        match (plant.connection_limit(GridArea::Open), plant.connection_limit(GridArea::CapacityLimited)) {
            (Ok(open), Ok(limited)) => {
                prop_assert_eq!((open.held(), limited.held()), (None, None));
                let (open, limited) = (open.value().kilowatts(), limited.value().kilowatts());
                prop_assert_eq!(open.is_some(), limited.is_some());
                if let (Some(open), Some(limited)) = (open, limited) {
                    prop_assert!(limited < open && y >= 2027);
                    prop_assert!(matches!(technology, Technology::Solar(Solar::Other) | Technology::WindOnshore));
                }
            }
            (Err(Error::MissingFact { fact, .. }), Err(Error::MissingFact { fact: same, .. })) => {
                prop_assert_eq!(fact, same);
                prop_assert!(plant.missing_facts().any(|f| f == fact));
            }
            other => prop_assert!(false, "{:?}", other),
        }
    }
}

/// The day billed: no value before 2027 changes with it.
fn billed() -> Date {
    Date::ymd(2026, 12, 31).unwrap()
}
