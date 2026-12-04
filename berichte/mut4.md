# mut4: Mutationstest engine_route/route_planner.rs und engine_route/airspace_route.rs

Verfahren: vergleich/mutation/mut4.py (Kopie von mut3.py, zusaetzlich min/max-Tausch und Wegfall von Aufrufanweisungen), je Mutant eigener `cargo build --release -q --bin drv_route`, bitgenauer cmp C++-Referenz (ref/drv_route) gegen Rust-Treiber auf vergleich/gen_route.py (N=2000). Rot = Abweichung > 0. Zeilennummern beziehen sich auf die unveraenderten Dateien (gegen Datei geprueft). Zwei Laeufe (route_planner.rs Seed-Lauf 32 Mutanten, airspace_route.rs Seed 12, 32 Mutanten) plus die Auftragsmutante `if true` auf route_planner.rs:248 = 65 Mutanten.

| Gruppe | Mutanten | rot im Lauf | neu rot durch Test | aequivalent (belegt) | offen (nicht rot gemacht) |
|---|---|---|---|---|---|
| route_planner.rs | 33 | 23 | 1 (:248 `if true`) | 3 (:189, :149, :254 Argument) | 6 |
| airspace_route.rs | 32 | 29 | 1 (:109) | 1 (:223) | 1 (:298) |
| gesamt | 65 | 52 | 2 | 4 | 7 |

mac_gesamt: 29 SUMME-Zeilen, alle 0 ausser basis_core 1690, FERTIG.

Rot bereinigt: 54/65 (83 %); mit belegt aequivalenten 58/65 (89 %). Echter Code: `./vergleich/vergleich.sh route 2000` = 0 Abweichungen (23815 Zeilen inkl. neuer Szenen).

## Klaerung route_planner.rs:248 (`if !this_short {` -> `if true {`)
Nicht aequivalent. Der Zweig ruft bei kurzen, nicht freien Links nur add_nearby nicht auf (Original RoutePlanner.cpp AddEdges `if (!this_short) AddNearby(e);`). add_nearby_terrain schneidet das Gelaende ab dem Link-Anfang; der Schnittpunkt p wird ueber Rasterzellen gerundet (terrain_core/src/intersection.rs) und liegt dadurch weit ausserhalb des kurzen Links, daher entstehen Kandidaten. Sonde (danach entfernt) belegte, dass der Zweig bei kurzen Links Kandidaten hinzufuegt. Neuer Testfall: gen_route.py Block "covj (mut4)" (feste Szene, 150 Zeilen Start/Ziel-Variation, Rand 0.0004 bzw. 0.003 Grad): Mutante gibt 1 abweichende Zeile, Original und Referenz bitgleich.

## Neu rot gemacht
- airspace_route.rs:109 `visit_intersecting(&origin, &dest, false, ..)` -> `true` (include_inside): Seed-Suche mit Mutantenbinary (Seed 301, 309, 409), Szene aus Seed 301 (61 Zeilen, tmap + 5 aroute-Gruppen) als Block "covk (mut4)" in gen_route.py. Mutante: 1 abweichende aroute-Zeile; Original gleich Referenz.

## Aequivalent mit Beleg
- route_planner.rs:189 (`return false` -> `true` in link_cleared, h==MAX): Rueckgabewert wird von allen Aufrufern verworfen (Port route_planner.rs:240, :259, terrain_route.rs:199; Original RoutePlanner.cpp:287, :306, TerrainRoute.cpp:159).
- route_planner.rs:254 `is_achievable(e, false)` -> `true`: check_ceiling wirkt nur bei `second.alt > climb_ceiling`, climb_ceiling = max(ceiling, cruise) (route_polars.rs:164); dann ist `second.alt <= cruise_altitude` ohnehin falsch, also gleiches Ergebnis. Original RoutePolars.cpp:159-171.
- route_planner.rs:149 (`set_config(.., MAX, MAX)` in update_polar geloescht): initialise nutzt config nicht; jeder solve beginnt mit set_config (route_planner.rs:349), im Treiber folgt update_polar nur direkt vor solve. 
- airspace_route.rs:223 (`dirty = true` -> `false` bei synchronise_in_range): dirty wird nur in is_trivial gelesen (route_planner.rs:86, airspace_route.rs:293; Original RoutePlanner.hpp:182); die Bedingung verlangt nicht-leere Luftraeume, dann ist is_trivial ohnehin false; solve setzt dirty selbst (route_planner.rs:363).

## Offen (nicht rot gemacht, ehrlich als Luecke)
- Reset-Mutanten route_planner.rs:90, :135, :137, :140 und airspace_route.rs:298: der Treiber legt je Zeile einen frischen Planner an und ruft reset() nie nach Benutzung auf (drv_route.rs:648, areset ist nur ein neues master). Dafuer waere ein Treibermodus rep 4 (reset nach solve, dann zweites solve) in beiden Treibern plus Neubau der C++-Referenz noetig. Reset-Wirkung im Original: RoutePlanner.cpp:18 (dirty), AirspaceRoute.cpp:176-181.
- route_planner.rs:403 (`max` -> `min` fuer core.h_max beim Abarbeiten): h_max wirkt nur ueber ein zweites solve auf demselben Planner (rep 1-3) in on_solve (airspace_route.rs:209); in 21+ Seeds nicht sichtbar.
- route_planner.rs:254 `if false && ..`: nach Rueckkehr entfiele die Pruefung; link_cleared prueft is_achievable(e, true) erneut (:178) und nimmt den Link nicht auf; add_shortcut kehrt fuer unbekannten Knoten sofort zurueck (:209-210). Vermutlich aequivalent, aber nicht streng bewiesen (Knoten koennte schon ueber anderen Pfad im Baum sein); 42 Seeds ohne Unterschied.

## Beobachtungen
- Luecke im Treiber: kein reset() nach Benutzung, kein wiederverwendeter Planner ueber Luftraumwechsel. Vorschlag mut5: rep 4/5 in drv_route.cpp und drv_route.rs.
- Zeitaufwand: Seed-Suche je Mutant ca. 40 s/Seed (Treiber-Eingaben mit 23k Zeilen).
