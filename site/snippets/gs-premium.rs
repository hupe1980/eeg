# use eeg::*;
# use rust_decimal_macros::dec;
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
# let day = Date::ymd(2026, 9, 1)?;
let basis = plant.market_value_basis()?;                  // Jahresmarktwert Solar
let premium = plant.market_premium(day, Price::ct_per_kwh(dec!(4.508)))?;
assert_eq!(*premium.value(), Price::ct_per_kwh(dec!(3.592)));
# let _ = basis;
# Ok::<(), Error>(())
