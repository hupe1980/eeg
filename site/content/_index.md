+++
title = "eeg"
template = "index.html"

# The hero figure: one real day through three versions of § 51. Prices: SMARD day-ahead DE-LU,
# rounded to €/MWh for drawing. Statuses: computed by eeg; tests/tso_replay.rs pins them.
[extra.day]
date = "Sunday, 3 May 2026"
prices = [130,120,120,116,118,118,116,112,111,111,110,108,109,109,108,108,107,106,106,107,105,107,107,109,108,104,103,92,120,93,69,59,88,75,67,57,62,36,26,6,6,0,-1,-1,0,-1,-1,-3,-5,-7,-7,-8,-13,-15,-15,-15,-12,-13,-10,-10,-10,-5,-1,0,-1,-1,0,38,21,68,100,134,102,115,128,138,124,125,138,153,140,142,142,140,148,139,134,129,140,138,125,119,134,121,116,113]

[[extra.day.plants]]
year = "2018"
rule = "six hours"
result = "paid all day: no run reaches six hours"
slots = "................................................................................................"

[[extra.day.plants]]
year = "2023"
rule = "two hours in 2026"
result = "11:00 – 16:00 zeroed, whole hours by their mean"
slots = "............................................ZZZZZZZZZZZZZZZZZZZZ................................"

[[extra.day.plants]]
year = "2025"
rule = "every quarter hour"
result = "10:30 – 16:30 zeroed, quarter hour by quarter hour"
slots = "..........................................ZZZZZZZZZZZZZZZZZZZZZZZZ.............................."

[[extra.stats]]
value = "0"
label = "mismatched slots against the TSOs' § 51 tables since January 2025"

[[extra.stats]]
value = "98 / 98"
label = "Bundesnetzagentur solar values and tenant supplements 2023 – 2026 reproduced"

[[extra.stats]]
value = "4 + 1"
label = "versions of § 51 in force, plus § 51b for biogas"

[[extra.stats]]
value = "1"
label = "dependency: rust_decimal. no_std, no allocation"

[[extra.faq]]
q = "What is the EEG?"
a = "The Erneuerbare-Energien-Gesetz (Renewable Energy Sources Act) is the German law that pays renewable plants for the electricity they feed in: a fixed feed-in tariff for small plants, a market premium on top of the market price for the others. The amount derives from the plant's anzulegender Wert, which depends on technology, size and commissioning date, and the law's version that applies is chosen by when the plant started."

[[extra.faq]]
q = "What is the feed-in tariff for a solar plant commissioned in 2026?"
a = "For a rooftop plant with partial feed-in commissioned 1 August – 31 December 2026: 7.70 ct/kWh up to 10 kW, 6.66 ct/kWh for the part from 10 to 40 kW and 5.44 ct/kWh from 40 to 100 kW (Einspeisevergütung, § 53 Abs. 1 EEG). With full feed-in: 12.22 and 10.24 ct/kWh. A plant across bands gets the capacity-weighted mean. The docs list every period since 2023; plant.feed_in_tariff() computes it for any size and date."

[[extra.faq]]
q = "Which negative-price rule applies to my plant?"
a = "It depends on when the plant was commissioned (and, for tendered plants, the bid date): none before 2016; six consecutive negative hours for 2016 – 2020; four hours for 2021 – 2022; for 2023 to 24.02.2025 a threshold set by the calendar year of the price (4 hours in 2023, 3 in 2024 and 2025, 2 in 2026, 1 from 2027); every negative quarter hour from 25.02.2025. Tendered biogas plants since 2025 lose payment at prices of 2 ct/kWh or less. Size exemptions differ per version. plant.negative_price_rule() picks the right one and names its paragraph."

[[extra.faq]]
q = "Why do hour-based rules use the mean of four quarter hours?"
a = "Since delivery day 1 October 2025 the day-ahead market trades quarter hours. § 100 Abs. 45 EEG says that a calendar hour counts as negative for the hour-based versions when the arithmetic mean of its quarter-hour prices is negative, and the TSOs settle it that way. eeg computes that mean exactly in decimals: a floating-point mean gets real hours wrong whose mean is exactly zero."

[[extra.faq]]
q = "What does Undetermined mean?"
a = "A run of negative hours that reaches the start or end of the prices you passed, and has not yet reached its threshold, could still become long enough. eeg says Undetermined instead of guessing. Pass a day of prices either side of the period you settle, and nothing in it is undetermined."

[[extra.faq]]
q = "What is the value of a solar plant added to an existing one?"
a = "If both are on the same building or site and were commissioned within twelve months, § 24 Abs. 1 EEG treats them as one plant for the newer one. Following the Clearingstelle EEG|KWKG, the newer plant takes its slice of the size bands above the earlier capacity, at the values of its own commissioning date: 5 kW added in March 2025 to 8 kW is paid 2 kW in the first band and 3 kW in the second, 7.704 ct/kWh. In eeg, pass the combined capacity with with_threshold_capacity."

[[extra.faq]]
q = "Until when is my plant paid?"
a = "A plant with a statutory value is paid until 31 December of the twentieth year after its commissioning: commissioned on 1 June 2025, until 31 December 2045. A tendered solar or onshore wind plant is paid for 20 years from commissioning; for onshore wind the 20 years start at the latest 30 months after the award (§ 36i EEG). § 51a adds time for periods zeroed by negative prices. plant.support_end() gives the regular last day and plant.extension() the rest."

[[extra.faq]]
q = "What is an onshore wind award worth at my site?"
a = "The award is for the reference site. § 36h EEG multiplies it by a correction factor that depends on the site quality (Gütefaktor): 1.29 at 70 %, 1.00 at 100 %, 0.79 from 150 %, interpolated in between; below 70 % the factor depends on the version of the law and, since 2023, on whether the site lies in the Südregion. An award of 6.00 ct/kWh is worth 7.35 ct/kWh at a 75 % site."

[[extra.faq]]
q = "Does eeg fetch prices or market values?"
a = "No. It does no I/O. You pass day-ahead prices (from SMARD, ENTSO-E or your exchange feed) and market values (from netztransparenz.de); eeg tells you what the law makes of them."

[[extra.faq]]
q = "Can I rely on the numbers?"
a = "Every rule is tested against published figures: the TSOs' per-slot negative-price tables and the Bundesnetzagentur's rate files. But eeg is not legal advice: the statute, the Bundesnetzagentur and the Clearingstelle EEG|KWKG decide. Where they disagree, the documentation names the reading eeg follows."

[[extra.faq]]
q = "What about plants commissioned from 2027?"
a = "EEG 2023 support for new plants ends on 31 December 2026 and its successor is not promulgated. eeg refuses such plants with Error::NoData naming the date, rather than extrapolating."
+++
