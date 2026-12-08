// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/NOAAUpdater.cpp, NOAADownloader.cpp (Textauswertung der Antworten) und NOAAGlue.cpp
//! (NOAAStore::LoadFromString/LoadFromProfile/SaveToProfile).
//!
//! Anders als im Original gibt es keinen Netzabruf (curl/Co::Task): der Aufrufer liefert den Text der
//! Antwort über [`NoaaFetcher`] (`None` = Abruf fehlgeschlagen, im Original eine Ausnahme). Die
//! Wanduhr `NowUTC()` ist der Parameter `now` (Unix-Sekunden). `Profile::Get/Set` entfällt: die
//! Stationsliste kommt als Text hinein bzw. heraus. Fehler werden wie im Original nur verworfen
//! (dort `LogError`), sie bestimmen nur den Rückgabewert.

use crate::metar::{Metar, Taf};
use crate::metar_parser;
use crate::noaa_store::{Item, NoaaStore};
use basis_core::calendar::days_from_civil;
use basis_core::{BrokenDate, BrokenDateTime, BrokenTime};

/// Quelle der Antworttexte (ersetzt CoGet/CurlEasy)
pub trait NoaaFetcher {
    /// Text der decoded-METAR-Datei zu `code` oder `None` bei Abruffehler
    fn get_metar(&mut self, code: &[u8]) -> Option<Vec<u8>>;
    /// Text der TAF-Datei zu `code` oder `None` bei Abruffehler
    fn get_taf(&mut self, code: &[u8]) -> Option<Vec<u8>>;
}

const MAX_U64: u64 = u64::MAX;

fn is_c_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// strtoul(buf + pos, &end, 10): (Wert, Ende); ohne Ziffern ist Ende == pos.
/// Der Puffer muss mit NUL enden.
fn strtoul(buf: &[u8], pos: usize) -> (u64, usize) {
    let mut i = pos;
    while is_c_space(buf[i]) {
        i += 1;
    }
    let mut neg = false;
    if buf[i] == b'+' || buf[i] == b'-' {
        neg = buf[i] == b'-';
        i += 1;
    }
    let digits = i;
    let mut v: u64 = 0;
    let mut over = false;
    while buf[i].is_ascii_digit() {
        let d = (buf[i] - b'0') as u64;
        match v.checked_mul(10).and_then(|x| x.checked_add(d)) {
            Some(n) => v = n,
            None => over = true,
        }
        i += 1;
    }
    if i == digits {
        return (0, pos);
    }
    if over {
        return (MAX_U64, i);
    }
    (if neg { v.wrapping_neg() } else { v }, i)
}

fn blank_dt() -> BrokenDateTime {
    BrokenDateTime {
        date: BrokenDate { year: 0, month: 0, day: 0, day_of_week: 0 },
        time: BrokenTime { hour: 0, minute: 0, second: 0 },
    }
}

/// NOAADownloader::ParseDateTime ("Jahr/Monat/Tag Stunde:Minute"); liefert das Ende des Gelesenen
/// oder `pos` bei Fehlschlag (dann bleibt `dest` unberührt)
fn parse_date_time(buf: &[u8], pos: usize, dest: &mut BrokenDateTime) -> usize {
    let mut dt = blank_dt();
    let (t, e) = strtoul(buf, pos);
    if e == pos || buf[e] != b'/' {
        return pos;
    }
    dt.date.year = t as u16;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p || buf[e] != b'/' {
        return pos;
    }
    dt.date.month = t as u8;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p || buf[e] != b' ' {
        return pos;
    }
    dt.date.day = t as u8;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p || buf[e] != b':' {
        return pos;
    }
    dt.time.hour = t as u8;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p {
        return pos;
    }
    dt.time.minute = t as u8;
    dt.time.second = 0;
    *dest = dt;
    e
}

/// NOAADownloader::ParseDecodedDateTime ("Jahr.Monat.Tag HHMM")
fn parse_decoded_date_time(buf: &[u8], pos: usize, dest: &mut BrokenDateTime) -> bool {
    let mut dt = blank_dt();
    let (t, e) = strtoul(buf, pos);
    if e == pos || buf[e] != b'.' {
        return false;
    }
    dt.date.year = t as u16;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p || buf[e] != b'.' {
        return false;
    }
    dt.date.month = t as u8;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p || buf[e] != b' ' {
        return false;
    }
    dt.date.day = t as u8;
    let p = e + 1;
    let (t, e) = strtoul(buf, p);
    if e == p {
        return false;
    }
    dt.time.second = 0;
    let minute = t % 100;
    dt.time.minute = minute as u8;
    dt.time.hour = (t.wrapping_sub(minute) / 100) as u8;
    *dest = dt;
    true
}

/// Sekunden seit 1970 wie `timegm()` für das (auch unplausible) Datum: Monate/Tage/Stunden außerhalb
/// des Bereichs werden mathematisch übernommen (BrokenDateTime::ToTimePoint)
fn gm_seconds(dt: &BrokenDateTime) -> i64 {
    let m0 = dt.date.month as i64 - 1;
    let y = dt.date.year as i64 + m0.div_euclid(12);
    let m = m0.rem_euclid(12) + 1;
    let days = days_from_civil(y, m, 1) + (dt.date.day as i64 - 1);
    days * 86400 + dt.time.hour as i64 * 3600 + dt.time.minute as i64 * 60 + dt.time.second as i64
}

/// Länge bis zum ersten NUL
fn c_len(buf: &[u8], pos: usize) -> usize {
    buf[pos..].iter().position(|&b| b == 0).unwrap_or(buf.len() - pos)
}

/// StripRight(char *): am Zeilenende alle Zeichen <= 0x20 (auch NUL) entfernen
fn strip_right<const N: usize>(s: &mut crate::static_string::StaticString<N>) {
    let cur = s.c_str().to_vec();
    let mut n = cur.len();
    while n > 0 && cur[n - 1] <= 0x20 {
        n -= 1;
    }
    s.set_ascii(&cur[..n]);
}

/// NOAADownloader::DownloadMETAR ab dem Antworttext; `Err` entspricht einer geworfenen Ausnahme
pub fn parse_metar_response(body: &[u8], now: i64) -> Result<Metar, &'static str> {
    // std::string::data(): Text + abschließendes NUL; die Länge des Strings bleibt `body.len()`
    let mut buf = body.to_vec();
    buf.push(0);
    let mut p = 0;
    // bis zum Zeilenvorschub
    while buf[p] != b'\n' && buf[p] != 0 {
        p += 1;
    }
    if buf[p] == 0 {
        return Err("Malformed METAR text");
    }
    // bis zum Schrägstrich
    while buf[p] != b'/' && buf[p] != 0 {
        p += 1;
    }
    if buf[p] == 0 {
        return Err("Malformed METAR text");
    }
    p += 1;

    let mut metar = Metar::default();
    if buf[p] == 0 || !parse_decoded_date_time(&buf, p, &mut metar.last_update) {
        return Err("Malformed METAR time stamp");
    }
    if now - gm_seconds(&metar.last_update) > 24 * 3600 {
        return Err("METAR is too old");
    }

    // "\nob:" suchen (strstr: nur bis zum ersten NUL)
    let hay_end = p + c_len(&buf, p);
    let needle = b"\nob:";
    let ob_pos = match buf[p..hay_end].windows(4).position(|w| w == needle) {
        Some(k) => p + k,
        None => return Err("Malformed METAR text"),
    };
    buf[ob_pos] = 0;
    let mut ob = ob_pos + 4;
    while buf[ob] == b' ' {
        ob += 1;
    }
    let mut q = ob;
    while buf[q] != b'\n' && buf[q] != b'\r' && buf[q] != 0 {
        q += 1;
    }
    if buf[q] != 0 {
        buf[q] = 0;
    }
    let n = c_len(&buf, ob);
    metar.content.set_ascii(&buf[ob..ob + n]);
    // SetASCII(std::string): der ganze (geänderte) Text, nicht nur bis zum ersten NUL
    metar.decoded.set_ascii(&buf[..body.len()]);
    strip_right(&mut metar.content);
    strip_right(&mut metar.decoded);
    Ok(metar)
}

/// NOAADownloader::DownloadTAF ab dem Antworttext
pub fn parse_taf_response(body: &[u8], now: i64) -> Result<Taf, &'static str> {
    let mut buf = body.to_vec();
    buf.push(0);
    let mut taf = Taf::default();
    let q = parse_date_time(&buf, 0, &mut taf.last_update);
    if q == 0 {
        return Err("Malformed TAF time stamp");
    }
    let mut p = q;
    if now - gm_seconds(&taf.last_update) > 2 * 24 * 3600 {
        return Err("TAF is too old");
    }
    while buf[p] != b'\n' && buf[p] != 0 {
        p += 1;
    }
    if buf[p] == 0 {
        return Err("Malformed TAF text");
    }
    p += 1;
    if buf[p] == 0 {
        return Err("Malformed TAF text");
    }
    let n = c_len(&buf, p);
    taf.content.set_ascii(&buf[p..p + n]);
    strip_right(&mut taf.content);
    Ok(taf)
}

/// NOAAUpdater::Update(Item&): METAR und TAF holen; `true` nur, wenn beide gelungen sind
pub fn update_item<F: NoaaFetcher>(item: &mut Item, fetcher: &mut F, now: i64) -> bool {
    let mut metar_downloaded = false;
    let mut taf_downloaded = false;
    let code = item.get_code_t().to_vec();

    if let Some(body) = fetcher.get_metar(&code)
        && let Ok(m) = parse_metar_response(&body, now)
    {
        item.metar = m;
        item.metar_available = true;
        metar_downloaded = true;
        if metar_parser::parse(&item.metar, &mut item.parsed_metar) {
            item.parsed_metar_available = true;
        }
    }
    if let Some(body) = fetcher.get_taf(&code)
        && let Ok(t) = parse_taf_response(&body, now)
    {
        item.taf = t;
        item.taf_available = true;
        taf_downloaded = true;
    }
    metar_downloaded && taf_downloaded
}

/// NOAAUpdater::Update(NOAAStore&): alle Stationen aktualisieren; `true` nur, wenn alle gelungen sind
pub fn update_store<F: NoaaFetcher>(store: &mut NoaaStore, fetcher: &mut F, now: i64) -> bool {
    let mut result = true;
    for i in store.stations.iter_mut() {
        result = update_item(i, fetcher, now) && result;
    }
    result
}

impl NoaaStore {
    /// NOAAStore::LoadFromString: kommagetrennte Codes (nur genau vier gültige Zeichen), liefert immer `true`
    pub fn load_from_string(&mut self, string: &[u8]) -> bool {
        let n = string.iter().position(|&b| b == 0).unwrap_or(string.len());
        let s = &string[..n];
        let mut start = Some(0usize);
        while let Some(st) = start {
            if st >= s.len() {
                break;
            }
            let rest = &s[st..];
            let next = rest.iter().position(|&b| b == b',');
            let hit = match next {
                Some(k) => k == 4,
                None => rest.len() == 4,
            };
            if hit {
                let mut code = [0u8; 5];
                code[..4].copy_from_slice(&rest[..4]);
                if NoaaStore::is_valid_code(&code) {
                    self.add_station(&code);
                }
            }
            start = next.map(|k| st + k + 1);
        }
        true
    }

    /// NOAAStore::LoadFromProfile: `stations` ist der Profilwert (`None` = fehlt)
    pub fn load_from_profile(&mut self, stations: Option<&[u8]>) -> bool {
        match stations {
            None => false,
            Some(s) => self.load_from_string(s),
        }
    }

    /// NOAAStore::SaveToProfile: der Wert, der unter `WeatherStations` gespeichert wird
    pub fn save_to_profile(&self) -> Vec<u8> {
        let mut buffer = Vec::new();
        for i in &self.stations {
            buffer.extend_from_slice(i.get_code_t());
            buffer.push(b',');
        }
        buffer
    }
}
