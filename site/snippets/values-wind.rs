# use eeg::*;
# use rust_decimal_macros::dec;
# let (commissioned, day) = (Date::ymd(2024, 6, 1)?, Date::ymd(2026, 9, 1)?);
# let (bid_date, award_date) = (Date::ymd(2023, 5, 1)?, Date::ymd(2023, 6, 15)?);
let turbine = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(5600))?, commissioned)
    .with_tender(Tender::awarded(bid_date, award_date, Price::ct_per_kwh(dec!(6.00))))
    .with_site_quality(SiteQuality::percent(dec!(75), Region::Other)?);
turbine.applicable_value(day)?; // 7.35 ct/kWh — § 22 EEG 2023 · § 36h Abs. 1 EEG 2023
# assert_eq!(turbine.applicable_value(day)?.to_string(), "7.35 ct/kWh — § 22 EEG 2023 · § 36h Abs. 1 EEG 2023");
# Ok::<(), Error>(())
