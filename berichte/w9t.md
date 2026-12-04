# w9t: Topography ohne Darstellung nach Rust (topography_core)

## Übersetzt (Rust, Zeilen)
bits 71, convert 25, index 211, lib 22, mapprimitive 64, mapsearch 66, mapshape 559, mapstring 138, maptree 174, mapxbase 188, shape_file 52, strto 110, topography_file 244, topography_store 103, utf8 56, xshape 121, xshape_point 11, zipdir 81; Treiber bin/drv_topo.rs 558.
Prüfstücke: vergleich/drv_topo.cpp 585, vergleich/gen_topo.py 647 (Zeilen aus wc -l).

## Prüfung Mac
`cargo build --release; ./vergleich/vergleich.sh topo 2000` -> SUMME Abweichungen: 0, Zeilen gesamt 2000.
Fälle je Befehl (2000er-Lauf): shp 300, tree 300, dbf 300, xsh 300, upd 400, store 300, idx 100.
Zusatz: Seeds 1-4 (einmal 1-3 nach der letzten Erweiterung) à 6000 Zeilen, 0 Abweichungen.
Kantenfälle (gen_topo.py, Koordinator-Auftrag): upd und tree erzeugen Suchrechtecke mit Kanten exakt auf Shape-Bounds, Dateigrenzen und qix-Knotengrenzen (gleiche double-Werte; Suche +-4 ULP um x/RAD_TO_DEG, weil das Original RAD_TO_DEG ungenau hat). Etwa 45 % der upd-Abfragen haben eine exakte West-Kante. Neu für Abdeckung: Grossbuchstaben-Endungen, Beschädigung smallsize/shortsize/negparts/negmulti, UTF-8 mit 5-/6-Byte-Anfang, TPL-Überlaufzahlen, sehr langer TPL-Name, qix depth=0 und negative Unterknotenzahl, DBF-D-Feld Breite 3.
Andere Module (Workspace-Bau, je 500 Zeilen): alle 0, ausser basis_core 408 (Apple-libm, laut berichte/m17.md schon vorher bekannt, auf dem Poco 0).
Ablehnungen des Originals sind abgedeckt (xsh Malformed 113, upd Malformed 36, upd Failed 27, shp fail 32, dbf fail 30).

## Gegenversuche (eingebaute Fehler -> ROT, danach zurückgenommen -> 0)
1. maptree.rs: Überspring-Offset `numshapes*4+4` auf `+0` -> tree 84 Abweichungen, SUMME 112.
2. topography_file.rs: Skalenfaktor 0.75 auf 0.7 -> upd 17 Abweichungen.
3. (Koordinator) convert.rs `convert_rect`: minx * (1.0+f64::EPSILON) -> jetzt ROT: topo 2000 SUMME Abweichungen 24 (vorher 0). Zurückgenommen (grep EPSILON = 0), wieder 0.
Alle zurückgenommen, wieder 0.

## Abdeckung (abdeckung.sh topo 2000 topography_core, berichte/abdeckung_topo.txt)
Gesamt Zeilen 87,2 % (209 von 1633 verfehlt; vorher 85,2 %). target_cov gelöscht. Verbleibend, begründet:
- mapstring.rs (113 Zeilen, 0 %): msStringSplit/Trim-Hilfen sind im Original nur von Code ausserhalb der Topography-Kette (Mapserver) benutzt, von TopographyFile/Store nicht aufgerufen; getreu übersetzt, aber nicht erreichbar über drv_topo.
- mapsearch.rs ms_rect_intersect/ms_point_in_rect, mapprimitive numpoints/numlines/ms_free_shape, bits ms_flip_bit/Teile von ms_set/clear: ungenutzte shapelib-Hilfen, kein Aufrufer in der Kette.
- xshape.rs import_shape_point_gl: Zweig für `ENABLE_OPENGL`, im Referenzbau (Index_GL-Variante) nicht aufgerufen.
- zipdir.rs Default/Seek-Ende: Prüfstützen für die Datenquelle, nicht Teil des Originals.
- topography_file.rs "Empty shapefile"/"Too many shapes": nur über Dateien mit 0 bzw. >256 Mio. Shapes erreichbar (Kopf der .shx), verfälschter Kopf wird vom Original vorher abgelehnt; defensive Zweige.
- mapshape.rs/mapxbase.rs Rest: defensive Zweige (Seitenladefehler bei bereits geprüften Größen, Reallocfehler `panParts==NULL`, `.DBF`-Rückfall auf Kleinbuchstaben-Variante bei gleichzeitig fehlender Datei), die mit Speicherdateien nicht auslösbar sind.

## Prüfstützen (nur Datenquelle)
zzip: im C++-Treiber ersetzen zzip_file_open/zzip_open/zzip_fread/zzip_pread/zzip_seek/zzip_close/zzip_dir_free durch Speicherdateien. Die Rechnung (shapelib, Topography) ist das Original.

## NICHT übersetzt (später)
Renderer, Thread.cpp, TopographyGlue (Datei-/Zip-Hülle).
GL-Zweig: BuildIndices, Thinning, Triangulate, GetIndices, ShapePoint-Umrechnung (nur Index-Parser in GL-Variante geprüft).
mapstring: übersetzt, nur soweit erreicht differenzgeprüft.

## Nicht erzeugte UB-/Absturzfälle
Offset 0 im SHX, nRecords==0, Multipoint mit 0 Punkten, korrupte qix-Offsets mit Rekursion, NaN-Bounds, strtod mit hex/inf/nan, CR/NUL im .tpl, ".shp" im Verzeichnisanteil, Dateinamen <4 oder >1023 Zeichen, DBF-Offset-Überlauf, LoadAll auf nicht ladbaren Dateien (terminate), uninitialisiertes ultra_icon, nRecLen=0.
Zusätzlich: XShape-Konstruktor im Original schreibt die Punkte mit Index der behaltenen Linie; zu kurze Linien vor langen würden fremde Daten lesen (UB), daher erzeugt gen_topo.py zu kurze Linien nur hinten.

## Poco
`poco_mit_sperre.sh ... 2000 topo` (Wiederholung nach den Kantenfällen und Abdeckungs-Erweiterungen, 01.12.): topo Zeilen 2000/2000/2000 (Rust/C++ Android/Poco), C-rc=0, Abweichungen 0; ANDROID SUMME Abweichungen: 0. (Skript-Exitcode 143 stammt vom abschliessenden pkill, nicht vom Test.)
