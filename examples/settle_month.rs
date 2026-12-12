//! Grid operator: settle May for a plant under the 2023 rule. The prices run from 30 April to
//! 1 June, so runs across the month's boundaries are judged on their full length.
//!
//! cargo run --example settle_month

use eeg::rust_decimal::Decimal;
use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, Solar};

fn main() -> Result<(), eeg::Error> {
    // 750 kWp rooftop, commissioned 01.06.2023: § 51 F. 24.02.2025, two hours in 2026.
    let plant = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(Decimal::from(750))?,
        Date::ymd(2023, 6, 1)?,
    );
    let rule = plant.negative_price_rule()?;

    // Synthetic quarter-hour prices: −8 €/MWh from 11:00 to 15:00 at weekends, +3 on weekdays,
    // 70 otherwise. Metered feed-in: 150 kWh per quarter hour at noon, 20 otherwise.
    let mut prices = Vec::new();
    let mut metered = Vec::new();
    let mut day = Date::ymd(2026, 4, 30)?;
    while day <= Date::ymd(2026, 6, 1)? {
        let weekend = matches!(day.day() % 7, 2 | 3); // Saturdays and Sundays of May 2026
        let start = QuarterHour::start_of(day);
        for i in 0..96 {
            let noon = (44..60).contains(&i);
            let eur = match (noon, weekend) {
                (true, true) => -8,
                (true, false) => 3,
                _ => 70,
            };
            prices.push((start + i, Price::eur_per_mwh(Decimal::from(eur))));
            metered.push((start + i, Decimal::from(if noon { 150 } else { 20 })));
        }
        day = day.next();
    }

    let view = rule.apply(&prices)?;
    let may = view.within_month(Date::ymd(2026, 5, 1)?);
    assert_eq!(may.undetermined_quarter_hours(), 0, "the month is settled");
    println!("basis:                {}", rule.basis_on(Date::ymd(2026, 5, 1)?)?);
    println!("zeroed quarter hours: {}", may.zeroed_quarter_hours());
    println!("days affected:        {} (§ 51 Abs. 3)", may.affected_days());
    println!("kWh in zeroed slots:  {}", may.sum_over(metered.iter().copied())?);
    for run in may.runs().take(3) {
        println!("  {} – {} ({} quarter hours)", run.start, run.end, run.quarter_hours());
    }
    Ok(())
}
