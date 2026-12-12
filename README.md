# eeg

[![crates.io](https://img.shields.io/crates/v/eeg.svg)](https://crates.io/crates/eeg)
[![docs.rs](https://img.shields.io/docsrs/eeg)](https://docs.rs/eeg)
[![CI](https://github.com/hupe1980/eeg/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/eeg/actions/workflows/ci.yml)

What German law pays a renewable plant, in Rust — cited by paragraph.

`eeg` encodes the Erneuerbare-Energien-Gesetz (EEG):

- **Negative prices.** § 51 in every version still in force — none before 2016, six hours,
  four hours, the 2023 rule whose threshold moves with the calendar year, every quarter hour
  from 25.02.2025 — plus § 51b for tendered biogas. The version from commissioning and bid
  round; the exemptions from a plant or from the facts an invoice states. Per quarter hour:
  paid, zeroed, or undetermined.
- **Values.** The solar anzulegender Wert for every commissioning date since August 2014, with
  degression, size bands and grouping of neighbouring plants; onshore wind awards corrected by the site
  (§ 36h); the feed-in tariff, the Ausfallvergütung and the Mieterstromzuschlag.
- **Market premium.** Which market value applies, and the premium on it.
- **End of support.** The last day a plant is paid (§ 25, § 36i), and its extension for zeroed
  time (§ 51a).

Every answer carries the provisions it rests on. Every rule reproduces published figures: the
transmission system operators' per-slot negative-price tables since January 2025 (the
[scoreboard](https://hupe1980.github.io/eeg/docs/scoreboard/): zero quarter hours differ) and
the Bundesnetzagentur's solar values, feed-in tariffs and Mieterstromzuschläge since August 2014.

> Not legal advice — the statute, the Bundesnetzagentur and the
> Clearingstelle EEG|KWKG decide.

## Status

The API can change before 1.0. [Coverage and
verification](https://hupe1980.github.io/eeg/docs/coverage/) lists what is computed, what each
rule is checked against, what is left to the caller and what is refused.

## Quick start

```sh
cargo add eeg rust_decimal_macros
```

```rust
use eeg::{Date, Kilowatt, Plant, Price, QuarterHour, Solar, Status};
use rust_decimal_macros::dec;

fn main() -> Result<(), eeg::Error> {
    // A 9.8 kWp rooftop, partial feed-in, commissioned 15.08.2026.
    let rooftop = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
    println!("{}", rooftop.applicable_value()?);
    // 8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023
    println!("{}", rooftop.feed_in_tariff()?.value()); // 7.70 ct/kWh

    // A 750 kWp plant of 2023 is under § 51 as of 24.02.2025: two negative hours in 2026.
    let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(750))?, Date::ymd(2023, 6, 1)?);
    let rule = plant.negative_price_rule()?;
    let noon = QuarterHour::start_of(Date::ymd(2026, 5, 10)?) + 48;
    let eur = [5, 3, 1, 0, -2, -4, -1, 1, -3, -5, -6, -2, 2, 4, 6, 8];
    let prices: Vec<_> = (0..16).map(|i| (noon + i, Price::eur_per_mwh(eur[i as usize].into()))).collect();
    let view = rule.apply(&prices)?;
    assert_eq!(view.status(noon + 7), Some(Status::Zeroed)); // 13:45: the whole hour, though +1 €/MWh
    println!("{} zeroed — {}", view.zeroed_quarter_hours(), rule.basis_on(noon.berlin_date())?);
    Ok(())
}
```

One example per role, run in CI:

| Example | For |
|---|---|
| [`rate`](examples/rate.rs) | installers: `cargo run --example rate -- --kw 9.8 --since 2026-08-15` |
| [`premium`](examples/premium.rs) | direct marketers: market value basis and premium |
| [`tomorrow`](examples/tomorrow.rs) | energy managers: which quarter hours of tomorrow pay nothing |
| [`settle_month`](examples/settle_month.rs) | grid operators: a month with context, kWh in zeroed quarter hours, affected days |
| [`support_end`](examples/support_end.rs) | wind farms: the award at the site, the last day it is paid |

## Principles

- **Exact.** Decimals with a unit, never floats. Rounding only where the statute rounds. An
  hour's quarter-hour mean is compared exactly, in any order: a float mean gets real hours wrong.
- **Explicit.** No input has a default; the law's version is derived, never passed. A rule that
  needs an unstated fact fails naming it; `plant.missing_facts()` lists them for a form.
- **Never a guess.** A run of negative hours at the edge of the prices is `Undetermined`.
  Commissioning from 2027 (no promulgated law) and provisions awaiting EU state-aid approval are
  refused by name.
- **Small.** `no_std`, no allocation, no I/O, one dependency (`rust_decimal`, re-exported).
  Rust 1.85+.

Features: `serde` (answers serialize with their citations; prices carry their unit), `time` and
`jiff` (conversions).

## Documentation

- [Documentation](https://hupe1980.github.io/eeg/): what the EEG pays, each rule with worked
  figures, the readings `eeg` follows where authorities disagree.
- [Solar rates 2014 – 2026](https://hupe1980.github.io/eeg/docs/solar-rates/): every statutory
  value, feed-in tariff and Mieterstromzuschlag, generated by `eeg`.
- [Scoreboard](https://hupe1980.github.io/eeg/docs/scoreboard/): `eeg` against the TSOs' tables,
  by version and month.
- [Glossary](https://hupe1980.github.io/eeg/docs/glossary/): the German terms in English.
- [API reference](https://docs.rs/eeg).

## Licence

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Test fixtures include
day-ahead prices from Bundesnetzagentur | SMARD.de under CC BY 4.0 (see `tests/data/NOTICE`); they
are not part of the published crate.
