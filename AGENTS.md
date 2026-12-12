# AGENTS.md

Guidance for coding agents (and people) working on `eeg`.

## What this is

The rules of the German Renewable Energy Sources Act (EEG) as a `no_std` Rust library: § 51
negative prices in every version, § 51b, solar values since 08/2014, § 36h onshore wind awards, § 53
deductions, § 48a, the market premium, the support period and § 51a. One crate, one dependency (`rust_decimal`).

| Path | What |
|---|---|
| `src/plant.rs` | `Plant`, `Technology`, `Tender`, `Award`, facts, `Version` and the key date |
| `src/negative_prices.rs` | `Regime`, `Exemptions`, `Rule`, `Classification`: § 51 and § 51b |
| `src/support.rs` | the end of support: § 25, § 36i, § 51a |
| `src/value.rs` | values, § 36h, deductions, § 48a, market value basis, premium |
| `src/data.rs` | every table, cut-off date and provision — a new publication changes this file |
| `src/exact.rs` | sums of decimals without rounding on the way |
| `src/provision.rs`, `src/error.rs` | citations; the one error type |
| `src/time.rs`, `src/unit.rs` | `Date`, `QuarterHour` (Berlin calendar), `Price`, `Kilowatt` |
| `tests/tso_replay.rs` | SMARD prices since 2025 against the TSOs' § 51 tables, slot by slot; the scoreboard page |
| `tests/values.rs` | every Bundesnetzagentur solar value, tariff and supplement since 08/2014, every § 36h factor; the rates page |
| `tests/exact.rs` | sums of extreme decimals in every order against a digit-by-digit sum |
| `tests/negative_prices.rs` | worked cases for each version and the edge cases |
| `tests/support.rs` | support periods and the § 51a extension |
| `tests/properties.rs`, `tests/display.rs` | no panics, monotonicity, windows; every message |
| `tests/data/` | the replay fixtures with `refresh.py`, the rate archive with `bnetza/extract.py`, their `NOTICE` |
| `site/` | the documentation site (Zola) |

## Commands

```sh
just ci          # everything CI runs
just test        # all tests, all features
just lint        # fmt, clippy, rustdoc, warnings denied
just no-std      # thumbv7em and wasm32 builds
just no-floats   # no f32/f64 in src/
just examples    # run the examples
just refresh     # download new TSO tables and prices, rewrite the scoreboard
                 # (refresh.yml does it monthly and proposes the result)
just site        # the documentation site, with live reload
```

## Rules

1. **The statute decides, published figures check.** Every rule cites its paragraph and the
   version that applies to the plant; every table reproduces a published document in a test.
   Where they disagree, follow one reading, name it in the item's documentation and on the
   coverage page; never add a switch.
2. **Exact.** `Decimal` only, no floats in `src/` (CI greps). Round only where the statute
   rounds, half away from zero.
3. **No defaults.** An input that changes a result is required or a stated fact; a missing fact
   is `Error::MissingFact`. The version is derived, never passed.
4. **Data, not guesses.** A period without law or table is `Error::NoData`; a provision awaiting
   state aid is `Error::AwaitsStateAid`. Do not extrapolate.
5. **Total.** No panic, no allocation, linear time on any input. Decimal arithmetic on caller
   values is checked.
6. **Small.** No I/O, no clock, no stack vocabulary, no feature without a consumer.
7. **Published text cites only public sources** — the statute, the Bundesnetzagentur, the TSOs,
   the Clearingstelle — never local notes.
