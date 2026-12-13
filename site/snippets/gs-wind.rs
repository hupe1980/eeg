# use eeg::*;
# use rust_decimal_macros::dec;
# let (commissioned, day) = (Date::ymd(2024, 6, 1)?, Date::ymd(2026, 9, 1)?);
# let turbine = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(5600))?, commissioned)
#     .with_tender(Tender::awarded(Date::ymd(2023, 5, 1)?, Date::ymd(2023, 6, 15)?, Price::ct_per_kwh(dec!(6.00))));
let turbine = turbine.with_site_quality(SiteQuality::percent(dec!(75), Region::Other)?);
turbine.applicable_value(day)?;   // the award × the § 36h correction factor
turbine.support_end()?;        // the last day of regular support
# Ok::<(), Error>(())
