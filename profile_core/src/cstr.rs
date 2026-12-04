// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/StringAPI.hxx und die von Profile benutzten Teile von util/StringCompare.hxx auf Byte-Slices.
//! Ein "C-String" endet am ersten NUL-Byte; liegt keines im Slice, gilt das Slice-Ende als NUL.
//! Positionen sind Indizes (statt Zeigern); `None` entspricht `nullptr`.
//! NICHT übersetzt: StringToken (strtok hat globalen Zustand).

/// Byte an Position `i`, hinter dem Slice-Ende liest es als NUL.
#[inline]
pub fn at(b: &[u8], i: usize) -> u8 {
    if i < b.len() { b[i] } else { 0 }
}

/// Der C-String-Teil (bis vor das erste NUL).
pub fn c_str(b: &[u8]) -> &[u8] {
    match b.iter().position(|&c| c == 0) {
        Some(n) => &b[..n],
        None => b,
    }
}

/// StringLength = strlen
pub fn string_length(p: &[u8]) -> usize {
    c_str(p).len()
}

/// StringIsEmpty
pub fn string_is_empty(p: &[u8]) -> bool {
    at(p, 0) == 0
}

/// StringFind(haystack, needle) = strstr
pub fn string_find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let h = c_str(haystack);
    let n = c_str(needle);
    if n.is_empty() {
        return Some(0);
    }
    if n.len() > h.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n)
}

/// StringFind(haystack, char) = strchr (das Endezeichen NUL wird als Treffer am Stringende gefunden)
pub fn string_find_char(haystack: &[u8], needle: u8) -> Option<usize> {
    let h = c_str(haystack);
    if needle == 0 {
        return Some(h.len());
    }
    h.iter().position(|&c| c == needle)
}

/// StringFind(haystack, char, size) = memchr über genau `size` Bytes
pub fn string_find_char_n(haystack: &[u8], needle: u8, size: usize) -> Option<usize> {
    let n = size.min(haystack.len());
    haystack[..n].iter().position(|&c| c == needle)
}

/// StringFindLast(haystack, char) = strrchr
pub fn string_find_last(haystack: &[u8], needle: u8) -> Option<usize> {
    let h = c_str(haystack);
    if needle == 0 {
        return Some(h.len());
    }
    h.iter().rposition(|&c| c == needle)
}

/// StringFindLast(haystack, char, size) = memrchr über genau `size` Bytes
pub fn string_find_last_n(haystack: &[u8], needle: u8, size: usize) -> Option<usize> {
    let n = size.min(haystack.len());
    haystack[..n].iter().rposition(|&c| c == needle)
}

/// StringFindAny = strpbrk
pub fn string_find_any(haystack: &[u8], accept: &[u8]) -> Option<usize> {
    let a = c_str(accept);
    c_str(haystack).iter().position(|c| a.contains(c))
}

fn sign(a: u8, b: u8) -> i32 {
    (a > b) as i32 - (a < b) as i32
}

/// StringCompare(a, b) = strcmp (nur das Vorzeichen ist festgelegt)
pub fn string_compare(a: &[u8], b: &[u8]) -> i32 {
    let mut i = 0;
    loop {
        let (x, y) = (at(a, i), at(b, i));
        if x != y {
            return sign(x, y);
        }
        if x == 0 {
            return 0;
        }
        i += 1;
    }
}

/// StringCompare(a, b, n) = strncmp
pub fn string_compare_n(a: &[u8], b: &[u8], n: usize) -> i32 {
    for i in 0..n {
        let (x, y) = (at(a, i), at(b, i));
        if x != y {
            return sign(x, y);
        }
        if x == 0 {
            return 0;
        }
    }
    0
}

/// StringIsEqual(a, b)
pub fn string_is_equal(a: &[u8], b: &[u8]) -> bool {
    string_compare(a, b) == 0
}

/// StringIsEqual(a, b, length) = strncmp(...) == 0
pub fn string_is_equal_n(a: &[u8], b: &[u8], length: usize) -> bool {
    string_compare_n(a, b, length) == 0
}

fn lower(c: u8) -> u8 {
    c.to_ascii_lowercase()
}

/// StringIsEqualIgnoreCase(a, b) = strcasecmp == 0 (C-Locale: nur ASCII)
pub fn string_is_equal_ignore_case(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    loop {
        let (x, y) = (lower(at(a, i)), lower(at(b, i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// StringIsEqualIgnoreCase(a, b, size) = strncasecmp == 0
pub fn string_is_equal_ignore_case_n(a: &[u8], b: &[u8], size: usize) -> bool {
    for i in 0..size {
        let (x, y) = (lower(at(a, i)), lower(at(b, i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
    }
    true
}

/// StringCollate = strcoll (ohne setlocale: C-Locale = strcmp)
pub fn string_collate(a: &[u8], b: &[u8]) -> i32 {
    string_compare(a, b)
}

/// UnsafeCopyString = strcpy: kopiert den C-String samt NUL nach `dest` (Panic, wenn dest zu klein)
pub fn unsafe_copy_string(dest: &mut [u8], src: &[u8]) {
    let s = c_str(src);
    dest[..s.len()].copy_from_slice(s);
    dest[s.len()] = 0;
}

/// UnsafeCopyStringP = stpcpy: wie `unsafe_copy_string`, liefert die Position des NUL
pub fn unsafe_copy_string_p(dest: &mut [u8], src: &[u8]) -> usize {
    unsafe_copy_string(dest, src);
    c_str(src).len()
}

/// DuplicateString = strdup
pub fn duplicate_string(p: &[u8]) -> Vec<u8> {
    c_str(p).to_vec()
}

/// StringStartsWith(haystack, needle)
pub fn string_starts_with(haystack: &[u8], needle: &[u8]) -> bool {
    string_is_equal_n(haystack, needle, needle.len())
}

/// StringAfterPrefix: Position hinter dem Präfix oder `None`
pub fn string_after_prefix(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if string_starts_with(haystack, needle) { Some(needle.len()) } else { None }
}

/// StringStartsWithIgnoreCase(const char *, string_view)
pub fn string_starts_with_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    string_is_equal_ignore_case_n(haystack, needle, needle.len())
}
