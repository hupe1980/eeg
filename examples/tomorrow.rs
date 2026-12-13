//! Identify tomorrow’s quarter hours with reduced solar support under § 51.
//! Storage decisions also depend on prices, losses and available capacity.
//!
//! cargo run --example tomorrow

use eeg::rust_decimal::Decimal;
use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, SmartMeter, Solar, Status};

fn main() -> Result<(), eeg::Error> {
    // A 30 kWp rooftop of 2025 with a smart meter since 2025: the current § 51 applies from 2026.
    let plant = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(30))?,
        Date::ymd(2025, 4, 1)?,
    )
    .with_smart_meter(SmartMeter::Installed(Date::ymd(2025, 9, 1)?));
    let rule = plant.negative_price_rule()?;
    let day = Date::ymd(2026, 5, 17)?;
    println!("{} — {}", rule.regime(), rule.basis_on(day)?);

    // Tomorrow's day-ahead prices, €/MWh, one per quarter hour (a sunny Sunday in May).
    let start = QuarterHour::start_of(day);
    let prices: Vec<_> = (0..96_i64)
        .map(|i| {
            let hour = i / 4;
            let eur =
                if (11..16).contains(&hour) { -(10 - (13 - hour).abs() * 3) - (i % 4) } else { 60 - hour };
            (start + i, Price::eur_per_mwh(Decimal::from(eur)))
        })
        .collect();

    // Per quarter hour, from its own price — no series needed under the current version.
    for (q, p) in &prices {
        if rule.zeroes(*q, *p)? == Some(true) {
            println!("{q}  {p:.2}  support reduced to zero");
        }
    }
    // The same through the series, which every version supports.
    let view = rule.apply(&prices)?;
    let zeroed = view.iter().filter(|(_, s)| *s == Status::Zeroed).count();
    println!("{zeroed} of {} quarter hours zeroed", prices.len());
    Ok(())
}
