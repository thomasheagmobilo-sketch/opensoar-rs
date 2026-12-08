#!/usr/bin/env python3
# Erzeugt die k17-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
N = "computer/src/nearest_airspace.rs"; F = "wegpunkte/src/filter.rs"; L = "wegpunkte/src/list.rs"
MN = "k17_nearest"; MW = "k17_wp"
# (name, modul, datei, alt, neu, erwartung, begruendung)
MUT = [
 ("na_h_kein_fix", MN, N, "if !basic.location_available.is_valid() {\n            /* can't check for airspaces without a GPS fix */\n            return Self::default();", "if false {\n            /* can't check for airspaces without a GPS fix */\n            return Self::default();"),
 ("na_h_band_unten", MN, N, "basic.nav_altitude - 50.0,", "basic.nav_altitude - 40.0,"),
 ("na_h_band_oben", MN, N, "basic.nav_altitude + 50.0)", "basic.nav_altitude + 40.0)"),
 ("na_h_band_immer", MN, N, "basic.nav_altitude_available().then(", "true.then("),
 ("na_h_ohne_outside", MN, N, "                && outside.call(&a.borrow())\n", ""),
 ("na_h_ohne_active", MN, N, "active_airspace_predicate(airspace_warnings, a)\n                && outside", "true\n                && outside"),
 ("na_h_gleichstand_letzter", MN, N, "result.distance < minimum.distance", "result.distance <= minimum.distance"),
 ("na_h_immer_ersetzen", MN, N, "if !minimum.is_defined() || result.distance < minimum.distance {", "if true {"),
 ("na_h_radius_kleiner", MN, N, "query_within_range(location, 30000.0)", "query_within_range(location, 20000.0)"),
 ("na_h_radius_groesser", MN, N, "query_within_range(location, 30000.0)", "query_within_range(location, 40000.0)"),
 ("na_h_abstand_skaliert", MN, N, "closest.distance_s(location))", "closest.distance_s(location) * 1.0001)"),
 ("na_v_kein_fix", MN, N, "if !basic.location_available.is_valid()\n            ||", "if false\n            ||"),
 ("na_v_baro_oder_gps", MN, N, "!basic.baro_altitude_available.is_valid() && !basic.gps_altitude_available.is_valid()", "!basic.baro_altitude_available.is_valid() || !basic.gps_altitude_available.is_valid()"),
 ("na_v_basis_nicht_null", MN, N, "base_delta >= 0.0 &&", "base_delta > 0.0 &&"),
 ("na_v_basis_strikt", MN, N, "base_delta < nearest_delta.abs()", "base_delta <= nearest_delta.abs()"),
 ("na_v_top_nicht_null", MN, N, "top_delta >= 0.0 &&", "top_delta > 0.0 &&"),
 ("na_v_top_strikt", MN, N, "top_delta < nearest_delta.abs()", "top_delta <= nearest_delta.abs()"),
 ("na_v_top_vorzeichen", MN, N, "nearest_delta = -top_delta;", "nearest_delta = top_delta;"),
 ("na_v_ohne_active", MN, N, "            if !active_airspace_predicate(airspace_warnings, &airspace) {\n                continue;\n            }\n", ""),
 ("na_v_agl_null", MN, N, "altitude_agl: calculated.terrain.altitude_agl,", "altitude_agl: 0.0,"),
 ("na_v_basis_ist_oberkante", MN, N, "let base = airspace.borrow().get_base().get_altitude(&altitude);", "let base = airspace.borrow().get_top().get_altitude(&altitude);"),
 ("na_v_top_ist_unterkante", MN, N, "let top = airspace.borrow().get_top().get_altitude(&altitude);", "let top = airspace.borrow().get_base().get_altitude(&altitude);"),
 ("na_v_ergebnis_betrag", MN, N, "Some(a) => Self::new(a, nearest_delta),", "Some(a) => Self::new(a, nearest_delta.abs()),"),
 ("na_v_start_klein", MN, N, "let mut nearest_delta = 100000.0_f64;", "let mut nearest_delta = 1000.0_f64;"),
 ("na_v_hoehe_versetzt", MN, N, "altitude: basic.nav_altitude,", "altitude: basic.nav_altitude + 1.0,"),
 ("wf_typ_airport", MW, F, "TypeFilter::Airport => waypoint.is_airport(),", "TypeFilter::Airport => waypoint.is_landable(),"),
 ("wf_typ_start", MW, F, "TypeFilter::Start => waypoint.is_startpoint(),", "TypeFilter::Start => waypoint.is_finishpoint(),"),
 ("wf_typ_user", MW, F, "WaypointOrigin::User,", "WaypointOrigin::Map,"),
 ("wf_typ_file1", MW, F, "TypeFilter::File1 => waypoint.origin == WaypointOrigin::Primary,", "TypeFilter::File1 => waypoint.origin == WaypointOrigin::Additional,"),
 ("wf_typ_lastused", MW, F, "TypeFilter::LastUsed => false,", "TypeFilter::LastUsed => true,"),
 ("wf_fai_links", MW, F, "v.is_fai_triangle_point(&to_task(waypoint), false)", "v.is_fai_triangle_point(&to_task(waypoint), true)", "gleich", "Treiber ohne Auftrag (task=None): links/rechts wirkt nur in is_fai_angle mit Auftrag, das gehoert zur FAITrianglePointValidator-Pruefung der Aufgabenwelle"),
 ("wf_richtung_aus_ignoriert", MW, F, "if angle.is_negative() {", "if false {"),
 ("wf_richtung_breite", MW, F, "Angle::degrees(18.0)", "Angle::degrees(22.0)"),
 ("wf_richtung_ohne_betrag", MW, F, "(bearing - angle).as_delta().absolute()", "(bearing - angle).as_delta()"),
 ("wf_name_laenge_minus1", MW, F, "string_is_equal_ignore_case_n(&waypoint.name, name, name.len())", "string_is_equal_ignore_case_n(&waypoint.name, name, name.len().saturating_sub(1))"),
 ("wf_name_max_9", MW, F, "pub const NAME_LENGTH: usize = 10;", "pub const NAME_LENGTH: usize = 9;"),
 ("wf_name_ungekuerzt", MW, F, "let n = name.len().min(NAME_LENGTH);", "let n = name.len();"),
 ("wf_distanz_name_umgekehrt", MW, F, "(self.distance <= 0.0 || compare_name(", "(self.distance > 0.0 || compare_name("),
 ("wl_sort_distanz_absteigend", MW, L, "key[a as usize] < key[b as usize]);\n        permute(&mut self.items, &idx);\n    }\n\n    pub fn sort_by_name", "key[a as usize] > key[b as usize]);\n        permute(&mut self.items, &idx);\n    }\n\n    pub fn sort_by_name"),
 ("wl_sort_name_absteigend", MW, L, "key[a as usize] < key[b as usize]);\n        permute(&mut self.items, &idx);\n    }\n\n    /// std::unique", "key[a as usize] > key[b as usize]);\n        permute(&mut self.items, &idx);\n    }\n\n    /// std::unique"),
 ("wl_unique_nie", MW, L, "Some(last) if last.waypoint == it.waypoint => {}", "Some(last) if false && last.waypoint == it.waypoint => {}"),
 ("wl_vektor_vertauscht", MW, L, "GeoVector::from_points(location, &self.waypoint.0.borrow().location)", "GeoVector::from_points(&self.waypoint.0.borrow().location, location)"),
 ("wl_distanz_null_als_umkreis", MW, L, "if self.filter.distance > 0.0 {\n            waypoints.visit_within_range", "if self.filter.distance >= 0.0 {\n            waypoints.visit_within_range"),
 ("wl_umkreis_kleiner", MW, L, "self.filter.distance, &mut add)", "self.filter.distance * 0.99, &mut add)"),
 ("wl_praefix_leer", MW, L, "String::from_utf8_lossy(&self.filter.name).into_owned()", "String::new()"),
 ("wl_filter_aus", MW, L, "if self.filter.matches(&wp.0.borrow(), self.location, &self.triangle_validator) {", "if true {"),
 # laut Konstruktion gleich (Begruendung in der letzten Spalte)
 ("wl_vektor_cache_aus", MW, L, "if !self.vec.is_valid() {", "if true {", "gleich", "reiner Zwischenspeicher: gleiches Ergebnis bei jeder Neuberechnung"),
 ("wf_name_bei_null_distanz", MW, F, "(self.distance <= 0.0 || compare_name(", "(self.distance < 0.0 || compare_name(")
]
out = []
for m in MUT:
    name, mod, f, old, new = m[:5]
    erw = m[5] if len(m) > 5 else "rot"; why = m[6] if len(m) > 6 else ""
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k17/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} {erw}" + (f" {why}" if why else ""))
open(f"{R}/vergleich/mutanten/k17/erwartung.txt", "w").write("# k17-Gegenversuche (N=2000): NearestAirspace, WaypointFilter, WaypointList/-Builder\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
