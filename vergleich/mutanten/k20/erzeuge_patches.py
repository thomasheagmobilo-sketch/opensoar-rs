#!/usr/bin/env python3
# Erzeugt die k20-Gegenversuche als .patch (genau ein Treffer je Ersetzung) und erwartung.txt
import os, subprocess, tempfile
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
G = "luftraumleser/src/airspace_glue.rs"; W = "luftraumleser/src/airspace_warning_copy.rs"; U = "weather_core/src/noaa_updater.rs"
D = "weather_core/src/noaa_downloader.rs"
MG = "k20_glue"; MW = "k20_warn"; MU = "k20_noaa"
# (name, modul, datei, alt, neu[, erwartung, begruendung])
MUT = [
 # ---- ReadAirspace (AirspaceGlue) ----
 ("gl_erfolg_bei_versuch", MG, G, "if let Some(Ok(())) = r {", "if r.is_some() {"),
 ("gl_nie_clear", MG, G, "        airspaces.clear();\n    }\n    (airspace_ok", "    }\n    (airspace_ok"),
 ("gl_immer_optimise", MG, G, "    if airspace_ok {\n        airspaces.optimise();", "    if true {\n        airspaces.optimise();"),
 ("gl_ohne_flightlevels", MG, G, "        airspaces.set_flight_levels(press);\n", ""),
 ("gl_unlesbar_ist_ok", MG, G, "AirspaceSource::Unreadable => Some(Err(None)),", "AirspaceSource::Unreadable => Some(Ok(())),"),
 ("gl_fehlend_ist_fehler", MG, G, "AirspaceSource::Absent => None,", "AirspaceSource::Absent => Some(Err(None)),"),
 ("gl_reihenfolge_umgekehrt", MG, G, "for s in sources {", "for s in sources.iter().rev() {"),
 ("gl_spaetere_quellen_uebersprungen", MG, G, "let r = parse_source(airspaces, s);", "let r = if airspace_ok { None } else { parse_source(airspaces, s) };"),
 ("gl_ohne_optimise", MG, G, "        airspaces.optimise();\n        airspaces.set_flight_levels(press);", "        airspaces.set_flight_levels(press);"),
 # ---- AirspaceWarningCopy / ProtectedAirspaceWarningManager ----
 ("wc_ids_max_63", MW, W, "pub const MAX_IDS: usize = 64;", "pub const MAX_IDS: usize = 63;"),
 ("wc_loc_max_31", MW, W, "pub const MAX_LOCATIONS: usize = 32;", "pub const MAX_LOCATIONS: usize = 31;"),
 ("wc_inside_nie", MW, W, "        if as_.is_inside() {\n            checked_append(&mut self.ids_inside", "        if false {\n            checked_append(&mut self.ids_inside"),
 ("wc_warnung_auch_innen", MW, W, "        } else if as_.is_warning() {\n            checked_append(&mut self.ids_warning", "        }\n        if as_.is_warning() {\n            checked_append(&mut self.ids_warning"),
 ("wc_ack_ablauf_umgekehrt", MW, W, "if !as_.is_ack_expired() {", "if as_.is_ack_expired() {"),
 ("wc_ort_fehlt", MW, W, "            checked_append(&mut self.locations, MAX_LOCATIONS, as_.get_solution().location);\n", ""),
 ("wc_warnung_ids_fehlen", MW, W, "            checked_append(&mut self.ids_warning, MAX_IDS, id);\n", ""),
 ("wc_has_warning_ohne_active", MW, W, "as_.borrow().is_active() && self.ids_warning.contains", "self.ids_warning.contains"),
 ("wc_is_acked_und", MW, W, "!as_.borrow().is_active() || self.ids_acked.contains", "!as_.borrow().is_active() && self.ids_acked.contains"),
 ("wc_is_acked_ohne_active", MW, W, "!as_.borrow().is_active() || self.ids_acked.contains", "self.ids_acked.contains"),
 ("wc_is_inside_ohne_active", MW, W, "as_.borrow().is_active() && self.ids_inside.contains", "self.ids_inside.contains"),
 ("wc_serial_nicht_kopiert", MW, W, "        self.serial = awm.get_serial();\n", ""),
 ("wc_top_letzte", MW, W, "self.awm.iter().next().cloned()", "self.awm.iter().last().cloned()"),
 ("wc_ack_alle_leert", MW, W, "        self.awm.acknowledge_all();", "        self.awm.clear();"),
 ("wc_ack_warnung_vertauscht", MW, W, "        self.awm.acknowledge_warning(airspace, set);", "        self.awm.acknowledge_inside(airspace, set);"),
 ("wc_ack_tag_invertiert", MW, W, "        self.awm.acknowledge_day(airspace, set);", "        self.awm.acknowledge_day(airspace, !set);"),
 ("wc_leer_invertiert", MW, W, "        self.awm.empty()", "        !self.awm.empty()"),
 ("wc_ack_tag_lesen_invertiert", MW, W, "        self.awm.get_ack_day(airspace)\n", "        !self.awm.get_ack_day(airspace)\n"),
 ("wc_clear_ack", MW, W, "    pub fn clear(&mut self) {\n        self.awm.clear();", "    pub fn clear(&mut self) {\n        self.awm.acknowledge_all();"),
 # ---- NOAAUpdater / NOAADownloader / NOAAGlue ----
 ("nu_metar_23h", MU, D, "if alter(now_unix, &metar.last_update) > 24 * 3600 {", "if alter(now_unix, &metar.last_update) > 23 * 3600 {"),
 ("nu_metar_grenze_ge", MU, D, "if alter(now_unix, &metar.last_update) > 24 * 3600 {", "if alter(now_unix, &metar.last_update) >= 24 * 3600 {"),
 ("nu_taf_24h", MU, D, "> 48 * 3600 {", "> 24 * 3600 {"),
 ("nu_taf_grenze_ge", MU, D, "> 48 * 3600 {", ">= 48 * 3600 {"),
 ("nu_ob_suche_ohne_lf", MU, D, 'b"\\nob:"', 'b"ob:"'),
 ("nu_strip_nur_leerzeichen", MU, D, "while n > 0 && buf[n - 1] <= 0x20 {", "while n > 0 && buf[n - 1] == b' ' {"),
 ("nu_strip_aus", MU, D, "    buf[n] = 0;\n}", "    let _ = n;\n}"),
 ("nu_decoded_nur_bis_nul", MU, D, "metar.decoded.set_ascii(&buf[..buf.len() - 1]);", "metar.decoded.set_ascii(&buf[..buf.iter().position(|&b| b == 0).unwrap_or(buf.len() - 1)]);", "gleich", "c_str() des Puffers endet ohnehin am ersten NUL; Bytes dahinter sind nach dem Kuerzen nicht sichtbar"),
 ("nu_jahr_gedeckelt", MU, D, "    dt.date.year = t as u16;\n    let p = e + 1;\n    let (t, e) = strtoul10(buf, p);\n    if p == e || buf[e] != b'.' {", "    dt.date.year = t.min(65535) as u16;\n    let p = e + 1;\n    let (t, e) = strtoul10(buf, p);\n    if p == e || buf[e] != b'.' {"),
 ("nu_metar_ohne_schraegstrich_ok", MU, D, "    while buf[p] != b'/' && buf[p] != 0 {\n        p += 1;\n    }\n    if buf[p] == 0 {\n        return Err(\"Malformed METAR text\");\n    }\n    p += 1;", "    while buf[p] != b'/' && buf[p] != 0 {\n        p += 1;\n    }\n    if buf[p] != 0 {\n        p += 1;\n    }", "gleich", "ohne Schraegstrich steht p auf NUL, der Zeitstempel-Test scheitert dann ebenfalls mit Fehler; Wirkung (Item unveraendert) ist dieselbe"),
 ("nu_update_oder", MU, U, "metar_downloaded && taf_downloaded", "metar_downloaded || taf_downloaded"),
 ("nu_store_bricht_ab", MU, U, "result = update_item(i, fetcher, now) && result;", "result = result && update_item(i, fetcher, now);"),
 ("nu_parsed_immer", MU, U, "        if metar_parser::parse(&item.metar, &mut item.parsed_metar) {\n            item.parsed_metar_available = true;\n        }", "        metar_parser::parse(&item.metar, &mut item.parsed_metar);\n        item.parsed_metar_available = true;"),
 ("nu_taf_ohne_metar", MU, U, "    if let Some(body) = fetcher.get_taf(&code)\n        && let Ok(t) = parse_taf_response(&body, now)\n    {", "    if metar_downloaded\n        && let Some(body) = fetcher.get_taf(&code)\n        && let Ok(t) = parse_taf_response(&body, now)\n    {"),
 ("nu_laden_laenge_ge4", MU, U, "Some(k) => k == 4,", "Some(k) => k >= 4,"),
 ("nu_laden_ende_ge4", MU, U, "None => rest.len() == 4,", "None => rest.len() >= 4,"),
 ("nu_profil_fehlt_ok", MU, U, "            None => false,\n            Some(s) => self.load_from_string(s),", "            None => true,\n            Some(s) => self.load_from_string(s),"),
 ("nu_speichern_ohne_komma", MU, U, "            buffer.push(b',');\n", ""),
 ("nu_laden_ergebnis_false", MU, U, "        true\n    }\n\n    /// NOAAStore::LoadFromProfile", "        !self.stations.is_empty()\n    }\n\n    /// NOAAStore::LoadFromProfile"),
]
out = []
NUR = os.environ.get("NUR", "").split()  # Filter: nur diese Patches neu erzeugen, erwartung.txt dann unveraendert
for m in MUT:
    name, mod, f, old, new = m[:5]
    if NUR and name not in NUR: continue
    erw = m[5] if len(m) > 5 else "rot"; why = m[6] if len(m) > 6 else ""
    s = open(f"{R}/{f}").read()
    assert s.count(old) == 1, (name, s.count(old))
    d = tempfile.mkdtemp(); os.makedirs(f"{d}/a/{os.path.dirname(f)}"); os.makedirs(f"{d}/b/{os.path.dirname(f)}")
    open(f"{d}/a/{f}", "w").write(s); open(f"{d}/b/{f}", "w").write(s.replace(old, new))
    p = subprocess.run(["diff", "-u", f"a/{f}", f"b/{f}"], cwd=d, capture_output=True, text=True).stdout
    open(f"{R}/vergleich/mutanten/k20/{name}.patch", "w").write(p)
    out.append(f"{name} {mod} {erw}" + (f" {why}" if why else ""))
if not NUR: open(f"{R}/vergleich/mutanten/k20/erwartung.txt", "w").write("# k20-Gegenversuche (N=2000): ReadAirspace, AirspaceWarningCopy/ProtectedAirspaceWarningManager, NOAAUpdater/-Downloader/-Glue\n" + "\n".join(out) + "\n")
print(len(out), "Patches")
