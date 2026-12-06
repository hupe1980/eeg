//! Installer: what a new solar plant earns per kWh.
//!
//! cargo run --example rate -- --kw 9.8 --since 2026-08-15 [--full-feed-in] [--ground]

use eeg::rust_decimal::Decimal;
use eeg::{Date, Kilowatt, Plant, Solar};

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
            "--since" => since = Some(args.next().ok_or("--since needs a date")?),
            "--full-feed-in" => kind = Solar::Building { full_feed_in: true },
            "--ground" => kind = Solar::Other,
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    let since = since.ok_or("--since YYYY-MM-DD is required")?;
    let mut ymd = since.splitn(3, '-').map(str::parse::<i32>);
    let (y, m, d) = match (ymd.next(), ymd.next(), ymd.next()) {
        (Some(Ok(y)), Some(Ok(m)), Some(Ok(d))) => (y, m as u8, d as u8),
        _ => return Err("--since must be YYYY-MM-DD".into()),
    };
    let plant = Plant::solar(kind, Kilowatt::new(kw.ok_or("--kw is required")?)?, Date::ymd(y, m, d)?);

    println!("anzulegender Wert   {:.4}", plant.applicable_value()?);
    match plant.feed_in_tariff() {
        Ok(fit) => println!("feed-in tariff      {fit:.4}"),
        Err(e) => println!("feed-in tariff      none: {e}"),
    }
    println!("Ausfallvergütung    {}", plant.fallback_tariff()?);
    println!("market value        {}", plant.market_value_basis()?);
    Ok(())
}
