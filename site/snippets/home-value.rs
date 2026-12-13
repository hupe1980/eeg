# use eeg::*;
# use rust_decimal_macros::dec;
let plant = Plant::solar(
    Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(9.8))?,
    Date::ymd(2026, 8, 15)?,
);
let day = Date::ymd(2026, 9, 1)?;         // the day the electricity is fed in
println!("{}", plant.applicable_value(day)?);
// 8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024)
//   · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023
# assert_eq!(plant.applicable_value(day)?.to_string(), "8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023");

plant.feed_in_tariff(day)?;               // 7.70 ct/kWh
plant.market_value_basis()?;              // Jahresmarktwert Solar
let example_market_value = Price::ct_per_kwh(dec!(4.508));
plant.market_premium(day, example_market_value)?; // 3.592 ct/kWh
# assert_eq!(*plant.feed_in_tariff(day)?.value(), Price::ct_per_kwh(dec!(7.70)));
# assert_eq!(*plant.market_premium(day, example_market_value)?.value(), Price::ct_per_kwh(dec!(3.592)));
# Ok::<(), Error>(())
