// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// util/UTF8.cpp: ValidateUTF8 (const char*-Fassung, NUL-terminiert) und util/StringStrip.cxx: StripLeft.

fn is_ascii(ch: u8) -> bool {
    ch < 0x80
}
fn is_continuation(ch: u8) -> bool {
    (ch & 0xc0) == 0x80
}

/// ValidateUTF8(const char *p): p ohne abschließendes NUL; ein NUL als Folgebyte macht den String ungültig
pub fn validate_utf8(p: &[u8]) -> bool {
    let at = |i: usize| -> u8 { *p.get(i).unwrap_or(&0) };
    let mut i = 0usize;
    while i < p.len() && p[i] != 0 {
        let ch = p[i];
        if is_ascii(ch) {
            i += 1;
            continue;
        }
        if is_continuation(ch) {
            return false;
        }
        let n = if (ch & 0xe0) == 0xc0 {
            1
        } else if (ch & 0xf0) == 0xe0 {
            2
        } else if (ch & 0xf8) == 0xf0 {
            3
        } else if (ch & 0xfc) == 0xf8 {
            4
        } else if (ch & 0xfe) == 0xfc {
            5
        } else {
            return false;
        };
        for _ in 0..n {
            i += 1;
            if !is_continuation(at(i)) {
                return false;
            }
        }
        i += 1;
    }
    true
}

/// StripLeft(const char *p): überspringt Zeichen 1..=0x20 (kein NUL)
pub fn strip_left(p: &[u8]) -> &[u8] {
    let mut i = 0usize;
    while i < p.len() && p[i] > 0 && p[i] <= 0x20 {
        i += 1;
    }
    &p[i..]
}
