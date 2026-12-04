# Welle w6a: engine_trace_wp (Waypoint, QuadTree, RadixTree, Trace)

Stand 30.11.2026, nicht committet. Arbeitsbaum `/Volumes/Arbeit/bau/opensoar_rs_w6a`.

## Neue Dateien (Zeilen)
- `engine_trace_wp/src/util/{quad_tree 853, radix_tree 350, string_util 148, serial 26, mod 7}.rs`
- `engine_trace_wp/src/waypoint/{waypoints 388, waypoint 165, radio_frequency 105, runway 66, origin 12, mod 14}.rs`
- `engine_trace_wp/src/trace/{trace 517, point 153, vector 33, mod 10}.rs`, `lib.rs` 6, `Cargo.toml` 11
- `engine_trace_wp/src/bin/drv_trace_wp.rs` 415, `vergleich/drv_trace_wp.cpp` 313, `vergleich/gen_trace_wp.py` 112
- geändert: `Cargo.toml` (Member), `ref/engine_task_srcs.txt` (Trace/{Trace,Vector,Point}.cpp)

## Prüfung (Belege)
- `./vergleich/vergleich.sh trace_wp 2000`: SUMME Abweichungen 0; mit 20000 ebenfalls 0 (Mac).
- Modus W (Waypoints) und Modus Q (Trace) im selben Treiber, abwechselnd erzeugt.
- Abdeckung Q (2000 Zeilen): 128333 push_back, 6300 EraseEarlierThan, 6346 EraseLaterThan, 4860 GetPoints(Pointer),
  3201 SyncPoints, 3242 GetPoints(Auflösung), 37228 Zustände mit geänderter Modify-Serial, 26415 Zustände mit Mittelwert ungleich 0 (Thin lief).
- Abdeckung W (2000 Zeilen): 21227 Appends, 1959 Optimise, Suchen G/L/K/R/S/C/T, 194 echte Replace, 138 Erase.
- `pruefe.sh` hat den Pfad `opensoar_rs` fest eingebaut; es lief eine Kopie mit angepasstem Pfad (Scratchpad), das Skript selbst ist unverändert.
  Ergebnis in w6a: Fehler+Warn-Zeilen 4, Stummel 0, Referenzbau 175 Objekte FAIL 0, Unit-Tests 7/0, trace_wp 0.
  Mac: basis_core zeigt 408 Abweichungen (Apple-libm, nicht Teil dieser Welle, im Schwesterbaum gleich). Android (Poco, adb, maßgeblich): alle 7 Module 0, trace_wp 500/500/500 Zeilen.
- Hinweis: Ein erster Lauf der Kopie zeigte versehentlich noch auf `/Volumes/Arbeit/bau/opensoar_rs` (nur Build-Artefakte dort neu gebaut, `git status` dort unverändert).

## Treiber-Regeln (UB nie nachbilden)
- Waypoints: Anfragen auf nicht leerem Baum ohne gültige Projektion (vor Optimise) werden in beiden Treibern übersprungen (`...skip`); Erase/Replace nur mit Bounds; Längen auf +-180 normalisiert.
- Trace: Zeiten >= 100; `average_delta_*` im Original-Konstruktor uninitialisiert, Treiber setzt 0; `no_thin_time` > 0 nur bei max_size >= 40 (sonst liefe EraseDelta im Original über end() hinaus);
  EraseLaterThan nur bei nicht leerem Trace und Zeit >= 1; SyncPoints nach Löschungen mit frischem Zeigervektor.

## Abweichungen von der Struktur des Originals
- Trace: boost-intrusive-Multiset als `BTreeSet<(elim_distance, elim_time, Zeit)>`, chronologische Liste als `Vec`. Gleichwertig, weil die Zeiten streng aufsteigend sind (keine Gleichstände in DeltaRank).
- `TracePointerVector` hält Wertkopien statt Zeigern (kein unsafe); Inhalt zum Abrufzeitpunkt gleich.
- Waypoints: Arena mit Indizes statt Zeigern; `WaypointPtr` = `Rc<RefCell<..>>`, Gleichheit per `Rc::ptr_eq`. Reihenfolge der QuadTree/RadixTree-Ergebnisse wie C++ (Blattliste, Kopf-Einfügen).

## NICHT ÜBERSETZT / NICHT DIREKT GETESTET
- `TracePoint(const MoreData&)` nicht übersetzt (MoreData fehlt im Port). `TracePoint(const AircraftState&)` übersetzt, aber nicht im Differenztest.
- `RadixTree::Visit/VisitChildren`: im Original unvollständig (`VisitSiblings` nirgends definiert), nicht übersetzt.
- `StringParser::read_double` eingeschränkt (kein hex/inf/nan); `forward_list` als `Vec`.
- Nur übersetzt, ohne eigenen Differenztest: `RadioFrequency` (parse/format), `Runway`, `StringParser`, `parse_decimal`. (Im Waypoint-Modus nur indirekt über die Typen.)
- Plattform: Android-arm64 `char` ist unsigned; die QuadTree/RadixTree-Schlüssel im Test sind ASCII.
