# fix1: zwei Funde des Widerlegers mut1 (03.12.2026)

## Fund 1: terrain.rs:121/:123 (RasterTileCache::SetLatLonBounds)
- Korrektur exakt nach std::min/std::max (erster Wert bei Gleichheit, -0/+0 und NaN):
  west = `if lon_b < lon_a {lon_b} else {lon_a}`, south = `if lat_b < lat_a {lat_b} else {lat_a}`.
  east/north waren bereits richtig (max(a,b) = `a < b ? b : a`).
- Test: gen_route.py new_map erzeugt in 12 % der Karten Grenzen -0.0/+0.0 (lon bzw. lat), tmap_line haengt dann `rmisc` an (gibt GetBounds bitgenau aus).
  Gegenversuch: alte Fassung 138 Abweichungen (west 8000.. statt 0000..), neue Fassung 0. (route, N=2000)
- Fundstellen-Sichtung aller f64-min/max im Port (Rust f64::max/min liefert bei NaN den anderen Wert, C++ std::max(a,b)=`a<b?b:a`):
  - GEAENDERT (exakt nach C++, Argumentreihenfolge): abstract_task.rs (6x `std::max(x, 0.)`, C++ AbstractTask.cpp:38-100),
    terrain_core/map.rs:109-110 (RasterMap.cpp:64-66), ordered_task_point.rs:643 (`std::max(0., height)`, FinishPoint.cpp:74),
    task_leg.rs fdim und basis_core/stamp.rs fdim (std::fdim: NaN bleibt NaN, vorher 0).
    Grund: bei x = -0.0 (C++ liefert -0.0) bzw. NaN (C++ liefert NaN) lieferte Rust 0.0; auf ARM/x86 ausserdem plattformabhaengig. Ein erreichbarer Fall ist nicht belegt, die Aenderung ist rein aus dem Code begruendet (keine Messung).
  - UNGEFAEHRLICH: flat_bounding_box.rs 133-151 (tmin/tmax nur in Vergleichen genutzt; bei NaN in t1/t2 liefern C++ und Rust beide den Akkumulator),
    route_polars.rs:78 (min(1, x): bei NaN beide 1; bei Gleichheit gleicher Wert), task_projection.rs:59 (Abstaende >= +0, kein NaN),
    histogram.rs:51 (Zaehlwerte >= 0), screen.rs:37-38 (mag12 > 1 endlich, proj endlich und nie -0, offset > 0),
    rtree_rs lib.rs:95-96 (FlatBox-Koordinaten aus ganzzahligen Flat-Punkten, kein -0/NaN; nicht gemessen),
    ordered_task_point.rs:419/421 (Hoehensummen, Gleichheit gibt denselben Wert).
  - Ganzzahlen/usize (min/max auf Laengen, Indizes, Schritte, Zeiten, Pixel): kein -0/NaN, bei Gleichheit gleicher Wert, ungefaehrlich.

## Fund 2: ordered_task.rs:1319 `i + 1 < n_task`
- Neuer Block `tm_remove_last_fly()` in gen_engine_task.py (eigener Zufallsstrom, Seed 71717, aendert die uebrigen Folgen nicht):
  16 taskmgr-Faelle, Ziel(e) per Op 9 entfernen, dann durch den Start in den neuen letzten Wendepunkt fliegen (Zylinder; andere Punktarten lassen die C++-Referenz nach Op 9 abstuerzen).
- Gegenversuch: Mutant `<=` -> Panik index out of bounds ordered_task.rs:1331 (rot); unveraendert 0 Abweichungen (engine_task, N=1000: 83309 Zeilen).
