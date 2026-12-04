// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/TruncateString.cpp: beide CopyTruncateString-Varianten.

use crate::cstr::string_length;
use crate::utf8::{copy_truncate_string_utf8, crop_incomplete_utf8};

/// CopyTruncateString(dest, dest_size, src): kopiert höchstens dest.len()-1 Bytes, dann CropIncompleteUTF8.
/// Liefert die Position des NUL.
pub fn copy_truncate_string(dest: &mut [u8], src: &[u8]) -> usize {
    let src_length = string_length(src);
    let copy = src_length.min(dest.len() - 1);
    dest[..copy].copy_from_slice(&src[..copy]);
    dest[copy] = 0;
    crop_incomplete_utf8(dest)
}

/// CopyTruncateString(dest, dest_size, src, truncate): UTF-8-Zeichen begrenzt
pub fn copy_truncate_string_chars(dest: &mut [u8], src: &[u8], truncate: usize) -> usize {
    copy_truncate_string_utf8(dest, src, truncate)
}
