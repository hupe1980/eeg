+++
title = "Negative prices: § 51"
description = "Which negative-price rule of § 51 EEG applies to a plant, how hours are judged from quarter-hour prices, and how § 51a extends support."
weight = 30

[extra]
search_title = "§ 51 EEG negative prices: 6, 4, 3, 2 hours or every quarter hour"
+++

## Which rule

`plant.negative_price_rule()` returns the plant's `Rule`. Its `regime()` is one of:

| Regime | Plants | Zero when | Exempt |
|---|---|---|---|
| `NotApplicable` | commissioned before 2016 | never | — |
| `SixHours` | 2016 – 2020, or bid before 2021 | a run of at least 6 negative hours | wind < 3 MW, others < 500 kW; pilot wind; demonstration projects in 2016 |
| `FourHours` | 2021 – 2022, or bid before 2023 | a run of at least 4 negative hours | < 500 kW; pilot wind |
| `YearlyHours` | 2023 – 24.02.2025, commissioned or bid | a run of at least 4 hours in 2023, 3 in 2024 and 2025, 2 in 2026, 1 from 2027 | < 400 kW; pilot wind |
| `EveryQuarterHour` | from 25.02.2025 | every negative quarter hour | < 100 kW until the end of the year a smart meter is installed; < 2 kW |
| `TwoCents` | tendered biogas, bid from 24.02.2025 (§ 51b) | every quarter hour at or below 2 ct/kWh | — |

Size thresholds apply to the capacity that counts under § 24 Abs. 1: plants of the same kind on
one site, commissioned within twelve months, add up (§ 51 Abs. 2 S. 2). eeg cannot see
neighbours: pass the sum with `with_threshold_capacity`.

**The year of the price sets the threshold for `YearlyHours`**, not the year of the plant: a
plant of 2023 faces the two-hour rule in 2026. The TSOs settle it this way. A run across New
Year takes the threshold of the year it starts in.

`rule.basis_on(day)` cites the provisions that decide a day — for the six-hour rule, EEG 2014
in 2016, EEG 2017 to 2020, EEG 2021 after — or the exemption that applies that day, which
`rule.exemption_on(day)` returns on its own.

### The regime without a plant

To classify prices once and apply the exemptions yourself, e.g. for many groups of plants, take
the rule of a regime alone. It has the same methods and looks at no exemption:

```rust
let rule = Regime::YearlyHours.rule_without_exemptions();
rule.granularity_on(Date::ymd(2025, 12, 31)?); // HourRuns { hours: 3 }
rule.granularity_on(Date::ymd(2026, 1, 1)?);   // HourRuns { hours: 2 }
let view = rule.apply(&prices)?;               // zeroed for every plant that is not exempt
```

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

A run of negative hours that touches the start or the end of the series and has not reached its
threshold may still grow: it is `Status::Undetermined`, never `Paid`. Once a run has reached the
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
| statutory value | 31 December of the twentieth year after commissioning |
| tendered solar, tendered onshore wind | the same date 20 years after commissioning |
| tendered onshore wind commissioned more than 30 months after the award | the same date 20 years after those 30 months (§ 36i) |

`plant.extension(&[(year, zeroed_quarter_hours), …])` returns how much longer it is paid for the
time § 51 zeroed, and `extension.end_after(regular_end)` the last day of all:

```rust
let regular = plant.support_end()?.into_value();      // 2045-12-31
let zeroed = view.within_year(2026).zeroed_quarter_hours();
let last = plant.extension(&[(2026, zeroed)])?.into_value().end_after(regular);
```

| Version | Who | Extension |
|---|---|---|
| `FourHours`, `YearlyHours` | tendered plants | the zeroed hours, rounded up to whole days |
| `EveryQuarterHour` | every plant | the zeroed quarter hours, rounded up to whole days |
| `EveryQuarterHour`, solar | solar | half the quarter hours as Volllastviertelstunden, used up month by month (87 in January … 508 in June … 73 in December); support ends at the end of the month of the last one |

The commissioning year and the 19 calendar years after it count (§ 51a Abs. 1); other years are
ignored.

The count must be the plant's own. For deliveries until 30 September 2025, each zeroed hour counts
as four quarter hours. The TSOs' published count for 2025 starts on 1 October 2025.
