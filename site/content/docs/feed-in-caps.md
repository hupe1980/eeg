+++
title = "Feed-in caps and connection limits"
description = "Check the 70%, 60% and proposed 50% solar export limits of § 9 EEG, and size the grid connection of ground-mounted solar and wind under § 8 EEG 2027."
weight = 35

[extra]
search_title = "§ 9 EEG feed-in caps, § 8 EEG 2027 connection limits"

[[extra.faq]]
q = "When does the temporary 60% limit end?"
a = "On the first successful control test by the grid operator. Installing the smart meter and control equipment alone does not end the limit."

[[extra.faq]]
q = "Does a 7 kW solar installation automatically lose its 70% limit?"
a = "No. The combined site capacity, eligibility under the earlier rule and effective removal after prior notice all matter. The last qualifying date in this reading is 25 February 2025."

[[extra.faq]]
q = "How much of its capacity may a new solar park connect under § 8 EEG 2027?"
a = "70% of installed capacity, or 50% in an area the grid operator has designated as capacity-limited. Plants bid or commissioned before 1 July 2027 and rooftop systems have no such limit. The rule is a preview of the grid package adopted in December 2026."
+++

`plant.feed_in_cap(day)` answers how much a plant may feed in at its grid connection point on a
day and cites the applicable edition of § 9. The 2027 rules are a legislative preview.

{{ <snippet file="caps-2027.rs" /> }}

## EEG 2027 preview

| Plant, commissioned (or bid) from 2027 | Until the control test | From it |
|---|---|---|
| 100 kW and more | remote control | remote control |
| second-segment solar, 20 – < 100 kW of its operator | 50 % and remote control | 50 % and remote control |
| other, 20 – < 100 kW, feed-in tariff | 60 % and remote control | remote control |
| other, 20 – < 100 kW, direct-marketed | remote control | remote control |
| under 20 kW, feed-in tariff | 50 % second segment, 60 % other | remote control |
| under 20 kW, direct-marketed | no cap | remote control |
| plug-in device up to 2 kW, 800 VA | no cap | no cap |
| declared zero-feed-in plant | zero | zero |

**Second segment** means solar on, at or in a building or a noise barrier (`Solar::Building`) and
garden plants of up to 20 kW on the plot of a house (`Solar::Garden`, § 48 Abs. 1 S. 1 Nr. 1a);
ground-mounted plants and every other technology are "other" (§ 3 Nr. 41b EEG 2027).

Between 20 and 100 kW, remote control may apply alongside a fixed limit. Read both
`remote_control` and `share`. A share of 50 means 50%, and `ratio()` returns 0.5.
For the second segment the permanent 50% limit replaces the temporary 60% limit.

## The facts it asks for

Nothing has a default. Where the answer depends on it, the cap fails with `Error::MissingFact`
naming the fact, and `plant.missing_facts()` lists potentially missing inputs:

| Fact | Call | Asked for |
|---|---|---|
| earlier solar arrangement | `with_legacy_control(LegacyControl::Limit70)`, `RemoteControl` or `Released(date)` | where the site had a choice and testing is pending |
| direct marketing | `with_direct_marketing(bool)` | where marketing changes a temporary share before testing |
| the control test | `with_control_test(ControlTest::Pending)` or `ControlTest::Passed(date)` | where the cap ends with it |

Declarations are stated when made: `with_zero_feed_in(date)` for a zero-feed-in plant (§ 3 Nr. 36b),
`with_plug_in()` for a plug-in device.

## Plants that count as one

The 20 kW and 100 kW bands count every solar plant on the same plot or building commissioned within
twelve months, whoever runs it (§ 9 Abs. 3 S. 1 – 3). The permanent 50 % counts only the same
operator's (§ 9 Abs. 3 S. 5). eeg cannot see neighbours: pass both with
`with_cap_group(CapGroup::new(site, operator)?)`. A 15 kW roof on a building with 25 kW in all is in
the 20 – < 100 kW band, but holds 60 % (Nr. 2 lit. b), not the permanent 50 %. This group is not the
§ 24 Abs. 1 group of `with_threshold_capacity`, which decides payment.

## Plants of 2023 – 2026

They keep § 9 EEG 2023 after 2026 (§ 100 Abs. 1 EEG 2027). eeg answers it as amended on
25.02.2025 (Solarspitzengesetz), for days from that date:

| Plant | Until the control test | From it |
|---|---|---|
| 100 kW and more | remote control (Nr. 1) | remote control |
| 25 – < 100 kW, not direct-marketed, commissioned from 25.02.2025 | 60 % and remote control (Nr. 2) | remote control |
| 25 – < 100 kW, otherwise | remote control (Nr. 2 lit. a) | remote control |
| under 25 kW, not direct-marketed, commissioned from 25.02.2025 | 60 % (Nr. 3) | remote control |
| under 25 kW, otherwise | nothing | remote control |

Plants commissioned from 2023 to 24.02.2025 have no 60 % (§ 100 Abs. 3b EEG 2023). The thresholds
are 25 and 100 kW, with the same site group (`with_cap_group`; the operator part does not count).

{{ <snippet file="caps-2023.rs" /> }}

## Grid-feeding solar commissioned in 2012–22

Choose the row by commissioning date. Use the combined site capacity across operators under
§ 100 Abs. 5 and § 9 Abs. 3 S. 1. Supply it with `with_cap_group`. The payment group has no effect.

| Commissioned | Site size | Before the first successful control test |
|---|---|---|
| 2012–20 | up to 30 kW | remote control or 70 % |
| 1 January 2021 – 14 September 2022 | up to 25 kW | remote control or 70 % |
| 15 September – 31 December 2022 | up to 25 kW | neither |
| Any of these periods | above the row's ceiling | remote control |

Where there was a choice, state the arrangement actually used. On the first successful test
all these sites move to remote control. The earlier choice then has no effect.

{{ <snippet file="caps-legacy.rs" /> }}

At up to 7 kW, use `LegacyControl::Released(date)` only if the restriction was actually
removed following prior notice to the grid operator under § 8. The effective date must fall
between 1 January 2023 and 25 February 2025 inclusive. [§ 100 Abs. 3a](https://www.gesetze-im-internet.de/eeg_2014/__100.html)
includes the final day. See the [reading and source discrepancy](@/docs/coverage.md).
An ineligible removal returns `Error::InvalidRelease`.

The [Clearingstelle matrix](https://www.clearingstelle-eeg-kwkg.de/sites/default/files/2025-03/grafik_technische_Vorgaben_PV-Anlagen_final.pdf)
lists the historical editions. Assessments begin at commissioning or on 25 February 2025, whichever comes later. Earlier days,
pre-2012 solar and other earlier cohorts return `Error::NoData` for `Subject::FeedInCap`.
In the 2027 preview a zero-feed-in declaration overrides these rules from its effective
date, at the earliest 1 January 2027, regardless of plant age (§ 100 Abs. 10).

## Connection limits (§ 8 EEG 2027)

`plant.connection_limit(area)` answers how much a new plant may feed in at its connection point.
Under § 8 Abs. 1 the operator can claim the connection only within this limit:

| Plant | Open area | Capacity-limited area |
|---|---|---|
| first-segment solar (`Solar::Other`), neither bid nor commissioned before 1 July 2027 | 70 % of its capacity | 50 % |
| onshore wind | 280 W per m² of swept area | 245 W per m² |
| roofs, garden plants, other technologies, plants of earlier laws | none | none |

{{ <snippet file="connection-limit.rs" /> }}

- **Area.** The grid operator designates capacity-limited areas (§ 14 Abs. 1d EnWG). Pass
  `CapacityLimited` if the area was designated when the connection point was determined and
  still is.
- **Wind.** A turbine with a BImSchG permit from before 1 July 2027 is exempt if it is bid or
  commissioned before 2030. State `with_wind_permit` and `with_swept_area`.
- **One connection point.** Several plants share the sum of their limits: § 8 Abs. 1 S. 6 limits
  the joint feed-in.
- **§ 9 applies as well.** An agreement under § 8a can set another limit.

## Source

§ 9 EEG 2023 and its § 100 Abs. 3b as amended by the law of 21 February 2025 ([BGBl. 2025 I Nr. 51, pp. 17–18](https://www.recht.bund.de/bgbl/1/2025/51/regelungstext.pdf?__blob=publicationFile&v=3#page=17)).
§ 9, § 3 Nr. 36b and 41b and § 100 Abs. 1 and 10 EEG 2027 as passed by the Bundestag on 10 December 2026
([BT-Drs. 21/9691](https://dserver.bundestag.de/btd/21/096/2109691.pdf), the committee's version).
§ 8 EEG 2027 from the grid package ([BT-Drs. 21/9679](https://dserver.bundestag.de/btd/21/096/2109679.pdf)).
§§ 8 and 9 are not among the provisions that wait for EU state-aid approval (§ 104); the
[payments](@/docs/eeg-2027.md) are, and are marked held.
