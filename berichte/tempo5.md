# tempo5: Benchmarks für Geländeschnitt und Reichweite

## Neu
- `terrain`: Arten `fint`, `gint` (Kachel-Cache) und `mfint`, `mgint` (RasterMap mit Projektion); Abzug `raygen` (nur Strahlen erzeugen).
- Neues Modul `reach` (`vergleich/drv_reach.cpp`, `computer/src/bin/drv_reach.rs`, `gen_reach.py`, `bench/reach*`):
  Reichweitenfächer auf der echten RasterMap, Rust über `computer::route_planner_glue::RasterMapTerrain` (Produktionsweg).
  Arten `solve` (mit Umwegen), `straight`, `arrive`; Abzug `solvegen`/`arrivebase`.
- `bench.sh`: Vorprobe nimmt die erste Art der `.arten`-Datei statt fest `height`.

Warum ein neues Modul: `drv_route.rs` rechnet auf `engine_route::terrain::SyntheticRasterMap`, einer zweiten
Rust-Umsetzung des Geländeschnitts. Der bisherige Differenztest `route` prüft `terrain_core` also nicht.

## Messung (Mac, C++-Referenz und Treiber frisch gebaut, `/usr/bin/time -l`, Median, Messung minus Abzug)
Rechner stark belastet (Last 25-40); Instruktionen sind belastbar, Takte streuen, ns nur zur Orientierung.
Alle Prüfsummen C++ = Rust. Verhältnis = Rust/C++.

| Art | Instr C++ | Instr Rust | Verh. | Takte C++ | Takte Rust | Verh. |
|---|---|---|---|---|---|---|
| fint (9 Runden) | 4977 | 4605 | 0,93 | 1802 | 1569 | 0,87 |
| gint (9) | 3635 | 3513 | 0,97 | 1533 | 1418 | 0,93 |
| mfint (9) | 5115 | 4638 | 0,91 | 2283 | 1748 | 0,77 |
| mgint (9) | 3754 | 3606 | 0,96 | 1785 | 1524 | 0,85 |
| solve (7) | 4309403 | 4328327 | 1,004 | 2204651 | 2000884 | 0,91 |
| straight (7) | 499445 | 492811 | 0,99 | 279928 | 232172 | 0,83 |
| arrive (7) | 1504 | 1489 | 0,99 | 611 | 564 | 0,92 |

## Ergebnis
Rust ist nirgends belastbar langsamer. Kern unverändert, `toleranz/` unverändert, kein neues `unsafe`.
`solve` braucht 0,4 % mehr Instruktionen bei weniger Takten: kein Anlass.

## Prüfung
- Differenztest `terrain`: 147747 Zeilen, 0 Abweichungen. `reach`: 2000 Zeilen und zweite Saat 6000 Zeilen, 0 Abweichungen.
- Anfangs 93 Abweichungen in `reach`: Treiberfehler (Kachelmaske bei mehr als 32 Kacheln, in C++ undefinierter Schiebewert);
  beide Seiten nehmen jetzt `idx & 31`.
- Gegenversuche (je neu gebaut, danach zurückgestellt): MAX_DEPTH 4->3 `reach` 106; intersect_steps 32->31 `terrain` 184;
  refine_step >>5 -> >>4 `terrain` 287, `reach` 290.
- intersect_steps 32->31 lässt `reach` bei 0: der Wert wirkt nur in `first_intersection`, das die Reichweite nicht benutzt
  (Aufrufer in `route_polars.rs` ist die Wegsuche). `terrain` deckt ihn ab.
- clippy `-D warnings` auf beiden Treibern sauber.

- `vergleich/vorab.sh` GRÜN auf cb974a5 (795 s): Android, Android mit junger Uhr und Mac je `reach`/`terrain`
  0 Abweichungen, Linux-Tests und clippy grün. Dort ungeprüft: übrige Module (geänderte gemeinsame Baudateien nur
  mit diesen zwei Treibern), echte CI-Rechner (x86_64, macos-15), `bench.yml`.

## Offen
- Wegsuche (`troute`/`aroute`) auf `terrain_core` hat weder Differenztest noch Benchmark.
- `SyntheticRasterMap` als Doppelung: `route` könnte auf `terrain_core` umgestellt werden.
- Keine Instruktionsmessung unter Linux (`perf`); dafür `bench.yml` mit MODUL `reach` bzw. `terrain`.

## Nachtrag: Mutantenordner

`vergleich/mutanten/tempo5/` (5 Mutanten). Lokal auf dem Mac, je 2000 Faelle: reach_tiefe_3 106, reach_boden_verfeinerung 290,
sicht_schritte_31 184, boden_verfeinerung_grob 287 Abweichungen (rot); reach_ohne_sichtschnitt 0 (gleich, Begruendung in erwartung.txt).
Grundstand reach und terrain 0. Der CI-Massstab (Android) ist fuer diese Mutanten lokal nicht gelaufen.
