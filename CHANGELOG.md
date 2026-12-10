# Changelog

## 0.2.0 (unreleased)

Corrects three answers 0.1 gave wrongly and adds the end of support, onshore wind and the
Mieterstromzuschlag.

**Corrected**

- **§ 51a counts 20 calendar years, not 21:** the commissioning year and the 19 after it.
- **A tendered onshore wind plant's value is its award times the § 36h correction factor**, not
  the award. It needs `Plant::with_site_quality(SiteQuality::percent(…, Region::…))`; without it
  `applicable_value` fails with `Error::MissingFact` and `missing_facts` lists
  `Fact::SiteQuality`.
- **The Ausfallvergütung is for plants above 100 kW:** `fallback_tariff` returns
  `Error::NotEntitled` up to 100 kW, and cites § 21 Abs. 1 Nr. 3 for EEG 2023.

**Added**

- `Plant::support_end`: the last day of regular support (§ 25, § 36i), for `Extension::end_after`.
- `Plant::tenant_supplement`: the Mieterstromzuschlag (§ 48a). Reproduces every
  Bundesnetzagentur value 01/2023 – 12/2026.
- `Regime::rule_without_exemptions`: the rule of a regime alone, for callers that choose the
  regime and apply the plant exemptions themselves.
- `Rule::exemption_on`: the provision that exempts the plant on a day.
- `FromStr` for `Date` (`YYYY-MM-DD`); `Serialize` for `Regime`, `Granularity`, `Run`, `Version`
  and `Law`.
- A scoreboard of `eeg` against the TSOs' tables on the site, and `just refresh` to renew it.

**Changed**

- A value stated with `with_value` now wins over an award: it is the final value.
- `feed_in_tariff` and `fallback_tariff` check the entitlement before they ask for a value.
- The `jiff` feature uses jiff 1.

## 0.1.0 (2026-12-06)

The first rules.

- **§ 51 negative prices** in every version in force, § 51b for tendered biogas:
  `Plant::negative_price_rule` → `Rule` (`regime`, `basis_on`, `granularity_on`, `zeroes`,
  `apply`) → `Classification` (`status`, `iter`, `runs`, `within`, `within_day`,
  `within_month`, `within_year`, counts, `affected_days`, `sum_over`). Reproduces the TSOs'
  per-slot tables 01/2025 – 10/2026 with zero mismatches.
- **§ 51a extension:** `Plant::extension` → `Extension` (`Days`, `FullLoadQuarterHours`,
  `end_after`).
- **Values:** `applicable_value` (EEG 2023 solar up to 1 MW with § 49 degression, § 23c
  blending and § 24 Abs. 1 grouping; tendered and stated values), `feed_in_tariff`,
  `fallback_tariff`, `market_value_basis`, `market_premium`. Reproduces every Bundesnetzagentur
  solar value 01/2023 – 12/2026.
- `Plant` with `with_*` facts and `missing_facts`, `Price`, `Kilowatt`, `Date`, `QuarterHour`
  (Berlin calendar), `Provision`, `Basis`, `Cited`, one `Error`.
- Features `serde`, `time`, `jiff`. `no_std`, no allocation, Rust 1.85.

## 0.0.1 (2026-12-06)

- The name, reserved.
