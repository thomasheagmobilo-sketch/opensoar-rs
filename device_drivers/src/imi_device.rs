// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Internal.hpp/.cpp, Declare.cpp, Logger.cpp, Register.cpp

use crate::decl::{Declaration, RecordedFlightInfo, RecordedFlightList};
use crate::imi_communication::ImiCtx;
use crate::imi_protocol as proto;
use crate::port::*;
use crate::util::read_altitude;
use crate::Device;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

/// DeviceRegister: Name, Anzeigename, Fähigkeiten DECLARE | LOGGER
pub const IMI_DRIVER_NAME: &str = "IMI ERIXX";
pub const IMI_DRIVER_DISPLAY_NAME: &str = "IMI ERIXX";

pub struct ImiDevice {
    pub ctx: ImiCtx,
}

impl ImiDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { ctx: ImiCtx::new() }
    }

    pub fn enable_nmea(&mut self, port: &mut dyn Port, env: &mut dyn Env) -> PResult<bool> {
        proto::disconnect(&self.ctx, port, env)?;
        Ok(true)
    }

    fn connect(&mut self, port: &mut dyn Port, env: &mut dyn Env) -> PResult<bool> {
        if !proto::connect(&mut self.ctx, port, env)? {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn read_flight_list(
        &mut self,
        port: &mut dyn Port,
        flight_list: &mut RecordedFlightList,
        env: &mut dyn Env,
    ) -> PResult<bool> {
        port.stop_rx_thread();
        let mut success = self.connect(port, env)?;
        success = success && proto::read_flight_list(&self.ctx, port, flight_list, env)?;
        Ok(success)
    }

    pub fn download_flight(
        &mut self,
        port: &mut dyn Port,
        flight: &RecordedFlightInfo,
        path: &std::path::Path,
        env: &mut dyn Env,
    ) -> PResult<bool> {
        port.stop_rx_thread();
        let mut success = self.connect(port, env)?;
        success = success && proto::flight_download(&mut self.ctx, port, flight, path, env)?;
        Ok(success)
    }

    pub fn declare(&mut self, port: &mut dyn Port, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
        let size = declaration.size();
        if size < 2 {
            return Err(runtime("Task is too small"));
        }
        if size > 13 {
            return Err(runtime("Task is too large"));
        }
        port.stop_rx_thread();
        if !self.connect(port, env)? {
            return Ok(false);
        }
        proto::declaration_write(&self.ctx, port, declaration, env)?;
        Ok(true)
    }
}

impl Device for ImiDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$PGRMZ" {
            let mut value = 0.0;
            if read_altitude(&mut line, &mut value) {
                info.provide_pressure_altitude(value);
            }
            true
        } else {
            false
        }
    }
}
