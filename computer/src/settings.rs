// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Settings.hpp, Computer/WaveSettings.hpp, Computer/Wind/Settings.hpp (Teilmenge für k1).
//! NICHT übersetzt (gehört zu k2/anderen Rechnern): airspace, plane, task, contest, logger, weglide,
//! weather, radio, transponder, team_code-Einstellungen, poi, set_system_time_from_gps.
//! Ab k11 enthalten: utc_offset, airspace (Airspace/AirspaceComputerSettings), logger.

use basis_core::time::rough_time::RoughTimeDelta;
use basis_core::{AtmosphericPressure, Temperature};
use engine_airspace::radio_frequency::RadioFrequency;
use engine_airspace::warning_config::AirspaceWarningConfig;
use nmea::ext::{TransponderCode, TransponderMode};
use fluglogger::settings::LoggerSettings;
use engine_contest::settings::ContestSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_task::task_behaviour::TaskBehaviour;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::validity::Validity;

#[derive(Clone, Copy, Debug)]
pub struct WindSettings {
    pub circling_wind: bool,
    pub zig_zag_wind: bool,
    pub external_wind: bool,
    pub manual_wind: SpeedVector,
    pub manual_wind_available: Validity,
}

impl WindSettings {
    pub fn zeroed() -> Self {
        Self {
            circling_wind: false,
            zig_zag_wind: false,
            external_wind: false,
            manual_wind: SpeedVector::zero(),
            manual_wind_available: Validity::default(),
        }
    }

    pub fn set_defaults(&mut self) {
        self.circling_wind = true;
        self.zig_zag_wind = true;
        self.external_wind = true;
        self.manual_wind_available.clear();
    }

    pub fn is_auto_wind_enabled(&self) -> bool {
        self.circling_wind || self.zig_zag_wind
    }

    pub fn circling_wind_enabled(&self) -> bool {
        self.circling_wind
    }

    pub fn zig_zag_wind_enabled(&self) -> bool {
        self.zig_zag_wind
    }

    pub fn get_legacy_auto_wind_mode(&self) -> u32 {
        (if self.circling_wind { 1 } else { 0 }) | (if self.zig_zag_wind { 2 } else { 0 })
    }

    pub fn set_legacy_auto_wind_mode(&mut self, mode: u32) {
        self.circling_wind = (mode & 1) != 0;
        self.zig_zag_wind = (mode & 2) != 0;
    }
}

#[derive(Clone, Debug)]
pub struct PolarSettings {
    pub degradation_factor: f64,
    pub bugs: f64,
    pub glide_polar_task: GlidePolar,
    pub ballast_timer_active: bool,
    pub auto_bugs: bool,
}

impl PolarSettings {
    pub fn zeroed() -> Self {
        Self {
            degradation_factor: 0.0,
            bugs: 0.0,
            glide_polar_task: GlidePolar::invalid(),
            ballast_timer_active: false,
            auto_bugs: false,
        }
    }

    pub fn set_defaults(&mut self) {
        self.degradation_factor = 1.0;
        self.bugs = 1.0;
        self.glide_polar_task = GlidePolar::invalid();
        self.ballast_timer_active = false;
        self.auto_bugs = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FinalGlideTerrain {
    Off = 0,
    TerrainLine,
    TerrainShade,
    Working,
    WorkingTerrainLine,
    WorkingTerrainShade,
}

#[derive(Clone, Copy, Debug)]
pub struct FeaturesSettings {
    pub final_glide_terrain: FinalGlideTerrain,
    pub block_stf_enabled: bool,
    pub nav_baro_altitude_enabled: bool,
}

impl FeaturesSettings {
    pub fn set_defaults(&mut self) {
        self.final_glide_terrain = FinalGlideTerrain::TerrainLine;
        self.block_stf_enabled = false;
        self.nav_baro_altitude_enabled = true;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CirclingSettings {
    pub external_trigger_cruise_enabled: bool,
    pub cruise_to_circling_mode_switch_threshold: f64,
    pub circling_to_cruise_mode_switch_threshold: f64,
}

impl CirclingSettings {
    pub fn set_defaults(&mut self) {
        self.external_trigger_cruise_enabled = false;
        self.cruise_to_circling_mode_switch_threshold = 15.0;
        self.circling_to_cruise_mode_switch_threshold = 10.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TriState {
    False = 0,
    True,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct StfSettings {
    pub stf_mode: TriState,
    pub switch_threshold: f64,
}

impl StfSettings {
    pub fn set_defaults(&mut self) {
        self.stf_mode = TriState::Unknown;
        self.switch_threshold = 1.0;
    }

    pub fn set(&mut self, value: TriState) {
        self.stf_mode = value;
        self.switch_threshold = 60.0;
    }

    pub fn is_valid(&self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WaveSettings {
    pub enabled: bool,
}

impl WaveSettings {
    pub fn set_defaults(&mut self) {
        self.enabled = false;
    }
}

/// AverageEffTime ist ein uint8_t-Enum (15, 30, 60, 90, 120, 180); unbekannte Werte fallen auf 30 zurück.
pub const AE_15_SECONDS: u8 = 15;
pub const AE_30_SECONDS: u8 = 30;
pub const AE_60_SECONDS: u8 = 60;
pub const AE_90_SECONDS: u8 = 90;
pub const AE_2_MINUTES: u8 = 120;
pub const AE_3_MINUTES: u8 = 180;

/// Airspace/AirspaceComputerSettings.{hpp,cpp}
#[derive(Clone, Copy, Debug)]
pub struct AirspaceComputerSettings {
    pub enable_warnings: bool,
    pub warnings: AirspaceWarningConfig,
}

impl AirspaceComputerSettings {
    pub fn zeroed() -> Self {
        Self { enable_warnings: false, warnings: AirspaceWarningConfig::default() }
    }

    pub fn set_defaults(&mut self) {
        self.enable_warnings = true;
        self.warnings.set_defaults();
    }
}

/// TeamCode/Settings.hpp (`team_flarm_callsign` liest nur der InfoBox-Text, der Rechner nie)
#[derive(Clone, Copy, Debug)]
pub struct TeamCodeSettings {
    /// Reference waypoint id for code origin
    pub team_code_reference_waypoint: i32,
    /// StaticString<4>: höchstens 3 Zeichen plus NUL
    pub team_flarm_callsign: [u8; 4],
    pub team_code: basis_core::team_code::TeamCode,
    /// FlarmId des verfolgten Seglers (0 = nicht definiert)
    pub team_flarm_id: u32,
}

impl TeamCodeSettings {
    pub fn zeroed() -> Self {
        Self { team_code_reference_waypoint: 0, team_flarm_callsign: [0; 4], team_code: basis_core::team_code::TeamCode::zeroed(), team_flarm_id: 0 }
    }

    pub fn set_defaults(&mut self) {
        self.team_code_reference_waypoint = -1;
        self.team_flarm_callsign[0] = 0;
        self.team_code.clear();
        self.team_flarm_id = 0;
    }
}

/// Computer/Settings.hpp `RadioSettings` (Funkgerät-Fernsteuerung); Namen als StaticString<32> (Bytes bis zum ersten NUL)
#[derive(Clone, Copy, Debug)]
pub struct RadioSettings {
    pub active_frequency: RadioFrequency,
    pub standby_frequency: RadioFrequency,
    pub active_name: [u8; 32],
    pub standby_name: [u8; 32],
}

impl RadioSettings {
    pub fn zeroed() -> Self {
        Self {
            active_frequency: RadioFrequency::null(),
            standby_frequency: RadioFrequency::null(),
            active_name: [0; 32],
            standby_name: [0; 32],
        }
    }

    pub fn set_defaults(&mut self) {
        self.active_frequency.clear();
        self.standby_frequency.clear();
        self.active_name[0] = 0;
        self.standby_name[0] = 0;
    }
}

/// Computer/Settings.hpp `TransponderSettings` (Transponder-Fernsteuerung)
#[derive(Clone, Copy, Debug)]
pub struct TransponderSettings {
    pub transponder_code: TransponderCode,
    pub transponder_mode: TransponderMode,
}

impl TransponderSettings {
    pub fn zeroed() -> Self {
        Self { transponder_code: TransponderCode::new(0), transponder_mode: TransponderMode::null() }
    }

    pub fn set_defaults(&mut self) {
        self.transponder_code.clear();
        self.transponder_mode.clear();
    }
}

/// Computer/Settings.hpp `PlacesOfInterestSettings` (Heimatplatz, ATC-Bezug; Ausweichplätze nicht hier)
#[derive(Clone, Copy, Debug)]
pub struct PlacesOfInterestSettings {
    pub home_waypoint: i32,
    pub home_location_available: bool,
    pub home_location: GeoPoint,
    /// Bezugsort und Missweisung der "ATC-Radial"-InfoBox
    pub atc_reference: GeoPoint,
    pub magnetic_declination: Angle,
    pub home_elevation_available: bool,
    pub home_elevation: f64,
}

impl PlacesOfInterestSettings {
    pub fn zeroed() -> Self {
        Self {
            home_waypoint: 0,
            home_location_available: false,
            home_location: GeoPoint::zero(),
            atc_reference: GeoPoint::zero(),
            magnetic_declination: Angle::zero(),
            home_elevation_available: false,
            home_elevation: 0.0,
        }
    }

    pub fn clear_home(&mut self) {
        self.home_waypoint = -1;
        self.home_location_available = false;
        self.home_elevation_available = false;
    }

    pub fn set_defaults(&mut self) {
        self.clear_home();
        self.atc_reference.set_invalid();
        self.magnetic_declination = Angle::zero();
    }
}

#[derive(Clone, Debug)]
pub struct ComputerSettings {
    pub wind: WindSettings,
    pub polar: PolarSettings,
    pub features: FeaturesSettings,
    pub circling: CirclingSettings,
    pub stf_switch: StfSettings,
    pub wave: WaveSettings,
    pub average_eff_time: u8,
    pub forecast_temperature: Temperature,
    pub pressure: AtmosphericPressure,
    pub pressure_available: Validity,
    pub utc_offset: RoughTimeDelta,
    pub airspace: AirspaceComputerSettings,
    pub logger: LoggerSettings,
    /// Ab k13: Task/TaskBehaviour und Contest-Einstellungen (Computer/Settings.hpp `task`, `contest`).
    pub task: TaskBehaviour,
    pub contest: ContestSettings,
    pub team_code: TeamCodeSettings,
    pub poi: PlacesOfInterestSettings,
    pub radio: RadioSettings,
    pub transponder: TransponderSettings,
}

impl ComputerSettings {
    /// Gegenstück zu memset(0) vor SetDefaults().
    pub fn zeroed() -> Self {
        Self {
            wind: WindSettings::zeroed(),
            polar: PolarSettings::zeroed(),
            features: FeaturesSettings {
                final_glide_terrain: FinalGlideTerrain::Off,
                block_stf_enabled: false,
                nav_baro_altitude_enabled: false,
            },
            circling: CirclingSettings {
                external_trigger_cruise_enabled: false,
                cruise_to_circling_mode_switch_threshold: 0.0,
                circling_to_cruise_mode_switch_threshold: 0.0,
            },
            stf_switch: StfSettings { stf_mode: TriState::False, switch_threshold: 0.0 },
            wave: WaveSettings { enabled: false },
            average_eff_time: 0,
            forecast_temperature: Temperature::from_kelvin(0.0),
            pressure: AtmosphericPressure::pascal(0.0),
            pressure_available: Validity::default(),
            utc_offset: RoughTimeDelta::from_minutes(0),
            airspace: AirspaceComputerSettings::zeroed(),
            logger: LoggerSettings::zeroed(),
            task: TaskBehaviour::default_values(),
            contest: ContestSettings::default(),
            team_code: TeamCodeSettings::zeroed(),
            poi: PlacesOfInterestSettings::zeroed(),
            radio: RadioSettings::zeroed(),
            transponder: TransponderSettings::zeroed(),
        }
    }

    pub fn set_defaults(&mut self) {
        self.wind.set_defaults();
        self.polar.set_defaults();
        self.features.set_defaults();
        self.circling.set_defaults();
        self.wave.set_defaults();
        self.average_eff_time = AE_30_SECONDS;
        self.forecast_temperature = Temperature::from_celsius(25.0);
        self.pressure = AtmosphericPressure::standard();
        self.pressure_available.clear();
        // utc_offset = GetTimeZoneOffset() (Zeitzone des Rechners): vom Aufrufer zu setzen, hier 0 (UTC)
        self.utc_offset = RoughTimeDelta::from_minutes(0);
        self.airspace.set_defaults();
        self.logger.set_defaults();
        self.stf_switch.set_defaults();
        self.task.set_defaults();
        self.contest.set_defaults();
        self.team_code.set_defaults();
        self.poi.set_defaults();
        self.radio.set_defaults();
        self.transponder.set_defaults();
    }
}
