#!/usr/bin/env python3
# Erzeugt die k21-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
S = "eingabe/src/"
P = S + "input_parser.rs"; C = S + "input_config.rs"; K = S + "input_keys.rs"; LK = S + "input_lookup.rs"; D = S + "input_defaults.rs"
Q = S + "input_queue.rs"; L = S + "line_splitter.rs"; B = S + "buffered_reader.rs"
MI = "k21_input"; MQ = "k21_queue"; ML = "k21_linie"
# (name, modul, datei, alt, neu, erwartung, begruendung)
MUT = [
 ("ip_bom_bleibt", MI, P, "src.strip_prefix(UTF8_BOM).unwrap_or(src)", "src"),
 ("ip_utf8_ungeprueft", MI, P, "if validate_utf8(src) { Ok(src) } else { Err(UngueltigesUtf8) }", "Ok(src)"),
 ("ip_clear_jede_zeile", MI, P, "line == 1 && buffer == b\"#CLEAR\"", "buffer == b\"#CLEAR\""),
 ("ip_ohne_strip", MI, P, "while n > 0 && raw[n - 1] <= 0x20 {", "while false && n > 0 && raw[n - 1] <= 0x20 {"),
 ("ip_strip_nur_blank", MI, P, "while n > 0 && raw[n - 1] <= 0x20 {", "while n > 0 && raw[n - 1] == b' ' {"),
 ("ip_gleich_ab_null", MI, P, ".filter(|&p| p != 0)", ".filter(|_| true)"),
 ("ip_mode_255", MI, P, "truncate_static(convert(value)?, 1024)", "truncate_static(convert(value)?, 1023)"),
 ("ip_type_255", MI, P, "truncate_static(convert(value)?, 256),\n                b\"data\"", "truncate_static(convert(value)?, 255),\n                b\"data\""),
 ("ip_label_255", MI, P, "current.label = truncate_static(convert(value)?, 256)", "current.label = truncate_static(convert(value)?, 255)"),
 ("ip_event_letztes_blank", MI, P, "match value.iter().position(|&c| c == b' ') {", "match value.iter().rposition(|&c| c == b' ') {"),
 ("ip_misc_ohne_unescape", MI, P, "unescape_backslash(convert(d_misc)?)", "convert(d_misc)?.to_vec()"),
 ("ip_location_hex", MI, P, "parse_unsigned(value, 10).0", "parse_unsigned(value, 0).0"),
 ("ue_n_wird_r", MI, P, "b'n' => {\n                        out.push(b'\\n');", "b'n' => {\n                        out.push(b'\\r');"),
 ("ue_r_wird_n", MI, P, "b'r' => {\n                        out.push(b'\\r');", "b'r' => {\n                        out.push(b'\\n');"),
 ("ue_backslash_bleibt_zwei", MI, P, "b'\\\\' => {\n                        out.push(b'\\\\');\n                        i += 1;", "b'\\\\' => {\n                        out.push(b'\\\\');"),
 ("ue_grenze_2046", MI, P, "if out.len() < 2045 {", "if out.len() < 2046 {"),
 ("ue_ende_backslash_n", MI, P, "if i < old.len() { old[i] } else { 0 }", "if i < old.len() { old[i] } else { b'n' }"),
 ("cm_zuviele_modi_text", MI, P, "b\"Too many modes: \"", "b\"Too many mode: \""),
 ("cm_ort_null_menue", MI, P, "if self.location > 0 {", "if self.location >= 0 {"),
 ("cm_taste_null_gueltig", MI, P, "if key > 0 {", "if key >= 0 {"),
 ("cm_gce_null_ungueltig", MI, P, "if key >= 0 {\n                        config.gc2event", "if key > 0 {\n                        config.gc2event"),
 ("cm_geste_ohne_remove", MI, P, "                        config.gesture2event.remove(&self.data);\n", ""),
 ("cm_geste_leer_ungueltig", MI, P, "let valid = self.data.iter().all(", "let valid = !self.data.is_empty() && self.data.iter().all("),
 ("cm_ne_text", MI, P, "(\"GCE\")\n                        log(logs, &[b\"Invalid GCE data: \"", "(\"GCE\")\n                        log(logs, &[b\"Invalid NE data: \""),
 ("cm_typ_text", MI, P, "b\"Invalid type: \"", "b\"Invalid type \""),
 ("cm_label_typ_meldet", MI, P, "b\"label\" => {}", "b\"label\" => log(logs, &[b\"label\"]),"),
 ("cm_gesten_text", MI, P, "b\"Invalid gesture data: \"", "b\"Invalid gesture: \""),
 ("cm_zeile_text", MI, P, "b\"Invalid line at \"", "b\"Invalid line \""),
 ("cm_modus_nur_erstes", MI, P, "for token in self.mode.split(|&b| b == b' ') {", "for token in self.mode.split(|&b| b == b' ').take(1) {"),
 ("cfg_max_ereignisse", MI, C, "pub const MAX_EVENTS: usize = 2048;", "pub const MAX_EVENTS: usize = 2049;"),
 ("cfg_max_modi", MI, C, "pub const MAX_MODE: usize = 32;", "pub const MAX_MODE: usize = 33;"),
 ("cfg_modusname_25", MI, C, "pub const MAX_MODE_STRING: usize = 24;", "pub const MAX_MODE_STRING: usize = 25;"),
 ("cfg_menue_65", MI, C, "pub const MAX_MENU_ITEMS: usize = 64;", "pub const MAX_MENU_ITEMS: usize = 65;"),
 ("cfg_taste_grenze", MI, C, "if key_code as usize >= MAX_KEY {\n            return 0;", "if key_code as usize > MAX_KEY {\n            return 0;"),
 ("cfg_setzen_grenze", MI, C, "if (key_code as usize) < MAX_KEY {", "if (key_code as usize) <= MAX_KEY {"),
 ("cfg_modus_nicht_neu_nehmen", MI, C, "if mode < 0 { self.append_mode(name) } else { mode }", "self.append_mode(name)"),
 ("cfg_modi_voll_32", MI, C, "if self.modes.len() >= MAX_MODE {\n            return -1;", "if self.modes.len() > MAX_MODE {\n            return -1;"),
 ("cfg_kuerzen_24", MI, C, "src[..src.len().min(cap - 1)].to_vec()", "src[..src.len().min(cap)].to_vec()"),
 ("cfg_geste_hinten", MI, C, ".or_default().insert(0, value);", ".or_default().push(value);", "gleich", "der Parser ruft vor jedem Add ein Remove: je Schluessel steht hoechstens ein Wert in der Liste, die Einfuegeposition ist nicht beobachtbar"),
 ("cfg_ereignis_voll_gibt_index", MI, C, "if self.events.len() >= MAX_EVENTS {\n            return 0;", "if self.events.len() >= MAX_EVENTS {\n            return self.events.len();"),
 ("cfg_menue_find_ab_1", MI, C, "for (i, it) in self.items.iter().enumerate() {\n            if it.event == event {", "for (i, it) in self.items.iter().enumerate().skip(1) {\n            if it.event == event {"),
 ("cfg_dynamisch_dollar", MI, C, "l.windows(2).any(|w| w == b\"$(\")", "l.windows(2).any(|w| w == b\"$$\")"),
 ("cfg_definiert_ab_0", MI, C, "self.event > 0\n", "self.event >= 0\n"),
 ("cfg_taste_modus0_immer", MI, C, "if mode > 0 && self.key2event[mode][k] != 0 {", "if mode >= 0 && self.key2event[mode][k] != 0 {", "gleich", "fuer Modus 0 liefern beide Zweige key2event[0][k]: der Rueckfall auf Modus 0 aendert dort nichts"),
 ("kc_ohne_grossschreibung", MI, K, "data[0].to_ascii_uppercase() as u32", "data[0] as u32"),
 ("kc_name_ohne_gross_klein", MI, K, "if data == name.as_bytes() {", "if data.eq_ignore_ascii_case(name.as_bytes()) {"),
 ("kc_zwei_zeichen_ungueltig", MI, K, "if data.len() == 1 {", "if data.len() <= 2 {"),
 ("lk_ereignis_ohne_gross_klein", MI, LK, "TEXT2EVENT.iter().position(|(n, _)| name == n.as_bytes())", "TEXT2EVENT.iter().position(|(n, _)| name.eq_ignore_ascii_case(n.as_bytes()))"),
 ("lk_gce_eins_weniger", MI, LK, "TEXT2GCE.iter().enumerate().take(GCE_COUNT)", "TEXT2GCE.iter().enumerate().take(GCE_COUNT - 1)"),
 ("lk_ne_letzter_fehlt", MI, LK, "for (i, n) in TEXT2NE.iter().enumerate() {", "for (i, n) in TEXT2NE.iter().enumerate().take(TEXT2NE.len() - 1) {"),
 ("df_gesten_versetzt", MI, D, "data.as_bytes(), *event as u32);", "data.as_bytes(), *event as u32 + 1);"),
 ("df_ereignisse_zuviel", MI, D, "DEFAULT_EVENTS.len() + 1, Event::default()", "DEFAULT_EVENTS.len() + 2, Event::default()"),
 ("df_modus_eins_fehlt", MI, D, "for m in DEFAULT_MODES.iter() {", "for m in DEFAULT_MODES.iter().skip(1) {"),
 ("df_menue_ort_versetzt", MI, D, "*location as u32, *event as u32);", "*location as u32 + 1, *event as u32);"),
 ("df_gce_vertauscht", MI, D, "config.gc2event[*key as usize] = *event as i16;", "config.gc2event[*key as usize] = (*event as i16).wrapping_add(1);"),
 ("df_taste_ohne_maske", MI, D, "key & DEFAULT_KEY_MASK", "*key", "gleich", "alle Tastencodes der Standardtabelle liegen unter 0x10000: die Maske schneidet nichts ab"),
 ("q_clear_nmea_null", MQ, Q, "self.nmea_queue = [-1; MAX_NMEA_QUEUE];\n    }\n\n    /// InputEvents::processNmea", "self.nmea_queue = [0; MAX_NMEA_QUEUE];\n    }\n\n    /// InputEvents::processNmea"),
 ("q_nmea_ohne_break", MQ, Q, "*q = ne_id as i32;\n                break;", "*q = ne_id as i32;"),
 ("q_gce_ohne_break", MQ, Q, "*q = gce_id as i32;\n                break;", "*q = gce_id as i32;"),
 ("q_gce_null_uebersprungen", MQ, Q, "if id != -1 {\n                gce_real(id as u32);", "if id > 0 {\n                gce_real(id as u32);"),
 ("q_nmea_nicht_geleert", MQ, Q, "                self.nmea_queue[i] = -1;\n", ""),
 ("q_gce_nicht_geleert", MQ, Q, "        self.gce_queue = [-1; MAX_GCE_QUEUE];\n        for &id in copy.iter() {", "        for &id in copy.iter() {"),
 ("q_nmea_grenze_9", MQ, Q, "for i in 0..MAX_NMEA_QUEUE {", "for i in 0..MAX_NMEA_QUEUE - 1 {"),
 ("ls_kein_clear_bei_ueberlauf", ML, L, "                self.buffer.clear();\n                if pos < s.len() {", "                if pos < s.len() {"),
 ("ls_cr_wird_lf", ML, L, "b.data[newline - 1] == b'\\r'", "b.data[newline - 1] == b'\\n'"),
 ("ls_strip_nur_steuerzeichen", ML, L, "while end > start && d[end - 1] <= 0x20 {", "while end > start && d[end - 1] < 0x20 {"),
 ("ls_sanitise_bis_blank", ML, L, "if *c < 0x20 {", "if *c <= 0x20 {", "gleich", "ersetzt zusaetzlich ' ' durch ' ': das Byte bleibt gleich"),
 ("ls_kein_shift", ML, L, "} else if self.tail == SIZE {\n            self.shift();", "} else if false {\n            self.shift();"),
 ("ls_abbruch_ignoriert", ML, L, "if !line_received(&d[start..start + strlen]) {\n                    return false;", "if !line_received(&d[start..start + strlen]) && false {\n                    return false;"),
 ("br_max_256k", MI, B, "const MAX_SIZE: usize = 512 * 1024;", "const MAX_SIZE: usize = 256 * 1024;"),
 ("br_wachstum_mal3", MI, B, "let n = self.data.len() * 2;", "let n = self.data.len() * 3;"),
 ("br_letzte_zeile_verworfen", MI, B, "if !self.eof || self.head == self.tail {", "if true {"),
 ("br_zeilennummer", MI, B, "self.line_number += 1;\n                return Some(cstr(&self.data[start..]));", "return Some(cstr(&self.data[start..]));", "gleich", "line_number wird vom Parser nicht gelesen (er zaehlt selbst); reiner Zaehler des Readers"),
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
    open(f"{R}/vergleich/mutanten/k21/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} {erw}" + (f" {why}" if why else ""))
open(f"{R}/vergleich/mutanten/k21/erwartung.txt", "w").write("# k21-Gegenversuche (N=2000): Eingabe (Parser, Config, Keys, Lookup, Defaults, Queue) und LineSplitter\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
