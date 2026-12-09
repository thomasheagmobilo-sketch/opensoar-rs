# Welle tol2 (06.12.2026): Terrain-Vergleich mit Werten, Ausgangszeit

Zweig `tol2` (master b4a50c1 + tol1). Am Rust-Code (terrain_core) wurde nichts gelockert und nichts beschleunigt; geaendert sind nur die beiden Pruefreiber und `bau_drv.sh`.

## 1./2. Werte neben den Hashes

`vergleich/drv_terrain.cpp` und `terrain_core/src/bin/drv_terrain.rs` geben jetzt zusaetzlich zu den unveraenderten FNV-Hashes (eigene Felder, exakt, Schaerfe fuer Mutanten) Werte aus. Alles Ganzzahlen (Terrainhoehe bleibt exakt), kein `;`, je Eingabezeile genau eine Ausgabezeile.

Baustein `stat1` (identisch in C++ und Rust): ` <Marke> n min max summe R k <Summe je Zeilengruppe>.. P k <Stichprobe>..`
- Zeile = Breite des Blocks (bei 1-D-Folgen n/32 aufgerundet), hoechstens 32 Gruppen.
- Stichprobe: jedes max(16, n/40)-te Element, das letzte, bei Blockbreite > 0 zusaetzlich rechte obere und linke untere Ecke.

Wo:
| Ausgabe | neues Feld am Zeilenende | Inhalt |
|---|---|---|
| `V ...` (scan, mscan) | `ST` | min/max/Summe/Gruppensummen/Stichprobe der n Werte |
| `HM ...` (hmfill) | `ST` | wie oben, Blockbreite = w |
| `S ...` (state, alle Ladebefehle, load) | `TS gmin gmax gsumme TT k (min max summe)*8 TF ...` | ueber alle geladenen Kacheln; je erste 8 Kacheln min/max/Summe; `TF` = stat1 der ersten geladenen Kachel |
| `S ...` | `OV ...` | stat1 der Uebersicht (Blockbreite = Uebersichtsbreite) |

Groesse: Zusatz je Zeile in 200 Faellen hoechstens 1196 Byte (Grenze 2 KB), mittlere Zeile 279 Byte. (Die schon vorher langen `P`-Zeilen mit der Anforderungsliste sind nicht von tol2.)

Ergebnis: `cd vergleich && bash vergleich.sh terrain 2000` -> `SUMME Abweichungen: 0`, 145121 Zeilen (zweimal gemessen: nach den Werten und nach Einbau des Bench-Befehls, jeweils mit frisch gebauten Treibern).
`bau_drv.sh` kannte `terrain` nicht (kein `-fno-access-control`); Zeile ergaenzt, wie in `bau_ref_mac.sh`.

## 3. Terrain-Gegenversuche

Beim ersten Durchgang gab es keinen Terrain-Gegenversuch (`vergleich/mutanten/` hatte nur `beispiel`, `karte1`, `karte2`). Nachauftrag: 6 Gegenversuche angelegt in `vergleich/mutanten/terrain/` (`*.patch` + `erwartung.txt`, Format wie `karte2`; ein Ordner `karte3` gibt es in diesem Baum nicht). Alle auf der Rust-Seite von `terrain_core`, je ein Patch, jeder `git apply --check` sauber.

Messung je Patch: anwenden, `cargo build --release --offline`, Treiber gegen die einmal erzeugte C++-Ausgabe von `gen_terrain.py 2000` (145121 Zeilen, gleiche Eingabe wie `vergleich.sh terrain 2000`), Patch zurueck. Danach Stand ohne Patch neu gebaut: Ausgabe byte-gleich zur C++-Referenz (0 Abweichungen).

| Gegenversuch | Stelle | abweichende Zeilen | davon mit Aenderung in den Wertefeldern (ST/TS/TF/OV) |
|---|---|---|---|
| `tile_einsetzen_plus1` | `tile.rs copy_from`: ein Element (Index 37) um +1 | 12961 | 12945 (Summe/Stichprobe um 1) |
| `getheight_rand_y` | `tile_cache.rs get_height`: `p.y > size.y` statt `>=` | Abbruch des Treibers (Panik) nach 2816 Zeilen | - |
| `interp_rundung_statt_abschneiden` | `buffer.rs`: Interpolation rundet statt abzuschneiden (Ausschlag +-1) | 9425 | 3264 |
| `scan_schritt_x_rundung` | `buffer.rs scan_line`: x-Schritt gerundet statt abgeschnitten | 1943 | 1943 |
| `hm_halbe_zeile` | `height_matrix.rs fill`: Start eine halbe Zeile versetzt | 1310 | 1310 |
| `geo_raster_rundet` | `map.rs get_height`: `project_coarse_round` statt `project_coarse` | 1877 | 0 (nur `H`-Zeilen, die keine Wertefelder haben) |

Alle 6 rot. Als kleine Ausschlaege fuer spaetere Toleranzpruefungen taugen `tile_einsetzen_plus1` (+1 an einer Stelle) und `interp_rundung_statt_abschneiden` (+-1 Hoehe); beide sind in den Wertefeldern sichtbar (Summe/Stichprobe weichen um 1 bzw. wenige Meter ab). Hinweis: Die Hashes fangen jede Abweichung ohnehin; "nur in den Wertefeldern sichtbar" ist bei unveraenderten Hashes nicht herstellbar, die Wertefelder zeigen aber die Groesse des Ausschlags. Das Tool `abstand.py` kann damit spaeter den Abstand gegen eine Terrain-Toleranz messen.

Einbindung in CI: `.github/workflows/gegenversuch.yml` findet Ordner unter `vergleich/mutanten` selbst (`find ... -type d`, Plan ueber `vergleich/ci/mutanten_plan.py`; Modul `terrain` hat `gen_terrain.py` und Binaer `drv_terrain`), keine Aenderung noetig. `mutanten_plan.py` selbst wurde nicht gelaufen (kein GitHub-Lauf lokal).

## 4. Ausgangszeit (Mac, Apple clang -O2 gegen Rust release, gleiche Eingabe, Checksummen beider Seiten identisch)

Messweg: Befehl `bench <pfad> <wiederholungen> <menge>` in beiden Treibern (kein Teil des Vergleichs, kommt in keiner Generator-Eingabe vor); `std::chrono::steady_clock` bzw. `std::time::Instant`; je Lauf 7 Wiederholungen, Median; 5 Laeufe abwechselnd C++/Rust, ausgewiesen ist das Minimum der Mediane. Eingabe `/Volumes/Arbeit/bau/tmp/bench_terrain_ein.txt`: Karte 2048x2048, 64 Kacheln zu 256x256, vollstaendig geladen, Zufallspositionen (LCG, gleich auf beiden Seiten).

ACHTUNG Messguete: Der Rechner lief mit Lastmittel ~126 (viele andere Fenster). Einzelwerte streuen bis Faktor 2-9 (Rust tdata 20,8 bis 190 us). Die Tabelle ist darum eine Obergrenze der Zeit je Seite, Faktoren unter 1,3 sind nicht belastbar. Vor der Tempo-Welle auf ruhigem Rechner wiederholen.

| Pfad | Einheit | C++ ns | Rust ns | Faktor (Rust/C++) |
|---|---|---|---|---|
| Kachel einsetzen (`PutTileData`, Matrix 256x256 -> Puffer + Uebersicht/Max) | je Kachel | 9 440 | 20 813 | 2,2 |
| Hoehe aus Raster (`GetHeight`) | je Abfrage | 354 | 294 | 0,83 |
| Interpolierte Hoehe (`GetInterpolatedHeight`) | je Abfrage | 342 | 334 | 0,98 |
| `ScanLine`, 2048 Punkte, interpoliert | je Linie | 129 045 | 170 868 | 1,32 |
| HeightMatrix fuellen 256x256, interpoliert (Geo-Projektion + Interpolation) | je Fuellung | 3 513 101 | 4 391 344 | 1,25 |
| Hoehe ueber Geopunkt (`RasterMap::GetInterpolatedHeight`, Projektion + Interpolation) | je Abfrage | 493 | 473 | 0,96 |

"Schattierung" (Hangschattierung, Farbrampen) liegt nicht in `terrain_core`/`drv_terrain`, sondern im Renderer; sie ist hier nicht gemessen. "Kachel dekodieren" (jasper/JPEG2000) ist im Treiber durch synthetische Matrizen ersetzt; gemessen wird das Einsetzen in den Cache.

## Kandidaten fuer die erste Tempo-Welle

1. Kachel einsetzen (`put_tile_data`, 2,2x langsamer, groesster Faktor): Zeilenweise Block-Kopie/Umwandlung i32 -> i16 und Min/Max/Summen-Pass als SIMD (NEON) mit sicherem Skalar-Rueckfallweg; Kacheln unabhaengig, also ggf. Parallelitaet je Kachel (Arbeitsteilung, Ergebnis unabhaengig von der Reihenfolge). Exakt bleiben: alle Ganzzahlfelder (Puffer, Uebersicht, Max-Hoehe, Hashes `tiles`, `ov`, `max`), Sonderwerte -32768 und Klemmung.
2. `ScanLine` und HeightMatrix-Fuellung (1,25-1,3x langsamer, hoechste absolute Zeit): Interpolation als Ganzzahl-/FMA-SIMD ueber mehrere Punkte, Schritttabellen statt Division je Punkt; HeightMatrix zeilenweise parallel. Exakt bleiben: `V`/`HM`-Hash und Werte der Hoehen (Ganzzahl-Ergebnis); toleriert werden koennten erst Gleitwert-Zwischenfelder, die heute nicht ausgegeben werden.
3. Geo -> Raster-Abfrage (`mheight`/`minterp`, Faktor ~1, aber haeufigster Aufruf der Karte): Projektion mit FMA und vorberechneten Skalen, Kachel-Zwischenspeicher (letzte Kachel) fuer `get_height`. Hier sind Gleitkommafelder beteiligt: Rundung auf Rasterposition kann am Pixelrand um 1 kippen -> nur mit `grenzfeld`/Pixel-Regel (`pix 1`), Hoehe selbst bleibt exakt je Rasterposition.

## 5. Vorschlag `toleranz/terrain.tsv` (nur Text, NICHT angelegt; Freigabe Eigentümer)

Stand heute enthalten alle Terrain-Ausgaben nur Ganzzahlen oder Bit-Hex der Geometrie (`proj`, `mmisc`, `mgint`); darum sind alle Zeilen `exakt`, bis die Tempo-Welle Gleitwerte einfuehrt:

    # typ  feld  art    grenze einheit grenzfeld kodierung begruendung
    *      *     exakt  -      -       -         -         Terrainhoehe aus Raster ist Ganzzahl (Eigentümer 06.12.); Hashes, Summen, Stichproben exakt
    proj   *     ulp    4      -       -         f64       Projektion: Mathe-Kern, hoechstens 4 ULP (nur wenn Rust FMA nutzt)
    mmisc  *     ulp    4      -       -         f64       wie proj
    mgint  *     abs    0.001  m       -         f64       Position 1 mm (nur nach Messung, Obergrenze)
    minterp *    exakt  -      -       -         int       Hoehe je Rasterposition exakt; Kippen der Position nur ueber pix 1 mit Grenzfeld (noch nicht ausgegeben, erst in der Tempo-Welle einzufuehren)

Zusaetzlich fuer spaeter: Gleitwert-Interpolation/Neigung `abs 0.01` (m) bzw. `rel`, sobald der Treiber solche Felder als Gleit-Hex ausgibt. Terrain-Mutanten liegen seit dem Nachauftrag vor (siehe 3).

## Offen
- gegenversuch.yml mit dem neuen Ordner `terrain` auf GitHub laufen lassen (kein Push hier).
- Benchmark auf ruhigem Rechner wiederholen (Lastmittel war ~126).
- Schattierung (Renderer) und Kachel-Dekodierung (jasper) separat messen.
- `ref/objt_mac` wurde aus `opensoar_rs_k1` hierher kopiert (nicht eingecheckt).
