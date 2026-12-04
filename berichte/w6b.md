# Welle w6b: engine_contest (OpenSoar src/Engine/Contest)

Stand 30.11.2026, nicht committet. Arbeitsbaum `/Volumes/Arbeit/bau/opensoar_rs_w6b`.

## Neue Dateien (wc -l)
- `engine_contest/src/`: contest_manager 350, contest_result 28, contest_statistics 58, contest_trace 70, contests 35, lib 18, settings 85
- `engine_contest/src/solvers/`: abstract_contest 81, contest_dijkstra 630, mod 12, olc_league 128, olc_plus 94, olc_triangle_rules 104, retrospective 200, trace_manager 135, triangle_contest 865, weglide_free 109
- Summe Bibliothek 3002 Zeilen (ohne Treiber, Gesamt inkl. Treiber 3255)
- `engine_contest/src/bin/drv_contest.rs` 253, `vergleich/drv_contest.cpp` 216, `vergleich/gen_contest.py` 168
- geaendert: `Cargo.toml` (Member), `ref/engine_task_srcs.txt` (24 Contest-.cpp), `vergleich/bau_ref_mac.sh` (`-fno-access-control` fuer drv_contest), `engine_glide/src/path_solvers/dijkstra.rs` (`insertion_log` zur Nachbildung der libc++-unordered_map-Reihenfolge)

## Pruefung (Belege)
- `./vergleich/vergleich.sh contest 2000`: SUMME Abweichungen 0; mit 6000 ebenfalls 0 (Mac). Modi ex/xl/tick/mix und Retrospective (jede 10. Zeile).
- Abdeckung (2000 Zeilen, Zustaende mit nicht leerem Ergebnis der Solver) je Contest-Art 0..14: 31 bis 69 Szenarien mit Loesung (von 102 bis 132).
- Poco (Android, maßgeblich): `ADB_SERIAL=<geraet> MODS="contest" ./vergleich/pruefe_android.sh 2000`: contest 2000/2000/2000, Abweichungen 0; ANDROID SUMME 0.
- `./pruefe.sh` (Mac): Referenzbau 245 Objekte FAIL 0; alle Module 0 Abweichungen ausser basis_core 408 (Apple-libm, bekannt, nicht aus dieser Welle); Unit-Tests 9/0; Android alle 12 Module 0.
- Pflicht-Gegenversuch (absichtliche Fehler, danach zurueckgenommen, Dateien per diff identisch):
  - Fehler 1: `tick_iterations = n*n/8` -> `/9`: SUMME Abweichungen 30.
  - Fehler 2: Tick-Iterationsgrenze 25 -> 26 in ContestDijkstra: 3 Abweichungen.
  - Beide zusammen: 33. Zurueckgenommen: 0.

## Treiber-Regeln (UB nie nachbilden)
- Original-Use-after-free: `TraceManager::trace` haelt Zeiger in Knoten des Master-Trace; duennt der Master aus, waehrend ein Dreiecks-Branch-and-Bound laeuft (`running`), liest das C++-Original fremden Speicher. Rust haelt Kopien und bildet das nicht nach. Beide Treiber brechen solche Szenarien gleich mit ` UB` ab (36 von 2000 Zeilen).
- Uninitialisierte Member des Originals (z. B. `best_solution`): C++-Treiber nullt den Speicher (calloc).
- Generator vermeidet Assert-Faelle der Referenz: Zeiten aufsteigend >= 100 s, Handicap != 0, Inkrementell nur einschalten, Vorhersage-Zeit nach letztem Punkt, keine Datumsgrenze (WGS84-Konvergenz-Assert).

## NICHT UEBERSETZT / NICHT DIREKT GETESTET
- Nicht uebersetzt: reine Zusatzklassen ohne Treibereintrag aus dem Auftrag, soweit nicht in der Dateiliste oben (jede Datei der Liste ist vorhanden; gegen die Quelle nicht Datei fuer Datei nachgezaehlt, Abdeckung ueber die Contest-Arten 0..14 und Retrospective getestet).
- Retrospective nur mit Waypoints-Lookup getestet; Szenarien mit UB-Abbruch (Dreieck-B&B waehrend Ausduennung) nicht verglichen.
- Spuren mit Datumsgrenze, Inkrement-Abschalten, PD-Zeit aelter als letzter Punkt: Original bricht per Assert ab, nicht geprueft.
- Mac-Abweichung basis_core (408) besteht unabhaengig (Apple-libm); auf Android 0.
