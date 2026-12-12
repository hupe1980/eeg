# Changelog

## 0.4.0 (2026-12-12)

**Fixed**

- Under EEG 2021, § 51 Abs. 2 groups plants by § 24 Abs. 1 only from 27.07.2021: before, the
  plant's own capacity decides the 500 kW exemption.

**Added**

- `Plant::regime`: the § 51 version without the exemption facts.
- `Tender::bid`: a won bid round without its award, enough for the version. `Award` holds the
  Zuschlag date and value; `Fact::Award` names it where an answer reads it.
- `Regime::rule` with `Exemptions`: the exemptions from stated facts, without the plant's dates.
- `SmartMeter::InstalledBefore(year)`: installed in some earlier year. Days before it have an
  unknown exemption: `Error::MissingFact`, or `Status::Undetermined` where the price would be
  zeroed.

**Changed (breaking)**

- `Tender` is `{ bid_date, award: Option<Award> }`; build it with `Tender::bid` or
  `Tender::awarded`.
- `Rule::exemption_on`, `basis_on`, `granularity_on` and `zeroes` return `Result`.

## 0.3.0 (2026-12-11)

**Fixed**

- The hour mean is compared exactly in every order of the prices. Values mixing more than
  25 decimal places with large amounts could be paid or zeroed wrongly; market prices were not
  affected.
- `Classification::sum_over` is exact in every order and fails with `Error::Overflow` only if
  the total does.

**Added**

- Solar values and feed-in tariffs for commissioning 08/2014 – 12/2022, with the size limit,
  degression and deduction of each law: `applicable_value`, `feed_in_tariff`, and with them
  `fallback_tariff` (from EEG 2017) and `market_premium`.
- The Mieterstromzuschlag for commissioning in 2021 and 2022.
- `Subject::TenantSupplement`.

**Changed**

- Those plants were `Error::NoData`. It remains for solar before 08/2014 and tenant supplements
  before 2021.
- A plant with full feed-in is refused the Mieterstromzuschlag citing § 21 Abs. 3.

## 0.2.1 (2026-12-10)

- The documentation builds on docs.rs.

## 0.2.0 (2026-12-10)

**Fixed: three wrong answers**

- § 51a counts the commissioning year and the 19 after it, not 20.
- The value of tendered onshore wind is its award times the § 36h correction factor. It needs
  `Plant::with_site_quality`; without it, `Error::MissingFact`.
- `fallback_tariff` is `Error::NotEntitled` up to 100 kW (§ 21 Abs. 1).

**Added**

- `Plant::support_end`: the last day of regular support (§ 25, § 36i).
- `Plant::tenant_supplement`: the Mieterstromzuschlag (§ 48a).
- `Regime::rule_without_exemptions`: the rule of a regime without a plant.
- `Rule::exemption_on`: the provision that exempts the plant on a day.
- `FromStr` for `Date`; `Serialize` for `Regime`, `Granularity`, `Run`, `Version`, `Law`.

**Changed**

- A value stated with `with_value` wins over an award.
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
