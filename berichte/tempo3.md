# tempo3: tdata (PutTileData) und ovtile (PutOverviewTile)

## Ursache (gemessen, nicht vermutet)
1. **Die Spalte "Instruktionen je Kachel" zaehlte fast nur den Treiber, nicht den Kern.** bench.sh zieht den Prozess "nur Aufbau"
   vom Prozess "mit Messung" ab. Bei tdata/ovtile erzeugt der Messprozess aber vor jeder Wiederholung 64 Matrizen
   (65536 Werte je Kachel, `genval`) - ausserhalb der Zeitmessung, innerhalb der Zaehlung. Beleg: neue Bench-Art `matgen`
   (erzeugt nur die Matrizen), Mac arm64, 201 Wiederholungen, Median aus 5 Prozessen, Instruktionen je Kachel:
   C++ 2 401 989, Rust vorher 2 464 637. Der Kern (mit Messung minus matgen) liegt bei wenigen Tausend je Kachel
   (rechnerisch tdata: 16 aktive Kacheln x 65536 Werte, 11 Instr. je 32 Werte = rund 5 600 je Einheit) und geht lokal in der
   Streuung der Prozesszahl unter (4 000-10 000 je Einheit). Ueber 99 % der gemeldeten 2,44 M / 2,81 M sind also Matrixerzeugung.
2. **Das Mehr von Rust lag in dieser Erzeugung:** `Vec<Vec<i32>>`, je Kachel 256 Zeilen-Allokationen, je Wert ein laengerer Weg als im
   C++-Treiber (dort ein Block `Mat::data` + Zeilenzeiger).
3. **Der Kern war nicht unvektorisiert.** Der Hinweis der Netz-KI (doppelte Indizierung, i32->i16 nicht vektorisiert, Nullsetzen) traf
   nicht zu: `copy_from` war schon vor tempo3 NEON (`uzp1`, 32 Werte je Durchlauf, Disassemblat geprueft); Nullsetzen geschieht nur bei
   der Erstanlage des Puffers, nicht in der Zeitschleife. Der echte Unterschied zum Original: die Rust-Eingabe war zeilenweise
   verstreut (256 Einzelbloecke, je Zeile Laengen- und Ueberlappungspruefung), C++ liest aus einem Block. ovtile holte je Zeile
   `m.rows[r*skip]` (zwei Speicherzugriffe) und lief mit `step_by`.

## Aenderung (kein unsafe, kein SIMD-Modul; `#![forbid(unsafe_code)]` unveraendert)
- `terrain_core/src/tile.rs`: `HeightMatrixIn` ist jetzt ein Block (`data: &[i32]`, zeilenweise, wie jas_matrix: `rows_[y]` zeigt in einen
  Block). `copy_from` = ein Durchlauf `narrow_into(dst, src)` (zip, Laengen-Assert vorab) statt 256 Zeilendurchlaeufe.
- `terrain_core/src/tile_cache.rs`: `put_overview_tile` laeuft ueber `chunks(skip*cols)` (Zeile) und `chunks(skip)` (Spalte), Asserts vorab,
  keine Grenzpruefung im Inneren.
- Treiber `drv_terrain.rs`: Matrix als ein Block, `mat` mit `inline(never)` (eingesetzt mit festem mode war die Schleife 62 statt 38 Instr.
  je Wert lang). Beide Treiber: Bench-Art `matgen`.
- `vergleich/bench.sh` + `bench/terrain.arten`: optionale 5. Spalte "Abzugs-Art". tdata/ovtile ziehen jetzt `matgen` ab (51 Wiederholungen),
  die Instr-Spalte auf GitHub zeigt damit den gemessenen Kern statt der Matrixerzeugung. **Die Instr-Werte von tdata/ovtile sind deshalb
  nicht mehr mit den alten 2,44 M / 2,81 M vergleichbar** (alte Zaehlweise unten zum Vergleich).

## Abnahme
- `vergleich.sh terrain 2000`: SUMME 0 (147 747 Zeilen). k1_filter, k1_flug, k1_wind, k2b_wp je 2000: SUMME 0.
- Gegenversuche (jeder baut, jeder rot gegen C++, terrain 2000): 5/5.
  tile_einsetzen_plus1 13 137 · tdata_letzte_zeile_fehlt 17 606 · ovtile_start_versetzt 94 097 · ovtile_zeile_15_statt_16 59 609 ·
  ovtile_letzte_zeile_fehlt 89 196. `tile_einsetzen_plus1` und `ovtile_start_versetzt` trafen die tempo2-Schleifen und passten nicht mehr
  (`git apply --check` rot) -> gleicher Fehlersinn neu gezogen. Alle 12 Patches in `vergleich/mutanten/terrain` passen wieder.
- Neue Rust-Tests (7): `narrow_into` jede Laenge 0..=200 gegen Einzelzuweisung (Reste zu 32er-, 4er-, Einzelschritt, Werte ausserhalb i16),
  `copy_from` gegen den Zeilenweg, `put_overview_tile` 2400 Zufallsfaelle gegen Einzelindex-Fassung nach RasterTileCache.cpp
  (Masse 0, 1, 15, 16, 17, ... nicht Vielfache von 16, Kuerzung am Rand, Start ausserhalb), zu kurzer Block -> Panik.
- `cargo clippy --workspace --all-targets --offline -- -D warnings` sauber, `cargo test --workspace --offline` gruen.

## Messung (lokal Mac arm64, Last 17-75 durch fremde Laeufe: nur Hinweis, belastbar erst GitHub)
Instruktionen je Kachel, alte Zaehlweise (Messprozess minus Aufbau, 9 Wdh., Median aus 5):

| Art | C++ | Rust vorher | Rust nachher |
|---|---|---|---|
| tdata | 2 421 165 | 2 502 433 | 2 300 957 |
| ovtile | 2 424 489 | 2 495 216 | 2 296 717 |
| nur matgen | 2 401 989 | 2 464 637 | 2 273 388 |

Zeit (bench.sh terrain 11, ns je Kachel, Faktor Rust/C++; Rust vorher = Kern 74da4ee mit matgen-Treiber):

| Art | vorher | nachher |
|---|---|---|
| tdata | 0,988 · 1,004 | 1,028 · 0,998 · 0,960 |
| ovtile | 1,291 · 1,274 | 0,913 · 0,926 · 0,904 |

Uebrige Arten im Nachher-Lauf: height 0,88, interp 0,99, scan 0,81, hm 0,93, mheight 0,69 (Streuung bei dieser Last gross; der Code dieser
Arten ist unveraendert).

## Offen / ehrlich
- **tdata war lokal schon vorher gleich schnell (Faktor ~1,0).** Den GitHub-Abstand 1,17-1,26 konnte ich auf dem Mac nicht nachstellen;
  dass die Blockmatrix ihn auf Neoverse-N2 schliesst, ist begruendet (ein zusammenhaengender Lesestrom statt 256 verstreuter Zeilen),
  aber erst durch den GitHub-Lauf belegt. ovtile ist lokal klar umgekehrt (1,28 -> 0,91).
- Der Kernwert in Instruktionen ist lokal nicht aufloesbar (Streuung >= Messwert); GitHub mit perf und Kernbindung zeigt ihn nach dem Push.
- Referenz-Objekte (497 .o) wurden aus `/Volumes/Arbeit/bau/opensoar_rs/ref/objt_mac` kopiert (nur gelesen; ref/ und bau_ref_mac.sh per diff
  gleich), weil der Neubau bei Last 60 nicht vorankam; bau_ref_mac.sh lief danach mit 497 Objekten, FAIL 0.
