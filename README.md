# eeg

[![crates.io](https://img.shields.io/crates/v/eeg.svg)](https://crates.io/crates/eeg)
[![docs.rs](https://img.shields.io/docsrs/eeg)](https://docs.rs/eeg)
[![CI](https://github.com/hupe1980/eeg/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/eeg/actions/workflows/ci.yml)

Calculate German feed-in tariffs, market premiums, negative-price periods and export limits
under the Renewable Energy Sources Act (EEG). Each payment result cites its legal basis.

[English guide](https://hupe1980.github.io/eeg/docs/) ·
[Deutsche Dokumentation](https://hupe1980.github.io/eeg/de/docs/) ·
[Coverage](https://hupe1980.github.io/eeg/docs/coverage/)

> **EEG 2027** ([BGBl. 2026 I Nr. 426](https://www.recht.bund.de/bgbl/1/2026/426/VO.html)) applies from 1 January 2027.
> Its payments may be applied only after EU approval (§ 104). Until then `Cited::held()` marks
> them. Export and connection limits need no approval.

## Quick start

Add eeg and the decimal crates used by the example to your Rust project.

```sh
cargo add eeg@0.7 rust_decimal rust_decimal_macros
```

```rust
use eeg::{Date, Kilowatt, Plant, Price, Solar};
use rust_decimal_macros::dec;

fn main() -> Result<(), eeg::Error> {
    let roof = Plant::solar(
        Solar::Building { full_feed_in: false },
        Kilowatt::new(dec!(9.8))?,
        Date::ymd(2026, 8, 15)?,
    );
    let delivery = Date::ymd(2026, 9, 1)?;
    let tariff = roof.feed_in_tariff(delivery)?;
    assert_eq!(*tariff.value(), Price::ct_per_kwh(dec!(7.70)));
    assert!(tariff.held().is_none());
    println!("{tariff}"); // Amount and statutory basis
    Ok(())
}
```

The [solar table](https://hupe1980.github.io/eeg/docs/solar-rates/) gives this roof
an applicable value of 8.10 ct/kWh. The § 53 deduction of 0.40 ct/kWh leaves 7.70 ct/kWh.

## Examples

From the repository, try `cargo run --example rate -- --kw 9.8 --since 2026-08-15`.

| Example | Calculation |
|---|---|
| [`rate`](examples/rate.rs) | Rooftop solar value and tariff |
| [`premium`](examples/premium.rs) | Market value period and premium |
| [`tomorrow`](examples/tomorrow.rs) | Negative-price intervals for one day |
| [`settle_month`](examples/settle_month.rs) | Affected energy and days across month boundaries |
| [`support_end`](examples/support_end.rs) | Wind award, site correction and last day of support |
| [`feed_in_cap`](examples/feed_in_cap.rs) | Export limits for 2018, 2025 and 2027 roofs |
| [`eeg_2027`](examples/eeg_2027.rs) | EEG 2027 payments, post-support claims and the § 102 opt-in |

## Status

The API can change before 1.0. [Coverage and verification](https://hupe1980.github.io/eeg/docs/coverage/)
lists what is computed, how each rule is checked, how disputed cases are read and what is refused.

| Edition | Use |
|---|---|
| Up to EEG 2023 | Law in force. Solar rates and § 51 periods are compared with official publications |
| EEG 2027 | Law from 1 January 2027. Payments are computed and held until EU approval: check `Cited::held()` |

## Integration

- **Runtime.** Rust 1.85+, `no_std`, no allocation, clock or I/O. The only required direct
  dependency is `rust_decimal`. Optional features: `serde`, and `time` or `jiff`
  to convert dates and quarter hours both ways.
- **Inputs.** Supply prices with their unit and dates in the Berlin market calendar.
  The plant's dates select the edition. `missing_facts()` helps collect additional inputs.
- **Negative prices.** Apply [§ 51 or § 51b](https://hupe1980.github.io/eeg/docs/negative-prices/)
  to the complete series, then select the billing window. Resolve `Undetermined` intervals first.
- **Export limits.** [§ 9](https://hupe1980.github.io/eeg/docs/feed-in-caps/) covers grid-feeding
  solar since 2012 and other supported cohorts for days from 25 February 2025. For older
  solar, `LegacyControl` states the actual 70% limit, remote control or effective removal.
- **Grid connection.** `connection_limit` gives the feed-in a new ground-mounted solar plant or
  turbine may be connected for under [§ 8 EEG 2027](https://hupe1980.github.io/eeg/docs/feed-in-caps/#connection-limits-ss-8-eeg-2027)
  ([BGBl. 2026 I Nr. 425](https://www.recht.bund.de/bgbl/1/2026/425/VO.html)).
- **Wind and post-support payments.** See [statutory wind values](https://hupe1980.github.io/eeg/docs/values/#statutory-onshore-wind)
  and [annual deductions](https://hupe1980.github.io/eeg/docs/eeg-2027/#post-support-plants).

## Verification

Run `just ci` with Python 3.11+ and Zola 0.23.6. `just site` serves the documentation with live reload.
The [data comparison](https://hupe1980.github.io/eeg/docs/scoreboard/) reports missing
prices and unresolved periods separately. This software provides no legal advice.

## Licence

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Test fixtures include
day-ahead prices from Bundesnetzagentur | SMARD.de under CC BY 4.0 (see `tests/data/NOTICE`); they
are not part of the published crate.
