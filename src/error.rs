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
    /// A rotor area or diameter of zero or less.
    InvalidSweptArea,
    /// The release claimed under § 100 Abs. 3a EEG 2023 lies outside its size or date limits.
    InvalidRelease {
        /// Asserted effective date.
        date: Date,
    },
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
    /// The required result cannot be represented by a decimal.
    Overflow,
}

/// What the crate holds no data for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Subject {
    /// Statutory solar values for commissioning before 2014-08-01.
    SolarValue,
    /// The Mieterstromzuschlag for commissioning before 2021-01-01.
    TenantSupplement,
    /// The feed-in tariff before EEG 2014, under EEG 2014 for anything but the statutory solar
    /// value, and the Ausfallvergütung before EEG 2017.
    Tariff,
    /// The end of support of tendered plants other than solar and onshore wind, of those bid
    /// under EEG 2014, and of hydropower commissioned before 2014-08-01.
    SupportPeriod,
    /// The § 36h correction of onshore wind awards under a law before EEG 2017.
    WindCorrection,
    /// Statutory onshore wind outside the ordinary § 46 calculation in 2025 and 2026.
    StatutoryWind,
    /// § 51 for bids and statutory plants commissioned after 2029-12-31: it also zeroes quarter
    /// hours by the intraday reference price, which an ordinance under § 88e EEG 2027 defines;
    /// none is issued.
    IntradayReferencePrice,
    /// The pass-through (Weitergabe, § 23b) of post-support plants before 2023, and of those
    /// without a feed-in tariff claim on 2020-12-31, which § 100 Abs. 7 EEG 2023 and § 100 Abs. 5
    /// EEG 2027 do not move.
    PassThrough,
    /// No annual TSO deduction for this delivery year (§ 53).
    AnnualDeduction,
    /// A day or cohort outside the coverage of [`Plant::feed_in_cap`](crate::Plant::feed_in_cap).
    FeedInCap,
}

/// A fact about a plant that a rule may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fact {
    /// Whether and when a smart meter (intelligentes Messsystem) was installed:
    /// [`Plant::with_smart_meter`](crate::Plant::with_smart_meter), [`Exemptions`](crate::Exemptions).
    SmartMeter,
    /// The anzulegender Wert, where the crate does not compute it: [`Plant::with_value`](crate::Plant::with_value).
    ApplicableValue,
    /// Eligibility and turbine type under § 46 EEG 2023:
    /// [`Plant::with_statutory_wind`](crate::Plant::with_statutory_wind).
    StatutoryWind,
    /// The site quality (Gütefaktor) of an onshore wind plant:
    /// [`Plant::with_site_quality`](crate::Plant::with_site_quality).
    SiteQuality,
    /// The rotor's swept area: [`Plant::with_swept_area`](crate::Plant::with_swept_area).
    SweptArea,
    /// Whether and when a turbine got its BImSchG permit:
    /// [`Plant::with_wind_permit`](crate::Plant::with_wind_permit).
    WindPermit,
    /// The award (Zuschlag) of a tendered plant, its date and value:
    /// [`Tender::awarded`](crate::Tender::awarded).
    Award,
    /// Whether and when the control path was first tested successfully:
    /// [`Plant::with_control_test`](crate::Plant::with_control_test).
    ControlTest,
    /// The old solar restriction or its removal. See [`Plant::with_legacy_control`](crate::Plant::with_legacy_control).
    LegacyControl,
    /// Whether the electricity is direct-marketed:
    /// [`Plant::with_direct_marketing`](crate::Plant::with_direct_marketing).
    DirectMarketing,
    /// Whether a plant commissioned before 2021 had a feed-in tariff claim on 2020-12-31:
    /// [`Plant::with_tariff_on_2020_12_31`](crate::Plant::with_tariff_on_2020_12_31).
    TariffAtEndOf2020,
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Subject::SolarValue => "statutory solar values before 2014-08-01",
            Subject::TenantSupplement => "tenant supplements (Mieterstromzuschlag) before 2021-01-01",
            Subject::Tariff => {
                "tariffs under EEG 2014 and earlier, except the feed-in tariff of the statutory solar value since 2014-08-01"
            }
            Subject::SupportPeriod => {
                "the end of support of tendered plants other than solar and onshore wind, of bids under EEG 2014, or of hydropower before 2014-08-01"
            }
            Subject::StatutoryWind => "§ 46 values are available for conventional onshore turbines above 50 kW commissioned in 2025 or 2026",
            Subject::WindCorrection => "the correction factor of onshore wind awards before EEG 2017",
            Subject::IntradayReferencePrice => {
                "§ 51 for bids and plants after 2029-12-31: the intraday reference price awaits its ordinance (§ 88e EEG 2027)"
            }
            Subject::AnnualDeduction => "the published annual deduction for post-support plants",
            Subject::PassThrough => "the pass-through (Weitergabe) of a post-support plant before 2023 or without a tariff claim on 2020-12-31",
            Subject::FeedInCap => "the § 9 feed-in duties for this date or cohort",
        })
    }
}

impl fmt::Display for Fact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Fact::SmartMeter => "whether and when a smart meter was installed",
            Fact::ApplicableValue => "the anzulegender Wert",
            Fact::StatutoryWind => "eligibility for § 46 and whether the turbine is airborne",
            Fact::SiteQuality => "the site quality (Gütefaktor)",
            Fact::SweptArea => "the rotor's swept area",
            Fact::WindPermit => "whether and when the turbine got its BImSchG permit",
            Fact::Award => "the award (Zuschlag): its date and value",
            Fact::LegacyControl => "the solar site's 70 % limit, remote control or effective release date",
            Fact::ControlTest => "whether and when the control path was first tested successfully",
            Fact::DirectMarketing => "whether the electricity is direct-marketed",
            Fact::TariffAtEndOf2020 => "whether the plant had a feed-in tariff claim on 2020-12-31",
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
            Error::InvalidRelease { date } => write!(
                f,
                "invalid release on {date} under § 100 Abs. 3a EEG 2023 (at most 7 kW, 2023-01-01 through 2025-02-25)"
            ),
            Error::InvalidSweptArea => f.write_str("swept area and rotor diameter must be greater than zero"),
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
