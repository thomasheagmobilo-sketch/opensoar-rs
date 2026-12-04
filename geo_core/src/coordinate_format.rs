// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateFormat {
    DDMMSS = 0,
    DDMMSS_S,
    DDMM_MMM,
    DD_DDDDD,
    UTM,
}
