#!/usr/bin/env python3
# Erzeugt die k10-Mutanten-Patches (Kreuzschnitt). Die Dateien werden nicht veraendert, nur Diffs geschrieben.
import difflib, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
C = "kreuzschnitt/src/chart_renderer.rs"; X = "kreuzschnitt/src/cross_section.rs"; T = "kreuzschnitt/src/terrain_xs.rs"
A = "kreuzschnitt/src/airspace_xs.rs"; L = "kreuzschnitt/src/look.rs"; P = "kreuzschnitt/src/airspace_preview.rs"
AL = "engine_airspace/src/altitude.rs"
m = "k10_xs"
M = [  # name, datei, alt, neu, modul
 ("pixelrundung_x", C, "self.rc_chart.left.wrapping_add(self.x.screen_offset(v))",
  "self.rc_chart.left.wrapping_add(((v - self.x.min) * self.x.scale).round() as i32)", m),
 ("pixelrundung_y", C, "self.rc_chart.bottom.wrapping_sub(self.y.screen_offset(v))",
  "self.rc_chart.bottom.wrapping_sub(((v - self.y.min) * self.y.scale).round() as i32)", m),
 ("hoehenskala_oberkante", X, "nav_altitude + 1000.0", "nav_altitude + 1001.0", m),
 ("hoehenskala_mindestobergrenze", X, "f64::max(3300.0,", "f64::max(3301.0,", m),
 ("hoehenskala_untergrenze", X, "nav_altitude - 3300.0 } else", "nav_altitude - 3299.0 } else", m),
 ("breite_null_skala", C, "if self.x.scale > 0.0 {", "if self.x.scale >= 0.0 {", m),
 ("clipping_x_rechts", C, "if !(xmin < self.rc_chart.left || xmin > self.rc.right) {\n                let style",
  "if !(xmin < self.rc_chart.left || xmin >= self.rc.right) {\n                let style", m),
 ("clipping_y_oben", C, "if !(ymin < self.rc_chart.top || ymin > self.rc.bottom) {\n                let style",
  "if !(ymin <= self.rc_chart.top || ymin > self.rc.bottom) {\n                let style", m),
 ("luftraum_agl_vorzeichen", AL, "self.altitude_above_terrain + (state.altitude - state.altitude_agl)",
  "self.altitude_above_terrain + (state.altitude + state.altitude_agl)", m),
 ("luftraum_gnd_basis", A, "self.chart.screen_y(0.0)", "self.chart.screen_y(100.0)", m),
 ("luftraum_obergrenze_statt_basis", A, "top: self.chart.screen_y(a.get_top_altitude(&self.state)),",
  "top: self.chart.screen_y(a.get_base_altitude(&self.state)),", m),
 ("luftraum_schnitte_umgekehrt", A, "for (p_start, p_end) in intersections.iter() {",
  "for (p_start, p_end) in intersections.iter().rev() {", m),
 ("luftraum_innen_nicht_gemeldet", A, "&vec.end_point(start), true, &mut v)", "&vec.end_point(start), false, &mut v)", m),
 ("luftraum_name_mindestbreite", A, "if !name.is_empty() && min_x < max_x {", "if !name.is_empty() && min_x <= max_x {", m),
 ("gelaende_abtastung_letzter_punkt", X, "let factor = i as f64 / (NUM_SLICES - 1) as f64;",
  "let factor = i as f64 / NUM_SLICES as f64;", m),
 ("gelaende_aufloesung", T, "pub const NUM_SLICES: usize = 64;", "pub const NUM_SLICES: usize = 63;", m),
 ("gelaende_wasser_unter_hmin", T, "(e.get_value_or_0() as f64).max(hmin)", "(e.get_value_or_0() as f64)", m),
 ("gelaende_luecke_mittelpunkt", T,
  "points.push(sp(chart, center, hmin));\n                points.push(sp(chart, center, hmin));\n                self.draw_polygon(canvas, last_type, &points);",
  "points.push(sp(chart, distance, hmin));\n                points.push(sp(chart, distance, hmin));\n                self.draw_polygon(canvas, last_type, &points);", m),
 ("gitter_x_schrittweite", X, "to_sys_distance(5.0), 5.0", "to_sys_distance(10.0), 10.0", m),
 ("gitter_y_schrittweite", X, "to_sys_altitude(1000.0), 1000.0", "to_sys_altitude(500.0), 500.0", m),
 ("gitter_x_kleinschritt", C, "let start = ((self.x.min / tic_step) as i32) as f64 * tic_step;\n        let small_tic_step = tic_step / 5.0;",
  "let start = ((self.x.min / tic_step) as i32) as f64 * tic_step;\n        let small_tic_step = tic_step / 4.0;", m),
 ("gitter_nullstift_x", C, "let style = if xval == 0.0 {", "let style = if xval == 1.0 {", m),
 ("farbe_gelaende", L, "Color::rgb(0x80, 0x45, 0x15)", "Color::rgb(0x81, 0x45, 0x15)", m),
 ("farbe_gitter", L, "Color::rgb(0xB0, 0xB0, 0xB0)", "Color::rgb(0xB0, 0xB0, 0xB1)", m),
 ("farbe_luftraum_rot_blau_vertauscht", L, "Color::rgb(c.r, c.g, c.b)", "Color::rgb(c.b, c.g, c.r)", m),
 ("luftraum_fuellung_alpha", P, "with_alpha(48)", "with_alpha(49)", m),
 ("luftraum_schwarzer_rahmen", P, "if settings.black_outline {", "if !settings.black_outline {", m),
]
exp = ["# k10-Gegenversuche (N=2000): Vertikalschnitt (kreuzschnitt)"]
for name, f, old, new, mod in M:
    s = open(f).read()
    assert s.count(old) == 1, (name, s.count(old))
    t = s.replace(old, new)
    d = "".join(difflib.unified_diff(s.splitlines(True), t.splitlines(True), "a/" + f, "b/" + f, n=3))
    d = f"diff --git a/{f} b/{f}\n" + d
    open(f"vergleich/mutanten/k10/{name}.patch", "w").write(d)
    exp.append(f"{name} {mod} rot")
open("vergleich/mutanten/k10/erwartung.txt", "w").write("\n".join(exp) + "\n")
