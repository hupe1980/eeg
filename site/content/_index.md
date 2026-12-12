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
value = "1,016"
label = "Bundesnetzagentur solar values, feed-in tariffs and tenant supplements since August 2014 reproduced"

[[extra.stats]]
value = "4 + 1"
label = "versions of § 51 in force, plus § 51b for biogas"

[[extra.stats]]
value = "1"
label = "dependency: rust_decimal. no_std, no allocation"

[[extra.faq]]
q = "What is the EEG?"
a = "The Erneuerbare-Energien-Gesetz (Renewable Energy Sources Act) is the German law that pays renewable plants for electricity: a fixed feed-in tariff for small plants, a market premium on top of the market price for the others. The amount depends on technology, size and commissioning date."

[[extra.faq]]
q = "What is the feed-in tariff for a solar plant commissioned in 2026?"
a = "For a rooftop plant with partial feed-in commissioned 1 August – 31 December 2026: 7.70 ct/kWh up to 10 kW, 6.66 ct/kWh for the part from 10 to 40 kW and 5.44 ct/kWh from 40 to 100 kW. With full feed-in: 12.22 ct/kWh up to 10 kW and 10.24 ct/kWh from 10 to 100 kW."

[[extra.faq]]
q = "What is the feed-in tariff for an older solar plant?"
a = "The rate of its commissioning month, for 20 years. A rooftop plant up to 10 kW gets 12.56 ct/kWh if commissioned in January 2015, 12.20 in March 2018, 11.47 in January 2019, 8.16 in January 2021 and 8.20 in December 2022. The solar rates page lists every month since August 2014."

[[extra.faq]]
q = "Which negative-price rule applies to my plant?"
a = "It depends on commissioning, or on the bid date if earlier. Before 2016: none. 2016 – 2020: six negative hours in a row. 2021 – 2022: four. 2023 to 24.02.2025: by the year of the price, three in 2025, two in 2026, one from 2027. From 25.02.2025: every negative quarter hour. Small plants are exempt: below 500 kW, 400 kW from 2023, 100 kW until a smart meter is installed from 25.02.2025."

[[extra.faq]]
q = "Until when is my plant paid?"
a = "With a statutory value, until 31 December of the twentieth year after commissioning: commissioned on 1 June 2025, until 31 December 2045. Tendered solar and onshore wind plants are paid for 20 years from commissioning. § 51a adds time for periods zeroed by negative prices."

[[extra.faq]]
q = "What is an onshore wind award worth at my site?"
a = "The award times a correction factor for the site quality (§ 36h EEG): 1.29 at 70 %, 1.00 at 100 %, 0.79 from 150 %, interpolated in between. An award of 6.00 ct/kWh is worth 7.35 ct/kWh at a 75 % site."

[[extra.faq]]
q = "How much is the Mieterstromzuschlag in 2026?"
a = "For building plants commissioned 1 August – 31 December 2026: 2.51 ct/kWh up to 10 kW, 2.33 ct/kWh for the part from 10 to 40 kW and 1.57 ct/kWh above, up to 1 MW. It is paid per kWh delivered to tenants."

[[extra.faq]]
q = "What is the value of a solar plant added to an existing one?"
a = "On the same building or site within twelve months, the new plant takes the size bands above the earlier capacity, at the values of its own commissioning date (§ 24 Abs. 1 EEG). 5 kW added in March 2025 to 8 kW is paid 7.704 ct/kWh."

[[extra.faq]]
q = "Why do hour-based rules use the mean of four quarter hours?"
a = "Since 1 October 2025 the day-ahead market trades quarter hours. § 100 Abs. 45 EEG counts a calendar hour as negative when the arithmetic mean of its four prices is negative. eeg computes that mean in exact decimals."

[[extra.faq]]
q = "What does Undetermined mean?"
a = "The answer depends on something not passed: a run of negative hours reaching the edge of the prices, which could still grow long enough to count, or an exemption that turns on a fact not stated. Pass a day of prices on either side of the period you settle and state the facts, and nothing is undetermined."

[[extra.faq]]
q = "Does eeg fetch prices or market values?"
a = "No. You pass day-ahead prices (from SMARD, ENTSO-E or your exchange feed) and market values (from netztransparenz.de)."

[[extra.faq]]
q = "Can I rely on the numbers?"
a = "Every rule is tested against the figures the TSOs and the Bundesnetzagentur publish. It is not legal advice: the statute, the Bundesnetzagentur and the Clearingstelle EEG|KWKG decide."

[[extra.faq]]
q = "What about plants commissioned from 2027?"
a = "eeg refuses them with Error::NoData: EEG 2023 support for new plants ends on 31 December 2026 and no successor is promulgated."
+++
