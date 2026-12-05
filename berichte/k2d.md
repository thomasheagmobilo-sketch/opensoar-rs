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

## Auflagen Widerleger (Opus, 05.12.)
Geändert:
1. TSK-Bytes bitgleich. `Waypoint::name` und `Waypoint::comment` sind in engine_task und engine_trace_wp jetzt `Vec<u8>` (wie `std::string` im Original); `from_utf8_lossy` ist in tsk.rs, cup.rs (Name, Kommentar, Namenssuche) und xctrack.rs (Name) entfernt, kein unsafe. Die Namenssuche (`WaypointNameTree::get`, `lookup_name`, `normalize_search_string`) arbeitet byteweise (`AsRef<[u8]>`); `NormalizeSearchString` behält im Original nur ASCII-Buchstaben/Ziffern, bei Bytes über 127 also unverändert nachgebildet. Der Treiber (dump.rs) gibt Namen und Kommentare als Hex der rohen Bytes aus. Im Original wird der Name genau so weiterverwendet: TSK `Deserialiser.cpp` sucht erst `LookupName(name)` (nur ASCII-normalisiert, Treffer nur bei Abstand <= 10 m), dann `GetNearest`, sonst neuer Wegpunkt mit dem rohen Namen.
2. Gegeneingaben dauerhaft: neues `vergleich/k2d_gegen.py` (aus wid_k2d_gegen.py), die Generatoren gen_k2d_cup/igc/tsk/xctrack.py geben sie zusätzlich zu den N Zufallszeilen vorweg aus (cup 2184, igc 2024, tsk 2050, xctrack 2034 Zeilen bei N=2000). Inhalt: Latin-1/Bytes > 127 in TSK, CUP, IGC; Zeilen/Einträge > 16 KiB und > 512 KiB (MAX_SIZE in line_reader.rs); reines CR; BOM; Namen > 200 Zeichen (cup, igc, tsk); JSON > 4096 Byte; Exponenten-Überlauf. Neu für die Namenssuche: Namenstreffer 2 m neben dem Ort gegen nächsten Wegpunkt 0 m (unterscheidet LookupName von GetNearest), Latin-1-Kommentar.
Nachweis (Mac, N=2000, nach Wiederherstellung neu gebaut): cup 0, igc 0, tsk 0, xctrack 0, polyline 0 (SUMME Abweichungen: 0). Folgelauf wegen geänderter Waypoint-Felder: engine_task N=2000 (164039 Zeilen) SUMME 0, trace_wp N=2000 (8700 Zeilen) SUMME 0.
Gegenversuche (je cargo build, Kopie gesichert, "zurueck: cmp ok"), alle rot:
- (a) `wp.name = String::from_utf8_lossy(name)...` zurück in tsk.rs: tsk 7 Abweichungen.
- (b) MAX_SIZE 512 -> 1024 KiB in profile_core/src/line_reader.rs: cup 2, igc 1.
- (c) `normalize_search_string` nimmt Bytes > 127 mit: tsk 4 (erst blind, solange kein Fall Namenstreffer gegen Nächster existierte; deshalb der neue Generatorfall).
Log: /Volumes/Arbeit/bau/tmp/k2d_gegen_final.txt. clippy `--workspace --all-targets --offline -- -D warnings` sauber.
NICHT übersetzt / verbleibende Abweichungen (ehrlich):
- `shortname`, `details`, `files_embed`, `files_external` sind jetzt ebenfalls Rohbytes (`Vec<u8>`), kein lossy im CUP-Pfad; Dump als Hex (`hx`), Treiber drv_engine_task/drv_trace_wp ebenfalls Hex/Rohbytes. Hinweis: `from_utf8_lossy` ist in CUP ein No-op (`Convert` liefert immer gültiges UTF-8) und deshalb als Gegenversuch blind (0 Abweichungen, belegt); der wirksame Gegenversuch ist "Feld ohne `convert` als Rohbytes".
- Die Treiber drv_engine_task/drv_trace_wp wandeln Namen für ihre eigene ASCII-Ausgabe/Normalisierung per lossy (nur ASCII-Eingaben, keine Wirkung auf die Bibliothek).
- Wie bisher: XML-Zeichenreferenzen > 127, Namen > 200 Zeichen (StaticString<256>), UB-Fälle.


## CI-Rot k2d_igc / k2d_polyline (05.12.) - Ursache und Behebung

- Ursache: Die CI-Referenz `acfb7099` ist älter als die lokale Quelle (`68241486`). Die lokale Quelle enthält zwei Änderungen, die der Rust-Port (richtig) schon abbildet: `Task/TaskFileIGC.cpp` (GetList: unbenannte Aufgabe wird als leerer Eintrag gelistet, daher C++ "LIST 0" gegen Rust "LIST 1 -") und `Task/PolylineDecoder.cpp` (`shift >= 32` -> "Polyline int too long"). Dazu kommen kleine Änderungen in `WaypointReaderSeeYou.cpp` und `BufferedCsvReader.cpp`. Es ist kein Plattformeffekt (Linux gcc und Android clang zeigen dieselben 151 und 97).
- Behebung: `vergleich/ci/opensoar_k2d_stand.patch` hebt die CI-Quelle auf den lokalen Stand (wird von `.github/actions/quellen` und `vergleich.yml` per `opensoar_*_stand.patch` automatisch nach dem Design-Probe-Patch angewendet). Nachgeprüft: acfb7099 + design_probe + k2d_stand ergibt für alle fünf Dateien byteweise den lokalen Stand (`diff -q` leer). Der AllocatedArray-Hunk steckt schon im Design-Probe-Patch und ist deshalb nicht doppelt enthalten.
- basis_core 1690: kein Rückschritt. Das ist der bekannte, erwartete Wert (`vergleich/ci/erwartet.txt`, timegm-Fälle); lokal ebenfalls 1690, im CI-Lauf nicht unter den unerwarteten Modulen. Rust-Code unverändert, App-Verhalten unverändert.


## Nachtrag shortname/details (05.12.)

- Gegeneingaben dauerhaft in `vergleich/k2d_gegen.py` (CUP, Bytes > 127 in Kurzname, Beschreibung, Userdata, Bildern, gemischt/ungültiges UTF-8, 300-Zeichen-Felder; Kopf mit `rwwidth`, damit Userdata auf Spalte 12 liegt).
- Gegenversuche (Feld ohne `convert`, rot): shortname 12, details 2, Bilder 4 Abweichungen; Wiederherstellung per `cmp` geprüft, danach neu gebaut. lossy-Varianten: 0 (blind, siehe oben).
- Originalbeschreibung TSK-Wegpunkt (OpenSoar `src/Task/Deserialiser.cpp`): `waypoints->LookupName(name)` Zeile 44; Treffer nur bei `DistanceS(loc) <= 10` (Zeilen 47-48); sonst `waypoints->GetNearest(loc, 10)` Zeile 53 mit gleicher 10-m-Prüfung (56-57); sonst neuer Wegpunkt. Namenssuche: `NormalizeSearchString` in `src/Engine/Waypoint/Waypoints.cpp` (Zeilen 12-20, Puffer `NORMALIZE_BUFFER_SIZE` 4096 Zeile 8, Namen >= 4096 werden verworfen Zeile 13) behält nur ASCII-Buchstaben/Ziffern in Großschrift.
- Hinweis: Latin-1-Umwandlung eines Kurzfelds mit zwei Bytes > 127 in Folge meldet in C++ und Rust gleich "Latin-1 to UTF-8 conversion failed" (bitgleich).
- Nachweis N=2000 (Nachtrag): k2d_cup, k2d_tsk, k2d_igc, k2d_xctrack, k2d_polyline, engine_task (164039 Zeilen), trace_wp je SUMME 0; basis_core 1690 (erwartet, siehe CI-Abschnitt). clippy `--workspace --all-targets -D warnings` sauber, `cargo test -p taskdateien -p profile_core` grün.
- basis_core 1690 (Koordinator-Nachtrag): kein master-Fehler. Der Wert steht seit Commit 1f52092 in `vergleich/ci/erwartet.txt` (timegm-Fälle, Mac-Referenz) und gilt als erwartet; in den CI-Läufen von k2d und k1 (macos-15) steht basis_core zwar mit 1690 im Log, taucht aber nicht unter "unerwartete Module" auf (k2d: k2d_igc, k2d_polyline; k1: k1_filter, k1_flug). Es ist nichts zu beheben, deshalb kein "master-Fix basis_core".
