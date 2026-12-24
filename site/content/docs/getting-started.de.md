+++
title = "Erste Schritte"
description = "Berechnen Sie mit Rust zuerst die Einspeisevergütung einer Dachanlage. Danach können Sie Marktprämie, negative Preise und Windwerte prüfen."
weight = 20
+++

## Einspeisevergütung für eine Dachanlage berechnen

Installieren Sie eeg und die beiden Crates für Dezimalzahlen in Ihrem Rust-Projekt (Rust 1.85 oder neuer).

```sh
cargo add eeg@0.7 rust_decimal rust_decimal_macros
```

Die Dachanlage im Beispiel erhält **7,70 ct/kWh** Einspeisevergütung.

Die folgenden Ausschnitte setzen eine Funktion mit Rückgabetyp `Result<(), eeg::Error>` voraus. Weitere Typen wie `Price` und `SmartMeter` kommen aus `eeg`.

## Dachanlage anlegen

{{ <snippet file="gs-plant.rs" /> }}

## Wert und Vergütung berechnen

{{ <snippet file="gs-values.rs" /> }}

Bei 9,8 kW liegt die gesamte Leistung in der ersten Stufe. Die [Tariftabelle](@/docs/solar-rates.de.md) zeigt die Werte für andere Größen und Monate.

## Marktprämie bestimmen

Der eingesetzte Marktwert dient als Beispiel. Für die Abrechnung benötigen Sie den veröffentlichten Wert für den richtigen Zeitraum und Energieträger.

{{ <snippet file="gs-premium.rs" /> }}

## Einzelne Viertelstunde prüfen

Für die Dachanlage nehmen wir den Einbau des intelligenten Messsystems im Jahr 2026 an. Ab 2027 greift die Ausnahme nicht mehr. Jetzt genügt ein einzelner Viertelstundenpreis.

{{ <snippet file="gs-quarter-hour.rs" /> }}

Bei einer Stundenregel liefert `zeroes` den Wert `None`. Verwenden Sie dann die gesamte Preisfolge.

## Monat abrechnen

Übergeben Sie Viertelstundenpreise mit einem Tag Vor- und Nachlauf. Schneiden Sie erst die Auswertung auf den Monat zu. Ordnen Sie die Messwerte den gleichen Zeitpunkten zu.

{{ <snippet file="gs-month.rs" /> }}

## Wind an Land

Für eine förderfähige konventionelle Anlage über 50 kW ohne Zuschlag und mit Inbetriebnahme 2025 oder 2026 gibt es einen [gesetzlichen Referenzwert](@/docs/values.de.md).

{{ <snippet file="statutory-wind.rs" /> }}

Bei einer Ausschreibung zählen Zuschlag, Standortgüte und Region.

{{ <snippet file="gs-wind.rs" /> }}

## Einheiten und Zeit

`Price::eur_per_mwh` und `Price::ct_per_kwh` unterscheiden die Einheiten. `QuarterHour::from_unix_seconds` übernimmt UTC-Zeitstempel. `QuarterHour::start_of` beginnt um Mitternacht in Berlin. Bei der Zeitumstellung hat der Tag 92 oder 100 Viertelstunden. Ab dem 1. Oktober 2025 sind die Viertelstundenpreise maßgeblich. Gerundete Stundenwerte können ein anderes Vorzeichen haben.

Mit dem Feature `time` oder `jiff` lassen sich Datum und Viertelstunde in beide Richtungen umwandeln: `try_into()` aus deren Typen, `into()` zurück, etwa `let ende: time::Date = plant.support_end()?.into_value().into();`.
