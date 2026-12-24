//! EEG 2027: tariffs, refinancing contribution, post-support payments and the § 102 opt-in.
//!
//! cargo run --example eeg_2027

use eeg::rust_decimal::Decimal;
use eeg::{Date, Error, Kilowatt, Plant, Price, SmartMeter, Solar};

fn main() -> Result<(), Error> {
    // A 9.8 kWp roof commissioned 01.09.2027: § 48 Abs. 2 by year, degressed by § 49 S. 1.
    let roof = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::new(98, 1))?,
        "2027-09-01".parse()?,
    );
    for year in 2027..=2030 {
        let day = Date::ymd(year, 10, 1)?;
        println!("{year} value:  {}", roof.applicable_value(day)?);
        println!("{year} tariff: {:.2}", roof.feed_in_tariff(day)?);
    }

    // A 750 kWp park in direct marketing: premium and refinancing contribution (Anlage 1).
    let park = Plant::solar(Solar::Other, Kilowatt::new(Decimal::from(750))?, "2027-03-01".parse()?)
        .with_direct_marketing(true);
    let day = Date::ymd(2027, 6, 1)?;
    let low = Price::ct_per_kwh(Decimal::new(4508, 3));
    let high = Price::ct_per_kwh(Decimal::new(75, 1));
    println!("premium at 4.508:      {}", park.market_premium(day, low)?);
    let rb = park.refinancing_contribution(day, high)?;
    println!("contribution at 7.5:   {rb}");
    let quarter_hour = rb.value().at(Price::ct_per_kwh(Decimal::ONE))?;
    println!("  at a spot of 1 ct:   {quarter_hour}");
    assert_eq!(quarter_hour, Price::ct_per_kwh(Decimal::new(50, 2)));
    assert!(rb.held().is_some());

    // A 5 kWp roof of 2004, on the tariff on 31.12.2020, past its 20 years: the pass-through
    // (§ 100 Abs. 7 EEG 2023, § 100 Abs. 5 EEG 2027), not held — its claim predates 2027.
    let old = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(5))?,
        "2004-06-01".parse()?,
    )
    .with_tariff_on_2020_12_31(true)
    .with_smart_meter(SmartMeter::None);
    println!("support ended:         {}", old.support_end()?);
    for year in [2026, 2027] {
        let paid = old.post_support_tariff(Date::ymd(year, 6, 1)?, low)?;
        println!("{year} pass-through:     {paid}");
        assert!(paid.held().is_none());
    }

    // A 300 kWp roof of 2023 opts into the new negative-price rule (§ 102).
    let opted = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(300))?,
        "2023-06-01".parse()?,
    )
    .with_smart_meter(SmartMeter::InstalledBefore(2027))
    .with_opt_in(Date::ymd(2027, 1, 1)?);
    for day in [Date::ymd(2026, 12, 31)?, Date::ymd(2027, 1, 1)?] {
        println!("{day} opted in:   {}", opted.applicable_value(day)?);
        println!("                       {}", opted.negative_price_rule()?.regime_on(day));
    }
    Ok(())
}
