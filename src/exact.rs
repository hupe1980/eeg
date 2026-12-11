//! Sums of decimals without rounding on the way: the same result in every order.
//!
//! `Decimal` holds 28 to 29 digits, so adding 10²⁸ and 10⁻²⁸ rounds and a partial sum can leave
//! its range though the total does not. Two integers hold every digit of both.

use core::cmp::Ordering;

use rust_decimal::Decimal;

/// The most decimal places a `Decimal` has.
const PLACES: u32 = Decimal::MAX_SCALE;
const ONE: i128 = 10i128.pow(PLACES);

/// A running sum: `whole + fraction / 10²⁸`.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sum {
    whole: i128,
    fraction: i128,
    /// The most places of any term: what the total is shown with.
    scale: u32,
}

impl Sum {
    /// `None` if the sum leaves 128 bits, which takes more than 10⁹ terms.
    pub(crate) fn add(self, x: Decimal) -> Option<Sum> {
        let scale = x.scale().min(PLACES);
        let unit = 10i128.pow(scale);
        let fraction = self.fraction + x.mantissa() % unit * (ONE / unit);
        Some(Sum {
            whole: self.whole.checked_add(x.mantissa() / unit)?.checked_add(fraction.div_euclid(ONE))?,
            fraction: fraction.rem_euclid(ONE),
            scale: self.scale.max(scale),
        })
    }

    /// Against zero. The fraction is never negative, so a negative whole decides alone.
    pub(crate) fn sign(self) -> Ordering {
        (self.whole, self.fraction).cmp(&(0, 0))
    }

    /// The total with as many places as its terms have and a decimal holds; digits beyond that
    /// are rounded once, half away from zero. `None` if the total is out of range.
    pub(crate) fn to_decimal(self) -> Option<Decimal> {
        let negative = self.whole < 0;
        // Sign and magnitude: −1 + 0.25 is −(0 + 0.75).
        let (whole, fraction) = match (negative, self.fraction) {
            (false, f) => (self.whole, f),
            (true, 0) => (self.whole.checked_neg()?, 0),
            (true, f) => (-(self.whole + 1), ONE - f),
        };
        (0..=self.scale).rev().find_map(|scale| {
            let dropped = 10i128.pow(PLACES - scale);
            let digits = fraction / dropped + i128::from(fraction % dropped * 2 >= dropped);
            let m = whole.checked_mul(10i128.pow(scale))?.checked_add(digits)?;
            Decimal::try_from_i128_with_scale(if negative { -m } else { m }, scale).ok()
        })
    }
}
