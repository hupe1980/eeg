use eeg::{Date, Kilowatt, Plant, Solar};
use rust_decimal_macros::dec;

let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2027, 9, 1)?);
let value = roof.applicable_value(Date::ymd(2029, 6, 1)?)?;
// 7.43 ct/kWh — § 48 Abs. 2 S. 1 Nr. 1 lit. b EEG 2027 · § 49 S. 1 EEG 2027, held by § 104 Abs. 1 EEG 2027
assert!(value.held().is_some());
# assert_eq!(value.to_string(), "7.43 ct/kWh — § 48 Abs. 2 S. 1 Nr. 1 lit. b EEG 2027 · § 49 S. 1 EEG 2027, held by § 104 Abs. 1 EEG 2027");
# Ok::<(), eeg::Error>(())
