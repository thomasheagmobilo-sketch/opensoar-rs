# Welle w4c: Zielloeser, AAT-Isolinien, Punkt-Typen, TaskAdvance

## Uebersetzt (alle Dateien mit den zwei Kopfzeilen, 0 Stummel)
- engine_task/src/ordered/aat_point.rs (219 Zeilen): AATPoint (Ziel, Sperre, Range/Radial, IsCloseToTarget, CheckTarget, CheckTargetInside) und ASTPoint-Konstruktor
- engine_task/src/ordered/aat_isoline.rs (28), aat_isoline_segment.rs (53)
- engine_task/src/path_solvers/isoline_crossing_finder.rs (61)
- engine_task/src/solvers/task_min_target.rs (94), task_opt_target.rs (114)
- engine_task/src/solvers/task_mac_cready_remaining.rs: AAT-Zielmethoden (has_targets, set_range, target_save/restore)
- engine_task/src/ordered/task_advance.rs (227): TaskAdvance (Trait + Basiszustand) und SmartTaskAdvance
- engine_task/src/ordered/ordered_task_point.rs (900): Start-/Finish-/AST-/AAT-Zustand im einen OrderedTaskPoint: typbewusstes IsInSector (Hoehenbedingung), FinishPoint::EntryPrecondition, Finish-CheckEnterTransition, StartPoint::CheckExitTransition (Zeitfenster, Speed-/Hoehenmargins, CanStartThroughTop), Finish-/Start-Constraints-Setter, FAI-Zielhoehe, FinishPoint::GetElevation
- NavDijkstra (engine_glide/src/path_solvers/nav_dijkstra.rs, 123): gegen NavDijkstra.hpp Methode fuer Methode geprueft (SetStageCount, IsFinishSatisfied, IsFinal x2, Link, LinkStart, DistanceGeneral, FindStage, FindStart, FindSolution): vollstaendig, unveraendert. TaskSolution (engine_glide/src/task_solution.rs, 108) lag schon vor.

## Treiber/Generator
- vergleich/drv_engine_task.cpp (1834 Zeilen), engine_task/src/bin/drv_engine_task.rs (2116), vergleich/gen_engine_task.py (660)
- Neue Befehle: w4c_tmcrem, w4c_mintarget, w4c_opttarget, w4c_aat (9 Operationen), w4c_isoline, w4c_advance (Flugfolgen, Arm-/Toggle-/Reset-Operationen) und das Praefix x_ (Sektor-/AAT-Ketten mit Start-/Zielbedingungen) fuer tmcrem, tmctrav, tmctot, taskbestmc, taskglidereq.

## Pruefbefehle und Ergebnis
- `./vergleich/vergleich.sh engine_task 500` -> 0 (26996 Zeilen); `... 2000` -> 0 (107630); `... 5000` -> 0 (268255)
- `./vergleich/vergleich.sh engine_glide 500` -> 0 (11019, ueber pruefe.sh)
- Android (Poco, mit -DANDROID aus master): `ADB_SERIAL=<geraet> MODS=engine_task ./vergleich/pruefe_android.sh` -> 26996 Zeilen, 0 Abweichungen; in pruefe.sh alle Klassen Android 0
- `./pruefe.sh` (Pfad temporaer auf den Arbeitsbaum, danach `git checkout pruefe.sh`): Mac alle 0 ausser basis_core 408 (bekannt, timegm vor 1901, Mac-Ausnahme wie in w4b1); Unit-Tests 9 bestanden / 0 fehlgeschlagen
- Abdeckung (Stichprobe): advance 1366 gewertete Schritte, 94 bereit, alle 4 Zustaende; opttarget Isolinie gueltig 25/33; tmcrem mit Zielen 32/40

## Gegenversuch (beide ROT)
1. FinishPoint::EntryPrecondition entfernt -> engine_task 2000: 8 Abweichungen (x_taskbestmc 1, x_tmctot 3, x_taskglidereq 3, x_tmctrav 1)
2. SmartTaskAdvance AAT `armed && ready` -> `armed || ready` -> engine_task 2000: 161 Abweichungen (w4c_advance)
Beide Fehler zurueckgenommen, danach wieder 0.

## Nicht uebersetzt / nicht geprueft
- ASTPoint, AATPoint, StartPoint, FinishPoint, IntermediatePoint nicht als eigene Rust-Typen: ein OrderedTaskPoint mit Typ-Enum und Typzustand (Komposition statt Vererbung, Verhalten 1:1 gepruefen).
- StartPoint::CheckExitTransition: pev_open/pev_closed gegen DateTime::now() im Treiber nicht variiert (zeitabhaengig, nicht reproduzierbar).
- Kein TaskSolution-Re-Export in engine_task (die Funktionen liegen in engine_glide und sind dort geprueft).
- Gleichstaende (Abstand 0/1 m) bei Isolinien/opttarget: das C++ bricht dort per assert in FlatEllipse ab (undefiniertes Verhalten), daher nicht erzeugt.
- Keine #ifdef-ANDROID-Zweige im Engine/Task-Quelltext gefunden, daher nichts nachzubauen.
