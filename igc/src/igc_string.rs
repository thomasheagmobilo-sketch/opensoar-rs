// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCString.hpp und IGC/IGCString.cpp.

/// `IsReservedIGCChar`: "reservierte" Zeichen (IGC-Spezifikation A6).
pub const fn is_reserved_igc_char(ch: u8) -> bool {
    ch == b'$' || ch == b'*' || ch == b'!' || ch == b'\\' || ch == b'^' || ch == b'~'
}

/// `IsValidIGCChar`. In C++ ist `char` auf Android arm64 vorzeichenlos,
/// auf x86 vorzeichenbehaftet; Werte >= 0x80 sind in beiden Fällen
/// ungültig (`ch <= 0x7e` bzw. negativ).
pub const fn is_valid_igc_char(ch: u8) -> bool {
    ch >= 0x20 && ch <= 0x7e && !is_reserved_igc_char(ch)
}

/// `CopyIGCString(dest, dest_limit, src)`: kopiert den C-String `src`
/// (bis zum ersten NUL) gefiltert nach `dest`; bei vollem Puffer wird
/// abgeschnitten. Rückgabe: Anzahl geschriebener Bytes (`dest_end - dest`).
/// `dest` muss mindestens 1 Byte lang sein (C++: `assert(dest_limit > dest)`).
pub fn copy_igc_string(dest: &mut [u8], src: &[u8]) -> usize {
    assert!(!dest.is_empty());
    let mut n = 0usize;
    for &ch in src {
        if ch == 0 {
            break;
        }
        if is_valid_igc_char(ch) {
            dest[n] = ch;
            n += 1;
            if n == dest.len() {
                break;
            }
        }
    }
    n
}
