//! Installer: what a new solar plant earns per kWh.
//!
//! cargo run --example rate -- --kw 9.8 --since 2026-08-15 [--full-feed-in] [--ground]

use eeg::rust_decimal::Decimal;
use eeg::{Cited, Date, Kilowatt, Plant, Price, Solar};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut kw = None;
    let mut since = None;
    let mut kind = Solar::Building { full_feed_in: false };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--kw" => {
                kw = Some(
                    args.next().ok_or("--kw needs a value")?.parse::<Decimal>().map_err(|e| e.to_string())?,
                )
            }
            "--since" => since = Some(args.next().ok_or("--since needs a date")?.parse::<Date>()?),
            "--full-feed-in" => kind = Solar::Building { full_feed_in: true },
            "--ground" => kind = Solar::Other,
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    let kw = Kilowatt::new(kw.ok_or("--kw is required")?)?;
    let plant = Plant::solar(kind, kw, since.ok_or("--since YYYY-MM-DD is required")?);

    println!("{:<20} {:.4}", "anzulegender Wert", plant.applicable_value()?);
    show("feed-in tariff", plant.feed_in_tariff());
    show("Ausfallvergütung", plant.fallback_tariff());
    show("Mieterstromzuschlag", plant.tenant_supplement());
    println!("{:<20} {}", "market value", plant.market_value_basis()?);
    println!("{:<20} {}", "paid until", plant.support_end()?);
    Ok(())
}

/// A payment this plant gets, or why it does not.
fn show(name: &str, rate: Result<Cited<Price>, eeg::Error>) {
    match rate {
        Ok(rate) => println!("{name:<20} {rate:.4}"),
        Err(e) => println!("{name:<20} none: {e}"),
    }
}
