# w12: Analyse des alten Reward-Planers (C++)

Quelle (nur gelesen): `/Volumes/XCSoarCS/OpenSoar/src/Engine/Route/`. SkySight-Treffer wurden nie gelesen
(`RewardField.hpp` und `RewardGridSampler.hpp` enthalten je 1 Treffer, ausgelassen). Zeilenangaben beziehen sich
auf `RewardRoutePlanner.cpp` (1161 Zeilen) bzw. `RewardRoutePlanner.hpp` (746 Zeilen), sofern nichts anderes steht.

## 1. Aufbau und Konstanten (hpp)

| Konstante | Wert | hpp-Zeile |
|---|---|---|
| ALT_BUCKET (Hoehenstufe) | 100 m | 49 |
| MIN_CLIMB (Mindeststeigen fuer Steigkante) | 0,5 m/s | 52 |
| STEP_METRES (Gitterschritt, Flat-Projektion) | 2500 m (wahre Laenge im Kalibrierfall 2446,28 m) | 55 |
| MAX_ALT | 6000 m | 58 |
| MAX_POPS | 2 000 000 | 61 |
| MAX_NODES | 12 000 000 | 70 |
| TIME_BUCKET (Zeitschicht bei use_time) | 120 s | 73 |
| MAX_TIME | 6 h | 88 |

`QuantiseAlt` rundet auf nahestes Vielfaches von 100 (hpp 624), `QuantiseTime` rundet AUF das naechste Vielfache von 120
(hpp 636), `SnapCoord` rastet auf das Gitter (hpp 643). `ClockOf(g)` = Uhrzeitversatz plus exakte verstrichene Zeit
(hpp 651).

## 2. Konstruktor (cpp 22-51)

- `RoutePolars` mit `INT_MAX`-Konfiguration, damit Polaren je Richtung (Wind, Bestgleiten) gelten (cpp 38-44).
- `inv_max_ground_speed = 1/(VMax+Wind)` fuer die A*-Heuristik, nur wenn `use_heuristic` (cpp 48-50). Die Heuristik ist
  Luftlinie durch hoechste Grundgeschwindigkeit (cpp 75-82).
- `best_ld` aus der Polare, `flat_per_m` und Wind in Flat-Einheiten (cpp 60-71) fuer die Winddrift beim Steigen.

## 3. Pruefungen je Kante

- `ClearsTerrain` (cpp 86-115): Abtastung entlang der Kante alle ca. 500 m (`N = flen/res`, mindestens 6, hoechstens 4000),
  lineare Hoehe zwischen Anfang und Ende, Bedingung `alt >= Gelaende + terrain_margin`.
- `ClearsHazard` (cpp 118-145): gleiche Abtastung, `IsBlockedAt(Punkt, Uhrzeit)`. Die Uhrzeit ist die am KANTENENDE
  (`ClockOf(g + t)`, cpp 410), nicht je Abtastpunkt.
- `HasReserve` (cpp 147-157): Luftlinie zum naechsten Landeplatz `<= (Hoehe - Boden) * best_ld`. Es wird KEIN Gitterweg
  gerechnet.
- `FloorAt` (cpp 159-169): `max(Arbeitsboden, Gelaende)`.
- `RiskFactor` (cpp 171-212): Zeitzuschlag `1 + k * low^2 * dist_scale` nahe dem Boden. Nur wenn `risk_k > 0`.
- `Percolates` (cpp 214-264): Zaehlt Steigzellen im Gleitradius (Ringe um den Punkt, hoechstens 12), verlangt Mindestzahl.
  Nur wenn `perc_threshold > 0`.
- `RealEdgeTime` (cpp 266-318): rekonstruiert die echte Zeit ohne Risikozuschlag (fuer das Ergebnis, wenn `risk_k > 0`).
- `AcceptLabel` (cpp 320-347): Dominanz je (x, y, Zeitschicht): Label mit hoeherer Hoehe und kleinerem g (und nicht
  schlechterem Stint-Bit) dominiert. Nur wenn `use_dominance`.

## 4. Kantenerzeugung

### AddCruiseEdges (cpp 349-448)
1. 8 Nachbarn auf dem Gitter plus die DIREKTKANTE zum Ziel von JEDEM Knoten (cpp 443-447). Das ist die wichtigste
   Strukturdifferenz zum neuen Planer (nur 8 Nachbarn).
2. Hoehenverlust (cpp 365-391): `vheight = CalcVHeight(Link)` aus der Wegpolare je Richtung (Wind/Bestgleiten). Ein
   Delfinzuschlag senkt den Verlust: `lift_factor = clamp(Steigen_Mitte/5, 0, 0.8)`, `raw_alt = alt - round(vheight*(1-lift_factor))`
   (cpp 381-385). Anschliessend wird auf 100 m ABGERUNDET (`(raw_alt/100)*100`, cpp 391). Es gibt keine Mindest-Stufe: sehr
   kurze Kanten kosten 0 Stufen, wenn `raw_alt` schon auf der Stufe liegt.
3. `HasReserve(dest)` (cpp 396), `ClearsTerrain` (cpp 398), `IsAchievable` (cpp 403), `CalcTime` als `unsigned` (ganze
   Sekunden, abgeschnitten, cpp 406), `ClearsHazard` bei `ClockOf(g+t)` (cpp 410), optional Perkolation (cpp 421-433) und
   Risikofaktor (cpp 434-435).
4. Zeitschicht des Ziels: `QuantiseTime(g + tc)` nur bei `use_time` (cpp 438). Die Kosten bleiben exakte Sekunden `tc`.

### AddClimbEdge (cpp 451-524)
- Eine Stufe (100 m) je Kante. Rate = `ClimbRateAt(Punkt, Hoehe, Uhr)` mal Konfidenz (cpp 470-474). Bedingung `rate > MIN_CLIMB`
  (cpp 475). Dauer `lround(100/rate)`, mindestens 1 s (cpp 486-488). Optional Rustzeit `climb_setup_s` (nur beim ersten Kreisen
  eines Stints, cpp 490-492) und Winddrift (cpp 504-518).
- Deckel: Zellendecke aus `ceiling` oder MAX_ALT (cpp 458-480). Reserve (cpp 483) und Gefahr am Ort zur Endzeit (cpp 494-497).

### AddWaitEdge (cpp 527-557)
- Nur bei `use_time` und `g < MAX_TIME`. Bedingung `ClimbRateAt > 0` (nicht `> MIN_CLIMB`, cpp 534-538). Dauer immer 120 s.
  Reserve und Gefahr am Ort. Dieser Unterschied (`> 0` gegenueber `>= 0,5` bei Steigkanten) ist eine Unstimmigkeit im Alten:
  Warten ist unter Steigen erlaubt, das fuer eine Steigkante nicht reicht.

## 5. Suche (cpp 560-703)

- `Solve` (cpp 560-591): Cache mit Schluessel aus gerasteten Start- und Zielkoordinaten, Hoehen, Zeitschluessel,
  Ankunftshoehe. Ohne `use_time` ist der Zeitschluessel stundengrob.
- `SolveImpl` (cpp 594-703): Start und Ziel werden auf das Gitter und auf 100 m GERUNDET (cpp 605-608). Start ohne Reserve oder
  in Gefahrzone: sofort keine Loesung (cpp 611-616). A* mit `AStarPriorityValue(tc, Heuristic)`, Abbruch bei MAX_POPS,
  MAX_NODES oder gesetztem Abbruchflag (cpp 625-639, `capped`). Ziel erreicht, wenn Ort gleich Ziel und Hoehe
  `>= goal_min_alt` (cpp 648-654). Ergebniszeit = `g` des Zielknotens (cpp 677), bei Risiko die echte Zeit (cpp 699).

## 6. Aufgaben und Zusatzsucher

- `SolveTask` (cpp 706-760): mehrere Schenkel, jeder startet zur Ankunftsuhr des vorigen, Ankunftsmindesthoehe nur am
  Aufgabenende, Gesamtzeit gegen Budget.
- `PathReward` (cpp 763-779), `ClipRayToField` (cpp 782-832, Halbierung 24 Schritte), `SolveFreeDistance` (cpp 835-1010),
  `SolveBestTriangle` (cpp 1012-1058), `SolveHomeLoop` (cpp 1060-1161): Suchen ueber Peilung/Abstand mit wiederholtem
  `SolveTask`. Diese Zusatzsucher wurden gelesen, aber nicht Zeile fuer Zeile in den Differenztest aufgenommen.

## 7. Unklarheiten und Auffaelligkeiten des Alten (benannt, nicht geraten)

1. Zeit je Kante wird auf ganze Sekunden abgeschnitten (cpp 406): systematisch ca. 0,68 % zu kurz im Kalibrierfall
   (gemessen, Klasse `achs`).
2. Wartekante mit `rate > 0`, Steigkante mit `rate > 0,5` (cpp 537 gegenueber 475). Im Test: 17 Pfade mit Warten ohne Steigen
   `>= 0,5` bei 150 Zeitfaellen (Messwert Klasse `zeit`).
3. Gelaendeabtastung nur alle ca. 500 m (cpp 109): ein Fall mit Gelaendeverletzung im Test (nicht untersucht, ob Abtastung
   oder Rundung der Ursache ist).
4. Reserve als Luftlinie (cpp 134): gemessen nach dem Gitterweg-Pruefer verletzt der alte Planer die Reserve in 76 Faellen
   der Klasse `reserve`. Das ist eine andere Definition, kein Fehler im eigenen Sinn.
5. Der Hoehenverlust ist auf 100 m ABGERUNDET ohne Mindeststufe (cpp 391): lange Folgen kurzer Kanten koennen Hoehe nahezu
   verlieren, ohne dass sie gezaehlt wird. Nicht gemessen als Folge, nur im Code gesehen.
6. `LayeredRewardField.hpp` und `AStar.hpp` (nur 10 neue Zeilen `GetNodeCount`) wurden nur auf die Schnittstelle gelesen.
7. Bei `use_time` gilt die Gefahr nur zur Endzeit der Kante, nicht zeitlich entlang der Kante.

## 8. Funktionsumfang alt gegen neu

| Funktion | Alt (C++) | Neu (Rust, engine_route/src/reward) |
|---|---|---|
| Suchgitter | Flat-Projektion, 2500 m Schritt (2446,28 m wahr) | Meterebene, `gitter_m` |
| Nachbarn | 8 plus Direktkante zum Ziel | 8, keine Direktkante |
| Hoehenverlust | exakt, auf 100 m abgerundet, 0 Stufen moeglich | aufgerundet, mindestens 1 Stufe |
| Fahrt | Bestgleit je Richtung, Wind je Richtung | feste Fahrt, exakter Vorhaltewinkel |
| Delfin (Steigwerte in der Kantenmitte) | ja, bis 80 % weniger Verlust | nein |
| Steigen | 1 Stufe je Kante | Mehrstufenkanten mit einmaligem Zentrierverlust |
| Warten | nur `use_time`, `rate > 0` | nur Stufe D, `rate >= min_steigrate` (seit w12) |
| Gelaende | Abtastung ca. 500 m | Stuetzstellen 0/0,5/1 |
| Gefahr | Abtastung ca. 500 m, Uhr am Kantenende | Stuetzstellen, Zeitfenster der Kante |
| Reserve | Luftlinie zum Landeplatz | rueckwaerts gerechneter Mindestbedarf je Knoten (Gitterweg) |
| Stufen | Schalter Heuristik, Dominanz, Zeit | Stufen A, B, C, D |
| Zeit | 120-s-Schicht nur im Knotenschluessel, exakte Sekunden in den Kosten | Zeitstufe quantisiert die KOSTEN jeder Kante |
| Risikomodell | ja | nein |
| Perkolation | ja | nein |
| Winddrift beim Steigen | ja | nein |
| Rundflug, freie Strecke, Dreieck, Heimschleife | ja | nein |
| Aufgabe mit mehreren Schenkeln | `SolveTask` | nein |
| Steigdecke | je Zelle aus `ceiling`, sonst MAX_ALT 6000 m | global `steigdecke_m` (Vorgabe 3000 m) |
| Konfidenzfeld | ja | ja |
| Steigfeld mit Hoehe (4D) | `ClimbRateAt(Punkt, Hoehe, Uhr)` | `steigrate(Ort, Zeit)`, ohne Hoehe |
| Cache, Abbruchflag | Cache und Atomic | Marke (Abbruch), Speicherzaehler |
