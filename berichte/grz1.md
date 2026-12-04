# grz1: Grenzwerte engine_glide (GlidePolar, MacCready, Bugs/Ballast, Sicherheitshoehen) (04.12.2026)

Anlass: Vorlage berichte/mut6.md. Dort wurde ein echter 1:1-Portfehler ueber Konfigurationswerte jenseits des UI-Bereichs gefunden. Hier dieselbe Frage fuer engine_glide: GlideSettings/GlidePolar, MacCready, Sicherheits-MC, Bugs, Ballast, Sicherheitshoehen.

## Neue Faelle (vergleich/gen_engine_glide.py, Block "grz1" am Ende, eigener Zufallsstrom)
- Eigener Zufallsstrom `random.Random(70931)`, der globale Strom und der cova-Strom (4242) bleiben unberuehrt. Die strukturierten Grenzfaelle sind fest, dazu 20 gestreute Grenzkombinationen je Befehl (glidestate, maccready, gluestate, tasksolution, glidepolar) aus rnd3.
- Der Block haengt hinter der bisherigen `fixed`-Liste an, daher sind die ersten 59019 Zeilen (N=2000) byteweise unveraendert. Belegt mit
  `python3 vergleich/gen_engine_glide.py 2000 > neu.txt; head -n 59019 neu.txt | cmp - alt.txt` (alt.txt vor der Aenderung erzeugt).
  Gesamt jetzt 59361 Zeilen, also 342 neue Szenenzeilen.
- Grenzwerte je Funktion, soweit das Original nicht abbricht:
  - GlidePolar: MC 0, -0.0, 1e-300, 5.2 (MAX_MACCREADY), 5.3, 10 (UI-Grenze), 1e9; Bugs 1, 0.999999, 1e-9, 1e-300; Ballast 0/-0.0/1/40/1e9/1e300 mit Vmax 75 bzw. 1e9/1e300; Cruise-Effizienz 0, -0.0, -1, 0.5, +-1e9; SetMC 0/-0.0/5.2/10/1e9; Sinkrate bei v 0/-0.0/-1/1e9/1e300 und Lastfaktor n 0/1/-1/1e9; Best-Glide-Ratio-Speed bei Headwind 0/-0.0/+-1/+-10.
  - GetRiskMC: height_fraction und risk_gamma je 0, -0.0, 0.1, 0.9, 1.0, -1.0, 1e9, 2.0 (Vollkreuz).
  - GetNextLegEqThermal und SpeedToFly an den Grenzen.
  - GlidePolar-Masse/Ballast: Wing 0/-0.0/-1/1/1e9; Referenzmasse 1e-300/1/300/1e300; Ballast-Ratio 0/-0.0/-1/1/1e9; Litres 0/-0.0/1/1e9/1e300; Empty-Mass -0.0/0/1e-300/1e300; entartete Polare (0,0,0) und (-1,1,0,...).
  - PolarCoefficients: drei regulaere und entartete/negative/1e9-Kombinationen (From3VW/From2VW/Invalid).
  - Sicherheitshoehen: glidestate htarget/alt in 0, -0.0, +-1e9 und gemischt; gluestate (GlideState::Remaining) min_h/Gelaendehoehe/alt in 0, -0.0, -1, 1000, 1001, +-1e9; tasksolution Zielhoehe/alt +-1e9; tasksolution2 elev/min_h/alt an der Grenze 1000/1001; glideadd (GlideResult::Add) gestaffelte min_arrival_altitude 0/-0.0/100/200/1000/1001/1e9 und Distanzen 0/-0.0/1000/1e9.
  - MacCready::Solve: MC 0/-0.0/1e-300/5.2/10/1e9, Bugs 1/0.999999/1e-9/1e-300.
  - glidex: Risiko-MC-Kreuz, g_load 0/-0.0/-1/1/1e9, sowie der Ungueltig-Polar-Pfad (inv=1) mit 1e9/1e300-Konfigurationen.
  - glidemisc2: SetVMax 75/1e9/1e300, SetMC 0/-0.0/-1/-1e9/1e9, SetInvalid-Pfad.

## Nicht aufgenommene Eingaben (Original bricht ab)
Diese Werte sind im Original Vorbedingungs-Asserts und daher kein definiertes Vergleichsziel:
- `GlidePolar::Update` `assert(bugs > 0)` (GlidePolar.cpp:41); `SetBugs` `0 < clean <= 1` (:73).
- `SetBallast`/`SetBallastLitres` `assert(bal >= 0)` (:79/:85).
- `GetVMin`/`GetSMin`/`GetVMax`/`GetSMax`/`GetVBestLD`/`GetSBestLD`/`GetBestLD` `assert(IsValid())` (GlidePolar.hpp:138/148/163/190/...); `Update` `assert(polar.IsValid())` (GlidePolar.cpp:55); `SpeedToFly` `assert(IsValid())` (:309).
- `UpdateBestLD` `assert(mc >= 0)` (GlidePolar.cpp:176): negatives MC ist ausgeschlossen.
- `GlideState::Remaining` `assert(aircraft.location.IsValid())` (GlueGlideState.cpp:20).
- `GlideSolutionRemaining` `assert(location.IsValid())`/`assert(target.IsValid())` (TaskSolution.cpp:22/23).
- `GlideResult::Add` die beiden Sicherheitshoehen-Asserts (GlideResult.cpp:69/89) werden durch die gewaehlten gestaffelten Hoehen nicht verletzt.
- Nur so bleibt `vergleich.sh` bei 0; die Grenzwerte 0, -0.0, +-1, UI-Grenzen, +-1e9, 1e300 sind dagegen alle enthalten.

## Ergebnis: kein endlicher 1:1-Portfehler gefunden
- Baseline vor der Aenderung: `./vergleich/vergleich.sh engine_glide 2000` = 0 Abweichungen, 59019 Zeilen.
- Nach dem neuen Block: 0 Abweichungen, 59361 Zeilen (davon 342 neu).
- Zusaetzlich ausserhalb des Generators geprueft (nicht committet):
  - strukturierte Grenzfall-Sonde: 0 Abbrueche, 0 Abweichungen.
  - Zufalls-Grenzfalllauf (eigener Seed, 2920 + 650 Zeilen, inkl. Add/Sicherheitshoehen): 0 Abweichungen, 0 Panics; alle 195 Abbrueche sind die oben genannten Original-Asserts.
  - reiner Grenzwertlauf ueber alle 12 Treiberbefehle (20000 Zeilen aus {0,-0.0,+-1,+-0.5,+-1e9,+-1e300,+-pi,...,75,90,300,1000,5.2,10}): 13062 Original-Abbrueche, 0 Abweichungen bei allen uebrigen.
  - Grenzfalllauf mit mc=0 (OptimiseGlide) und Wind bis +-200, Hoehendifferenzen bis +-1e9: 41 Original-Abbrueche, 0 Abweichungen.

## Gegenversuch / Empfindlichkeit der neuen Faelle
Da es keinen Portfehler zu beheben gab, wurde die Wirksamkeit des neuen Blocks belegt: in `glide_polar.rs:350` `risk_gamma > up_limit` zu `>=` mutiert (wirkt nur bei exakt risk_gamma = 0.9, das der alte Generator nie exakt trifft, der neue Block schon).
- mit Mutante: `SUMME Abweichungen: 42` (glidepolar 1, glidex 41).
- zurueckgebaut (`git diff` der Datei leer), neu gebaut: `SUMME Abweichungen: 0`.
Die 342 neuen Zeilen sind also nicht wirkungslos.

## Bekannte, nicht aufgenommene Nicht-Endlich-Abweichung
Bei MC = +Inf und Sicherheitshoehe (min_h) = +Inf (nicht ueber das Profil erreichbar, MC ist auf 0..10 begrenzt) unterscheidet sich das Vorzeichen der NaN in `GlideResult::time_elapsed`: C++ `fff8000000000000`, Rust `7ff8000000000000`. Beides ist NaN ohne Zahlenwert; die Differenz entsteht aus der Reihenfolge der Inf/0-Operationen in `SolveCruise` (Zeitdrift) und ist kein Verhaltensunterschied. +Inf/NaN sind nicht Teil der geforderten Grenzwerte (0, -0.0, +-1, +-1e9), daher nicht im Block; hier nur dokumentiert, damit es nicht als uebersehen gilt.

## Reproduktion
```
python3 vergleich/gen_engine_glide.py 2000 > /Volumes/Arbeit/bau/tmp/neu.txt
head -n 59019 /Volumes/Arbeit/bau/tmp/neu.txt | cmp - /Volumes/Arbeit/bau/tmp/alt.txt
./vergleich/vergleich.sh engine_glide 2000     # SUMME Abweichungen: 0, 59361 Zeilen
```

## Fazit
Der engine_glide-Port stimmt auf allen geforderten endlichen Grenzwerten bitgleich mit dem Original. Ein echter 1:1-Portfehler wurde nicht gefunden; die einzige beobachtete Abweichung betrifft das NaN-Vorzeichen bei nicht-endlichen Eingaben ausserhalb des UI-/Profilbereichs.
