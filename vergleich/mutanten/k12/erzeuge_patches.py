#!/usr/bin/env python3
# Erzeugt die k12-Gegenversuche als .patch (Zeile fuer Zeile Ersetzung, genau ein Treffer) und erwartung.txt
import os, subprocess, shutil, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
A = "computer/src/glide_computer_air_data.rs"; T = "computer/src/trace_computer.rs"; C = "computer/src/contest_computer.rs"
M = [
 ("air_thermal_zeit_min", A, "const THERMAL_TIME_MIN: f64 = 45.0;", "const THERMAL_TIME_MIN: f64 = 44.0;", "k12_airdata"),
 ("air_scherung_max", A, "const THERMAL_SHEAR_RATIO_MAX: f64 = 10.0;", "const THERMAL_SHEAR_RATIO_MAX: f64 = 9.0;", "k12_airdata"),
 ("air_takeoff_standard", A, "const DEFAULT_TAKEOFF_SPEED: f64 = 10.0;", "const DEFAULT_TAKEOFF_SPEED: f64 = 9.0;", "k12_airdata"),
 ("air_g_grenze", A, "const CLIMB_RATE_G_MIN: f64 = 0.25;", "const CLIMB_RATE_G_MIN: f64 = 0.2;", "k12_airdata"),
 ("air_alpha_vario_ld", A, "const LOW_PASS_FILTER_VARIO_LD_ALPHA: f64 = 0.3;", "const LOW_PASS_FILTER_VARIO_LD_ALPHA: f64 = 0.31;", "k12_airdata"),
 ("air_cruise_gr_alpha", A, "                    0.5,\n", "                    0.4,\n", "k12_airdata"),
 ("air_gewinn_ignoriert", A, "if gain <= 0.0 {", "if false {", "k12_airdata"),
 ("air_dauer_grenze", A, "if duration < THERMAL_TIME_MIN {", "if duration <= THERMAL_TIME_MIN {", "k12_airdata"),
 ("air_sinkrate_flug", A, "if calculated.flight.flying && basic.airspeed_available.is_valid() && polar.is_valid() {", "if basic.airspeed_available.is_valid() && polar.is_valid() {", "k12_airdata"),
 ("air_sinkrate_vorzeichen", A, "-polar.sink_rate_n(basic.indicated_airspeed, g_load)", "polar.sink_rate_n(basic.indicated_airspeed, g_load)", "k12_airdata"),
 ("air_g_last_standard", A, "basic.acceleration.g_load } else { 1.0 };", "basic.acceleration.g_load } else { 0.0 };", "k12_airdata"),
 ("air_ld_vorzeichen", A, "-basic.total_energy_vario,\n                LOW", "basic.total_energy_vario,\n                LOW", "k12_airdata"),
 ("air_thermik_nicht_kreisend", A, "} else {\n            calculated.climb.current_thermal = calculated.climb.last_thermal;", "} else {\n            calculated.climb.current_thermal.clear();", "k12_airdata"),
 ("air_klimmrate_ias_tas", A, "basic.total_energy_vario * ias_to_tas;", "basic.total_energy_vario;", "k12_airdata"),
 ("air_zeitsprung_fenster", A, "update(basic.time, 0.0, 180.0)", "update(basic.time, 0.0, 60.0)", "k12_airdata"),
 ("air_sonne_intervall", A, "15 * 60 * 1_000_000_000", "16 * 60 * 1_000_000_000", "k12_airdata"),
 ("trace_drift_faktor", T, "* 256.0) as i32 as u32", "* 255.0) as i32 as u32", "k12_trace"),
 ("trace_drift_vorzeichen", T, ") as i32 as u32,", ") as u32,", "k12_trace"),
 ("trace_ohne_flug", T, "            || !calculated.flight.flying\n", "", "k12_trace"),
 ("trace_sprint_zeit", T, "Trace::new(0, 120 * 60, SPRINT_TRACE_SIZE)", "Trace::new(0, 119 * 60, SPRINT_TRACE_SIZE)", "k12_trace"),
 ("trace_voll_groesse", T, "const FULL_TRACE_SIZE: u32 = 1024;", "const FULL_TRACE_SIZE: u32 = 1000;", "k12_trace"),
 ("trace_contest_nicht_befuellt", T, "            self.contest.push_back(&point);\n", "", "k12_trace"),
 ("trace_noise_ignoriert", T, "basic.engine_noise_level as u16 } else { 0 }", "basic.engine_noise_level as u16 } else { basic.engine_noise_level as u16 }", "k12_trace"),
 ("contest_ohne_handicap", C, "        self.contest_manager.set_handicap(settings.handicap);\n        self.contest_manager.set_contest(settings.contest);\n        self.contest_manager.update_idle", "        self.contest_manager.set_contest(settings.contest);\n        self.contest_manager.update_idle", "k12_contest"),
 ("contest_ohne_enable", C, "        if !settings.enable {\n            return;\n        }", "", "k12_contest"),
 ("contest_dreieck_falsch", C, "ContestTraces { full: &trace.full, triangle: &trace.contest, sprint: &trace.sprint }", "ContestTraces { full: &trace.full, triangle: &trace.full, sprint: &trace.sprint }", "k12_contest"),
 ("contest_exhaustive_stats", C, "        let result = self.contest_manager.solve_exhaustive(&contest_traces(trace));\n        *contest_stats = self.contest_manager.get_stats().clone();", "        let result = self.contest_manager.solve_exhaustive(&contest_traces(trace));", "k12_contest"),
]
out = []
for name, f, old, new, mod in M:
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k12/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} rot")
open(f"{R}/vergleich/mutanten/k12/erwartung.txt", "w").write("# k12-Gegenversuche (N=2000): GlideComputerAirData, TraceComputer, ContestComputer\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
