// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/UTF8.cpp: vollständig (ValidateUTF8, SequenceLengthUTF8, Latin1ToUTF8, UnicodeToUTF8, LengthUTF8,
//! CropIncompleteUTF8, TruncateStringUTF8, CopyTruncateStringUTF8, NextUTF8).
//! C-String-Varianten lesen hinter dem Slice-Ende als NUL (siehe `cstr::at`).
//! NICHT übersetzt: UTF8ToWide (nur _WIN32).

use crate::cstr::at;

#[inline]
pub fn is_ascii(ch: u8) -> bool {
    ch < 0x80
}
fn is_leading1(ch: u8) -> bool { (ch & 0xe0) == 0xc0 }
fn is_leading2(ch: u8) -> bool { (ch & 0xf0) == 0xe0 }
fn is_leading3(ch: u8) -> bool { (ch & 0xf8) == 0xf0 }
fn is_leading4(ch: u8) -> bool { (ch & 0xfc) == 0xf8 }
fn is_leading5(ch: u8) -> bool { (ch & 0xfe) == 0xfc }
fn make_leading1(v: u8) -> u8 { 0xc0 | v }
fn make_leading2(v: u8) -> u8 { 0xe0 | v }
fn make_leading3(v: u8) -> u8 { 0xf0 | v }
fn make_leading4(v: u8) -> u8 { 0xf8 | v }
fn make_leading5(v: u8) -> u8 { 0xfc | v }
pub fn is_continuation(ch: u8) -> bool { (ch & 0xc0) == 0x80 }
fn make_continuation(v: u8) -> u8 { 0x80 | (v & 0x3f) }

/// Anzahl der Fortsetzungsbytes zu einem Anfangsbyte (None = kein Anfangsbyte)
fn continuations(ch: u8) -> Option<usize> {
    if is_leading1(ch) { Some(1) }
    else if is_leading2(ch) { Some(2) }
    else if is_leading3(ch) { Some(3) }
    else if is_leading4(ch) { Some(4) }
    else if is_leading5(ch) { Some(5) }
    else { None }
}

/// ValidateUTF8(const char *p): C-String (endet an NUL)
pub fn validate_utf8_cstr(b: &[u8]) -> bool {
    let mut p = 0usize;
    while at(b, p) != 0 {
        let ch = b[p];
        if is_ascii(ch) {
            p += 1;
            continue;
        }
        if is_continuation(ch) {
            return false;
        }
        match continuations(ch) {
            None => return false,
            Some(n) => {
                for _ in 0..n {
                    p += 1;
                    if !is_continuation(at(b, p)) {
                        return false;
                    }
                }
            }
        }
        p += 1;
    }
    true
}

/// ValidateUTF8(std::string_view p): beliebige Bytes inkl. NUL
pub fn validate_utf8(b: &[u8]) -> bool {
    let mut p = 0usize;
    while p < b.len() {
        let ch = b[p];
        p += 1;
        if is_ascii(ch) {
            continue;
        }
        if is_continuation(ch) {
            return false;
        }
        match continuations(ch) {
            None => return false,
            Some(n) => {
                if b.len() - p < n {
                    return false;
                }
                for _ in 0..n {
                    if !is_continuation(b[p]) {
                        return false;
                    }
                    p += 1;
                }
            }
        }
    }
    true
}

/// SequenceLengthUTF8(char ch)
pub fn sequence_length_utf8_char(ch: u8) -> usize {
    if is_ascii(ch) { 1 } else { continuations(ch).map_or(0, |n| n + 1) }
}

/// SequenceLengthUTF8(const char *p): prüft zusätzlich die Fortsetzungsbytes (0 = ungültig)
#[allow(clippy::collapsible_match)] // Struktur 1:1 zu C++
pub fn sequence_length_utf8(b: &[u8]) -> usize {
    let ch = at(b, 0);
    if is_ascii(ch) {
        return 1;
    }
    match continuations(ch) {
        None => 0,
        Some(n) => {
            if (1..=n).all(|i| is_continuation(at(b, i))) { n + 1 } else { 0 }
        }
    }
}

/// Latin1ToUTF8(unsigned char ch, char *buffer): hängt die Bytes an `out`
pub fn latin1_to_utf8_char(ch: u8, out: &mut Vec<u8>) {
    if is_ascii(ch) {
        out.push(ch);
    } else {
        out.push(make_leading1(ch >> 6));
        out.push(make_continuation(ch));
    }
}

/// Ergebnis der Latin1ToUTF8-Varianten mit Puffer
#[derive(Debug, PartialEq, Eq)]
pub enum Latin1Result {
    /// reines ASCII: die Eingabe selbst wird zurückgegeben
    Source,
    /// Ergebnis steht im Puffer (Länge ohne NUL)
    Buffer(usize),
    /// Puffer zu klein (nullptr bzw. leere Sicht)
    TooSmall,
}

/// Latin1ToUTF8(const char *src, std::span<char> buffer)
pub fn latin1_to_utf8_cstr(src: &[u8], buffer: &mut [u8]) -> Latin1Result {
    let mut p = 0usize;
    while at(src, p) != 0 && is_ascii(src[p]) {
        p += 1;
    }
    if at(src, p) == 0 {
        return Latin1Result::Source;
    }
    let size = buffer.len();
    if p >= size {
        return Latin1Result::TooSmall;
    }
    buffer[..p].copy_from_slice(&src[..p]);
    let mut q = p;
    while at(src, p) != 0 {
        let ch = src[p];
        p += 1;
        if is_ascii(ch) {
            buffer[q] = ch;
            q += 1;
            if q >= size {
                return Latin1Result::TooSmall;
            }
        } else {
            if q + 2 >= size {
                return Latin1Result::TooSmall;
            }
            buffer[q] = make_leading1(ch >> 6);
            buffer[q + 1] = make_continuation(ch);
            q += 2;
        }
    }
    buffer[q] = 0;
    Latin1Result::Buffer(q)
}

/// Latin1ToUTF8(std::string_view src, std::span<char> buffer)
pub fn latin1_to_utf8_view(src: &[u8], buffer: &mut [u8]) -> Latin1Result {
    let first = match src.iter().position(|&c| !is_ascii(c)) {
        None => return Latin1Result::Source,
        Some(i) => i,
    };
    let size = buffer.len();
    if first > size {
        return Latin1Result::TooSmall;
    }
    buffer[..first].copy_from_slice(&src[..first]);
    let mut q = first;
    let mut p = first;
    while p < src.len() {
        let ch = src[p];
        p += 1;
        if is_ascii(ch) {
            // q < size ist hier gesichert (siehe Original: Prüfung nach dem Schreiben)
            buffer[q] = ch;
            q += 1;
            if q >= size {
                return Latin1Result::TooSmall;
            }
        } else {
            if q + 2 >= size {
                return Latin1Result::TooSmall;
            }
            buffer[q] = make_leading1(ch >> 6);
            buffer[q + 1] = make_continuation(ch);
            q += 2;
        }
    }
    Latin1Result::Buffer(q)
}

/// UnicodeToUTF8(unsigned ch, char *q): hängt an `out`; ch >= 0x80000000 schreibt nichts
pub fn unicode_to_utf8(ch: u32, out: &mut Vec<u8>) {
    if ch < 0x80 {
        out.push(ch as u8);
    } else if ch < 0x800 {
        out.push(make_leading1((ch >> 6) as u8));
        out.push(make_continuation(ch as u8));
    } else if ch < 0x10000 {
        out.push(make_leading2((ch >> 12) as u8));
        out.push(make_continuation((ch >> 6) as u8));
        out.push(make_continuation(ch as u8));
    } else if ch < 0x200000 {
        out.push(make_leading3((ch >> 18) as u8));
        out.push(make_continuation((ch >> 12) as u8));
        out.push(make_continuation((ch >> 6) as u8));
        out.push(make_continuation(ch as u8));
    } else if ch < 0x4000000 {
        out.push(make_leading4((ch >> 24) as u8));
        out.push(make_continuation((ch >> 18) as u8));
        out.push(make_continuation((ch >> 12) as u8));
        out.push(make_continuation((ch >> 6) as u8));
        out.push(make_continuation(ch as u8));
    } else if ch < 0x80000000 {
        out.push(make_leading5((ch >> 30) as u8));
        out.push(make_continuation((ch >> 24) as u8));
        out.push(make_continuation((ch >> 18) as u8));
        out.push(make_continuation((ch >> 12) as u8));
        out.push(make_continuation((ch >> 6) as u8));
        out.push(make_continuation(ch as u8));
    }
}

/// LengthUTF8: zählt die Bytes, die keine Fortsetzung sind (bis NUL)
pub fn length_utf8(b: &[u8]) -> usize {
    crate::cstr::c_str(b).iter().filter(|&&c| !is_continuation(c)).count()
}

/// CropIncompleteUTF8(char *p): schneidet eine angeschnittene letzte Sequenz ab, liefert die neue Endposition
/// (Position des NUL). Wie im Original nur für ansonsten gültiges UTF-8 gedacht.
pub fn crop_incomplete_utf8(p: &mut [u8]) -> usize {
    let end = p.iter().position(|&c| c == 0).unwrap_or(p.len());
    if end == 0 {
        return end;
    }
    let last = end - 1;
    if !is_continuation(p[last]) {
        let mut result = end;
        if !is_ascii(p[last]) {
            p[last] = 0;
            result = last;
        }
        return result;
    }
    // FindLeading
    let mut i = last;
    loop {
        if i == 0 {
            break;
        }
        i -= 1;
        if !is_continuation(p[i]) {
            break;
        }
    }
    let leading = i;
    let n_cont = last - leading;
    let expected = continuations(p[leading]).unwrap_or(0);
    let mut result = end;
    if n_cont < expected {
        p[leading] = 0;
        result = leading;
    }
    result
}

/// TruncateStringUTF8(std::string_view s, size_t max_chars)
pub fn truncate_string_utf8_view(s: &[u8], max_chars: usize) -> usize {
    let mut result = 0usize;
    let mut pos = 0usize;
    let mut max_chars = max_chars;
    while pos < s.len() && max_chars > 0 {
        let sequence = sequence_length_utf8_char(s[pos]);
        if sequence > s.len() - pos {
            break;
        }
        result += sequence;
        pos += sequence;
        max_chars -= 1;
    }
    result
}

/// TruncateStringUTF8(const char *p, size_t max_chars, size_t max_bytes); `p` muss gültiges UTF-8 sein
pub fn truncate_string_utf8(p: &[u8], max_chars: usize, max_bytes: usize) -> usize {
    let mut result = 0usize;
    let mut pos = 0usize;
    let (mut max_chars, mut max_bytes) = (max_chars, max_bytes);
    while max_chars > 0 && at(p, pos) != 0 {
        let sequence = sequence_length_utf8_char(p[pos]);
        if sequence > max_bytes {
            break;
        }
        result += sequence;
        max_bytes -= sequence;
        pos += sequence;
        max_chars -= 1;
    }
    result
}

/// CopyTruncateStringUTF8(span dest, const char *src, size_t truncate): liefert die Position des NUL in dest
pub fn copy_truncate_string_utf8(dest: &mut [u8], src: &[u8], truncate: usize) -> usize {
    let copy = truncate_string_utf8(src, truncate, dest.len() - 1);
    dest[..copy].copy_from_slice(&src[..copy]);
    dest[copy] = 0;
    copy
}

/// NextUTF8(const char *p): (Zeichen, Position danach) oder None am Ende (nullptr). Nur für gültige Eingabe.
pub fn next_utf8(b: &[u8]) -> Option<(u32, usize)> {
    let a = at(b, 0);
    if a == 0 {
        return None;
    }
    if is_ascii(a) {
        return Some((a as u32, 1));
    }
    let n = continuations(a)?;
    let lead_mask: u32 = match n { 1 => 0x1f, 2 => 0xf, 3 => 0x7, 4 => 0x3, _ => 0x1 };
    let mut v = (a as u32) & lead_mask;
    for i in 1..=n {
        v = (v << 6) | ((at(b, i) as u32) & 0x3f);
    }
    Some((v, n + 1))
}
