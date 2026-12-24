# use eeg::{Date, Kilowatt, Plant, Regime, SmartMeter, Solar};
# use rust_decimal_macros::dec;
let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(300))?, Date::ymd(2023, 6, 1)?)
    .with_smart_meter(SmartMeter::InstalledBefore(2027))
    .with_opt_in(Date::ymd(2027, 1, 1)?); // the day the declaration takes effect

let ct = |day| roof.applicable_value(day).map(|value| value.value().as_ct_per_kwh());
assert_eq!(ct(Date::ymd(2027, 1, 1)?)? - ct(Date::ymd(2026, 12, 31)?)?, dec!(0.6));

let rule = roof.negative_price_rule()?;
assert_eq!(rule.regime_on(Date::ymd(2026, 12, 31)?), Regime::YearlyHours);
assert_eq!(rule.regime_on(Date::ymd(2027, 1, 1)?), Regime::Eeg2027); // every negative quarter hour
# Ok::<(), eeg::Error>(())
