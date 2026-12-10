#!/usr/bin/env python3
# Erzeugt die k13-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
G = "computer/src/glide_computer.rs"; T = "computer/src/task_computer.rs"; RC = "computer/src/route_computer.rs"; B = "computer/src/glide_computer_blackboard.rs"
M = "k13_glide"
MUT = [
 ("gc_utc_offset_ignoriert", G, "basic.date_time_utc.add_seconds(utc_offset)", "basic.date_time_utc.add_seconds(0)"),
 ("gc_datum_unplausibel", G, "if basic.date_time_utc.is_date_plausible() {", "if !basic.date_time_utc.is_date_plausible() {"),
 ("gc_expire_fehlt", G, "        self.bb.calculated_info.expire(basic.clock);\n", ""),
 ("gc_finish_ohne_speichern", G, "    pub fn on_finish_task(&mut self) {\n        self.bb.save_finish();", "    pub fn on_finish_task(&mut self) {"),
 ("gc_takeoff_ohne_reset", G, "        self.air_data_computer.reset_flight(&mut self.bb.calculated_info, false);\n\n        // save stats", "        // save stats"),
 ("gc_landung_ohne_restore", G, "            self.bb.restore_finish();\n        }\n    }\n\n    fn takeoff_landing", "        }\n    }\n\n    fn takeoff_landing"),
 ("gc_landung_immer_restore", G, "        if self.bb.calculated_info.ordered_task_stats.task_finished {\n            self.bb.restore_finish();", "        if true {\n            self.bb.restore_finish();"),
 ("gc_idle_intervall", G, "self.idle_clock.check(now, 500 * MS)", "self.idle_clock.check(now, 400 * MS)"),
 ("gc_teamcode_intervall", G, "self.last_team_code_update.check(now, 10_000 * MS)", "self.last_team_code_update.check(now, 9_000 * MS)"),
 ("gc_teamcode_wp_unbekannt", G, "                self.team_code_ref_found = false;\n                false", "                self.team_code_ref_found = true;\n                true"),
 ("gc_trace_hist_dt_min", G, "self.trace_history_time.update(basic.time, 0.5, 30.0)", "self.trace_history_time.update(basic.time, 1.0, 30.0)"),
 ("gc_trace_hist_zeitsprung", G, "                self.bb.calculated_info.trace_history.clear();\n            }\n        }\n\n        self.calculate_vario_scale", "            }\n        }\n\n        self.calculate_vario_scale"),
 ("gc_flarm_ohne_ort", G, "Some(t) if t.location_available => {", "Some(t) => {"),
 ("gc_teamcode_flarm_vorrang", G, "if settings.team_flarm_id != 0 {", "if settings.team_flarm_id == 0 {"),
 ("gc_arbeitsband_terrain", G, ".max(calculated.terrain.get_terrain_base_fallback() + settings.task.safety_height_arrival);", ".max(calculated.terrain.get_terrain_base_fallback());"),
 ("gc_arbeitsband_hoehe", G, "calculated.common_stats.height_max_working = calculated.common_stats.height_max_working.max(basic.nav_altitude);", "calculated.common_stats.height_max_working = basic.nav_altitude;"),
 ("gc_vario_skala_pos", G, "fs.get_vario_scale_positive().max(glide_polar.get_mc())", "fs.get_vario_scale_positive()"),
 ("gc_vario_skala_neg", G, "fs.get_vario_scale_negative().min(-glide_polar.get_s_best_ld())", "fs.get_vario_scale_negative().min(glide_polar.get_s_best_ld())"),
 ("gc_finish_nur_steigend", G, "if !last_finished && self.bb.calculated_info.ordered_task_stats.task_finished {", "if self.bb.calculated_info.ordered_task_stats.task_finished {"),
 ("tc_force_ignoriert", T, "        if force\n            || (", "        if (") ,
 ("tc_autotask_agl", T, "calculated.terrain.altitude_agl > 500.0", "calculated.terrain.altitude_agl > 400.0"),
 ("tc_block_stf", T, "calculated.v_stf = calculated.common_stats.v_block;", "calculated.v_stf = calculated.common_stats.v_dolphin;"),
 ("tc_auto_zoom", T, "calculated.auto_zoom_distance = v.distance;", "calculated.auto_zoom_distance = v.distance * 0.5;"),
 ("tc_fallback_mc", T, "calculated.climb.last_thermal_average_smooth > 0.0 {", "calculated.climb.last_thermal_average_smooth >= 0.0 {"),
 ("tc_prognose_ohne_predict", T, "        || !settings.predict\n", ""),
 ("rc_periode", RC, "const PERIOD: f64 = 5.0;", "const PERIOD: f64 = 6.0;"),
 ("rc_deckenhoehe", RC, "basic.nav_altitude as i32 + 500,\n            calculated.common_stats.height_max_working as i32,\n        ))", "basic.nav_altitude as i32 + 400,\n            calculated.common_stats.height_max_working as i32,\n        ))"),
 ("rc_distanz_grenze", RC, "v.distance = 200000.0;", "v.distance = 100000.0;"),
 ("rc_aktiver_punkt", RC, "calculated.task_stats.active_index != self.last_active_tp", "false"),
 ("rc_reach_ohne_terrain", RC, "config.is_reach_enabled() && self.terrain.is_some()", "config.is_reach_enabled()"),
 ("rc_ohne_terrain_gueltig", RC, "            calculated.terrain.terrain_base_valid = false;\n            self.protected_route_planner.clear_reach();", "            self.protected_route_planner.clear_reach();"),
 ("bb_finish_flug_behalten", B, "self.calculated_info.flight = flight;", "let _ = flight;"),
]
E = "computer/src/events.rs"
MUT += [
 ("ev_team_hysterese", E, "calculated.team.teammate_vector.distance > 300.0", "calculated.team.teammate_vector.distance > 100.0"),
 ("ev_team_nur_mit_enable", E, "        if self.enable_team {", "        if true {"),
 ("ev_flarm_ohne_available", E, "if flarm.status.available.is_valid() {", "if true {"),
 ("ev_new_traffic", E, "if flarm.traffic.new_traffic.modified(&self.last_new_traffic) {", "if flarm.traffic.new_traffic != self.last_new_traffic {"),
 ("ev_enable_team_flarm", E, "settings.team_code.team_flarm_id != 0 || settings.team_code.team_code.is_defined()", "settings.team_code.team_code.is_defined()"),
]
# nicht erreichbar mit dem Differenztest (GLEICH): liegen in offen/, nicht in erwartung.txt
OFFEN = set("gc_landung_ohne_restore tc_fallback_mc tc_fallback_mc_sonst rc_deckenhoehe rc_deckenhoehe_tief rc_reach_ohne_terrain bb_finish_flug_behalten".split())
out = []
for name, f, old, new in MUT:
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    if name in OFFEN:
        open(f"{R}/vergleich/mutanten/k13/offen/{name}.patch", "w").write(p)
        continue
    open(f"{R}/vergleich/mutanten/k13/{name}.patch", "w").write(p)
    out.append(f"{name} {M} rot")
open(f"{R}/vergleich/mutanten/k13/erwartung.txt", "w").write("# k13-Gegenversuche (N=2000): GlideComputer, TaskComputer, RouteComputer\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
