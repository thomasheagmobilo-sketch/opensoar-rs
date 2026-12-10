// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/CaiGpsNav.cpp (nur EnableNMEA; der Empfangsteil ist die Standard-NMEA-Auswertung).
use crate::port::{Env, PResult, Port, MS};

/// DeviceRegister gps_nav_driver: Name, Anzeigename, Flags 0
pub const NAME: &str = "CAI GPS-NAV";
pub const DISPLAY_NAME: &str = "Cambridge CAI GPS-NAV";
pub const FLAGS: u32 = 0;

const CTRL_C: u8 = 0x03;

pub struct CaiGpsNavDevice<'a> {
    pub port: &'a mut dyn Port,
}

impl<'a> CaiGpsNavDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port }
    }

    /// EnableNMEA: Strg-C, 200 ms warten, "NMEA\r" (100 ms Zeitgrenze).
    pub fn enable_nmea(&mut self, env: &mut dyn Env) -> PResult<bool> {
        self.port.write_byte(CTRL_C)?;
        env.sleep(200 * MS);
        self.port.full_write(b"NMEA\r", env, 100 * MS)?;
        Ok(true)
    }
}
