// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! w8a: die in w7a nicht übersetzten NMEAInfo-Teile: Acceleration.*, ExternalSettings.*, SwitchState.*,
//! VegaSwitchState.hpp, EngineState.hpp, DeviceInfo.hpp, TransponderCode.*, TransponderMode.hpp.
use crate::c_parse::strtoul;
use crate::flarm::StaticString;
use crate::validity::{Validity, SECOND};
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::TimeStamp;
use engine_airspace::radio_frequency::RadioFrequency;

// ---------------------------------------------------------------- Acceleration
#[derive(Clone, Copy, Debug, Default)]
pub struct AccelerationState {
    pub available: bool,
    pub real: bool,
    pub g_load: f64,
}

impl AccelerationState {
    pub fn reset(&mut self) {
        self.available = false;
    }
    pub fn provide_g_load(&mut self, g_load: f64, real: bool) {
        self.g_load = g_load;
        self.real = real;
        self.available = true;
    }
    pub fn complement(&mut self, add: &AccelerationState) {
        if add.available && (!self.available || (add.real && !self.real)) {
            self.real = add.real;
            self.g_load = add.g_load;
            self.available = add.available;
        }
    }
}

// ---------------------------------------------------------------- TransponderCode / Mode
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TransponderCode {
    pub value: u16,
}

impl TransponderCode {
    pub const fn null() -> Self {
        Self { value: 0o10000 }
    }
    pub const fn new(code: u16) -> Self {
        Self { value: code }
    }
    pub fn is_defined(&self) -> bool {
        self.value <= 0o7777
    }
    pub fn clear(&mut self) {
        *self = Self::null();
    }
    /// TransponderCode::Parse: ParseUnsigned(s, &endptr, 8); genau 4 Zeichen, danach Leerraum oder NUL.
    pub fn parse(s: &[u8]) -> Self {
        let mut buf = s.to_vec();
        buf.push(0);
        let (value, end) = strtoul(&buf, 0, 8);
        let mut result = Self::null();
        let c = buf[end.min(buf.len() - 1)];
        // IsWhitespaceOrNull: (unsigned char)ch <= 0x20 (util/CharUtil.hxx)
        let ws_or_null = c <= 0x20;
        if end == 4 && ws_or_null {
            result.value = (value as u32) as u16;
        }
        result
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum TransponderModeKind {
    #[default]
    Undefined = 0,
    Off = 1,
    Sby = 2,
    Gnd = 3,
    On = 4,
    Alt = 5,
    Ident = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TransponderMode {
    pub mode: TransponderModeKind,
}

impl TransponderMode {
    pub const fn null() -> Self {
        Self { mode: TransponderModeKind::Undefined }
    }
    pub const fn new(mode: TransponderModeKind) -> Self {
        Self { mode }
    }
    pub fn is_defined(&self) -> bool {
        self.mode != TransponderModeKind::Undefined
    }
    pub fn clear(&mut self) {
        *self = Self::null();
    }
}

// ---------------------------------------------------------------- ExternalSettings
#[derive(Clone, Debug)]
pub struct ExternalSettings {
    pub mac_cready_available: Validity,
    pub mac_cready: f64,
    pub ballast_fraction_available: Validity,
    pub ballast_fraction: f64,
    pub ballast_overload_available: Validity,
    pub ballast_overload: f64,
    pub wing_loading_available: Validity,
    pub ballast_litres: f64,
    pub ballast_litres_available: Validity,
    pub wing_loading: f64,
    pub bugs_available: Validity,
    pub bugs: f64,
    pub qnh_available: Validity,
    pub qnh: AtmosphericPressure,
    pub volume_available: Validity,
    pub volume: u32,
    pub has_active_frequency: Validity,
    pub active_frequency: RadioFrequency,
    pub active_freq_name: StaticString<32>,
    pub has_standby_frequency: Validity,
    pub standby_frequency: RadioFrequency,
    pub standby_freq_name: StaticString<32>,
    pub swap_frequencies: Validity,
    pub has_transponder_code: Validity,
    pub transponder_code: TransponderCode,
    pub has_transponder_mode: Validity,
    pub transponder_mode: TransponderMode,
}

impl ExternalSettings {
    /// Entspricht dem nullinitialisierten (memset) C++-Objekt.
    pub fn zeroed() -> Self {
        let z = Validity::default();
        Self {
            mac_cready_available: z,
            mac_cready: 0.0,
            ballast_fraction_available: z,
            ballast_fraction: 0.0,
            ballast_overload_available: z,
            ballast_overload: 0.0,
            wing_loading_available: z,
            ballast_litres: 0.0,
            ballast_litres_available: z,
            wing_loading: 0.0,
            bugs_available: z,
            bugs: 0.0,
            qnh_available: z,
            qnh: AtmosphericPressure::zero(),
            volume_available: z,
            volume: 0,
            has_active_frequency: z,
            active_frequency: RadioFrequency::null(),
            active_freq_name: StaticString::default(),
            has_standby_frequency: z,
            standby_frequency: RadioFrequency::null(),
            standby_freq_name: StaticString::default(),
            swap_frequencies: z,
            has_transponder_code: z,
            transponder_code: TransponderCode::new(0),
            has_transponder_mode: z,
            transponder_mode: TransponderMode::null(),
        }
    }

    pub fn clear(&mut self) {
        self.mac_cready_available.clear();
        self.ballast_fraction_available.clear();
        self.ballast_overload_available.clear();
        self.wing_loading_available.clear();
        self.bugs_available.clear();
        self.qnh_available.clear();
        self.volume_available.clear();
        self.has_active_frequency.clear();
        self.active_frequency.clear();
        self.active_freq_name.clear();
        self.has_standby_frequency.clear();
        self.standby_frequency.clear();
        self.standby_freq_name.clear();
        self.swap_frequencies.clear();
        self.has_transponder_code.clear();
        self.transponder_code.clear();
        self.has_transponder_mode.clear();
        self.transponder_mode.clear();
        self.ballast_litres_available.clear();
    }

    /// Die Einstellungen verfallen nicht.
    pub fn expire(&mut self, _time: TimeStamp) {}

    pub fn complement(&mut self, add: &ExternalSettings) {
        if add.mac_cready_available.modified(&self.mac_cready_available) {
            self.mac_cready = add.mac_cready;
            self.mac_cready_available = add.mac_cready_available;
        }
        if add.ballast_fraction_available.modified(&self.ballast_fraction_available) {
            self.ballast_fraction = add.ballast_fraction;
            self.ballast_fraction_available = add.ballast_fraction_available;
        }
        if add.wing_loading_available.modified(&self.wing_loading_available) {
            self.wing_loading = add.wing_loading;
            self.wing_loading_available = add.wing_loading_available;
        }
        if add.ballast_overload_available.modified(&self.ballast_overload_available) {
            self.ballast_overload = add.ballast_overload;
            self.ballast_overload_available = add.ballast_overload_available;
        }
        if add.ballast_litres_available.modified(&self.ballast_litres_available) {
            self.ballast_litres = add.ballast_litres;
            self.ballast_litres_available = add.ballast_litres_available;
        }
        if add.bugs_available.modified(&self.bugs_available) {
            self.bugs = add.bugs;
            self.bugs_available = add.bugs_available;
        }
        if add.qnh_available.modified(&self.qnh_available) {
            self.qnh = add.qnh;
            self.qnh_available = add.qnh_available;
        }
        if add.volume_available.modified(&self.volume_available) {
            self.volume = add.volume;
            self.volume_available = add.volume_available;
        }
        if add.has_active_frequency.modified(&self.has_active_frequency) && add.active_frequency.is_defined() {
            self.has_active_frequency = add.has_active_frequency;
            self.active_frequency = add.active_frequency;
            self.active_freq_name = add.active_freq_name.clone();
        }
        if add.has_standby_frequency.modified(&self.has_standby_frequency) && add.standby_frequency.is_defined() {
            self.has_standby_frequency = add.has_standby_frequency;
            self.standby_frequency = add.standby_frequency;
            self.standby_freq_name = add.standby_freq_name.clone();
        }
        if add.swap_frequencies.modified(&self.swap_frequencies) {
            self.swap_frequencies = add.swap_frequencies;
        }
        if add.has_transponder_code.modified(&self.has_transponder_code) && add.transponder_code.is_defined() {
            self.has_transponder_code = add.has_transponder_code;
            self.transponder_code = add.transponder_code;
        }
        if add.has_transponder_mode.modified(&self.has_transponder_mode) && add.transponder_mode.is_defined() {
            self.has_transponder_mode = add.has_transponder_mode;
            self.transponder_mode = add.transponder_mode;
        }
    }

    pub fn compare_mac_cready(&self, value: f64) -> bool {
        self.mac_cready_available.is_valid() && (self.mac_cready - value).abs() <= 0.05
    }
    pub fn compare_ballast_fraction(&self, value: f64) -> bool {
        self.ballast_fraction_available.is_valid() && (self.ballast_fraction - value).abs() <= 0.01
    }
    pub fn compare_ballast_overload(&self, value: f64) -> bool {
        self.ballast_overload_available.is_valid() && (self.ballast_overload - value).abs() <= 0.01
    }
    pub fn compare_ballast_litres(&self, value: f64) -> bool {
        self.ballast_litres_available.is_valid() && (self.ballast_litres - value).abs() <= 0.05
    }
    pub fn compare_wing_loading(&self, value: f64) -> bool {
        self.wing_loading_available.is_valid() && (self.wing_loading - value).abs() <= 0.5
    }
    pub fn compare_bugs(&self, value: f64) -> bool {
        self.bugs_available.is_valid() && (self.bugs - value).abs() <= 0.01
    }
    pub fn compare_qnh(&self, value: AtmosphericPressure) -> bool {
        self.qnh_available.is_valid() && (self.qnh.value - value.value).abs() <= 0.5
    }
    pub fn compare_volume(&self, value: u32) -> bool {
        // abs(int(volume) - int(value)) < 3, int-Subtraktion wrappt auf arm64
        self.volume_available.is_valid() && ((self.volume as i32).wrapping_sub(value as i32)).wrapping_abs() < 3
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_mac_cready(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 0.0 || value > 20.0 {
            return false;
        }
        if self.compare_mac_cready(value) {
            return false;
        }
        self.mac_cready = value;
        self.mac_cready_available.update(time);
        true
    }
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_ballast_litres(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 0.0 || value > 1000.0 {
            return false;
        }
        if self.compare_ballast_litres(value) {
            return false;
        }
        self.ballast_litres = value;
        self.ballast_litres_available.update(time);
        true
    }
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_ballast_fraction(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 0.0 || value > 1.0 {
            return false;
        }
        if self.compare_ballast_fraction(value) {
            return false;
        }
        self.ballast_fraction = value;
        self.ballast_fraction_available.update(time);
        true
    }
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_ballast_overload(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 0.8 || value > 5.0 {
            return false;
        }
        if self.compare_ballast_overload(value) {
            return false;
        }
        self.ballast_overload = value;
        self.ballast_overload_available.update(time);
        true
    }
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_wing_loading(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 1.0 || value > 200.0 {
            return false;
        }
        if self.compare_wing_loading(value) {
            return false;
        }
        self.wing_loading = value;
        self.wing_loading_available.update(time);
        true
    }
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn provide_bugs(&mut self, value: f64, time: TimeStamp) -> bool {
        if value < 0.5 || value > 1.0 {
            return false;
        }
        if self.compare_bugs(value) {
            return false;
        }
        self.bugs = value;
        self.bugs_available.update(time);
        true
    }
    pub fn provide_qnh(&mut self, value: AtmosphericPressure, time: TimeStamp) -> bool {
        if value.value < 500.0 || value.value > 1500.0 {
            return false;
        }
        if self.compare_qnh(value) {
            return false;
        }
        self.qnh = value;
        self.qnh_available.update(time);
        true
    }
    pub fn provide_volume(&mut self, value: u32, time: TimeStamp) -> bool {
        if value > 100 {
            return false;
        }
        if self.compare_volume(value) {
            return false;
        }
        self.volume = value;
        self.volume_available.update(time);
        true
    }
}

// ---------------------------------------------------------------- SwitchState / VegaSwitchState
pub const INPUT_FLAP_POSITIVE: u32 = 1 << 0;
pub const INPUT_FLAP_ZERO: u32 = 1 << 1;
pub const INPUT_FLAP_NEGATIVE: u32 = 1 << 2;
pub const INPUT_AIRBRAKE_NOT_LOCKED: u32 = 1 << 6;
pub const INPUT_AIRBRAKE_LOCKED: u32 = 1 << 21;
pub const INPUT_USER_SWITCH_UP: u32 = 1 << 23;
pub const INPUT_USER_SWITCH_MIDDLE: u32 = 1 << 24;
pub const INPUT_USER_SWITCH_DOWN: u32 = 1 << 25;
pub const OUTPUT_CIRCLING: u32 = 1 << 0;
pub const OUTPUT_FLAP_LANDING: u32 = 1 << 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VegaSwitchState {
    pub inputs: u32,
    pub outputs: u32,
}

impl VegaSwitchState {
    pub fn is_defined(&self) -> bool {
        self.inputs != 0 || self.outputs != 0
    }
    pub fn reset(&mut self) {
        self.inputs = 0;
        self.outputs = 0;
    }
    pub fn complement(&mut self, add: &VegaSwitchState) {
        if !self.is_defined() {
            *self = *add;
        }
    }
    pub fn get_flap_positive(&self) -> bool { self.inputs & INPUT_FLAP_POSITIVE != 0 }
    pub fn get_flap_zero(&self) -> bool { self.inputs & INPUT_FLAP_ZERO != 0 }
    pub fn get_flap_negative(&self) -> bool { self.inputs & INPUT_FLAP_NEGATIVE != 0 }
    pub fn get_airbrake_not_locked(&self) -> bool { self.inputs & INPUT_AIRBRAKE_NOT_LOCKED != 0 }
    pub fn get_airbrake_locked(&self) -> bool { self.inputs & INPUT_AIRBRAKE_LOCKED != 0 }
    pub fn get_user_switch_up(&self) -> bool { self.inputs & INPUT_USER_SWITCH_UP != 0 }
    pub fn get_user_switch_middle(&self) -> bool { self.inputs & INPUT_USER_SWITCH_MIDDLE != 0 }
    pub fn get_user_switch_down(&self) -> bool { self.inputs & INPUT_USER_SWITCH_DOWN != 0 }
    pub fn get_circling(&self) -> bool { self.outputs & OUTPUT_CIRCLING != 0 }
    pub fn get_flap_landing(&self) -> bool { self.outputs & OUTPUT_FLAP_LANDING != 0 }
}

pub const FLIGHT_UNKNOWN: u8 = 0;
pub const FLIGHT_CIRCLING: u8 = 1;
pub const FLIGHT_CRUISE: u8 = 2;
pub const FLAP_UNKNOWN: u8 = 0;
pub const FLAP_POSITIVE: u8 = 1;
pub const FLAP_NEUTRAL: u8 = 2;
pub const FLAP_NEGATIVE: u8 = 3;
pub const FLAP_LANDING: u8 = 4;
pub const USER_UNKNOWN: u8 = 0;
pub const USER_UP: u8 = 1;
pub const USER_MIDDLE: u8 = 2;
pub const USER_DOWN: u8 = 3;
pub const AIRBRAKE_UNKNOWN: u8 = 0;
pub const AIRBRAKE_LOCKED: u8 = 1;
pub const AIRBRAKE_NOT_LOCKED: u8 = 2;

#[derive(Clone, Copy, Debug, Default)]
pub struct SwitchState {
    pub flight_mode: u8,
    pub flap_position: u8,
    pub user_switch: u8,
    pub airbrake_state: u8,
    pub vega: VegaSwitchState,
}

impl SwitchState {
    pub fn reset(&mut self) {
        self.flight_mode = FLIGHT_UNKNOWN;
        self.flap_position = FLAP_UNKNOWN;
        self.user_switch = USER_UNKNOWN;
        self.airbrake_state = AIRBRAKE_UNKNOWN;
        self.vega.reset();
    }
    pub fn complement(&mut self, add: &SwitchState) {
        if self.flight_mode == FLIGHT_UNKNOWN {
            self.flight_mode = add.flight_mode;
        }
        if self.flap_position == FLAP_UNKNOWN {
            self.flap_position = add.flap_position;
        }
        if self.user_switch == USER_UNKNOWN {
            self.user_switch = add.user_switch;
        }
        if self.airbrake_state == AIRBRAKE_UNKNOWN {
            self.airbrake_state = add.airbrake_state;
        }
        self.vega.complement(&add.vega);
    }
}

// ---------------------------------------------------------------- EngineState
#[derive(Clone, Copy, Debug)]
pub struct EngineState {
    pub ignitions_per_second_available: Validity,
    pub ignitions_per_second: f32,
    pub revolutions_per_second_available: Validity,
    pub revolutions_per_second: f32,
    pub cht_temperature_available: Validity,
    pub cht_temperature: Temperature,
    pub egt_temperature_available: Validity,
    pub egt_temperature: Temperature,
}

impl Default for EngineState {
    fn default() -> Self {
        let z = Validity::default();
        Self {
            ignitions_per_second_available: z,
            ignitions_per_second: 0.0,
            revolutions_per_second_available: z,
            revolutions_per_second: 0.0,
            cht_temperature_available: z,
            cht_temperature: Temperature::from_kelvin(0.0),
            egt_temperature_available: z,
            egt_temperature: Temperature::from_kelvin(0.0),
        }
    }
}

impl EngineState {
    pub fn clear(&mut self) {
        self.ignitions_per_second_available.clear();
        self.revolutions_per_second_available.clear();
        self.cht_temperature_available.clear();
        self.egt_temperature_available.clear();
    }
    pub fn reset(&mut self) {
        self.clear();
    }
    pub fn expire(&mut self, clock: TimeStamp) {
        self.ignitions_per_second_available.expire(clock, 3 * SECOND);
        self.revolutions_per_second_available.expire(clock, 3 * SECOND);
        self.cht_temperature_available.expire(clock, 3 * SECOND);
        self.egt_temperature_available.expire(clock, 3 * SECOND);
    }
    pub fn complement(&mut self, add: &EngineState) {
        if self.ignitions_per_second_available.complement(&add.ignitions_per_second_available) {
            self.ignitions_per_second = add.ignitions_per_second;
        }
        if self.revolutions_per_second_available.complement(&add.revolutions_per_second_available) {
            self.revolutions_per_second = add.revolutions_per_second;
        }
        if self.cht_temperature_available.complement(&add.cht_temperature_available) {
            self.cht_temperature = add.cht_temperature;
        }
        if self.egt_temperature_available.complement(&add.egt_temperature_available) {
            self.egt_temperature = add.egt_temperature;
        }
    }
}

// ---------------------------------------------------------------- DeviceInfo
#[derive(Clone, Debug, Default)]
pub struct DeviceInfo {
    pub product: StaticString<16>,
    pub serial: StaticString<16>,
    pub hardware_version: StaticString<16>,
    pub software_version: StaticString<16>,
}

impl DeviceInfo {
    pub fn clear(&mut self) {
        self.product.clear();
        self.serial.clear();
        self.hardware_version.clear();
        self.software_version.clear();
    }
}
