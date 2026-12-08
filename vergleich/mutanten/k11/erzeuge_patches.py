#!/usr/bin/env python3
# Erzeugt die k11-Mutanten-Patches (Arbeitsbaum bleibt unveraendert; nur Diffs werden geschrieben).
import difflib, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
B = "computer/src/basic_computer.rs"
C = "computer/src/condition_monitor/"
M = [  # name, datei, alt, neu, modul
 ("baro_fallback_gps", B, "features.nav_baro_altitude_enabled && basic.baro_altitude_available.is_valid()", "features.nav_baro_altitude_enabled", "k11_basic"),
 ("energiehoehe_formel", B, "square(basic.true_airspeed) * INVERSE_2G", "basic.true_airspeed * INVERSE_2G", "k11_basic"),
 ("te_hoehe_basis", B, "basic.nav_altitude + basic.energy_height", "basic.gps_altitude + basic.energy_height", "k11_basic"),
 ("netto_vorzeichen", B, "basic.brutto_vario - vario.sink_rate", "basic.brutto_vario + vario.sink_rate", "k11_basic"),
 ("netto_geliefert_ignoriert", B, "fn compute_netto_vario(basic: &mut MoreData, vario: &VarioInfo) {\n    if basic.netto_vario_available.is_valid() {", "fn compute_netto_vario(basic: &mut MoreData, vario: &VarioInfo) {\n    if !basic.netto_vario_available.is_valid() {", "k11_basic"),
 ("track_mindestabstand", B, "v.distance >= 1.0", "v.distance >= 1.1", "k11_basic"),
 ("heading_ohne_wind_bedingung", B, "(basic.ground_speed > 0.0 || calculated.wind.is_non_zero())", "(basic.ground_speed > 0.0 && calculated.wind.is_non_zero())", "k11_basic"),
 ("heading_winkelnormierung", B, "Angle::from_xy(y0, x0).as_bearing()", "Angle::from_xy(y0, x0)", "k11_basic"),
 ("gps_vario_zeitbasis", B, "let delta_t = basic.time - last_gps.time;", "let delta_t = basic.time - last.time;", "k11_basic"),
 ("validity_fenster_ende", "nmea/src/validity.rs", "self.is_valid() && (now < self.last || now > self.last.wrapping_add(max_age))", "self.is_valid() && (now < self.last || now >= self.last.wrapping_add(max_age))", "k1_flug"),
 ("wind_schwelle_betrag", C + "wind.rs", "mag_change > 2.5", "mag_change > 2.6", "k11_cond"),
 ("wind_schwelle_richtung", C + "wind.rs", "Angle::degrees(45.0)", "Angle::degrees(46.0)", "k11_cond"),
 ("sonnenuntergang_utc_offset", C + "sunset.rs", "f64::from(settings.utc_offset.as_minutes()) * 60.0", "f64::from(settings.utc_offset.as_minutes()) * 30.0", "k11_cond"),
 ("aat_ohne_targets_pruefung", C + "aat_time.rs", "            || !calculated.ordered_task_stats.has_targets\n", "", "k11_cond"),
 ("endanflug_schwelle_ueber", C + "final_glide.rs", "self.last_tad < -50.0 && self.tad > 1.0", "self.last_tad < -50.0 && self.tad > 2.0", "k11_cond"),
 ("endanflug_intervall", C + "final_glide.rs", "MonitorTimes::new(5.0 * 60.0, 1.0), tad: 0.0", "MonitorTimes::new(4.0 * 60.0, 1.0), tad: 0.0", "k11_cond"),
 ("monitor_pruefintervall", C + "mod.rs", "t >= self.last_time_check + self.interval_check", "t >= self.last_time_check + self.interval_check * 1.1", "k11_cond"),
 ("luftraum_innen_aktiv", C + "airspace_enter.rs", "i.is_inside() && i.is_active()", "i.is_inside()", "k11_cond"),
 ("luftraum_ereignis_vertauscht", C + "airspace_enter.rs", "events.push(Event::Gce(Gce::AirspaceEnter))", "events.push(Event::Gce(Gce::AirspaceNear))", "k11_cond"),
 ("log_sprungschwelle", "computer/src/log_computer.rs", "distance_s(&self.last_location) > 200.0", "distance_s(&self.last_location) > 201.0", "k11_stats"),
 ("log_schnellintervall", "computer/src/log_computer.rs", "period = 1.0;", "period = 2.0;", "k11_stats"),
 ("stats_abtastperiode", "computer/src/stats_computer.rs", "const PERIOD: f64 = 60.0;", "const PERIOD: f64 = 61.0;", "k11_stats"),
 ("stats_taskspeed_grenze", "computer/src/stats_computer.rs", "inst_speed_slow >= 0.0", "inst_speed_slow > 0.0", "k11_stats"),
]
exp = ["# k11-Gegenversuche (N=2000): BasicComputer, ConditionMonitor, StatsComputer/LogComputer"]
for name, f, old, new, mod in M:
    s = open(f).read()
    assert s.count(old) == 1, (name, s.count(old))
    t = s.replace(old, new)
    d = "".join(difflib.unified_diff(s.splitlines(True), t.splitlines(True), "a/" + f, "b/" + f, n=3))
    d = f"diff --git a/{f} b/{f}\n" + d
    open(f"vergleich/mutanten/k11/{name}.patch", "w").write(d)
    exp.append(f"{name} {mod} rot")
open("vergleich/mutanten/k11/erwartung.txt", "w").write("\n".join(exp) + "\n")
