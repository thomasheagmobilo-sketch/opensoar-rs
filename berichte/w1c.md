# Bericht Welle 1c (geo_core)

## 1. Was übersetzt wurde
Folgende Module aus `~/opensoar-ng/src/Geo/` wurden nach `geo_core/src/` übersetzt (und in `lib.rs` exportiert):
- **GeoPoint.hpp / .cpp** (`geo_point.rs`): Geodätische Koordinaten (Longitude, Latitude), Interpolation, Entfernungs- und Peilungsberechnungen, Operatoren.
- **GeoVector.hpp / .cpp** (`geo_vector.rs`): Geodätische Vektoren (Entfernung und Richtung).
- **Math.hpp / .cpp** (`earth_math.rs`): WGS84-Berechnungen (Great-Circle-Entfernung, Peilung, Zwischenpunkte, `FindLatitudeLongitude`, `ProjectedDistance`, `DoubleDistance`).
- **FAISphere.hpp** (`fai_sphere.rs`): FAI-Sphären-Konstanten und Umrechnungen.
- **WGS84.hpp** (`wgs84.rs`): WGS84 Ellipsoid-Konstanten (`EQUATOR_RADIUS`, `FLATTENING`, `POLE_RADIUS`).
- **Gravity.hpp** (`gravity.rs`): Erdbeschleunigung (`GRAVITY = 9.81`).
- **SpeedVector.hpp** (`speed_vector.rs`): 2D Geschwindigkeitsvektoren.
- **AltitudeReference.hpp** (`altitude_reference.rs`): Höhenreferenz-Enum (`AGL`, `MSL`, `STD`).
- **CoordinateFormat.hpp** (`coordinate_format.rs`): Koordinatenformat-Enum.
- **GeoBounds.hpp / .cpp** (`geo_bounds.rs`): Geografische Begrenzungsrechtecke (`AngleRange`-basiert).
- **GeoClip.hpp / .cpp** (`geo_clip.rs`): Geografisches Clipping für Linien/Polynome.
- **GeoEllipse.hpp / .cpp** (`geo_ellipse.rs`): Geodätische Ellipsen.
- **Geoid.hpp / .cpp** (`geoid.rs`): Geoid-Separation (EGM96).
- **Quadrilateral.hpp / .cpp** (`quadrilateral.rs`): Geografische Vierecke.
- **SearchPoint.hpp / .cpp** (`search_point.rs`) & **SearchPointVector.hpp / .cpp** (`search_point_vector.rs`): Suchpunkte und Vektoren.
- **SimplifiedMath.hpp / .cpp** (`simplified_math.rs`): Vereinfachte sphärische Geo-Berechnungen.
- **UTM.hpp / .cpp** (`utm.rs`): UTM-Koordinatentransformation.
- **Flat/*** (`flat/`): Flacherde-Projektionen (`FlatGeoPoint`, `FlatPoint`, `FlatLine`, `FlatRay`, `FlatEllipse`, `FlatBoundingBox`, `FlatProjection`, `TaskProjection`).
- **ConvexHull/*** (`convex_hull/`): Graham-Scan und Polygon-Interior.
- **Memento/*** (`memento/`): GeoVectorMemento und DistanceMemento.
- **Boost/***: Nicht übersetzt (Boost.Geometry-Adapter wurden in reinem Rust nachgebildet bzw. weggelassen, da für die Kernlogik nicht benötigt).
- **Konstanten**: Exakt aus `Math/Constants.hpp` übernommen (gekürzte Werte).

## 2. Prüfgerüst und geprüfte Funktionen
- **vergleich/drv_geo.cpp**: Ruft die originalen C++-Klassen und -Funktionen aus `~/opensoar-ng/src/Geo/` auf.
- **vergleich/gen_geo.py**: Generiert Testeingaben (Zufall und Grenzfälle: Äquator, kurze/lange Strecken, Vermeidung von Antipoden-Singularitäten).
- **geo_core/src/bin/drv_geo.rs**: Rust-Treiber mit identischem Protokoll.
- **vergleich/vergleich.sh geo 2000**: Führt C++ Referenz und Rust-Treiber bit-genau aus.

Geprüfte Befehle (2000 Iterationen + feste Grenzfälle = 80.046 Zeilen). Anzahlen pro Befehl:

| Befehl | Zeilen | Befehl | Zeilen |
|---|---:|---|---:|
| `aflatgeopoint` | 2001 | `bearing` | 2000 |
| `bearings` | 2000 | `distance` | 2000 |
| `distancebearing` | 2000 | `distancememento` | 2001 |
| `distances` | 2000 | `doubledistance` | 2000 |
| `faisphere_angle_to_dist` | 2000 | `faisphere_dist_to_angle` | 2000 |
| `findlatlong` | 2000 | `flatbbox` | 2001 |
| `flatellipse` | 2001 | `flatgeopoint` | 2002 |
| `flatline` | 2001 | `flatpoint` | 2001 |
| `flatprojection` | 2001 | `flatray` | 2002 |
| `geobounds` | 2002 | `geoboundsextend` | 2001 |
| `geoclipline` | 2002 | `geoclippoly` | 2002 |
| `geoellipse` | 2001 | `geoid` | 2003 |
| `geovector` | 2003 | `geovectormemento` | 2001 |
| `graham` | 2003 | `intermediatepoint` | 2000 |
| `middle` | 2000 | `polygonflat` | 2002 |
| `polygongeo` | 2002 | `projecteddistance` | 2000 |
| `quadbounds` | 2001 | `searchpoint` | 2001 |
| `searchpointvector` | 2001 | `speedvector` | 2002 |
| `speedvectorbn` | 2001 | `taskprojection` | 2001 |
| `utmfromgeo` | 2003 | `utmto` | 2003 |

## 3. Ergebnis
- **SUMME Abweichungen: 0** (80.046 verglichene Zeilen, `./vergleich/vergleich.sh geo 2000`).
- Alle geprüften geodätischen, flachen, konvexen und Memento-Pfade verhalten sich bit-identisch zum C++-Original.
- Details, Umfang und bewusst nicht abgedeckte Fälle: Abschnitt „Teil 2“.

## 4. Offene Punkte
- Boost.Geometry-Adapter sind nicht übersetzt; die Kernlogik ist in reinem Rust nachgebildet.
- Siehe „Teil 2“ für C++-UB-Fälle und nicht öffentlich zugängliche `TaskProjection`-Interna.

---

## Teil 2 — Nachtrag vom 30.11.2026

### Umfang (`wc -l`)
- `geo_core/src/*.rs`, `geo_core/src/flat/*.rs`, `geo_core/src/convex_hull/*.rs`, `geo_core/src/memento/*.rs`: **3236 Zeilen**
- `geo_core/src/bin/drv_geo.rs`: **567 Zeilen**
- `vergleich/drv_geo.cpp`: **380 Zeilen**
- `vergleich/gen_geo.py`: **156 Zeilen**
- `berichte/w1c.md`: **53 Zeilen** vor diesem Nachtrag
- Größte einzelne Module: `geo_clip.rs` 408, `earth_math.rs` 302, `flat_bounding_box.rs` 212, `graham_scan.rs` 213, `search_point_vector.rs` 202, `utm.rs` 195, `geo_bounds.rs` 180.

### Prüfbefehle mit Anzahl
- `python3 vergleich/gen_geo.py 50` → 2046 Zeilen; `./vergleich/vergleich.sh geo 50` → `SUMME Abweichungen: 0`.
- `python3 vergleich/gen_geo.py 2000` → 80.046 Zeilen; `./vergleich/vergleich.sh geo 2000` → `SUMME Abweichungen: 0`.
- Verteilung der 80.046 Zeilen auf die 40 Befehle: Tabelle in Abschnitt 2.
- C++-Referenzbau: `g++ -std=c++20 -O2 -ffp-contract=off -w -I/home/user/opensoar-rs-pi/ref -I/home/user/opensoar-ng/src -I/home/user/opensoar-ng/src/Math vergleich/drv_geo.cpp /tmp/opencode/egm96s_dem_alias.o <Geo/Math/*.cpp> -o /tmp/opencode/drv_geo_probe`, danach `cp /tmp/opencode/drv_geo_probe ref/drv_geo`.
- EGM96-Objekt für aarch64: `objcopy -I binary -O elf64-littleaarch64 -B aarch64 egm96s.dem /tmp/opencode/egm96s_dem.o` und `objcopy --redefine-sym _binary_egm96s_dem_start=egm96s_dem ...`.
- Rust-Bau: `cargo build --release` (erfolgreich, nur Warnungen).

### Bewusst nicht geschafft / nicht bit-genau abgedeckt
- `SearchPointVector::IntersectsWith` mit leerem Vector stürzt im C++-Original ab (UB); der Generator verwendet dafür `n >= 3`. Leere Polygone sind über `graham 0` und `polygongeo 0` abgedeckt.
- Signed-Overflow-UB in `FlatGeoPoint::DotProduct`/`MagnitudeSquared` bei weit auseinander liegenden projizierten Punkten wurde nicht nachgebildet. Der Generator setzt für `searchpoint` und `searchpointvector` einen lokalen Projektionsmittelpunkt, damit die getesteten Koordinaten im int-Bereich bleiben. Die Nicht-x86-Logik ist übersetzt, aber Overflow-Fälle sind nicht bit-genau verifiziert.
- `TaskProjection::projection` ist in C++ privat; geprüft wurden nur `GetCenter`, `GetBounds`, `ApproxRadius`, `Scan`, `Update`, `Reset`, `IsValid`.
- `Boost/*`-Adapter aus `~/opensoar-ng/src/Geo/Boost/` wurden nicht übersetzt; sie werden für die hier geprüfte Kernlogik nicht benötigt.
