# k1b: Luecken aus dem Widerlegerbericht (05.12.2026, Zweig k1)

## Nachweis: alle drei k1-Vergleiche, 2000 Faelle
- k1_filter: SUMME Abweichungen 0 (2000 Zeilen)
- k1_wind:   SUMME Abweichungen 0 (2000 Zeilen, darunter Listenfaelle und Langfaelle)
- k1_flug:   SUMME Abweichungen 0 (2000 Zeilen, darunter 100 tbase, 100 fstate, rund 67 hoehe)
- Hinweis: ohne Neubau der Referenzbibliothek mit -ftrivial-auto-var-init=zero gab k1_flug 93 Abweichungen (alte Objekte; Ursache war ein nicht initialisierter Wert im C++, im Rust 0). Bibliothek neu gebaut, danach 0.
- cargo clippy --workspace --all-targets --offline -- -D warnings: sauber (Exit 0). cargo test --workspace --offline: alle gruen (9 Tests, 0 Fehler).

## Neu im Vergleich
- Wind: Fall-Typ "liste" fuettert WindMeasurementList direkt (210 bis 420 Adds, Kapazitaet 200 unveraendert, Modi gleich/gemischt/q6/dicht/weit, Qualitaet 0..6, Operationen A/G/L/R). Ausgabe je Schritt inkl. Hash und am Ende voller Listeninhalt in Hex. Rund jede 8. Zeile ist ein Listenfall (250 bei 2000). Dazu "lang"-Faelle (2600 bis 3200 EKF-Schritte) und "klemm" (TAS-Faktor fuer EKF-Klemmung).
- Flug: tbase (ThermalBase mit eigener Testkarte, Hash-Hoehen, 10 % ungueltig, 5 % Wasser; C++-Original ThermalBase.cpp mit Attrappe RasterTerrain, Rust mit gleicher TestMap), fstate (FlyingComputer Compute/Finish/Reset), Szenario "hoehe" (Takeoff-Hoehenzweig).
- NaN wird bitweise ausgegeben (k1_common.hpp und k1_gemein/mod.rs).
- Produktivcode unveraendert bis auf: measurement_list.rs get_least_important_item ist pub (nur Sichtbarkeit).

## Gegenversuche (je 400 Faelle, nach jedem Versuch Datei zurueckgesetzt, git status sauber)
1. `let i = 0;` statt get_least_important_item: 28 Abweichungen (ROT, vorher GRUEN).
2. `score > maxscore` zu `>=`: 38 Abweichungen (ROT).
3. quality==6-Override entfernt (`if false && ...`): 49 Abweichungen (ROT).
4. Terrain-Zweig thermal_base (`t += dh2 / average * 0.5`): 20 Abweichungen (ROT).
5. Takeoff-Hoehe (`takeoff_speed /= 3.0` statt 4.0): 4 Abweichungen (ROT).
6. WindEKF-Klemmung wind_ekf.rs:44: oben 1.5 zu 1.4: 4 Abweichungen (ROT). Unten 0.5 zu 0.4 und zu 0.6: 0 Abweichungen (NICHT erkannt).

## Abdeckung (Zeilen, berichte/abdeckung_k1b.txt)
flying_computer 99,6 %, circling_computer 98,3 %, thermal_locator 99,0 %, measurement_list 92,9 %, wind_ekf 100 %, thermal_base 92,3 %, state 78,5 %, settings 51,4 %. Gesamt 90,8 %.

## Restluecken
- computer/src/wind/wind_ekf.rs:44 untere Klemme 0.5: Zeile wird ausgefuehrt, aber x[2] kommt nie unter 0.5 (Mutation ungesehen).
- computer/src/wind/measurement_list.rs:42 double_to_unsigned Saettigung (u32::MAX): bewusst nicht getrieben (auf x86 undefiniert, arm64 saturierend); Zeilen 24-26 zeroed(), 171-173 default() ungenutzt.
- computer/src/circling_computer.rs:303-305 (time_total <= 0 Zweig): nicht erreicht.
- computer/src/flying_computer.rs:352 (Finish-Early-Return): nicht erreicht.
- computer/src/thermal_base.rs:15-17 height_or_0 ungenutzt.
- state.rs 78,5 %, settings.rs 51,4 %, thermal_recency 50 %: weiter unter Ziel 95 %.
- Terrain: Testkarte ist eine Attrappe (ref/k1_terrain_stub), nicht das echte RasterTerrain.
