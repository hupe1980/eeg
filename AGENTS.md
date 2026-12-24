# AGENTS.md

Guidance for coding agents (and people) working on `eeg`.

## What this is

The rules of the German Renewable Energy Sources Act (EEG) as a `no_std` Rust library: § 51
negative prices in every version, § 51b, solar values since 08/2014, § 36h onshore wind awards, § 53
deductions, § 48a, the market premium, the support period back to EEG 2000, § 51a, the
pass-through of post-support plants, § 8 connection limits (EEG 2027), § 9 feed-in caps (solar since 2012, EEG 2023 since 25.02.2025, EEG 2027), and
the EEG 2027 payments (held until EU approval). One crate, one dependency (`rust_decimal`).

| Path | What |
|---|---|
| `src/plant.rs` | `Plant`, `Technology`, `Tender`, `Award`, facts, `Version` and the key date |
| `src/negative_prices.rs` | `Regime`, `Exemptions`, `Rule`, `Classification`: § 51 and § 51b |
| `src/support.rs` | the end of support: § 25, § 36i, § 51a |
| `src/wind.rs` | § 46 annual references, § 36h site correction and exact rounding |
| `tests/statutory_wind.rs`, `tests/deductions.rs` | wind publications and annual post-support deductions |
| `RELEASE.toml`, `tools/release.py` | publication evidence, independent approval scope and candidate verification |
| `src/value.rs` | values, § 36h, deductions, § 48a, market value basis, premium; EEG 2027 pass-through and refinancing contribution |
| `src/feed_in.rs` | § 9 including earlier solar cohorts: `LegacyControl`, `FeedInCap`, `ControlTest`, `CapGroup` |
| `src/connection.rs` | § 8 EEG 2027: `GridArea`, `ConnectionLimit` |
| `src/data.rs` | every table, cut-off date and provision — a new publication changes this file |
| `src/exact.rs` | sums of decimals without rounding on the way |
| `src/provision.rs`, `src/error.rs` | citations; the one error type |
| `src/time.rs`, `src/unit.rs` | `Date`, `QuarterHour` (Berlin calendar), `Price`, `Kilowatt` |
| `tests/tso_replay.rs` | SMARD prices since 2025 against the TSOs' § 51 tables, slot by slot; the scoreboard page |
| `tests/values.rs` | every Bundesnetzagentur solar value, tariff and supplement since 08/2014, every § 36h factor; the rates page |
| `tests/exact.rs` | sums of extreme decimals in every order against a digit-by-digit sum |
| `tests/negative_prices.rs` | worked cases for each version and the edge cases |
| `tests/support.rs` | support periods and the § 51a extension |
| `tests/payments_2027.rs` | EEG 2027 payments: the roof table by year, § 49, § 48 Abs. 2a, sale options, Anlage 1, § 51; post-support plants; support before 2014 |
| `tests/eeg_2027_completion.rs` | § 8, §§ 36h, 36i, 48a EEG 2027 and the exact scope of § 104 |
| `tests/opt_in.rs` | § 102 EEG 2027: both sides of the opt-in, who may, runs across the day, § 51a |
| `tests/feed_in.rs` | § 9 EEG 2027 and EEG 2023, row by row, both sides of 7/20/25/30 kW, 100 kW, 2025-02-25 and the control test |
| `tests/properties.rs`, `tests/display.rs` | no panics, monotonicity, windows; every message |
| `src/interop.rs`, `tests/interop.rs` | `serde`, `time`, `jiff`; every day of the range out and back, each refusal |
| `tests/data/` | the replay fixtures with `refresh.py`, the rate archive with `bnetza/extract.py`, their `NOTICE` |
| `site/` | the Zola site. English pages have German siblings (`*.de.md`). Both languages share the verified rate and replay tables. The Rust examples are `site/snippets/*.rs`, doctests in `src/lib.rs`, shown by the `snippet` component without their hidden `# ` lines |

## Commands

```sh
just ci          # everything CI runs
just tooling     # offline release and refresh tests, Python 3.11+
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
4. **Data, not guesses.** A period without law or table is `Error::NoData`. A provision that is law
   but awaits EU approval is computed and held (`Cited::held`). Do not extrapolate.
5. **Total.** No panic, no allocation, linear time on any input. Decimal arithmetic on caller
   values is checked.
6. **Small and standalone.** No I/O, no clock, no stack vocabulary, no switch the statute does not
   have. `eeg` serves callers it does not know: a rule the statute defines is in scope without one
   asking for it.
7. **Published text cites only public sources** — the statute, the Bundesnetzagentur, the TSOs,
   the Clearingstelle — never local notes.
