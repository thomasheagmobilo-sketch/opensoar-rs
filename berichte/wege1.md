# wege1: Differenztest und Benchmark der Wegsuche auf terrain_core

## Neu
- Modul `wege`: `vergleich/drv_wege.cpp`, `computer/src/bin/drv_wege.rs`, `vergleich/gen_wege.py`, `vergleich/bench/wege*`.
  Rust rechnet über `computer::route_planner_glue::RasterMapTerrain` auf `terrain_core` (Produktionsweg), C++ auf der echten `RasterMap`.
- Bit-genau verglichen: Wegpunkte mit Höhen, Schnittpunkt, `h_min`/`h_max` und je Teilstrecke Gitterpunkte, Richtungsindex,
  Kosten (`CalcTime`) und `CalcVHeight`; dazu `tfi`/`tgi`/`th`. A*-interne Summen sind nach `Solve` geleert und werden nicht verglichen.
- Eingaben: zuerst feste Grenzfälle (eben genau an Gelände + Sicherheit, spiegelgleiche Riegel/Lücken/Pfeiler um (0 Grad, 0 Grad),
  fehlende Kacheln), dann Zufall auf solchem Gelände, dann die Gelände- und Wegsuche-Zeilen aus `gen_route.py`.
- Bau: je eine Zeile in `bau_drv.sh` und `bau_ref_mac.sh` (wie `reach`: Release-Asserts aus).

## Ergebnis
Keine Abweichung (Startwerte 20261209, 1, 777; 28738 bis 31727 Zeilen). Kein Portfehler, Kern und `toleranz/` unverändert.

## Messung (Mac M4, Basis: spiegelgleiche Pfeilerkarte 128x128)
`bench.sh wege 21`, Prüfsummen C++ = Rust. Rechner nebenbei belastet (IQR bis etwa 40 %), ns nur zur Orientierung.

| Art | ns C++ | ns Rust | Instr C++ | Instr Rust | Takte C++ | Takte Rust |
|---|---|---|---|---|---|---|
| route (eine Wegsuche) | 28171 | 12769 | 112640 | 80294 | 42879 | 17395 |
| fi (ein Sichtschnitt) | 1034 | 735 | 5765 | 5452 | 1834 | 1461 |

Instr/Takte: `/usr/bin/time -l`, Median aus 7, Messung minus Abzug (`routegen`/`figen`), je Einheit.

## Gegenversuche (`vergleich/mutanten/wege1`, alle rot, `vergleich.sh wege 2000`)
| Mutant | Abweichungen |
|---|---|
| wege_sicht_schritte_31 | 790 |
| wege_glue_sicherheit | 727 |
| wege_sicht_schrittweite | 51 |
| wege_gleichstand_heap | 46 |
| wege_zeitrundung | 35 |
