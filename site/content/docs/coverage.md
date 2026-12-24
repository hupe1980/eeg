+++
title = "Coverage and verification"
description = "Find supported EEG editions, required plant data and the public sources used to check each calculation."
weight = 60

[extra]
search_title = "EEG coverage, data sources and statutory interpretations"
+++

## Which calculations are covered?

| Calculation | Scope | Evidence |
|---|---|---|
| Negative prices (§§ 51, 51b) | Hourly and quarter-hour rules, including tendered biogas | [Grid operator comparison](@/docs/scoreboard.md) since January 2025, with gaps shown separately |
| Solar values, tariffs and tenant supplements | Commissioning from August 2014 through 2026, tenant supplements from 2021 | [Published solar rates](@/docs/solar-rates.md) and Clearingstelle FAQ 24 for grouped plants |
| Wind on land | Award correction under § 36h since EEG 2017. Statutory reference for eligible conventional turbines above 50 kW commissioned in 2025–26 | [Correction factors and auction results](@/docs/values.md#statutory-onshore-wind) |
| Premium and fallback tariff | Market value period under Anlage 1 and deductions under § 53 | [Calculation rules](@/docs/values.md) |
| Regular support and extensions | Statutory periods back to EEG 2000, tendered solar and onshore wind, qualifying periods under § 51a | [Support periods](@/docs/negative-prices.md) |
| EEG 2027 payments | Solar values, tariffs, pass-through, premium, refinancing contribution, wind awards, tenant supplement, the § 102 opt-in | [The statute's tables and dates](@/docs/eeg-2027.md) |
| Connection limits (§ 8 EEG 2027) | Ground-mounted solar and onshore wind | [Shares and dates](@/docs/feed-in-caps.md#connection-limits-ss-8-eeg-2027) |
| Post-support payments | Eligible claims for 2023–32, built-in deductions for 2023–27 | [Annual notices](@/docs/eeg-2027.md#post-support-plants) |
| Export limits (§ 9) | Grid-feeding solar commissioned in 2012–22 and plants under EEG 2023. Assessments begin at commissioning or 25 February 2025, whichever is later | [Control tests and grouping](@/docs/feed-in-caps.md) and the [Clearingstelle matrix](https://www.clearingstelle-eeg-kwkg.de/sites/default/files/2025-03/grafik_technische_Vorgaben_PV-Anlagen_final.pdf) |

[EEG 2027](@/docs/eeg-2027.md) follows the promulgated text: [BGBl. 2026 I Nr. 426](https://www.recht.bund.de/bgbl/1/2026/426/VO.html),
and [BGBl. 2026 I Nr. 425](https://www.recht.bund.de/bgbl/1/2026/425/VO.html) for § 8. For new payment claims, `held()`
identifies the approval condition under § 104; this release records no approval. A hold does not
apply to export and connection limits (§§ 8, 9).

## What must I supply?

- **Prices and eligibility.** Supply the relevant market value, day-ahead prices, meter history
  and qualifying plant groups. Check eligibility for tenant supply, fallback duration and
  the eligible share of output for roofs above 300 kW commissioned from April 2021 through 2022.
- **Solar and other technologies.** Use `with_value` for statutory solar before August 2014,
  hydro, gas, biomass and geothermal. For non-building solar commissioned from September 2015
  through 2016, distinguish an auction award from the 8.91 ct/kWh rate for other structures.
  A non-residential building outside built-up areas has the roof value only under the conditions
  of § 48 Abs. 3: state the value of Abs. 1 with `with_value` where they are not met.
- **Wind.** Establish statutory eligibility and supply current site quality, including
  five-year reassessments. Supply a final value for airborne or small turbines and for
  statutory cohorts outside 2025–26.
- **Pass-through.** Provide the full published deduction for new plants and years outside
  the notice table. The library applies any smart-meter reduction.

## Calculation limits

`Error::NoData` identifies unsupported dates or rules, including support end dates for
tendered biomass, offshore wind and hydropower before August 2014. EEG 2027 excludes
the intraday reference price for new cohorts from 2030, statutory wind values from 2027 (supply
them with `with_value`), agreements under § 8a and pilot turbines recognised before 2027 but
commissioned later (§ 100 Abs. 1 Nr. 1 lit. c).

The KWKG, § 19 storage options, undertakings in difficulty, unpaid takeover of older plants
and § 21e compensation are outside the calculation. Post-support claims require a tariff
claim on 31 December 2020 and a delivery date from 2023.

## How are disputed cases handled?

The table gives the interpretation used in each calculation and its basis.

| Question | eeg follows | Why |
|---|---|---|
| § 51 F. 24.02.2025: whose year sets the threshold? | the year of the negative price | the statute's wording; the TSOs' tables |
| A run across New Year | the threshold of the year the run starts in | the run is one period |
| A 2022 bid commissioned in 2024 | the law of the bid (EEG 2021) | "commissioned or bid before" |
| A bid of 2015 commissioned in 2017 | the six-hour rule | § 24 Abs. 3 Nr. 1 EEG 2014 asks for commissioning only |
| When is the post-support pass-through held? | If regular support ends on 2026-12-31 or later, the new claim starts in 2027 or later and is held | § 104 Abs. 1 holds claims that arise under EEG 2027; § 100 Abs. 5 continues an existing one |
| The last day of a tendered plant's 20 years | the day of the same date, 20 years later | the EEG is silent; commissioning is an event within a day, so §§ 187 Abs. 1, 188 Abs. 2 BGB apply |
| The § 48a chain | unrounded from the values of § 48a EEG 2021 | the Bundesnetzagentur's published values: 2.45 in 02/2024, where the rounded 2.48 would give 2.46 |
| § 23c with rounded or unrounded band values | rounded (6.432 for 100 kWp, 08/2026) | the statute names the § 48 values; the Bundesnetzagentur's example of 2021 does the same, its example of 2026 uses unrounded ones (6.4303) |
| § 49 degression chain | from the original values, unrounded | the Bundesnetzagentur's published values |
| An hour whose quarter-hour mean is exactly zero | not negative | "negativ"; the TSOs' tables |
| A garden plant (§ 48 Abs. 1 S. 1 Nr. 1a) before an ordinance under § 95 Nr. 3 | paid the § 48 Abs. 1 value; the house need not be unsuitable | § 100 Abs. 21: no ordinance is issued |
| Last day to lift a legacy restriction at up to 7 kW | 25 February 2025 inclusive | [§ 100 Abs. 3a](https://www.gesetze-im-internet.de/eeg_2014/__100.html) says “vor dem Ablauf” (before the end of the day). [Clearingstelle FAQ 70](https://www.clearingstelle-eeg-kwkg.de/haeufige-rechtsfrage/70) uses the shorter “before” wording. |
| When the temporary § 9 cap ends | on the first successful control test | "bis zur erstmaligen erfolgreichen Testung"; the install date is only its precondition |
| § 9 after the control test, under 100 kW | remote control; no share but the 50 % of Abs. 2b | Abs. 2 no longer applies; Abs. 1 S. 1 Nr. 2 does; Abs. 2b is "dauerhaft" |
| § 9 EEG 2027, 20 to under 100 kW, before testing, outside direct marketing and the permanent 50 % rule | remote control and 60 % together | Nr. 2 joins lit. a and lit. b with "und" |
| § 9 EEG 2023: "assigned to the feed-in tariff or the tenant supplement" | not direct-marketed (`with_direct_marketing(false)`) | the unpaid takeover is assigned to the tariff too (§ 21 Abs. 1 S. 1 Nr. 2) |
| Does § 49 EEG 2027 degress the roof table of § 48 Abs. 2? | yes: 7.92 ct/kWh for a roof of September 2027, a tariff of 6.92 | S. 1 names "§ 48 Absatz 1 und 2"; the committee report says the degression must reach Abs. 2. Against it: the same report gives tariffs of 7, 6.5 and 6 ct/kWh by commissioning year, which are the table without degression |
| § 48 Abs. 2a (full-feed-in bonus) under EEG 2027 | applies to roofs under 20 kW, not degressed: 12.80 ct/kWh for 9.8 kW in 2027 | the Act neither amends nor repeals it; it adds to "Absatz 2", now the roof table. Against it: the government draft abolished it ([BT-Drs. 21/7867](https://dserver.bundestag.de/btd/21/078/2107867.pdf)), and the Act strikes its penalty (§ 52 Abs. 1 Nr. 10) and its mention in § 95 Nr. 1a |
| Which turbines does § 8 Abs. 1a Nr. 2 EEG 2027 exempt? | those permitted before 1 July 2027 that are also bid or commissioned before 2030 | read as an exemption for every commissioning before 2030, the permit date would hardly matter |
| § 100 Abs. 6 EEG 2027 cites "Anlage 1 Nummer 4" and "§ 20 Satz 2" | nothing computed rests on it | the Gazette prints both; the premium is in Nr. 3 and the sentence in § 20 Abs. 1 |
| A bid round of 2026 awarded in 2027 | EEG 2023, not held | § 100 Abs. 1 Nr. 1 lit. b asks for the Gebotstermin; [Clearingstelle FAQ 274](https://www.clearingstelle-eeg-kwkg.de/haeufige-rechtsfrage/274) speaks of the award |
| Payments awaiting EU approval (§ 104 Abs. 1) | computed as the law reads and marked held | the provisions are law but may be applied only as approved |
| § 102 EEG 2027: which older plants may opt in? | those with no negative-price rule, or with the six-hour, four-hour or yearly rule | "nicht oder erst nach Ablauf aufeinanderfolgender Stunden verringert"; § 51 since 25.02.2025 and § 51b reduce the value at once |
| § 102: what does the 0.6 ct/kWh raise? | the anzulegender Wert before deductions, a stated value included, but not the tenant supplement | "erhöht sich der anzulegende Wert für die Anlage"; § 48a sets a value of its own |
| When does a zero-feed-in declaration end? | on the day it is withdrawn; the plant's ordinary § 9 duties return | the committee report on § 3 Nr. 36b asks for the withdrawal before feeding in ([BT-Drs. 21/9691](https://dserver.bundestag.de/btd/21/096/2109691.pdf), p. 192) |
| § 51 Abs. 2 Nr. 1 EEG 2027 under 100 kW | exempt only without direct marketing | "in der Netzbetreiberabnahme oder im Mieterstrom" |
| The value of a plant grouped under § 24 Abs. 1 | its slice of the bands above the earlier plants, at its own date's values | the Clearingstelle EEG\|KWKG, FAQ 24; its worked figures are reproduced |
