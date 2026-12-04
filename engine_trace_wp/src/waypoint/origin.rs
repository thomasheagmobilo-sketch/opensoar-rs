// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaypointOrigin {
    None,
    User,
    Primary,
    Additional,
    Watched,
    Map,
}
