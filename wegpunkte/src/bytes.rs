// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Kleine util-Teile auf Bytes: NumberParser (ParseInteger = std::from_chars), StringCompare,
//! StringStrip, StringSplit, ParseDecimal.

/// std::from_chars für unsigned (Basis 10) mit `ptr == last`: nur Ziffern, mindestens eine, kein Überlauf
pub fn parse_unsigned(s: &[u8]) -> Option<u32> {
    if s.is_empty() {
        return None;
    }
    let mut v: u32 = 0;
    for &c in s {
        if !c.is_ascii_digit() {
            return None;
        }
        v = v.checked_mul(10)?.checked_add((c - b'0') as u32)?;
    }
    Some(v)
}

/// `ParseIntegerTo(src, unsigned &value)`: std::from_chars schreibt `value` auch dann, wenn
/// hinter den Ziffern Reste stehen (Rückgabe false, Wert trotzdem gesetzt); ohne Ziffer
/// oder bei Überlauf bleibt `value` unverändert.
pub fn parse_unsigned_to_prefix(s: &[u8], value: &mut u32) {
    let n = s.iter().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 {
        return;
    }
    if let Some(v) = parse_unsigned(&s[..n]) {
        *value = v;
    }
}

/// std::from_chars für int (Basis 10): optionales '-', kein '+'
pub fn parse_int(s: &[u8]) -> Option<i32> {
    let (neg, digits) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() {
        return None;
    }
    let mut v: i64 = 0;
    for &c in digits {
        if !c.is_ascii_digit() {
            return None;
        }
        v = v * 10 + (c - b'0') as i64;
        if v > 1i64 << 32 {
            return None;
        }
    }
    let v = if neg { -v } else { v };
    if v < i32::MIN as i64 || v > i32::MAX as i64 { None } else { Some(v as i32) }
}

/// ParseDecimal(std::string_view): Bytes, die kein gültiges UTF-8 sind, enthalten ein Nicht-Ziffer-Byte
pub fn parse_decimal(s: &[u8]) -> Option<f64> {
    match std::str::from_utf8(s) {
        Ok(t) => engine_trace_wp::util::string_util::parse_decimal(t),
        Err(_) => None,
    }
}

/// RemoveSuffix(std::string_view &, needle)
pub fn remove_suffix(s: &mut &[u8], needle: &[u8]) -> bool {
    if s.ends_with(needle) {
        *s = &s[..s.len() - needle.len()];
        true
    } else {
        false
    }
}

/// strncasecmp(a, b, size) == 0 (Gebietsschema "C", nur ASCII; Ende am NUL)
pub fn eq_ignore_case_n(a: &[u8], b: &[u8], size: usize) -> bool {
    // strncasecmp bricht am gemeinsamen NUL ab; `b` ist an allen Aufrufstellen ein NUL-freies Literal,
    // also ist "beide NUL" unerreichbar und ein NUL in `a` (oder zu kurzes `a`) ist schon ein Unterschied
    (0..size).all(|i| a.get(i).copied().unwrap_or(0).eq_ignore_ascii_case(&b.get(i).copied().unwrap_or(0)))
}

/// StringIsEqualIgnoreCase(std::string_view, std::string_view)
pub fn eq_ignore_case(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && eq_ignore_case_n(a, b, b.len())
}

/// StringStartsWithIgnoreCase(std::string_view, std::string_view)
pub fn starts_with_ignore_case(h: &[u8], n: &[u8]) -> bool {
    h.len() >= n.len() && eq_ignore_case_n(h, n, n.len())
}

/// IsWhitespaceOrNull
pub fn is_whitespace_or_null(c: u8) -> bool {
    c <= 0x20
}

/// StripLeft(std::string_view)
pub fn strip_left(s: &[u8]) -> &[u8] {
    let i = s.iter().position(|&c| !is_whitespace_or_null(c)).unwrap_or(s.len());
    &s[i..]
}

/// StripRight(std::string_view)
pub fn strip_right(s: &[u8]) -> &[u8] {
    let mut n = s.len();
    while n > 0 && is_whitespace_or_null(s[n - 1]) {
        n -= 1;
    }
    &s[..n]
}

/// Strip(std::string_view)
pub fn strip(s: &[u8]) -> &[u8] {
    strip_right(strip_left(s))
}

/// C-String-Länge (bis zum ersten NUL)
pub fn cstr(s: &[u8]) -> &[u8] {
    match s.iter().position(|&c| c == 0) {
        Some(i) => &s[..i],
        None => s,
    }
}

/// Split(std::string_view, char): beim ersten `ch`; ohne Treffer (alles, leer)
pub fn split(h: &[u8], ch: u8) -> (&[u8], &[u8]) {
    match h.iter().position(|&c| c == ch) {
        None => (h, &h[h.len()..]),
        Some(i) => (&h[..i], &h[i + 1..]),
    }
}

/// IterableSplitString(s, ch): alle Teile (bei `a;` auch das leere Ende)
pub fn split_all(s: &[u8], ch: u8) -> Vec<&[u8]> {
    s.split(|&c| c == ch).collect()
}

/// Bytes -> String (Wegpunkttexte sind nach StringConverter gültiges UTF-8)
pub fn to_string(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// SplitLast(std::string_view, char): beim letzten `ch`; ohne Treffer (alles, leer)
pub fn split_last(h: &[u8], ch: u8) -> (&[u8], &[u8]) {
    match h.iter().rposition(|&c| c == ch) {
        None => (h, &h[h.len()..]),
        Some(i) => (&h[..i], &h[i + 1..]),
    }
}

/// strstr(haystack, needle) != nullptr (needle nicht leer)
pub fn find_sub(h: &[u8], needle: &[u8]) -> bool {
    h.windows(needle.len()).any(|w| w == needle)
}
