// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/LoggerImpl.hpp + LoggerImpl.cpp.
//!
//! Weggelassen: `LogFile`-Protokollzeilen (`LogFormat`, `LogError`; nur Textausgabe in die
//! Protokolldatei) und der Zugriff auf `CommonInterface` (Gerätename kommt über [`LoggerEnv`]).
//! Dateisystem-Ort, "heutiges Datum" und Gerätename werden vom Aufrufer vorgegeben, damit der
//! Treiber sie deterministisch festlegen kann.

use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use basis_core::TimeStamp;
use basis_core::time::{BrokenDate, BrokenDateTime};
use device_drivers::decl::Declaration;
use geo_core::GeoPoint;
use igc::igc_fix::{FixQuality, GpsStateIgc, NmeaInfoIgc};
use igc::igc_writer::{BufferedOutputStream, IgcWriter};
use nmea::gps_state::MAXSATELLITES;
use nmea::info::NmeaInfo;

use crate::f_record::LoggerFRecord;
use crate::igc_filename::format_igc_filename_long;
use crate::ring_buffer::OverwritingRingBuffer;
use crate::settings::LoggerSettings;

/// Puffergröße (s) der vor dem Start aufgezeichneten Punkte
pub const PRETAKEOFF_BUFFER_MAX: usize = 60;

/// Vom Aufrufer vorgegebene Umgebung.
#[derive(Clone, Debug)]
pub struct LoggerEnv {
    /// `MakeLocalPath("logs")`
    pub logs_path: PathBuf,
    /// `BrokenDate::TodayUTC()`
    pub today_utc: BrokenDate,
    /// `GetGPSDeviceName()`
    pub gps_device_name: Vec<u8>,
}

/// `NmeaInfo` -> der von `igc` benutzte Ausschnitt.
pub fn to_igc(info: &NmeaInfo) -> NmeaInfoIgc {
    NmeaInfoIgc {
        gps: GpsStateIgc {
            fix_quality: FixQuality::from_u8(info.gps.fix_quality),
            satellites_used: info.gps.satellites_used,
            satellites_used_available: info.gps.satellites_used_available.is_valid(),
            satellite_ids: info.gps.satellite_ids,
            hdop: info.gps.hdop,
        },
        location_available: info.location_available.is_valid(),
        location: info.location,
        track_available: info.track_available.is_valid(),
        track: info.track,
        ground_speed_available: info.ground_speed_available.is_valid(),
        ground_speed: info.ground_speed,
        airspeed_available: info.airspeed_available.is_valid(),
        true_airspeed: info.true_airspeed,
        indicated_airspeed: info.indicated_airspeed,
        gps_altitude_available: info.gps_altitude_available.is_valid(),
        gps_altitude: info.gps_altitude,
        baro_altitude_available: info.baro_altitude_available.is_valid(),
        baro_altitude: info.baro_altitude,
        pressure_altitude: info.pressure_altitude,
        pressure_altitude_available: info.pressure_altitude_available.is_valid(),
        time_available: info.time_available.is_valid(),
        date_time_utc: info.date_time_utc,
        engine_noise_level_available: info.engine_noise_level_available.is_valid(),
        engine_noise_level: info.engine_noise_level,
    }
}

/// Punkt im Puffer vor dem Start.
#[derive(Clone, Debug)]
pub struct PreTakeoffBuffer {
    pub location: GeoPoint,
    pub pressure_altitude: f64,
    pub altitude_gps: f64,
    pub date_time_utc: BrokenDateTime,
    pub satellite_ids: [i32; MAXSATELLITES],
    pub satellite_ids_available: bool,
    pub time: TimeStamp,
    pub fix_quality: u8,
    pub satellites_used: i32,
    pub satellites_used_available: bool,
    pub hdop: f64,
    pub real: bool,
    pub pressure_altitude_available: bool,
    pub gps_altitude_available: bool,
}

impl PreTakeoffBuffer {
    /// `PreTakeoffBuffer::operator=(const NMEAInfo &)`
    pub fn from_info(src: &NmeaInfo) -> Self {
        let location = if src.location_available.is_valid() { src.location } else { GeoPoint::invalid() };
        let (pressure_altitude, pressure_altitude_available) = if src.pressure_altitude_available.is_valid() {
            (src.pressure_altitude, true)
        } else if src.baro_altitude_available.is_valid() {
            (src.baro_altitude, true)
        } else {
            (0.0, false)
        };
        let satellites_used_available = src.gps.satellites_used_available.is_valid();
        let satellite_ids_available = src.gps.satellite_ids_available.is_valid();
        Self {
            location,
            pressure_altitude,
            altitude_gps: src.gps_altitude,
            date_time_utc: src.date_time_utc,
            satellite_ids: if satellite_ids_available { src.gps.satellite_ids } else { [0; MAXSATELLITES] },
            satellite_ids_available,
            time: src.time,
            fix_quality: src.gps.fix_quality,
            satellites_used: if satellites_used_available { src.gps.satellites_used } else { 0 },
            satellites_used_available,
            hdop: src.gps.hdop,
            real: src.gps.real,
            pressure_altitude_available,
            gps_altitude_available: src.gps_altitude_available.is_valid(),
        }
    }
}

type Writer = IgcWriter<BufferedOutputStream<File>>;

pub struct LoggerImpl {
    filename: PathBuf,
    writer: Option<Writer>,
    pre_takeoff_buffer: OverwritingRingBuffer<PreTakeoffBuffer, PRETAKEOFF_BUFFER_MAX>,
    frecord: LoggerFRecord,
    /// Mindestens ein Fix kam vom Simulator: Signierung aus.
    simulator: bool,
}

/// `File::Exists`: `stat` gelingt und `st_mode & S_IFREG` (0100000) ist gesetzt.
fn file_exists(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(m) => m.mode() & 0o100000 != 0,
        Err(_) => false,
    }
}

/// `IsAlphaNumericASCII`
fn is_alpha_numeric_ascii(ch: u8) -> bool {
    ch.is_ascii_alphanumeric()
}

impl LoggerImpl {
    pub fn new() -> Self {
        Self {
            filename: PathBuf::new(),
            writer: None,
            pre_takeoff_buffer: OverwritingRingBuffer::default(),
            frecord: LoggerFRecord::new(),
            simulator: false,
        }
    }

    pub fn is_active(&self) -> bool {
        self.writer.is_some()
    }

    pub fn stop_logger(&mut self) {
        // Logger can't be switched off if already off -> cancel
        let Some(writer) = self.writer.as_mut() else { return };

        // E/A-Fehler würden im Original als Ausnahme nach oben laufen; hier ignoriert.
        let _ = writer.flush();
        if !self.simulator {
            let _ = writer.sign();
        }
        let _ = writer.flush();

        self.writer = None;
        self.pre_takeoff_buffer.clear();
    }

    fn log_point_to_buffer(&mut self, gps_info: &NmeaInfo) {
        assert!(gps_info.alive.is_valid());
        assert!(gps_info.time_available.is_valid());
        self.pre_takeoff_buffer.push(PreTakeoffBuffer::from_info(gps_info));
    }

    pub fn log_event(&mut self, gps_info: &NmeaInfo, event: &[u8]) {
        if gps_info.location_available.is_valid() && !gps_info.gps.real {
            self.simulator = true;
        }
        if let Some(w) = self.writer.as_mut() {
            let _ = w.log_event(&to_igc(gps_info), event);
        }
    }

    pub fn log_point(&mut self, gps_info: &NmeaInfo) {
        if !gps_info.alive.is_valid() || !gps_info.time_available.is_valid() {
            return;
        }

        if self.writer.is_none() {
            self.log_point_to_buffer(gps_info);
            return;
        }

        while !self.pre_takeoff_buffer.is_empty() {
            let src = self.pre_takeoff_buffer.shift();
            if !self.simulator && !src.real {
                /* ignore buffered "unreal" fixes if we're logging a real flight */
                continue;
            }

            let mut tmp_info = NmeaInfo::zeroed();
            tmp_info.reset();

            // clock wird nur benutzt, um die Gültigkeit auf "wahr" zu setzen
            tmp_info.clock = TimeStamp::new(1.0);
            let clock = tmp_info.clock;
            tmp_info.alive.update(clock);

            if src.location.is_valid() {
                tmp_info.location = src.location;
                tmp_info.location_available.update(clock);
            }

            if src.gps_altitude_available {
                tmp_info.gps_altitude = src.altitude_gps;
                tmp_info.gps_altitude_available.update(clock);
            }

            if src.pressure_altitude_available {
                tmp_info.pressure_altitude = src.pressure_altitude;
                tmp_info.pressure_altitude_available.update(clock);
            }

            tmp_info.date_time_utc = src.date_time_utc;
            tmp_info.time = src.time;
            tmp_info.time_available.update(clock);

            tmp_info.gps.fix_quality = src.fix_quality;

            if src.satellites_used_available {
                tmp_info.gps.satellites_used_available.update(clock);
                tmp_info.gps.satellites_used = src.satellites_used;
            }

            tmp_info.gps.hdop = if src.location.is_valid() { src.hdop } else { -1.0 };
            tmp_info.gps.real = src.real;

            if src.satellite_ids_available {
                tmp_info.gps.satellite_ids_available.update(clock);
                tmp_info.gps.satellite_ids = src.satellite_ids;
            }

            self.write_point(&tmp_info);
        }

        self.write_point(gps_info);
    }

    fn write_point(&mut self, gps_info: &NmeaInfo) {
        assert!(gps_info.alive.is_valid());
        assert!(gps_info.time_available.is_valid());

        if gps_info.location_available.is_valid() && !gps_info.gps.real {
            self.simulator = true;
        }

        let writer = self.writer.as_mut().expect("Writer vorhanden");

        if !self.simulator
            && self.frecord.update(&gps_info.gps, gps_info.time, !gps_info.location_available.is_valid())
        {
            let _ = if gps_info.gps.satellite_ids_available.is_valid() {
                writer.log_f_record(&gps_info.date_time_utc.time, &gps_info.gps.satellite_ids)
            } else {
                writer.log_empty_f_record(&gps_info.date_time_utc.time)
            };
        }

        let _ = writer.log_point(&to_igc(gps_info));
    }

    /// Privater `StartLogger(gps_info, settings, logger_id)`.
    fn start_logger_id(&mut self, gps_info: &NmeaInfo, env: &LoggerEnv, logger_id: &[u8]) -> bool {
        assert_eq!(logger_id.len(), 3);

        /* finish the previous IGC file */
        self.stop_logger();
        assert!(self.writer.is_none());

        // MakeLocalPath("logs") legt das Verzeichnis an
        let _ = std::fs::create_dir_all(&env.logs_path);

        let today = if gps_info.date_time_utc.is_date_plausible() {
            gps_info.date_time_utc.date
        } else {
            env.today_utc
        };

        let mut i = 1u32;
        while i < 99 {
            let name = format_igc_filename_long(&today, b"XCS", logger_id, i);
            self.filename = env.logs_path.join(OsStr::from_bytes(&name));
            if !file_exists(&self.filename) {
                break; // file not exist, we'll use this name
            }
            i += 1;
        }

        self.frecord.reset();

        match Writer::create(&self.filename) {
            Ok(w) => {
                self.writer = Some(w);
                true
            }
            Err(_) => false,
        }
    }

    /// Öffentlicher `StartLogger(gps_info, settings, asset_number, decl)`.
    pub fn start_logger(
        &mut self,
        gps_info: &NmeaInfo,
        settings: &LoggerSettings,
        env: &LoggerEnv,
        asset_number: &[u8],
        decl: &Declaration,
    ) {
        let asset_number = if !settings.logger_id.is_empty() { &settings.logger_id[..] } else { asset_number };

        // chars must be legal in file names
        let mut logger_id = [0u8; 3];
        for (i, slot) in logger_id.iter_mut().enumerate() {
            *slot = if i < asset_number.len() && is_alpha_numeric_ascii(asset_number[i]) {
                asset_number[i]
            } else {
                b'A'
            };
        }

        if !self.start_logger_id(gps_info, env, &logger_id) {
            return;
        }

        self.simulator = gps_info.location_available.is_valid() && !gps_info.gps.real;

        let writer = self.writer.as_mut().expect("Writer vorhanden");
        let _ = writer.write_header(
            &gps_info.date_time_utc,
            &decl.pilot_name,
            &decl.copilot_name,
            &decl.aircraft_type,
            &decl.aircraft_registration,
            &decl.competition_id,
            &logger_id,
            &env.gps_device_name,
            self.simulator,
        );

        if decl.size() != 0 {
            let first_date_time = if !self.pre_takeoff_buffer.is_empty() {
                self.pre_takeoff_buffer.peek().date_time_utc
            } else {
                gps_info.date_time_utc
            };

            let _ = writer.start_declaration(&first_date_time, decl.size() as i32);
            for i in 0..decl.size() {
                let _ = writer.add_declaration(&decl.get_location(i), decl.get_name(i));
            }
            let _ = writer.end_declaration();
        }
    }

    pub fn logger_note(&mut self, text: &[u8]) {
        if let Some(w) = self.writer.as_mut() {
            let _ = w.logger_note(text);
        }
    }

    pub fn clear_buffer(&mut self) {
        self.pre_takeoff_buffer.clear();
    }
}

impl Default for LoggerImpl {
    fn default() -> Self {
        Self::new()
    }
}

/// `DeviceConfig::PortType` (Device/Config.hpp), nur die Werte, die für den Gerätenamen zählen.
pub mod port_type {
    pub const DISABLED: u8 = 0;
    pub const DROIDSOAR_V2: u8 = 5;
    pub const NUNCHUCK: u8 = 6;
    pub const I2CPRESSURESENSOR: u8 = 7;
    pub const IOIOVOLTAGE: u8 = 8;
    pub const INTERNAL: u8 = 10;
    pub const BLE_SENSOR: u8 = 15;
    pub const GLIDER_LINK: u8 = 17;
    pub const USB_SERIAL: u8 = 18;
}

/// `DeviceConfig::UsesDriver(PortType)` (nicht-Windows-Zweig; unbekannte Werte: false wie "unreachable").
pub fn uses_driver(port_type: u8) -> bool {
    use port_type::*;
    match port_type {
        DISABLED | GLIDER_LINK | DROIDSOAR_V2 | NUNCHUCK | I2CPRESSURESENSOR | IOIOVOLTAGE | INTERNAL | BLE_SENSOR => {
            false
        }
        1..=USB_SERIAL => true,
        _ => false,
    }
}

/// `GetGPSDeviceName`: Simulator, Treibername von Gerät 0, Android-GPS oder "Unknown".
/// `IsAndroidInternalGPS` gilt nur auf Android (`#ifdef ANDROID`).
pub fn gps_device_name(is_simulator: bool, port_type: u8, driver_name: &[u8]) -> Vec<u8> {
    gps_device_name_for(cfg!(target_os = "android"), is_simulator, port_type, driver_name)
}

/// Wie `gps_device_name`, mit ausdrücklichem Android-Schalter (auf dem Mac ist der Android-Zweig sonst unerreichbar).
pub fn gps_device_name_for(android: bool, is_simulator: bool, port_type: u8, driver_name: &[u8]) -> Vec<u8> {
    if is_simulator {
        return b"Simulator".to_vec();
    }
    if uses_driver(port_type) {
        return igc::cscan::cstr(driver_name).to_vec();
    }
    if android && port_type == port_type::INTERNAL {
        return b"Internal GPS (Android)".to_vec();
    }
    b"Unknown".to_vec()
}
