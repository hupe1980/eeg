# use eeg::*;
# use rust_decimal_macros::dec;
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
let day = Date::ymd(2026, 9, 1)?;                         // the day the electricity is fed in
println!("{}", plant.applicable_value(day)?);
// 8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023
println!("{}", plant.feed_in_tariff(day)?.value());   // 7.70 ct/kWh
# assert_eq!(plant.feed_in_tariff(day)?.value().to_string(), "7.70 ct/kWh");
# Ok::<(), Error>(())
