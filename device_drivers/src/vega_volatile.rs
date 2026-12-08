// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/Vega/Volatile.cpp: VolatileData (MacCready, QNH, Gelände, Soll-Fahrt) für das Vega.
use crate::port::{port_write_nmea, Env, PResult, Port};
use einheiten::cfmt::{iround_c, uround_c};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolatileData {
    /// MacCready [cm/s]
    pub mc: u32,
    /// QNH [0,1 hPa]
    pub qnh: u32,
    /// Geländehöhe [m]
    pub terrain_altitude: i32,
    /// Soll-Fahrt [cm/s]
    pub stf: u32,
    pub circling: bool,
}

impl Default for VolatileData {
    fn default() -> Self {
        Self { mc: 0, qnh: 10133, terrain_altitude: 0, stf: 0, circling: false }
    }
}

impl VolatileData {
    /// CopyFrom(calculated): `v_stf` = calculated.V_stf [m/s], `terrain_altitude` [m].
    pub fn copy_from(&mut self, v_stf: f64, terrain_altitude: f64, circling: bool) {
        self.stf = uround_c(v_stf * 10.0);
        self.terrain_altitude = iround_c(terrain_altitude);
        self.circling = circling;
    }

    /// SendTo(port, env): "PDVMC,%u,%u,%u,%d,%u" als NMEA-Satz.
    pub fn send_to(&self, port: &mut dyn Port, env: &mut dyn Env) -> PResult<()> {
        let s = format!(
            "PDVMC,{},{},{},{},{}",
            self.mc, self.stf, self.circling as u32, self.terrain_altitude, self.qnh
        );
        port_write_nmea(port, s.as_bytes(), env)
    }
}
