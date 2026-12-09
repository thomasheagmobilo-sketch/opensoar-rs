// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Projection/MapWindowProjection.hpp + MapWindowProjection.cpp
//!
//! `Layout::Scale(...)` ist im Original eine globale Variable; hier wird `Layout` übergeben.
//! `WaypointInScaleFilter(const Waypoint &)` bekommt statt der Wegpunkt-Struktur nur deren
//! `IsLandable()`-Wert (das ist das Einzige, was die Funktion von ihr liest).

use std::ops::{Deref, DerefMut};

use crate::layout::Layout;
use crate::window_projection::WindowProjection;

const SCALE_LIST: [u32; 42] = [
    // Feinere ~1,3-fache Stufen (früher bis 2-fach), passend zur 1,3-fachen Pinch-Schwelle
    100, 130, 170, 220, 290, 370, 480, 630, 820, 1100, 1400, 1800, 2300, 3000, 3900, 5100, 6700,
    8700, 11000, 15000, 19000, 25000, 32000, 42000, 54000, 71000, 92000, 120000, 160000, 200000,
    260000, 340000, 440000, 580000, 750000, 1000000, 1300000, 1600000, 2100000, 2800000, 3600000,
    4000000,
];

/// `ScaleListCount` (IS_OPENVARIO ist auf Android nicht gesetzt)
const SCALE_LIST_COUNT: u32 = SCALE_LIST.len() as u32;

#[derive(Clone, Copy, Default)]
pub struct MapWindowProjection {
    window: WindowProjection,
}

impl Deref for MapWindowProjection {
    type Target = WindowProjection;
    fn deref(&self) -> &WindowProjection {
        &self.window
    }
}

impl DerefMut for MapWindowProjection {
    fn deref_mut(&mut self) -> &mut WindowProjection {
        &mut self.window
    }
}

impl MapWindowProjection {
    pub fn new() -> Self {
        Self { window: WindowProjection::new() }
    }

    /// `WaypointInScaleFilter(way_point)` mit `way_point.IsLandable()` als Eingabe
    pub fn waypoint_in_scale_filter(&self, landable: bool) -> bool {
        self.get_map_scale() <= if landable { 20000.0 } else { 10000.0 }
    }

    /// `CalculateMapScale(unsigned scale)`
    pub fn calculate_map_scale(&self, layout: &Layout, scale: u32) -> f64 {
        debug_assert!(scale < SCALE_LIST_COUNT);
        SCALE_LIST[scale as usize] as f64 * self.get_map_resolution_factor() as f64
            / layout.scale_unsigned(self.get_screen_size().width) as f64
    }

    /// `LimitMapScale` (private): `HaveScaleList()` ist immer wahr
    fn limit_map_scale(&self, layout: &Layout, value: f64) -> f64 {
        self.calculate_map_scale(layout, self.find_map_scale(layout, value))
    }

    /// `StepMapScale`
    pub fn step_map_scale(&self, layout: &Layout, scale: f64, step: i32) -> f64 {
        // unsigned + int rechnet modulo 2^32, danach Umdeutung als int
        let i = self.find_map_scale(layout, scale).wrapping_add(step as u32) as i32;
        let i = i.clamp(0, SCALE_LIST_COUNT as i32 - 1);
        self.calculate_map_scale(layout, i as u32)
    }

    /// `FindMapScale` (private)
    fn find_map_scale(&self, layout: &Layout, value: f64) -> u32 {
        let desired_scale: u32 = (value * layout.scale_unsigned(self.get_screen_size().width) as f64
            / self.get_map_resolution_factor() as f64) as u32;

        for i in 0..SCALE_LIST_COUNT {
            let iu = i as usize;
            if desired_scale < SCALE_LIST[iu] {
                if i == 0 {
                    return 0;
                }

                return i - (desired_scale < (SCALE_LIST[iu] + SCALE_LIST[iu - 1]) / 2) as u32;
            }
        }

        SCALE_LIST_COUNT - 1
    }

    /// `SetFreeMapScale`: Maßstab ohne die feste Stufenliste
    pub fn set_free_map_scale(&mut self, x: f64) {
        let s = self.get_map_resolution_factor() as f64 / x;
        self.set_scale(s);
    }

    pub fn set_map_scale(&mut self, layout: &Layout, x: f64) {
        let s = self.get_map_resolution_factor() as f64 / self.limit_map_scale(layout, x);
        self.set_scale(s);
    }

    pub const fn have_scale_list(&self) -> bool {
        true
    }
}
