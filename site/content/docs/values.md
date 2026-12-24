+++
title = "Values and premium"
description = "Solar values with degression, onshore wind awards corrected by the site, feed-in tariff, Ausfallvergütung, Mieterstromzuschlag and market premium."
weight = 40

[extra]
search_title = "EEG values: solar, onshore wind (§ 36h), Mieterstrom, Marktprämie"
+++

## The solar value

For solar plants commissioned from 1 August 2014 to 31 December 2026, `applicable_value(day)` computes
the anzulegender Wert of the law in force at commissioning:

| Commissioned | Statutory up to | Degression |
|---|---|---|
| 08/2014 – 2016 | 10 MW; other than buildings only to 08/2015 | monthly (§ 31 EEG 2014) |
| 2017 – 2022 | 750 kW | monthly (§ 49 EEG 2017 and 2021), none for buildings from 30.07.2022 |
| 2023 – 2026 | 1 MW | half-yearly from 02/2024 (§ 49 EEG 2023) |

See the [solar rate tables](@/docs/solar-rates.md) or the [values from 2027](@/docs/eeg-2027.md).
For EEG 2023, the calculation has three steps.

1. **Base values** of § 48 EEG 2023 as in force on 15 May 2024. Solarpaket I's version of
   § 48 Abs. 2 awaits EU state-aid approval (§ 101 Abs. 1); until then the earlier one applies.

   | Band | Building, partial feed-in | Building, full feed-in | Other solar |
   |---|---|---|---|
   | up to 10 kW | 8.60 | 13.40 | 7.00 |
   | up to 40 kW | 7.50 | 11.30 | 7.00 |
   | up to 100 kW | 6.20 | 11.30 | 7.00 |
   | up to 400 kW | 6.20 | 9.40 | 7.00 |
   | up to 1 MW | 6.20 | 8.10 | 7.00 |

2. **Degression** (§ 49 Abs. 1): 1 % on 1 February and 1 August from 1 February 2024, chained
   unrounded from the base values and rounded once to two places, half away from zero.
3. **Bands** (§ 23c): a plant across bands gets the capacity-weighted mean of the band values:
   10/100 × 8.10 + 30/100 × 7.06 + 60/100 × 5.84 = 6.432 ct/kWh for 100 kWp in August 2026, not
   rounded.

The Bundesnetzagentur's example of 2021 weights the rounded band values too (7.327 ct/kWh for
100 kWp in January 2021); its example of 2026 weights unrounded ones (6.4303). eeg follows the
statute's wording, which names the values of § 48 — the rounded ones.

**Grouped plants.** § 24 Abs. 1 treats plants of the same kind on one building or site,
commissioned within twelve months, as one plant for the newest of them. Pass the combined
capacity with `with_threshold_capacity`: the newest plant then takes its slice of the bands
above the earlier ones, at the values of its own commissioning date. 5 kW added in March 2025
to 8 kW is paid 2 kW at the first band's 8.34 and 3 kW at the second's 7.28: 7.704 ct/kWh. The
earlier plants keep their values. This is the Clearingstelle EEG|KWKG's reading (FAQ 24), and
eeg reproduces its figures. The combined capacity also decides the 100 kW limit of the feed-in
tariff and the limit above which the value comes from a tender.

Supply the award with `with_tender` for tendered plants. For a statutory value outside
the solar and wind coverage, use `with_value`. Solar commissioned before August 2014 without a stated
value is `Error::NoData`. A value you state is final: it replaces the table, and an award with its site
correction. Only a [§ 102 opt-in](@/docs/eeg-2027.md#opting-in-as-an-older-plant-ss-102) still adds to it.

## Onshore wind: the award at the site

An onshore wind award is for the reference site. § 36h multiplies it by a correction factor that
depends on the **site quality** (Gütefaktor): the site's yield in percent of the reference yield.

{{ <snippet file="values-wind.rs" /> }}

<!-- wind:begin -->

| Site quality | 50 % | 60 % | 70 % | 80 % | 90 % | 100 % | 110 % | 120 % | 130 % | 140 % | 150 % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| EEG 2017 | 1.29 | 1.29 | 1.29 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |
| EEG 2021 | 1.35 | 1.35 | 1.29 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |
| EEG 2023, Südregion | 1.55 | 1.42 | 1.29 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |
| EEG 2023, elsewhere | 1.42 | 1.42 | 1.29 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |
| EEG 2027, Nordregion | 1.16 | 1.16 | 1.16 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |
| EEG 2027, Mitte-Nord | 1.29 | 1.29 | 1.29 | 1.16 | 1.07 | 1.00 | 0.94 | 0.89 | 0.85 | 0.81 | 0.79 |

<!-- wind:end -->

Under [EEG 2027](@/docs/eeg-2027.md) the Südregion and the rest keep the rows of EEG 2023. Bids before
2029 take the Mitte-Nord row in the Nordregion and the row "elsewhere" in Mitte-Nord. Anlage 4
EEG 2027 lists the districts of each `Region`.

Between two values the factor is interpolated; beyond the ends it stays. The result is rounded to
two places. Without a site quality the value is `Error::MissingFact`: the bare award would be wrong
by up to 55 %. The grid operator re-sets the quality from the actual yield from the sixth,
eleventh and sixteenth year on; pass the one of the period you ask about.

## Statutory onshore wind

For a conventional turbine above 50 kW, first establish that its value is set by statute.
`with_statutory_wind(StatutoryWind::Conventional)` states that fact. A missing tender alone
cannot establish eligibility.

| Commissioned | Auction year | Highest successful bids by round (ct/kWh) | § 46 mean |
| --- | --- | --- | --- |
| [2025](https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/Archiv_VergSaetze/start.html) | 2023 | 7.35, 7.35, 7.35, 7.35 | 7.35 |
| [2026](https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/start.html) | 2024 | 7.35, 7.35, 7.35, 7.23 | 7.32 |

At 95% quality the correction factor is 1.035. For 2026 this gives
7.32 × 1.035 = 7.5762, rounded once to **7.58 ct/kWh**.

{{ <snippet file="statutory-wind.rs" /> }}

`wind_reference()` gives the auction year and uncorrected amount. The delivery year does
not change that base. For airborne turbines, capacities up to and including 50 kW or other
commissioning years, supply the final value. Site reassessment remains with the operator.

## Deductions

| Method | Rule |
|---|---|
| `feed_in_tariff(day)` | value − 0.4 ct/kWh (solar, wind) or − 0.2 ct/kWh; only statutory plants up to 100 kW, otherwise `Error::NotEntitled`. EEG 2014: up to 500 kW if commissioned before 2016, and the 0.4 ct/kWh come off before the degression |
| `fallback_tariff(day)` | the Ausfallvergütung: value − 20 %, rounded to two places; only above 100 kW, otherwise `Error::NotEntitled` |

The 100 kW count the capacity grouped under § 24 Abs. 1. A plant may stay in the Ausfallvergütung
for three months in a row and six in a calendar year (§ 21 Abs. 1); counting them is yours.

## The Mieterstromzuschlag

`tenant_supplement()` is the supplement for solar electricity delivered to tenants in the building
or its quarter without passing through a grid (§ 21 Abs. 3, § 48a). It is paid per kWh delivered, next to
the feed-in tariff or premium on the rest. Building plants commissioned from 2021 get it, up to 100 kW until 2022 and up to 1 MW from 2023 (from 2027 larger ones for their share of 1 MW),
with the same degression, bands and grouping as the value; the
[rates](@/docs/solar-rates.md) list every period. Plants with full feed-in deliver nothing on site
and are refused.

## The market premium

`market_value_basis()` says which market value the premium is computed on (Anlage 1 Nr. 2):

| Plant | Period |
|---|---|
| commissioned before 2023, or awarded before 2023 | `Monthly` (Monatsmarktwert) |
| every other | `Annual` (Jahresmarktwert) |

The series is the technology's (`Solar`, `WindOnshore`, `WindOffshore`), or the plain spot mean
for every other technology. Under the annual value, monthly instalments are provisional (§ 26
Abs. 1) and trued up when the annual value is published. A plant commissioned before 2023 that
claims under § 19 Abs. 3b or 3c moves to the annual value; eeg does not model those options.

`market_premium(day, market_value)` is the value less the market value you pass, never below zero.
The TSOs publish market values on netztransparenz.de and correct them after publication; which
edition you settle on is yours.
