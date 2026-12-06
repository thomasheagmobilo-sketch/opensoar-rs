# Welle karte1: Kartenprojektion + Pixel-Typen als Rust (06.12.2026)

## Umfang
Neue Kiste `projection_core` (ohne unsafe, ohne neue Fremdkisten): Projection, WindowProjection, MapWindowProjection (Kartenmassstab-Liste, Suchen/Schritt/Setzen), ChartProjection, CompareProjection, Layout (Skalierung), ui/dim (PixelPoint, PixelSize, PixelRect, BulkPixelPoint). Rechenkerne aus math_core/geo_core wiederverwendet. Nicht angefasst: SkySight, Reward, Profile/Keys, O2, andere App.

## Messung (Original-C++ strenges IEEE `-O2 -ffp-contract=off`, ohne fast-math, gegen Rust, Hex-Bits)
- `vergleich.sh karte1_proj 2000`: SUMME Abweichungen 0; N=6000 (andere Saat): 0.
- Treiber `vergleich/drv_karte1_proj.cpp` / `projection_core/src/bin/drv_karte1_proj.rs`, Generator `gen_karte1_proj.py` (Zufall + Grenzfaelle: Mitte zweier Massstabsstufen, 1-Pixel-Verschiebung, feste Treffer fuer `<= max_delta`).

## Gegenversuche (N=2000, jeder rot; Patches unter vergleich/mutanten/karte1/, erwartung.txt)
| Name | Fehler | Abweichungen |
|---|---|---|
| pixel_plus1 | Pixel +1 | 760 |
| achsen_vertauscht | x/y vertauscht | 732 |
| drehrichtung | Drehsinn | 888 |
| rundung_abschneiden | uround -> Abschneiden | 63 |
| grenze_gleich | Grenzvergleich | 98 |
| div_gleitkomma | Ganzzahl- statt Gleitkommadivision | 395 |
| breitenklemme | Breitenklemme +-80 Grad | 290 |
| vergleich_kleiner | `<=` -> `<` (CompareProjection) | 24 |
| mitte_schiebung | Mitte `/2` -> `>>1` (negativ) | 107 |
| sichtbar_rand | Rand sichtbar | 79 |
Anfangs grün (Testluecken, behoben): vergleich_kleiner (0, Grenzfall trat zufaellig nur bei ca. 0,7 % der Verschiebungsfaelle auf -> feste Grenzfaelle + eigener Fallgenerator), grenze_gleich (0 -> Mitte-der-Stufen-Fall), mitte_schiebung.

## Abdeckung (covmess, `berichte/covc_projection_core.txt`)
Zeilen 96,57 % (671 Zeilen, 23 verfehlt), Regionen 96,87 %. Luecken: layout.rs 40 % (Hilfsfunktionen int/double), chart_projection.rs 84 %.

## Gleitkommafallen
- Original im echten Bau mit -ffast-math (siehe FMA-Bericht); Mass hier: strenges IEEE. Gegen die echte APK nur ULP-nah erwartbar.
- float/double: fastcosine/Winkelumrechnung in double, Skalierungsfaktor (Layout) als Ganzzahl-Schiebung.
- Rundung: uround, int-Abschneiden Richtung 0, `/ 2` vs `>> 1` bei negativen Werten.
- UB im C++ bei double->int ausserhalb des Bereichs: Rust saettigt, Generator haelt Werte im sicheren Bereich.
- Layout::scale_1024 ist in C++ global, in Rust ein Objekt. GL-BulkPixelPoint = int16 (im C++-Treiber nachgebaut, GL-Header fehlen).
- Safe-Funktionen des PixelRect: Standard min_width=1 (nicht 0).

## Offen
Abdeckung layout/chart ausbaufaehig; Kartenfenster (MapWindow) und Zeichnen noch nicht portiert; Android-Lauf (bionic) nicht gemessen.

## Android-/CI-Abweichung 423 von 2000 (06.12.2026): Ursache und Fix
- Befund: CI-Lauf (Gegenversuch unmutiert, Android) meldete SUMME 423, Mac 0. Abweichungen nur in Feldern, die `ScaleList` nutzen (CalculateMapScale/StepMapScale/FindMapScale, SetMapScale), z. B. Schritt -3 liefert C++ 56,25 (Liste 2000), Rust 109,69 (Liste 3900).
- Ursache: NICHT bionic/NDK. Die CI holt OpenSoar auf dem festen Stand acfb7099 (`OPENSOAR_COMMIT`), dort hat `src/Projection/MapWindowProjection.cpp` noch die alte Stufenliste (100, 200, 300, 500, 1000, 2000 ...; 19 Stufen). Lokal (und in Rust) gilt die feine 1,3-fache Liste (42 Stufen, Commit da5ab688bb, Pinch-Zoom). Referenz und Rust massen also verschiedene Quellstaende.
- Fix: `vergleich/ci/opensoar_karte1_stand.patch` (acfb7099 -> lokaler Stand von MapWindowProjection.cpp). Wird von `.github/actions/quellen` (Android, Gegenversuch) und `vergleich.yml` ueber die Glob-Schleife `opensoar_*_stand.patch` automatisch angewendet. Patch gegen acfb7099 trockengeprueft: Ergebnis byte-gleich zur lokalen Datei. Rust unveraendert (folgt dem lokalen Stand = Zielgeraet).
- Nicht lokal mit NDK gemessen; Beleg ueber Code + Log, Bestaetigung durch den naechsten CI-Lauf offen.
