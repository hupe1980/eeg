```rust
let plant = Plant::solar(
    Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(9.8))?,
    Date::ymd(2026, 8, 15)?,
);
println!("{}", plant.applicable_value()?);
// 8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024)
//   · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023

plant.feed_in_tariff()?;                  // 7.70 ct/kWh
plant.market_value_basis()?;              // Jahresmarktwert Solar
plant.market_premium(jw_solar_2025)?;     // 3.592 ct/kWh
```
