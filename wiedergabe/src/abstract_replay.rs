// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/AbstractReplay.hpp`

use nmea::info::NmeaInfo;

pub trait AbstractReplay {
    fn update(&mut self, data: &mut NmeaInfo) -> bool;
}
