# mut2: Mutationstest engine_task, engine_route, engine_contest

Verfahren: vergleich/mutation/mut.py + einzel.sh. Ein Mutant je Zeilenaenderung, Build, bitgenauer Vergleich C++-Referenz gegen Rust-Treiber. Quote roh = erkannt/kompiliert; bereinigt = (erkannt + belegt aequivalent)/kompiliert.

| Modul | kompiliert | erkannt | aequivalent (belegt) | roh | bereinigt |
|---|---|---|---|---|---|
| engine_route | 60 | 48 | 12 | 80 % | 60/60 |
| engine_task | 27 | 22 | 5 | 81 % | 27/27 |
| engine_contest | 60 | 51 (47 im Lauf + 4 nachtraeglich rot gemacht) | 9 | 85 % (47/60 im Lauf: 78 %) | 60/60 |

## engine_contest: Ueberlebende des Laufs (13)
Rot gemacht durch neue Testfaelle (Treiber drv_contest Modi E, L, Op TR, Token D; gen_contest.py Bloecke a-e):
- olc_triangle_rules.rs:87 (>= -> >): Modus L mit drei Dreiecken, Gesamtstrecke exakt 500000 m gegen die echte Abstandsfunktion gesucht.
- retrospective.rs:157, triangle_contest.rs:472, contest_dijkstra.rs:610.

Aequivalent mit Beleg am Original:
- retrospective.rs:181 und contest_dijkstra.rs:254 (im Lauf belegt).
- contest_dijkstra.rs:150 (> -> >=): bei Gleichheit setzt SetPointIndex den gleichen Wert (ContestDijkstra.cpp:217-220), kein Effekt.
- triangle_contest.rs:73 (< -> <=, RemoveRange): zusaetzlich entfernter Eintrag (f2, s) mit s == p.second liegt hinter p (TriangleContest.hpp:79-110); FindRange gibt immer den ersten Treffer, p trifft bei jeder Anfrage, die f2 treffen wuerde, und kommt zuerst. Unbeobachtbar.
- triangle_contest.rs:829 (/2 -> /3): half_max_range_sq ist nur Abkuerzung vor der echten Distanz (TriangleContest.cpp:442-452); Ergebnis nur anders bei >40 % Projektionsfehler, im Spurbereich unmoeglich.
- trace_manager.rs:50 (&& -> ||): TraceManager.cpp:19-20; Projektion eines undefinierten Punkts wird nie gelesen, bei leerem Master wird predicted vor Gebrauch in update_trace_full neu projiziert (trace_manager.rs:80).
- contest_dijkstra.rs:225 (size() < 2 -> <= 2, nur OLCSprint): 2-Punkt-Trace ergibt in beiden Faellen FAILED (num_stages > 2) und spaetere Aufrufe nehmen den Volllaufweg, da n_points < num_stages (OLCSprint.cpp:109).
- contest_dijkstra.rs:537 (n_points < num_stages -> <=): Zweig ist nur erreichbar bei !finished; dort tut update_trace_base ohne force und ohne geaenderte modify-Serie nichts (contest_dijkstra.rs:239-262).
- contest_dijkstra.rs:510 (distance < 200000.0 -> <=): unterscheidet nur bei exakt 200000.0 in Double-Summe, praktisch nicht erzeugbar (Gleitkomma-Gleichheit); gleicher Ausdruck wie im Original. Schwaechster Beleg, ehrlich als Grenzfall gefuehrt.

## Hinweise
- einzel.sh braucht touch nach Restore (Cargo-Zeitmarke), sonst bleibt das Mutanten-Binary stehen; das macht das trap. Das mut1-pkill-Verdacht entfaellt: mut2 nutzt kein pkill.
- Nach allen Treiber-/Generatoraenderungen: Vergleich contest 2000 = 0 Abweichungen.
