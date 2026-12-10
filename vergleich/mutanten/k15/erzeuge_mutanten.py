#!/usr/bin/env python3
# Erzeugt die k15-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt.
# Gleichbleibende Mutanten (GLEICH, siehe OFFEN) landen mit Begruendung in offen/.
import os, subprocess, tempfile, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
G = "computer/src/glide_computer.rs"; T = "computer/src/task_computer.rs"; B = "computer/src/glide_computer_blackboard.rs"
E = "computer/src/events.rs"; C = "computer/src/contest_computer.rs"; TM = "engine_task/src/task_manager.rs"; OT = "engine_task/src/ordered/ordered_task.rs"
M = "k13_glide"
MUT = [
 # Landung/Ziel: restore_finish, save_finish (neu ueber das Szenario "Ziel, dann Landung")
 ("k15_bb_save_finish_leer", B, "        self.finish_derived_info = self.calculated_info.clone();", "        let _ = &self.calculated_info;"),
 ("k15_bb_restore_finish_leer", B, "        self.calculated_info = self.finish_derived_info.clone();", "        let _ = &self.finish_derived_info;"),
 ("k15_bb_restore_ohne_flug_behalten", B, "self.calculated_info.flight = flight;", "let _ = flight;"),
 ("k15_gc_landung_ohne_restore", G, "            self.bb.restore_finish();\n        }\n    }\n\n    fn takeoff_landing", "        }\n    }\n\n    fn takeoff_landing"),
 ("k15_gc_landung_immer_restore", G, "        if self.bb.calculated_info.ordered_task_stats.task_finished {\n            self.bb.restore_finish();", "        if true {\n            self.bb.restore_finish();"),
 ("k15_gc_landung_nie_restore", G, "        if self.bb.calculated_info.ordered_task_stats.task_finished {\n            self.bb.restore_finish();", "        if false {\n            self.bb.restore_finish();"),
 ("k15_gc_finish_ohne_speichern", G, "    pub fn on_finish_task(&mut self) {\n        self.bb.save_finish();", "    pub fn on_finish_task(&mut self) {"),
 ("k15_gc_takeoff_ohne_speichern", G, "        // save stats in case we never finish\n        self.bb.save_finish();", "        // save stats in case we never finish"),
 ("k15_gc_finish_nur_steigend", G, "if !last_finished && self.bb.calculated_info.ordered_task_stats.task_finished {", "if self.bb.calculated_info.ordered_task_stats.task_finished {"),
 ("k15_gc_finish_nie", G, "if !last_finished && self.bb.calculated_info.ordered_task_stats.task_finished {", "if false && !last_finished && self.bb.calculated_info.ordered_task_stats.task_finished {"),
 ("k15_gc_start_ohne_stats_reset", G, "        self.bb.start_task();\n        self.air_data_computer.reset_stats();", "        self.bb.start_task();"),
 ("k15_gc_start_ohne_bb_start", G, "        self.bb.start_task();\n        self.air_data_computer.reset_stats();", "        self.air_data_computer.reset_stats();"),
 # Operationen des Treibers (expire, clear_airspaces, set_contest_incremental, initialise)
 ("k15_gc_expire_leer", G, "        self.bb.calculated_info.expire(clock);\n    }\n\n    pub fn clear_airspaces", "        let _ = clock;\n    }\n\n    pub fn clear_airspaces"),
 ("k15_gc_clear_airspaces_leer", G, "        self.task_computer.clear_airspaces();", "        let _ = &self.task_computer;"),
 ("k15_gc_contest_incremental_leer", G, "        self.task_computer.set_contest_incremental(incremental);", "        let _ = incremental;"),
 ("k15_tc_contest_incremental_leer", T, "        self.contest.set_incremental(incremental);", "        let _ = incremental;"),
 ("k15_cc_incremental_leer", C, "        self.contest_manager.set_incremental(incremental);\n    }\n\n    pub fn reset", "        let _ = incremental;\n    }\n\n    pub fn reset"),
 ("k15_gc_initialise_teilweise", G, "    pub fn initialise(&mut self) {\n        self.reset_flight(true);", "    pub fn initialise(&mut self) {\n        self.reset_flight(false);"),
 ("k15_gc_initialise_leer", G, "    pub fn initialise(&mut self) {\n        self.reset_flight(true);", "    pub fn initialise(&mut self) {"),
 # Auto-MC
 ("k15_tc_auto_mc_mc_verschoben", T, "task.get_glide_polar().get_mc());", "task.get_glide_polar().get_mc() + 0.1);"),
 ("k15_tc_auto_mc_nie_bereit", T, "if task.update_auto_mc(&current_as, fallback_mc) {", "if task.update_auto_mc(&current_as, fallback_mc) && false {"),
 ("k15_tc_auto_mc_zeit", T, "calculated.provide_auto_mac_cready(basic.clock,", "calculated.provide_auto_mac_cready(basic.clock + 1.0,"),
 ("k15_tm_auto_mc_cruise_invertiert", TM, "        if !self.task_behaviour.is_auto_mc_cruise_enabled() {", "        if self.task_behaviour.is_auto_mc_cruise_enabled() {"),
 ("k15_tm_auto_mc_fallback_grenze", TM, "        if fallback_mc > 0.0 {\n            self.glide_polar.set_mc(fallback_mc);", "        if fallback_mc >= 0.0 {\n            self.glide_polar.set_mc(fallback_mc);"),
 ("k15_tm_auto_mc_ort_ungueltig", TM, "        if !state_now.location.is_valid() {\n            return false;\n        }\n\n        let used", "        let used"),
 # Aufgabe: Start/Ziel-Ereignisse
 ("k15_ot_ziel_nicht_beendet", OT, ".is_some_and(|f| f.has_entered());", ".is_some_and(|f| !f.has_entered());"),
 ("k15_ot_ziel_ereignis_wiederholt", OT, "if self.base.stats.task_finished && !last_finished {", "if self.base.stats.task_finished {"),
 ("k15_ot_start_ereignis_gleich", OT, "if self.base.stats.start.get_started_time() > last_started_time {", "if self.base.stats.start.get_started_time() >= last_started_time {"),
 # Ereignisse
 ("k15_ev_landung_als_start", E, "if calculated.flight.flying { Gce::Takeoff } else { Gce::Landing }", "Gce::Takeoff"),
 ("k15_ev_steigen_als_gleiten", E, "if calculated.circling_info.circling { Gce::FlightmodeClimb } else { Gce::FlightmodeCruise }", "if calculated.circling_info.circling { Gce::FlightmodeCruise } else { Gce::FlightmodeClimb }"),
 ("k15_ev_endanflug_als_reise", E, "if final_glide { Gce::FlightmodeFinalglide } else { Gce::FlightmodeCruise }", "Gce::FlightmodeCruise"),
 ("k15_ev_flarm_verkehr_schwelle", E, "flarm.status.rx > 0 && self.last_traffic == 0", "flarm.status.rx > 1 && self.last_traffic == 0"),
 ("k15_ev_flarm_kein_verkehr", E, "flarm.status.rx == 0 && self.last_traffic > 0", "flarm.status.rx == 0 && self.last_traffic > 1"),
 ("k15_ev_team_position_radius", E, "calculated.team.teammate_vector.distance < 100.0 && !self.last_teammate_in_sector", "calculated.team.teammate_vector.distance < 200.0 && !self.last_teammate_in_sector"),
 ("k15_ev_reset_flug_vergessen", E, "        self.last_flying = false;\n        self.last_circling = false;", "        self.last_circling = false;"),
 # Wettbewerbsberechnung
 ("k15_cc_handicap_ignoriert", C, "        self.contest_manager.set_handicap(settings.handicap);\n        self.contest_manager.set_contest(settings.contest);\n        self.contest_manager.update_idle", "        self.contest_manager.set_contest(settings.contest);\n        self.contest_manager.update_idle"),
 ("k15_cc_exhaustive_ergebnis_invertiert", C, "        *contest_stats = self.contest_manager.get_stats().clone();\n        result", "        *contest_stats = self.contest_manager.get_stats().clone();\n        !result"),
]
# GLEICH: nach dem Lauf mit Begruendung in OFFEN eintragen (name -> Begruendung)
OFFEN = {}
if os.path.exists(f"{R}/vergleich/mutanten/k15/offen.txt"):
    for l in open(f"{R}/vergleich/mutanten/k15/offen.txt"):
        if l.strip() and not l.startswith("#"):
            n, g = l.rstrip("\n").split(" ", 1); OFFEN[n] = g
out = []
for name, f, old, new in MUT:
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    if name in OFFEN:
        open(f"{R}/vergleich/mutanten/k15/offen/{name}.patch", "w").write(p)
        out.append(f"{name} {M} gleich {OFFEN[name]}")
        if os.path.exists(f"{R}/vergleich/mutanten/k15/{name}.patch"): os.remove(f"{R}/vergleich/mutanten/k15/{name}.patch")
        continue
    open(f"{R}/vergleich/mutanten/k15/{name}.patch", "w").write(p)
    out.append(f"{name} {M} rot")
open(f"{R}/vergleich/mutanten/k15/erwartung.txt", "w").write("# k15-Gegenversuche (N=2000): Ziel/Landung, Treiber-Operationen, Auto-MC, Ereignisse, Wettbewerb\n" + "\n".join(out) + "\n")
print(len(out), "Mutanten")
