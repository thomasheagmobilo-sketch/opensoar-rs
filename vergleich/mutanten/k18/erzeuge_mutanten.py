#!/usr/bin/env python3
# Erzeugt die k18-Mutanten (<name>.patch, Format -p1) und erwartung.txt. Jede Ersetzung muss genau einmal vorkommen.
import difflib, os
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
C = "verfolgung/src/cloud.rs"
U = "basis_core/src/units/system.rs"
T = "basis_core/src/atmosphere/temperature.rs"
S = "basis_core/src/units/units_store.rs"
M = "ueberwachung/src/monitor.rs"
# (name, modul, datei, alt, neu, erwartung, begruendung)
L = [
 ("k18_magic_falsch", "k18_cloud", C, "CLOUD_MAGIC: u32 = 0x5753f60f", "CLOUD_MAGIC: u32 = 0x5753f60e", "rot", ""),
 ("k18_alter_13h", "k18_cloud", C, "12 * 3600 * 1_000_000_000", "13 * 3600 * 1_000_000_000", "rot", ""),
 ("k18_write_string_grenze", "k18_cloud", C, "if s.len() > 0xff00 { &s[..0xff00] }", "if s.len() > 0xffff { &s[..0xffff] }", "rot", ""),
 ("k18_read_string_grenze", "k18_cloud", C, "if length > 0xff00 {", "if length >= 0xff00 {", "rot", ""),
 ("k18_write_system_euklid", "k18_cloud", C, "self.write64((t_us / 1_000_000) as u64);", "self.write64(t_us.div_euclid(1_000_000) as u64);", "rot", ""),
 ("k18_read_system_faktor", "k18_cloud", C, "wrapping_mul(1_000_000))", "wrapping_mul(1_000_001))", "rot", ""),
 ("k18_steady_euklid", "k18_cloud", C, "let delta_us = delta_ns / 1000;", "let delta_us = delta_ns.div_euclid(1000);", "rot", ""),
 ("k18_hoehe_flag", "k18_cloud", C, "if self.altitude != -1 {", "if self.altitude != 0 {", "rot", ""),
 ("k18_host_unkown", "k18_cloud", C, 'None => s.write_string(b"unkown"),', 'None => s.write_string(b"unknown"),', "rot", ""),
 ("k18_refresh_immer", "k18_cloud", C, "if location != c.location {", "if true {", "rot", ""),
 ("k18_refresh_nie", "k18_cloud", C, "if location != c.location {", "if false {", "rot", ""),
 ("k18_expire_client_gleich_alt", "k18_cloud", C, "c.stamp < before", "c.stamp <= before", "rot", ""),
 ("k18_expire_thermik", "k18_cloud", C, "t.time < before", "t.time <= before", "rot", ""),
 ("k18_load_client_reihenfolge", "k18_cloud", C, "let c = CloudClient::load(d)?;\n            self.list.push_front(c);", "let c = CloudClient::load(d)?;\n            self.list.push_back(c);", "rot", ""),
 ("k18_load_thermik_reihenfolge", "k18_cloud", C, "let t = CloudThermal::load(d)?;\n            self.list.push_front(t);", "let t = CloudThermal::load(d)?;\n            self.list.push_back(t);", "rot", ""),
 ("k18_data_save_schluss", "k18_cloud", C, "self.thermals.save(s);\n        s.write8(0);\n    }", "self.thermals.save(s);\n    }", "rot", ""),
 ("k18_next_id_zwei", "k18_cloud", C, "self.next_id = self.next_id.wrapping_add(1);", "self.next_id = self.next_id.wrapping_add(2);", "rot", ""),
 ("k18_refresh_stempel", "k18_cloud", C, "            c.stamp = now;\n            /* Refresh()", "            /* Refresh()", "rot", ""),
 ("k18_refresh_hoehe", "k18_cloud", C, "            c.altitude = altitude;\n            self.list.push_front(c);", "            self.list.push_front(c);", "rot", ""),
 ("k18_kml_client_grenze", "k18_cloud", C, "if c.stamp >= min_stamp {", "if c.stamp > min_stamp {", "rot", ""),
 ("k18_kml_thermik_grenze", "k18_cloud", C, "if t.time >= min_time {", "if t.time > min_time {", "rot", ""),
 ("k18_fmt_nan_vorzeichen", "k18_cloud", C, '"-nan".to_string() } else { "nan".to_string() }', '"nan".to_string() } else { "-nan".to_string() }', "rot", ""),
 ("k18_fmt_stellen", "k18_cloud", C, 'format!("{:.6}", x)', 'format!("{:.5}", x)', "rot", ""),
 ("k18_thermik_hoehe_16", "k18_cloud", C, "self.bottom_location.altitude as i32,", "self.bottom_location.altitude as i16 as i32,", "rot", ""),
 ("k18_thermik_lift_255", "k18_cloud", C, "be16(t, 28) as f64 / 256.0", "be16(t, 28) as f64 / 255.0", "rot", ""),
 ("k18_version_pruefung", "k18_cloud", C, "if d.read32()? != CLOUD_VERSION {", "if d.read32()? > CLOUD_VERSION {", "rot", ""),
 ("k18_ntop6_einzelnull", "k18_cloud", C, "best_len < 2", "best_len < 1", "rot", ""),
 ("k18_client_hoehe_vorzeichen", "k18_cloud", C, "be16(fix, 42) as i16 as i32,", "be16(fix, 42) as i32,", "rot", ""),
 ("k18_expire_schleife_einmal", "k18_cloud", C, "while self.list.back().is_some_and(|c| c.stamp < before) {", "if self.list.back().is_some_and(|c| c.stamp < before) {", "rot", ""),
 ("k18_gleich_alter_reihenfolge", "k18_cloud", C, "12 * 3600 * 1_000_000_000", "3600 * 12 * 1_000_000_000", "gleich", "Faktoren vertauscht, gleiches Produkt (Konstante identisch)"),
 ("k18_gleich_string_kuerzung", "k18_cloud", C, "if s.len() > 0xff00 { &s[..0xff00] }", "if s.len() >= 0xff00 { &s[..0xff00] }", "gleich", "bei Laenge genau 0xff00 ist s[..0xff00] == s (aequivalenter Mutant)"),
 ("k18_gleich_next_id_maske", "k18_cloud", C, "self.next_id = self.next_id.wrapping_add(1);", "self.next_id = self.next_id.wrapping_add(1) & 0xffff_ffff;", "gleich", "next_id ist u32, die Maske ist wirkungslos"),
 ("k18_units_sys_faktor", "k18_units", U, "(value - ud.offset_to_user) / ud.factor_to_user", "(value - ud.offset_to_user) * ud.factor_to_user", "rot", ""),
 ("k18_units_user_offset", "k18_units", U, "value * ud.factor_to_user + ud.offset_to_user", "value * ud.factor_to_user - ud.offset_to_user", "rot", ""),
 ("k18_units_celsius_offset", "k18_units", T, "pub const CELSIUS_OFFSET: f64 = 273.15;", "pub const CELSIUS_OFFSET: f64 = 273.16;", "rot", ""),
 ("k18_units_preset_index", "k18_units", S, "return (i + 1) as u32;", "return i as u32;", "rot", ""),
 ("k18_monitor_sperre_31s", "k18_monitor", M, "check_update_at(w.now_ns, 30 * SECOND_NS)", "check_update_at(w.now_ns, 31 * SECOND_NS)", "rot", ""),
 ("k18_monitor_limiter_501ms", "k18_monitor", M, "RateLimiter::new(500 * MS_NS, 25 * MS_NS)", "RateLimiter::new(501 * MS_NS, 25 * MS_NS)", "rot", ""),
 ("k18_monitor_limiter_grenze", "k18_monitor", M, "if elapsed >= 0 && elapsed < self.period {", "if elapsed >= 0 && elapsed <= self.period {", "gleich", "bei elapsed == period addiert der Zweig period - elapsed = 0 (aequivalenter Mutant)"),
 ("k18_monitor_mat_oz", "k18_monitor", M, "            || stats.inside_oz\n", "", "rot", ""),
 ("k18_monitor_start_aktiv", "k18_monitor", M, "&& c.ordered_task_stats.active_index == 0\n", "", "rot", ""),
]
erw = ["# k18-Gegenversuche (N=2000): Cloud (Serialiser, Container, KML), Units, Monitor"]
for name, mod, f, a, b, e, why in L:
    src = open(os.path.join(R, f)).read()
    assert src.count(a) == 1, (name, src.count(a))
    new = src.replace(a, b)
    d = "".join(difflib.unified_diff(src.splitlines(True), new.splitlines(True), "a/" + f, "b/" + f, n=3))
    open(os.path.join(R, "vergleich/mutanten/k18", name + ".patch"), "w").write(d)
    erw.append(f"{name} {mod} {e}" + (f" {why}" if why else ""))
open(os.path.join(R, "vergleich/mutanten/k18/erwartung.txt"), "w").write("\n".join(erw) + "\n")
print(len(L), "Mutanten")
