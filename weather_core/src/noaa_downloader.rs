// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/NOAADownloader.cpp: Antwortparser für METAR/TAF-Rohtext (Zeitstempelzeile, Textteile) und URL-Bau.
//! Der HTTP-Abruf bleibt draußen: der Treiber liefert den Antworttext als Bytes. Der Text wird wie im Original
//! als beschreibbarer C-String mit NUL am Ende behandelt (`*ob = 0` usw. verändern den Puffer).
//! Die Uhr wird als Unix-Zeit hineingereicht (Original: `BrokenDateTime::NowUTC()`).

use crate::metar::{Metar, Taf};
use basis_core::calendar::days_from_civil;
use basis_core::BrokenDateTime;

/// URL-Puffer `char url[256]` des Originals (snprintf kürzt auf 255 Bytes)
const URL_MAX: usize = 255;

/// snprintf("%s") in char[256]: der Parameter ist ein C-String, das Ergebnis wird auf 255 Bytes gekürzt
fn url_mit(prefix: &[u8], code: &[u8], suffix: &[u8]) -> Vec<u8> {
    let n = code.iter().position(|&b| b == 0).unwrap_or(code.len());
    let mut v = prefix.to_vec();
    v.extend_from_slice(&code[..n]);
    v.extend_from_slice(suffix);
    v.truncate(URL_MAX);
    // ein NUL im Text beendet den C-String (nur über das Präfix möglich, hier nie)
    v
}

/// URL von DownloadMETAR
pub fn metar_url(code: &[u8]) -> Vec<u8> {
    url_mit(b"https://tgftp.nws.noaa.gov/data/observations/metar/decoded/", code, b".TXT")
}

/// URL von DownloadTAF
pub fn taf_url(code: &[u8]) -> Vec<u8> {
    url_mit(b"https://tgftp.nws.noaa.gov/data/forecasts/taf/stations/", code, b".TXT")
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// strtoul(buffer + pos, &p_end, 10): liefert (Wert, Endposition). Ohne Ziffern ist die Endposition der Anfang.
fn strtoul10(buf: &[u8], pos: usize) -> (u64, usize) {
    let mut i = pos;
    while is_space(buf[i]) {
        i += 1;
    }
    let mut neg = false;
    if buf[i] == b'+' || buf[i] == b'-' {
        neg = buf[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut v: u64 = 0;
    let mut over = false;
    while buf[i].is_ascii_digit() {
        let d = (buf[i] - b'0') as u64;
        match v.checked_mul(10).and_then(|x| x.checked_add(d)) {
            Some(x) => v = x,
            None => over = true,
        }
        i += 1;
    }
    if i == start {
        return (0, pos);
    }
    if over {
        return (u64::MAX, i);
    }
    (if neg { v.wrapping_neg() } else { v }, i)
}

fn leer_dt() -> BrokenDateTime {
    let mut d = BrokenDateTime::from_unix_time(0);
    d.date.day_of_week = 0;
    d
}

/// NOAADownloader::ParseDateTime("Y/M/D h:m"): liefert die Position hinter dem Text, bei Fehler `pos`
pub fn parse_date_time(buf: &[u8], pos: usize, dest: &mut BrokenDateTime) -> usize {
    let mut dt = leer_dt();
    let (t, e) = strtoul10(buf, pos);
    if e == pos || buf[e] != b'/' {
        return pos;
    }
    dt.date.year = t as u16;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e || buf[e] != b'/' {
        return pos;
    }
    dt.date.month = t as u8;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e || buf[e] != b' ' {
        return pos;
    }
    dt.date.day = t as u8;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e || buf[e] != b':' {
        return pos;
    }
    dt.time.hour = t as u8;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e {
        return pos;
    }
    dt.time.minute = t as u8;
    dt.time.second = 0;
    *dest = dt;
    e
}

/// NOAADownloader::ParseDecodedDateTime("YYYY.MM.DD HHMM")
pub fn parse_decoded_date_time(buf: &[u8], pos: usize, dest: &mut BrokenDateTime) -> bool {
    let mut dt = leer_dt();
    let (t, e) = strtoul10(buf, pos);
    if e == pos || buf[e] != b'.' {
        return false;
    }
    dt.date.year = t as u16;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e || buf[e] != b'.' {
        return false;
    }
    dt.date.month = t as u8;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e || buf[e] != b' ' {
        return false;
    }
    dt.date.day = t as u8;
    let p = e + 1;
    let (t, e) = strtoul10(buf, p);
    if p == e {
        return false;
    }
    dt.time.second = 0;
    let minute = t % 100;
    dt.time.minute = minute as u8;
    dt.time.hour = ((t.wrapping_sub(minute)) / 100) as u8;
    *dest = dt;
    true
}

/// timegm(): die Felder werden linear normalisiert (Monat 13 = Januar des Folgejahres, Tag 0 = Vortag usw.)
pub fn timegm(dt: &BrokenDateTime) -> i64 {
    let m0 = dt.date.month as i64 - 1;
    let y = dt.date.year as i64 + m0.div_euclid(12);
    let m = m0.rem_euclid(12) + 1;
    let days = days_from_civil(y, m, 1) + (dt.date.day as i64 - 1);
    days * 86400 + dt.time.hour as i64 * 3600 + dt.time.minute as i64 * 60 + dt.time.second as i64
}

/// Alter in Sekunden: `NowUTC() - last_update`
fn alter(now_unix: i64, last: &BrokenDateTime) -> i64 {
    timegm(&BrokenDateTime::from_unix_time(now_unix)) - timegm(last)
}

/// StripRight(char *): strlen, dann Zeichen <= 0x20 (und NUL) am Ende entfernen
fn strip_right_cstr(buf: &mut [u8]) {
    let mut n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    while n > 0 && buf[n - 1] <= 0x20 {
        n -= 1;
    }
    // der Puffer enthält ein NUL (Aufrufer hängt es an), also ist n < buf.len()
    buf[n] = 0;
}

/// C-String ab `pos` (bis zum ersten NUL)
fn cstr_ab(buf: &[u8], pos: usize) -> &[u8] {
    let rest = &buf[pos..];
    let n = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
    &rest[..n]
}

/// strstr(buf + pos, nadel): Position des ersten Treffers vor dem ersten NUL
fn strstr(buf: &[u8], pos: usize, nadel: &[u8]) -> Option<usize> {
    let h = cstr_ab(buf, pos);
    h.windows(nadel.len()).position(|w| w == nadel).map(|i| pos + i)
}

/// Rest von DownloadMETAR nach dem Abruf: wertet die Antwort `body` aus
pub fn parse_metar_response(body: &[u8], now_unix: i64) -> Result<Metar, &'static str> {
    let mut buf = body.to_vec();
    buf.push(0);
    let mut p = 0usize;
    while buf[p] != b'\n' && buf[p] != 0 {
        p += 1;
    }
    if buf[p] == 0 {
        return Err("Malformed METAR text");
    }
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
    if alter(now_unix, &metar.last_update) > 24 * 3600 {
        return Err("METAR is too old");
    }
    let Some(mut ob) = strstr(&buf, p, b"\nob:") else {
        return Err("Malformed METAR text");
    };
    buf[ob] = 0;
    ob += 4;
    while buf[ob] == b' ' && buf[ob] != 0 {
        ob += 1;
    }
    p = ob;
    while buf[p] != b'\n' && buf[p] != b'\r' && buf[p] != 0 {
        p += 1;
    }
    if buf[p] != 0 {
        buf[p] = 0;
    }
    let content = cstr_ab(&buf, ob).to_vec();
    metar.content.set_ascii(&content);
    // decoded.SetASCII(response.body): der ganze std::string (mit den geschriebenen NUL)
    metar.decoded.set_ascii(&buf[..buf.len() - 1]);
    let mut c = metar.content;
    let mut dcd = metar.decoded;
    strip_right_buf(&mut c);
    strip_right_buf(&mut dcd);
    metar.content = c;
    metar.decoded = dcd;
    Ok(metar)
}

fn strip_right_buf<const N: usize>(s: &mut crate::static_string::StaticString<N>) {
    let mut v = s.c_str().to_vec();
    v.push(0);
    strip_right_cstr(&mut v);
    let n = v.iter().position(|&b| b == 0).unwrap_or(v.len());
    s.assign(&v[..n]);
}

/// Rest von DownloadTAF nach dem Abruf
pub fn parse_taf_response(body: &[u8], now_unix: i64) -> Result<Taf, &'static str> {
    // response.body.c_str(): am ersten NUL ist Schluss
    let mut buf = cstr_ab(body, 0).to_vec();
    buf.push(0);
    let mut taf = Taf::default();
    let mut p = 0usize;
    let q = parse_date_time(&buf, p, &mut taf.last_update);
    if q == p {
        return Err("Malformed TAF time stamp");
    }
    p = q;
    if alter(now_unix, &taf.last_update) > 48 * 3600 {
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
    let rest = cstr_ab(&buf, p).to_vec();
    taf.content.set_ascii(&rest);
    let mut c = taf.content;
    strip_right_buf(&mut c);
    taf.content = c;
    Ok(taf)
}
