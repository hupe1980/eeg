//! The plant: what it is, when it started, how its value was set, and the facts rules ask for.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::{Date, Error, Fact, Kilowatt, Law, Price, Subject};

/// Below this a site quality is a ratio given as percent.
const LEAST_SITE_QUALITY: Decimal = Decimal::TWO;

/// The energy source and design of a plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[doc(alias = "Energieträger")]
pub enum Technology {
    /// Solar radiation (§ 48).
    Solar(Solar),
    /// Wind on land (§ 46, § 36h).
    WindOnshore,
    /// Wind at sea (WindSeeG).
    WindOffshore,
    /// Hydropower (§ 40).
    Hydro,
    /// Landfill, sewage and mine gas (§ 41).
    Gas,
    /// Biomass (§§ 42–44).
    Biomass(Fuel),
    /// Geothermal energy (§ 45).
    Geothermal,
}

impl Technology {
    pub(crate) fn is_wind(self) -> bool {
        matches!(self, Technology::WindOnshore | Technology::WindOffshore)
    }
}

/// Where a solar plant is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Solar {
    /// On, at or in a building or noise barrier (§ 48 Abs. 2). `full_feed_in`: the operator
    /// told the grid operator before commissioning that all electricity is fed in (§ 48 Abs. 2a);
    /// it is paid more from 2022-07-30.
    #[doc(alias = "Gebäudeanlage")]
    Building {
        /// Volleinspeisung declared under § 48 Abs. 2a.
        #[doc(alias = "Volleinspeisung")]
        full_feed_in: bool,
    },
    /// Every other solar plant, e.g. ground-mounted (§ 48 Abs. 1).
    #[doc(alias = "Freiflächenanlage")]
    Other,
}

/// The fuel of a biomass plant, as far as a rule distinguishes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fuel {
    /// Biogas, not upgraded: subject to § 51b when tendered.
    Biogas,
    /// Biomethane (biogas upgraded to natural-gas quality).
    Biomethane,
    /// Solid or liquid biomass.
    Other,
}

/// A plant's tender (Ausschreibung): the bid round it won and, once known, the award.
///
/// The bid date (Gebotstermin) joins commissioning in choosing the law and the negative-price
/// rule; that needs no award. The award's date chooses the monthly or annual market value and
/// starts an onshore wind plant's support at the latest; its value is the anzulegender Wert.
/// An answer that reads an award not stated fails with [`Fact::Award`].
///
/// ```
/// use eeg::{Date, Kilowatt, Plant, Regime, Solar, Tender};
/// use rust_decimal_macros::dec;
/// // Commissioned after 24.02.2025 from a 2023 round: the 2023 cohort, no award needed.
/// let plant = Plant::solar(Solar::Other, Kilowatt::new(dec!(750))?, Date::ymd(2025, 4, 1)?)
///     .with_tender(Tender::bid(Date::ymd(2023, 6, 1)?));
/// assert_eq!(plant.regime()?, Regime::YearlyHours);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Ausschreibung")]
pub struct Tender {
    /// The Gebotstermin of the round.
    #[doc(alias = "Gebotstermin")]
    pub bid_date: Date,
    /// The award, if known.
    pub award: Option<Award>,
}

impl Tender {
    /// A won bid round whose award is not stated.
    pub const fn bid(bid_date: Date) -> Tender {
        Tender { bid_date, award: None }
    }

    /// A won bid round with its award.
    pub const fn awarded(bid_date: Date, award_date: Date, value: Price) -> Tender {
        Tender { bid_date, award: Some(Award { date: award_date, value }) }
    }
}

/// The award (Zuschlag) of a tender.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Zuschlag")]
pub struct Award {
    /// The date the Zuschlag was announced.
    pub date: Date,
    /// The awarded value (Zuschlagswert), for onshore wind at the reference site.
    pub value: Price,
}

/// Whether a smart meter (intelligentes Messsystem) is installed, as the current § 51 Abs. 2
/// Nr. 1 asks: a plant under 100 kW is exempt until the end of the calendar year it gets one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "intelligentes Messsystem")]
#[doc(alias = "iMSys")]
pub enum SmartMeter {
    /// Installed on this date: exempt through the end of its year.
    Installed(Date),
    /// Installed in some year before this one, which one is not known: not exempt from this
    /// year on; before it, the exemption is unknown ([`Error::MissingFact`],
    /// [`Status::Undetermined`](crate::Status::Undetermined)).
    InstalledBefore(i32),
    /// Not installed.
    None,
}

/// Whether a site lies in the Südregion (§ 3 Nr. 43c, Anlage 5 EEG 2023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Südregion")]
pub enum Region {
    /// In the Südregion: § 36h EEG 2023 corrects down to 50 %.
    South,
    /// Elsewhere: it corrects down to 60 %.
    Other,
}

/// The site quality (Gütefaktor) of an onshore wind plant: its yield relative to the reference
/// yield, in percent (§ 36h Abs. 1, Anlage 2), and the region of the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Gütefaktor")]
#[doc(alias = "Standortgüte")]
pub struct SiteQuality {
    percent: Decimal,
    region: Region,
}

impl SiteQuality {
    /// A site quality in percent: `dec!(75)` is 75 % of the reference yield. Fails with
    /// [`Error::InvalidSiteQuality`] at 2 % or less, where a ratio was given instead.
    pub fn percent(value: Decimal, region: Region) -> Result<SiteQuality, Error> {
        if value > LEAST_SITE_QUALITY {
            Ok(SiteQuality { percent: value, region })
        } else {
            Err(Error::InvalidSiteQuality)
        }
    }

    /// The quality in percent.
    pub const fn as_percent(self) -> Decimal {
        self.percent
    }

    /// The region of the site.
    pub const fn region(self) -> Region {
        self.region
    }
}

/// The version of the EEG a plant is governed by, derived from its dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Version {
    /// Commissioned before 01.08.2014: EEG 2000, 2004, 2009 or 2012.
    Before2014,
    /// EEG 2014.
    Eeg2014,
    /// EEG 2017.
    Eeg2017,
    /// EEG 2021.
    Eeg2021,
    /// EEG 2023.
    Eeg2023,
}

impl Version {
    pub(crate) fn law(self) -> Option<Law> {
        match self {
            Version::Before2014 => None,
            Version::Eeg2014 => Some(Law::Eeg2014),
            Version::Eeg2017 => Some(Law::Eeg2017),
            Version::Eeg2021 => Some(Law::Eeg2021),
            Version::Eeg2023 => Some(Law::Eeg2023),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.law() {
            Some(law) => law.fmt(f),
            None => f.write_str("EEG before 2014"),
        }
    }
}

/// A plant: technology, installed capacity, commissioning date, and the facts rules ask for.
///
/// Built from what every plant has; facts that only some rules need are added with `with_*`,
/// and [`Plant::missing_facts`] lists the ones its rules will ask for. Nothing has a default:
/// a rule that needs an unstated fact fails with [`Error::MissingFact`].
///
/// ```
/// use eeg::{Date, Kilowatt, Plant, SmartMeter, Solar};
/// use rust_decimal_macros::dec;
///
/// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?)
///     .with_smart_meter(SmartMeter::None);
/// assert_eq!(plant.missing_facts().count(), 0);
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Anlage")]
pub struct Plant {
    pub(crate) technology: Technology,
    pub(crate) capacity: Kilowatt,
    pub(crate) commissioned: Date,
    pub(crate) tender: Option<Tender>,
    pub(crate) value: Option<Price>,
    pub(crate) smart_meter: Option<SmartMeter>,
    pub(crate) site_quality: Option<SiteQuality>,
    pub(crate) threshold: Option<Kilowatt>,
    pub(crate) opt_in: Option<Date>,
    pub(crate) pilot_wind: bool,
    pub(crate) demonstration: bool,
}

impl Plant {
    /// A plant of any technology.
    pub fn new(technology: Technology, capacity: Kilowatt, commissioned: Date) -> Plant {
        Plant {
            technology,
            capacity,
            commissioned,
            tender: None,
            value: None,
            smart_meter: None,
            site_quality: None,
            threshold: None,
            opt_in: None,
            pilot_wind: false,
            demonstration: false,
        }
    }

    /// A solar plant.
    pub fn solar(kind: Solar, capacity: Kilowatt, commissioned: Date) -> Plant {
        Plant::new(Technology::Solar(kind), capacity, commissioned)
    }

    /// It won a tender: the bid date joins commissioning in choosing the law, and the award, once
    /// stated, chooses the market value and replaces any table. For onshore wind the award is
    /// corrected by the site ([`Plant::with_site_quality`]).
    #[must_use]
    pub fn with_tender(mut self, tender: Tender) -> Plant {
        self.tender = Some(tender);
        self
    }

    /// The anzulegender Wert, where the crate does not compute it: solar above the size limit of
    /// its law or commissioned before 2014-08-01, and every non-solar technology (whose statutory
    /// values blend by the annual Bemessungsleistung, known only at settlement). A stated value is final: it
    /// replaces the table, and the award with its site correction.
    #[must_use]
    pub fn with_value(mut self, value: Price) -> Plant {
        self.value = Some(value);
        self
    }

    /// Whether and when a smart meter was installed. Asked for plants under the current § 51
    /// with 2 – 100 kW, which are exempt until the end of the year one is installed.
    #[must_use]
    pub fn with_smart_meter(mut self, smart_meter: SmartMeter) -> Plant {
        self.smart_meter = Some(smart_meter);
        self
    }

    /// The site quality of a tendered onshore wind plant, which corrects its award (§ 36h).
    ///
    /// Pass the quality of the period asked about: the grid operator re-sets it from the actual
    /// yield from the sixth, eleventh and sixteenth year on (§ 36h Abs. 2).
    #[must_use]
    pub fn with_site_quality(mut self, quality: SiteQuality) -> Plant {
        self.site_quality = Some(quality);
        self
    }

    /// The capacity that counts when § 24 Abs. 1 groups this plant with earlier ones: the sum
    /// of this plant and the same kind of plants on the same site (building, plot or premises)
    /// commissioned within twelve consecutive months. Without it, the plant's own capacity —
    /// which is the law's default too.
    ///
    /// It decides the size exemptions of § 51, the 100 kW limit between feed-in tariff and
    /// Ausfallvergütung, the size limit of the statutory solar value, and the bands of that value:
    /// this plant takes the slice above the earlier plants. Ground-mounted plants are not grouped
    /// with building plants, nor building plants behind different grid connection points.
    #[must_use]
    #[doc(alias = "Anlagenzusammenfassung")]
    pub fn with_threshold_capacity(mut self, capacity: Kilowatt) -> Plant {
        self.threshold = Some(capacity);
        self
    }

    /// The operator declared the current §§ 51, 51a applicable (§ 100 Abs. 47) on this date.
    /// The declaration awaits EU state-aid approval: the value and the negative-price rule then
    /// fail with [`Error::AwaitsStateAid`] rather than ignore it.
    #[must_use]
    pub fn with_opt_in(mut self, declared: Date) -> Plant {
        self.opt_in = Some(declared);
        self
    }

    /// A pilot wind turbine, exempt from § 51 from EEG 2017 until 24.02.2025: on land one
    /// registered under § 3 Nr. 37 lit. b EEG (built mainly for research and development), at sea
    /// one under § 3 Nr. 6 WindSeeG (Nr. 7 since 23.12.2025). Read only for wind. Not for a
    /// type-test pilot under lit. a, which was exempt only until 24.07.2017.
    #[must_use]
    pub fn with_pilot_wind(mut self) -> Plant {
        self.pilot_wind = true;
        self
    }

    /// A demonstration project (Demonstrationsprojekt): exempt from § 24 EEG 2014 for negative
    /// prices in 2016.
    #[must_use]
    pub fn with_demonstration(mut self) -> Plant {
        self.demonstration = true;
        self
    }

    /// The technology.
    pub fn technology(&self) -> Technology {
        self.technology
    }

    /// The installed capacity.
    pub fn capacity(&self) -> Kilowatt {
        self.capacity
    }

    /// The commissioning date (Inbetriebnahme).
    #[doc(alias = "Inbetriebnahme")]
    pub fn commissioned(&self) -> Date {
        self.commissioned
    }

    /// The tender, if it won one.
    pub fn tender(&self) -> Option<Tender> {
        self.tender
    }

    /// The capacity that counts for size thresholds.
    pub(crate) fn threshold_kw(&self) -> Decimal {
        // The group includes the plant itself, so it is never smaller.
        self.threshold.map_or(self.capacity, |t| t.max(self.capacity)).get()
    }

    /// The date the transition provisions test: commissioning, or the bid date if earlier.
    /// They read "commissioned before X **or** value set with a Gebotstermin before X", so the
    /// earlier of the two decides (§ 100 Abs. 1 EEG 2021 and EEG 2023, § 100 Abs. 46 EEG 2023).
    pub(crate) fn key_date(&self) -> Date {
        match self.tender {
            Some(t) if t.bid_date < self.commissioned => t.bid_date,
            _ => self.commissioned,
        }
    }

    /// The version of the EEG that governs the plant.
    ///
    /// Fails with [`Error::NoData`] for commissioning (and bid) from 2027-01-01: no law for it
    /// is promulgated.
    pub fn version(&self) -> Result<Version, Error> {
        let key = self.key_date();
        Ok(if key < EEG2014_FROM {
            Version::Before2014
        } else if key < EEG2017_FROM {
            Version::Eeg2014
        } else if key < EEG2021_FROM {
            Version::Eeg2017
        } else if key < EEG2023_FROM {
            Version::Eeg2021
        } else if key < NO_LAW_FROM {
            Version::Eeg2023
        } else {
            return Err(Error::NoData { subject: Subject::Law, date: key });
        })
    }

    /// The facts this plant's rules will ask for and that are not stated yet, so a form can
    /// ask for all of them at once.
    pub fn missing_facts(&self) -> impl Iterator<Item = Fact> {
        let missing = |r: Result<(), Error>| match r {
            Err(Error::MissingFact { fact, .. }) => Some(fact),
            _ => None,
        };
        let rule = missing(self.negative_price_rule().map(|_| ()));
        let value = missing(self.applicable_value().map(|_| ()));
        rule.into_iter().chain(value)
    }
}
