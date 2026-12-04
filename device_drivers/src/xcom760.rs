// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/XCOM760.cpp
use crate::port::{Env, PResult, Port};
use engine_airspace::radio_frequency::RadioFrequency;

/// DeviceRegister xcom760_driver: Name, Anzeigename, Flags NO_TIMEOUT(0x20)|SEND_SETTINGS(0x100)
pub const NAME: &str = "XCOM760";
pub const DISPLAY_NAME: &str = "XCOM760";
pub const FLAGS: u32 = 0x20 | 0x100;

const FULL_WRITE_TIMEOUT: i64 = 100_000_000; // 100 ms

pub struct Xcom760Device<'a> {
    pub port: &'a mut dyn Port,
}

impl<'a> Xcom760Device<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port }
    }

    pub fn put_volume(&mut self, volume: u32, env: &mut dyn Env) -> PResult<bool> {
        let s = format!("$RVOL={}\r\n", volume);
        self.port.full_write(s.as_bytes(), env, FULL_WRITE_TIMEOUT)?;
        Ok(true)
    }

    pub fn put_active_frequency(&mut self, f: RadioFrequency, _name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        let s = format!("$TXAF={}.{:03}\r\n", f.get_kilo_hertz() / 1000, f.get_kilo_hertz() % 1000);
        self.port.full_write(s.as_bytes(), env, FULL_WRITE_TIMEOUT)?;
        Ok(true)
    }

    pub fn put_standby_frequency(&mut self, f: RadioFrequency, _name: &[u8], env: &mut dyn Env) -> PResult<bool> {
        let s = format!("$TXSF={}.{:03}\r\n", f.get_kilo_hertz() / 1000, f.get_kilo_hertz() % 1000);
        self.port.full_write(s.as_bytes(), env, FULL_WRITE_TIMEOUT)?;
        Ok(true)
    }
}
