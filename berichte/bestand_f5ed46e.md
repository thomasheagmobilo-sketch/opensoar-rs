# Bestand Abdeckung auf master f5ed46e (best1, 03.12.2026)

Messung: `vergleich/covmess.sh <crate> 2000 <treiber>` je Crate (llvm-cov, opt-level 0), Rohdaten `berichte/covc_<crate>.txt`, Restliste mit `vergleich/covluecken.py`.
Eigenwerte je Crate sind der Maßstab. Vereinigungsberichte über mehrere Crates sind bei generischem Code (basis_core polar/glue) unzuverlässig und nur bei nicht generischem Code brauchbar (nmea durch device_drivers).

| Crate | Zeilen % | Regionen % | nicht abgedeckte Zeilen | Einordnung (Quelle) |
|---|---|---|---|---|
| basis_core | 99,95 | 99,68 | 1 | früher B/C (covc.md) |
| device_drivers | 99,15 | 99,25 | 66 | A/B laut w8a-w8d, cova8/12/15 (vl_vlconv 26, anemoi 7, cailnav 4, free_vario 4, imi 8, flarm 2, vl_logger 2, registry 1) |
| engine_airspace | 99,71 | 99,80 | 5 | abstract_airspace B (cova8/11/12/15, covd) |
| engine_contest | 99,49 | 99,44 | 10 | cova2/9/14 |
| engine_glide | 99,94 | 99,95 | 1 | nav_dijkstra.rs:69 (cova2) |
| engine_route | 98,85 | 98,82 | 22 | cova8/10/11, covd/covd2, w53; airspace_route B (check_others fest false, AirspaceRoute.cpp:98) |
| engine_task | 99,23 | 99,24 | 60 | nur gemessen (anderer Agent) |
| engine_trace_wp | 99,55 | 99,58 | 10 | cova.md (trace.rs:348-352, radix_tree.rs:221, waypoints.rs:335, radio_frequency.rs:89) |
| geo_core | 99,81 | 99,82 | 4 | covc.md (FlatGeoPoint.hpp:75-82, GeoPoint.hpp:81-88) |
| igc | 99,62 | 99,52 | 4 | covd.md |
| math_core | 99,83 | 99,85 | 3 | LeastSquares::update_error, UpdateError nie aufgerufen (covc.md) |
| nmea (allein) | 90,80 | 90,53 | 195 | Messartefakt: ext.rs/info.rs wird von den device_drivers-Treibern getroffen |
| nmea (Vereinigung mit devdrv*, vlimi) | nicht neu gemessen | | vorher 13 Zeilen offen, davon ext.rs:244/:512-521 jetzt in nmea allein getroffen | siehe unten |
| profile_core | 99,75 | 99,72 | 3 | line_reader.rs:115-116 (BufferedReader.cxx:90-95), utf8.rs:265 |
| rtree_rs | 99,16 | 99,07 | 10 | covb.md (lib.rs:511, :634-637, libcxx_algo) |
| terrain_core | 98,99 | 99,01 | 23 | covb.md |
| topography_core | 99,67 | 99,75 | 5 | covd/covd2, w9t |
| weather_core | 98,79 | 99,24 | 12 | covc.md (metar_parser/rasp_store, Detect*-Token erzwingen Gültigkeit) |

## Geschlossene Lücken (nmea, neuer Treiberbefehl `cmp2`)
Vorher in der Vereinigung offen: ext.rs:244 (swap_frequencies in Complement), :512-521 (EngineState::complement, 4 Felder), :309 (gleicher Ballastanteil zweimal).
Neu: `drv_nmea cmp2` (Rust, C++-Referenz, gen_nmea.py `u_cmp2`, 300 Fälle): setzt Triebwerks- und Funkfelder auf beiden Seiten, ruft ProvideBallastFraction mehrfach, `NMEAInfo::Complement` (nur mit `alive`), dumpt vor und nach Expire.
Differenzlauf nmea 2000: SUMME Abweichungen 0.
Gegenversuch: ext.rs:244 `add.swap_frequencies` -> `self.swap_frequencies` und :521 `add.egt_temperature` -> `self.egt_temperature`, eigener Build: Abweichungen 206 (rot). Zurückgenommen (git diff leer), wieder 0.
Erster Anlauf von cmp2 traf die Zeilen nicht (Complement bricht ohne `alive` der Gegenseite ab, info.rs:468 / NMEAInfo.cpp), deshalb `alive.Update` in beiden Treibern ergänzt.

## Neue Einordnungen (nmea, Rest)
- c_parse.rs:82-95 (Hex-NaN-Nutzlast): Android-Zweig `cfg!(target_os = "android")` für bionic-strtod (gdtoa hexnan). Die Funktion ersetzt das libc-`strtod` des Originals; die Mac-Referenz (Apple libm) verhält sich anders. Klasse C (libc-Verhalten, nur am Gerät/Android-Referenz prüfbar, covb.md nmea 5).
- ext.rs:97-98 `TransponderMode::new`: Rust-only `const fn`, im Original nur Standardkonstruktor. Klasse B, toter Code bleibt (Port 1:1).
