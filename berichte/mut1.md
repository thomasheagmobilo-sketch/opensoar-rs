# mut1 – Mutationstest engine_task und engine_route (03.12.2026)

Verfahren: eigenes Python-Skript (`/Volumes/Arbeit/bau/tmp/mut1/mut.py`, cargo-mutants fehlt). Je Mutant eine Zeile
(Operator, Vergleichsgrenze, Konstante, Bedingung auf `false`), Build, bitgenauer cmp C++-Referenz gegen Rust-Treiber.
Nicht kompilierende Mutanten zählen nicht. Abdeckung vorher: engine_task 99,18 %, engine_route 98,85 %.

## Ergebnis

| Modul | Mutanten (kompiliert) | erkannt | überlebt | davon äquivalent (belegt) | offen | Quote roh | Quote bereinigt |
|---|---|---|---|---|---|---|---|
| engine_route | 60 | 48 | 12 | 11 | 1 (:143, vermutlich äquivalent) | 80 % | 98 % (59/60) |
| engine_task | 27 | 20 | 7 | 5 | 2 (abstract_task.rs:256, task_manager.rs:255) | 74 % | 93 % (25/27) |

"Vorher" = Quote roh (Vergleichstests unverändert), "nachher" = bereinigt um belegt äquivalente Mutanten.
Treiber/Generator wurden NICHT verändert: keine als sicher eingestufte Testlücke gefunden, die offenen drei sind unten genannt.

Hinweis engine_task: Referenz bricht bei N=250 mit Assertion ab (GlueGlideState.cpp:17), deshalb N=1000 (Lauf ~112 s).
Das Screening mit abgeschnittener Eingabe (30000 von 83269 Zeilen) lieferte 25 scheinbare Überlebende; erst die Nachprüfung
mit voller Eingabe ergab 18 rot und 5 echte Überlebende; task_manager.rs:255 blieb beim Abbruch ungeprüft. Wer solche Läufe wiederholt: nie abgeschnitten screenen.
Arbeit lief auf /Volumes/Arbeit (Inode-Mangel auf /Volumes/Mac-Extern). Ein `pkill -f drv_engine_task` kann einen
Nachprüfungslauf als "rot" verfälscht haben (Verdacht, nicht belegt; betrifft nur Richtung "mehr erkannt").

## Überlebende engine_route (alle 12, Quelle engine_route/src/)

- terrain.rs:207 `px >= size` -> `>`: Randpunkt wird vom folgenden Clamp/Zugriff gleich behandelt (äquivalent).
- terrain.rs:364 `origin.y < dest.y` -> `<=`: bei Gleichheit ist dy = 0, Schrittrichtung wirkungslos (Bresenham, äquivalent).
- terrain.rs:121 `lon_a < lon_b` -> `<=`: bei Gleichheit west = east = gleicher Wert (äquivalent).
- flat_triangle_fan_tree.rs:39 `terrain_counter: 0` -> 1: Initialwert wird vor Benutzung überschrieben (reach_fan.rs:71 setzt ihn); äquivalent.
- flat_triangle_fan_tree.rs:129 `if gaps_filled` -> false: Füllen ist idempotent, Ergebnis unverändert (äquivalent).
- flat_triangle_fan_tree.rs:143 `return false` -> `true`: vermutlich äquivalent (Aufrufer verwirft Wert), nicht bewiesen; offen.
- route_planner.rs:123,125,133,134: Initialwerte `origin_last/astar_goal/destination_last` werden vor erstem Lesen gesetzt bzw. erster Vergleich schlägt immer fehl (äquivalent).
- route_planner.rs:178 `is_achievable(e, true)` -> false: Parameter wirkt nur bei Terrain-Flag, das im Test-Config nicht gesetzt ist (äquivalent im Testbereich).
- route_polars.rs:207: Endpunkt-Konstruktion, Wert wird im Weiteren nicht ausgewertet (äquivalent).

Die Einordnung beruht auf Lesen der Rust-Zeilen und der zugehörigen C++-Stellen; ein Teil (route_planner :123–134, :178) ist
Argumentation aus dem Kontrollfluss, kein Beweis per Test.

## Überlebende engine_task (Vollprüfung N=1000)

- ordered_task.rs:1258 `if n_task == 0` -> `false && ..`: unerreichbar, Indexzugriff ordered_task.rs:1250 bricht vorher ab (äquivalent).
- ordered_task.rs:1319 `i + 1 < n_task` -> `<=`: nur erreichbar, wenn der letzte Punkt "bereit zum Weiterschalten" ist; TaskAdvance.cpp:47-48 und task_advance.rs:112 liefern für FINISH `false` (äquivalent).
- ordered_task.rs:482 (zwei Mutanten, `< 2` -> `< 3` / `<= 2`): bei Größe 2 liefert die Schleife (1..1 leer) `size-2 = 0`, wie der Frühausstieg (OrderedTask.cpp:445-451; äquivalent).
- task_manager.rs:301 `is_valid_task_point(1)` -> `(2)`: GotoTask.cpp:39 liefert für jeden Offset != 0 false (äquivalent).
- abstract_task.rs:256 `mc_lpf_valid = true` -> false: OFFEN, nicht als äquivalent belegt. Folgeaufruf nutzt dann Reset statt Update; Wirkung hängt davon ab, ob der Zweig (task_started, mc_found = 0) in den Eingaben mehrfach nacheinander erreicht wird. Kandidat für eine gezielte Generator-Verfeinerung (cova-Folgeauftrag).
- task_manager.rs:255 `&&` -> `||` (start_max_height): OFFEN, beim Screening überlebt, Vollprüfung nicht abgeschlossen. Zeile in Abdeckung 3,93k Treffer, wahrscheinlich Testlücke (Bedingung `altitude < start_max_height` wird nur bei gesetztem Zeitstempel geprüft).

Erkannt (rot) in der Nachprüfung: abstract_task.rs:76, ordered_task.rs:284/325/544/611/671/749/764/1200/1571, ordered_task_point.rs:735,
task_dijkstra.rs:90, task_best_mc.rs:80, task_manager.rs:211/230/348/370/461.

## Offene Punkte
1. abstract_task.rs:256 und task_manager.rs:255 (engine_task) als Testlücke prüfen und Generator/Treiber verfeinern.
2. flat_triangle_fan_tree.rs:143 (engine_route) Äquivalenz belegen.
3. Mutationsskript liegt nur unter /Volumes/Arbeit/bau/tmp/mut1/ (nicht im Repository).
