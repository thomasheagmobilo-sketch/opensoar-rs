#!/usr/bin/env python3
# Erzeugt die k24-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
MO = "oberflaeche/src/mo_file.rs"; REPO = "oberflaeche/src/file_repository.rs"; GES = "oberflaeche/src/gesture_manager.rs"
KIN = "oberflaeche/src/kinetic_manager.rs"; BAL = "oberflaeche/src/ballast_dump_manager.rs"; MRK = "oberflaeche/src/markers.rs"
M1 = "k24_mo"; M2 = "k24_repo"; M3 = "k24_ui"; M4 = "k24_misc"
# (name, modul, datei, alt, neu[, erwartung, begruendung])
MUT = [
 # ---- MOFile ----
 ("mo_magic_nativ_vertauscht", M1, MO, "if magic == 0x950412de {\n            self.native_byte_order = true;", "if magic == 0x950412de {\n            self.native_byte_order = false;"),
 ("mo_magic_flip_nicht_erkannt", M1, MO, "} else if magic == 0xde120495 {\n            self.native_byte_order = false;", "} else if magic == 0xde120495 {\n            return;"),
 ("mo_n_grenze_groesser", M1, MO, "if n >= 0x100000 {", "if n > 0x100000 {"),
 ("mo_n_grenze_kleiner", M1, MO, "if n >= 0x100000 {", "if n >= 0xfffff {"),
 ("mo_kopf_27", M1, MO, "if self.raw.len() < HEADER_SIZE {", "if self.raw.len() < HEADER_SIZE - 1 {"),
 ("mo_kopf_29", M1, MO, "if self.raw.len() < HEADER_SIZE {", "if self.raw.len() < HEADER_SIZE + 1 {"),
 ("mo_trans_tabelle_nicht_geprueft", M1, MO, "            || translation_table_offset > size\n", ""),
 ("mo_tabellenplatz_orig_fehlt", M1, MO, "            || n_us > (size - original_table_offset) / ENTRY_SIZE\n", ""),
 ("mo_tabellenplatz_trans_fehlt", M1, MO, "            || n_us > (size - translation_table_offset) / ENTRY_SIZE\n", ""),
 ("mo_strlen_nicht_geprueft", M1, MO, "if strlen != length {", "if false && strlen != length {"),
 ("mo_letzter_treffer", M1, MO, "for s in &self.strings[..self.count as usize] {", "for s in self.strings[..self.count as usize].iter().rev() {"),
 ("mo_lookup_ohne_nul_ende", M1, MO, "let p = &p[..p.iter().position(|&c| c == 0).unwrap_or(p.len())];", ""),
 ("mo_lookup_praefix", M1, MO, "if &self.raw[s.original.0..s.original.0 + s.original.1] == p {", "if self.raw[s.original.0..s.original.0 + s.original.1].starts_with(p) {"),
 ("mo_fehler_behaelt_zahl", M1, MO, "                None => return,\n            }\n        }\n        self.strings = strings;", "                None => { self.count = n; return; }\n            }\n        }\n        self.strings = strings;"),

 # ---- Repository (Parser + FileRepository) ----
 ("rp_strip_rechts_lt", M2, REPO, "while e > 0 && s[e - 1] <= 0x20 {", "while e > 0 && s[e - 1] < 0x20 {"),
 ("rp_strip_rechts_1f", M2, REPO, "while e > 0 && s[e - 1] <= 0x20 {", "while e > 0 && s[e - 1] <= 0x1f {"),
 ("rp_strip_links_lt", M2, REPO, "take_while(|&&c| c > 0 && c <= 0x20)", "take_while(|&&c| c > 0 && c < 0x20)"),
 ("rp_leerer_name_erlaubt", M2, REPO, "    if name.is_empty() {\n        return None; // empty name\n    }\n", ""),
 ("rp_name_ohne_strip", M2, REPO, "let name = strip_right(&line[..sep]);", "let name = &line[..sep];"),
 ("rp_wert_ohne_strip_links", M2, REPO, "let value = strip_right(strip_left(&line[sep + 1..]));", "let value = strip_right(&line[sep + 1..]);"),
 ("rp_wert_ohne_strip_rechts", M2, REPO, "let value = strip_right(strip_left(&line[sep + 1..]));", "let value = strip_left(&line[sep + 1..]);"),
 ("rp_trenner_letztes_gleich", M2, REPO, "let sep = line.iter().position(|&c| c == b'=')?;", "let sep = line.iter().rposition(|&c| c == b'=')?;"),
 ("rp_kommentar_nicht_erkannt", M2, REPO, "if line.is_empty() || line[0] == b'#' {", "if line.is_empty() {"),
 ("rp_commit_leer_ist_fehler", M2, REPO, "    if file.is_empty() {\n        return true;\n    }\n    if !file.is_valid() {", "    if file.is_empty() {\n        return false;\n    }\n    if !file.is_valid() {"),
 ("rp_commit_ungueltig_ist_ok", M2, REPO, "    if !file.is_valid() {\n        return false;\n    }", "    if !file.is_valid() {\n        return true;\n    }"),
 ("rp_uri_nicht_pflicht", M2, REPO, "!self.name.is_empty() && !self.uri.is_empty()", "!self.name.is_empty()"),
 ("rp_ende_ohne_commit", M2, REPO, "\n    commit(repository, &mut file)\n}", "\n    true\n}"),
 ("rp_name_ohne_commit", M2, REPO, "            if !commit(repository, &mut file) {\n                return false;\n            }\n            file.name", "            file.name"),
 ("rp_vor_name_nicht_ignoriert", M2, REPO, "        } else if file.is_empty() {\n            // ignore\n        } else if name == b\"uri\" {", "        } else if name == b\"uri\" {"),
 ("rp_area_8", M2, REPO, "value[..value.len().min(7)]", "value[..value.len().min(8)]"),
 ("rp_area_6", M2, REPO, "value[..value.len().min(7)]", "value[..value.len().min(6)]"),
 ("rp_typ_xci_task_vertauscht", M2, REPO, "b\"xci\" => file.file_type = FileType::Xci,", "b\"xci\" => file.file_type = FileType::Task,"),
 ("rp_typ_igc_erkannt", M2, REPO, "b\"task\" => file.file_type = FileType::Task,", "b\"task\" => file.file_type = FileType::Task,\n                b\"igc\" => file.file_type = FileType::Igc,"),
 ("rp_typ_details_als_waypoint", M2, REPO, "b\"waypoint-details\" => file.file_type = FileType::WaypointDetails,", "b\"waypoint-details\" => file.file_type = FileType::Waypoint,"),
 ("rp_typ_ohne_flarmnet", M2, REPO, "                b\"flarmnet\" => file.file_type = FileType::Flarmnet,\n", ""),
 ("rp_datum_jahr_breite_5", M2, REPO, "let y = scan_unsigned(s, &mut pos, 4)?;", "let y = scan_unsigned(s, &mut pos, 5)?;"),
 ("rp_datum_jahr_breite_3", M2, REPO, "let y = scan_unsigned(s, &mut pos, 4)?;", "let y = scan_unsigned(s, &mut pos, 3)?;"),
 ("rp_datum_monat_breite_3", M2, REPO, "let m = scan_unsigned(s, &mut pos, 2)?;", "let m = scan_unsigned(s, &mut pos, 3)?;"),
 ("rp_datum_tag_breite_3", M2, REPO, "let d = scan_unsigned(s, &mut pos, 2)?;", "let d = scan_unsigned(s, &mut pos, 3)?;"),
 ("rp_datum_tag_optional", M2, REPO, "let d = scan_unsigned(s, &mut pos, 2)?;", "let d = scan_unsigned(s, &mut pos, 2).unwrap_or(0);"),
 ("rp_datum_ohne_vorzeichen", M2, REPO, "if *pos < s.len() && (s[*pos] == b'+' || s[*pos] == b'-') {", "if false {"),
 ("rp_datum_vorzeichen_zaehlt_nicht", M2, REPO, "        *pos += 1;\n        left -= 1;\n    }\n    let mut v", "        *pos += 1;\n    }\n    let mut v"),
 ("rp_datum_minus_ohne_negation", M2, REPO, "Some(if neg { (v as u32).wrapping_neg() } else { v as u32 })", "Some(v as u32)"),
 ("rp_datum_leerraum_nicht_uebersprungen", M2, REPO, "    while *pos < s.len() && matches!(s[*pos], b' ' | b'\\t' | b'\\n' | 0x0b | 0x0c | b'\\r') {\n        *pos += 1;\n    }\n", ""),
 ("rp_datum_trenner_nicht_geprueft", M2, REPO, "    if s.get(pos) != Some(&b'-') {\n        return None;\n    }\n    pos += 1;\n    let m", "    pos += 1;\n    let m"),
 ("rp_hash_laenge_mindestens", M2, REPO, "if hex.len() != 64 {", "if hex.len() < 64 {"),
 ("rp_hash_nur_kleinbuchstaben", M2, REPO, "            b'A'..=b'F' => Some(c - b'A' + 10),\n", ""),
 ("rp_hash_ungueltig_nullt", M2, REPO, "            if let Some(h) = parse_hex_string32(value) {\n                file.sha256_hash = h;\n            }", "            file.sha256_hash = parse_hex_string32(value).unwrap_or([0; 32]);"),
 ("rp_clear_typ_bleibt", M2, REPO, "        self.file_type = FileType::Unknown;\n", ""),
 ("rp_clear_datum_bleibt", M2, REPO, "        self.update_date = BrokenDate::invalid();\n", ""),
 ("rp_clear_hash_bleibt", M2, REPO, "        self.sha256_hash = [0; 32];\n    }", "    }"),
 ("rp_clear_area_bleibt", M2, REPO, "        self.area.clear();\n", ""),
 ("rp_clear_uri_bleibt", M2, REPO, "        self.uri.clear();\n        self.area", "        self.area"),
 ("rp_suche_letzter_treffer", M2, REPO, "self.files.iter().find(|f| f.name == name)", "self.files.iter().rev().find(|f| f.name == name)"),
 ("rp_suche_ohne_nul_ende", M2, REPO, "        let name = cstr(name);\n        self.files", "        self.files"),
 # ---- Gesten/Kinetik/Ballast/Markierungen ----
 ('ges_dir_u_ge_gt', M3, GES, '-dy >= dx.abs() * 2', '-dy > dx.abs() * 2'),
 ('ges_dir_d_ge_gt', M3, GES, 'if dy > 0 && dy >= dx.abs() * 2', 'if dy > 0 && dy > dx.abs() * 2'),
 ('ges_dir_r_ge_gt', M3, GES, 'if dx > 0 && dx >= dy.abs() * 2', 'if dx > 0 && dx > dy.abs() * 2'),
 ('ges_dir_l_ge_gt', M3, GES, '-dx >= dy.abs() * 2', '-dx > dy.abs() * 2'),
 ('ges_dir_faktor_3', M3, GES, '-dy >= dx.abs() * 2', '-dy >= dx.abs() * 3'),
 ('ges_dir_l_faktor_1', M3, GES, '-dx >= dy.abs() * 2', '-dx >= dy.abs()'),
 ('ges_schwelle_gleich_zaehlt', M3, GES, 'compare_squared(dx, dy, self.threshold) != 1', 'compare_squared(dx, dy, self.threshold) < 0'),
 ('ges_drag_last_nicht_gesetzt', M3, GES, '        self.drag_last = p;\n\n        let direction', '\n        let direction'),
 ('ges_gleiche_richtung_wiederholt', M3, GES, '*self.gesture.last().unwrap() != direction', '*self.gesture.last().unwrap() == direction'),
 ('ges_kapazitaet_11', M3, GES, 'self.gesture.len() < GESTURE_CAPACITY', 'self.gesture.len() < 11'),
 ('ges_kapazitaet_9', M3, GES, 'self.gesture.len() < GESTURE_CAPACITY', 'self.gesture.len() < 9'),
 ('ges_start_leert_nicht', M3, GES, '        self.gesture.clear();\n', ''),
 ('ges_start_schwelle_nicht', M3, GES, '        self.threshold = threshold;\n', ''),
 ('ges_start_drag_last_nicht', M3, GES, '        self.drag_last = p;\n        self.gesture.clear();', '        self.gesture.clear();'),
 ('trk_start_ein_punkt', M3, GES, '        self.points.push(p);\n        self.points.push(p);', '        self.points.push(p);'),
 ('trk_start_leert', M3, GES, '        self.points.push(p);\n        self.points.push(p);', '        self.points.clear();\n        self.points.push(p);\n        self.points.push(p);'),
 ('trk_update_letzter_nicht_ueberschrieben', M3, GES, '*last = p;', 'let _ = last;'),
 ('trk_update_immer_anhaengen', M3, GES, '        if !self.base.update(p) {\n            return false;\n        }\n        self.points.push(p);\n        true', '        let r = self.base.update(p);\n        self.points.push(p);\n        r'),
 ('trk_finish_leert_nicht', M3, GES, '        self.points.clear();\n        self.base.finish()', '        self.base.finish()'),
 ('trk_haspoints_gt2', M3, GES, 'self.points.len() >= 2', 'self.points.len() > 2'),
 ('trk_haspoints_ge1', M3, GES, 'self.points.len() >= 2', 'self.points.len() >= 1'),
 ('kin_filter_le', M3, KIN, 'dt < 15_000_000', 'dt <= 15_000_000'),
 ('kin_filter_14ms', M3, KIN, 'dt < 15_000_000', 'dt < 14_999_999'),
 ('kin_schwelle_200_ge', M3, KIN, 'dt > 200_000_000', 'dt >= 200_000_000'),
 ('kin_move_clock_nicht_gesetzt', M3, KIN, '        self.clock.update(now);\n\n        let dx', '\n        let dx'),
 ('kin_v_ohne_dt', M3, KIN, 'dx as f64 / to_float_seconds(dt)', 'dx as f64 / 0.015'),
 ('kin_end_ohne_halbe', M3, KIN, '(self.v / 2.0)', 'self.v'),
 ('kin_up_steady_fehlt', M3, KIN, '            self.end = x;\n            self.steady = true;', '            self.end = x;'),
 ('kin_pos_ge_gt', M3, KIN, 't as f64 >= self.stopping_time * 1e9', 't as f64 > self.stopping_time * 1e9'),
 ('kin_pos_formel_ohne_zwei', M3, KIN, 'self.v * ts * ts / (2.0 * self.stopping_time)', 'self.v * ts * ts / self.stopping_time'),
 ('kin_pos_steady_bei_end_fehlt', M3, KIN, '        if x == self.end {\n            self.steady = true;\n        }\n', ''),
 ('kin_down_v_bleibt', M3, KIN, '        self.clock.update(now);\n        self.v = 0.0;', '        self.clock.update(now);'),
 ('kin_down_steady_bleibt', M3, KIN, '        self.steady = false;\n        self.last = x;', '        self.last = x;'),
 ('kin_move_last_nicht_gesetzt', M3, KIN, '        self.last = x;\n    }\n\n    pub fn mouse_up', '    }\n\n    pub fn mouse_up'),
 ('bal_dump0_ohne_stop', M4, BAL, 'dump_time == 0 {\n            self.stop();\n            return false;', 'dump_time == 0 {\n            return false;'),
 ('bal_clock_nicht_aktualisiert', M4, BAL, '        self.ballast_clock.update(now);\n\n        let ballast', '\n        let ballast'),
 ('bal_leer_le', M4, BAL, 'if ballast < 0.0 {', 'if ballast <= 0.0 {'),
 ('bal_leer_ohne_litres_null', M4, BAL, '        glide_polar.set_ballast_litres(0.0);\n', ''),
 ('bal_leer_ohne_stop', M4, BAL, 'if ballast < 0.0 {\n            self.stop();', 'if ballast < 0.0 {'),
 ('bal_formel_ms', M4, BAL, '(dt as f64 / 1e9) / dump_time as f64', '(dt as f64 / 1e6) / dump_time as f64'),
 ('bal_start_ohne_clock', M4, BAL, '        self.ballast_clock.update(now);\n    }\n\n    pub fn stop', '    }\n\n    pub fn stop'),
 ('bal_setenabled_start_immer', M4, BAL, 'if enabled && !self.is_enabled() {', 'if enabled {'),
 ('bal_setenabled_stop_nie', M4, BAL, '} else if !enabled && self.is_enabled() {', '} else if false {'),
 ('bal_setballast_litres', M4, BAL, 'glide_polar.set_ballast(ballast);', 'glide_polar.set_ballast_litres(ballast);'),
 ('bal_rueckgabe_leer_true', M4, BAL, '            glide_polar.set_ballast_litres(0.0);\n            return false;', '            glide_polar.set_ballast_litres(0.0);\n            return true;'),
 ('mrk_jahr_breite_2', M4, MRK, '{:02}.{:02}.{:04}', '{:02}.{:02}.{:02}'),
 ('mrk_tag_monat_vertauscht', M4, MRK, '        time.date.day,\n        time.date.month,\n', '        time.date.month,\n        time.date.day,\n'),
 ('mrk_min_sek_vertauscht', M4, MRK, '        time.time.minute,\n        time.time.second,\n', '        time.time.second,\n        time.time.minute,\n'),
 ('mrk_lon_5_stellen', M4, MRK, 'Lon:{:.6}', 'Lon:{:.5}'),
 ('mrk_lat_7_stellen', M4, MRK, 'Lat:{:.6}', 'Lat:{:.7}'),
 ('mrk_lat_lon_vertauscht', M4, MRK, '        loc.longitude.degrees_value(),\n        loc.latitude.degrees_value()\n', '        loc.latitude.degrees_value(),\n        loc.longitude.degrees_value()\n'),
 ('mrk_tab_statt_leerzeichen', M4, MRK, '\\tLon:', '  Lon:'),
 ('mrk_ueberschreibt', M4, MRK, '.append(true).create(true)', '.write(true).create(true)'),
 ('mrk_ohne_create', M4, MRK, '.append(true).create(true)', '.append(true)'),
]
out = []
NUR = os.environ.get("NUR", "").split()
for m in MUT:
    name, mod, f, old, new = m[:5]
    if NUR and name not in NUR: continue
    erw = m[5] if len(m) > 5 else "rot"; why = m[6] if len(m) > 6 else ""
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k24/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} {erw}" + (f" {why}" if why else ""))
if not NUR: open(f"{R}/vergleich/mutanten/k24/erwartung.txt", "w").write("# k24-Gegenversuche (N=2000): Sprachdatei/-tabelle, Repository, Gesten/Kinetic, Ballast/Markierungen\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
