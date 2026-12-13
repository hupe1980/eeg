# use eeg::*;
# use rust_decimal_macros::dec;
# let start = QuarterHour::start_of(Date::ymd(2027, 4, 30)?);
# let prices: Vec<(QuarterHour, Price)> =
#     (0i64..33 * 96).map(|i| (start + i, Price::ct_per_kwh(dec!(-1.5)))).collect();
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
# let plant = plant.with_smart_meter(SmartMeter::Installed(Date::ymd(2026, 9, 1)?));
# let metered_kwh: Vec<(QuarterHour, rust_decimal::Decimal)> = prices.iter().map(|(q, _)| (*q, dec!(1.2))).collect();
let rule = plant.negative_price_rule()?;
let view = rule.apply(&prices)?;           // &[(QuarterHour, Price)], 30 April – 1 June
let may = view.within_month(Date::ymd(2027, 5, 1)?);
assert_eq!(may.undetermined_quarter_hours(), 0);
may.zeroed_quarter_hours();
may.affected_days();                       // § 51 Abs. 3, for the Ausfallvergütung
may.sum_over(metered_kwh.iter().copied())?; // kWh fed in while zeroed
# Ok::<(), Error>(())
