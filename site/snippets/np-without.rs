# use eeg::*;
# use rust_decimal_macros::dec;
# let start = QuarterHour::start_of(Date::ymd(2026, 4, 30)?);
# let prices: Vec<(QuarterHour, Price)> =
#     (0i64..33 * 96).map(|i| (start + i, Price::ct_per_kwh(dec!(-1.5)))).collect();
let rule = Regime::YearlyHours.rule_without_exemptions();
rule.granularity_on(Date::ymd(2026, 1, 1)?)?; // HourRuns { hours: 2 }
let view = rule.apply(&prices)?;              // zeroed for every plant that is not exempt
# assert_eq!(rule.granularity_on(Date::ymd(2026, 1, 1)?)?, Granularity::HourRuns { hours: 2 });
# let _ = view;
# Ok::<(), Error>(())
