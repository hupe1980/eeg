//! Compare export limits for rooftops commissioned in 2018, 2025 and 2027.
//!
//! cargo run --example feed_in_cap

use eeg::rust_decimal::Decimal;
use eeg::{ControlTest, Date, Error, FeedInCap, Kilowatt, LegacyControl, Plant, Solar};

fn main() -> Result<(), Error> {
    eprintln!("EEG 2027 limits are a preview based on BT-Drs. 21/9691.");
    // A 9.8 kWp roof commissioned 01.03.2027 with a feed-in tariff.
    let roof = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::new(98, 1))?,
        "2027-03-01".parse()?,
    );

    // The cap depends on facts eeg does not assume: ask for them.
    for fact in roof.missing_facts() {
        println!("to ask:   {fact}");
    }
    let roof =
        roof.with_direct_marketing(false).with_control_test(ControlTest::Passed("2028-02-10".parse()?));

    for day in ["2027-06-01", "2028-02-10"] {
        let cap = roof.feed_in_cap(day.parse()?)?;
        let limit = cap.value().ratio().map(|r| (r * roof.capacity().get()).normalize());
        println!("{day}: {cap}");
        if let Some(kw) = limit {
            println!("            hold export at {kw} kW");
        }
    }

    // The preview keeps the 50% limit alongside remote control for a 30 kW roof.
    let larger = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(30))?,
        "2027-03-01".parse()?,
    );
    let cap = larger.feed_in_cap(Date::ymd(2035, 1, 1)?)?;
    println!("30 kWp:    {cap}");
    assert_eq!(cap.into_value(), FeedInCap { share: Some(Decimal::from(50)), remote_control: true });

    // A roof of 2025 keeps § 9 EEG 2023: 60 % until its control test, after 2026 as well.
    let today = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::new(98, 1))?,
        "2025-06-01".parse()?,
    )
    .with_direct_marketing(false)
    .with_control_test(ControlTest::Pending);
    println!("2025 roof: {}", today.feed_in_cap(Date::ymd(2026, 6, 1)?)?);
    let legacy = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(10))?,
        Date::ymd(2018, 6, 1)?,
    )
    .with_control_test(ControlTest::Pending)
    .with_legacy_control(LegacyControl::Limit70);
    let cap = legacy.feed_in_cap(Date::ymd(2026, 6, 1)?)?;
    assert_eq!(cap.value().ratio(), Some(Decimal::new(7, 1)));
    println!("2018 roof: {cap}");
    Ok(())
}
