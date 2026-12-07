# karte3 – BestCruiseArrow, Trail, TrackLine (bitgleich C++ gegen Rust)

Maßstab: `cd vergleich && ./vergleich.sh <modul> 2000` -> SUMME Abweichungen 0 für karte3_bc, karte3_trail, karte3_track (2000 Zeilen je Modul). karte1_proj, karte2_wind, karte2_cv weiterhin 0.

## Umfang
- Teil 1: BestCruiseArrowRenderer + TaskLook + Icon/Bitmap-Stummel (renderer_core: icon.rs, task_look.rs, best_cruise_arrow_renderer.rs).
- Teil 2: TrailRenderer + TrailLook + ColorRamp (trail_renderer.rs, trail_look.rs, color_ramp.rs).
- Teil 3: TrackLineRenderer (track_line_renderer.rs); MapLook nur als Stummel mit `track_line_pen = Pen::Create(3, COLOR_GRAY)`, ungeskaliert.

## Abgrenzung / Ersatzteile (nur im Referenzbau)
- ref/rec/Computer/TraceComputer.hpp: Ersatz mit `Trace full` + LockedCopyTo ohne Mutex.
- ref/rec/Look/MapLook.hpp: Stummel (nur track_line_pen).
- ContestTracePoint(TracePoint const&) fehlt im Referenzbau -> Treiber setzt time/location direkt.
- SKIP-Regel: Zeichnet der Renderer ein Polygon mit nicht genau 5 Punkten (DrawTriangle-Fall), geben beide Treiber „SKIP“ aus.
- Generator begrenzt Koordinaten (lon ±3,1, lat ±1,5), sonst löst FlatProjection im Original einen Assert aus.
- Keine Abweichung der genutzten Originaldateien vom CI-Stand acfb7099 gefunden -> kein karte3-Stand-Patch nötig. CI-Skripte durchlaufen gen_*.py per Glob, keine Listenpflege nötig.

## Gegenversuche (vergleich/mutanten/karte3, erwartung.txt, alle rot, `git apply --check` ok)
- bc (5): pfeilspitze 324, distanzschwelle 16, icon_dpi 262, icon_mitte 613, alpha 1312.
- trail (7): massstab6000 8, farbindex 178, rampe_gewicht 509, breite16 29, grenzen 93, drift_zeit 28, kreismitte 142.
- track (6): bogenschritte 765, minrate 301, auto5 50, laenge400 518, windrel 354, stift 1353.

## Abdeckung (vergleich/abdeckung_k3.sh 2000, berichte/cov_k3.txt)
Zeilen: icon 100 %, task_look 100 %, best_cruise_arrow_renderer 100 %, color_ramp 100 %, trail_look 94,23 %, trail_renderer 100 %, track_line_renderer 100 %; gesamt 99,37 % (470/473).
trail_look.rs: 3 unabgedeckte Zeilen sind `const fn cr(...)`, nur zur Übersetzungszeit ausgewertet (in Konstanten), zur Laufzeit nie aufgerufen; dessen Ergebnis wird über die Rampen getestet.
