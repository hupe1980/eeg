+++
title = "Einspeisegrenzen nach § 9"
description = "Wie viel Leistung darf die Anlage am Netzanschluss einspeisen? Prüfen Sie Begrenzung und Fernsteuerung getrennt. Beides kann gleichzeitig gelten."
weight = 35
+++

`plant.feed_in_cap(tag)` liefert den maximalen Anteil in Prozent und die Pflicht zur Fernsteuerung. `ratio()` liefert den Faktor, etwa 0,6 für 60 %. Ohne festen Anteil kann weiterhin Fernsteuerung vorgeschrieben sein. Die Auswertung beginnt frühestens am 25. Februar 2025 und nie vor Inbetriebnahme.

## Welche Leistung zählt?

Geben Sie mit `with_cap_group` die zusammenzufassende Solarleistung auf demselben Grundstück oder Gebäude innerhalb von zwölf Monaten an. Für die dauerhafte Grenze der Vorschau zählt der Anteil desselben Betreibers. Die Zusammenfassung für Zahlungen nach § 24 ist davon getrennt.

## Solar von 2012 bis 2022

| Inbetriebnahme | Standortleistung | Bis zum erfolgreichen Steuerungstest |
|---|---|---|
| 2012–2020 | bis 30 kW | 70 % oder Fernsteuerung |
| 01.01.2021–14.09.2022 | bis 25 kW | 70 % oder Fernsteuerung |
| 15.09.2022–31.12.2022 | bis 25 kW | keine der beiden Pflichten |
| Alle drei Zeiträume | oberhalb der jeweiligen Grenze | Fernsteuerung |

Geben Sie bei einem Wahlrecht die tatsächlich gewählte Variante an. Nach erfolgreicher Testung gilt Fernsteuerung.

{{ <snippet file="caps-legacy.rs" /> }}

Bis einschließlich 7 kW kann `LegacyControl::Released(datum)` eine wirksame Aufhebung nach vorheriger Mitteilung an den Netzbetreiber abbilden. Die Aufhebung muss zwischen dem 1. Januar 2023 und dem 25. Februar 2025 erfolgt sein. [§ 100 Abs. 3a](https://www.gesetze-im-internet.de/eeg_2014/__100.html) nennt den Ablauf des letzten Tages. Daher zählt der 25. Februar mit, auch wenn die [Clearingstelle](https://www.clearingstelle-eeg-kwkg.de/haeufige-rechtsfrage/70) verkürzt von „vor“ diesem Tag spricht. Unzulässige Angaben führen zu `InvalidRelease`.

## Anlagen von 2023 bis 2026

Ab 100 kW gilt Fernsteuerung. Zwischen 25 und unter 100 kW gilt ebenfalls Fernsteuerung. Unter 100 kW kommt für Anlagen ab dem 25. Februar 2025 in der Einspeisevergütung oder beim Mieterstromzuschlag eine Begrenzung auf 60 % hinzu. Unter 25 kW gilt bis zur Testung nur diese mögliche Begrenzung. Nach erfolgreicher Testung bleibt die Fernsteuerung. Maßgeblich sind [§ 9](https://www.gesetze-im-internet.de/eeg_2014/__9.html) und § 100 Abs. 3b.

{{ <snippet file="caps-2023.rs" /> }}

## Vorschau ab 2027

Nach [BT-Drs. 21/9691](https://dserver.bundestag.de/btd/21/096/2109691.pdf) gelten für neue Anlagen folgende Grundfälle.

| Leistung | Bis zur erfolgreichen Testung | Danach |
|---|---|---|
| Unter 20 kW | Ohne Direktvermarktung 50 % im zweiten Solarsegment, sonst 60 %. Bei Direktvermarktung keine der beiden Pflichten | Fernsteuerung |
| 20 bis unter 100 kW | Fernsteuerung und ohne Direktvermarktung 60 % | Fernsteuerung |
| Ab 100 kW | Fernsteuerung | Fernsteuerung |

Im zweiten Solarsegment bleiben bei 20 bis unter 100 kW desselben Betreibers dauerhaft 50 % neben der Fernsteuerung bestehen. Dazu gehören insbesondere Dachanlagen. Die 50 % ersetzen hier die 60 %.

{{ <snippet file="caps-2027.rs" /> }}

Der Einbau allein beendet die vorübergehende Begrenzung nicht. Geben Sie den ersten erfolgreichen Test mit `ControlTest::Passed` an. Für zulässige Steckersolargeräte bis 2 kW und 800 VA gelten Ausnahmen. Eine erklärte Nulleinspeisung führt ab dem wirksamen Datum, frühestens ab 2027, auch für ältere Anlagen zu `FeedInCap::ZERO`.
