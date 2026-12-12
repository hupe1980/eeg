//! What German law pays a renewable plant: the rules of the Erneuerbare-Energien-Gesetz (EEG),
//! by version, each answer cited by paragraph.
//!
//! - **Negative prices** — § 51 in every version in force (none before 2016, six hours, four
//!   hours, the 2023 rule whose threshold moves with the calendar year, every quarter hour
//!   from 25.02.2025) and § 51b for tendered biogas: [`Plant::regime`],
//!   [`Plant::negative_price_rule`], [`Regime::rule`] for stated facts, [`Rule::apply`].
//! - **Values** — the solar anzulegender Wert for commissioning since 08/2014 with degression,
//!   size bands and grouping, onshore wind awards corrected by the site (§ 36h), the feed-in
//!   tariff, the Ausfallvergütung and the Mieterstromzuschlag: [`Plant::applicable_value`],
//!   [`Plant::feed_in_tariff`], [`Plant::fallback_tariff`], [`Plant::tenant_supplement`].
//! - **End of support** — the regular end (§ 25) and the § 51a extension:
//!   [`Plant::support_end`], [`Plant::extension`].
//! - **Market premium** — which market value applies and the premium on it:
//!   [`Plant::market_value_basis`], [`Plant::market_premium`].
//!
//! ```
//! use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, Solar, Status};
//! use rust_decimal_macros::dec;
//!
//! // A 750 kW rooftop plant commissioned 01.06.2023: § 51 as of 24.02.2025, two hours in 2026.
//! let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(750))?, Date::ymd(2023, 6, 1)?);
//! let rule = plant.negative_price_rule()?;
//!
//! // Three hours of quarter-hour prices; the middle two hours are negative on average.
//! let start = QuarterHour::start_of(Date::ymd(2026, 5, 10)?) + 48; // 12:00 Berlin
//! let eur = [5, 3, 1, 0, -2, -4, -1, 1, -3, -5, -6, -2, 2, 4, 6, 8];
//! let prices: Vec<_> = (0..16).map(|i| (start + i, Price::eur_per_mwh(eur[i as usize].into()))).collect();
//!
//! let view = rule.apply(&prices)?;
//! assert_eq!(view.status(start), Some(Status::Paid));            // 12:00 – 13:00: mean +2.25
//! assert_eq!(view.status(start + 7), Some(Status::Zeroed));   // 13:45 — the whole hour, though +1
//! assert_eq!(view.zeroed_quarter_hours(), 8);
//! println!("{}", rule.basis_on(start.berlin_date())?);
//! // § 51 Abs. 1 EEG 2023 (F. 24.02.2025) · § 100 Abs. 46 EEG 2023 · § 100 Abs. 45 EEG 2023
//! # Ok::<(), eeg::Error>(())
//! ```
//!
//! # Principles
//!
//! - **Exact.** Prices are decimals with a unit; rounding happens only where the statute
//!   rounds. No floating point anywhere.
//! - **Explicit.** Nothing has a default. A rule that needs an unstated fact fails naming it
//!   ([`Error::MissingFact`]); [`Plant::missing_facts`] lists them up front.
//! - **Cited.** Every answer is a [`Cited`] value with the provisions it rests on.
//! - **Data, not guesses.** Commissioning from 2027-01-01 has no promulgated law and is refused
//!   ([`Error::NoData`]); provisions awaiting EU state-aid approval are refused
//!   ([`Error::AwaitsStateAid`]).
//! - **Small.** `no_std`, no allocation, no I/O, one dependency (`rust_decimal`).
//!
//! # Not legal advice
//!
//! The statute, the Bundesnetzagentur and the Clearingstelle EEG|KWKG decide. Where they
//! disagree, the item's documentation names the reading the crate follows.
//!
//! # Features
//!
//! - `serde` — `Serialize` for answers; `Deserialize` for [`Date`], [`QuarterHour`] and
//!   [`Price`] (as `{"ct_per_kwh": "…"}`, the number a string or an integer, never a float),
//!   validated.
//! - `time`, `jiff` — conversions for [`Date`] and [`QuarterHour`].
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod data;
mod error;
mod exact;
mod interop;
mod negative_prices;
mod plant;
mod provision;
mod support;
mod time;
mod unit;
mod value;

pub use error::{Error, Fact, Subject};
pub use negative_prices::{Classification, Exemptions, Granularity, Regime, Rule, Run, Status};
pub use plant::{Award, Fuel, Plant, Region, SiteQuality, SmartMeter, Solar, Technology, Tender, Version};
pub use provision::{Basis, Cited, Law, Provision};
pub use support::Extension;
pub use time::{Date, QuarterHour};
pub use unit::{Kilowatt, Price};
pub use value::{MarketValueBasis, Period, Series};

/// `rust_decimal`, re-exported: prices and capacities are built from its `Decimal`.
pub use rust_decimal;

/// The README's quick start, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
