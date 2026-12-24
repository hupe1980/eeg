+++
title = "Negative prices under § 51"
description = "Find the negative-price rule for your plant, check exemptions and calculate the extension of support under § 51a."
weight = 30

[extra]
search_title = "§ 51 EEG negative electricity prices and exemptions"

[[extra.faq]]
q = "Is my plant exempt from § 51 EEG?"
a = "By size, counted with the plants § 24 groups it with: under the 2023 version (to 24.02.2025) below 400 kW, under EEG 2021 below 500 kW, under EEG 2017 below 500 kW or wind below 3 MW. From 25.02.2025 only below 100 kW until the end of the year a smart meter is installed, and below 2 kW. Pilot wind turbines are exempt until 24.02.2025, demonstration projects in 2016."

[[extra.faq]]
q = "Which § 51 version applies to a plant that won a tender?"
a = "The earlier of commissioning and the bid date (Gebotstermin) decides. A plant from a 2023 or 2024 round commissioned after 24.02.2025 stays under the 2023 version: three hours in 2025, two in 2026, one from 2027."

[[extra.faq]]
q = "What if the smart meter's installation year is not known?"
a = "State that it was installed before a given year: from that year on the plant is under § 51. For earlier days eeg reports the exemption as unknown, and quarter hours the rule would zero as undetermined, rather than guess."
+++

## Which rule applies?

A plant commissioned in June 2023 normally needs two consecutive negative hours in 2026.
A June 2025 plant can lose support for just one negative quarter hour. Check exemptions
before applying either rule. Plants commissioned or bid before
25 February 2025 may [opt into the 2027 rule](@/docs/eeg-2027.md#opting-in-as-an-older-plant-ss-102).

`plant.regime()` returns the version of § 51 a plant is under — its cohort — from commissioning,
technology and, for a tendered plant, the bid round: `Tender::bid(gebotstermin)` is enough, the
award is not needed. `plant.negative_price_rule()` adds the plant's exemptions. The regimes:

| Regime | Plants | Zero when | Exempt |
|---|---|---|---|
| `NotApplicable` | commissioned before 2016 | never | — |
| `SixHours` | 2016 – 2020, or bid before 2021 | a run of at least 6 negative hours | wind < 3 MW, others < 500 kW; pilot wind; demonstration projects in 2016 |
| `FourHours` | 2021 – 2022, or bid before 2023 | a run of at least 4 negative hours | < 500 kW (own capacity until 26.07.2021); pilot wind |
| `YearlyHours` | 2023 – 24.02.2025, commissioned or bid | a run of at least 4 hours in 2023, 3 in 2024 and 2025, 2 in 2026, 1 from 2027 | < 400 kW; pilot wind |
| `EveryQuarterHour` | from 25.02.2025 | every negative quarter hour | < 100 kW until the end of the year a smart meter is installed; < 2 kW; no pilot exemption |
| `Eeg2027` | commissioned or bid 2027 – 2029, and [opted in](@/docs/eeg-2027.md#opting-in-as-an-older-plant-ss-102) from that day | every negative quarter hour | < 100 kW without direct marketing until the end of the year a smart meter is installed; < 2 kW |
| `TwoCents` | tendered biogas, bid from 24.02.2025 (§ 51b) | every quarter hour at or below 2 ct/kWh | — |

Size thresholds apply to the capacity that counts under § 24 Abs. 1: plants of the same kind on
one site, commissioned within twelve months, add up. eeg cannot see neighbours: pass the sum
with `with_threshold_capacity`. **Pilot wind** (`with_pilot_wind`) means a turbine registered
under § 3 Nr. 37 lit. b EEG (built mainly for research and development) or an offshore pilot
under § 3 Nr. 6 WindSeeG (Nr. 7 since 23.12.2025).

**The year of the price sets the threshold for `YearlyHours`**, not the year of the plant: a
plant of 2023 faces the two-hour rule in 2026. The TSOs settle it this way. A run across New
Year takes the threshold of the year it starts in.

`rule.basis_on(day)?` cites the provisions that decide a day — for the six-hour rule, EEG 2014
in 2016, EEG 2017 to 2020, EEG 2021 after — or the exemption that applies that day, which
`rule.exemption_on(day)?` returns on its own.

## How do I check an exemption without commissioning dates?

An invoice may state the regime, the technology, the grouped capacity and a pilot or
demonstration designation, but no dates. `Regime::rule` takes exactly those facts — every field
required — and answers as `negative_price_rule` would for the same plant:

{{ <snippet file="np-exemptions.rs" /> }}

When only "the smart meter's installation year has passed by 2026" is known, state
`SmartMeter::InstalledBefore(2026)`. From 2026 on the plant is under § 51; before 2026 the
exemption is unknown, and eeg says so: `exemption_on` returns `Error::MissingFact`, and a
classification marks a quarter hour `Undetermined` wherever the price would be zeroed — never
exempt, never zeroed on a guess.

To classify prices once for many groups of plants, `Regime::rule_without_exemptions()` gives the
rule with no exemption at all:

{{ <snippet file="np-without.rs" /> }}

## Calendar hours from quarter hours

Hour-based rules count **calendar hours** (Berlin time). Until delivery 30 September 2025 an
hour's price is the hourly day-ahead price. From delivery 1 October 2025 a calendar hour is
negative when the **arithmetic mean of its four quarter-hour prices** is negative (§ 100 Abs. 45
EEG), and a qualifying hour is zeroed whole — including a positive quarter hour inside it.

eeg compares the exact sum of the four prices, in decimals. The hour 2026-03-01 10:00 had prices
of 0.87, 0, −0.06 and −0.81 €/MWh: the mean is exactly zero, so the hour is not negative. A
floating-point mean gives −1.4·10⁻¹⁷ and counts it.

## The series

`rule.apply(&prices)` takes `&[(QuarterHour, Price)]`:

- in order, without gaps or duplicates — each is an error naming where (`Error::Gap { after }`, …);
- before delivery 1 October 2025, hourly entries (each starting on a full hour) or quarter-hourly
  entries repeating the hour's price; from then on quarter-hourly. One series may cross the
  switch; a change of resolution anywhere else is `Error::Resolution`.

It validates in one pass and returns a `Classification` that computes lazily and allocates
nothing.

## Paid, zeroed, undetermined

`Status::Paid` means the price rule leaves the applicable value unchanged. Actual payment
also depends on eligibility, the selected payment route and any approval hold.

A run of negative hours that touches the start or the end of the series and has not reached its
threshold may still grow: it is `Status::Undetermined`, never `Paid`. So is a quarter hour the
rule would zero on a day whose exemption is unknown. Once a run has reached the
threshold it is `Zeroed`, wherever it ends. More prices only ever turn undetermined quarter
hours into paid or zeroed ones.

## Windows

`view.within(start..end)` counts only inside the window but judges runs on the whole series;
`within_day(date)`, `within_month(date)` and `within_year(year)` cut Berlin calendar periods.
Settle a month by passing it with a day either side:

| Method | Returns |
|---|---|
| `zeroed_quarter_hours()`, `undetermined_quarter_hours()` | counts in the window |
| `affected_days()` | Berlin days with a zeroed quarter hour: in a month paid the Ausfallvergütung, § 51 Abs. 3 cuts 5 % per such day unless the energy fed in is reported |
| `runs()` | the zeroed and undetermined stretches |
| `sum_over(quantities)` | Σ of a per-quarter-hour quantity over zeroed quarter hours, exact in any order |

## When support ends: § 25 and § 51a

`plant.support_end()` gives the last day of regular support:

| Plant | Paid until |
|---|---|
| statutory value | 31 December of the twentieth year after commissioning; before 2000-04-01 the year 2000 counts (§ 9 Abs. 1 EEG 2000); not hydropower before 08/2014 |
| tendered solar, tendered onshore wind | the same date 20 years after commissioning |
| tendered onshore wind commissioned more than 30 months after the award | the same date 20 years after those 30 months (§ 36i); 36 months where the 30 had not run out on 1 January 2027 (§ 100 Abs. 8 EEG 2027) |

`plant.extension(&[(year, zeroed_quarter_hours), …])` returns how much longer it is paid for the
time § 51 zeroed, and `extension.end_after(regular_end)` the last day of all:

{{ <snippet file="np-support.rs" /> }}

| Version | Who | Extension |
|---|---|---|
| `FourHours`, `YearlyHours` | tendered plants | the zeroed hours, rounded up to whole days |
| `EveryQuarterHour`, `Eeg2027` | every plant | the zeroed quarter hours, rounded up to whole days |
| the same, solar | solar | half the quarter hours as Volllastviertelstunden, used up month by month (87 in January … 508 in June … 73 in December); support ends at the end of the month of the last one |

The commissioning year and the 19 calendar years after it count (§ 51a Abs. 1); other years are
ignored.

The count must be the plant's own. For deliveries until 30 September 2025, each zeroed hour counts
as four quarter hours. The TSOs' published count for 2025 starts on 1 October 2025.
