//! Calculate renewable energy support and grid export limits under Germany’s
//! Erneuerbare-Energien-Gesetz (EEG). Start with a [`Plant`] and a delivery date.
//!
//! [English guide](https://hupe1980.github.io/eeg/docs/) · [Deutsch](https://hupe1980.github.io/eeg/de/docs/)
//!
//! EEG 2027 ([BGBl. 2026 I Nr. 426](https://www.recht.bund.de/bgbl/1/2026/426/VO.html), § 8 from
//! [Nr. 425](https://www.recht.bund.de/bgbl/1/2026/425/VO.html)) applies from 2027-01-01. Its
//! payments may be applied only after EU approval: until then [`Cited::held`] and
//! [`Rule::held_on`] name § 104 Abs. 1. Connection limits and feed-in caps need no approval.
//! An absent hold alone does not establish entitlement.
//!
//! | Task | Start with |
//! |---|---|
//! | Identify negative-price periods (§§ 51, 51b) | [`Plant::negative_price_rule`], [`Rule::apply`] |
//! | Check an invoice from stated facts | [`Regime::rule`] |
//! | Calculate solar and wind values | [`Plant::applicable_value`], [`Plant::wind_reference`] |
//! | Calculate a tariff or supplement | [`Plant::feed_in_tariff`], [`Plant::fallback_tariff`], [`Plant::tenant_supplement`] |
//! | Calculate a market premium | [`Plant::market_value_basis`], [`Plant::market_premium`] |
//! | Check post-support payments | [`AnnualDeduction::on`], [`Plant::post_support_tariff`] |
//! | Find the last day of support | [`Plant::support_end`], [`Plant::extension`] |
//! | Check export limits and remote control | [`Plant::feed_in_cap`] |
//! | Size a grid connection (§ 8 EEG 2027) | [`Plant::connection_limit`] |
//! | Opt an older plant into §§ 51, 51a EEG 2027 | [`Plant::with_opt_in`] |
//! | Calculate EEG 2027 payments | [`Plant::pass_through`], [`Plant::refinancing_contribution`] |
//!
//! # Example
//!
//! A positive quarter hour can still be part of a negative hour under § 51.
//!
//! The example uses `cargo add eeg@0.7 rust_decimal rust_decimal_macros`.
//!
//! ```
//! use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, Solar, Status};
//! use rust_decimal_macros::dec;
//!
//! // A 750 kW rooftop plant commissioned 01.06.2023: § 51 as of 24.02.2025, two hours in 2026.
//! let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(750))?, Date::ymd(2023, 6, 1)?);
//! let rule = plant.negative_price_rule()?;
//!
//! // Four hours of quarter-hour prices; the middle two hours are negative on average.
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
//! - **Cited.** Payment amounts carry their provisions in [`Cited`]. For negative prices use [`Rule::basis_on`].
//! - **Data, not guesses.** A period without law or table is refused ([`Error::NoData`]). A
//!   provision that is law but awaits EU state-aid approval is computed and held
//!   ([`Cited::held`]).
//! - **Small.** `no_std`, no allocation, no I/O, one dependency (`rust_decimal`).
//!
//! # Not legal advice
//!
//! For disputed interpretations, see the [coverage notes](https://hupe1980.github.io/eeg/docs/coverage/).
//!
//! # Features
//!
//! - `serde` — `Serialize` for answers; `Deserialize` for [`Date`], [`QuarterHour`] and
//!   [`Price`] (as `{"ct_per_kwh": "…"}`, the number a string or an integer, never a float),
//!   validated.
//! - `time`, `jiff` — [`Date`] and [`QuarterHour`] to and from their dates and timestamps: `into()`
//!   out, `try_into()` in.
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod connection;
mod data;
mod error;
mod exact;
mod feed_in;
mod interop;
mod negative_prices;
mod plant;
mod provision;
mod support;
mod time;
mod unit;
mod value;
mod wind;

pub use connection::{ConnectionLimit, GridArea};
pub use error::{Error, Fact, Subject};
pub use feed_in::{CapGroup, ControlTest, FeedInCap, LegacyControl};
pub use negative_prices::{Classification, Exemptions, Granularity, Regime, Rule, Run, Status};
pub use plant::{
    Award, Fuel, Plant, Region, SiteQuality, SmartMeter, Solar, StatutoryWind, SweptArea, Technology, Tender,
    Version, WindPermit,
};
pub use provision::{Basis, Cited, Law, Provision};
pub use support::Extension;
pub use time::{Date, QuarterHour};
pub use unit::{Kilowatt, Price};
pub use value::{AnnualDeduction, MarketValueBasis, Period, RefinancingContribution, Series};
pub use wind::WindReference;

/// `rust_decimal`, re-exported: prices and capacities are built from its `Decimal`.
pub use rust_decimal;

/// The README's quick start, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// The site's examples (`site/snippets`), compiled and run as doctests; the site shows them
/// without their hidden `# ` lines.
#[cfg(doctest)]
mod site_snippets {
    macro_rules! snippets {
        ($($name:ident = $file:literal),* $(,)?) => {
            $(
                #[doc = concat!("```\n", include_str!(concat!("../site/snippets/", $file)), "```")]
                struct $name;
            )*
        };
    }
    snippets! {
        AeFacts = "ae-facts.rs", AeValue = "ae-value.rs", CapsLegacy = "caps-legacy.rs", Caps2023 = "caps-2023.rs",
        Caps2027 = "caps-2027.rs", ConnectionLimit = "connection-limit.rs", Eeg2027OptIn = "eeg2027-opt-in.rs", Eeg2027PostSupport = "eeg2027-post-support.rs",
        Eeg2027Roof = "eeg2027-roof.rs", GsMonth = "gs-month.rs", GsPlant = "gs-plant.rs",
        GsPremium = "gs-premium.rs", GsQuarterHour = "gs-quarter-hour.rs", GsValues = "gs-values.rs",
        GsWind = "gs-wind.rs", HomeRule = "home-rule.rs", HomeValue = "home-value.rs",
        NpExemptions = "np-exemptions.rs", NpSupport = "np-support.rs", NpWithout = "np-without.rs",
        ValuesWind = "values-wind.rs", StatutoryTurbine = "statutory-wind.rs",
    }
}
