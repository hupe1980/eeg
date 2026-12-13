# use eeg::*;
# use rust_decimal_macros::dec;
let day = Date::ymd(2026, 1, 1)?;
let turbine = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(100))?, day)
    .with_statutory_wind(StatutoryWind::Conventional)
    .with_site_quality(SiteQuality::percent(dec!(95), Region::Other)?);
let reference = turbine.wind_reference()?; // 2024 auctions, 7.32 ct/kWh
let value = turbine.applicable_value(day)?; // 7.58 ct/kWh at this site
# assert_eq!(reference.value().auction_year, 2024);
# assert_eq!(reference.value().value, Price::ct_per_kwh(dec!(7.32)));
# assert_eq!(*value.value(), Price::ct_per_kwh(dec!(7.58)));
# Ok::<(), Error>(())
