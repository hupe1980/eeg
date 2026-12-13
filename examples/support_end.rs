//! Wind farm: the value of an award at its site, and the last day it is paid.
//!
//! cargo run --example support_end

use eeg::rust_decimal::Decimal;
use eeg::{Date, Error, Kilowatt, Plant, Price, Region, SiteQuality, Technology, Tender};

fn main() -> Result<(), Error> {
    // A 5.6 MW turbine, awarded 7.35 ct/kWh in May 2023, commissioned 01.04.2026.
    let award = Tender::awarded(
        "2023-05-01".parse()?,
        "2023-06-20".parse()?,
        Price::ct_per_kwh(Decimal::new(735, 2)),
    );
    let turbine =
        Plant::new(Technology::WindOnshore, Kilowatt::new(Decimal::from(5600))?, "2026-04-01".parse()?)
            .with_tender(award);

    // An award is for the reference site: without this site's quality there is no value.
    println!("value:     {}", turbine.applicable_value(turbine.commissioned()).unwrap_err());
    for fact in turbine.missing_facts() {
        println!("to ask:    {fact}");
    }
    let turbine = turbine.with_site_quality(SiteQuality::percent(Decimal::from(75), Region::Other)?);
    println!("value:     {}", turbine.applicable_value(turbine.commissioned())?);

    // Commissioned more than 30 months after the award, so the 20 years already run.
    let regular = turbine.support_end()?;
    println!("regular:   {regular}");

    // Zeroed quarter hours per calendar year, from `Classification::within_year`.
    let extension = turbine.extension(&[(2026, 1_400), (2027, 2_100)])?;
    let last = extension.value().end_after(*regular.value());
    println!("extension: {extension}");
    println!("last day:  {last}");
    assert_eq!(last, Date::ymd(2046, 1, 26)?);
    Ok(())
}
