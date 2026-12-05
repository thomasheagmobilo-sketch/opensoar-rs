// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum CoordinateFormat {
    DDMMSS = 0,
    DDMMSS_S,
    DDMM_MMM,
    DD_DDDDD,
    UTM,
}
