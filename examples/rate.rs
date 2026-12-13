//! Installer: what a new solar plant earns per kWh.
//!
//! cargo run --example rate -- --kw 9.8 --since 2026-08-15 [--on 2027-06-01] [--full-feed-in] [--ground]
//!
//! `--on` is the day the electricity is fed in; only roofs under 20 kW from 2027 vary with it.

use eeg::rust_decimal::Decimal;
use eeg::{Cited, Date, Kilowatt, Plant, Price, Solar};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut kw = None;
    let mut since = None;
    let mut on = None;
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
            "--on" => on = Some(args.next().ok_or("--on needs a date")?.parse::<Date>()?),
            "--full-feed-in" => kind = Solar::Building { full_feed_in: true },
            "--ground" => kind = Solar::Other,
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    let kw = Kilowatt::new(kw.ok_or("--kw is required")?)?;
    let since = since.ok_or("--since YYYY-MM-DD is required")?;
    let plant = Plant::solar(kind, kw, since);
    let on = on.unwrap_or(since);
    if plant.version() == eeg::Version::Eeg2027 {
        eprintln!("EEG 2027 preview (BT-Drs. 21/9691). For modelling only.");
    }

    show("anzulegender Wert", plant.applicable_value(on));
    show("feed-in tariff", plant.feed_in_tariff(on));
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
