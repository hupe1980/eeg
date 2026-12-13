# use eeg::*;
# use rust_decimal_macros::dec;
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(100))?, Date::ymd(2026, 8, 15)?);
# let day = Date::ymd(2026, 9, 1)?;
let value = plant.applicable_value(day)?;
value.value();               // &Price
value.basis().iter();        // Provision { law, fassung, para }
assert!(value.basis().cites(Law::Eeg2023, "§ 23c"));
assert!(value.held().is_none());
assert_eq!(*value.value(), Price::ct_per_kwh(dec!(6.432)));
println!("{value}");         // 6.432 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · … · § 23c EEG 2023
# Ok::<(), Error>(())
