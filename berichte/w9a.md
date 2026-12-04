# Bericht Welle w9a: terrain_core (OpenSoar src/Terrain -> Rust)

## Übersetzt (wc -l)
terrain_core/src: buffer.rs 344, height_matrix.rs 62, intersection.rs 243, lib.rs 17, libcxx_sort.rs 545 (libc++-Introsort exakt), map.rs 217, projection.rs 95, scan_line.rs 262, settings.rs 57, tile.rs 152, tile_cache.rs 437, types.rs 189, worldfile.rs 316 (zusammen 2936). Treiber: bin/drv_terrain.rs 606, vergleich/drv_terrain.cpp 413, vergleich/gen_terrain.py 438.
Abgedeckt: RasterProjection, RasterBuffer, RasterTile, RasterTileCache (Kachelauswahl/PollTiles, Overview, Speichern/Laden aus Puffern), RasterMap, Intersection, WorldFile, HeightMatrix (nur GL-Variante mit GeoBounds), TerrainSettings. Nur std, `#![forbid(unsafe_code)]`, kein FMA.

## Prüfung
`./vergleich/vergleich.sh terrain 2000`: Mac SUMME Abweichungen: 0 (137892 Zeilen). Poco (poco_mit_sperre.sh, 2000): terrain 137892/137892/137892, C-rc=0, ANDROID SUMME Abweichungen: 0.
Fallzahlen bei N=2000 (Referenzausgabe): height 8476, interp 8184, scan 6790 (Zeilen V 10258 inkl. Overview), poll 5140, tdatas 3097, load 3094 (1694 Fehlerfälle: Premature end 802, Header 576, Bad tile index 286, Bounds 30), minterp 3480, mscan 3468, mheight 3363, mfint 3083, fint 2837, mgint 2118, gint 1419, mmisc 1750, hmfill 1635, hmq 1456, proj 1456, wf 1820, ts 1456, findseg 1456, save 364, starttile 555. Alle >= 250.
Gezielt: Wasser/Sonderwerte und TERRAIN_INVALID (-32768, 40000, 65543 ...), Punkte außerhalb der Karte, Gleichstände der Distanz (bigpoll, 40x20 Kacheln, Sortierung über MAX_ACTIVE_TILES), radius-Überlauf (4294967295), Cache mit Kürzung/Bitfehlern.
Gegenversuche (ROT, danach zurückgenommen, wieder 0): (1) t11.is_special() in Interpolation entfernt: 1474 Abweichungen; (2) radius+255 statt +256: 118 Abweichungen.
`./pruefe.sh`: rtree, terrain, trace_wp, Unit-Tests (9/0) grün; Android-Teil läuft über dasselbe Skript (airspace, basis_core 0 Abweichungen gesehen, Ausgabe wurde vom tail-Filter gekürzt).

## NICHT ÜBERSETZT
jasper/*, Loader.cpp-Decoderteil, TerrainRenderer, RasterRenderer, Thread/AsyncLoader, ZzipStream, RasterTerrain.cpp (Datei, Zip, Profil, Guard; eigene Entscheidung: reine I/O-Hülle, die Kernlogik liegt in RasterMap/RasterTileCache), Marker-Segment-Dekodierung (Skip/MarkerSegment), HeightMatrix-Variante mit WindowProjection (Nicht-GL).

## Nicht oder nur eingeschränkt geprüft (ehrlich)
- Heapsort-Zweig der libc++-Sortierung praktisch nicht erreichbar, nur übersetzt.
- Teilgeschriebenes Overview bei vorzeitigem Dateiende: Hash schließt Daten bei Fehlern aus.
- Eingabebereiche begrenzt, wo das Original per assert abstürzt (ungültige Winkel, Resize ohne Reset mit geladenen Kacheln, GeoPoint mit lat > 180 Grad). Undefiniertes Verhalten nicht nachgebildet.
- Kachelmaße: Treiber normiert uninitialisierte Felder (end/distance/request) des Originals.
