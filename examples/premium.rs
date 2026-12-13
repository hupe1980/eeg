//! Direct marketer: which market value a solar park's premium is computed on, and the premium.
//!
//! cargo run --example premium

use eeg::rust_decimal::Decimal;
use eeg::{Date, Kilowatt, Plant, Price, Solar};

fn main() -> Result<(), eeg::Error> {
    // A 750 kWp ground-mounted plant, commissioned 01.03.2026, statutory value.
    let park = Plant::solar(Solar::Other, Kilowatt::new(Decimal::from(750))?, Date::ymd(2026, 3, 1)?);
    let basis = park.market_value_basis()?;
    println!("market value: {basis}");

    // Jahresmarktwert Solar 2025 as published by the TSOs: 4.508 ct/kWh.
    let jw = Price::ct_per_kwh(Decimal::new(4508, 3));
    let premium = park.market_premium(Date::ymd(2026, 3, 1)?, jw)?;
    println!("premium:      {premium}");
    assert_eq!(premium.into_value(), Price::ct_per_kwh(Decimal::new(2152, 3)));
    Ok(())
}
