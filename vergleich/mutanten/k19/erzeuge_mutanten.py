#!/usr/bin/env python3
# Erzeugt die k19-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt.
# Gleichbleibende Mutanten (siehe GLEICH) stehen mit Begruendung in erwartung.txt, die Patches liegen direkt hier.
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
NO = "weather_core/src/noaa_downloader.rs"; PC = "weather_core/src/pcmet.rs"; RC = "weather_core/src/rasp_cache.rs"
MN = "k19_noaa"; MP = "k19_pcmet"; MR = "k19_rasp"
MUT = [
 # NOAADownloader: URL, Zeitstempel, Alter, Textteile
 ("k19_no_url_laenge_256", MN, NO, "const URL_MAX: usize = 255;", "const URL_MAX: usize = 256;"),
 ("k19_no_url_metar_ohne_schraegstrich", MN, NO, "metar/decoded/\"", "metar/decoded\""),
 ("k19_no_url_taf_endung", MN, NO, "taf/stations/\", code, b\".TXT\")", "taf/stations/\", code, b\".txt\")"),
 ("k19_no_url_nul_nicht_abschneiden", MN, NO, "let n = code.iter().position(|&b| b == 0).unwrap_or(code.len());\n    let mut v = prefix.to_vec();", "let n = code.len();\n    let mut v = prefix.to_vec();"),
 ("k19_no_strtoul_ueberlauf_null", MN, NO, "return (u64::MAX, i);", "return (0, i);"),
 ("k19_no_strtoul_vorzeichen_ignoriert", MN, NO, "neg = buf[i] == b'-';", "neg = false;"),
 ("k19_no_pdt_trenner_datum", MN, NO, "    dt.date.year = t as u16;\n    let p = e + 1;\n    let (t, e) = strtoul10(buf, p);\n    if p == e || buf[e] != b'/' {\n        return pos;", "    dt.date.year = t as u16;\n    let p = e + 1;\n    let (t, e) = strtoul10(buf, p);\n    if p == e || buf[e] != b'-' {\n        return pos;"),
 ("k19_no_pdt_minute_pflicht", MN, NO, "    if p == e {\n        return pos;\n    }\n    dt.time.minute = t as u8;", "    dt.time.minute = t as u8;"),
 ("k19_no_pdd_minute_modulo", MN, NO, "let minute = t % 100;", "let minute = t % 60;"),
 ("k19_no_pdd_stunde_aus_hunderter", MN, NO, "dt.time.hour = ((t.wrapping_sub(minute)) / 100) as u8;", "dt.time.hour = (t / 100) as u8 + 1;"),
 ("k19_no_timegm_tag_ohne_minus_eins", MN, NO, "+ (dt.date.day as i64 - 1);", "+ (dt.date.day as i64);"),
 ("k19_no_timegm_monat_ohne_normalisierung", MN, NO, "let y = dt.date.year as i64 + m0.div_euclid(12);", "let y = dt.date.year as i64;"),
 ("k19_no_metar_alter_25h", MN, NO, "if alter(now_unix, &metar.last_update) > 24 * 3600 {", "if alter(now_unix, &metar.last_update) > 25 * 3600 {"),
 ("k19_no_taf_alter_49h", MN, NO, "if alter(now_unix, &taf.last_update) > 48 * 3600 {", "if alter(now_unix, &taf.last_update) > 49 * 3600 {"),
 ("k19_no_metar_ob_leerzeichen_bleiben", MN, NO, "    while buf[ob] == b' ' && buf[ob] != 0 {\n        ob += 1;\n    }\n", ""),
 ("k19_no_metar_zeilenende_nur_lf", MN, NO, "while buf[p] != b'\\n' && buf[p] != b'\\r' && buf[p] != 0 {", "while buf[p] != b'\\n' && buf[p] != 0 {"),
 ("k19_no_metar_zeitstempel_leer_erlaubt", MN, NO, "if buf[p] == 0 || !parse_decoded_date_time(&buf, p, &mut metar.last_update) {", "if !parse_decoded_date_time(&buf, p, &mut metar.last_update) {"),
 ("k19_no_metar_text_ohne_zeilenumbruch", MN, NO, "    if buf[p] == 0 {\n        return Err(\"Malformed METAR text\");\n    }\n    while buf[p] != b'/'", "    while buf[p] != b'/'"),
 ("k19_no_metar_fehlertext_alt", MN, NO, "return Err(\"METAR is too old\");", "return Err(\"METAR too old\");"),
 ("k19_no_strip_right_grenze", MN, NO, "while n > 0 && buf[n - 1] <= 0x20 {", "while n > 0 && buf[n - 1] < 0x20 {"),
 ("k19_no_taf_leerer_rest_erlaubt", MN, NO, "    p += 1;\n    if buf[p] == 0 {\n        return Err(\"Malformed TAF text\");\n    }\n    let rest", "    p += 1;\n    let rest"),
 ("k19_no_taf_nul_nicht_abschneiden", MN, NO, "let mut buf = cstr_ab(body, 0).to_vec();", "let mut buf = body.to_vec();"),
 ("k19_no_taf_zeilenende_nicht_suchen", MN, NO, "    while buf[p] != b'\\n' && buf[p] != 0 {\n        p += 1;\n    }\n    if buf[p] == 0 {\n        return Err(\"Malformed TAF text\");", "    if buf[p] == 0 {\n        return Err(\"Malformed TAF text\");"),
 # PCMet Images
 ("k19_pc_seite_url_type_name", MP, PC, "v.extend_from_slice(b\"?type=\");", "v.extend_from_slice(b\"?typ=\");"),
 ("k19_pc_seite_url_nicht_kuerzen", MP, PC, "    v.extend_from_slice(cstr(area));\n    v.truncate(URL_MAX);", "    v.extend_from_slice(cstr(area));"),
 ("k19_pc_img_start_verschoben", MP, PC, "let src_start = img + IMG_NEEDLE.len() - 1;", "let src_start = img + IMG_NEEDLE.len() - 2;"),
 ("k19_pc_img_ende_apostroph", MP, PC, "body[src_start + 1..].iter().position(|&c| c == b'\"')", "body[src_start + 1..].iter().position(|&c| c == b'\\'')"),
 ("k19_pc_img_erstes_statt_letztes_slash", MP, PC, "src.iter().rposition(|&c| c == b'/').unwrap_or", "src.iter().position(|&c| c == b'/').unwrap_or"),
 ("k19_pc_img_leerer_name_erlaubt", MP, PC, "    if name.is_empty() {\n        return Err(\"Malformed IMG tag in pc_met HTML\");\n    }\n    let cache_path", "    let cache_path"),
 ("k19_pc_img_body_nul_ignoriert", MP, PC, "let body = cstr(&response);", "let body = &response[..];"),
 ("k19_pc_img_download_url_nicht_kuerzen", MP, PC, "        url2.extend_from_slice(src);\n        url2.truncate(URL_MAX);", "        url2.extend_from_slice(src);"),
 ("k19_pc_img_immer_laden", MP, PC, "    if !file_exists(&path) {\n        let mut url2", "    if true {\n        let mut url2"),
 ("k19_pc_img_nie_laden", MP, PC, "    if !file_exists(&path) {\n        let mut url2", "    if false {\n        let mut url2"),
 ("k19_pc_exists_nur_stat", MP, PC, "Ok(m) => m.mode() & 0o100000 != 0,", "Ok(_) => true,"),
 ("k19_pc_exists_nie", MP, PC, "Ok(m) => m.mode() & 0o100000 != 0,", "Ok(_) => false,"),
 # PCMet Overlays: Suche im Cache
 ("k19_pc_fnmatch_gross_klein", MP, PC, "c.eq_ignore_ascii_case(&name[0])", "c == name[0]"),
 ("k19_pc_fnmatch_stern_mindestens_eins", MP, PC, "Some(b'*') => (0..=name.len()).any(", "Some(b'*') => (1..=name.len()).any("),
 ("k19_pc_visit_ordner_zulassen", MP, PC, "if st.is_file() && fnmatch_casefold(filter, &name) {", "if fnmatch_casefold(filter, &name) {"),
 ("k19_pc_visit_versteckte_zulassen", MP, PC, "        if name.first() == Some(&b'.') {\n            continue;\n        }\n", ""),
 ("k19_pc_latest_aelteste", MP, PC, "latest.is_none_or(|l| last > l) && last <= now_ns", "latest.is_none_or(|l| last < l) && last <= now_ns"),
 ("k19_pc_latest_zukunft_zulassen", MP, PC, "latest.is_none_or(|l| last > l) && last <= now_ns", "latest.is_none_or(|l| last > l)"),
 ("k19_pc_latest_gleichstand_ersetzt", MP, PC, "latest.is_none_or(|l| last > l) && last <= now_ns", "latest.is_none_or(|l| last >= l) && last <= now_ns"),
 ("k19_pc_latest_zeit_unbekannt_als_ende", MP, PC, "get_last_modification(&full).unwrap_or(0) as i128", "get_last_modification(&full).unwrap_or(i64::MAX / 4_000_000_000) as i128"),
 ("k19_pc_label_ohne_h", MP, PC, "\"{} {} {}m +{}h\",", "\"{} {} {}m +{}\","),
 ("k19_pc_label_stufe_ohne_m", MP, PC, "\"{} {} {}m +{}h\",", "\"{} {} {} +{}h\","),
 ("k19_pc_muster_stufe_5_stellen", MP, PC, "\"{}_{}_lv_{:06}_p_{:03}_*.tiff\",", "\"{}_{}_lv_{:05}_p_{:03}_*.tiff\","),
 ("k19_pc_muster_schritt_2_stellen", MP, PC, "\"{}_{}_lv_{:06}_p_{:03}_*.tiff\",", "\"{}_{}_lv_{:06}_p_{:02}_*.tiff\","),
 ("k19_pc_muster_endung", MP, PC, "_p_{:03}_*.tiff\",", "_p_{:03}_*.tif\","),
 ("k19_pc_collect_schritte_bis_5", MP, PC, "for step in 2..=6u32 {", "for step in 2..6u32 {"),
 ("k19_pc_collect_schritte_ab_3", MP, PC, "for step in 2..=6u32 {", "for step in 3..=6u32 {"),
 ("k19_pc_collect_stufe", MP, PC, "level: 3000, step,", "level: 3001, step,"),
 ("k19_pc_collect_nur_ein_gebiet", MP, PC, "for area in 0..AREA_NAMES.len() as u32 {", "for area in 0..1u32 {"),
 # PCMet DownloadOverlay
 ("k19_pc_ovl_lauf_alle_2_stunden", MP, PC, "let run_hour = (now_utc.time.hour as u32 / 3) * 3;", "let run_hour = (now_utc.time.hour as u32 / 2) * 2;"),
 ("k19_pc_ovl_lauf_name_100", MP, PC, "let run = (now_utc.time.hour as u32 / 3) * 300;", "let run = (now_utc.time.hour as u32 / 3) * 100;"),
 ("k19_pc_ovl_url_3_stellen", MP, PC, "_p_{:03}_{:04}.tiff\",\n            TYPE_NAMES", "_p_{:03}_{:03}.tiff\",\n            TYPE_NAMES"),
 ("k19_pc_ovl_pfad_mit_ftp_schraegstrich", MP, PC, "&url.c_str()[PCMET_FTP.len() + 1..]", "&url.c_str()[PCMET_FTP.len()..]"),
 ("k19_pc_ovl_vortag_bei_gleicher_stunde", MP, PC, "if run_hour < now_utc.time.hour as u32 {", "if run_hour <= now_utc.time.hour as u32 {"),
 ("k19_pc_ovl_nie_vortag", MP, PC, "if run_hour < now_utc.time.hour as u32 {", "if false {"),
 ("k19_pc_ovl_vortag_richtung", MP, PC, "run_time.date.decrement_day();", "run_time.date.increment_day();"),
 ("k19_pc_ovl_gueltig_24_grenze", MP, PC, "if valid_time.time.hour >= 24 {", "if valid_time.time.hour > 24 {"),
 ("k19_pc_ovl_gueltig_ohne_tagwechsel", MP, PC, "        valid_time.time.hour -= 24;\n        valid_time.date.increment_day();", "        valid_time.time.hour -= 24;"),
 ("k19_pc_ovl_ftp_zugang_vertauscht", MP, PC, "ftp.username.c_str(), ftp.password.c_str())?;", "ftp.password.c_str(), ftp.username.c_str())?;"),
 ("k19_pc_img_zugang_vertauscht", MP, PC, "net.get(&url, www.username.c_str(), www.password.c_str())?;", "net.get(&url, www.password.c_str(), www.username.c_str())?;"),
 # RaspCache / Configured
 ("k19_rc_viertelstunde_10", MR, RC, "t.hour as u32 * 4 + t.minute as u32 / 15", "t.hour as u32 * 4 + t.minute as u32 / 10"),
 ("k19_rc_viertelstunde_stunde_3", MR, RC, "t.hour as u32 * 4 + t.minute as u32 / 15", "t.hour as u32 * 3 + t.minute as u32 / 15"),
 ("k19_rc_settime_unplausibel_zulassen", MR, RC, "self.time = if t.is_plausible() { to_quarter_hours(t) } else { 0 };", "self.time = to_quarter_hours(t);"),
 ("k19_rc_settime_unplausibel_behalten", MR, RC, "self.time = if t.is_plausible() { to_quarter_hours(t) } else { 0 };", "if t.is_plausible() { self.time = to_quarter_hours(t); }"),
 ("k19_rc_gettime_null_gueltig", MR, RC, "if self.time == 0 { BrokenTime::invalid() }", "if self.time == 1 { BrokenTime::invalid() }"),
 ("k19_rc_reload_jetzt_unplausibel", MR, RC, "            if !time_local.is_plausible() {\n                return Ok(());\n            }\n", ""),
 ("k19_rc_reload_gleiche_zeit_neu_laden", MR, RC, "        if effective_time == self.last_time {\n            return Ok(());\n        }\n", ""),
 ("k19_rc_reload_last_time_nicht_merken", MR, RC, "        self.last_time = effective_time;\n", ""),
 ("k19_rc_reload_last_time_nach_nearest", MR, RC, "        self.last_time = effective_time;\n\n        effective_time = self.store.get_nearest_time(self.parameter as usize, effective_time as usize);", "        effective_time = self.store.get_nearest_time(self.parameter as usize, effective_time as usize);\n        self.last_time = effective_time;"),
 ("k19_rc_reload_ohne_zeit_karte_behalten", MR, RC, "        self.map = None;\n\n        let _archive", "        let _archive"),
 ("k19_rc_reload_karte_zu_frueh_loeschen", MR, RC, "        effective_time = self.store.get_nearest_time(self.parameter as usize, effective_time as usize);\n        if effective_time == MAX_WEATHER_TIMES as u32 {\n            return Ok(());\n        }\n\n        self.map = None;", "        self.map = None;\n        effective_time = self.store.get_nearest_time(self.parameter as usize, effective_time as usize);\n        if effective_time == MAX_WEATHER_TIMES as u32 {\n            return Ok(());\n        }"),
 ("k19_rc_reload_keine_zeit_trotzdem_laden", MR, RC, "if effective_time == MAX_WEATHER_TIMES as u32 {", "if effective_time == MAX_WEATHER_TIMES as u32 + 1 {"),
 ("k19_rc_reload_zip_fehler_verschluckt", MR, RC, "let _archive = self.store.open_archive::<A>()?;", "let Ok(_archive) = self.store.open_archive::<A>() else {\n            return Ok(());\n        };"),
 ("k19_rc_reload_ohne_projektion", MR, RC, "        terrain.update_projection(&mut new_map);\n", ""),
 ("k19_rc_reload_fehler_nicht_melden", MR, RC, "                terrain.log_load_error();\n", ""),
 ("k19_rc_reload_namen_ohne_zeit", MR, RC, "let new_name = RaspStore::weather_filename(&name, effective_time).unwrap_or_default();", "let new_name = RaspStore::weather_filename(&name, self.time).unwrap_or_default();"),
 ("k19_rc_inside_ohne_karte_wahr", MR, RC, "            None => false,\n        }\n    }\n\n    /// SetTime", "            None => true,\n        }\n    }\n\n    /// SetTime"),
 ("k19_rc_label_immer_name", MR, RC, "Some(l) => l.as_bytes(),", "Some(_) => info.name.c_str(),"),
 ("k19_rc_cfg_leeres_profil_gilt", MR, RC, "match configured.filter(|p| !p.is_empty()) {", "match configured {"),
 ("k19_rc_cfg_ohne_profil_leer", MR, RC, "None => local_path(RASP_FILENAME),", "None => Vec::new(),"),
]
# GLEICH: Mutant bleibt bei 0 Abweichungen (Begruendung)
GLEICH = {
 "k19_no_url_nul_nicht_abschneiden": "die URL wird nur als C-String gelesen (Treiber und Netz-Merkmal), Bytes hinter dem NUL sind nicht sichtbar",
 "k19_no_timegm_tag_ohne_minus_eins": "timegm wird nur in der Differenz jetzt minus Zeitstempel benutzt, die Verschiebung um einen Tag hebt sich auf",
 "k19_no_metar_zeitstempel_leer_erlaubt": "an einem NUL liefert parse_decoded_date_time ohnehin false (strtoul ohne Ziffer), gleiche Fehlermeldung",
 "k19_no_metar_text_ohne_zeilenumbruch": "die Schleife nach '/' laeuft an NUL nicht an, die zweite Pruefung liefert denselben Fehlertext",
 "k19_no_taf_nul_nicht_abschneiden": "alle folgenden Schleifen und strtoul stoppen am ersten NUL, der Rest nach dem NUL wird nie gelesen",
 "k19_rc_reload_karte_zu_frueh_loeschen": "get_nearest_time liefert nur MAX, wenn ein Parameter keine Zeit hat; ein Parameter entsteht aber nur aus einem Dateinamen mit Zeit, der Zweig ist unerreichbar",
 "k19_rc_reload_keine_zeit_trotzdem_laden": "derselbe unerreichbare Zweig (Parameter ohne Zeit gibt es nicht)",
 "k19_pc_visit_versteckte_zulassen": "das Muster beginnt immer mit nb_cosde_ome_ (kein Stern am Anfang), ein Name mit Punkt am Anfang passt nie",
 "k19_pc_latest_gleichstand_ersetzt": "alle Dateien im Cache haben verschiedene mtime (Versatz mindestens 5 s, alle verschieden), Gleichstand tritt nie auf",
 "k19_pc_latest_zeit_unbekannt_als_ende": "nach is_file-Pruefung in visit_specific_files liefert get_last_modification immer Some (unwrap_or wird nie benutzt)",
}
out = []
for name, mod, f, old, new in MUT:
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k19/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} gleich {GLEICH[name]}" if name in GLEICH else f"{name} {mod} rot")
open(f"{R}/vergleich/mutanten/k19/erwartung.txt", "w").write("# k19-Gegenversuche (N=2000): NOAADownloader, PCMet Images/Overlays, RaspCache/Configured\n" + "\n".join(out) + "\n")
print(len(out), "Mutanten")
