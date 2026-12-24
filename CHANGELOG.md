# Changelog

## 0.7.1 (2026-12-24)

### Added

- `Date` converts into `time::Date` and `jiff::civil::Date` with `into()` (features `time`, `jiff`).

## 0.7.0 (2026-12-24)

EEG 2027 follows the promulgated text: BGBl. 2026 I Nr. 426, and Nr. 425 for § 8. The figures of
0.6.0 are unchanged. Its payments stay held until EU approval (§ 104).

### Breaking changes

- `Plant::with_opt_in(effective)` takes the day the § 102 declaration takes effect.
- `Plant::with_zero_feed_in(declared, withdrawn)` takes the day the declaration was withdrawn.
- `Plant::fallback_tariff(day)` takes the delivery day.
- `Rule::held_on(day)` replaces `Rule::held()`.
- `Error::AwaitsStateAid` is gone: every provision awaiting approval is computed and held.

### Added

- The § 102 EEG 2027 opt-in of older plants: 0.6 ct/kWh more, every negative quarter hour zeroed
  and support extended under § 51a, from the day it takes effect.
- `Rule::regime_on(day)`: the version of § 51 that decides on a day.

### Fixed

- A zero-feed-in plant returns to its ordinary § 9 duties once the declaration is withdrawn.

## 0.6.0 (2026-12-21)

### Breaking changes

- `Region` has the variants `North` and `CentreNorth`. Under laws before EEG 2027 they equal `Other`.
- New variants to match: `Error::InvalidSweptArea`, `Fact::SweptArea` and `Fact::WindPermit`.
- Tendered turbines awarded from July 2024 and commissioned more than 30 months later get up to
  36 months before support starts (§ 100 Abs. 8 EEG 2027, preview).

### Added

- `Plant::connection_limit(area)`: the feed-in a new plant may be connected for under § 8
  EEG 2027, with `GridArea`, `ConnectionLimit`, `SweptArea` and `WindPermit`.
- EEG 2027 preview: site correction by region (§ 36h), 36 months to the start of support (§ 36i)
  and the tenant supplement (§ 48a), all refused before.
- `Rule::held` names the approval a negative-price rule waits for.
- `Kilowatt` serializes as `{"kw": "700"}`.

### Fixed

- `market_value_basis` marks its answer as held under EEG 2027, like the premium computed on it.

## 0.5.1 (2026-12-13)

- Add the direct `rust_decimal` dependency required by `dec!` to the quick start.

## 0.5.0 (2026-12-13)

### Breaking changes

- Pass the delivery date to `applicable_value(day)`, `feed_in_tariff(day)` and
  `market_premium(day, market_value)`.
- Use `plant.version()` directly. It now returns `Version`.
- Set `Exemptions::direct_marketing` when constructing exemptions. Use `None` if unknown.
- For eligible statutory wind turbines, supply the turbine type and site quality or a final
  value with `with_value`.

### Added

- `feed_in_cap(day)` returns both the export limit and the remote-control duty. It covers
  grid-feeding solar since 2012 and newer cohorts from 25 February 2025. Use `LegacyControl`
  for earlier arrangements, `CapGroup` for combined capacity and `ControlTest` for test dates.
- `wind_reference()` derives the § 46 reference for eligible conventional turbines above
  50 kW commissioned in 2025 or 2026.
- `post_support_tariff` applies published deductions for 2023–27. `AnnualDeduction::on`
  returns the source. `pass_through` accepts a caller-supplied deduction.
- `Solar::Garden` and earlier support periods back to EEG 2000.
- EEG 2027 preview covering solar values, tariffs, premiums, refinancing contributions,
  pass-through, negative prices and export limits. The preview models BT-Drs. 21/9691.
- English and German guides with shared examples, rate tables and a § 51 price chart.

### Fixed

- Preserve exact rounding ties for wind awards and reject lossy pass-through calculations.
- Apply the correct § 48 citation to ground-mounted solar and the correct edition to gardens.
- Report each missing fact once, including facts revealed by earlier answers.
- Recheck price-only corrections, preserve both occurrences of the repeated autumn hour
  and report gaps separately from mismatches.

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
