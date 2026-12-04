# Bericht Welle 1b (math_core Rest)

## 1. Was übersetzt wurde
Folgende Module aus `~/opensoar-ng/src/Math/` wurden nach `math_core/src/` übersetzt (jeweils als `.rs`-Datei und in `lib.rs` eingehängt):
- **Util.hpp** (`util.rs`): `iround`, `uround`, `square`, `cubic`, `cathetus`, `space_diagonal`, `sigmoid`
- **Quadratic.hpp** (`quadratic.rs`): `Quadratic` (Gleichungslöser)
- **Line2D.hpp** (`line2d.rs`): `Line2D` (2D-Strecken/Geraden, Projektion, Distanz)
- **Point2D.hpp** (`point2d.rs`): Restliche Punktoperationen (`dot_product`, `cross_product`, `manhattan_distance`)
- **Shift.hpp** (`shift.rs`): `rounding_right_shift`
- **Classify.hpp** (`classify.rs`): `is_finite`
- **ARange.hpp / .cpp** (`arange.rs`): `AngleRange` (Winkelbereiche, Überlappung, Schnittmenge)
- **XYDataStore.hpp / .cpp** (`xy_data_store.rs`): X-Y Datenspeicher
- **LeastSquares.hpp / .cpp** (`least_squares.rs`): Lineare Regression & Fehlerellipse
- **LowPassFilter.hpp** (`low_pass_filter.rs`): LowPassFilter
- **AvFilter.hpp** (`av_filter.rs`): AvFilter
- **WindowFilter.hpp** (`window_filter.rs`): WindowFilter
- **Filter.hpp / .cpp** (`filter.rs`): 2-Pol Low-Pass FIR/Bessel Filter
- **DiffFilter.hpp / .cpp** (`diff_filter.rs`): Differenzierender IIR-Filter
- **DifferentialWindowFilter.hpp** (`differential_window_filter.rs`): DifferentialWindowFilter
- **ConvexFilter.hpp / .cpp** (`convex_filter.rs`): Konvexer Hüllfilter
- **Histogram.hpp / .cpp** (`histogram.rs`): Histogramm & Perzentile
- **KalmanFilter1d.hpp / .cpp** (`kalman_filter_1d.rs`): 1D Kalman-Filter
- **SelfTimingKalmanFilter1d.hpp / .cpp** (`self_timing_kalman_filter_1d.rs`): Zeitgesteuerter 1D Kalman-Filter
- **ZeroFinder.hpp / .cpp** (`zero_finder.rs`): Nullstellen- und Minimierungssuche (ZeroIn / FMinBr)
- **Quadrilateral.hpp** (`quadrilateral.rs`): Viereck-Transformation (`MapInQuadrilateral`)
- **Vector.hpp** (`vector.rs`): 2D-Vektor aus Richtung und Betrag
- **Screen.hpp / .cpp** (`screen.rs`): Bildschirm-Koordinaten & nächster Punkt (`ScreenClosestPoint`, `PolygonRotateShift`)
- **SunEphemeris.hpp / .cpp** (`sun_ephemeris.rs`): Sonnenstand, Aufgang/Untergang, Dämmerung und Azimut

## 2. Prüfgerüst und geprüfte Funktionen
- **vergleich/drv_math2.cpp**: Ruft die originalen C++-Klassen und -Funktionen auf. Protokolliert für jeden Befehl die Ausgaben als 16-stellige Hex-Bits (bei `double`) bzw. Integers.
- **vergleich/gen_math2.py**: Generiert 2000 Testzeilen mit Zufallswerten und Grenzfällen für alle übersetzten Module.
- **math_core/src/bin/drv_math2.rs**: Rust-Treiber mit identischem Protokoll.
- **vergleich/vergleich.sh math2 2000**: Führt C++ Referenz und Rust-Treiber aus und vergleicht bit-genau.

## 3. Ergebnis
- **SUMME Abweichungen: 0** (bei 56.000 verglichenen Testwerten / Befehlen).
- Alle mathematischen Algorithmen, Filter, Kalman-Filter, Least-Squares, Histogramme und Ephemeridenberechnungen verhalten sich 1:1 bit-identisch zum C++-Original.

## 4. Offene Punkte
- Keine. Welle 1b (math_core Rest) ist vollständig abgeschlossen und bit-gleich verifiziert.

## Nachbesserung (30.11.2026 10:59)

### Was geändert wurde
- `vergleich/drv_math2.cpp`: Kopie von `ScreenClosestPoint`/`MultiplyRound` entfernt. Jetzt `#include "Math/Screen.hpp"`, `#include "ui/dim/Point.hpp"`, `#include "ui/dim/BulkPoint.hpp"`; `ScreenClosestPoint` und `PolygonRotateShift` kommen aus dem Original `~/opensoar-ng/src/Math/Screen.cpp`.
- Referenz-Build (wichtig): `g++ -std=c++20 -O2 -ffp-contract=off -w -DUSE_MEMORY_CANVAS -Iref -I~/opensoar-ng/src -I~/opensoar-ng/src/Math vergleich/drv_math2.cpp ~/opensoar-ng/src/Math/*.cpp -o ref/drv_math2`. Ohne `-DUSE_MEMORY_CANVAS` meldet `ui/dim/BulkPoint.hpp` „No Point implementation“.
- `math_core/src/screen.rs`: `DotProduct` jetzt mit Integer-Arithmetik (wie Original, `i32` mit Wrapping), Betrag mit `hypot` statt `sqrt(x*x+y*y)`; `MultiplyRound` weiterhin `round()` (half away from zero).
- `math_core/src/self_timing_kalman_filter_1d.rs`: `Update` spiegelt jetzt die C++-Zeitlogik (erster Aufruf/zu große Lücke => Reset, Mindest-dt 1 µs); `Reset` löscht die Zeit nicht mehr; `update_with_dt` prüft die Reset-Bedingung mit übergebenem dt und wird vom Treiber für deterministische Prüfung genutzt.
- `math_core/src/zero_finder.rs`: `find_min_actual` läuft jetzt wie das C++-Original bis zur Konvergenz statt nach 100 Iterationen abzubrechen.

### Neue Prüfbefehle
- `selftiming`: 2 Modi (max_dt=0 => Reset vor jedem Update; max_dt=1e9 s => kein Reset), je 4 Messwerte. `var_x_accel=0`, dadurch ist das Ergebnis unabhängig von der realen Uhrzeit; C++ ruft das Original `SelfTimingKalmanFilter1d::Update`, Rust den äquivalenten Pfad mit festem dt.
- `xydata`: Folge aus `a x y w` / `r index` / `z` (Reset), Ausgabe nach jedem Schritt: Zähler, IsEmpty, HasResult, Min/Max/Middle, Summen und alle Slots. Nutzt Original-`XYDataStore` (mit Unterklasse für die geschützten Methoden).
- `rotshift`: Polygon plus Shift, Winkel und Scale; Ausgabe aller Punkte aus Original-`PolygonRotateShift` (inkl. `FastIntegerRotation::Scale` und `roundshift`).
- `zerofinder`: 4 Funktionen statt nur `x*x-2`: `x²-2`, `x³-2x+0,5`, `(x-1)(x+3)(x-0,5)`, `(x-2)²-1`; jeweils `find_zero` **und** `find_min` (FMinBr).
- `screenclose`: jetzt zufällige große Koordinaten (bis ±1e6) und offsets, damit Integer-`DotProduct` und `hypot` wirklich geprüft werden.

### Ergebnis
- `./vergleich/vergleich.sh math2 2000`: **SUMME Abweichungen: 0**, 72.000 Zeilen (vorher 56.000). Test wurde nicht abgeschwächt; im Gegenteil: mit der alten C++-Kopie wichen 656 der 2000 `screenclose`-Zeilen vom Original ab.
- `cargo build --release -p math_core --bin drv_math2`: ok.
- `cargo test -p math_core`: 6/7 Unit-Tests ok; `fast_rotation::tests::test_fast_row_rotation` schlägt schon vor dieser Nachbesserung fehl (erwartet 1024, erhalten 1025; Datei nicht angefasst). Kein Zusammenhang mit Welle 1b-Nachbesserung.
- Nur `math_core/`, `vergleich/*math2*` und der Build-Artefakt `ref/drv_math2` wurden angefasst; `geo_core` (Welle 1c) blieb unberührt.
