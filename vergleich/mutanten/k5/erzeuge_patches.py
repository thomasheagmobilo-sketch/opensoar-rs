#!/usr/bin/env python3
# Erzeugt die k5-Mutanten-Patches (Stand: Arbeitsbaum sauber; jede Datei wird nach dem Diff wiederhergestellt).
import difflib, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M = [  # name, datei, alt, neu, modul, thema
 ("hexid_basis10", "flarm/src/id.rs", "strtol(input, start, 16)", "strtol(input, start, 10)", "k5_flarm"),
 ("hexid_24bit", "flarm/src/id.rs", "(v as u32, end)", "((v as u32) & 0xFF_FFFF, end)", "k5_flarm"),
 ("net_zeilenlaenge", "flarm/src/flarmnet.rs", "line.len() < 172", "line.len() < 173", "k5_flarmnet"),
 ("net_latin1_bit7", "flarm/src/flarmnet.rs", "strtoul(&tmp, 0, 16).0 as u8", "(strtoul(&tmp, 0, 16).0 as u8) & 0x7f", "k5_flarmnet"),
 ("net_feldgrenze", "flarm/src/flarmnet.rs", "let limit = N - 2;", "let limit = N - 1;", "k5_flarmnet"),
 ("alter_60s_grenze", "flarm/src/calculations.rs", "MAX_AGE: f64 = 60.0", "MAX_AGE: f64 = 61.0", "k5_flarm"),
 ("alarm_gleichstand", "flarm/src/list.rs", "t.distance < o.distance", "t.distance <= o.distance", "k5_flarm"),
 ("steig30s_fenster", "flarm/src/calculations.rs", "time, altitude, 30.0", "time, altitude, 31.0", "k5_flarm"),
 ("freundesfarbe_team", "flarm/src/traffic_databases.rs", "color = FlarmColor::Green;", "color = FlarmColor::Blue;", "k5_flarm"),
 ("namenssuche_letzter", "flarm/src/name_database.rs", "self.data.iter().position(|r| string_is_equal(r.name.as_bytes(), name))", "self.data.iter().rposition(|r| string_is_equal(r.name.as_bytes(), name))", "k5_flarm"),
 ("namen_ids_max", "flarm/src/name_database.rs", "if out.len() as u32 == max {", "if out.len() as u32 + 1 == max {", "k5_flarm"),
 ("zeitdifferenz_ticks", "flarm/src/computer.rs", "as f64 / 64.0", "as f64 / 60.0", "k5_flarm"),
 ("profil_schluessel_blau", "flarm/src/profile.rs", 'load_color(map, db, b"FriendsBlue", FlarmColor::Blue);', 'load_color(map, db, b"FriendsBlue", FlarmColor::Yellow);', "k5_flarm"),
 ("nah_bereich_4000", "flarm/src/list.rs", "RoughDistance::new(4000.0)", "RoughDistance::new(4001.0)", "k5_flarm"),
 ("pol_roughspeed_saettigt", "basis_core/src/rough/rough_speed.rs", "(x * 512.0) as i32 as u16", "(x * 512.0) as u16", "k5_flarm"),   # Pol: Abstand/dt > 128 m/s, C++ kuerzt int32 auf 16 Bit
]
exp = ["# k5-Gegenversuche (N=2000): Rust-Seite des Crates flarm"]
for name, f, old, new, mod in M:
    s = open(f).read()
    assert s.count(old) == 1, (name, s.count(old))
    t = s.replace(old, new)
    d = "".join(difflib.unified_diff(s.splitlines(True), t.splitlines(True), "a/" + f, "b/" + f, n=3))
    d = f"diff --git a/{f} b/{f}\n" + d
    open(f"vergleich/mutanten/k5/{name}.patch", "w").write(d)
    exp.append(f"{name} {mod} rot")
open("vergleich/mutanten/k5/erwartung.txt", "w").write("\n".join(exp) + "\n")
