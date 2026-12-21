use eeg::{Date, GridArea, Kilowatt, Plant, Solar, SweptArea, Technology, WindPermit};
use rust_decimal_macros::dec;

let park = Plant::solar(Solar::Other, Kilowatt::new(dec!(1000))?, Date::ymd(2027, 9, 1)?);
let turbine = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(5600))?, Date::ymd(2029, 6, 1)?)
    .with_wind_permit(WindPermit::Granted(Date::ymd(2027, 10, 1)?))
    .with_swept_area(SweptArea::from_rotor_diameter(dec!(150))?);

park.connection_limit(GridArea::Open)?;           // at most 700 kW — § 8 Abs. 1 S. 4 Nr. 1 EEG 2027
park.connection_limit(GridArea::CapacityLimited)?; // at most 500 kW
let kw = turbine.connection_limit(GridArea::Open)?.value().kilowatts(); // 280 W/m²: about 4948 kW
# assert_eq!(park.connection_limit(GridArea::Open)?.to_string(), "at most 700 kW — § 8 Abs. 1 S. 4 Nr. 1 EEG 2027");
# assert_eq!(park.connection_limit(GridArea::CapacityLimited)?.value().kilowatts(), Some(dec!(500)));
# assert_eq!(kw.map(|kw| kw.round()), Some(dec!(4948)));
# Ok::<(), eeg::Error>(())
