+++
title = "Sicherheit und Genauigkeit"
description = "Prüfen Sie die Eingaben, den Rechtsstand und das Ergebnis, bevor Sie Beträge in eine Abrechnung übernehmen."
weight = 70
+++

## Vor der Berechnung

Erfassen Sie Leistung, Inbetriebnahme, Vermarktung und Messstatus aus verlässlichen Quellen. Stimmen Sie die Einheit von `Price` mit der Preisquelle ab. Übergeben Sie Zeitreihen lückenlos und chronologisch. Die Bibliothek prüft die Struktur. Die Herkunft der Eingaben verifiziert sie nicht.

## Vor der Auszahlung

1. Prüfen Sie bei jedem Betrag die Fundstellen und `held()`.
2. Klären Sie offene Viertelstunden und fehlende Tatsachen.
3. Bewahren Sie Eingaben, Datenstand und Bibliotheksversion für spätere Korrekturen auf.

Die Berechnung verwendet Dezimalzahlen und meldet Überläufe. Der Kern benötigt weder Netzwerk noch Uhr oder Speicherallokation. Die [Vergleichsdaten](@/docs/scoreboard.de.md) weisen fehlende Preise getrennt aus.

## Fehler melden

Bei fachlichen Abweichungen helfen ein minimales Beispiel, die Vorschrift und ein öffentlicher Beleg. Für vertrauliche Meldungen verwenden Sie den [Sicherheitskontakt](https://github.com/hupe1980/eeg/blob/main/SECURITY.md). Veröffentlichen Sie keine Abrechnungs- oder Kundendaten.
