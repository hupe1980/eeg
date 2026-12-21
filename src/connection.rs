//! § 8 EEG 2027: the feed-in a new plant may be connected for (systemdienliche Anschlussleistung).

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::plant::WindPermit;
use crate::provision::Basis;
use crate::{Cited, Error, Fact, Kilowatt, Plant, Solar, Technology, Version};

/// Whether the grid operator has designated the area of the connection point as capacity-limited
/// for the plant's technology (§ 14 Abs. 1d EnWG).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GridArea {
    /// Not designated when the connection point was determined, or no longer.
    Open,
    /// Designated when the connection point was determined, and still so.
    #[doc(alias = "kapazitätslimitiert")]
    CapacityLimited,
}

/// The most a plant may feed in at its connection point under § 8 EEG 2027:
/// [`Plant::connection_limit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "systemdienliche Anschlussleistung")]
pub enum ConnectionLimit {
    /// § 8 sets no limit.
    None,
    /// At most this power. The limits of plants at one connection point add up: § 8 Abs. 1 S. 6
    /// applies them to the joint feed-in.
    Max(Kilowatt),
}

impl ConnectionLimit {
    /// The limit in kW, if there is one.
    pub fn kilowatts(self) -> Option<Decimal> {
        match self {
            ConnectionLimit::None => None,
            ConnectionLimit::Max(kw) => Some(kw.get()),
        }
    }
}

impl fmt::Display for ConnectionLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionLimit::None => f.write_str("no connection limit"),
            ConnectionLimit::Max(kw) => write!(f, "at most {kw}"),
        }
    }
}

impl Plant {
    /// The most this plant may feed in at its connection point under § 8 Abs. 1 S. 4 – 6 and
    /// Abs. 1a EEG 2027, a preview of BT-Drs. 21/9679.
    ///
    /// | Plant under EEG 2027 | Open area | Capacity-limited area |
    /// |---|---|---|
    /// | first-segment solar ([`Solar::Other`]), neither bid nor commissioned before 2027-07-01 | 70 % of its capacity | 50 % |
    /// | onshore wind, not exempt | 280 W per m² of swept area | 245 W per m² |
    /// | everything else, and plants of earlier laws | no limit | no limit |
    ///
    /// A turbine is exempt if its BImSchG permit is older than 2027-07-01 and it is bid or
    /// commissioned before 2030. The limit is part of the claim to be connected. An agreement
    /// under § 8a can set another one. The duties of § 9, [`Plant::feed_in_cap`], stand beside
    /// it. No EU approval is needed: § 8 is outside § 104.
    ///
    /// Fails with [`Error::MissingFact`] where the permit ([`Plant::with_wind_permit`]) or the
    /// swept area ([`Plant::with_swept_area`]) decides and is not stated.
    ///
    /// ```
    /// use eeg::{Date, GridArea, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    /// let park = Plant::solar(Solar::Other, Kilowatt::new(dec!(1000))?, Date::ymd(2027, 9, 1)?);
    /// let limit = park.connection_limit(GridArea::Open)?;
    /// assert_eq!(limit.to_string(), "at most 700 kW — § 8 Abs. 1 S. 4 Nr. 1 EEG 2027");
    /// assert_eq!(park.connection_limit(GridArea::CapacityLimited)?.value().kilowatts(), Some(dec!(500)));
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "§ 8")]
    #[doc(alias = "Netzanschluss")]
    pub fn connection_limit(&self, area: GridArea) -> Result<Cited<ConnectionLimit>, Error> {
        let none = |basis| Ok(Cited::new(ConnectionLimit::None, Basis::from_slice(&[basis])));
        if self.version() != Version::Eeg2027 {
            return none(P27_100_1);
        }
        let limited = area == GridArea::CapacityLimited;
        let (size, per_thousand, basis) = match self.technology {
            Technology::Solar(Solar::Other) => {
                if self.key_date() < CONNECTION_FROM {
                    return none(P27_8_1A_NR1);
                }
                let (percent, basis) = if limited {
                    (CONNECTION_SOLAR_PERCENT_LIMITED, P27_8_1_S5_NR1)
                } else {
                    (CONNECTION_SOLAR_PERCENT, P27_8_1_S4_NR1)
                };
                (self.capacity.get(), percent * Decimal::TEN, basis)
            }
            Technology::WindOnshore => {
                if self.key_date() < CONNECTION_WIND_UNTIL {
                    match self.wind_permit {
                        Some(WindPermit::Granted(day)) if day < CONNECTION_FROM => {
                            return none(P27_8_1A_NR2);
                        }
                        Some(_) => {}
                        None => {
                            return Err(Error::MissingFact { fact: Fact::WindPermit, basis: P27_8_1A_NR2 });
                        }
                    }
                }
                let (watts, basis) = if limited {
                    (CONNECTION_WIND_W_M2_LIMITED, P27_8_1_S5_NR2)
                } else {
                    (CONNECTION_WIND_W_M2, P27_8_1_S4_NR2)
                };
                let area = self.swept_area.ok_or(Error::MissingFact { fact: Fact::SweptArea, basis })?;
                (area.get(), watts, basis)
            }
            _ => return none(P27_8_1_S4),
        };
        // Shares in thousandths: 700 ‰ of kW, 280 W = 0.280 kW per m².
        let factor = (per_thousand / Decimal::ONE_THOUSAND).normalize();
        let kw = size.checked_mul(factor).ok_or(Error::Overflow)?.normalize();
        let limit = Kilowatt::new(kw).map_err(|_| Error::Overflow)?;
        Ok(Cited::new(ConnectionLimit::Max(limit), Basis::from_slice(&[basis])))
    }
}
