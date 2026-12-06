# Changelog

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
