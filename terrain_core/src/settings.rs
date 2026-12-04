// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! TerrainSettings.hpp/.cpp

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SlopeShading {
    Off = 0,
    Fixed = 1,
    Sun = 2,
    Wind = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Contours {
    Off = 0,
    On = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainRendererSettings {
    pub enable: bool,
    pub slope_shading: SlopeShading,
    pub contrast: i16,
    pub brightness: i16,
    pub ramp: u16,
    pub contours: Contours,
}

impl TerrainRendererSettings {
    pub const NUM_RAMPS: u32 = 18;

    pub fn set_defaults(&mut self) {
        self.enable = true;
        self.slope_shading = SlopeShading::Wind;
        self.contrast = 65;
        self.brightness = 192;
        self.ramp = 0;
        self.contours = Contours::Off;
    }
}

impl Default for TerrainRendererSettings {
    fn default() -> Self {
        let mut s = TerrainRendererSettings {
            enable: false,
            slope_shading: SlopeShading::Off,
            contrast: 0,
            brightness: 0,
            ramp: 0,
            contours: Contours::Off,
        };
        s.set_defaults();
        s
    }
}
