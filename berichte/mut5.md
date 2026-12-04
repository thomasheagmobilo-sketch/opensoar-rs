# mut5: die 7 offenen Mutanten aus mut4 (route_planner.rs, airspace_route.rs)

Neuer Treibermodus (beide Treiber, vergleich/drv_route.cpp und engine_route/src/bin/drv_route.rs): Befehle `troute2` und `aroute2`.
Gleicher Planer wie im Betrieb (Original: ProtectedRoutePlanner::SolveRoute = Synchronise + Solve, Task/ProtectedRoutePlanner.cpp:34-35; ResetFlight ruft Reset, Computer/RouteComputer.cpp:24 und Task/ProtectedRoutePlanner.hpp:46-51; ProcessRoute loest wiederholt auf demselben Planer, Computer/RouteComputer.cpp:92, :100).
Ablauf: UpdatePolar, (aroute2: Synchronise), Solve A, dann `modus 0`: Reset(), `modus 1`: kein Reset; danach (aroute2: Synchronise B) und Solve B. Ausgabe nur B (bei aroute2 mit Luftraumzahl), bitgleich Referenz gegen Rust.
Eingabe: wie troute/aroute bis `condmode`, dann `modus o2 oalt2 d2 dalt2 hceil2`.
Generator: gen_route.py Block "covl (mut5)", eigener Zufallsstrom (Startwert 5555), 1200 troute2 + 2400 aroute2 mit Familien same, move, new, low (A hoch, B tief), zero (Start = Ziel, Hoehe 0). Die bisherigen Zeilen bleiben unveraendert. Referenz ref/drv_route neu gebaut (bau_ref_mac.sh).
Verfahren: vergleich/mutation/mut5.py (je Mutante Zeile aendern, `cargo build --release -q --bin drv_route`, `./vergleich/vergleich.sh route 2000`, zurueckbauen; am Ende `git diff` der Bibliotheksdateien: leer).
`./vergleich/vergleich.sh route 2000` mit echtem Code: 0 Abweichungen (30556 Zeilen).

| Mutante | Ergebnis | Beleg |
|---|---|---|
| route_planner.rs:90 `core.reset();` geloescht (Standard-Reset, TerrainRoute) | rot, 66 Abweichungen | troute2 modus 0, Familie same: ohne Reset ist Solve B trivial (dirty bleibt false, Loesung von A bleibt); Original RoutePlanner.cpp:14-24, :43-47 |
| route_planner.rs:135 `dirty = true` -> `false` | rot, 311 Abweichungen | Familie zero (Start = Ziel, Hoehe 0, wie origin_last/destination_last nach Reset = (0,0,0)); Solve bleibt trivial, Loesung leer statt [Start, Ziel]; Original RoutePlanner.cpp:18, :42-48 |
| route_planner.rs:140 `h_max = 0` geloescht | rot, 374 Abweichungen | aroute2 modus 0, Familie low: h_max aus Solve A bleibt, Synchronise B nimmt mehr Luftraeume auf (Luftraumzahl in der Ausgabe); Original RoutePlanner.cpp:23, AirspaceRoute.cpp:191-195 |
| airspace_route.rs:298 `clear_clearances()` geloescht | rot, 1 Abweichung | aroute2 modus 0: veraltete Freigabehuelle (Cache nicht je Projektion, abstract_airspace.rs:335-337) in der Projektion von B; Original AirspaceRoute.cpp:176-181. Nur 1 Zeile, aber deterministisch (fester Startwert) |
| route_planner.rs:403 h_max `max` -> `min` | rot, 21 Abweichungen | aroute2 modus 1 (kein Reset, Synchronise B auf demselben Planer), Familie low; Original RoutePlanner.cpp:84, AirspaceRoute.cpp:192 |
| route_planner.rs:137 `planner.clear()` in reset() geloescht | aequivalent (bewiesen) | Solve beendet immer mit planner.clear() und unique_links.clear() (route_planner.rs:454-455, Original RoutePlanner.cpp:136-137); die Fruehrueckkehren (:360, :376, :388, :391) liegen vor `planner.restart` (:395), im Planer steht nur innerhalb von Solve etwas. Sonde (danach entfernt): assert in reset(), dass planner, unique_links und links leer sind, ueber 6+40 gen_route-Laeufe (je 2000, inkl. troute2/aroute2) und 3 Zusatzlaeufe ohne Fehler |
| route_planner.rs:254 `if false && ..` | offen, wahrscheinlich aequivalent, nicht streng bewiesen, kein Testfall gefunden | Ist `is_achievable(e,false)` falsch, ist auch `is_achievable(e,true)` falsch (route_polars.rs:149-158, Original RoutePolars.cpp:159-171), also gibt link_cleared (:178) sofort false ohne Nebenwirkung; add_shortcut kehrt fuer einen Knoten, der nicht im Baum ist, sofort zurueck (:208-210). Nur wenn `second` schon im Baum steht, koennte der Mutant etwas aendern. Sonde (danach entfernt): ueber 9558 + 603 Ausloesungen des Zweigs (46 gen_route-Laeufe, 3 Zusatzlaeufe nur ohne Steigen) war `second` nie im Baum, nie ein kurzer Link, nie das Ziel. Mutante mit dem neuen Generator: 0 Abweichungen |

Ergebnis: 5 rot (90, 135, 140, 298 und 403), 1 aequivalent mit Beweis (137), 1 offen (254, Sonde 0 Gegenbeispiele). Mit mut4 zusammen: 65 Mutanten, 59 rot (91 %), 5 aequivalent belegt, 1 offen.

Port-Bibliothekscode wurde nicht veraendert (git diff der Bibliotheksdateien leer). Geaendert: nur Treiber, Generator, mut5.py, Bericht.
