//! Onshore wind. The reference is either an award or the statutory annual value.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::{P23_46_1, P23_46_2, SMALL_WIND_KW, statutory_wind_reference, wind_correction, wind_value};
use crate::{
    Basis, Cited, Error, Fact, Law, Plant, Price, Provision, Region, StatutoryWind, Subject, Technology,
};

/// The uncorrected reference for a statutory onshore wind value (§ 46 Abs. 1–2 EEG 2023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct WindReference {
    /// Year of the auctions whose highest successful bids determine the reference.
    pub auction_year: i32,
    /// Published mean at a 100% reference site.
    pub value: Price,
    /// Bundesnetzagentur publication of the annual mean.
    pub source: &'static str,
}

impl fmt::Display for WindReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} auctions)", self.value, self.auction_year)
    }
}

impl Plant {
    /// The § 46 reference before site correction. The Bundesnetzagentur publishes the mean
    /// of the highest successful bids of each round two years before commissioning.
    /// This covers conventional turbines above 50 kW commissioned in 2025 and 2026.
    /// § 100 Abs. 35 concerns 2024. The special cases in § 46 Abs. 3 and their transitions
    /// under §§ 100 and 101 need a [stated value](Plant::with_value).
    ///
    /// The caller establishes eligibility under § 22 Abs. 2. A tender takes the award route.
    /// [`Plant::applicable_value`] applies the § 36h correction or takes a stated final value.
    ///
    /// ```
    /// use eeg::{Date, Kilowatt, Plant, Region, SiteQuality, StatutoryWind, Technology};
    /// use rust_decimal_macros::dec;
    /// let day = Date::ymd(2026, 1, 1)?;
    /// let turbine = Plant::new(Technology::WindOnshore, Kilowatt::new(dec!(100))?, day)
    ///     .with_statutory_wind(StatutoryWind::Conventional)
    ///     .with_site_quality(SiteQuality::percent(dec!(95), Region::Other)?);
    /// assert_eq!(turbine.wind_reference()?.value().auction_year, 2024);
    /// assert_eq!(turbine.applicable_value(day)?.value().as_ct_per_kwh(), dec!(7.58));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    pub fn wind_reference(&self) -> Result<Cited<WindReference>, Error> {
        let outside = Error::NoData { subject: Subject::StatutoryWind, date: self.commissioned };
        let reference = statutory_wind_reference(self.commissioned.year()).ok_or(outside)?;
        if self.technology != Technology::WindOnshore || self.tender.is_some() {
            return Err(Error::NotEntitled { basis: P23_46_1 });
        }
        if self.capacity.get() <= SMALL_WIND_KW || self.statutory_wind == Some(StatutoryWind::Airborne) {
            return Err(outside);
        }
        if self.statutory_wind.is_none() {
            return Err(Error::MissingFact { fact: Fact::StatutoryWind, basis: P23_46_1 });
        }
        Ok(Cited::new(reference, Basis::from_slice(&[P23_46_1, P23_46_2])))
    }

    /// `base` corrected by the site quality, and the provision that corrects it.
    pub(crate) fn correct_wind(&self, law: Law, base: Price) -> Result<(Price, Provision), Error> {
        let bid = self.key_date();
        let no_data = Error::NoData { subject: Subject::WindCorrection, date: bid };
        wind_correction(law, Region::Other, bid).ok_or(no_data)?;
        let quality = self
            .site_quality
            .ok_or(Error::MissingFact { fact: Fact::SiteQuality, basis: wind_value(law) })?;
        let (table, provision) = wind_correction(law, quality.region(), bid).ok_or(no_data)?;
        let (factor, scale) = interpolate(table, quality.as_percent()).ok_or(no_data)?;
        Ok((corrected(base.as_ct_per_kwh(), factor, scale)?, provision))
    }
}

/// § 36h Abs. 1. Factors in hundredths, linearly interpolated over ten percentage points.
/// Keep the exact numerator and its decimal scale. Even 28 places can lose the side of a tie.
fn interpolate(points: &[(u32, u32)], at: Decimal) -> Option<(i128, u32)> {
    let &(mut x, mut y) = points.first()?;
    if at <= Decimal::from(x) {
        return Some((i128::from(y), 0));
    }
    for &(right, next) in &points[1..] {
        if at <= Decimal::from(right) {
            // at is inside [50, 150]. Each product is below 10^32.
            let unit = 10i128.pow(at.scale());
            let offset = at.mantissa() - i128::from(x) * unit;
            let numerator = i128::from(y) * 10 * unit + (i128::from(next) - i128::from(y)) * offset;
            return Some((numerator, at.scale() + 1));
        }
        (x, y) = (right, next);
    }
    Some((i128::from(y), 0))
}

/// § 36h Abs. 5. Multiply in hundredths of ct/kWh, rounding once half away from zero.
/// Discard the low decimal digits of the product one at a time, carrying into the next
/// digit. This keeps even the longest fractional inputs within i128.
fn corrected(base: Decimal, factor: i128, scale: u32) -> Result<Price, Error> {
    let mut digits = base.mantissa().abs();
    let (mut carry, mut last) = (0, 0);
    for _ in 0..base.scale() + scale {
        let partial = digits % 10 * factor + carry;
        digits /= 10;
        carry = partial / 10;
        last = partial % 10;
    }
    let cents = digits
        .checked_mul(factor)
        .and_then(|v| v.checked_add(carry + i128::from(last >= 5)))
        .ok_or(Error::Overflow)?;
    let mut signed = if base.is_sign_negative() { -cents } else { cents };
    for places in (0..=2).rev() {
        if let Ok(value) = Decimal::try_from_i128_with_scale(signed, places) {
            return Ok(Price::ct_per_kwh(value));
        }
        if signed % 10 != 0 {
            break;
        }
        signed /= 10;
    }
    Err(Error::Overflow)
}
