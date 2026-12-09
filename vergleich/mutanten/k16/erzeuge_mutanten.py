#!/usr/bin/env python3
# Erzeugt die k16-Patches (Task schreiben/verwalten): Fehler eintragen, Unterschied als <name>.patch (a/ b/ Pfade fuer git apply), erwartung.txt schreiben.
# Aufruf vom Wurzelordner: python3 vergleich/mutanten/k16/erzeuge_mutanten.py   (arbeitet auf Texten, braucht kein git-Verzeichnis der Dateien)
import difflib, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
D = "taskdateien/src/"
S, TS, VS, TT, DT = D + "tsk_schreiber.rs", D + "type_strings.rs", D + "validation_strings.rs", D + "task_store.rs", D + "default_task.rs"
# (name, modul, datei, alt, neu, erwartung, begruendung)
M = [
 # --- Serialiser: Punktnamen, Waypoint, Zonen
 ("ser_start_name", "k16_save", S, '                b"Start"\n', '                b"Begin"\n', "rot", ""),
 ("ser_optionalstart_name", "k16_save", S, 'b"OptionalStart"', 'b"Optionalstart"', "rot", ""),
 ("ser_turn_name", "k16_save", S, 'TaskPointType::AST => b"Turn",', 'TaskPointType::AST => b"Turm",', "rot", ""),
 ("ser_area_name", "k16_save", S, 'TaskPointType::AAT => b"Area",', 'TaskPointType::AAT => b"Arca",', "rot", ""),
 ("ser_finish_name", "k16_save", S, 'TaskPointType::FINISH => b"Finish",', 'TaskPointType::FINISH => b"Finis",', "rot", ""),
 ("ser_lon_lat_vertauscht", "k16_save", S, 'node.set_attribute_angle(b"longitude", data.longitude);', 'node.set_attribute_angle(b"longitude", data.latitude);', "rot", ""),
 ("ser_hoehe_bedingung", "k16_save", S, "if data.has_elevation {", "if !data.has_elevation {", "rot", ""),
 ("ser_wp_id_plus1", "k16_save", S, 'node.set_attribute_u32(b"id", data.id);', 'node.set_attribute_u32(b"id", data.id.wrapping_add(1));', "rot", ""),
 ("ser_wp_kommentar_name", "k16_save", S, 'node.set_attribute(b"comment", &data.comment);', 'node.set_attribute(b"comment", &data.name);', "rot", ""),
 ("ser_sektor_radial_ende", "k16_save", S, 'node.set_attribute_angle(b"start_radial", data.get_start_radial());', 'node.set_attribute_angle(b"start_radial", data.get_end_radial());', "rot", ""),
 ("ser_symmetrisch_name", "k16_save", S, 'b"SymmetricQuadrant"', 'b"Quadrant"', "rot", ""),
 ("ser_linie_laenge_doppelt", "k16_save", S, 'node.set_attribute_f64(b"length", z.get_length());', 'node.set_attribute_f64(b"length", z.get_length() * 2.0);', "rot", ""),
 ("ser_keyhole_innenradius", "k16_save", S, 'node.set_attribute_f64(b"inner_radius", z.get_inner_radius());\n        }\n        Shape::DAEC_KEYHOLE', 'node.set_attribute_f64(b"inner_radius", z.get_radius());\n        }\n        Shape::DAEC_KEYHOLE', "rot", ""),
 ("ser_matcylinder_name", "k16_save", S, 'b"MatCylinder"', 'b"Cylinder"', "rot", ""),
 ("ser_daec_keyhole_name", "k16_save", S, 'Shape::DAEC_KEYHOLE => node.set_attribute(b"type", b"Keyhole"),', 'Shape::DAEC_KEYHOLE => node.set_attribute(b"type", b"CustomKeyhole"),', "rot", ""),
 ("ser_bga_start_name", "k16_save", S, 'b"BGAStartSector"', 'b"BGAStart"', "rot", ""),
 ("ser_ring_ohne_innenradius", "k16_save", S, '            node.set_attribute_f64(b"inner_radius", z.get_inner_radius());\n        }\n        Shape::SYMMETRIC_QUADRANT', '        }\n        Shape::SYMMETRIC_QUADRANT', "rot", ""),
 ("ser_score_exit_nur_wenn_ast", "k16_save", S, "data.get_type() == TaskPointType::AST && data.get_score_exit()", "data.get_score_exit()", "gleich", "Das Laden setzt score_exit nur an Wendepunkten (Deserialiser), ein Startpunkt mit score_exit ist ueber .tsk nicht erreichbar; Unit-Test score_exit_nur_bei_wendepunkt setzt es direkt und wird rot."),
 ("ser_hoehenbezug_msl", "k16_save", S, 'Some(b"MSL")', 'Some(b"msl")', "rot", ""),
 ("ser_hoehenbezug_std", "k16_save", S, "AltitudeReference::STD => None,", 'AltitudeReference::STD => Some(b"STD"),', "gleich", "STD wird von der Deserialisierung nie erzeugt (Original: Attribut-Wert nullptr, undefiniert); Unit-Test hoehenbezug_std_entfaellt wird rot."),
 ("ser_typ_faigoal", "k16_save", S, 'b"FAIGoal"', 'b"FAIgoal"', "rot", ""),
 ("ser_typ_racing", "k16_save", S, "TaskFactoryType::RACING => b\"RT\",", "TaskFactoryType::RACING => b\"Racing\",", "rot", ""),
 ("ser_aat_min_zeit_plus1", "k16_save", S, "data.aat_min_time as u32);", "data.aat_min_time as u32 + 1);", "rot", ""),
 ("ser_arm_score_exit_vertauscht", "k16_save", S, 'node.set_attribute_bool(b"start_requires_arm", sc.require_arm);', 'node.set_attribute_bool(b"start_requires_arm", sc.score_exit);', "rot", ""),
 ("ser_start_close_open", "k16_save", S, 'node.set_attribute_rough_time(b"start_close_time", sc.open_time_span.end);', 'node.set_attribute_rough_time(b"start_close_time", sc.open_time_span.start);', "rot", ""),
 ("ser_fai_finish_negiert", "k16_save", S, 'node.set_attribute_bool(b"fai_finish", fc.fai_finish);', 'node.set_attribute_bool(b"fai_finish", !fc.fai_finish);', "rot", ""),
 ("ser_pev_wait_window", "k16_save", S, 'node.set_attribute_duration_unsigned(b"pev_start_wait_time", sc.pev_start_wait_time as u32);', 'node.set_attribute_duration_unsigned(b"pev_start_wait_time", sc.pev_start_window as u32);', "rot", ""),
 ("ser_optionale_starts_als_start", "k16_save", S, "serialise_point(node, tp, true);", "serialise_point(node, tp, false);", "rot", ""),
 ("ser_optionale_starts_fehlen", "k16_save", S, "for tp in task.get_optional_start_points() {", "for tp in task.get_optional_start_points().iter().take(0) {", "rot", ""),
 ("ser_ohne_einrueckung", "k16_save", S, "root.serialise(&mut out, true);", "root.serialise(&mut out, false);", "rot", ""),
 # --- Standardaufgabe
 ("def_ohne_standardtyp", "k16_save", DT, "    task.set_factory(task_behaviour.task_type_default);\n", "", "gleich", "Der Konstruktor von OrderedTask setzt den Aufgabentyp schon aus task_type_default, set_factory wiederholt es nur; der Mutant ist am Ausgang aequivalent (Dump zeigt Typ und Punkte, beide gleich)."),
 # --- TypeStrings / ValidationErrorStrings
 ("txt_faktorname_racing", "k16_text", TS, '    "Racing",\n', '    "racing",\n', "rot", ""),
 ("txt_punktbeschreibung_doppelleerzeichen", "k16_text", TS, '"A keyhole.  Scored from center."', '"A keyhole. Scored from center."', "rot", ""),
 ("txt_punktname_finish_line", "k16_text", TS, '"Finish line"', '"Finish Line"', "rot", ""),
 ("txt_faktorbeschreibung_mat", "k16_text", TS, '"Modified area task.  Task with start', '"Modified area task. Task with start', "rot", ""),
 ("val_text_turnpoints", "k16_text", VS, '"Too many turnpoints"', '"Too many turn points"', "rot", ""),
 ("val_letzter_fehler_fehlt", "k16_text", VS, "take(TaskValidationErrorType::COUNT as usize)", "take(TaskValidationErrorType::COUNT as usize - 1)", "rot", ""),
 ("val_zeilenende", "k16_text", VS, "err.push('\\n');", "err.push(' ');", "rot", ""),
 ("val_puffergrenze", "k16_text", VS, "err.len() + current.len() + 1 < limit", "err.len() + current.len() + 1 <= limit", "gleich", "Alle zwoelf Meldungen zusammen sind rund 220 Byte lang, der 4096-Byte-Puffer des Originals wird nie erreicht; die Grenze ist am Ausgang nicht beobachtbar (Unit-Test puffergrenze_laesst_zu_lange_meldung_weg mit kleiner Grenze wird rot)."),
 # --- TaskStore
 ("store_endung_gross_klein", "k16_store", TT, "name[name.len() - ext.len()..].eq_ignore_ascii_case(ext)", "name[name.len() - ext.len()..] == *ext", "rot", ""),
 ("store_punktdateien", "k16_store", TT, "if name.first() == Some(&b'.') {", "if name.first() == Some(&b'~') {", "rot", ""),
 ("store_ohne_unterordner", "k16_store", TT, "visit_data_files(&path, ext, out);", "let _ = &path;", "rot", ""),
 ("store_namenslaenge", "k16_store", TT, "const NAME_MAX: usize = 256;", "const NAME_MAX: usize = 257;", "rot", ""),
 ("store_trenner", "k16_store", TT, 'name.append(b": ");', 'name.append(b":");', "rot", ""),
 ("store_mehrere_ab_zwei", "k16_store", TT, "} else if count > 1 {", "} else if count > 2 {", "rot", ""),
 ("store_nummer_null_basiert", "k16_store", TT, 'format!(": Task #{}", i + 1)', 'format!(": Task #{}", i)', "rot", ""),
 ("store_sortierung_umgekehrt", "k16_store", TT, "a.task_name.cmp(&b.task_name)", "b.task_name.cmp(&a.task_name)", "rot", ""),
 ("store_ohne_igc", "k16_store", TT, "            exts.push(b\".igc\");\n", "", "rot", ""),
 ("store_ohne_cup", "k16_store", TT, "            exts.push(b\".cup\");\n", "", "rot", ""),
 ("store_benannt_bedingung", "k16_store", TT, "if !saved.is_empty() {", "if saved.is_empty() {", "rot", ""),
 ("store_aufgabenindex", "k16_store", TT, "get_task(&self.filename, &b, task_behaviour, waypoints, self.task_index)", "get_task(&self.filename, &b, task_behaviour, waypoints, 0)", "rot", ""),
 ("store_ohne_update_geometry", "k16_store", TT, "Some(t) => t.update_geometry(),", "Some(_) => {}", "rot", ""),
 ("store_leerer_name_pfad", "k16_store", TT, "if name.0.is_empty() { file.path.clone() }", "if name.0.len() > 100000 { file.path.clone() }", "gleich", "base_name ist nie leer (der Dateiname traegt mindestens die Endung), also ist die Ausweichung auf den Pfad im Original wie hier tot; Unit-Test leerer_dateiname_nimmt_den_pfad wird rot."),
 ("store_valid_merker", "k16_store", TT, "None => self.valid = false,", "None => {}", "gleich", "Der Merker spart nur das erneute Lesen einer schon als unbrauchbar erkannten Datei; das zweite Lesen liefert dasselbe Ergebnis, am Ausgang unsichtbar (Unit-Test nicht_lesbare_datei_wird_als_unbrauchbar_gemerkt wird rot)."),
]
bad = 0; erw = ["# k16-Gegenversuche (N=2000): Task schreiben/verwalten (Serialiser, SaveFile, DefaultTask, TaskStore, TypeStrings, ValidationErrorStrings)"]
for name, mod, f, alt, neu, e, why in M:
    s = open(os.path.join(R, f), encoding="utf-8").read()
    if s.count(alt) != 1:
        print("FEHLER", name, "Treffer:", s.count(alt)); bad += 1; continue
    d = "".join(difflib.unified_diff(s.splitlines(True), s.replace(alt, neu).splitlines(True), "a/" + f, "b/" + f, n=3))
    pf = os.path.join(R, "vergleich/mutanten/k16", name + ".patch"); open(pf, "w", encoding="utf-8").write("diff --git a/%s b/%s\n%s" % (f, f, d))
    erw.append(f"{name} {mod} {e}" + (f" {why}" if why else ""))
if bad: sys.exit(1)
open(os.path.join(R, "vergleich/mutanten/k16/erwartung.txt"), "w", encoding="utf-8").write("\n".join(erw) + "\n")
print(len(M), "Patches")
