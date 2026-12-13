use eeg::{ControlTest, Date, FeedInCap, Kilowatt, Plant, Solar};
use rust_decimal_macros::dec;

let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2027, 3, 1)?)
    .with_direct_marketing(false)
    .with_control_test(ControlTest::Passed(Date::ymd(2028, 2, 10)?));

let cap = roof.feed_in_cap(Date::ymd(2027, 6, 1)?)?;
println!("{cap}"); // 50 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 lit. a EEG 2027
let limit_kw = cap.value().ratio().map(|r| (r * roof.capacity().get()).normalize()); // Some(4.9)
assert_eq!(roof.feed_in_cap(Date::ymd(2028, 2, 10)?)?.into_value(), FeedInCap::REMOTE_CONTROL);
# assert_eq!(cap.to_string(), "50 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 lit. a EEG 2027");
# assert_eq!(limit_kw, Some(dec!(4.9)));
# Ok::<(), eeg::Error>(())
