+++
title = "Einspeisegrenzen und Anschlussleistung"
description = "Wie viel darf die Anlage am Netzanschluss einspeisen? Begrenzung und Fernsteuerung nach § 9 EEG, Anschlussleistung für Freiflächen und Wind nach § 8 EEG 2027."
weight = 35

[extra]
search_title = "Einspeisebegrenzung nach § 9 EEG, Anschlussleistung nach § 8 EEG 2027"

[[extra.faq]]
q = "Wann endet die vorübergehende Begrenzung auf 60 %?"
a = "Mit der ersten erfolgreichen Testung der Steuerung durch den Netzbetreiber. Der Einbau von Messsystem und Steuerungstechnik genügt nicht."

[[extra.faq]]
q = "Mit welcher Leistung wird ein neuer Solarpark nach § 8 EEG 2027 angeschlossen?"
a = "Mit 70 % der installierten Leistung, in kapazitätslimitierten Gebieten mit 50 %. Anlagen mit Gebotstermin oder Inbetriebnahme vor dem 1. Juli 2027 und Dachanlagen sind ausgenommen."
+++

`plant.feed_in_cap(tag)` liefert den maximalen Anteil in Prozent und die Pflicht zur Fernsteuerung. `ratio()` liefert den Faktor, etwa 0,6 für 60 %. Ohne festen Anteil kann weiterhin Fernsteuerung vorgeschrieben sein. Die Auswertung beginnt frühestens am 25. Februar 2025 und nie vor Inbetriebnahme.

## Welche Leistung zählt?

Geben Sie mit `with_cap_group` die zusammenzufassende Solarleistung auf demselben Grundstück oder Gebäude innerhalb von zwölf Monaten an. Für die dauerhafte Grenze von 50 % ab 2027 zählt der Anteil desselben Betreibers. Die Zusammenfassung für Zahlungen nach § 24 ist davon getrennt.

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

## Anlagen ab 2027

Nach § 9 EEG 2027 ([BGBl. 2026 I Nr. 426](https://www.recht.bund.de/bgbl/1/2026/426/VO.html)) gelten für neue Anlagen folgende Grundfälle.

| Leistung | Bis zur erfolgreichen Testung | Danach |
|---|---|---|
| Unter 20 kW | Ohne Direktvermarktung 50 % im zweiten Solarsegment, sonst 60 %. Bei Direktvermarktung keine der beiden Pflichten | Fernsteuerung |
| 20 bis unter 100 kW | Fernsteuerung und ohne Direktvermarktung 60 % | Fernsteuerung |
| Ab 100 kW | Fernsteuerung | Fernsteuerung |

Im zweiten Solarsegment bleiben bei 20 bis unter 100 kW desselben Betreibers dauerhaft 50 % neben der Fernsteuerung bestehen. Dazu gehören insbesondere Dachanlagen. Die 50 % ersetzen hier die 60 %.

{{ <snippet file="caps-2027.rs" /> }}

Der Einbau allein beendet die vorübergehende Begrenzung nicht. Geben Sie den ersten erfolgreichen Test mit `ControlTest::Passed` an. Für zulässige Steckersolargeräte bis 2 kW und 800 VA gelten Ausnahmen. Eine erklärte Nulleinspeisung führt ab dem wirksamen Datum, frühestens ab 2027, auch für ältere Anlagen zu `FeedInCap::ZERO`. Geben Sie sie mit `with_zero_feed_in(erklaert, zurueckgenommen)` an, `None` solange sie gilt. Wer einspeisen will, nimmt sie vorher zurück. Ab diesem Tag gilt wieder die allgemeine Grenze.

## Anschlussleistung nach § 8 EEG 2027

`plant.connection_limit(gebiet)` liefert die Leistung, die eine neue Anlage am Verknüpfungspunkt höchstens einspeisen darf. Nur in diesem Rahmen besteht nach § 8 Abs. 1 der Anspruch auf Anschluss.

| Anlage | Offenes Gebiet | Kapazitätslimitiertes Gebiet |
|---|---|---|
| Solar des ersten Segments (`Solar::Other`), weder Gebot noch Inbetriebnahme vor dem 1. Juli 2027 | 70 % der installierten Leistung | 50 % |
| Wind an Land | 280 W je m² überstrichener Rotorfläche | 245 W je m² |
| Dächer, Gartenanlagen, andere Technologien, Anlagen früherer Fassungen | keine | keine |

{{ <snippet file="connection-limit.rs" /> }}

- **Gebiet.** Der Netzbetreiber weist kapazitätslimitierte Gebiete aus (§ 14 Abs. 1d EnWG). `CapacityLimited` gilt, wenn das Gebiet bei der Bestimmung des Verknüpfungspunkts ausgewiesen war und es noch ist.
- **Wind.** Mit einer BImSchG-Genehmigung vor dem 1. Juli 2027 ist eine Windenergieanlage ausgenommen, wenn Gebotstermin oder Inbetriebnahme vor 2030 liegt. Geben Sie `with_wind_permit` und `with_swept_area` an.
- **Gemeinsamer Verknüpfungspunkt.** Die Grenzen mehrerer Anlagen werden addiert. § 8 Abs. 1 S. 6 begrenzt die gemeinsame Einspeisung.
- **§ 9 gilt daneben.** Eine Vereinbarung nach § 8a kann eine andere Grenze festlegen.

Quelle ist [BGBl. 2026 I Nr. 425](https://www.recht.bund.de/bgbl/1/2026/425/VO.html) (Art. 2). § 8 steht nicht unter dem Genehmigungsvorbehalt des § 104.
