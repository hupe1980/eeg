# use eeg::*;
# use rust_decimal_macros::dec;
# let start = QuarterHour::start_of(Date::ymd(2026, 1, 1)?);
# let prices: Vec<(QuarterHour, Price)> =
#     (0i64..365 * 96).map(|i| (start + i, Price::ct_per_kwh(dec!(-1.5)))).collect();
# let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2025, 6, 1)?);
# let view = plant.negative_price_rule()?.apply(&prices)?;
let regular = plant.support_end()?.into_value();      // 2045-12-31
let zeroed = view.within_year(2026).zeroed_quarter_hours();
let last = plant.extension(&[(2026, zeroed)])?.into_value().end_after(regular);
# assert_eq!(regular, Date::ymd(2045, 12, 31)?);
# let _ = last;
# Ok::<(), Error>(())
