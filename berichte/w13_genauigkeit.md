# w13: Genauigkeit des Reward-Planers gegen die exakte Loesung

Stand 09.12.2026, Zweig w13. Messung: `vergleich/reward_genau.py` (400 Felder je Klasse, feste Seeds, Klassen wie in `berichte/w12_vergleich.md`),
Rohdaten `/Volumes/Arbeit/bau/tmp/w13_voll.txt`. Fehler = (Zeit Planer - Zeit exakt) / Zeit exakt, ueber die Felder, die beide loesen.
Spalten: Median / p90 / Max in Prozent. "verfehlt" = laut exakt loesbar, vom Planer nicht gefunden. "nurAlt" = der alte Planer findet eine Loesung, der neue nicht.

## 1. Was gebaut wurde

- `engine_route/src/reward/referenz.rs`: exakte Referenz (Pareto-Etiketten Zeit/Hoehe/beste Steigrate, ohne Quantisierung, Zeitlimit, Etikettengrenze).
  Steigen ist "faul": fehlende Hoehe wird erst bei Bedarf zur besten Steigrate aller bisher besuchten Knoten gekauft (Tauschargument:
  frueher gekaufte Hoehe ist nie besser als spaeter an der besten Stelle gekaufte). Dominanz: Zeit <=, Hoehe >=, Rate >=.
- `engine_route/src/reward/planer_exakt.rs`: A* mit denselben Etiketten (Schalter `genau.exakt`), liefert Pfad. Gleich Referenz in 250 Zufallsfeldern x 4 Modellvarianten.
- Hebel a: `genau.zeit_exakt` (Stufe D rechnet Sekunden exakt, nur der Knotenschluessel `floor(g/zeitstufe)` bleibt quantisiert).
- Hebel c: `genau.direktkante` (Kante direkt zum Ziel), Hebel e: `genau.delfin` (Delfin `clamp(rate/5,0,0.8)` wie alt), dazu `genau.reserve_luftlinie` (Reserve `d/gleitzahl` wie alt statt Gitterweg).
- Treiber `drv_reward.rs`: OPT-Zeile `OPT exakt direkt delfin luft zeitexakt`, `MODUS plane|ref`, Hoehen als Float.
- Voreinstellung unveraendert (alle Schalter aus): die Planer-Ergebnisse der 18 Tests aus w11 bleiben. Nur das Parameter-Literal in `reward_w11.rs::basis()` bekam `genau: Genau::default()` (Pflichtfeld der neuen Struktur); keine Erwartung geaendert.

## 2. Fehler je Klasse (Median / p90 / Max in %)

| Klasse | alt | neu vorher (w12, 100 m) | neu vorher 25 m | neu exakt | verfehlt alt / neu-vorher / neu-exakt |
|---|---|---|---|---|---|
| achs | 0,67 / 0,67 / 0,67 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 59 / 0 |
| frei | 0,10 / 0,40 / 0,67 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 61 / 0 |
| wind | 0,29 / 1,06 / 2,11 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 124 / 0 |
| steigen | 12,3 / 23,6 / 48,0 | 11,1 / 18,3 / 68,5 | 4,9 / 7,0 / 46,1 | 0 / 0 / 0 | 0 / 0 / 0 |
| sperr | 13,4 / 20,3 / 38,9 | 10,9 / 16,5 / 45,0 | 5,0 / 6,6 / 40,1 | 0 / 0 / 0 | 1 / 0 / 0 |
| gelaende | 12,1 / 21,7 / 60,4 | 12,4 / 20,8 / 102,6 | 4,8 / 7,1 / 75,8 | 0 / 0 / 0 | 5 / 4 / 0 |
| reserve | 15,8 / 25,9 / 76,7 | 12,8 / 21,6 / 55,0 | 5,8 / 8,5 / 31,0 | 0 / 0 / 0 | 7 / 7 / 0 |
| zeit* | 7,0 / 13,2 / 52,7 | 68,2 / 100 / 164 | 55,4 / 79,1 / 121 | 3,9 / 7,5 / 14,3 (zeit_exakt, 25 m) | 2 / 4 / 3 |
| alles | 13,0 / 21,6 / 52,0 | 13,6 / 24,8 / 71,7 | 5,7 / 10,4 / 46,9 | 0 / 0 / 0 | 4 / 51 / 0 |

Die Spalte "neu exakt" ist der Planer mit `exakt` und dem Modell des neuen Planers (8 Nachbarn, Gitterweg-Reserve, kein Delfin).
"neu vorher" findet in achs/frei/wind/alles viele Loesungen nicht (Spalte verfehlt), weil das Hoehenaufrunden Strecken wegnimmt.
*Klasse zeit: zeitabhaengige Felder. Dort gibt es keine exakte Referenz (siehe Abschnitt 5); als Referenz dient eine Naeherung (`ref_zeit`, feine Zeitdiskretisierung), die Werte sind daher weniger belastbar als die Zeilen oben. Alt-Fehler dort gegen dieselbe Naeherung.

Rechenzeit (Median je Feld, Mikrosekunden): alt 33 / 51 / 63 / 344 / 702 / 1407 / 613 / 331 / 2603; neu exakt 4 / 12 / 13 / 49 / 40 / 75 / 172 / 408 (zeit_exakt) / 441.
Der exakte Planer ist in jeder Klasse schneller als der alte Planer; die Stufenplaner mit 25 m Hoehenstufe sind dagegen 14-16 ms je Feld (12-45x langsamer als alt).

## 3. Zielbedingung des Auftrags

- Fehler(neu) <= Fehler(alt) in Median und p90: mit `exakt` in allen 8 Klassen mit Referenz erfuellt (0 gegen 0,1 bis 15,8 % bei alt). In Klasse zeit nur mit `zeit_exakt` und Hoehenstufe 25 m (3,9 / 7,5 gegen 7,0 / 13,2), mit 100 m nicht (16,4 / 30,5).
- Neu findet jede Loesung, die alt findet: im eigenen Modell ja (verfehlt = 0 in 8 Klassen). Es bleiben "nurAlt"-Faelle: wind 5, sperr 2, reserve 2, alles 71 (neu exakt, Spalte nurAlt der Messung). Mit dem Modell des alten Planers (`exakt_alt`: Direktkante, Delfin, Luftlinie) sind es nur noch wind 2, sperr 2, alles 2 und reserve 0. Diese 6 wurden einzeln geprueft: 4 davon (sperr 111/209, alles 89/167) laufen im alten Planer ueber Pfade ausserhalb des 20x20-Feldes, die ein Feldmodell nicht kennt; wind 122/221 (Wind 6,9 und 13,4 m/s) bleiben unerklaert: der alte Pfad verlaesst das Feld nicht, auch die Referenz im alten Modell findet nichts. Hier liegt entweder ein Modellrest (Richtungsquantisierung, MAX_ALT-Deckel) oder ein Fehler im alten Code vor; nicht geklaert.

## 4. Hebel einzeln (Wirkung und Kosten)

a) Zeitkosten exakt (`zeit_exakt`): Klasse zeit Median 68,2 -> 16,4 % (100 m), 55,4 -> 3,9 % (25 m). Kosten: Zeit gleich (408 us) bei 100 m, 1,1 ms bei 25 m. Zeitstufe 30 s statt 60 s aendert nichts (16,3 %): der Fehler kommt aus der Hoehe, nicht aus der Zeit.
b) Hoehenverlust exakt, Hoehenstufe nur Dominanz: umgesetzt als eigener exakter Planer (Etiketten statt Hoehenstufen). Wirkung: Fehler 10-15 % -> 0. Kosten: keine, er ist 5-15x schneller als die Stufenplaner (100 m) und gleich schnell wie alt oder schneller. Der Stufenplaner behaelt aufgerundeten Verlust (konservativ, nie unzulaessig); die Stufen A-D bleiben unveraendert.
c) Direktkante (`direktkante`): Modellunterschied, kein Fehler. Ohne sie ist die Zeit gegen das alte Modell im Median 5,5 % (frei), 5,7 % (wind), 1,4-4,2 % in den uebrigen Klassen laenger (m_direkt). Kosten ca. +50 % Rechenzeit.
e) Delfin (`delfin`): in den Klassen mit Steigen/Hindernissen 4-6 % Median (m_delfin; Modell des alten Planers), wirkt nur wenn Steigen genutzt wird. Nachgebaut, weil das alte Modell ihn hat, standardmaessig aus; Weglassen ist konservativ (Zeit nie zu kurz).
Reserve Luftlinie (`reserve_luftlinie`): Modell des alten Planers; im Rest der Klassen 0 %, in reserve 0,75 / 3,1 %, in alles 0,74 / 31 % (Max). Standard bleibt Gitterweg (strenger).
d) Bestgleiten je Richtung/Wind: NICHT umgesetzt. Der alte Code wertet MacCready-Bestgleiten fuer 49 Richtungen aus (RoutePolar.hpp 13-17: `ROUTEPOLAR_POINTS`; RoutePolar.cpp 11-40: Berechnung je Richtung; RouteLink.cpp 12-18: `AngleToIndex`; RoutePolars.cpp 18, 52-57, 86: Aufbau der Tabellen und Deckel). Der neue Planer nutzt feste Fahrt. Wirkung von Hebel d zeigen die Klassen frei/wind: alt weicht 0,1-2,1 % vom exakten Modell ab, der Rest ist Richtungsquantisierung. Wegen der Groessenordnung (<= 2 %) und weil feste Fahrt konservativ ist, bleibt es ein bewusstes Modellmerkmal.
f) Rechenzeit: siehe Tabelle oben. Die Hauptursache der 24-29-fachen Langsamkeit von w12 bei 25 m Stufe ist die Zahl der Hoehenstufen (Knoten x Stufe x Zeitstufe), gemessen an den Mikrosekunden der Spalte "neu 25 m". `exakt` ersetzt das Raster durch Pareto-Etiketten und braucht 4-441 us je Feld.

## 5. Nicht erreicht / Grenzen (ehrlich)

- Exakte Referenz nur fuer zeitunabhaengige Felder. Klasse zeit hat nur eine Naeherungsreferenz; "Fehler 0" dort ist nicht belegt, nur 3,9 % Median bei 25 m.
- Mit Hoehenstufe 100 m und Zeitstufen (Stufe D) bleibt der neue Planer in Klasse zeit schlechter als alt (16,4 gegen 7,0 % Median). `exakt` mit Zeitstufen wird abgelehnt (`PlanerFehler::ExaktMitZeit`).
- Steigdecke ist in der Referenz nicht modelliert, Zentrierverlust 0 (in beiden Planern per Test ausgeschaltet beim Vergleich). Beides ist im Planer vorhanden, aber nicht gegen die Referenz bewiesen.
- Hebel d nicht umgesetzt (siehe oben). Zwei Alt-Loesungen (wind 122/221) bleiben unerklaert.
- `exakt` ist Opt-in; die Voreinstellung bleibt der Stufenplaner, damit die 18 Tests aus w11 unveraendert gelten.
- Messreihen laufen nur auf dem lokalen Rechner (C++-Treiber `drv_reward.cpp` liegt nicht im Repo).

## 6. Tests und Gegenversuche

- `engine_route/tests/reward_w13.rs`: 10 Tests (Handrechnungen, Referenz gleich Planer auf 250 Zufallsfeldern x 4 Varianten, exakt nie schlechter als Stufenplaner, Pfadgueltigkeit, Modellschalter monoton, zeit_exakt nie schlechter, Mindeststeigrate). Alle gruen, ebenso die 18 aus w11.
- Gegenversuche `vergleich/mutanten_rust/w13/pruefe.sh`: rot 13 von 13. Zwei waren zunaechst gruen (Testluecke) und wurden durch einen neuen Handtest (`hand_mindeststeigrate`) bzw. einen besser platzierten Mutanten (Kaufzeit im Pfadaufbau statt in der Suche; dort wirkte sie nur auf die Reihenfolge) behoben.
- `cargo clippy --workspace --all-targets -D warnings`: sauber.
