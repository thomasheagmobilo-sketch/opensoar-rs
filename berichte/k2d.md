# Bericht k2d: Aufgabendateien (Crate taskdateien)

## Zeilenzahlen (Rust, frisch gezählt 05.12. 12:28)
csv 184, cup 857, fehler 24, igc 148, json 323, lib 15, polyline 87, taskfile 76, tsk 292, xctrack 127, bin/common/dump 296, Treiber 9/9/53/9/9. Gesamt 2518.
Eigene schlanke Fassung von CSV-Leser und StringConverter in csv.rs (nicht aus k2b/k2c, Vereinheitlichung später). Minimal-JSON-Leser in json.rs (Boost.JSON-Verhalten nachgebaut).
Änderungen außerhalb: engine_task (pub für create_finish_oz/create_aat_oz/create_ast_oz; Getter get_start_radial/get_end_radial/get_sector_angle in keyhole_zone.rs und annular_sector_zone.rs, mit Begründung: Dump braucht Lesezugriff), profile_core/line_reader.rs (data_mut, consume), geo_core/earth_math.rs (NaN-Fix in find_latitude_longitude: `if (sigma - sigma_p).abs() > 1e-7 { continue; } break;`).

## Prüfung
Module k2d_tsk, k2d_cup, k2d_igc, k2d_xctrack, k2d_polyline, je Python-Generator, C++-Treiber gegen Original, Rust-Treiber. Fünf getrennte Module, weil die Formate unabhängige Eingabegrammatiken haben (Gegenversuche je Format zuordenbar).
Mac, N=2000: cup 0, igc 0, tsk 0, xctrack 0, polyline 0 (SUMME 0 jeweils). engine_task 500 nach allen Änderungen: SUMME 0, 43349 Zeilen.
clippy: `cargo clippy -p taskdateien --all-targets --no-deps -- -D warnings` RC=0. Ohne `--no-deps` scheitert der Aufruf an Fremdcrate rtree_rs (8 Fehler, nicht k2d).

## Prüfung (Endstand)
Mac, N=2000, alle fünf Module: k2d_cup, k2d_igc, k2d_tsk, k2d_xctrack, k2d_polyline je SUMME Abweichungen: 0 (nach den letzten Quell- und Generatoränderungen erneut gemessen). clippy `cargo clippy -p taskdateien --all-targets --no-deps -- -D warnings` sauber. `--no-deps` nötig, weil Fremdcrates (rtree_rs, engine_task) eigene Warnungen haben.

## Gegenversuche (alle rot, je per Kopie gesichert, "zurueck: cmp ok")
cup: 01 (79), 02 (80), 03b (5), 04 (3), 05 (18), 06 (7), 07 (4), 08 (12), 09 (2), 10 (37), 11-14 (9/8/12/9), 15-20 (38/7/42/11/34/14), 21 (1), 22 Keyhole-Winkeltoleranz (5), 23 BGA-Enhanced-Radiustoleranz (5).
tsk: 01 (5), 02 (1), 03 (72). polyline: 01b (5), 02 (4), 03 (15). xctrack: 01 Radiusgrenze (6), 02 Höhe oben (5), 03 Höhe unten (3). igc: 01/02 (25), 03 (3), 04b (25), 05 (6), 06 (6).
Gleichwertige Mutanten (Beweis):
- cup03 Breitenkappung 90 gegen 91: GeoPoint::normalize (geo_core/src/geo_point.rs:44) kappt nachgelagert, Ausgabe beider Varianten identisch (3ff921fb54442d18). Der Längengrad-Gegenversuch cup03b ist rot.
- pol01 `-value` gegen `!value`: identische Ergebnisse.
- igc04 (255-Grenze in append_ascii): Code entfernt, da unerreichbar (Namen auf 200 ASCII begrenzt).
Lehre cup22/23: Keyhole/BGA greifen nur bei Zwischenpunkten (mindestens 3 Aufgabenpunkte plus Start/Landung = 6 Spalten) und nur mit ganzzahligen Werten für R1/A1 (Dezimalwerte werden vom Original nicht als Keyhole gewertet). Generator entsprechend umgestellt (`_oz_cases`).

## Abdeckung (llvm-cov, alle 5 Treiber, N=2000)
Regionen 100,00 % (2707/2707), Funktionen 100,00 % (110/110), Zeilen 100,00 % (1478/1478). Erreicht durch Generatorfälle (json-/xctrack-Fehlerpfade, BOM-, Grenz- und Keyhole-Fälle) und durch Umbau toter Zweige: Bedingungen, die nach der Übersetzung immer gelten, sind ohne Zweig geschrieben (cup.rs: Fabrik ist immer RACING oder AAT; create_*-Ergebnis über `into_iter().for_each`, da der Standardtyp stets in der Typmenge liegt; csv.rs: Offsets liegen immer im Puffer, `checked_add/get/unwrap_or_default`; csv Latin1 TooSmall unerreichbar, weil der Zielpuffer das Doppelte der Quelle fasst und die Umwandlung höchstens das Doppelte braucht). Kein offener Rest.

## Mac gegen Android
Android arm64 maßgeblich. Mac-Referenz: `int_fast32_t` ist auf Apple 32 Bit, auf Android 64 Bit (Mac-Referenz über ref/k2d_fast32.h angeglichen). Aktive Asserts im Mac-Referenzbau. Poco-Lauf siehe unten.

## NICHT übersetzt
TaskStore (UI-nah), QR-/Kurzformat (gibt es im Original nicht), XML-Zeichenreferenzen > 127, UB-Fälle (uninitialisierter Header, fehlende Location, cup-Style > 7). Namen auf ≤ 200 ASCII begrenzt (StaticString<256>). Boost.JSON at() wirft system_error, abgebildet als EXJSON. assert(index==0) bei XCTrack, IGC, tsk. Waypoint::elevation ohne has_elevation uninitialisiert, Dump gibt 0.

## Offene Fragen
1. skysight_pruefung.py meldet Treffer nur in den Original-Dateien Weather/Features.hpp, Weather/Settings.hpp, Weather/Skysight/Settings.hpp (Scannerumfang schließt den Quellbaum ein); im Baum k2d selbst keine Treffer.
2. drv_route-Linkfehler (RasterMap/TerrainRoute) stammt nicht von k2d.

## Poco
Poco F5 (<geraet>), Android-NDK-Referenz gegen Rust aarch64-linux-android, N=2000 je Modul, über poco_mit_sperre.sh: k2d_cup 0, k2d_igc 0, k2d_tsk 0, k2d_xctrack 0, k2d_polyline 0. ANDROID SUMME Abweichungen: 0 (Log /Volumes/Arbeit/bau/tmp/poco_k2d.log).
