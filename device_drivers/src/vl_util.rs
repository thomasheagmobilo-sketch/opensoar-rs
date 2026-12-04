// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/Util.hpp/.cpp (nur Byte-Puffer, kein NUL am Ende bei Padded)

pub fn to_upper_ascii(c: u8) -> u8 {
    if c.is_ascii_lowercase() {
        c - 32
    } else {
        c
    }
}

/// copy_padded: `src` ist der Text bis zum ersten NUL (strlen), `dest` hat Größe `size`.
pub fn copy_padded(dest: &mut [u8], size: usize, src: &[u8]) {
    let mut n = src.iter().position(|&c| c == 0).unwrap_or(src.len());
    if n > size {
        n = size;
    }
    dest[..n].copy_from_slice(&src[..n]);
    for b in &mut dest[n..size] {
        *b = b' ';
    }
}

/// CopyTerminatedUpper: Quelle bis zum ersten NUL (höchstens `size` Bytes), Ziel wird NUL-terminiert.
pub fn copy_terminated_upper(dest: &mut [u8], src: &[u8], size: usize) {
    let lim = size.min(src.len());
    let n = src[..lim].iter().position(|&c| c == 0).unwrap_or(lim);
    for i in 0..n {
        dest[i] = to_upper_ascii(src[i]);
    }
    dest[n] = 0;
}

pub fn copy_padded_upper(dest: &mut [u8], size: usize, src: &[u8]) {
    let mut n = src.iter().position(|&c| c == 0).unwrap_or(src.len());
    if n > size {
        n = size;
    }
    for i in 0..n {
        dest[i] = to_upper_ascii(src[i]);
    }
    for b in &mut dest[n..size] {
        *b = b' ';
    }
}
