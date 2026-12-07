# tempo2: ScanLine, HeightMatrix, put_overview_tile

## Ursache
Je Punkt einer Scanzeile eine Ganzzahldivision `i*dx/size`; put_overview_tile mit Einzelindizes samt Grenzpruefung je Pixel.

## Aenderung
- `terrain_core/src/dda.rs`: Quotient und Rest werden fortgeschrieben (Betrag, Vorzeichen danach, Rundung gegen 0).
  Exakt, solange |d|*n in i32 passt; sonst Rueckfallweg mit der alten Wrapping-Formel (C++-int-Ueberlauf). n<=0 und i32::MIN ebenfalls Rueckfallweg.
- buffer.rs: ScanLine/HeightMatrix nutzen Dda und Zeilen-Slices; Rastergroesse einmal vorab geholt (`interp_raw`).
- tile_cache.rs: put_overview_tile mit chunks_mut/step_by, Asserts vorab. Kein unsafe, kein SIMD-Modul noetig.

## Abnahme
- `vergleich.sh terrain 2000`: SUMME 0 (147747 Zeilen), mit erweitertem Generator (negative Koordinaten, grosse Skalen, Ueberlauf).
- Zusatztest `gleich_alte_formel_zufall` in dda.rs: >4 Mio. Werte inkl. negativer und ueberlaufender gegen die alte Formel; Grenz- und Rundungstests. `cargo test -p terrain_core` gruen.
- `cargo clippy --workspace --all-targets --offline -- -D warnings` sauber.
- Gegenversuche (vergleich/mutanten/terrain): alle 9 rot. Neu: dda_uebertrag_verschoben (SUMME 3200), dda_startrest_negativ (Panik), ovtile_start_versetzt (94103); scan_schritt_x_rundung neu gezogen (2410). Alte: hm_halbe_zeile 1310, geo_raster_rundet 1877, interp_rundung_statt_abschneiden 10121, tile_einsetzen_plus1 13137, getheight_rand_y (Panik).

## Messung
7 Wiederholungen im Wechsel C++ / Rust vorher (tempo1) / Rust nachher, Median ns je Einheit, Lastmittel 22-27 (Mac stark belastet, Verhaeltnisse trotzdem im Wechsel gemessen).

| Pfad | C++ | Rust vorher | Rust nachher | vorher/nachher | nachher/C++ |
|---|---|---|---|---|---|
| scan | 97738 | 107016 | 76119 | 1,41 | 0,78 |
| hm | 2808517 | 2978209 | 2310219 | 1,29 | 0,82 |
| ovtile | 5162 | 7473 | 6235 | 1,20 | 1,21 |
| tdata | 12749 | 12690 | 12717 | 1,00 | 1,00 |

Vorbehalt: Faktoren <1,3 (hm 1,29, ovtile 1,20) nur mit Vorbehalt, wegen der Last. Pruefsummen aller drei Treiber je Pfad gleich (ovtile/tdata geben 0 aus, dort traegt nur der Differenztest).

## Offen
- put_overview_tile bleibt etwa 1,2x langsamer als C++ (Kandidat: SIMD-Konvertierung i16, wuerde unsafe in abgegrenztem Modul brauchen).
- Messung unter ruhiger Last wiederholen.
