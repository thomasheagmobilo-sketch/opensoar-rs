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
| M1 | timediff >= 1 -> > | 0 | 0 |
| M6 | `as i32` entfernt | 0 | 0 |

Aequivalente Mutanten (begruendet, nicht rot erwartet):
- M1: bei timediff == 1 ist quality 0, override_time wirkt nur sinkend.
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
- `impl TerrainHeights for RasterMap` (thermal_base.rs): nicht gegen echtes RasterTerrain geprueft; Treiber nutzt Hash-Testkarte (k1_terrain_stub).
- Dateien unter 95 % siehe oben.
