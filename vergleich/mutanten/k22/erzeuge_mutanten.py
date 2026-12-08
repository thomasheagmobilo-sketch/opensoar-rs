#!/usr/bin/env python3
# Erzeugt die k22-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt.
# Gleichbleibende Mutanten (siehe GLEICH) stehen mit Begruendung in erwartung.txt.
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
EB = "basis_core/src/escape_backslash.rs"; SL = "basis_core/src/system_load.rs"
FI = "dateileser/src/file_io.rs"; FC = "dateileser/src/file_cache.rs"; FT = "dateileser/src/file_transaction.rs"; FM = "dateileser/src/file_mapping.rs"
BP = "device_drivers/src/buffered_port.rs"; TE = "device_drivers/src/tty_enumerator.rs"; CP = "device_drivers/src/configured_port.rs"
MT = "k22_text"; MF = "k22_file"; MB = "k22_bport"; MY = "k22_tty"; MC = "k22_cport"
MUT = [
 # EscapeBackslash / SystemLoad
 ("k22_eb_grenze_2046", MT, EB, "const LIMIT: usize = 2045;", "const LIMIT: usize = 2046;"),
 ("k22_eb_kein_cr", MT, EB, "buf.push(b'\\r');", "buf.push(b'\\n');"),
 ("k22_eb_doppelter_backslash_bleibt", MT, EB, "                        buf.push(b'\\\\');\n                        i += 1;", "                        buf.push(b'\\\\');\n                        buf.push(b'\\\\');\n                        i += 1;"),
 ("k22_eb_nul_nicht_abschneiden", MT, EB, "if let Some(p) = buf.iter().position(|&c| c == 0) {\n        buf.truncate(p);\n    }", ""),
 ("k22_eb_unbekannte_folge_schluckt", MT, EB, "_ => buf.push(old[i]),", "_ => {}"),
 ("k22_sl_nice_nicht_gezaehlt", MT, SL, "user.wrapping_add(nice).wrapping_add(system)", "user.wrapping_add(system)"),
 ("k22_sl_historie_vier", MT, SL, "const HISTORY_LENGTH: usize = 5;", "const HISTORY_LENGTH: usize = 4;"),
 ("k22_sl_prozent_ohne_100", MT, SL, "diff_busy.wrapping_mul(100) / total", "diff_busy.wrapping_mul(10) / total"),
 ("k22_sl_total_null_erlaubt", MT, SL, "if total <= 0 {", "if total < 0 {"),
 ("k22_sl_invalid_255_durchlassen", MT, SL, "if r == INVALID { None } else { Some(r) }", "Some(r)"),
 ("k22_sl_idle_null_erster_lauf", MT, SL, "if last.idle == 0 {", "if last.idle < 0 {"),
 ("k22_sl_praefix_cpu_nicht_geprueft", MT, SL, "if !s.starts_with(b\"cpu\") {", "if s.len() < 3 {"),
 ("k22_sl_lesepuffer_ohne_minus_eins", MT, SL, "let mut buf = vec![0u8; size - 1];", "let mut buf = vec![0u8; size];"),
 ("k22_sl_vorzeichen_plus_nicht", MT, SL, "if q < s.len() && (s[q] == b'+' || s[q] == b'-') {", "if q < s.len() && s[q] == b'-' {"),
 ("k22_sl_zahl_ueberlauf_nicht_klemmen", MT, SL, "Some(v.clamp(i64::MIN as i128, i64::MAX as i128) as i64)", "Some(v as i64)"),
 # FileOutputStream / FileTransaction / FileCache / FileMapping
 ("k22_fo_tmp_endung", MF, FI, "tmp.extend_from_slice(b\".tmp\");", "tmp.extend_from_slice(b\".temp\");"),
 ("k22_fo_ruckfall_ohne_tmp_pfad", MF, FI, "Ok(f) => Ok(FileOutputStream { file: Some(f), path: path.to_vec(), tmp_path: Some(tmp) }),", "Ok(f) => Ok(FileOutputStream { file: Some(f), path: path.to_vec(), tmp_path: None }),"),
 ("k22_fo_fehlertext_create", MF, FI, "msg: format!(\"Failed to create {}\", lossy(path))", "msg: format!(\"Failed to open {}\", lossy(path))"),
 ("k22_fo_fehlertext_write", MF, FI, "Err(e) => Err(FileError::Errno { code: errno_of(&e).max(1), msg: format!(\"Failed to write to {}\", lossy(&self.path)) }),", "Err(e) => Err(FileError::Errno { code: errno_of(&e).max(1), msg: format!(\"Failed to write {}\", lossy(&self.path)) }),"),
 ("k22_fo_kurz_code_nicht_enospc", MF, FI, "Ok(_) => Err(FileError::Errno { code: 28,", "Ok(_) => Err(FileError::Errno { code: 5,"),
 ("k22_fo_kurz_ist_ok", MF, FI, "Ok(n) if n >= src.len() => Ok(()),", "Ok(_) => Ok(()),"),
 ("k22_fo_commit_tmp_nicht_loeschen", MF, FI, "            delete(&tmp);\n            return Err(FileError::Errno { code, msg: \"Failed to rename file\"", "            return Err(FileError::Errno { code, msg: \"Failed to rename file\""),
 ("k22_fo_commit_fehlertext", MF, FI, "msg: \"Failed to rename file\".to_string()", "msg: \"Failed to rename\".to_string()"),
 ("k22_fo_cancel_loescht_ziel", MF, FI, "            Some(tmp) => {\n                delete(tmp);\n            }", "            Some(tmp) => {\n                delete(tmp);\n                delete(&self.path);\n            }"),
 ("k22_fo_tmp_vorher_nicht_loeschen", MF, FI, "tmp.extend_from_slice(b\".tmp\");\n        delete(&tmp);", "tmp.extend_from_slice(b\".tmp\");"),
 ("k22_fo_modus_0600", MF, FI, ".create_new(true).mode(0o666)", ".create_new(true).mode(0o600)"),
 ("k22_fo_ruckfall_nicht_kuerzen", MF, FI, ".create(true).truncate(true).mode(0o666)", ".create(true).truncate(false).mode(0o666)"),
 ("k22_ft_tmp_endung", MF, FT, "v.extend_from_slice(b\".tmp\");", "v.extend_from_slice(b\".temp\");"),
 ("k22_ft_vorab_loeschen_fehlt", MF, FT, "        delete(&t);\n        FileTransaction", "        FileTransaction"),
 ("k22_ft_commit_fehlertext", MF, FT, "msg: \"Failed to commit %s\".to_string()", "msg: \"Failed to commit\".to_string()"),
 ("k22_ft_abandon_behaelt_tmp", MF, FT, "    pub fn abandon(&mut self) {\n        self.temporary_path = None;", "    pub fn abandon(&mut self) {"),
 ("k22_ft_set_path_wirkungslos", MF, FT, "        self.final_path = path.to_vec();\n    }\n\n    pub fn temporary_path", "    }\n\n    pub fn temporary_path"),
 ("k22_ft_drop_loescht_nicht", MF, FT, "        if let Some(t) = &self.temporary_path {\n            delete(t);\n        }", ""),
 ("k22_fc_magic", MF, FC, "const FILE_CACHE_MAGIC: u32 = 0xab352f8b;", "const FILE_CACHE_MAGIC: u32 = 0xab352f8a;"),
 ("k22_fc_mtime_sekunden", MF, FC, "m.mtime().wrapping_mul(1_000_000)", "m.mtime().wrapping_mul(1_000)"),
 ("k22_fc_zukunft_nicht_beachten", MF, FC, "&& !original_info.is_future()", ""),
 ("k22_fc_original_neuer_strikt", MF, FC, "if original_info.mtime > cached_info.mtime", "if original_info.mtime >= cached_info.mtime"),
 ("k22_fc_info_vergleich_nur_groesse", MF, FC, "&& FileInfo::from_bytes(&info) == original_info", "&& FileInfo::from_bytes(&info).size == original_info.size"),
 ("k22_fc_magic_nicht_pruefen", MF, FC, "&& u32::from_le_bytes(magic) == FILE_CACHE_MAGIC\n", "\n"),
 ("k22_fc_ungueltig_nicht_loeschen", MF, FC, "        }\n        delete(&path);\n        None\n", "        }\n        None\n"),
 ("k22_fc_save_ordner_nicht_anlegen", MF, FC, "        directory_create(&self.cache_path);\n", ""),
 ("k22_fc_save_fehlertext", MF, FC, "\"Cannot access cached file\"", "\"Cannot access file\""),
 ("k22_fc_pfad_ohne_schraegstrich", MF, FC, "v.push(b'/');\n        v.extend_from_slice(name);", "v.extend_from_slice(name);"),
 ("k22_fc_save_alte_datei_bleibt", MF, FC, "        let path = self.make_cache_path(name);\n        delete(&path);\n        let mut os", "        let path = self.make_cache_path(name);\n        let mut os"),
 ("k22_fm_grenze_1gib_plus", MF, FM, "if m.size() > 1024 * 1024 * 1024 {", "if m.size() > 1024 * 1024 * 1024 + 1 {"),
 ("k22_fm_leer_erlaubt", MF, FM, "if m.size() == 0 {", "if m.size() == 1 << 62 {"),
 ("k22_fm_verzeichnis_erlaubt", MF, FM, "if !m.is_file() {", "if false {"),
 ("k22_fm_fehlertext_leer", MF, FM, "\"File empty: {}\"", "\"Empty file: {}\""),
 ("k22_fm_lesen_ueber_ende", MF, FM, "let end = (offset + len).min(self.size);", "let end = offset + len;"),
 # BufferedPort
 ("k22_bp_puffer_8192", MB, BP, "pub const BUFFER_SIZE: usize = 16384;", "pub const BUFFER_SIZE: usize = 8192;"),
 ("k22_bp_start_leert_nicht", MB, BP, "            self.running = true;\n            self.buffer.clear();", "            self.running = true;"),
 ("k22_bp_flush_wirkungslos", MB, BP, "    pub fn flush(&mut self) {\n        self.buffer.clear();", "    pub fn flush(&mut self) {"),
 ("k22_bp_timeout_text", MB, BP, "return Err(timeout(\"Timeout\"));", "return Err(timeout(\"Time out\"));"),
 ("k22_bp_laufend_nicht_abbrechen", MB, BP, "            if self.running {\n                return Err(PortError::Cancelled);\n            }\n", ""),
 ("k22_bp_read_nicht_verbrauchen", MB, BP, "        dest[..n].copy_from_slice(&r[..n]);\n        self.buffer.consume(n);", "        dest[..n].copy_from_slice(&r[..n]);"),
 ("k22_bp_fifo_shift_ohne_tail", MB, BP, "self.tail -= self.head;", "self.tail = self.tail;"),
 ("k22_bp_write_space_leert_nicht", MB, BP, "        if self.is_empty() {\n            self.clear();\n        } else if", "        if false {\n            self.clear();\n        } else if"),
 # TTYEnumerator
 ("k22_ty_pfadgrenze_65", MY, TE, "if path.len() >= PATH_SIZE {", "if path.len() > PATH_SIZE {"),
 ("k22_ty_pty_p_bis_z", MY, TE, "(b'p'..=b'z').contains(&at(0))", "(b'p'..=b'y').contains(&at(0))"),
 ("k22_ty_pty_a_bis_e", MY, TE, "(b'a'..=b'e').contains(&at(0))", "(b'a'..=b'd').contains(&at(0))"),
 ("k22_ty_pty_hex_ziffer", MY, TE, "c.is_ascii_digit() || (b'a'..=b'f').contains(&c)", "(b'a'..=b'f').contains(&c)"),
 ("k22_ty_pty_hex_bis_f", MY, TE, "(b'a'..=b'f').contains(&c)", "(b'a'..=b'g').contains(&c)"),
 ("k22_ty_pty_ende_nicht_pruefen", MY, TE, "&& is_lower_hex(at(1)) && at(2) == 0 {", "&& is_lower_hex(at(1)) {"),
 ("k22_ty_ziffer_nach_tty", MY, TE, "if at(0).is_ascii_digit() {\n            return false;\n        }", ""),
 ("k22_ty_tty_allein_zulassen", MY, TE, "        if at(0) == 0 {\n            // \"/dev/tty\" selbst\n            return false;\n        }\n", ""),
 ("k22_ty_rfcomm_praefix", MY, TE, "name.starts_with(b\"rfcomm\")", "name.starts_with(b\"rfcom\")"),
 ("k22_ty_zeichengeraet_nicht_pruefen", MY, TE, "if self.fs.is_char_dev(&path) && self.fs.access_rw(&path) {", "if self.fs.access_rw(&path) {"),
 ("k22_ty_zugriff_nicht_pruefen", MY, TE, "if self.fs.is_char_dev(&path) && self.fs.access_rw(&path) {", "if self.fs.is_char_dev(&path) {"),
 ("k22_ty_geraetepfad_praefix", MY, TE, "let mut path = b\"/dev/\".to_vec();", "let mut path = b\"/dev\".to_vec();"),
 ("k22_ty_opendir_fehler_ignorieren", MY, TE, "let failed = list.is_none();", "let failed = false;"),
 # ConfiguredPort
 ("k22_cp_disabled_text", MC, CP, "err(\"Port is disabled\")", "err(\"Port disabled\")"),
 ("k22_cp_serial_ohne_pfad_erlaubt", MC, CP, "            if cfg.path.is_empty() {\n                return err(\"No port path configured\");\n            }\n            path = Some(&cfg.path);", "            path = Some(&cfg.path);"),
 ("k22_cp_ble_hm10_zulassen", MC, CP, "Some(BleHm10) | Some(BleSensor) | Some(Rfcomm) | Some(RfcommServer) => return err(\"Bluetooth not available\"),", "Some(BleSensor) | Some(Rfcomm) | Some(RfcommServer) => return err(\"Bluetooth not available\"),\n        Some(BleHm10) => {}"),
 ("k22_cp_rfcomm_server_text", MC, CP, "Some(RfcommServer) => return err(\"Bluetooth not available\")", "Some(RfcommServer) => return err(\"Bluetooth unavailable\")"),
 ("k22_cp_ioio_text", MC, CP, "err(\"IOIO driver not available\")", "err(\"IOIO not available\")"),
 ("k22_cp_auto_text", MC, CP, "err(\"No GPS detected\")", "err(\"No GPS\")"),
 ("k22_cp_tcpclient_ohne_ip_erlaubt", MC, CP, "            if cfg.ip_address.is_empty() {\n                return err(\"No IP address configured\");\n            }\n", ""),
 ("k22_cp_tcpclient_port_vertauscht", MC, CP, "return be.tcp_client(&cfg.ip_address, cfg.tcp_port).map(Some);", "return be.tcp_client(&cfg.ip_address, cfg.baud_rate).map(Some);"),
 ("k22_cp_udp_tcp_vertauscht", MC, CP, "Some(UdpListener) => return be.udp(cfg.tcp_port).map(Some),", "Some(UdpListener) => return be.tcp(cfg.tcp_port).map(Some),"),
 ("k22_cp_pty_ohne_pfad_erlaubt", MC, CP, "            if cfg.path.is_empty() {\n                return err(\"No pty path configured\");\n            }\n", ""),
 ("k22_cp_pty_enoent_nicht_ignorieren", MC, CP, "                && !e.enoent\n", "                && true\n"),
 ("k22_cp_pty_delete_text", MC, CP, "\"Failed to delete pty: {}\"", "\"Failed to delete: {}\""),
 ("k22_cp_pty_symlink_text", MC, CP, "\"Failed to symlink pty: {}\"", "\"Failed to symlink: {}\""),
 ("k22_cp_pty_symlink_ziel_vertauscht", MC, CP, "be.symlink(&slave, &cfg.path)", "be.symlink(&cfg.path, &slave)"),
 ("k22_cp_usb_serial_text", MC, CP, "err(\"Android USB serial not available\")", "err(\"USB serial not available\")"),
 ("k22_cp_k6bt_ohne_bluetooth", MC, CP, "if cfg.k6bt && cfg.maybe_bluetooth() {", "if cfg.k6bt {"),
 ("k22_cp_k6bt_ignoriert", MC, CP, "if cfg.k6bt && cfg.maybe_bluetooth() {", "if false {"),
 ("k22_cp_rfcomm_pfad_ohne_schraegstrich", MC, CP, "self.path.contains(\"/rfcomm\")", "self.path.contains(\"rfcomm\")"),
 ("k22_cp_rfcomm_typ_nicht_bluetooth", MC, CP, "self.port_type == Some(PortType::Rfcomm) || (", "false || ("),
 ("k22_cp_k6bt_baud_vertauscht", MC, CP, "format!(\"K6BT({},{})\", cfg.baud_rate, p)", "format!(\"K6BT({},{})\", cfg.tcp_port, p)"),
 ("k22_cp_ungueltiger_typ_ist_serial", MC, CP, "    let Some(path) = path else { return err(\"No port path configured\") };", "    let path = path.unwrap_or(\"x\");"),
 ("k22_cp_tty_baud_vertauscht", MC, CP, "be.tty_open(path, cfg.baud_rate).map(Some)", "be.tty_open(path, cfg.tcp_port).map(Some)"),
 ("k22_cp_typ_reihenfolge", MC, CP, "Pty, BleSensor, BleHm10, GliderLink, UsbSerial];", "Pty, BleHm10, BleSensor, GliderLink, UsbSerial];"),
]
GLEICH = {
    "k22_bp_write_space_leert_nicht": "einziger Aufrufer data_received ruft vorher shift(); bei leerem Puffer setzt shift() tail auf 0 (wie clear), das Leeren in write_space ist dort nie wirksam (aequivalent)",
    "k22_cp_rfcomm_typ_nicht_bluetooth": "Typ Rfcomm endet in open_port_internal mit 'Bluetooth not available', bevor maybe_bluetooth gefragt wird (unerreichbarer Zweig)",
    "k22_cp_typ_reihenfolge": "BleSensor/BleHm10 tauschen nur die Reihenfolge der Typtabelle; beide Typen liefern denselben Fehler 'Bluetooth not available'",
    "k22_ty_zugriff_nicht_pruefen": "access(R_OK|W_OK) auf eine Zeichendatei ist im Test nicht kontrollierbar (Rechte der Pseudo-Geraete); nur der Unit-Test mit Dummy-Dateisystem faengt es",
    "k22_fm_lesen_ueber_ende": "read_at kuerzt ueber die gelesene Byteanzahl ohnehin auf das Dateiende (aequivalenter Mutant)",
}
BAD = [(n, open(f"{R}/{f}").read().count(o)) for n, m, f, o, _ in MUT if open(f"{R}/{f}").read().count(o) != 1]
if BAD:
    raise SystemExit(f"Ersetzung nicht eindeutig: {BAD}")
out = []
for name, mod, f, old, new in MUT:
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k22/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} gleich {GLEICH[name]}" if name in GLEICH else f"{name} {mod} rot")
open(f"{R}/vergleich/mutanten/k22/erwartung.txt", "w").write("# k22-Gegenversuche (N=2000): EscapeBackslash/SystemLoad, File*, BufferedPort, TTYEnumerator, ConfiguredPort\n" + "\n".join(out) + "\n")
print(len(out), "Mutanten")
