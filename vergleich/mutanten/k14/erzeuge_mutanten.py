#!/usr/bin/env python3
# Erzeugt die k14-Patches: Fehler eintragen, git diff -> <name>.patch, zuruecknehmen, git apply --check, erwartung.txt schreiben.
# Aufruf vom Wurzelordner: python3 vergleich/mutanten/k14/erzeuge_mutanten.py
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
D = "device_drivers/src/"
E, EL, ED = D + "lx_eos_declare.rs", D, D + "lx_eos_download.rs"
MD = D + "multiple_devices.rs"
ND, NL, NR, DP, CG, VV = D + "nano_declare.rs", D + "nano_logger.rs", D + "nmea_reader.rs", D + "dump_port.rs", D + "cai_gps_nav.rs", D + "vega_volatile.rs"
# (name, modul, datei, alt, neu, erwartung, begruendung)
M = [
 # --- Eos Deklaration
 ("eos_ack_nak_vertauscht", "k14_eos", E, "const ACK: u8 = 0x06;", "const ACK: u8 = 0x15;", "rot", ""),
 ("eos_decl_crc_start", "k14_eos", E, "update_crc8(&d[2..351], 0xFF)", "update_crc8(&d[2..351], 0xFE)", "rot", ""),
 ("eos_decl_crc_bereich", "k14_eos", E, "update_crc8(&d[2..351], 0xFF)", "update_crc8(&d[1..351], 0xFF)", "rot", ""),
 ("eos_obs_crc_start", "k14_eos", E, "update_crc8(&d[..30], 0x44)", "update_crc8(&d[..30], 0x45)", "rot", ""),
 ("eos_klasse_crc_bereich", "k14_eos", E, "update_crc8(&d[2..11], 0xFF)", "update_crc8(&d[2..10], 0xFF)", "rot", ""),
 ("eos_decl_anzahl_wp", "k14_eos", E, "d[134] = (n - 2) as u8;", "d[134] = (n - 1) as u8;", "rot", ""),
 ("eos_decl_breite_laenge_vertauscht", "k14_eos", E, "convert_coord(loc.latitude.degrees_value()),\n            convert_coord(loc.longitude.degrees_value()),", "convert_coord(loc.longitude.degrees_value()),\n            convert_coord(loc.latitude.degrees_value()),", "rot", ""),
 ("eos_decl_pilot_copilot_feld", "k14_eos", E, "copy_string_space_padded(&declaration.pilot_name, 19)", "copy_string_space_padded(&declaration.aircraft_type, 19)", "rot", ""),
 ("eos_decl_landung_vor_start", "k14_eos", E, 'set(0, 3, [0; 4], [0; 4], copy_string_space_padded(b"TAKEOFF", 9));', 'set(0, 2, [0; 4], [0; 4], copy_string_space_padded(b"TAKEOFF", 9));', "rot", ""),
 ("eos_obs_next_previous_vertauscht", "k14_eos", E, "2 // Next", "3 // Next", "rot", ""),
 ("eos_obs_linie_feld", "k14_eos", E, "d[5] = (tp.shape == Shape::Line) as u8;", "d[5] = (tp.shape == Shape::Cylinder) as u8;", "rot", ""),
 ("eos_obs_hoehe_feld", "k14_eos", E, "d[26..30].copy_from_slice(&(tp.waypoint.elevation.unwrap_or(0.0) as f32).to_le_bytes());", "d[25..29].copy_from_slice(&(tp.waypoint.elevation.unwrap_or(0.0) as f32).to_le_bytes());", "rot", ""),
 ("eos_obs_radius_feld", "k14_eos", E, "d[18..22].copy_from_slice(&tp.radius.to_le_bytes());", "d[17..21].copy_from_slice(&tp.radius.to_le_bytes());", "rot", ""),
 ("eos_decl_obergrenze", "k14_eos", E, "declaration.size() > 10", "declaration.size() > 11", "rot", ""),
 ("eos_decl_untergrenze", "k14_eos", E, "declaration.size() < 2", "declaration.size() < 1", "rot", ""),
 ("eos_decl_ohne_start_rx", "k14_eos", E, "    port.start_rx_thread();\n    true", "    true", "rot", ""),
 ("eos_ack_ohne_flush", "k14_eos", E, "    port.full_flush(env, 50 * MS, 200 * MS)?;\n", "", "rot", ""),
 ("eos_ack_timeout_kurz", "k14_eos", E, "const COMMUNICATION_TIMEOUT: i64 = 3000 * MS;", "const COMMUNICATION_TIMEOUT: i64 = 1000 * MS;", "rot", ""),
 ("eos_namenspolster_letztes_zeichen", "k14_eos", E, "for i in 0..len - 1 {", "for i in 0..len - 2 {", "rot", ""),
 ("eos_grad_in_minuten", "k14_eos", E, "((degrees * 60000.0) as i32)", "((degrees * 60001.0) as i32)", "rot", ""),
 # --- Eos Download
 ("eos_dl_anzahl_crc_start", "k14_eos", ED, "update_crc8(&response, 0xFF)", "update_crc8(&response, 0xFE)", "rot", ""),
 ("eos_dl_info_crc_start", "k14_eos", ED, "update_crc8(&info, 0xFF)", "update_crc8(&info, 0xFE)", "rot", ""),
 ("eos_dl_block_crc_falsch", "k14_eos", ED, "if update_crc8(&crc_byte, crc) != 0 {", "if update_crc8(&crc_byte, crc) == 7 {", "rot", ""),
 ("eos_dl_block_crc_ohne_kopf", "k14_eos", ED, "let crc = update_crc8(&header, 0xFF);", "let crc = update_crc8(&header[1..], 0xFF);", "rot", ""),
 ("eos_dl_blockindex_plus1", "k14_eos", ED, "req[4..6].copy_from_slice(&block_id.to_le_bytes());", "req[4..6].copy_from_slice(&block_id.wrapping_add(1).to_le_bytes());", "rot", ""),
 ("eos_dl_blockindex_antwort", "k14_eos", ED, "le16(&header[3..5]) != block_id", "le16(&header[3..5]) != block_id.wrapping_add(1)", "rot", ""),
 ("eos_dl_blocklaenge_plus1", "k14_eos", ED, "vec![0u8; le16(&header[1..3]) as usize]", "vec![0u8; le16(&header[1..3]) as usize + 1]", "rot", ""),
 ("eos_dl_flugindex_null_basiert", "k14_eos", ED, "get_flight_info(port, i as u8 + 1, env)", "get_flight_info(port, i as u8, env)", "rot", ""),
 ("eos_dl_oversize_grenze", "k14_eos", ED, "block.len() as u64 > bytes_remaining as u64", "block.len() as u64 >= bytes_remaining as u64", "rot", ""),
 ("eos_dl_versuche_vier", "k14_eos", ED, "const MAX_ATTEMPT: u32 = 5;", "const MAX_ATTEMPT: u32 = 4;", "rot", ""),
 ("eos_dl_datum_feld", "k14_eos", ED, "le32(&info[13..17])", "le32(&info[12..16])", "rot", ""),
 ("eos_dl_start_ende_gleich", "k14_eos", ED, "second_of_day(le32(&info[21..25]))", "second_of_day(le32(&info[17..21]))", "rot", ""),
 ("eos_dl_groesse_feld", "k14_eos", ED, "le32(&info[89..93])", "le32(&info[88..92])", "rot", ""),
 ("eos_dl_listengrenze", "k14_eos", ED, "flight_count = RecordedFlightList::CAPACITY;", "flight_count = RecordedFlightList::CAPACITY - 1;", "rot", ""),
 ("eos_dl_ohne_flush_am_ende", "k14_eos", ED, "        port.flush();\n", "", "rot", ""),
 ("eos_dl_ohne_commit", "k14_eos", ED, "bos.commit().map_err(|e| runtime(&e))?;", "let _ = &bos;", "rot", ""),
 ("eos_dl_ohne_check", "k14_eos", ED, "            bos.check().map_err(|e| runtime(&e))?;\n", "", "gleich", "Os::check meldet nur einen Schreibfehler der Zieldatei; derselbe Fehler bricht spaeter bei commit() mit gleichem Ergebnis (Ok(false)) ab, im Pruefaufbau (Temp-Datei) tritt er nicht auf."),
 ("eos_dl_ohne_start_rx", "k14_eos", ED, "    port.start_rx_thread();\n    Ok(r.is_ok())", "    Ok(r.is_ok())", "rot", ""),
 ("eos_dl_sekunden_minuten", "k14_eos", ED, "minute: (second_of_hour / 60) as u8", "minute: (second_of_hour / 61) as u8", "rot", ""),
 # --- Nano Deklaration
 ("nano_decl_quittung_prefix", "k14_nano", ND, 'format!("PLXVC,DECL,C,{}", row)', 'format!("PLXVC,DECL,A,{}", row)', "rot", ""),
 ("nano_decl_quittung_leer", "k14_nano", ND, "r.is_empty() || r[0] == b','", "r.is_empty()", "rot", ""),
 ("nano_decl_zeile_crew", "k14_nano", ND, "write_decl_string(reader, 2, total_size, b\"HFCM2CREW2:\"", "write_decl_string(reader, 3, total_size, b\"HFCM2CREW2:\"", "rot", ""),
 ("nano_decl_feld_pilot", "k14_nano", ND, 'b"HFPLTPILOT:", &d.pilot_name', 'b"HFPLTPILOT:", &d.copilot_name', "rot", ""),
 ("nano_decl_praefix_groesse", "k14_nano", ND, "const PREFIX_SIZE: u32 = 8;", "const PREFIX_SIZE: u32 = 9;", "rot", ""),
 ("nano_decl_wp_zeile_start", "k14_nano", ND, "let mut i = PREFIX_SIZE + 1;", "let mut i = PREFIX_SIZE;", "rot", ""),
 ("nano_decl_kuerzung_254", "k14_nano", ND, "v.truncate(255);", "v.truncate(254);", "gleich", "Unerreichbar: Eintraege der Deklaration sind auf <= 64 Zeichen begrenzt, Wendepunktzeilen auf 128 Byte (format_igc_task_turn_point(128,..)); so lang wird eine Zeile nie, die Kuerzung auf 255 greift nie."),
 ("nano_decl_ohne_stop_rx", "k14_nano", ND, "    port.stop_rx_thread();\n    let mut reader = PortNmeaReader::new(port, env);\n\n    if !begin_declaration", "    let mut reader = PortNmeaReader::new(port, env);\n\n    if !begin_declaration", "rot", ""),
 ("nano_decl_timestamp_groesse", "k14_nano", ND, "format_igc_task_timestamp(now, total_size - 2)", "format_igc_task_timestamp(now, total_size - 1)", "rot", ""),
 ("nano_decl_antwort_zeitgrenze", "k14_nano", ND, "TimeoutClock::new(2 * SEC)", "TimeoutClock::new(1 * SEC)", "rot", ""),
 # --- Nano Logger
 ("nano_log_zeile_null_erlaubt", "k14_nano", NL, "row < 1 || row > row_count", "row < 2 || row > row_count", "rot", ""),
 ("nano_log_zeile_gleich_anzahl", "k14_nano", NL, "row < 1 || row > row_count", "row < 1 || row >= row_count", "rot", ""),
 ("nano_log_zeilenende", "k14_nano", NL, 'os.extend_from_slice(b"\\r\\n");', 'os.extend_from_slice(b"\\n");', "rot", ""),
 ("nano_log_anfrage_32", "k14_nano", NL, "{ 1 } else { 32 }", "{ 1 } else { 31 }", "rot", ""),
 ("nano_log_versuche", "k14_nano", NL, "request_retry_count > 5", "request_retry_count > 4", "rot", ""),
 ("nano_log_liste_8", "k14_nano", NL, "nmax.min(8)", "nmax.min(7)", "rot", ""),
 ("nano_log_ende_plus1", "k14_nano", NL, "start.wrapping_add(n), env)", "start.wrapping_add(n + 1), env)", "rot", ""),
 ("nano_log_zeit_plausibel", "k14_nano", NL, "    time.is_plausible()\n}", "    true\n}", "rot", ""),
 ("nano_log_datum_plausibel", "k14_nano", NL, "    date.is_plausible()\n}", "    true\n}", "rot", ""),
 ("nano_log_dateiname_leer", "k14_nano", NL, "info.nano_filename[0] != 0", "true", "rot", ""),
 ("nano_log_dateigroesse_aendert", "k14_nano", NL, "} else if row_count != *row_count_r {", "} else if row_count == 0 {", "rot", ""),
 ("nano_log_falscher_zeilenindex", "k14_nano", NL, "if row != *i {", "if row > *i {", "rot", ""),
 # --- NMEAReader
 ("nmear_pruefsumme_ignoriert", "k14_nmear", NR, "if endptr != 2 || (v as u8) != calculated {", "if endptr != 2 {", "rot", ""),
 ("nmear_sternende_plus2", "k14_nmear", NR, "if asterisk + 3 > src.len() {", "if asterisk + 2 > src.len() {", "rot", ""),
 ("nmear_verbrauch_plus2", "k14_nmear", NR, "self.buffer.head += asterisk + 3;", "self.buffer.head += asterisk + 2;", "rot", ""),
 ("nmear_dollar_ausrufezeichen", "k14_nmear", NR, "c == b'$'", "c == b'!'", "rot", ""),
 ("nmear_praefix_ende", "k14_nmear", NR, "line.starts_with(prefix)", "line.ends_with(prefix)", "rot", ""),
 ("nmear_puffer_255", "k14_nmear", NR, "const SIZE: usize = 256;", "const SIZE: usize = 255;", "rot", ""),
 ("nmear_flush_ohne_port", "k14_nmear", NR, "        self.port.flush();\n        self.buffer.clear();", "        self.buffer.clear();", "rot", ""),
 ("nmear_stern_nicht_nullen", "k14_nmear", NR, "        self.buffer.data[head + asterisk] = 0;\n", "", "rot", ""),
 ("nmear_hexbasis", "k14_nmear", NR, "strtoul(&cs, 0, 16)", "strtoul(&cs, 0, 10)", "rot", ""),
 ("nmear_voll_ohne_lesen", "k14_nmear", NR, "if w == SIZE {", "if w >= SIZE - 1 {", "rot", ""),
 ("nmear_shift_ohne_vorabpruefung", "k14_nmear", NR, "        if self.head == 0 {\n            return;\n        }\n", "", "gleich", "Bei head == 0 kopiert copy_within(0..tail, 0) auf sich selbst und tail -= 0: Zustand unveraendert, nicht beobachtbar."),
 ("nmear_write_start_tail_ge", "k14_nmear", NR, "} else if self.tail == SIZE {", "} else if self.tail >= SIZE {", "gleich", "tail erreicht SIZE nie ueberschreitend (fill liest hoechstens SIZE - tail Bytes): >= ist gleichwertig zu ==."),
 # --- DumpPort
 ("dump_druckbar_obergrenze", "k14_dump", DP, "(0x20..0x80).contains(&c)", "(0x20..0x7f).contains(&c)", "rot", ""),
 ("dump_zeilenversatz", "k14_dump", DP, "offset += 0x10;", "offset += 0x8;", "rot", ""),
 ("dump_write_text", "k14_dump", DP, 'format!("Write({})={}", src.len(), nbytes)', 'format!("Write({})=={}", src.len(), nbytes)', "rot", ""),
 ("dump_fehler_nicht_gemeldet", "k14_dump", DP, '                    self.log.push(format!("Write({})=error", src.len()));\n', "", "rot", ""),
 ("dump_drain_text", "k14_dump", DP, 'self.log.push("Drain".to_string());', 'self.log.push("Drain ".to_string());', "rot", ""),
 ("dump_baud_text", "k14_dump", DP, 'format!("SetBaudrate {}", baud)', 'format!("SetBaudrate={}", baud)', "rot", ""),
 ("dump_lesen_ohne_hexdump", "k14_dump", DP, "            if nbytes > 0 {", "            if nbytes > 1 {", "rot", ""),
 ("dump_stoprx_text", "k14_dump", DP, 'self.log.push("StopRxThread".to_string());', 'self.log.push("StartRxThread".to_string());', "rot", ""),
 ("dump_leerzeichen_spalte", "k14_dump", DP, "            if i & 7 == 0 {\n                line.push(' ');\n            }\n            line.push_str(&format!(\" {:02x}\", c));", "            if i & 3 == 0 {\n                line.push(' ');\n            }\n            line.push_str(&format!(\" {:02x}\", c));", "rot", ""),
 ("dump_hex_gross", "k14_dump", DP, 'line.push_str(&format!(" {:02x}", c));', 'line.push_str(&format!(" {:02X}", c));', "rot", ""),
 # --- CaiGpsNav / Vega Volatile (Modul klein)
 ("cai_strg_c", "k14_klein", CG, "const CTRL_C: u8 = 0x03;", "const CTRL_C: u8 = 0x04;", "rot", ""),
 ("cai_nmea_befehl", "k14_klein", CG, 'b"NMEA\\r"', 'b"NMEA\\n"', "rot", ""),
 ("cai_flags", "k14_klein", CG, "pub const FLAGS: u32 = 0;", "pub const FLAGS: u32 = 1;", "rot", ""),
 ("vega_stf_faktor", "k14_klein", VV, "uround_c(v_stf * 10.0)", "uround_c(v_stf * 100.0)", "rot", ""),
 ("vega_gelaende_gerundet", "k14_klein", VV, "iround_c(terrain_altitude)", "terrain_altitude as i32", "rot", ""),
 ("vega_feldreihenfolge", "k14_klein", VV, "self.mc, self.stf, self.circling as u32, self.terrain_altitude, self.qnh", "self.mc, self.stf, self.terrain_altitude, self.circling as u32, self.qnh", "rot", ""),
 ("vega_qnh_standard", "k14_klein", VV, "qnh: 10133", "qnh: 10132", "rot", ""),
 # --- MultipleDevices (Verteillogik)
 ("md_hasvega_alle", "k14_md", MD, "self.devices.iter().any(|d| d.is_vega())", "self.devices.iter().all(|d| d.is_vega())", "rot", ""),
 ("md_vegawrite_an_alle", "k14_md", MD, "            if d.is_vega() {\n                d.write_nmea(text, env);\n            }", "            d.write_nmea(text, env);", "rot", ""),
 ("md_tick_rueckwaerts", "k14_md", MD, "for d in &mut self.devices {\n            d.on_sys_ticker();", "for d in self.devices.iter_mut().rev() {\n            d.on_sys_ticker();", "rot", ""),
 ("md_remove_nur_erster", "k14_md", MD, "self.listeners.retain(|(i, _)| *i != id);", "if let Some(p) = self.listeners.iter().position(|(i, _)| *i == id) {\n            self.listeners.remove(p);\n        }", "rot", ""),
 ("md_add_vorne", "k14_md", MD, "self.listeners.push((id, listener));", "self.listeners.insert(0, (id, listener));", "rot", ""),
 ("md_dispatcher_index", "k14_md", MD, "d.set_dispatcher(i);", "d.set_dispatcher(i + 1);", "rot", ""),
 ("md_numdev_fuenf", "k14_md", MD, "pub const NUMDEV: usize = 6;", "pub const NUMDEV: usize = 5;", "rot", ""),
 ("md_ballast_vertauscht", "k14_md", MD, "d.put_ballast(fraction, overload, env);", "d.put_ballast(overload, fraction, env);", "rot", ""),
 ("md_standby_ruft_aktiv", "k14_md", MD, "d.put_standby_frequency(frequency, name, env);", "d.put_active_frequency(frequency, name, env);", "rot", ""),
 ("md_close_tut_nichts", "k14_md", MD, "            d.close();", "            let _ = &d;", "rot", ""),
 ("md_autoreopen_ist_open", "k14_md", MD, "d.auto_reopen(env);", "d.open(env);", "rot", ""),
 ("md_porterror_text_leer", "k14_md", MD, "l.port_error(msg);", "l.port_error(\"\");", "rot", ""),
 ("md_state_nur_erster", "k14_md", MD, "pub fn port_state_changed(&mut self) {\n        for (_, l) in &mut self.listeners {", "pub fn port_state_changed(&mut self) {\n        for (_, l) in self.listeners.iter_mut().take(1) {", "rot", ""),
 ("md_sensorupdate_fehlt", "k14_md", MD, "            d.on_sensor_update(basic);", "            let _ = (&d, basic);", "rot", ""),
 ("md_pilotevent_nur_vega", "k14_md", MD, "d.put_pilot_event(env);", "if d.is_vega() {\n                d.put_pilot_event(env);\n            }", "rot", ""),
 ("md_volume_plus_eins", "k14_md", MD, "d.put_volume(volume, env);", "d.put_volume(volume.wrapping_add(1), env);", "rot", ""),
 ("md_qnh_als_pascal", "k14_md", MD, "d.put_qnh(pres, env);", "d.put_qnh(AtmosphericPressure::pascal(pres.value), env);", "rot", ""),
 ("md_transponder_null", "k14_md", MD, "d.put_transponder_code(code, env);", "d.put_transponder_code(TransponderCode::null(), env);", "rot", ""),
 ("md_macready_negiert", "k14_md", MD, "d.put_mac_cready(mac_cready, env);", "d.put_mac_cready(-mac_cready, env);", "rot", ""),
 ("md_bugs_an_mc", "k14_md", MD, "d.put_bugs(bugs, env);", "d.put_mac_cready(bugs, env);", "rot", ""),
 ("md_calcupdate_basic_zweimal", "k14_md", MD, "d.on_calculated_update(basic, calculated);", "d.on_calculated_update(basic, calculated);\n            d.on_calculated_update(basic, calculated);", "rot", ""),
]
def sh(*a, **k): return subprocess.run(a, cwd=R, check=True, capture_output=True, text=True, **k)
out, erw, erw_offen, bad = [], ["# k14-Gegenversuche (N=2000): Treiber-Rest (Nano, LX Eos/Era, CaiGpsNav, Vega-Volatile, NMEAReader, DumpPort, MultipleDevices)"], ["# k14 offen: Mutanten ohne Wirkung am Ausgang, mit Begruendung (<name> <modul> gleich <Begruendung>)"], 0
os.makedirs(os.path.join(R, "vergleich/mutanten/k14/offen"), exist_ok=True)
for name, mod, f, alt, neu, e, why in M:
    p = os.path.join(R, f); s = open(p, encoding="utf-8").read()
    if s.count(alt) != 1:
        print("FEHLER", name, "Treffer:", s.count(alt)); bad += 1; continue
    open(p, "w", encoding="utf-8").write(s.replace(alt, neu))
    d = sh("git", "diff", "--", f).stdout
    sh("git", "checkout", "--", f)
    sub = "offen/" if e == "gleich" else ""
    pf = os.path.join(R, "vergleich/mutanten/k14", sub + name + ".patch"); open(pf, "w").write(d)
    sh("git", "apply", "--check", pf)
    (erw_offen if e == "gleich" else erw).append(f"{name} {mod} {e}" + (f" {why}" if why else ""))
if bad: sys.exit(1)
open(os.path.join(R, "vergleich/mutanten/k14/erwartung.txt"), "w").write("\n".join(erw) + "\n")
open(os.path.join(R, "vergleich/mutanten/k14/offen/erwartung.txt"), "w").write("\n".join(erw_offen) + "\n")
print(len(M), "Patches")
