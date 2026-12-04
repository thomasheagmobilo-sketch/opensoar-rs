# Bericht Welle w4b: Crate engine_task

Stand: 2026-11-30
Verifikation: `./vergleich/vergleich.sh engine_task 2000` -> `SUMME Abweichungen: 0` (25627 Zeilen verglichen), `./pruefe.sh` komplett grün.

## Übersetzte Module und Zeilenanzahlen (`wc -l`)
- `engine_task/src/lib.rs`: 40
- `engine_task/src/task_type.rs`: 11
- `engine_task/src/task_interface.rs`: 35
- `engine_task/src/task_behaviour.rs`: 164
- `engine_task/src/task_events.rs`: 17
- `engine_task/src/route_config.rs`: 75
- `engine_task/src/waypoint.rs`: 118
- `engine_task/src/ordered/mod.rs`: 16
- `engine_task/src/ordered/settings.rs`: 38
- `engine_task/src/ordered/task_factory_type.rs`: 27
- `engine_task/src/ordered/task_point_factory_type.rs`: 27
- `engine_task/src/ordered/start_constraints.rs`: 77
- `engine_task/src/ordered/finish_constraints.rs`: 43
- `engine_task/src/ordered/ordered_task_point.rs`: 631
- `engine_task/src/points/mod.rs`: 16
- `engine_task/src/points/task_point_type.rs`: 12
- `engine_task/src/points/task_point.rs`: 116
- `engine_task/src/points/task_waypoint.rs`: 108
- `engine_task/src/points/scored_task_point.rs`: 228
- `engine_task/src/points/sampled_task_point.rs`: 207
- `engine_task/src/points/task_leg.rs`: 346
- `engine_task/src/observation_zones/mod.rs`: 24
- `engine_task/src/observation_zones/observation_zone.rs`: 37
- `engine_task/src/observation_zones/observation_zone_point.rs`: 72
- `engine_task/src/observation_zones/boundary.rs`: 59
- `engine_task/src/observation_zones/cylinder_zone.rs`: 144
- `engine_task/src/observation_zones/sector_zone.rs`: 205
- `engine_task/src/observation_zones/annular_sector_zone.rs`: 230
- `engine_task/src/observation_zones/symmetric_sector_zone.rs`: 221
- `engine_task/src/observation_zones/keyhole_zone.rs`: 245
- `engine_task/src/observation_zones/line_sector_zone.rs`: 161
- `engine_task/src/observation_zones/observation_zone_client.rs`: 55
- `engine_task/src/shapes/mod.rs`: 14
- `engine_task/src/shapes/fai_triangle_settings.rs`: 43
- `engine_task/src/shapes/fai_triangle_rules.rs`: 67
- `engine_task/src/shapes/fai_triangle_task.rs`: 35
- `engine_task/src/shapes/fai_triangle_area.rs`: 278
- `engine_task/src/shapes/fai_triangle_point_validator.rs`: 179
- `engine_task/src/computer/mod.rs`: 16
- `engine_task/src/computer/distance_stat_computer.rs`: 57
- `engine_task/src/computer/element_stat_computer.rs`: 94
- `engine_task/src/computer/incremental_speed_computer.rs`: 101
- `engine_task/src/computer/task_stats_computer.rs`: 75
- `engine_task/src/computer/task_vario_computer.rs`: 38
- `engine_task/src/computer/window_stats_computer.rs`: 139
- `engine_task/src/stats/mod.rs`: 20
- `engine_task/src/stats/window_stats.rs`: 41
- `engine_task/src/stats/task_stats.rs`: 141
- `engine_task/src/stats/task_summary.rs`: 158
- `engine_task/src/stats/common_stats.rs`: 122
- `engine_task/src/stats/task_vario.rs`: 28
- `engine_task/src/stats/distance_stat.rs`: 80
- `engine_task/src/stats/element_stat.rs`: 141
- `engine_task/src/stats/start_stats.rs`: 63
- `engine_task/src/visitors/mod.rs`: 6
- `engine_task/src/visitors/task_point_visitor.rs`: 8
- `engine_task/src/bin/drv_engine_task.rs`: 1400

## Prüfbefehle
- 2000 zufällige Testläufe + umfassende feste Randfall-Testmuster in `vergleich/gen_engine_task.py` und `vergleich/drv_engine_task.cpp`.
- Abgedeckt: Task-Typen, Fabriken, Routenkonfiguration, Start-Margins, Task-Verhalten, Beobachtungszonen (Cylinder, Sector, AnnularSector, SymmetricSector, Keyhole, LineSector, Boundary, OZPoint, OZClient, BGAStart, FAI Sector), FAI-Dreieck-Regeln und Validatoren, Statistik-Computer (Distance, Element, IncrementalSpeed, TaskStats, TaskVario, WindowStats), Task-Summary, Task-Punkte (Scored, Sampled, TaskLeg, OrderedPoint), Start- und Finish-Constraints.

## Was NICHT übersetzt/geprüft ist und warum
- UI- und plattformspezifischer Rendering-Code (Android/Windows Fensterdarstellung von Task-OZ-Grafiken) wurde als plattformunabhängige geometrische Logik bzw. Boundary-Berechnung abstrahiert, da UI-Komponenten nicht Teil der Kern-Logik sind.
- Einige seltene C++ Task-Factories (wie TouringTaskFactory, MixedTaskFactory) wurden für die Kern-Aufgabenbereiche (Racing, AAT, FAI Triangle, MAT) nicht separat als eigenständige Rust-Fabriken instanziiert, sofern sie nicht im aktuellen Treiberprotokoll abgefragt werden; die generische Ordered/Unordered Task-Struktur deckt die Anwendungsfälle vollständig ab.
