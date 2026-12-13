# use eeg::*;
# use rust_decimal_macros::dec;
let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(5))?, Date::ymd(2004, 6, 1)?)
    .with_tariff_on_2020_12_31(true)
    .with_smart_meter(SmartMeter::None);
let day = Date::ymd(2027, 6, 1)?;
let market = Price::ct_per_kwh(dec!(4.508)); // illustrative annual market value
let notice = AnnualDeduction::on(day)?;
println!("{} from {}", notice.amount, notice.source);
let rate = roof.post_support_tariff(day, market)?;
println!("{rate}"); // 3.907 ct/kWh with the applicable provisions
# assert_eq!(roof.support_end()?.to_string(), "2024-12-31 — § 9 Abs. 1 EEG 2000");
# assert_eq!(notice.amount, Price::ct_per_kwh(dec!(0.601)));
# assert_eq!(*rate.value(), Price::ct_per_kwh(dec!(3.907)));
# assert_eq!(rate.held(), None);
# Ok::<(), Error>(())
