// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA-Zustandsstrukturen, die die Rechner in `src/Computer` lesen und schreiben:
//! NMEA/MoreData, Derived (TerrainInfo, TeamInfo, AirspaceWarningsInfo, DerivedInfo), VarioInfo,
//! ClimbInfo, ClimbHistory, CirclingInfo, FlyingState, LiftDatabase, ThermalLocator (Info/Source),
//! TeamCode (nur Clear/IsDefined) sowie Computer/WaveResult.hpp.
//! Entspricht dem C++-Aufbau; `zeroed()` ist das Gegenstück zu `memset(0)`, `reset()` zu `Reset()`.

use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::{BrokenDateTime, TimeStamp};
use engine_contest::contest_statistics::ContestStatistics;
use engine_glide::navigation::trace_history::TraceHistory;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::thermal_band::thermal_encounter_band::ThermalEncounterBand;
use engine_glide::thermal_band::thermal_encounter_collection::ThermalEncounterCollection;
use engine_route::route_planner::StaticRoute;
use engine_task::stats::common_stats::CommonStats;
use engine_task::stats::task_stats::TaskStats;
use geo_core::{GeoPoint, GeoVector, SpeedVector};
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;
use std::ops::{Deref, DerefMut};

pub const INVALID_GR: f64 = 999.0;

// ---------------------------------------------------------------- MoreData
#[derive(Clone)]
pub struct MoreData {
    pub info: NmeaInfo,
    pub nav_altitude: f64,
    pub energy_height: f64,
    pub te_altitude: f64,
    pub gps_vario: f64,
    pub gps_vario_available: Validity,
    pub brutto_vario: f64,
    pub brutto_vario_available: Validity,
}

impl Deref for MoreData {
    type Target = NmeaInfo;
    fn deref(&self) -> &NmeaInfo {
        &self.info
    }
}
impl DerefMut for MoreData {
    fn deref_mut(&mut self) -> &mut NmeaInfo {
        &mut self.info
    }
}

impl MoreData {
    /// Gegenstück zu `memset(&more_data, 0, sizeof)`.
    pub fn zeroed() -> Self {
        Self {
            info: NmeaInfo::zeroed(),
            nav_altitude: 0.0,
            energy_height: 0.0,
            te_altitude: 0.0,
            gps_vario: 0.0,
            gps_vario_available: Validity::default(),
            brutto_vario: 0.0,
            brutto_vario_available: Validity::default(),
        }
    }

    pub fn reset(&mut self) {
        self.nav_altitude = 0.0;
        self.energy_height = 0.0;
        self.te_altitude = 0.0;
        self.gps_vario = 0.0;
        self.gps_vario_available.clear();
        self.info.netto_vario = 0.0;
        self.brutto_vario = 0.0;
        self.brutto_vario_available.clear();
        self.info.reset();
    }

    pub fn nav_altitude_available(&self) -> bool {
        self.info.baro_altitude_available.is_valid() || self.info.gps_altitude_available.is_valid()
    }
}

// ---------------------------------------------------------------- VarioInfo, LiftDatabase
#[derive(Clone, Copy, Debug)]
pub struct LiftDatabase(pub [f64; 36]);

impl LiftDatabase {
    pub fn clear(&mut self) {
        self.0 = [0.0; 36];
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VarioInfo {
    pub sink_rate: f64,
    pub average: f64,
    pub netto_average: f64,
    pub gr: f64,
    pub cruise_gr: f64,
    pub average_gr: f64,
    pub ld_vario: f64,
    pub lift_database: LiftDatabase,
}

impl VarioInfo {
    pub fn zeroed() -> Self {
        Self {
            sink_rate: 0.0,
            average: 0.0,
            netto_average: 0.0,
            gr: 0.0,
            cruise_gr: 0.0,
            average_gr: 0.0,
            ld_vario: 0.0,
            lift_database: LiftDatabase([0.0; 36]),
        }
    }

    pub fn clear(&mut self) {
        self.sink_rate = 0.0;
        self.average = 0.0;
        self.netto_average = 0.0;
        self.cruise_gr = INVALID_GR;
        self.average_gr = 0.0;
        self.gr = INVALID_GR;
        self.ld_vario = INVALID_GR;
        self.lift_database.clear();
    }
}

// ---------------------------------------------------------------- ClimbInfo, ClimbHistory
#[derive(Clone, Copy, Debug)]
pub struct OneClimbInfo {
    pub start_time: TimeStamp,
    pub end_time: TimeStamp,
    pub duration: f64,
    pub gain: f64,
    pub start_altitude: f64,
    pub lift_rate: f64,
}

impl OneClimbInfo {
    pub fn zeroed() -> Self {
        Self {
            start_time: TimeStamp::new(0.0),
            end_time: TimeStamp::new(0.0),
            duration: 0.0,
            gain: 0.0,
            start_altitude: 0.0,
            lift_rate: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.duration = 0.0;
        self.gain = 0.0;
        self.lift_rate = 0.0;
        self.start_altitude = 0.0;
    }

    pub fn is_defined(&self) -> bool {
        self.duration > 0.0
    }

    pub fn calculate_duration(&mut self) {
        self.duration = self.end_time - self.start_time;
    }

    pub fn calculate_lift_rate(&mut self) {
        self.lift_rate = if self.is_defined() { self.gain / self.duration } else { 0.0 };
    }

    pub fn calculate_all(&mut self) {
        self.calculate_duration();
        self.calculate_lift_rate();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClimbInfo {
    pub current_thermal: OneClimbInfo,
    pub last_thermal: OneClimbInfo,
    pub last_thermal_average_smooth: f64,
}

impl ClimbInfo {
    pub fn zeroed() -> Self {
        Self {
            current_thermal: OneClimbInfo::zeroed(),
            last_thermal: OneClimbInfo::zeroed(),
            last_thermal_average_smooth: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.current_thermal.clear();
        self.last_thermal.clear();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClimbHistory {
    pub vario: [f64; ClimbHistory::SIZE],
    pub count: [u16; ClimbHistory::SIZE],
}

impl ClimbHistory {
    pub const SIZE: usize = 100;

    pub fn zeroed() -> Self {
        Self { vario: [0.0; Self::SIZE], count: [0; Self::SIZE] }
    }

    pub fn clear(&mut self) {
        self.vario = [0.0; Self::SIZE];
        self.count = [0; Self::SIZE];
    }

    pub fn add(&mut self, speed: u32, vario: f64) {
        let s = speed as usize;
        if s >= Self::SIZE {
            return;
        }
        if self.count[s] >= 0x8000 {
            self.vario[s] /= 2.0;
            self.count[s] /= 2;
        }
        self.vario[s] += vario;
        self.count[s] += 1;
    }

    pub fn check(&self, speed: u32) -> bool {
        (speed as usize) < Self::SIZE && self.count[speed as usize] > 0
    }

    pub fn get(&self, speed: u32) -> f64 {
        self.vario[speed as usize] / (self.count[speed as usize] as f64)
    }
}

// ---------------------------------------------------------------- CirclingInfo
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CirclingMode {
    Cruise = 0,
    PossibleClimb,
    Climb,
    PossibleCruise,
}

#[derive(Clone, Copy, Debug)]
pub struct CirclingInfo {
    pub turn_rate: Angle,
    pub turn_rate_heading: Angle,
    pub turn_rate_smoothed: Angle,
    pub turn_rate_heading_smoothed: Angle,
    pub climb_start_location: GeoPoint,
    pub climb_start_altitude: f64,
    pub climb_start_altitude_te: f64,
    pub climb_start_time: TimeStamp,
    pub cruise_start_location: GeoPoint,
    pub cruise_start_altitude: f64,
    pub cruise_start_altitude_te: f64,
    pub cruise_start_time: TimeStamp,
    pub turn_mode: CirclingMode,
    pub turning: bool,
    pub circling: bool,
    pub circling_percentage: f64,
    pub circling_climb_percentage: f64,
    pub noncircling_climb_percentage: f64,
    pub time_cruise: f64,
    pub time_circling: f64,
    pub time_climb_circling: f64,
    pub time_climb_noncircling: f64,
    pub max_height_gain: f64,
    pub total_height_gain: f64,
}

impl CirclingInfo {
    pub fn zeroed() -> Self {
        Self {
            turn_rate: Angle::zero(),
            turn_rate_heading: Angle::zero(),
            turn_rate_smoothed: Angle::zero(),
            turn_rate_heading_smoothed: Angle::zero(),
            climb_start_location: GeoPoint::zero(),
            climb_start_altitude: 0.0,
            climb_start_altitude_te: 0.0,
            climb_start_time: TimeStamp::new(0.0),
            cruise_start_location: GeoPoint::zero(),
            cruise_start_altitude: 0.0,
            cruise_start_altitude_te: 0.0,
            cruise_start_time: TimeStamp::new(0.0),
            turn_mode: CirclingMode::Cruise,
            turning: false,
            circling: false,
            circling_percentage: 0.0,
            circling_climb_percentage: 0.0,
            noncircling_climb_percentage: 0.0,
            time_cruise: 0.0,
            time_circling: 0.0,
            time_climb_circling: 0.0,
            time_climb_noncircling: 0.0,
            max_height_gain: 0.0,
            total_height_gain: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.turning = false;
        self.circling = false;
        self.turn_rate = Angle::zero();
        self.turn_rate_heading = Angle::zero();
        self.time_cruise = 0.0;
        self.time_circling = 0.0;
        self.time_climb_noncircling = 0.0;
        self.time_climb_circling = 0.0;
        self.total_height_gain = 0.0;
        self.cruise_start_time = TimeStamp::undefined();
        self.climb_start_time = TimeStamp::undefined();
        self.max_height_gain = 0.0;
        self.turn_rate_smoothed = Angle::zero();
        self.turn_rate_heading_smoothed = Angle::zero();
        self.turn_mode = CirclingMode::Cruise;
        self.circling_percentage = -1.0;
        self.noncircling_climb_percentage = -1.0;
        self.circling_climb_percentage = -1.0;
    }

    pub fn turning_left(&self) -> bool {
        self.turn_rate_smoothed.is_negative()
    }
}

// ---------------------------------------------------------------- FlyingState
#[derive(Clone, Copy, Debug)]
pub struct FlyingState {
    pub flying: bool,
    pub on_ground: bool,
    pub powered: bool,
    pub flight_time: f64,
    pub takeoff_time: TimeStamp,
    pub takeoff_location: GeoPoint,
    pub takeoff_altitude: f64,
    pub release_time: TimeStamp,
    pub power_on_time: TimeStamp,
    pub power_off_time: TimeStamp,
    pub release_location: GeoPoint,
    pub power_on_location: GeoPoint,
    pub power_off_location: GeoPoint,
    pub far_location: GeoPoint,
    pub far_distance: f64,
    pub landing_time: TimeStamp,
    pub landing_location: GeoPoint,
}

impl FlyingState {
    pub fn zeroed() -> Self {
        Self {
            flying: false,
            on_ground: false,
            powered: false,
            flight_time: 0.0,
            takeoff_time: TimeStamp::new(0.0),
            takeoff_location: GeoPoint::zero(),
            takeoff_altitude: 0.0,
            release_time: TimeStamp::new(0.0),
            power_on_time: TimeStamp::new(0.0),
            power_off_time: TimeStamp::new(0.0),
            release_location: GeoPoint::zero(),
            power_on_location: GeoPoint::zero(),
            power_off_location: GeoPoint::zero(),
            far_location: GeoPoint::zero(),
            far_distance: 0.0,
            landing_time: TimeStamp::new(0.0),
            landing_location: GeoPoint::zero(),
        }
    }

    pub fn reset(&mut self) {
        self.flying = false;
        self.on_ground = false;
        self.powered = false;
        self.flight_time = 0.0;
        self.takeoff_time = TimeStamp::undefined();
        self.takeoff_location.set_invalid();
        self.release_time = TimeStamp::undefined();
        self.release_location.set_invalid();
        self.power_on_time = TimeStamp::undefined();
        self.power_on_location.set_invalid();
        self.power_off_time = TimeStamp::undefined();
        self.power_off_location.set_invalid();
        self.far_location.set_invalid();
        self.far_distance = -1.0;
        self.landing_time = TimeStamp::undefined();
        self.landing_location.set_invalid();
    }

    pub fn has_taken_off(&self) -> bool {
        self.takeoff_time.is_defined()
    }

    pub fn is_towing(&self) -> bool {
        self.flying && !self.release_time.is_defined()
    }

    pub fn is_gliding(&self) -> bool {
        self.flying && !self.powered && !self.is_towing()
    }
}

// ---------------------------------------------------------------- ThermalLocatorInfo
#[derive(Clone, Copy, Debug)]
pub struct ThermalSource {
    pub location: GeoPoint,
    pub ground_height: f64,
    pub lift_rate: f64,
    pub time: TimeStamp,
}

impl ThermalSource {
    pub fn zeroed() -> Self {
        Self {
            location: GeoPoint::zero(),
            ground_height: 0.0,
            lift_rate: 0.0,
            time: TimeStamp::new(0.0),
        }
    }

    pub fn calculate_adjusted_location(&self, altitude: f64, wind: &SpeedVector) -> GeoPoint {
        let dh = altitude - self.ground_height;
        let t = dh / self.lift_rate;
        geo_core::earth_math::find_latitude_longitude(&self.location, wind.bearing.reciprocal(), wind.norm * t)
    }
}

#[derive(Clone, Debug)]
pub struct ThermalLocatorInfo {
    pub estimate_location: GeoPoint,
    pub estimate_valid: bool,
    pub sources: Vec<ThermalSource>,
}

impl ThermalLocatorInfo {
    pub const MAX_SOURCES: usize = 20;

    pub fn zeroed() -> Self {
        Self { estimate_location: GeoPoint::zero(), estimate_valid: false, sources: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.estimate_valid = false;
        self.sources.clear();
    }

    /// AllocateSource(): freien Platz anhängen, sonst den ältesten Eintrag (erstes Minimum) liefern.
    pub fn allocate_source(&mut self) -> &mut ThermalSource {
        if self.sources.len() < Self::MAX_SOURCES {
            self.sources.push(ThermalSource::zeroed());
            let n = self.sources.len();
            return &mut self.sources[n - 1];
        }
        let mut oldest = 0usize;
        for i in 1..self.sources.len() {
            // std::min_element: ersetzt nur bei streng kleiner
            if self.sources[i].time < self.sources[oldest].time {
                oldest = i;
            }
        }
        &mut self.sources[oldest]
    }
}

// ---------------------------------------------------------------- Wave (Computer/WaveResult.hpp)
#[derive(Clone, Copy, Debug)]
pub struct WaveInfo {
    pub location: GeoPoint,
    pub a: GeoPoint,
    pub b: GeoPoint,
    pub normal: Angle,
    pub time: TimeStamp,
}

impl WaveInfo {
    pub fn zeroed() -> Self {
        Self {
            location: GeoPoint::zero(),
            a: GeoPoint::zero(),
            b: GeoPoint::zero(),
            normal: Angle::zero(),
            time: TimeStamp::new(0.0),
        }
    }

    pub fn undefined() -> Self {
        let mut r = Self::zeroed();
        r.location = GeoPoint::invalid();
        r
    }

    pub fn is_defined(&self) -> bool {
        self.location.is_valid()
    }

    pub fn get_length(&self) -> f64 {
        self.a.distance_s(&self.b)
    }
}

#[derive(Clone, Debug)]
pub struct WaveResult {
    pub waves: Vec<WaveInfo>,
}

impl WaveResult {
    pub const MAX_WAVES: usize = 32;

    pub fn clear(&mut self) {
        self.waves.clear();
    }
}

// ---------------------------------------------------------------- TeamCode (nur Clear/IsDefined)
#[derive(Clone, Copy, Debug)]
pub struct TeamCode {
    pub code: [u8; 10],
}

impl TeamCode {
    pub fn zeroed() -> Self {
        Self { code: [0; 10] }
    }

    pub fn clear(&mut self) {
        self.code[0] = 0;
    }

    pub fn is_defined(&self) -> bool {
        self.code[0] != 0
    }
}

// ---------------------------------------------------------------- Derived.hpp
#[derive(Clone, Copy, Debug)]
pub struct TerrainInfo {
    pub terrain_valid: bool,
    pub terrain_base_valid: bool,
    pub altitude_agl_valid: bool,
    pub terrain_altitude: f64,
    pub terrain_base: f64,
    pub altitude_agl: f64,
    pub terrain_warning_location: GeoPoint,
}

impl TerrainInfo {
    pub fn zeroed() -> Self {
        Self {
            terrain_valid: false,
            terrain_base_valid: false,
            altitude_agl_valid: false,
            terrain_altitude: 0.0,
            terrain_base: 0.0,
            altitude_agl: 0.0,
            terrain_warning_location: GeoPoint::zero(),
        }
    }

    pub fn clear(&mut self) {
        self.terrain_valid = false;
        self.terrain_base_valid = false;
        self.altitude_agl_valid = false;
        self.altitude_agl = 0.0;
        self.terrain_warning_location.set_invalid();
    }

    pub fn get_terrain_base_fallback(&self) -> f64 {
        if self.terrain_base_valid { self.terrain_base } else { self.terrain_altitude }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TeamInfo {
    pub teammate_available: bool,
    pub flarm_teammate_code_current: bool,
    pub own_teammate_code: TeamCode,
    pub teammate_vector: GeoVector,
    pub teammate_location: GeoPoint,
    pub flarm_teammate_code: TeamCode,
}

impl TeamInfo {
    pub fn zeroed() -> Self {
        Self {
            teammate_available: false,
            flarm_teammate_code_current: false,
            own_teammate_code: TeamCode::zeroed(),
            teammate_vector: GeoVector::new(0.0, Angle::zero()),
            teammate_location: GeoPoint::zero(),
            flarm_teammate_code: TeamCode::zeroed(),
        }
    }

    pub fn clear(&mut self) {
        self.teammate_available = false;
        self.own_teammate_code.clear();
        self.flarm_teammate_code.clear();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AirspaceWarningsInfo {
    pub latest: Validity,
}

impl AirspaceWarningsInfo {
    pub fn clear(&mut self) {
        self.latest.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WindSource {
    None = 0,
    Manual,
    Circling,
    Ekf,
    External,
}

#[derive(Clone)]
pub struct DerivedInfo {
    pub vario: VarioInfo,
    pub climb: ClimbInfo,
    pub circling_info: CirclingInfo,
    pub terrain: TerrainInfo,
    pub team: TeamInfo,
    pub date_time_local: BrokenDateTime,
    pub v_stf: f64,
    pub pressure: AtmosphericPressure,
    pub pressure_available: Validity,
    pub climb_history: ClimbHistory,
    pub wave: WaveResult,
    pub estimated_wind_available: Validity,
    pub estimated_wind: SpeedVector,
    pub wind_available: Validity,
    pub wind: SpeedVector,
    pub wind_source: WindSource,
    pub head_wind_available: Validity,
    pub head_wind: f64,
    pub auto_zoom_distance: f64,
    pub sun_data_available: Validity,
    pub sun_azimuth: Angle,
    pub task_stats: TaskStats,
    pub ordered_task_stats: TaskStats,
    pub common_stats: CommonStats,
    pub contest_stats: ContestStatistics,
    pub flight: FlyingState,
    pub thermal_encounter_band: ThermalEncounterBand,
    pub thermal_encounter_collection: ThermalEncounterCollection,
    pub thermal_locator: ThermalLocatorInfo,
    pub trace_history: TraceHistory,
    pub auto_mac_cready_available: Validity,
    pub auto_mac_cready: f64,
    pub glide_polar_safety: GlidePolar,
    pub airspace_warnings: AirspaceWarningsInfo,
    pub planned_route: StaticRoute,
    pub next_leg_eq_thermal: f64,
}

impl DerivedInfo {
    /// Gegenstück zu `memset(&derived, 0, sizeof)` (alle Felder 0, Zeitstempel 0 statt undefiniert).
    pub fn zeroed() -> Self {
        Self {
            vario: VarioInfo::zeroed(),
            climb: ClimbInfo::zeroed(),
            circling_info: CirclingInfo::zeroed(),
            terrain: TerrainInfo::zeroed(),
            team: TeamInfo::zeroed(),
            date_time_local: BrokenDateTime::invalid(),
            v_stf: 0.0,
            pressure: AtmosphericPressure::pascal(0.0),
            pressure_available: Validity::default(),
            climb_history: ClimbHistory::zeroed(),
            wave: WaveResult { waves: Vec::new() },
            estimated_wind_available: Validity::default(),
            estimated_wind: SpeedVector::zero(),
            wind_available: Validity::default(),
            wind: SpeedVector::zero(),
            wind_source: WindSource::None,
            head_wind_available: Validity::default(),
            head_wind: 0.0,
            auto_zoom_distance: 0.0,
            sun_data_available: Validity::default(),
            sun_azimuth: Angle::zero(),
            task_stats: TaskStats::default(),
            ordered_task_stats: TaskStats::default(),
            common_stats: CommonStats::default(),
            contest_stats: ContestStatistics::default(),
            flight: FlyingState::zeroed(),
            thermal_encounter_band: ThermalEncounterBand::new(),
            thermal_encounter_collection: ThermalEncounterCollection::new(),
            thermal_locator: ThermalLocatorInfo::zeroed(),
            trace_history: TraceHistory::new(),
            auto_mac_cready_available: Validity::default(),
            auto_mac_cready: 0.0,
            glide_polar_safety: GlidePolar::invalid(),
            airspace_warnings: AirspaceWarningsInfo { latest: Validity::default() },
            planned_route: StaticRoute::new(),
            next_leg_eq_thermal: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.date_time_local = BrokenDateTime::invalid();
        self.vario.clear();
        self.climb.clear();
        self.circling_info.clear();
        self.team.clear();
        self.terrain.clear();
        self.team.clear();
        self.pressure_available.clear();
        self.climb_history.clear();
        self.wave.clear();
        self.estimated_wind_available.clear();
        self.wind_available.clear();
        self.wind_source = WindSource::None;
        self.head_wind_available.clear();
        self.sun_data_available.clear();
        self.task_stats.reset();
        self.ordered_task_stats.reset();
        self.common_stats.reset();
        self.contest_stats.reset();
        self.flight.reset();
        self.thermal_encounter_band.reset();
        self.thermal_encounter_collection.reset();
        self.thermal_locator.clear();
        self.trace_history.clear();
        self.auto_mac_cready_available.clear();
        self.glide_polar_safety = GlidePolar::invalid();
        self.airspace_warnings.clear();
        self.planned_route.clear();
    }

    pub fn expire(&mut self, time: TimeStamp) {
        use nmea::validity::{HOUR, SECOND};
        self.estimated_wind_available.expire(time, HOUR);
        self.head_wind_available.expire(time, 3 * SECOND);
        self.auto_mac_cready_available.expire(time, HOUR);
        self.sun_data_available.expire(time, HOUR);
    }

    pub fn get_wind_or_zero(&self) -> SpeedVector {
        if self.wind_available.is_valid() { self.wind } else { SpeedVector::zero() }
    }

    pub fn provide_auto_mac_cready(&mut self, clock: TimeStamp, mc: f64) {
        if self.auto_mac_cready_available.is_valid() && (self.auto_mac_cready - mc).abs() < 0.05 {
            return;
        }
        self.auto_mac_cready = mc;
        self.auto_mac_cready_available.update(clock);
    }

    pub fn calculate_working_fraction(&self, h: f64, safety_height: f64) -> f64 {
        let h_floor = self.terrain.get_terrain_base_fallback() + safety_height;
        let h_band = self.common_stats.height_max_working - h_floor;
        if h_band > 0.0 {
            let h_actual = h - h_floor;
            h_actual / h_band
        } else {
            1.0
        }
    }
}
