# grz2: Grenzwerte engine_airspace (Warnzeit/-abstand, Hoehen, Referenzen, Klassen, Radien) (04.12.2026)

Anlass: Vorlagen berichte/grz1.md und berichte/mut6.md. Dort wurden echte 1:1-Portfehler ueber Konfigurationswerte jenseits des UI-Bereichs gefunden (bzw. die Unempfindlichkeit der neuen Faelle belegt). Hier dieselbe Frage fuer engine_airspace: Warnzeit, Warnabstand, Quittungszeit, Hoehen/AltitudeReference, Klassen-/Typgrenzen, Kreisradius, entartete Polygone, Schnitt-/Naehefragen an der Grenze.

## Neue Faelle (vergleich/gen_airspace.py, Block "grz2" am Ende, eigener Zufallsstrom)
- Eigener Zufallsstrom `random.Random(70932)`; globaler Strom und cova-Strom (4242) bleiben unberuehrt. Der Block haengt hinter der bisherigen Ausgabe an; Treiberbefehle waren alle vorhanden, es gab keine Treiberaenderung.
- Erste 321499 Zeilen (N=2000) byteweise unveraendert, belegt mit
  `python3 vergleich/gen_airspace.py 2000 > neu.txt; head -n 321499 neu.txt | cmp - alt.txt`
  (alt.txt vor der Aenderung erzeugt: 321499 Zeilen, 48228083 Byte). Gesamt jetzt 324287 Zeilen, also 2788 neue Szenenzeilen (ca. 275 Generatorzeilen).
- Abschnitt A: Kreisradius fest 0, -0.0, 5e-324, 1e-300, +-1, +-1e9, +-1e11; je Kreis optimise, info, bbox, clr, inside/insideac, closest (auch im Zentrum), isect (durch und tangential), qrange, qinside, qinsideac, qint, vint, predchk, alt sowie setgl/setfl/setfls/setacts und erneutes info/alt.
- Abschnitt B: Polygone mit 3 Punkten (Dreieck), geschlossen (4. Punkt = 1. Punkt), kollinear, dreifach gleicher Punkt, zwei gleiche Punkte, Mikro-Dreieck (1e-12 Grad), 1-Grad-Dreieck, konvex-Flag 0 und 1; je optimise und alle Abfragen aus A.
- Abschnitt C: AltitudeReference 0/1/2 kreuzweise mit Hoehen 0, -0.0, +-1e9, +-1e300, 1e-300, 5e-324, +-1000 jeweils in altitude/flight_level/altitude_above_terrain (auch gemischt); je info, alt mit Grenzmargin, insideac, setgl (auch 1e300/1e-300), setfl (auch 1e-300), erneutes info/alt, setgls 0..3. Zusaetzlich alle Referenzpaare AGL/MSL/STD als Basis/Top. `msort` an den Grenzen der drei Referenzzahlen.
- Abschnitt D: alle Klassen 0..46 und alle Typen 0..46 (Typen mit Klasse UNCLASSIFIED, damit GetClassOrType den Typ nutzt), auch 255/0/1/2/6/100/101 als days; je info, filter (Klasse 47 = Filter aus, sowie 0/1/46/2/18), predchk, inside.
- Abschnitt E: Warnzeit 0, 1, 10, 25, 26, 30, 60, UINT_MAX; Warnabstand 0, 1, 1000, UINT_MAX; Quittungszeit 0, 1, 30, UINT_MAX; Klassenbits alle an/aus/alternierend/einzeln/gestreut; `warn` mit ptg/ptf 0, -0.0, 26, +-1e9, ungueltiger Polare, sowie u/ack/ackw/acki/ackd/acka/clear/cfg/ptg/ptf/rst/pol/gcfg/gproj/gnew in den Operationen. Zusaetzlich 40 gestreute Warnszenen.
- Abschnitt F: 30 Szenen sync (Radius 0..1e11), filter (Klassen 0..47, Typen inkl. 47), soonest (Hoehen +-1e9, Zeit 0..1e9), isort (Punkte +-1e9, 0..5 Punkte), qrange an der Grenze.
- Abschnitt G: 20 Szenen pgen/pvert/phor mit Leistungswerten 0, -0.0, +-1e-3, +-1, +-1e9 und Distanzen/Hoehen +-1e9; globale Konfiguration setfls (auch 1e-300/1e300), setacts (0..255), info/alt/qall.

## Nicht aufgenommene Eingaben (Original bricht ab oder ist UB)
- Klassen/Typen >=47 im Warnfilter: `AirspaceWarningConfig.hpp:33` `assert((unsigned)cls < AIRSPACECLASSCOUNT)`. (Klasse 47 als Filter-Aus-Sentinel im Treiber ist davon ausgenommen.)
- Polygone mit <3 Punkten: `AirspacePolygon.cpp:13` `assert(pts.size() >= 3)`; ebenso :32/:40.
- Radius >=1e12: `ProjectRangeFloat` rechnet `EarthDistanceToAngle(range).Native() * 57296` und `iround` castet per `(int)lround` (`Math/Util.hpp:15`). Ab ca. 2.4e11 m ueberschreitet das Ergebnis INT_MAX, der Cast ist dann Undefined Behavior. Gemessen: `qrange` mit Radius 1e12 lieferte C++ `qrange 1 20`, Rust `qrange 0`; deshalb auf 1e11 begrenzt. Das ist kein definiertes Vergleichsziel (Regel: UB nie nachbilden).
- Radius >=1e20: Referenz-Treiber terminiert nicht (Zeitlimit, exit 124), daher ausgeschlossen.
- AltitudeReference ausserhalb 0..2: der Parser setzt ausschliesslich AGL/MSL/STD (`AirspaceParser.cpp:415-464`), ist also nicht erreichbar.
- Weitere Original-Asserts, die durch die gewaehlten Werte nicht verletzt werden: `AbstractAirspace.cpp:150` (distance>=0), `AirspaceWarningManager.cpp:113` (warnings.empty()), `SoonestAirspace.cpp:36` (closest.IsValid()), `AirspaceAircraftPerformance.hpp:71/111/112/113` (polar.IsValid/IsOk/IsAchievable), `GlidePolar.cpp:41` (bugs>0), `Math.cpp:74` (loc2.IsValid in IntermediatePoint).

## Ergebnis: kein endlicher 1:1-Portfehler gefunden
- Baseline vor der Aenderung: `./vergleich/vergleich.sh airspace 2000` = 0 Abweichungen, 321499 Zeilen.
- Nach dem neuen Block: 0 Abweichungen, 324287 Zeilen (2788 neu). Alle Befehle bitgleich, keine Panics, keine Abbrueche.
- Es gab keinen Portfehler zu beheben; der neue Block ist trotzdem wirksam (Gegenversuch unten).

## Gegenversuch / Empfindlichkeit der neuen Faelle
Mutante in `engine_airspace/src/altitude.rs`: `is_terrain` von `altitude_above_terrain <= 0.0` auf `< 0.0` geaendert. Das trifft exakt die GND-Grenze AGL mit Hoehe 0.0/-0.0, die der alte Generator nicht gezielt erzeugt, der neue Block schon.
- mit Mutante, neuer Block allein (nur die 2788 neuen Zeilen): 16 Abweichungen (alt 3, insideac 1, info 12).
- mit Mutante, gesamter Generator: `SUMME Abweichungen: 1734` (alt 57, icept 249, iceptto 47, info 855, soonest 64, vint 416, warn 45, insideac 1).
- zurueckgebaut, `cargo build --release -q -p engine_airspace --bin drv_airspace`: neuer Block allein wieder 0, `vergleich.sh airspace 2000` wieder `SUMME Abweichungen: 0` und `git diff engine_airspace/src/altitude.rs` leer.
Die neuen Zeilen sind also nicht wirkungslos.

## Reproduktion
```
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
python3 vergleich/gen_airspace.py 2000 > /tmp/neu.txt
head -n 321499 /tmp/neu.txt | cmp - /tmp/alt.txt          # alt.txt vor der Aenderung
cargo build --release -p engine_airspace --bin drv_airspace
nice -n 5 ./vergleich/vergleich.sh airspace 2000           # SUMME 0, 324287 Zeilen
```

## Nicht gelaufen
- `mac_gesamt.sh` wurde fuer diesen Block nicht gefahren; die Aenderung betrifft ausschliesslich `vergleich/gen_airspace.py` (kein Portcode). Fruehere Gesamtlaeufe (mut6/grz1) sind unberuehrt.
