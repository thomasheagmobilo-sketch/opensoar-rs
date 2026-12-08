# Welle karte2: Aufzeichnungs-Zeichenschicht und Windpfeil (Stand 06.12.2026)

## Umfang
- C++-Referenz: `ref/rec/` (RecCanvas, Font-Ganzzahlmetrik, GL-Mini-Ersatz, Log) mit Include-Vorrang; Original-Renderer
  (WindArrowRenderer, WindArrowLook, TextInBox, LabelBlock, Math/Screen.cpp GL-Fassung) unverändert eingebunden.
- Rust: `canvas_core` (Canvas-Trait, RecordingCanvas, Color/Pen/Brush, Metrik, GlApi/ScopeAlphaBlend, Log),
  `renderer_core` (LabelBlock, TextInBox, WindArrowLook, WindArrowRenderer), `projection_core::layout` um
  pen_width_scale, vpt_scale, text_padding erweitert.
- Treiber: `drv_karte2_wind` (Modus 0/1/2), `drv_karte2_cv` (alle Canvas-Befehle, TextInBox, LabelBlock, GL-Aufrufe);
  Generatoren `gen_karte2_wind.py`, `gen_karte2_cv.py`.

## Messung (N = 2000, IEEE-Maßstab)
- karte2_wind: SUMME 0; karte2_cv: SUMME 0; karte1_proj weiterhin 0.
- Abdeckung (Zeilen): canvas_core 97,35 % (453, 12 verfehlt), renderer_core 96,78 % (342, 11 verfehlt);
  Belege `berichte/covc_canvas_core.txt`, `berichte/covc_renderer_core.txt`.

## Gegenversuche (Abweichungen, jeweils zurückgenommen und danach wieder 0)
tail_length-Vorzeichen 1263 · cw+1 28 · fett cw-1 38 · ScopeAlphaBlend weg 1630 · DASH2->SOLID 701 ·
Polster+1 533 · Schattenversatz /13 221 · Rundeck vpt 7 statt 8 323 · move_in_view +1 206 ·
Eimerkapazität 65 statt 64: erst 0 (Testlücke), nach Erweiterung des Bulk-Falls 57.
Patches: `vergleich/mutanten/karte2/*.patch` + `erwartung.txt` (10 Mutanten, alle rot).

## Offen
- Triangulate nicht enthalten (POLY wird mit Punktliste aufgezeichnet).
- Textmetrik ist Ganzzahl-Ersatz, keine echte FreeType-Metrik; Bitmap/Icon-Stummel und Probe B (BestCruiseArrow) fehlen.
- Nicht abgedeckt (je einige Zeilen): ungenutzte Getter (ascent/capital/line_spacing), color-Hilfen.
