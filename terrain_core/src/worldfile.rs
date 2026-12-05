// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! WorldFile.cpp. Statt `zzip_dir`+Pfad wird der Dateiinhalt übergeben
//! (`None` = Datei fehlt, im Original eine Ausnahme -> ungültige Grenzen).

use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_point::GeoPoint;
use math_core::angle::Angle;

fn is_near_zero(v: f64) -> bool {
    v > -0.01 && v < 0.01
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WorldFileData {
    pub x_scale: f64,
    pub y_rotation: f64,
    pub x_rotation: f64,
    pub y_scale: f64,
    pub x_origin: f64,
    pub y_origin: f64,
}

fn amin(a: Angle, b: Angle) -> Angle {
    if b < a { b } else { a }
}
fn amax(a: Angle, b: Angle) -> Angle {
    if a < b { b } else { a }
}

impl WorldFileData {
    pub fn is_rotated(&self) -> bool {
        !is_near_zero(self.y_rotation) || !is_near_zero(self.x_rotation)
    }

    pub fn to_geo_bounds(&self, width: u32, height: u32) -> GeoBounds {
        let lon_min = Angle::degrees(self.x_origin);
        let lon_max = Angle::degrees(self.x_origin + width as f64 * self.x_scale);
        let lat_min = Angle::degrees(self.y_origin);
        let lat_max = Angle::degrees(self.y_origin + height as f64 * self.y_scale);
        GeoBounds::from_nw_se(
            GeoPoint::new(amin(lon_min, lon_max), amax(lat_min, lat_max)),
            GeoPoint::new(amax(lon_min, lon_max), amin(lat_min, lat_max)),
        )
    }
}

fn is_c_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

fn hex_val(c: u8) -> Option<u32> {
    (c as char).to_digit(16)
}

/// Hex-Gleitkommazahl (nach "0x"), Rundung auf nächste gerade Zahl.
#[allow(clippy::needless_late_init)] // Ablauf wie C++
fn hex_float(mant_digits: &[u8], frac_digits: &[u8], exp2: i64, neg: bool) -> f64 {
    // Mantisse als 64-Bit-Fenster plus Sticky-Bit.
    let mut m: u64 = 0;
    let mut sticky = false;
    let mut e: i64 = exp2;
    let mut started = false;
    for &d in mant_digits {
        let v = hex_val(d).unwrap() as u64;
        if !started && v == 0 {
            continue;
        }
        started = true;
        if m >> 60 == 0 {
            m = (m << 4) | v;
        } else {
            sticky |= v != 0;
            e += 4;
        }
    }
    for &d in frac_digits {
        let v = hex_val(d).unwrap() as u64;
        if !started && v == 0 {
            e -= 4;
            continue;
        }
        started = true;
        if m >> 60 == 0 {
            m = (m << 4) | v;
            e -= 4;
        } else {
            sticky |= v != 0;
        }
    }
    if m == 0 {
        return if neg { -0.0 } else { 0.0 };
    }
    // m * 2^e mit m>0; normalisieren auf Bit 63 gesetzt
    let lz = m.leading_zeros() as i64;
    m <<= lz;
    e -= lz;
    // Wert = m * 2^e, m in [2^63, 2^64); Exponent der führenden Eins: e+63
    let top = e + 63;
    let mut keep: i64 = 53;
    if top < -1022 {
        keep = 53 - (-1022 - top);
    }
    let bits: f64;
    if keep <= 0 {
        // unterhalb der halben kleinsten Denormalzahl oder genau darauf
        let half = keep == 0; // Wert in [2^-1075, 2^-1074)
        let above_half = half && (m << 1 != 0 || sticky);
        bits = if above_half { f64::from_bits(1) } else { 0.0 };
    } else {
        let drop = 64 - keep as u32;
        let mut q = m >> drop;
        let rem = m & ((1u64 << drop) - 1);
        let halfway = 1u64 << (drop - 1);
        if rem > halfway || (rem == halfway && (sticky || q & 1 == 1)) {
            q += 1;
        }
        // Wert = q * 2^(e+drop)
        let ex = e + drop as i64;
        // q <= 2^keep; in f64 exakt darstellbar; mit ldexp-Ersatz skalieren
        let mut v = q as f64;
        let mut s = ex;
        // schrittweise skalieren (exakt, solange Ergebnis normal/denormal exakt trifft)
        while s > 0 {
            let step = s.min(1000);
            v *= f64::from_bits(((1023 + step) as u64) << 52);
            s -= step;
            if v.is_infinite() {
                break;
            }
        }
        while s < 0 {
            let step = (-s).min(1000);
            v *= f64::from_bits(((1023 - step) as u64) << 52);
            s += step;
        }
        bits = v;
    }
    if neg { -bits } else { bits }
}

/// `strtod`-Präfix: Wert und Länge des gelesenen Teils; `None` = keine Umwandlung.
pub fn parse_double_prefix(s: &[u8]) -> Option<(f64, usize)> {
    let mut i = 0;
    while i < s.len() && is_c_space(s[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let lower = |k: usize| s.get(k).map(|c| c.to_ascii_lowercase());
    // inf / infinity
    if lower(i) == Some(b'i') && lower(i + 1) == Some(b'n') && lower(i + 2) == Some(b'f') {
        let mut end = i + 3;
        let rest = b"inity";
        if (0..5).all(|k| lower(end + k) == Some(rest[k])) {
            end += 5;
        }
        return Some((if neg { f64::NEG_INFINITY } else { f64::INFINITY }, end));
    }
    if lower(i) == Some(b'n') && lower(i + 1) == Some(b'a') && lower(i + 2) == Some(b'n') {
        let mut end = i + 3;
        if s.get(end) == Some(&b'(') {
            let mut k = end + 1;
            while k < s.len() && (s[k].is_ascii_alphanumeric() || s[k] == b'_') {
                k += 1;
            }
            if s.get(k) == Some(&b')') {
                end = k + 1;
            }
        }
        return Some((if neg { -f64::NAN } else { f64::NAN }, end));
    }
    // Hex
    if s.get(i) == Some(&b'0') && matches!(s.get(i + 1), Some(b'x') | Some(b'X')) {
        let mut k = i + 2;
        let ms = k;
        while k < s.len() && hex_val(s[k]).is_some() {
            k += 1;
        }
        let mant = &s[ms..k];
        let mut frac: &[u8] = &[];
        let mut kk = k;
        if s.get(kk) == Some(&b'.') {
            let fs = kk + 1;
            let mut f = fs;
            while f < s.len() && hex_val(s[f]).is_some() {
                f += 1;
            }
            if !mant.is_empty() || f > fs {
                frac = &s[fs..f];
                kk = f;
            }
        }
        if !mant.is_empty() || !frac.is_empty() {
            let mut exp2: i64 = 0;
            let mut end = kk;
            if matches!(s.get(end), Some(b'p') | Some(b'P')) {
                let mut q = end + 1;
                let mut eneg = false;
                if matches!(s.get(q), Some(b'+') | Some(b'-')) {
                    eneg = s[q] == b'-';
                    q += 1;
                }
                let ds = q;
                let mut ev: i64 = 0;
                while q < s.len() && s[q].is_ascii_digit() {
                    ev = (ev * 10 + (s[q] - b'0') as i64).min(100_000);
                    q += 1;
                }
                if q > ds {
                    exp2 = if eneg { -ev } else { ev };
                    end = q;
                }
            }
            return Some((hex_float(mant, frac, exp2, neg), end));
        }
        // "0x" ohne Ziffern: nur die "0" wird gelesen
        return Some((if neg { -0.0 } else { 0.0 }, i + 1));
    }
    // Dezimal
    let start = i;
    let mut k = i;
    while k < s.len() && s[k].is_ascii_digit() {
        k += 1;
    }
    let int_digits = k - start;
    let mut frac_digits = 0;
    if s.get(k) == Some(&b'.') {
        let mut f = k + 1;
        while f < s.len() && s[f].is_ascii_digit() {
            f += 1;
        }
        frac_digits = f - (k + 1);
        if int_digits > 0 || frac_digits > 0 {
            k = f;
        }
    }
    if int_digits == 0 && frac_digits == 0 {
        return None;
    }
    let mut end = k;
    if matches!(s.get(end), Some(b'e') | Some(b'E')) {
        let mut q = end + 1;
        if matches!(s.get(q), Some(b'+') | Some(b'-')) {
            q += 1;
        }
        let ds = q;
        while q < s.len() && s[q].is_ascii_digit() {
            q += 1;
        }
        if q > ds {
            end = q;
        }
    }
    let text = std::str::from_utf8(&s[start..end]).ok()?;
    let v: f64 = text.parse().ok()?;
    Some((if neg { -v } else { v }, end))
}

/// Zeilenleser wie `BufferedReader::ReadLine`.
struct LineReader<'a> {
    buf: &'a [u8],
}

impl<'a> LineReader<'a> {
    fn read_line(&mut self) -> Option<&'a [u8]> {
        if self.buf.is_empty() {
            return None;
        }
        let line;
        if let Some(p) = self.buf.iter().position(|&c| c == b'\n') {
            let mut l = &self.buf[..p];
            if !l.is_empty() && l[l.len() - 1] == b'\r' {
                l = &l[..l.len() - 1];
            }
            line = l;
            self.buf = &self.buf[p + 1..];
        } else {
            line = self.buf;
            self.buf = &[];
        }
        // C-String: bei NUL endet die Zeile
        let n = line.iter().position(|&c| c == 0).unwrap_or(line.len());
        Some(&line[..n])
    }
}

fn read_value(r: &mut LineReader) -> Option<f64> {
    let line = r.read_line()?;
    parse_double_prefix(line).map(|(v, _)| v)
}

pub fn read_world_file(content: &[u8]) -> Option<WorldFileData> {
    let mut r = LineReader { buf: content };
    Some(WorldFileData {
        x_scale: read_value(&mut r)?,
        y_rotation: read_value(&mut r)?,
        x_rotation: read_value(&mut r)?,
        y_scale: read_value(&mut r)?,
        x_origin: read_value(&mut r)?,
        y_origin: read_value(&mut r)?,
    })
}

pub fn load_world_file(content: Option<&[u8]>, width: u32, height: u32) -> GeoBounds {
    let data = match content.and_then(read_world_file) {
        Some(d) => d,
        None => return GeoBounds::invalid(),
    };
    if data.is_rotated() {
        return GeoBounds::invalid();
    }
    data.to_geo_bounds(width, height)
}
