# w12: Vergleich alter C++-Reward-Planer gegen neuen Rust-Planer (Stufe D, alle Stufen im Treiber)

Alle Zahlen stammen aus Laeufen mit `vergleich/reward_vergleich.py` (N = 400 Zufallsfelder je Klasse, feste Seeds,
Raster 20 x 20). Rohausgabe: `/Volumes/Arbeit/bau/tmp/w12_n400b.txt` bzw. `.json` (nicht Teil der Lieferung).
Treiber: `vergleich/drv_reward.cpp` (alt, ruft die unveraenderte Quelle per `#include`), `engine_route/src/bin/drv_reward.rs` (neu).
Kalibrierung aus dem alten Planer gelesen: Gitter 2446,2789 m, Fahrt 44,1781 m/s, Gleitzahl 39,0181.
Der neue Planer lief mit Hoehenstufe 100 m (wie alt) und 25 m. Toleranz fuer "gleich": `max(2 s, 1 %)`.

## 1. Ergebnis je Testklasse (Hoehenstufe 100 m)

Spalten: beide loesbar / nur alt / nur neu / keiner; Zeitabweichung neu gegen alt (Betrag, relativ) Median, p90, Max;
"neu schlechter" heisst: Zeit mehr als Toleranz laenger als alt.

| Klasse | beide | nur alt | nur neu | keiner | gleich | neu besser | neu schlechter | Median % | p90 % | Max % |
|---|---|---|---|---|---|---|---|---|---|---|
| achs (gerade Achse) | 324 | 59 | 0 | 17 | 324 | 0 | 0 | 0,68 | 0,68 | 0,68 |
| frei | 339 | 61 | 0 | 0 | 38 | 0 | 301 | 5,71 | 8,10 | 8,41 |
| wind | 251 | 129 | 0 | 20 | 17 | 0 | 234 | 6,84 | 9,52 | 12,17 |
| steigen | 400 | 0 | 0 | 0 | 16 | 0 | 384 | 11,36 | 19,14 | 68,78 |
| sperr (Gefahr) | 396 | 2 | 0 | 2 | 127 | 0 | 269 | 4,79 | 15,25 | 112,21 |
| gelaende | 391 | 0 | 0 | 9 | 17 | 0 | 374 | 9,21 | 17,37 | 36,44 |
| reserve | 350 | 6 | 4 | 40 | 12 | 3 | 335 | 11,24 | 17,52 | 39,61 |
| zeit | 247 | 23 | 0 | 130 | 0 | 0 | 247 | 74,33 | 123,35 | 206,91 |
| alles | 262 | 120 | 0 | 18 | 31 | 0 | 231 | 9,10 | 26,80 | 87,46 |

Hoehenstufe 25 m (gleiche Felder):

| Klasse | beide | nur alt | nur neu | keiner | neu besser | gleich | neu schlechter | Median % | p90 % | Max % |
|---|---|---|---|---|---|---|---|---|---|---|
| achs | 367 | 16 | 0 | 17 | 0 | 367 | 0 | 0,68 | 0,68 | 0,68 |
| frei | 385 | 15 | 0 | 0 | 0 | 45 | 340 | 5,81 | 8,10 | 8,41 |
| wind | 352 | 28 | 0 | 20 | 0 | 26 | 326 | 6,41 | 9,40 | 12,17 |
| steigen | 400 | 0 | 0 | 0 | 21 | 42 | 337 | 5,32 | 10,42 | 46,29 |
| sperr | 396 | 2 | 0 | 2 | 174 | 65 | 157 | 3,23 | 8,13 | 105,08 |
| gelaende | 391 | 0 | 2 | 7 | 76 | 61 | 254 | 3,44 | 8,28 | 27,90 |
| reserve | 351 | 5 | 4 | 40 | 45 | 37 | 269 | 4,30 | 9,07 | 22,81 |
| zeit | 248 | 22 | 0 | 130 | 1 | 0 | 247 | 58,71 | 102,76 | 176,21 |
| alles | 288 | 94 | 0 | 18 | 85 | 45 | 158 | 3,74 | 12,63 | 66,77 |

Erfolgsquote alt / neu (100 m): achs 0,96/0,81; frei 1,00/0,85; wind 0,95/0,63; steigen 1,00/1,00; sperr 0,99/0,99;
gelaende 0,98/0,98; reserve 0,89/0,89; zeit 0,68/0,62; alles 0,95/0,66. Mit 25 m: achs 0,92, frei 0,96, wind 0,88, alles 0,72.

Rechenzeit (Median, Mikrosekunden) alt / neu bei 100 m: achs 33/13, frei 46/20, wind 61/26, steigen 343/628, sperr 714/545,
gelaende 1403/677, reserve 607/574, zeit 333/397, alles 2640/315. Bei 25 m wird der neue Planer in den Klassen mit Steigen,
Gefahr, Gelaende und Reserve etwa 24 bis 29 mal langsamer als bei 100 m (z. B. steigen 14 893 us, sperr 15 729 us, gelaende 16 113 us).
Expandierte Knoten (Median) alt / neu (100 m): achs 59/9, frei 92/30, steigen 587/275, sperr 617/251, alles 972/118.

Unabhaengiger Pruefer (im Python-Auswerter, rechnet die Pfade beider Planer nach, getrennt von beiden Planern):
Verletzungen bei 100 m: alt: Gelaende 1 Fall (Klasse gelaende), Reserve 76 Faelle (Klasse reserve, nach dem Gitterwegmass des
neuen Planers), Warten ohne nutzbares Steigen 17 Faelle und Gefahr 3 Faelle (Klasse zeit); neu: keine in allen Klassen.
Auch bei 25 m hat der neue Planer keine Verletzung (ein erster Lauf zeigte 314 Reserve-Verletzungen; Ursache war ein Fehler im Pruefer, der
fest 100 m je Kante annahm; behoben, Pruefer nimmt jetzt die Hoehenstufe des jeweiligen Laufs).

## 2. Was vor und nach dem Fix gemessen wurde

Der Vergleich deckte einen klaren Fehler im neuen Planer auf: die Wartekante hielt die Hoehe auch ohne nutzbares Steigen.
Vorher (Klasse zeit, N = 400): beide 270, nur alt 0, nur neu 128, keiner 2. Das heisst, der neue Planer fand in 128
Faellen Loesungen, die der alte nicht fand, weil er in Gebieten ohne Aufwind beliebig lange "wartete".
Nachher (Aenderung in `engine_route/src/reward/planer.rs`): beide 247, nur alt 23, nur neu 0, keiner 130.
Die Faelle ohne Loesung stiegen, weil Warten nur noch bei `rate >= min_steigrate` zulaessig ist.

Zweite Korrektur desselben Typs (gefunden beim Abgleich der Referenz `optimal_stufe_d_gegen_schichtreferenz`, Seed 1043):
Eine Mehrstufen-Steigkante pruefte das Steigen nur am Anfang; sie konnte ueber das Ende des Aufwinds hinaus laufen. Jetzt
muss das Steigen auch im letzten Zeitschritt der Kante nutzbar sein. Dann stimmen die langsame Referenz (Schichtverfahren) und
der Planer in allen 160 Faellen der Stufe D wieder ueberein.

## 3. Tests und Gegenversuche

- Neuer Test `warten_nur_im_steigen_w12` (rot ohne den Fix). Der Test `stufe_d_wartet_auf_freigabe_und_steigen` wurde auf
  die neue Regel umgebaut. Die Referenz in `reward_w11.rs` kennt dieselben zwei Regeln (`rate_bei`, Pruefung am Kantenende).
- Gesamt `cargo test --offline -p engine_route`: alle gruen (Reward-Test: 18 Tests).
- Gegenversuche `vergleich/mutanten_rust/w11/pruefe.sh`: 14 von 14 Mutanten rot. Neu: `warten_ohne_steigen` (rot in 2 Tests),
  `steigen_ende_ungeprueft` (rot in 1 Test). `warten_abgeschaltet.patch` wurde an den geaenderten Code angepasst (rot in 2 Tests).
- Zuordnung "Der Test wird ohne die Aenderung rot": Der Mutant `warten_ohne_steigen` ist der alte Fehler und liess
  `warten_nur_im_steigen_w12` rot werden.

## 4. Klassifikation der Abweichungen

Jede Zeile nennt Beleg und Herkunft. "Messung" heisst: aus den obigen Zahlen; "Code" heisst: im Quelltext gesehen, nicht
einzeln gemessen.

| Nr | Abweichung | Klasse | Beleg |
|---|---|---|---|
| 1 | Warten ohne nutzbares Steigen im neuen Planer | Fehler neu, behoben | Messung (Klasse zeit 128 nur-neu auf 0) |
| 2 | Mehrstufen-Steigkante lief ueber das Ende des Aufwinds | Fehler neu, behoben | Referenz Seed 1043, Mutant steigen_ende_ungeprueft rot |
| 3 | Alt wartet bei `rate > 0`, Steigkante verlangt `> 0,5` | Fehler alt | Messung: 17 Pfade ohne nutzbares Steigen (zeit); Code cpp 537 gegen 475 |
| 4 | Alt schneidet die Kantenzeit auf ganze Sekunden ab | Fehler alt (klein) | Messung: Klasse achs konstant 0,68 % |
| 5 | Alt: 1 Pfad mit Gelaendeverletzung bei 500-m-Abtastung | Fehler alt (klein) | Messung 1 von 400 (Ursache nicht untersucht) |
| 6 | Reserve: alt Luftlinie, neu Gitterweg | bewusst anders | Messung: alt 76 Verletzungen nach dem Gitterwegmass, neu 0 (100 m und 25 m) |
| 7 | Keine Direktkante zum Ziel im neuen Planer | bewusst anders, Schwaeche | Messung: nur-alt 59/61/129/120 (achs/frei/wind/alles); mit 25 m nur noch 16/15/28/94 |
| 8 | Hoehenverlust neu aufgerundet (mind. 1 Stufe), alt abgerundet | bewusst anders (konservativ) | Messung: mit 25 m statt 100 m Median 11,4 auf 5,3 % (steigen), 9,1 auf 3,7 % (alles) |
| 9 | Fahrt: neu fest, alt Bestgleiten je Richtung/Wind | bewusst anders | Messung: Klasse wind Median 6,84 % gegenueber frei 5,71 % |
| 10 | Delfin (Steigwerte in der Mitte senken den Verlust) nur alt | Funktion fehlt neu | Merkmal "delfin" in 117 von 262 `alles`-Faellen nur alt |
| 11 | Zeitkosten: neu rundet JEDE Kante auf die Zeitstufe auf | Schwaeche neu | Messung (Abschnitt 5) |
| 12 | Neu: Mindeststeigrate bindet auch das Warten, alt nicht | bewusst anders | Messung: nur-alt 10 auf 2 bei Mindeststeigrate 0,001 (150 Zeitfaelle) |

## 5. Messung der Zeitquantisierung (Klasse zeit, 150 Faelle, Hoehenstufe 100 m)

Die Klasse `zeit` hat Median 74 % Abweichung. Zwei Schalter im Treiber (`ZS`, `MINSTEIG`, nur fuer Diagnose) trennen die Ursachen:

| Neu: Zeitstufe | Median % | p90 % | Max % |
|---|---|---|---|
| 120 s (Vorgabe, wie alt) | 69,84 | 118,71 | 197,87 |
| 60 s | 40,99 | 70,21 | 118,39 |
| 30 s | 27,93 | 48,54 | 83,91 |
| 10 s | 23,67 | 42,86 | 72,41 |

Mit Mindeststeigrate 0,001 statt 0,5: nur-alt 10 auf 2 Faelle, Median 64,08 %.
Ergebnis: der groesste Teil der Zeitabweichung kommt aus der Aufrundung jeder Kante auf die Zeitstufe (der alte Planer
quantisiert nur den Knotenschluessel, nicht die Kosten). Der Rest (ca. 24 % bei 10 s) bleibt durch die uebrigen Punkte
(Direktkante, Hoehenstufe, feste Fahrt) und das Warten.

## 6. Fazit nur aus den Zahlen

- Auf der geraden Achse unterscheiden sich beide genau um 0,68 % (alt kuerzer): das ist das Abschneiden auf ganze Sekunden.
  Alle uebrigen Unterschiede stammen aus Modellunterschieden, nicht aus Streuung.
- Der neue Planer ist nie besser als alt, ausser bei Hoehenstufe 25 m (neu besser: sperr 174, gelaende 76, reserve 45, alles 85
  von 400) und in 3 Reservefaellen bei 100 m. Bei 100 m ist er in den Klassen ausser achs in 67 bis 96 % der Faelle laenger als alt (Median 4,8 bis 11,4 %,
  ausser der Klasse zeit mit 74 %).
- Nur-alt-Faelle in der Klasse `alles` (100 m): 120 von 400. Bei 25 m: 94. Sie kommen vor allem aus der fehlenden Direktkante
  zum Ziel und der Aufrundung des Hoehenverlusts.
- Gefaehrdungsverletzungen: neu keine; alt 3 (zeit) und 1 Gelaende. Unter den harten Sicherheitsbedingungen ist der neue Planer
  in diesen Tests sauber.
- Rechenzeit (Median): bei 100 m ist der neue Planer in achs/frei/wind 2,3 bis 2,5 mal schneller, in gelaende 2 mal, in `alles`
  8,4 mal (315 gegen 2640 us), aber in `steigen` 1,8 mal und in `zeit` 1,2 mal langsamer. Bei 25 m wird er in den Klassen mit
  Steigen, Gefahr, Gelaende, Reserve und in `alles` etwa 22 bis 29 mal langsamer als bei 100 m, in `zeit` 2 mal.

## 7. Empfehlungen (aus den Zahlen abgeleitet, nicht umgesetzt)

1. Direktkante zum Ziel von jedem Knoten ergaenzen (Punkt 7): senkt die Zahl der Faelle, in denen nur alt eine Loesung findet.
2. Stufe D: Zeitkosten nicht je Kante aufrunden, sondern exakt fuehren und nur den Knotenschluessel quantisieren (Punkt 11).
3. Hoehenstufe 25 m statt 100 m nur mit einer schnelleren Suche, weil die Rechenzeit stark steigt.
4. Delfin (Punkt 10) bewusst entscheiden: weglassen oder nachbauen.

## 8. Offene Punkte und Grenzen (ungeprueft)

- Der Pruefer fuer `reserve` rechnet nach dem Gitterwegmass des neuen Planers (nur ohne Wind und ohne Gelaende). Er ist fuer den
  alten Planer (Luftlinie) nicht das eigene Mass. Eine zweite Pruefung nach Luftlinie wurde nicht ausgefuehrt.
- Die Zusatzsucher (`SolveFreeDistance`, `SolveBestTriangle`, `SolveHomeLoop`, `SolveTask`) wurden nicht differenzgetestet; der
  neue Planer hat dafuer kein Gegenstueck.
- `RiskFactor`, `Percolates`, Winddrift beim Steigen und `climb_setup_s` sind im Differenztest abgeschaltet (Parameter 0).
- Der Treiber nutzt ein 20 x 20 Feld mit Handwerten (Klassen), keine echten Wetterfelder.
- Die CI hat noch keine `gen_reward.py` und keine Toleranzdatei fuer `reward`; der Vergleich laeuft lokal ueber
  `reward_vergleich.py` (siehe `vorab.sh`-Ergebnis in der Rueckmeldung).
