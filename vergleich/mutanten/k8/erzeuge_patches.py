#!/usr/bin/env python3
# Erzeugt die k8-Mutanten-Patches (Stand: Arbeitsbaum sauber; die Dateien werden nicht veraendert, nur Diffs geschrieben).
import difflib, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
V = "klang/src/vario_synthesiser.rs"
M = [  # name, datei, alt, neu, modul
 ("deadband_obergrenze", V, "ivario >= self.min_dead && ivario <= self.max_dead", "ivario >= self.min_dead && ivario < self.max_dead", "k8_klang"),
 ("deadband_untergrenze", V, "ivario >= self.min_dead && ivario <= self.max_dead", "ivario > self.min_dead && ivario <= self.max_dead", "k8_klang"),
 ("steigwert_obergrenze", V, "clamp(MIN_VARIO, MAX_VARIO)", "clamp(MIN_VARIO, MAX_VARIO - 1)", "k8_klang"),
 ("periode_stille_gerundet", V, "(period_ms / 3) as usize", "((period_ms as f64 / 3.0).round()) as usize", "k8_klang"),
 ("frequenz_ohne_umlauf", V, "(ivario as u32).wrapping_mul(self.max_frequency.wrapping_sub(self.zero_frequency))", "(ivario as u32).saturating_mul(self.max_frequency.wrapping_sub(self.zero_frequency))", "k8_klang"),
 ("phasenakku_maske", "klang/src/tone_synthesiser.rs", "self.angle.wrapping_add(self.increment) & INT_ANGLE_MASK as u32", "self.angle.wrapping_add(self.increment) & (INT_ANGLE_MASK as u32 >> 1)", "k8_klang"),
 ("sinus_amplitude", "klang/src/tone_synthesiser.rs", "32767 / 1024", "32767 / 1023", "k8_klang"),
 ("mischer_untergrenze", "klang/src/audio_algorithms.rs", "i16::MIN\n    } else", "i16::MIN + 1\n    } else", "k8_klang"),
 ("mischer_ueberlauf_saettigend", "klang/src/audio_algorithms.rs", "d.wrapping_add(clip(", "d.saturating_add(clip(", "k8_klang"),
 ("lautstaerke_unter100", "klang/src/volume_controller.rs", "max_safe * vol_percent / 100", "max_safe * vol_percent / 101", "k8_klang"),
 ("lautstaerke_ueber100", "klang/src/volume_controller.rs", "(Self::max_value() - 100) as f32", "(Self::max_value() - 99) as f32", "k8_klang"),
 ("luftdichte_konstante", "basis_core/src/atmosphere/air_density.rs", "const K4: f64 = 44330.8", "const K4: f64 = 44330.9", "k8_atmo"),
 ("druckhoehe_vorzeichen", "basis_core/src/atmosphere/pressure.rs", "powf(K1) - K2 * alt", "powf(K1) + K2 * alt", "k8_atmo"),
 ("taupunkt_konstante", "basis_core/src/atmosphere/dew_point.rs", "237.3 + c", "237.4 + c", "k8_atmo"),
 ("wolkenbasis_vorzeichen", "basis_core/src/atmosphere/cu_sonde.rs", "-(self.cslevels[l].dry_temperature - self.cslevels[l].dewpoint).to_kelvin()", "(self.cslevels[l].dry_temperature - self.cslevels[l].dewpoint).to_kelvin()", "k8_atmo"),
 ("team_abstand_rundung", "basis_core/src/team_code.rs", "uround(range / 100.0)", "(range / 100.0) as u32", "k8_team"),
 ("team_basis_ziffer", "basis_core/src/team_code.rs", "10 + (c - b'A') as u32", "9 + (c - b'A') as u32", "k8_team"),
 ("plane_default_handicap", "computer/src/plane.rs", "plane.handicap = 100;", "plane.handicap = 101;", "k8_plane"),
 ("plane_default_vmax", "computer/src/plane.rs", "plane.max_speed = 55.555;", "plane.max_speed = 55.556;", "k8_plane"),
 ("plane_leermasse_aus_trockenmasse", "computer/src/plane.rs", "plane.dry_mass_obsolete - 90.", "plane.dry_mass_obsolete - 91.", "k8_plane"),
 ("plane_schreiben_feldname", "computer/src/plane.rs", 'b"MaxBallast", &f(', 'b"MaxBallas", &f(', "k8_plane"),
 ("plane_lesen_erster_gewinnt", "computer/src/plane.rs", "if !has_registration && key == b\"Registration\"", "if key == b\"Registration\"", "k8_plane"),
 ("plane_vmax_untergrenze", "computer/src/plane.rs", "gp.get_v_min() + 10.0", "gp.get_v_min() + 11.0", "k8_plane"),
]
exp = ["# k8-Gegenversuche (N=2000): klang, Atmosphaere, TeamCode, Plane"]
for name, f, old, new, mod in M:
    s = open(f).read()
    assert s.count(old) == 1, (name, s.count(old))
    t = s.replace(old, new)
    d = "".join(difflib.unified_diff(s.splitlines(True), t.splitlines(True), "a/" + f, "b/" + f, n=3))
    d = f"diff --git a/{f} b/{f}\n" + d
    open(f"vergleich/mutanten/k8/{name}.patch", "w").write(d)
    exp.append(f"{name} {mod} rot")
open("vergleich/mutanten/k8/erwartung.txt", "w").write("\n".join(exp) + "\n")
