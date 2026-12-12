+++
title = "Glossary"
description = "German EEG terms in plain English: anzulegender Wert, Marktprämie, Gebotstermin, Gütefaktor, Mieterstromzuschlag and more."
weight = 15

[extra]
search_title = "EEG glossary: German renewable energy terms in English"

[[extra.terms]]
term = "anzulegender Wert"
en = "applicable value"
text = "The amount in ct/kWh every EEG payment derives from. Set by statute (by technology, size and commissioning date) or by a tender. eeg: `Plant::applicable_value`."

[[extra.terms]]
term = "Anlagenzusammenfassung"
en = "grouping of plants, § 24 Abs. 1"
text = "Plants of the same kind on one building, plot or site, commissioned within twelve consecutive months, count as one plant for the newest of them: for its value, the 100 kW feed-in limit and the size exemptions of § 51. eeg: `Plant::with_threshold_capacity`."

[[extra.terms]]
term = "Ausfallvergütung"
en = "fallback tariff"
text = "A payment of the value less 20 % that plants above 100 kW may fall back to for a limited time, for example when their direct marketer fails (§ 21 Abs. 1, § 53 Abs. 3). eeg: `Plant::fallback_tariff`."

[[extra.terms]]
term = "Bundesnetzagentur"
en = "Federal Network Agency"
text = "The regulator. It publishes the solar values every half year, after the degression, and makes the Festlegungen the EEG leaves to it."

[[extra.terms]]
term = "Clearingstelle EEG|KWKG"
en = "EEG clearing house"
text = "The body that resolves disputes on applying the EEG and publishes recommendations and answers to frequent legal questions. Where the statute is open, eeg follows its reading and says so."

[[extra.terms]]
term = "Degression (Absenkung)"
en = "degression"
text = "The later a solar plant is commissioned, the lower its statutory value: in monthly steps until January 2023, by 1 % on each 1 February and 1 August from 2024 (§ 49). The steps chain unrounded; the result is rounded once to two places."

[[extra.terms]]
term = "Direktvermarktung"
en = "direct marketing"
text = "Selling the electricity on the market, usually through a direct marketer, and receiving the market premium on top. Required above 100 kW."

[[extra.terms]]
term = "Einspeisevergütung"
en = "feed-in tariff"
text = "The fixed payment per kWh for plants up to 100 kW with a statutory value: the value less 0.4 ct/kWh for solar and wind, 0.2 ct/kWh for the others (§ 53 Abs. 1). eeg: `Plant::feed_in_tariff`."

[[extra.terms]]
term = "Fassung"
en = "version of a provision"
text = "The text of a provision as in force on a date. Transition rules keep older plants under older Fassungen, so eeg cites them: § 51 Abs. 1 EEG 2023 (F. 24.02.2025). eeg: `Provision::fassung`."

[[extra.terms]]
term = "Gebotstermin"
en = "bid date"
text = "The deadline of a tender round. For tendered plants it chooses the law together with commissioning: the older regime applies if either date is before the cut. eeg: `Tender::bid`."

[[extra.terms]]
term = "Gütefaktor"
en = "site quality"
text = "The yield of an onshore wind site in percent of the reference yield. § 36h turns it into the correction factor (Korrekturfaktor) an award is multiplied by. eeg: `Plant::with_site_quality`, `SiteQuality`."

[[extra.terms]]
term = "Inbetriebnahme"
en = "commissioning"
text = "The date a plant first produced electricity from renewable energy, ready for operation. It chooses the version of the law, the negative-price rule and the degression step. eeg: `Plant::commissioned`."

[[extra.terms]]
term = "intelligentes Messsystem"
en = "smart meter"
text = "A certified smart metering system. Under the current § 51, plants under 100 kW are exempt until the end of the year one is installed. eeg: `SmartMeter`."

[[extra.terms]]
term = "Jahresmarktwert (JW)"
en = "annual market value"
text = "The year's market value of a technology, published by the TSOs after the year ends. The premium of plants commissioned or awarded from 2023 is computed on it; monthly instalments are provisional. eeg: `Period::Annual`."

[[extra.terms]]
term = "Marktprämie"
en = "market premium"
text = "What a plant in direct marketing receives on top of its market revenue: the value less the market value, never below zero (§ 23a, Anlage 1). eeg: `Plant::market_premium`."

[[extra.terms]]
term = "Mieterstromzuschlag"
en = "tenant-electricity supplement"
text = "A payment per kWh of solar electricity delivered to tenants in the building or its quarter without passing through a grid (§ 21 Abs. 3, § 48a). eeg: `Plant::tenant_supplement`."

[[extra.terms]]
term = "Monatsmarktwert (MW)"
en = "monthly market value"
text = "The month's market value of a technology. The premium of plants commissioned or awarded before 2023 is computed on it. eeg: `Period::Monthly`."

[[extra.terms]]
term = "negativer Spotmarktpreis"
en = "negative spot price"
text = "A negative day-ahead price in the German bidding zone. § 51 sets the value to zero for such periods; which periods count depends on the plant's version. Since delivery 1 October 2025 the day-ahead market trades quarter hours. eeg: `Rule::apply`."

[[extra.terms]]
term = "Südregion"
en = "southern region"
text = "The districts listed in Anlage 5 EEG 2023. Onshore wind awards there are corrected down to a site quality of 50 % instead of 60 %. eeg: `Region::South`."

[[extra.terms]]
term = "Teileinspeisung, Volleinspeisung"
en = "partial and full feed-in"
text = "A building-mounted solar plant either consumes part of its electricity on site, or feeds in all of it after telling the grid operator before commissioning — which earns a higher value (§ 48 Abs. 2a). eeg: `Solar::Building { full_feed_in }`."

[[extra.terms]]
term = "Übertragungsnetzbetreiber (ÜNB)"
en = "transmission system operators (TSOs)"
text = "50Hertz, Amprion, TenneT and TransnetBW. They settle the EEG account and publish market values and, per § 51 version, the periods of negative prices on netztransparenz.de."

[[extra.terms]]
term = "Volllastviertelstunde"
en = "full-load quarter hour"
text = "The unit in which the current § 51a extends the support period of solar plants: half the zeroed quarter hours, used up at a statutory quota per calendar month after the regular end. eeg: `Extension::FullLoadQuarterHours`."

[[extra.terms]]
term = "Zuschlag"
en = "award"
text = "The award in a tender, with the awarded value. Its date decides between the monthly and the annual market value; the bid date alone decides the § 51 version. eeg: `Award`, `Tender::awarded`."
+++

The EEG is German law, and its terms do not translate one to one. eeg's documentation uses the
German term where an English one would be vague, and the API reference carries these terms as
search aliases: search [docs.rs/eeg](https://docs.rs/eeg) for "Marktprämie" or "Gebotstermin".
