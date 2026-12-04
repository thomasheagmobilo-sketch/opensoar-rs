// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/CaiLNav.cpp (nur Senden: OnCalculatedUpdate; der Treiber hat keinen Empfangsteil).
use crate::nmea_formatter::{format_gprmc, pf_zero_1, snprintf_trunc};
use crate::port::{port_write_nmea, Env, PResult, Port, SEC};
use basis_core::units::system::to_user_unit;
use basis_core::Unit;
use geo_core::{AGeoPoint, GeoPoint, GeoVector};
use nmea::info::NmeaInfo;

/// DeviceRegister cai_lnav_driver: Name, Anzeigename, Flags NO_TIMEOUT (0x20)
pub const NAME: &str = "cai_lnav";
pub const DISPLAY_NAME: &str = "Cambridge L-Nav";
pub const FLAGS: u32 = 0x20;

/// PortWriteNMEANoChecksum: FullWrite mit 1 s Zeitgrenze.
fn port_write_nmea_no_checksum(port: &mut dyn Port, line: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.full_write(line, env, SEC)
}

/// FormatGPRMB(buffer, buffer_size, here, destination)
fn format_gprmb(buffer_size: usize, here: &GeoPoint, destination: &AGeoPoint) -> Option<Vec<u8>> {
    if !here.is_valid() || !destination.point.is_valid() {
        return None;
    }
    let vector = GeoVector::from_points(here, &destination.point);
    let has_arrived = vector.distance < 1000.0;
    let s = format!(
        "GPRMB,{},,,,,,,,,{},{},{}",
        if here.is_valid() { 'A' } else { 'V' },
        pf_zero_1(6, to_user_unit(vector.distance, Unit::NauticalMiles)),
        pf_zero_1(4, vector.bearing.degrees_value()),
        if has_arrived { 'A' } else { 'V' }
    );
    Some(snprintf_trunc(s, buffer_size).into_bytes())
}

/// FormatPCAIB(buffer, buffer_size, destination)
fn format_pcaib(buffer_size: usize, destination: &AGeoPoint) -> Option<Vec<u8>> {
    if !destination.point.is_valid() {
        return None;
    }
    let flags: u32 = 1 << 8;
    let s = format!("$PCAIB,{:04},{:04}\r\n", destination.altitude as i32, flags);
    Some(snprintf_trunc(s, buffer_size).into_bytes())
}

pub struct CaiLNavDevice<'a> {
    pub port: &'a mut dyn Port,
}

/// NullOperationEnvironment: nie abgebrochen, Sleep tut nichts.
struct NullEnv;
impl Env for NullEnv {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn sleep(&mut self, _duration: i64) {}
    fn set_progress_range(&mut self, _range: u32) {}
    fn set_progress_position(&mut self, _position: u32) {}
    fn set_error_message(&mut self, _text: &[u8]) {}
}

impl<'a> CaiLNavDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port }
    }

    /// OnCalculatedUpdate(basic, calculated): `location_remaining` und `min_arrival_altitude` sind
    /// calculated.task_stats.current_leg.location_remaining bzw. ...solution_planned.min_arrival_altitude.
    pub fn on_calculated_update(
        &mut self,
        basic: &NmeaInfo,
        location_remaining: GeoPoint,
        min_arrival_altitude: f64,
    ) -> PResult<()> {
        let mut env = NullEnv;
        let here = if basic.location_available.is_valid() { basic.location } else { GeoPoint::invalid() };
        let destination = AGeoPoint::new(location_remaining, min_arrival_altitude);

        let b = format_gprmc(100, basic);
        port_write_nmea(self.port, &b, &mut env)?;

        if let Some(b) = format_gprmb(100, &here, &destination) {
            port_write_nmea(self.port, &b, &mut env)?;
        }
        if let Some(b) = format_pcaib(100, &destination) {
            port_write_nmea_no_checksum(self.port, &b, &mut env)?;
        }
        Ok(())
    }
}
