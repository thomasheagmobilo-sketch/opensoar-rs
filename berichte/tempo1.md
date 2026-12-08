# Welle tempo1: Kachel einsetzen (terrain_core)

## Ursache
`RasterTile::copy_from` (aufgerufen von `put_tile_data`) schrieb je Element `self.buffer.data.raw_mut()[dest] = ...`: pro Element neu geholter Slice, Grenzpruefung, Zaehler `dest`, Einzelzugriff `src[i]`. Dadurch keine Vektorisierung (i32 -> i16 Kuerzung). Rust-Zeit je Kachel lag bei ca. 2x C++ (tol2: 20,8 us gegen 9,4 us).

## Aenderung (nur sicherer Code, kein unsafe, kein SIMD-Modul, keine Cargo-Profil-Aenderung)
`terrain_core/src/tile.rs copy_from`: Zielbereich einmal als Slice `[..width*height]`, `chunks_exact_mut(width)` zip Matrixzeilen, innen `iter_mut().zip(&src[..width])`. Gleiche Semantik: Kuerzung `as i16`, lueckenlose Ablage Zeile an Zeile (Zielzeilenbreite = Matrixbreite wie in C++), Panik bei zu kleinem Puffer/zu kurzer Zeile bleibt. `width == 0` frueh beendet (chunks_exact_mut(0) wuerde paniken; Original tat nichts). Im Maschinencode: NEON xtn/uzp1 vorhanden.
SIMD in eigenem Modul war nicht noetig (Rust jetzt auf C++-Niveau).

## Messung (Mac arm64, Lastmittel 19-20, tdata je Kachel, 7 Laeufe a 15 Wiederholungen, abwechselnd, ns)
| Lauf | C++ | Rust vorher | Rust nachher |
|---|---|---|---|
| 1 | 12426 | 34947 | 12583 |
| 2 | 13314 | 27997 | 12927 |
| 3 | 13815 | 23020 | 11785 |
| 4 | 13431 | 24735 | 11511 |
| 5 | 12418 | 32888 | 13651 |
| 6 | 13072 | 22589 | 10974 |
| 7 | 13991 | 23054 | 11830 |
| Median | 13314 | 24735 | 11830 |

Faktor Rust/C++: vorher 1,86, nachher 0,89 (Rust vorher/nachher = 2,1x schneller). Zeit je Element: 0,18 ns (nachher) gegen 0,38 ns (vorher), 65536 Elemente je Kachel. Frueher Lauf (3 Wiederholungen, Rechner ~Last 20) bestaetigt: 15,2 / 19,5 / 13,5 us nachher gegen 27 / 60 / 94 us vorher. Streuung gross (Last), Aussage "Rust nachher ~ C++" belastbar, ein Vorsprung ggue. C++ nicht.

Nicht angefasst (Ursache anders, Faktor 1,25-1,3 unter Last nicht belastbar): `ScanLine` und HeightMatrix-Fuellung. Dort Ganzzahldivision `i*dx/size` je Punkt (wie C++) und `get_interpolated_xy` mit Einzelzugriffen; Messungen im selben Lauf: scan Rust 47-59 us gegen C++ 38-51 us je Linie (20000er-Mengen), hm 0,9-1,8 ms gegen 0,86-1,44 ms.

## Abnahme
- `vergleich.sh terrain 2000`: SUMME Abweichungen 0 (145121 Zeilen), mit C++-Treiber ref/drv_terrain.
- Gegenversuche (alle 6 rot, je Patch angewendet, release gebaut, vergleich.sh, zurueck): geo_raster_rundet 1877, hm_halbe_zeile 1310, interp_rundung_statt_abschneiden 9425, scan_schritt_x_rundung 1943, tile_einsetzen_plus1 12961, getheight_rand_y: Treiber-Panik (wie in tol2). `tile_einsetzen_plus1.patch` auf neuen Code nachgezogen (+1 beim 38. Element, gleicher Fehlersinn).
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: sauber.
- `cargo test -p terrain_core`: gruen (0 Modultests; Pruefung laeuft ueber den Differenztest). Abdeckung: cargo llvm-cov nicht installiert; geaenderte Funktion wird vom Differenztest und tile_einsetzen_plus1 (rot) erreicht, keine neuen Zweige ausser `width == 0`-Frueh-Ausstieg (in Eingaben nicht abgedeckt, 1 Zeile, Original ebenfalls ohne Wirkung).

## Offene Kandidaten
1. `ScanLine`/HeightMatrix: Division je Punkt durch inkrementelle exakte Ganzzahl-Schritte ersetzen (Quotient/Rest nachfuehren, Trunkierung Richtung 0 beachten), Ausgabe-Slice vorab schneiden.
2. `put_overview_tile` (Schrittkopie mit skip): `step_by` und Zeilen-Slices.
3. Benchmark auf ruhigem Rechner wiederholen.
