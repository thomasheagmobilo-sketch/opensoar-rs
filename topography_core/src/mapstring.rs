// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapstring.cpp: msStrdup. Die übrigen C-String-Hilfen der Datei (strrstr, strlcat, strlcpy, strcasestr, strncasecmp,
// strcasecmp, Zeilen 74-357) stehen im Original unter #ifndef HAVE_*; src/Topography/shapelib/mapserver-config.h
// setzt HAVE_STRRSTR (Z. 7), HAVE_STRCASECMP (8), HAVE_STRCASESTR (9), HAVE_STRLCAT (14), HAVE_STRLCPY (15) und
// HAVE_STRNCASECMP (19). Sie sind im Binary also nicht vorhanden (die libc liefert sie) und hier nicht übersetzt.

/// msStrdup: Kopie bis zum ersten NUL (ein C-String endet dort; ohne NUL die ganze Länge)
pub fn ms_strdup(s: &[u8]) -> Vec<u8> {
    let n = s.iter().position(|&c| c == 0).unwrap_or(s.len());
    s[..n].to_vec()
}
