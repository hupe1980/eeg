//! Prices and capacities: decimals with their unit, never a bare number.

use core::fmt;

use rust_decimal::{Decimal, RoundingStrategy};

use crate::Error;

/// A price per unit of energy, held in ct/kWh.
///
/// Built only from a stated unit, so a market value in €/MWh cannot be mistaken for one in
/// ct/kWh: `Price::eur_per_mwh(dec!(-5))` and `Price::ct_per_kwh(dec!(-0.5))` are the same
/// price.
///
/// `Display` prints the decimal as held (`8.10 ct/kWh`); a precision rounds half away from
/// zero (`{:.2}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "Preis")]
pub struct Price(Decimal);

impl Price {
    /// Zero.
    pub const ZERO: Price = Price(Decimal::ZERO);

    /// A price in cent per kilowatt hour, the unit of the EEG's values.
    pub const fn ct_per_kwh(value: Decimal) -> Price {
        Price(value)
    }

    /// A price in euro per megawatt hour, the unit of the day-ahead market. Exact for every
    /// price with up to 27 decimal places (a decimal holds 28; ct/kWh needs one more).
    pub fn eur_per_mwh(value: Decimal) -> Price {
        Price(value / Decimal::TEN)
    }

    /// The price in ct/kWh.
    pub const fn as_ct_per_kwh(self) -> Decimal {
        self.0
    }

    /// The price in €/MWh. Saturates at the bounds of `Decimal`.
    pub fn as_eur_per_mwh(self) -> Decimal {
        self.0.checked_mul(Decimal::TEN).unwrap_or(if self.0.is_sign_negative() {
            Decimal::MIN
        } else {
            Decimal::MAX
        })
    }

    pub(crate) fn checked_sub(self, other: Price) -> Result<Price, Error> {
        self.0.checked_sub(other.0).map(Price).ok_or(Error::Overflow)
    }

    pub(crate) fn round2(self) -> Price {
        Price(self.0.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero))
    }
}

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match f.precision() {
            Some(p) => {
                let v = self.0.round_dp_with_strategy(p as u32, RoundingStrategy::MidpointAwayFromZero);
                write!(f, "{v:.p$} ct/kWh")
            }
            None => write!(f, "{} ct/kWh", self.0),
        }
    }
}

/// Installed capacity in kilowatts, greater than zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[doc(alias = "installierte Leistung")]
pub struct Kilowatt(Decimal);

impl Kilowatt {
    /// A capacity in kW. Fails with [`Error::InvalidCapacity`] unless it is greater than zero.
    pub fn new(kw: Decimal) -> Result<Kilowatt, Error> {
        if kw > Decimal::ZERO { Ok(Kilowatt(kw)) } else { Err(Error::InvalidCapacity) }
    }

    /// A capacity in watts, as registers and inverters report it.
    pub fn from_watts(watts: u64) -> Result<Kilowatt, Error> {
        Kilowatt::new(Decimal::from(watts) / Decimal::ONE_THOUSAND)
    }

    /// The capacity in kW.
    pub const fn get(self) -> Decimal {
        self.0
    }
}

impl fmt::Display for Kilowatt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} kW", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    extern crate std;
    use std::format;

    #[test]
    fn units_agree() {
        assert_eq!(Price::eur_per_mwh(dec!(-5)), Price::ct_per_kwh(dec!(-0.5)));
        assert_eq!(Price::ct_per_kwh(dec!(2)).as_eur_per_mwh(), dec!(20));
        assert_eq!(Price::ct_per_kwh(Decimal::MAX).as_eur_per_mwh(), Decimal::MAX);
    }

    #[test]
    fn display() {
        assert_eq!(format!("{}", Price::ct_per_kwh(dec!(8.10))), "8.10 ct/kWh");
        assert_eq!(format!("{:.2}", Price::ct_per_kwh(dec!(6.4325))), "6.43 ct/kWh");
        assert_eq!(format!("{:.3}", Price::ct_per_kwh(dec!(6.4325))), "6.433 ct/kWh");
    }

    #[test]
    fn capacity_is_positive() {
        assert_eq!(Kilowatt::new(dec!(0)), Err(Error::InvalidCapacity));
        assert_eq!(Kilowatt::from_watts(9_800).unwrap().get(), dec!(9.8));
    }
}
