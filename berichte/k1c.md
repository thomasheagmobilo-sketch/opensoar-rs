# Welle k1c (Zweig k1, Basis 1b9038f)

## Nachweis (N=2000, Mac-Referenz gegen Rust)
- k1_filter SUMME 0, k1_wind SUMME 0, k1_flug SUMME 0 (je 2000 Zeilen).
- clippy --workspace --all-targets --offline -D warnings: sauber. cargo test --workspace --release --offline: gruen.
- basis_core 1690 ist laut vergleich/ci/erwartet.txt erwartet (nicht neu gelaufen, k1c beruehrt es nicht).

## Gegenversuche (Abweichungszeilen bei N=2000, Standardlauf; unmutiert 0/0)
| Mutant | Stelle | k1_flug | k1_wind |
|---|---|---|---|
| C4 | circling_computer gps_vario >= 0 -> > 0 | 517 | 0 |
| F3 | engine_noise_level > 500 -> >= | 1032 | 0 |
| F4 | engine_noise_level <= 350 -> < | 700 | 0 |
| F5 | dh > 1000 -> >= | 17 (neuer Generator, Sprung erst im Halteteil) | 0 |
| F6 | altitude_agl >= 300 -> > | 554 | 0 |
| F7 | update(time, 0.5, 20) -> 0.6 | 910 | 0 |
| W1 | untere Klemme 0.5 -> 0.4 | 0 | 9 |
| W1o | obere Klemme 1.5 -> 1.6 (Zusatz) | 0 | 28 |
| GV1 | `let i = 0;` | 0 | 128 |
| T1 | thermal_base t <= 0 -> < | 67 | 0 |
| T2 | thermal_base dh2 <= 0 -> < | 16 | 0 |
| M1 | timediff >= 1 -> > | 0 | 0 (k1c-Generator; NICHT aequivalent, seit k1d rot = 2, siehe unten) |
| M6 | `as i32` entfernt | 0 | 0 |

Aequivalente Mutanten (begruendet, nicht rot erwartet):
- M1: KORREKTUR (Widerleger, k1d/k1e): NICHT aequivalent. Bei timediff genau 1 ist quality 0, aber `vector * 0` ergibt bei unendlichem Windbetrag NaN statt 0; der Mutant laesst diesen Messwert weg. Die fruehere Begruendung ("override_time wirkt nur sinkend") war falsch. Praktisch nur mit unendlichem Wind erreichbar. Seit k1d im Generator (4 feste Listenfaelle), Mutant rot.
- M6: Summe < 2^31 (max 200 x 100 x 100 x 200), `as i32` also verlustfrei.
T1/T2 sind NICHT aequivalent; Suchgenerator vergleich/k1_tbase_grenz.py liefert Eingaben mit t==0 bzw. dh2==0.

## Abdeckung (Zeilen, covmess.sh computer 2000 k1_filter k1_wind k1_flug)
settings.rs 100 %, state.rs 100 %, thermal_recency.rs 100 % (Ziel 95 % erreicht, ueber neuen api-Fall-Typ).
Gesamt computer/: Zeilen 97,81 % (55 von 2511 offen), Regionen 97,78 % (vorher 90,8 %).
Unter 95 %: ground_speed_computer 80,0; cu_computer 86,4; average_vario_computer 91,5; measurement_list 92,9; thermal_base 92,3; store 93,3.

## Aenderungen
- ci/opensoar_k1_stand.patch (GlideRatioCalculator-Differenz); bau_ref_mac.sh: k1_terrain_stub fuer drv_k1_flug.
- drv_k1_flug (C++/Rust): api-Faelle (set/climb/tsrc/der/fl/trec); Generatoren k1_flug/k1_wind mit Grenzfaellen.

## NICHT uebersetzt / offen
- `impl TerrainHeights for RasterMap` (computer/src/thermal_base.rs:14-18): ist uebersetzt, aber nur ein 4-Zeilen-Durchreicher (get_height().get_value_or_0()) OHNE Aufrufer im Port; der Treiber nutzt die Hash-Testkarte (TestMap, k1_terrain_stub). Pruefung gegen echtes RasterTerrain gehoert in die Folgewelle mit BasicComputer/GlideComputer. Kein Merge-Hindernis (Widerleger).
- Dateien unter 95 % siehe oben.

## k1d/k1e (Widerleger-Auflagen aus wid_k1c, Stand 06.12.2026)
Kein Rust-Quelltext geaendert, nur Generatoren (Commit d0aaba1) und dieser Bericht.

Generatoren:
- gen_k1_wind.py: Sonderfaelle mit eigenem Zufallsstrom (Hauptstrom gegenueber k1c unveraendert, bei N=2000 29 Zeilen ersetzt): ekf600 (13 Zeilen, 599/600/601/640/700/1250 ungestoerte EKF-Schritte), alt100 (12 Zeilen, Hoehendifferenz genau 100), 4 feste Listenfaelle timediff genau 1 mit unendlichem Windbetrag.
- gen_k1_filter.py: jede 9. Zeile mit max_age genau = clock - time (1845 Schritte genau auf der Grenze bei N=2000).

Vor der Messung (Platte auf APFS umformatiert): cargo clean --release -p computer -p basis_core, cargo build --release --offline (Workspace); C++-Referenz neu: ONLY_LIB=1 bau_ref_mac.sh (467 Objekte, FAIL 0), bau_drv.sh k1_filter/k1_wind/k1_flug.

Nachweis `bash vergleich/vergleich.sh <modul> 2000` (je 2000 Zeilen):
- k1_filter SUMME 0, k1_wind SUMME 0, k1_flug SUMME 0 (k1_flug am Ende nochmals: SUMME 0).
- clippy --workspace --all-targets --offline -- -D warnings: sauber (exit 0, 0 Warnungen).

Gegenversuche (Mutant einbauen, cargo build --release -p computer, vergleich.sh N=2000; danach git checkout, Neubau, erneut gemessen):
| Mutant | Stelle | Modul | k1c | rot (k1e) | zurueck |
|---|---|---|---|---|---|
| X2 | wind_ekf_glue.rs `i >= 600` -> `> 600` | k1_wind | 0 (Luecke) | 10 (alle ekf600) | 0 |
| M1 | measurement_list.rs `timediff >= 1.0` -> `> 1.0` | k1_wind | 0 | 2 (liste) | 0 |
| X4 | store.rs `.abs() > 100.0` -> `>= 100.0` | k1_wind | 0 (Luecke) | 6 (alt100) | 0 |
| X6 | climb_average_calculator.rs `now > item.time + max_age` -> `>=` | k1_filter | 0 (Luecke) | 222 (13 je Falltyp, steigen 14) | 0 |
Gleiche Zahlen im Vorversuch mit festen Eingaben gegen die Referenzausgabe vom 05.12. (X2 10, M1 2, X4 6, X6 222; zurueck je 0). M1 und X4 sind duenn (2 bzw. 6 Zeilen), als Nachweis ausreichend.

Abdeckung computer/ (covmess.sh computer 2000 k1_filter k1_wind k1_flug, 06.12.): Zeilen 97,85 % (54 von 2511 offen), Regionen 97,81 % (67 von 3064); gegenueber k1c +1 Zeile in wind_ekf_glue.rs (98,0 %). Beleg: berichte/abdeckung_k1e_computer.txt.

Offene Entscheidung (Code NICHT geaendert): basis_core/src/time/delta_time.rs:33 `assert!(current_time.is_defined())` bricht auch im Release ab (Widerleger: negzeit_ein.txt, Rust exit 101). Die C++-Referenz bricht mit assert ebenso ab, die echte App (NDEBUG) aber nicht. Zeit < 0 erzeugt der Generator nie; average_vario/wave rufen ohne Zeitpruefung auf. Zu entscheiden: assert -> debug_assert (Verhalten wie App) oder so lassen (wie Referenz).
