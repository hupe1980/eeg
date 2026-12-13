# use eeg::*;
# use rust_decimal_macros::dec;
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
let quarter_hour = QuarterHour::start_of(Date::ymd(2027, 5, 10)?) + 48;
let price = Price::ct_per_kwh(dec!(-0.5));
let rule = plant
    .with_smart_meter(SmartMeter::Installed(Date::ymd(2026, 9, 1)?))
    .negative_price_rule()?;
assert_eq!(rule.zeroes(quarter_hour, price)?, Some(true));
# Ok::<(), Error>(())
