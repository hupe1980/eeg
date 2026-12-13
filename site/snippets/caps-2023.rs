# use eeg::*;
# use rust_decimal_macros::dec;
let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2025, 6, 1)?)
    .with_direct_marketing(false)
    .with_control_test(ControlTest::Pending);
roof.feed_in_cap(Date::ymd(2026, 6, 1)?)?; // 60 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 EEG 2023
# assert_eq!(roof.feed_in_cap(Date::ymd(2026, 6, 1)?)?.to_string(), "60 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 EEG 2023");
# Ok::<(), Error>(())
