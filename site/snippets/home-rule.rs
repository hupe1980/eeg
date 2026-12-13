# use eeg::*;
# use rust_decimal_macros::dec;
# let start = QuarterHour::start_of(Date::ymd(2026, 4, 30)?);
# let prices: Vec<(QuarterHour, Price)> =
#     (0i64..33 * 96).map(|i| (start + i, Price::ct_per_kwh(dec!(-1.5)))).collect();
// 750 kWp rooftop, commissioned 01.06.2023
let plant = Plant::solar(
    Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(750))?,
    Date::ymd(2023, 6, 1)?,
);
let rule = plant.negative_price_rule()?; // 2 h in 2026
let view = rule.apply(&prices)?;         // 30.04. – 01.06.

for (qh, status) in view.iter() {
    if status == Status::Zeroed { /* unpaid */ }
#   let _ = qh;
}
let may = view.within_month(Date::ymd(2026, 5, 1)?);
may.zeroed_quarter_hours();              // May only
may.affected_days();                     // § 51 Abs. 3
# Ok::<(), Error>(())
