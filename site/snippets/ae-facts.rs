# use eeg::*;
# use rust_decimal_macros::dec;
# let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
for fact in plant.missing_facts() {
    match fact {
        Fact::SmartMeter => { /* ask: smart meter installed, and when? */ }
        Fact::SiteQuality => { /* ask: onshore wind, Gütefaktor in percent and region */ }
        Fact::ApplicableValue => { /* ask: the value from the award or the grid operator */ }
        Fact::Award => { /* ask: the Zuschlag date and value of the won tender */ }
        _ => {}
    }
}
# Ok::<(), Error>(())
