# routepoco: Warum drv_route auf Android anders rechnete als am Mac (02.12.2026)

## Ursache (Prüfaufbau, nicht das Original)
Der Treiber vergleich/drv_route.cpp bekam einen anderen jasper-Kopf als die Bibliothek.
- Bibliothek: Terrain/*.cpp wird mit `-I$S/Terrain` gebaut. `<jasper/jas_config.h>` ist dort
  /Volumes/XCSoarCS/OpenSoar/src/Terrain/jasper/jas_config.h Zeile 6: `#define JAS_ENABLE_32BIT 1`
  -> `jas_seqent_t = int_least32_t` (jas_seq.h Zeile 103-108), also 32 Bit.
- Treiber: ohne `-I$S/Terrain` (nur drv_terrain/drv_weather hatten es) loest `<jasper/jas_config.h>` auf
  /opt/homebrew/include/jasper/jas_config.h auf (Zeile 42: `/* #undef JAS_ENABLE_32BIT */`)
  -> `jas_seqent_t = int_fast32_t`.
- Mac/Apple: int_fast32_t = 32 Bit, kein Unterschied. Android-arm64 (bionic): int_fast32_t = long = 64 Bit.
  Der Treiber legt die Kacheldaten (build_map, drv_route.cpp) als 64-Bit-Werte ab, RasterTile::CopyFrom
  (Original Terrain/RasterTile.cpp Zeile 36-44) liest sie als 32 Bit: es kommen abwechselnd Wert und 0,
  Hoehen sind falsch (th: 0 statt z. B. 693). Folge: reach/troute/tgi/th/aroute weichen ab.
  Rust und Mac rechneten richtig; es war ein ODR-/Header-Fehler im Pruefaufbau, kein Plattformverhalten des Originals.
- Die Kandidaten char-Vorzeichen: widerlegt (Mac mit -funsigned-char baut byteidentisch zur Mac-Ausgabe, 0 Unterschied).
  Hinweis in der Messung: th liefert auf dem Poco bei jeder vorhandenen Karte 0 (Werte -32768 und "none" stimmen).

## Änderung
- vergleich/bau_ref_mac.sh und vergleich/bau_drv.sh: drv_route mit `-I$S/Terrain` (gleicher Kopf wie Bibliothek).
- vergleich/drv_route.cpp: `static_assert(sizeof(jas_seqent_t) == 4, ...)` damit der Fehler beim Bau auffaellt.
- Rust und Original unveraendert.

## Zahlen
- Poco vorher: Mac-C++ gegen Android-C++ 6661 Zeilen (Daten route_poco).
- Poco nachher (route 2000, 16917 Zeilen, C-rc=0): Abweichungen 0 (Android-C++ gegen Rust).
- Mac-Gesamtlauf (routepoco_gesamt.log): alle Module 0, ausser basis_core 1690 (bekannt, timegm), route 0.
- Gegenversuch (Aenderung zurueckgenommen, Poco route 2000): 6294 Abweichungen. Mit Aenderung wieder 0.
- Poco danach: `ps -A | grep -c /data/local/tmp` = 0.

## Hinweis Poco-Zugang
Die Tailscale-Adresse <geraet> war nicht erreichbar; der Lauf ging ueber eine Kopie von
poco_mit_sperre.sh (Datei unter /Volumes/Arbeit/bau/tmp/poco_lan.sh) mit WLAN-Adresse <geraet>
(Poco F5, Modell 23049PCD8G geprueft), Sperre unveraendert. Gesamt 2 Poco-Laeufe.
