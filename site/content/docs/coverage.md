+++
title = "Coverage and verification"
description = "Which EEG rules eeg computes, how each is verified against published figures, what it leaves to the caller, and the readings it follows where the authorities disagree."
weight = 60
+++

## Covered

| Rule | Plants | Verified against |
|---|---|---|
| § 51 negative prices, all versions in force | every commissioning date to 31.12.2026 | the TSOs' per-slot tables (2, 3, 4, 6 hours; 15 minutes), January 2025 – October 2026: zero mismatches |
| § 51b, 2 ct rule | tendered biogas, bid from 24.02.2025 | the TSOs' "2ct" table, October 2025 – October 2026: zero mismatches |
| § 51a extension | the 2021, 2023 and current versions | the statute's worked rules (no published per-plant figures) |
| Solar anzulegender Wert, § 49 degression, § 23c | statutory solar ≤ 1 MW, commissioned 2023 – 2026 | every Bundesnetzagentur value 01/2023 – 12/2026 |
| § 24 Abs. 1 grouping for the solar value | a plant added to others on the same site within twelve months | the Clearingstelle EEG\|KWKG's worked figures (FAQ 24) |
| Feed-in tariff, Ausfallvergütung (§ 53) | EEG 2017 and later | the Bundesnetzagentur's feed-in tariff table 2023 – 2026 |
| Market value basis and premium (Anlage 1) | every plant | Anlage 1, case by case; the market values themselves are your input |

`no_std` without allocation, Rust 1.85 or newer; CI builds for a bare-metal Cortex-M target and
for WebAssembly.

## Left to the caller

- Values of solar plants commissioned before 2023, and statutory values of hydro, gases,
  biomass and geothermal plants: pass them with `with_value`; the deductions, premium and § 51
  apply to them.
- The § 36h onshore wind correction factor, § 48a tenant electricity, the KWKG, and the § 19
  Abs. 3b and 3c options.
- Plants commissioned from 1 January 2027: no successor law is promulgated, so eeg refuses them
  with `Error::NoData`.

## Readings eeg follows

Where the statute, the Bundesnetzagentur and the TSOs disagree or are silent, eeg follows one
reading and names it in the item's documentation. It offers no switch.

| Question | eeg follows | Why |
|---|---|---|
| § 51 F. 24.02.2025: whose year sets the threshold? | the year of the negative price | the statute's wording; the TSOs' tables |
| A run across New Year | the threshold of the year the run starts in | the run is one period |
| A 2022 bid commissioned in 2024 | the law of the bid (EEG 2021) | "commissioned or bid before" |
| A bid of 2015 commissioned in 2017 | the six-hour rule | § 24 Abs. 3 Nr. 1 EEG 2014 asks for commissioning only |
| Which years § 51a counts | the commissioning year to the twentieth after it | the support period of § 25 |
| § 23c with rounded or unrounded band values | rounded (6.432 for 100 kWp, 08/2026) | the statute names the § 48 values; the Bundesnetzagentur's example uses unrounded ones (6.4303) |
| § 49 degression chain | from the original values, unrounded | the Bundesnetzagentur's published values |
| An hour whose quarter-hour mean is exactly zero | not negative | "negativ"; the TSOs' tables |
| The value of a plant grouped under § 24 Abs. 1 | its slice of the bands above the earlier plants, at its own date's values | the Clearingstelle EEG\|KWKG, FAQ 24; its worked figures are reproduced |
