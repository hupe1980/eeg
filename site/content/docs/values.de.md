+++
title = "Werte und Marktprämie"
description = "Vom anzulegenden Wert zur Einspeisevergütung oder Marktprämie für Solar und Wind an Land. Alle Preisangaben in ct/kWh."
weight = 40
+++

## Solar nach Leistungsstufen

Die Inbetriebnahme legt die Tarifperiode fest. Bei einer Dachanlage mit 15 kW und Teileinspeisung vom August 2026 entfallen 10 kW auf 8,10 und 5 kW auf 7,06 ct/kWh. Der gewichtete Wert beträgt (10 × 8,10 + 5 × 7,06) / 15 = 7,7533… ct/kWh. Bei Erweiterungen kann eine frühere Anlage die unteren Stufen bereits belegen.

{{ <snippet file="home-value.rs" /> }}

Die [Solartabellen](@/docs/solar-rates.de.md) reichen bis August 2014 zurück. Seit Februar 2024 sinken die gesetzlichen Ausgangswerte für neue Anlagen halbjährlich um 1 %. Die Berechnung rundet erst am Ende der Absenkungsfolge.

## Wind an Land mit Zuschlag

Nach § 36h wird der Zuschlagswert mit dem Korrekturfaktor für die Standortgüte multipliziert. Zwischen zwei Stützstellen wird linear interpoliert. Geben Sie die Güte in Prozent an, etwa 75 für 75 %. Wie weit die Korrektur nach unten reicht, hängt von der `Region` ab. Nordregion und Mitte-Nord unterscheidet erst die [Vorschau zum EEG 2027](@/docs/eeg-2027.de.md).

{{ <snippet file="values-wind.rs" /> }}

Die Faktoren entsprechen den Stützstellen in § 36h. Unterhalb und oberhalb der Tabelle gilt der jeweilige Randwert. Bei Geboten vor 2029 gilt in der Nordregion die Zeile Mitte-Nord und in Mitte-Nord die Zeile „EEG 2023, elsewhere“ (übriges Bundesgebiet). Die Tabelle verwendet den Dezimalpunkt.

{{ <tables source="values" marker="wind" /> }}

## Gesetzlicher Windwert ohne Zuschlag

Bei förderfähigen konventionellen Anlagen über 50 kW ist der Durchschnitt der jeweils höchsten erfolgreichen Gebote des vorletzten Kalenderjahres maßgeblich. Für 2025 ergibt sich aus den Runden 2023 ein Wert von 7,35 ct/kWh. Für 2026 ergeben drei Runden mit 7,35 und eine mit 7,23 einen Wert von 7,32 ct/kWh. Bei 95 % Standortgüte werden daraus 7,58 ct/kWh.

{{ <snippet file="statutory-wind.rs" /> }}

Prüfen Sie die Anspruchsvoraussetzungen und spätere Standortgutachten selbst. Einen bereits korrigierten Endwert können Sie mit `with_value` angeben. Quellen sind [§ 46](https://www.gesetze-im-internet.de/eeg_2014/__46.html) und die [Bundesnetzagentur](https://www.bundesnetzagentur.de/DE/Fachthemen/ElektrizitaetundGas/ErneuerbareEnergien/EEG_Foerderung/start.html).

## Abzüge und Zuschläge

- Die Einspeisevergütung für Solar und Wind liegt nach § 53 in der Regel 0,4 ct/kWh unter dem anzulegenden Wert. Für andere Energieträger beträgt der Abzug 0,2 ct/kWh. Bei EEG 2014 wird der Abzug vor der Degression berücksichtigt.
- Die Ausfallvergütung für Anlagen über 100 kW beträgt 80 % des Werts. Prüfen Sie die zulässige Bezugsdauer gesondert.
- Der Mieterstromzuschlag gilt für qualifizierte Lieferungen vor Ort. Eine Volleinspeisung schließt ihn aus.

## Welcher Marktwert gilt?

Bei Inbetriebnahme oder Zuschlag vor 2023 gilt grundsätzlich der Monatsmarktwert, sonst der Jahresmarktwert. `market_value_basis()` liefert Zeitraum und Reihe. Die Marktprämie entspricht der positiven Differenz zwischen anzulegendem Wert und Marktwert. Verwenden Sie für die Abrechnung die passende Veröffentlichung der [Übertragungsnetzbetreiber](https://www.netztransparenz.de/). Die Optionen nach § 19 Abs. 3b und 3c sind nicht abgebildet.
