//! One error type for every fallible call.

use core::fmt;

use crate::{Date, Provision, QuarterHour};

/// Why the crate gives no answer. Every variant names what to fix: the fact to ask for, the
/// period without data, or the position in the series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// No law or no table this release holds covers the date.
    NoData {
        /// What has no data.
        subject: Subject,
        /// The date asked about.
        date: Date,
    },
    /// The rule needs a fact about the plant that was not stated.
    MissingFact {
        /// The fact to ask for.
        fact: Fact,
        /// The provision that needs it.
        basis: Provision,
    },
    /// The provision applies only once the EU approves it under state-aid law, and that
    /// approval is not recorded.
    AwaitsStateAid {
        /// The provision held back.
        basis: Provision,
    },
    /// The law grants this plant no such payment.
    NotEntitled {
        /// The provision that limits it.
        basis: Provision,
    },
    /// A date that does not exist, or outside 1900 – 2200.
    InvalidDate {
        /// Year as given.
        year: i32,
        /// Month as given.
        month: u8,
        /// Day as given.
        day: u8,
    },
    /// Text that is not a date written `YYYY-MM-DD`.
    InvalidDateText,
    /// A site quality of 2 % or less: percent is asked for, and 0.75 is a ratio.
    InvalidSiteQuality,
    /// A capacity of zero or less.
    InvalidCapacity,
    /// An instant that is not a quarter-hour boundary in 1900 – 2200.
    InvalidTime {
        /// Seconds since the Unix epoch, as given.
        seconds: i64,
    },
    /// A price series entry earlier than the one before it.
    Unsorted {
        /// Index of the entry.
        index: usize,
    },
    /// Two price series entries for the same quarter hour.
    Duplicate {
        /// The quarter hour.
        at: QuarterHour,
    },
    /// Prices missing after an entry: split the series there.
    Gap {
        /// The last entry before the gap.
        after: QuarterHour,
    },
    /// The resolution changes other than at delivery 2025-10-01 00:00 Berlin.
    Resolution {
        /// The first entry at the new resolution.
        at: QuarterHour,
    },
    /// An hourly entry that does not start on a full hour.
    Misaligned {
        /// Index of the entry.
        index: usize,
    },
    /// A sum or difference beyond the range of a decimal.
    Overflow,
}

/// What the crate holds no data for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Subject {
    /// The law that governs a plant: nothing is promulgated for commissioning from 2027-01-01.
    Law,
    /// Statutory solar values for commissioning before 2014-08-01.
    SolarValue,
    /// The Mieterstromzuschlag for commissioning before 2021-01-01.
    TenantSupplement,
    /// The feed-in tariff before EEG 2014, under EEG 2014 for anything but the statutory solar
    /// value, and the Ausfallvergütung before EEG 2017.
    Tariff,
    /// The end of support of plants commissioned before 2014-08-01, and of tendered plants
    /// other than solar and onshore wind from EEG 2017 on.
    SupportPeriod,
    /// The § 36h correction of onshore wind awards under a law before EEG 2017.
    WindCorrection,
}

/// A fact about a plant that a rule may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fact {
    /// Whether and when a smart meter (intelligentes Messsystem) was installed:
    /// [`Plant::with_smart_meter`](crate::Plant::with_smart_meter), [`Exemptions`](crate::Exemptions).
    SmartMeter,
    /// The anzulegender Wert, where the crate does not compute it (tendered plants, solar above
    /// the size limit, every non-solar technology): [`Plant::with_value`](crate::Plant::with_value).
    ApplicableValue,
    /// The site quality (Gütefaktor) of a tendered onshore wind plant:
    /// [`Plant::with_site_quality`](crate::Plant::with_site_quality).
    SiteQuality,
    /// The award (Zuschlag) of a tendered plant, its date and value:
    /// [`Tender::awarded`](crate::Tender::awarded).
    Award,
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Subject::Law => {
                "the law for plants commissioned from 2027-01-01 (EEG 2023 support ends 2026-12-31; its successor is not promulgated)"
            }
            Subject::SolarValue => "statutory solar values before 2014-08-01",
            Subject::TenantSupplement => "tenant supplements (Mieterstromzuschlag) before 2021-01-01",
            Subject::Tariff => {
                "tariffs under EEG 2014 and earlier, except the feed-in tariff of the statutory solar value since 2014-08-01"
            }
            Subject::SupportPeriod => {
                "the end of support before EEG 2014, or of tendered plants other than solar and onshore wind from EEG 2017"
            }
            Subject::WindCorrection => "the correction factor of onshore wind awards before EEG 2017",
        })
    }
}

impl fmt::Display for Fact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Fact::SmartMeter => "whether and when a smart meter was installed",
            Fact::ApplicableValue => "the anzulegender Wert",
            Fact::SiteQuality => "the site quality (Gütefaktor)",
            Fact::Award => "the award (Zuschlag): its date and value",
        })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoData { subject, date } => write!(f, "no data for {date}: {subject}"),
            Error::MissingFact { fact, basis } => write!(f, "{basis} needs a fact not stated: {fact}"),
            Error::AwaitsStateAid { basis } => {
                write!(f, "{basis} awaits EU state-aid approval and does not apply yet")
            }
            Error::NotEntitled { basis } => write!(f, "not entitled under {basis}"),
            Error::InvalidDate { year, month, day } => {
                write!(f, "not a date in 1900 – 2200: {year:04}-{month:02}-{day:02}")
            }
            Error::InvalidDateText => f.write_str("not a date written YYYY-MM-DD"),
            Error::InvalidSiteQuality => f.write_str(
                "site quality must be above 2 %: give percent of the reference yield, 75 not 0.75",
            ),
            Error::InvalidCapacity => f.write_str("capacity must be greater than zero"),
            Error::InvalidTime { seconds } => {
                write!(f, "not a quarter-hour boundary in 1900 – 2200: {seconds} s since the epoch")
            }
            Error::Unsorted { index } => write!(f, "price series not in order at index {index}"),
            Error::Duplicate { at } => write!(f, "price series has {at} twice"),
            Error::Gap { after } => write!(f, "price series has a gap after {after}"),
            Error::Resolution { at } => write!(
                f,
                "price series changes resolution at {at}; it may change only at 2025-10-01 00:00 Berlin"
            ),
            Error::Misaligned { index } => {
                write!(f, "hourly price at index {index} does not start on a full hour")
            }
            Error::Overflow => f.write_str("decimal overflow"),
        }
    }
}

impl core::error::Error for Error {}
