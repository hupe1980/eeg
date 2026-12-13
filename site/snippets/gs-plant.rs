use eeg::{Date, Kilowatt, Plant, Solar};
use rust_decimal_macros::dec;

let plant = Plant::solar(
    Solar::Building { full_feed_in: false },
    Kilowatt::new(dec!(9.8))?,
    Date::ymd(2026, 8, 15)?,
);
# let _ = plant;
# Ok::<(), eeg::Error>(())
