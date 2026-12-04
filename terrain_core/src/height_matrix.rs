// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! HeightMatrix.cpp (Variante mit ENABLE_OPENGL; die Variante mit
//! WindowProjection ist NICHT übersetzt, sie braucht die Bildschirm-Projektion).

use crate::map::RasterMap;
use crate::types::TerrainHeight;
use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_point::GeoPoint;

#[derive(Default)]
pub struct HeightMatrix {
    pub data: Vec<TerrainHeight>,
    pub size: (u32, u32),
}

impl HeightMatrix {
    pub fn new() -> Self {
        Self::default()
    }

    /// `AllocatedArray::GrowDiscard`: nur vergrößern, nie schrumpfen.
    pub fn set_size_flat(&mut self, n: usize) {
        assert!(n > 0);
        if n > self.data.len() {
            self.data = vec![TerrainHeight::new(0); n];
        }
    }

    pub fn set_size(&mut self, size: (u32, u32)) {
        self.size = size;
        self.set_size_flat(size.0 as usize * size.1 as usize);
    }

    /// `SetSize(size, quantisation)`: (size + (q-1)) / q je Achse.
    pub fn set_size_quantised(&mut self, size: (u32, u32), quantisation: u32) {
        let r = quantisation - 1;
        self.set_size(((size.0 + r) / quantisation, (size.1 + r) / quantisation));
    }

    pub fn get_size(&self) -> (u32, u32) {
        self.size
    }

    pub fn fill(&mut self, map: &RasterMap, bounds: &GeoBounds, size: (u32, u32), interpolate: bool) {
        self.set_size(size);
        let delta_y = bounds.get_height() / (size.1 as f64);
        let mut latitude = bounds.get_north();
        let mut off = 0usize;
        for _ in 0..size.1 {
            map.scan_line(
                &GeoPoint::new(bounds.get_west(), latitude),
                &GeoPoint::new(bounds.get_east(), latitude),
                &mut self.data[off..off + size.0 as usize],
                size.0,
                interpolate,
            );
            off += size.0 as usize;
            latitude -= delta_y;
        }
    }
}
