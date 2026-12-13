# use eeg::*;
# use rust_decimal_macros::dec;
let legacy = Plant::solar(Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(10))?, Date::ymd(2018, 6, 1)?)
    .with_control_test(ControlTest::Pending)
    .with_legacy_control(LegacyControl::Limit70);
let cap = legacy.feed_in_cap(Date::ymd(2026, 6, 1)?)?;
assert_eq!(cap.value().ratio(), Some(dec!(0.7)));
# Ok::<(), Error>(())
