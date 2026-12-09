// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GlideComputerAirData.cpp/.hpp

use basis_core::time::delta_time::DeltaTime;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use geo_core::GeoPoint;
use math_core::low_pass_filter::low_pass_filter;
use math_core::sun_ephemeris::calc_azimuth;
use math_core::util::uround;
use terrain_core::types::TerrainHeight;
use engine_trace_wp::waypoint::Waypoints;

use crate::auto_qnh::AutoQnh;
use crate::average_vario_computer::AverageVarioComputer;
use crate::circling_computer::CirclingComputer;
use crate::flying_computer::FlyingComputer;
use crate::glide_ratio_calculator::update_gr;
use crate::glide_ratio_computer::GlideRatioComputer;
use crate::lift_database_computer::LiftDatabaseComputer;
use crate::settings::ComputerSettings;
use crate::state::{DerivedInfo, MoreData, INVALID_GR};
use crate::thermal_band_computer::ThermalBandComputer;
use crate::thermal_base::{estimate_thermal_base, TerrainHeights};
use crate::thermal_locator::ThermalLocator;
use crate::wave_computer::WaveComputer;
use crate::wind::computer::WindComputer;
use engine_glide::thermal_band::thermal_encounter_band::ThermalEncounterBand;
use engine_glide::thermal_band::thermal_encounter_collection::ThermalEncounterCollection;

const THERMAL_TIME_MIN: f64 = 45.0;
const THERMAL_SHEAR_RATIO_MAX: f64 = 10.0;
const DEFAULT_TAKEOFF_SPEED: f64 = 10.0;
const CLIMB_RATE_G_MIN: f64 = 0.25;
const LOW_PASS_FILTER_VARIO_LD_ALPHA: f64 = 0.3;
const LOW_PASS_FILTER_THERMAL_AVERAGE_ALPHA: f64 = 0.3;

/// Gegenstück zu `RasterTerrain::GetTerrainHeight` (+ Lease für ThermalBase).
pub trait AirTerrain: TerrainHeights {
    fn get_terrain_height(&self, loc: &GeoPoint) -> TerrainHeight;
}

pub struct GlideComputerAirData {
    pub auto_qnh: AutoQnh,
    pub gr_computer: GlideRatioComputer,
    pub flying_computer: FlyingComputer,
    pub circling_computer: CirclingComputer,
    pub wave_computer: WaveComputer,
    pub thermal_band_computer: ThermalBandComputer,
    pub wind_computer: WindComputer,
    pub lift_database_computer: LiftDatabaseComputer,
    pub thermallocator: ThermalLocator,
    pub average_vario: AverageVarioComputer,
    pub delta_time: DeltaTime,
}

impl GlideComputerAirData {
    pub fn new() -> Self {
        Self {
            auto_qnh: AutoQnh::new(10),
            gr_computer: GlideRatioComputer::zeroed(),
            flying_computer: FlyingComputer::zeroed(),
            circling_computer: CirclingComputer::zeroed(),
            wave_computer: WaveComputer::zeroed(),
            thermal_band_computer: ThermalBandComputer::zeroed(),
            wind_computer: WindComputer::zeroed(),
            lift_database_computer: LiftDatabaseComputer::zeroed(),
            thermallocator: ThermalLocator::zeroed(),
            average_vario: AverageVarioComputer::new(),
            delta_time: DeltaTime::new(),
        }
    }

    pub fn flying_computer(&self) -> &FlyingComputer {
        &self.flying_computer
    }

    pub fn wind_computer(&self) -> &WindComputer {
        &self.wind_computer
    }

    pub fn reset_stats(&mut self) {
        self.circling_computer.reset_stats();
    }

    pub fn reset_flight(&mut self, calculated: &mut DerivedInfo, full: bool) {
        self.auto_qnh.reset();
        self.average_vario.reset();

        self.lift_database_computer
            .reset(&mut calculated.vario.lift_database, &mut calculated.trace_history.circling_average);
        calculated.trace_history.circling_available.clear();

        self.thermallocator.reset();
        self.gr_computer.reset();

        if full {
            self.flying_computer.reset();
        }

        self.circling_computer.reset();
        self.wave_computer.reset();

        self.thermal_band_computer.reset();
        self.wind_computer.reset();

        self.delta_time.reset();
    }

    pub fn process_basic(
        &mut self,
        terrain: Option<&dyn AirTerrain>,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings: &ComputerSettings,
    ) {
        Self::terrain_height(terrain, basic, calculated);
        Self::process_sun(basic, calculated, settings);
        Self::netto_vario(basic, calculated, settings);
    }

    pub fn process_vertical(
        &mut self,
        terrain: Option<&dyn AirTerrain>,
        way_points: &Waypoints,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        settings: &ComputerSettings,
    ) {
        // Das Flag "circling" kann Turning() ändern; alten Zustand merken.
        let last_circling = calculated.circling_info.circling;

        self.auto_qnh.process(basic, calculated, settings, way_points);

        let flight = calculated.flight;
        self.circling_computer.turn_rate(&mut calculated.circling_info, basic, &flight);
        self.turning(basic, calculated, settings);

        let flight = calculated.flight;
        self.wave_computer.compute(basic, &flight, &mut calculated.wave, settings.wave.enabled);

        self.wind_computer.compute(&settings.wind, &settings.polar.glide_polar_task, basic, calculated);
        self.wind_computer.select(&settings.wind, basic, calculated);
        self.wind_computer.compute_head_wind(basic, calculated);

        if basic.location_available.is_valid() {
            let w = calculated.get_wind_or_zero();
            self.thermallocator.process(
                calculated.circling_info.circling && calculated.circling_info.turning,
                basic.time,
                &basic.location,
                basic.netto_vario,
                w,
                &mut calculated.thermal_locator,
            );
        }

        Self::last_thermal_stats(terrain, basic, calculated, last_circling);

        let mut vario = calculated.vario;
        self.gr_computer.compute(basic, calculated, &mut vario, settings);
        calculated.vario = vario;

        Self::gr(basic, &calculated.flight, &mut calculated.vario);
        Self::cruise_gr(basic, calculated);

        let circling = calculated.circling_info.circling;
        self.average_vario.compute(basic, circling, last_circling, &mut calculated.vario);
        Self::average_climb_rate(basic, calculated);

        if calculated.circling_info.circling {
            Self::current_thermal(basic, &calculated.circling_info, &mut calculated.climb.current_thermal);
        } else {
            calculated.climb.current_thermal = calculated.climb.last_thermal;
        }

        {
            let circling_info = calculated.circling_info;
            self.lift_database_computer.compute(
                &mut calculated.vario.lift_database,
                &mut calculated.trace_history.circling_average,
                basic,
                &circling_info,
            );
        }
        calculated.trace_history.circling_available.update(basic.clock);

        let flight = calculated.flight;
        self.circling_computer.max_height_gain(basic, &flight, &mut calculated.circling_info);
        Self::next_leg_eq_thermal(calculated, settings);
    }

    fn netto_vario(basic: &MoreData, calculated: &mut DerivedInfo, settings: &ComputerSettings) {
        let g_load = if basic.acceleration.available { basic.acceleration.g_load } else { 1.0 };
        let polar = &settings.polar.glide_polar_task;

        calculated.vario.sink_rate =
            if calculated.flight.flying && basic.airspeed_available.is_valid() && polar.is_valid() {
                -polar.sink_rate_n(basic.indicated_airspeed, g_load)
            } else {
                // die Sinkrate des Flugzeugs ist am Boden nutzlos
                0.0
            };
    }

    fn average_climb_rate(basic: &MoreData, calculated: &mut DerivedInfo) {
        if basic.airspeed_available.is_valid()
            && basic.indicated_airspeed > 0.0
            && basic.true_airspeed > 0.0
            && basic.total_energy_vario_available.is_valid()
            && !calculated.circling_info.circling
            && (!basic.acceleration.available
                || !basic.acceleration.real
                || (basic.acceleration.g_load - 1.0).abs() <= CLIMB_RATE_G_MIN)
        {
            let ias_to_tas = basic.indicated_airspeed / basic.true_airspeed;
            let w_tas = basic.total_energy_vario * ias_to_tas;

            calculated.climb_history.add(uround(basic.indicated_airspeed), w_tas);
        }
    }

    fn current_thermal(
        basic: &MoreData,
        circling: &crate::state::CirclingInfo,
        current_thermal: &mut crate::state::OneClimbInfo,
    ) {
        if circling.climb_start_time.is_defined() {
            current_thermal.start_time = circling.climb_start_time;
            current_thermal.end_time = basic.time;
            current_thermal.gain = basic.te_altitude - circling.climb_start_altitude_te;
            current_thermal.calculate_all();
        } else {
            current_thermal.clear();
        }
    }

    fn gr(basic: &MoreData, flying: &crate::state::FlyingState, vario_info: &mut crate::state::VarioInfo) {
        if basic.total_energy_vario_available.is_valid() && basic.airspeed_available.is_valid() && flying.flying {
            vario_info.ld_vario = update_gr(
                vario_info.ld_vario,
                basic.indicated_airspeed,
                -basic.total_energy_vario,
                LOW_PASS_FILTER_VARIO_LD_ALPHA,
            );
        } else {
            vario_info.ld_vario = INVALID_GR;
        }
    }

    fn cruise_gr(basic: &MoreData, calculated: &mut DerivedInfo) {
        if !calculated.circling_info.circling && basic.location_available.is_valid() && basic.nav_altitude_available() {
            if !calculated.circling_info.cruise_start_time.is_defined() {
                calculated.circling_info.cruise_start_location = basic.location;
                calculated.circling_info.cruise_start_altitude = basic.nav_altitude;
                calculated.circling_info.cruise_start_time = basic.time;
            } else {
                let distance_flown = basic.location.distance_s(&calculated.circling_info.cruise_start_location);

                calculated.vario.cruise_gr = update_gr(
                    calculated.vario.cruise_gr,
                    distance_flown,
                    calculated.circling_info.cruise_start_altitude - basic.nav_altitude,
                    0.5,
                );
            }
        }
    }

    /// Liest die aktuelle Geländehöhe.
    fn terrain_height(terrain: Option<&dyn AirTerrain>, basic: &MoreData, calculated: &mut DerivedInfo) {
        let terrain = match terrain {
            Some(t) if basic.location_available.is_valid() => t,
            _ => {
                Self::terrain_invalid(calculated);
                return;
            }
        };

        let h = terrain.get_terrain_height(&basic.location);
        if h.is_invalid() {
            Self::terrain_invalid(calculated);
            return;
        }

        calculated.terrain.terrain_valid = true;
        calculated.terrain.terrain_altitude = h.get_value_or_0() as f64;

        if basic.nav_altitude_available() {
            calculated.terrain.altitude_agl = basic.nav_altitude - calculated.terrain.terrain_altitude;
            calculated.terrain.altitude_agl_valid = true;
        } else {
            calculated.terrain.altitude_agl_valid = false;
        }
    }

    fn terrain_invalid(calculated: &mut DerivedInfo) {
        calculated.terrain.terrain_valid = false;
        calculated.terrain.terrain_altitude = 0.0;
        calculated.terrain.altitude_agl_valid = false;
        calculated.terrain.altitude_agl = 0.0;
    }

    pub fn flight_times(&mut self, basic: &MoreData, calculated: &mut DerivedInfo, settings: &ComputerSettings) {
        if basic.time_available.is_valid() && self.delta_time.update(basic.time, 0.0, 180.0) < 0.0 {
            // Zeitsprung: Rechner zurücksetzen
            self.reset_flight(calculated, true);
        }

        self.flight_state(basic, calculated, &settings.polar.glide_polar_task);
    }

    fn flight_state(&mut self, basic: &MoreData, calculated: &mut DerivedInfo, glide_polar: &GlidePolar) {
        let v_takeoff = if glide_polar.is_valid() {
            glide_polar.get_v_takeoff()
        } else {
            // ohne gültige Polare 10 m/s annehmen
            DEFAULT_TAKEOFF_SPEED
        };

        let mut flying = calculated.flight;
        self.flying_computer.compute(v_takeoff, basic, calculated, &mut flying);
        calculated.flight = flying;
    }

    fn turning(&mut self, basic: &MoreData, calculated: &mut DerivedInfo, settings: &ComputerSettings) {
        let flight = calculated.flight;
        self.circling_computer.turning(&mut calculated.circling_info, basic, &flight, &settings.circling);

        // Kreisanteil berechnen und Thermikband aufrufen
        self.circling_computer.percent_circling(basic, &flight, &mut calculated.circling_info);

        let mut teb: ThermalEncounterBand = calculated.thermal_encounter_band.clone();
        let mut tec: ThermalEncounterCollection = calculated.thermal_encounter_collection.clone();
        self.thermal_band_computer.compute(basic, calculated, &mut teb, &mut tec);
        calculated.thermal_encounter_band = teb;
        calculated.thermal_encounter_collection = tec;
    }

    fn thermal_sources(terrain: Option<&dyn AirTerrain>, basic: &MoreData, calculated: &mut DerivedInfo) {
        if !calculated.thermal_locator.estimate_valid
            || !basic.nav_altitude_available()
            || !calculated.climb.last_thermal.is_defined()
        {
            return;
        }

        if calculated.wind_available.is_valid()
            && calculated.wind.norm / calculated.climb.last_thermal.lift_rate > THERMAL_SHEAR_RATIO_MAX
        {
            // Thermik zu schwach gegen den Wind: Quelle unzuverlässig
            return;
        }

        let terr: Option<&dyn TerrainHeights> = terrain.map(|t| t as &dyn TerrainHeights);
        let (ground_location, ground_altitude) = estimate_thermal_base(
            terr,
            calculated.thermal_locator.estimate_location,
            basic.nav_altitude,
            calculated.climb.last_thermal.lift_rate,
            calculated.get_wind_or_zero(),
        );

        if ground_altitude > 0.0 {
            let lift_rate = calculated.climb.last_thermal.lift_rate;
            let source = calculated.thermal_locator.allocate_source();

            source.lift_rate = lift_rate;
            source.location = ground_location;
            source.ground_height = ground_altitude;
            source.time = basic.time;
        }
    }

    fn last_thermal_stats(
        terrain: Option<&dyn AirTerrain>,
        basic: &MoreData,
        calculated: &mut DerivedInfo,
        last_circling: bool,
    ) {
        if calculated.circling_info.circling || !last_circling || !calculated.circling_info.climb_start_time.is_defined() {
            return;
        }

        let duration = calculated.circling_info.cruise_start_time - calculated.circling_info.climb_start_time;
        if duration < THERMAL_TIME_MIN {
            return;
        }

        let gain = calculated.circling_info.cruise_start_altitude_te - calculated.circling_info.climb_start_altitude_te;
        if gain <= 0.0 {
            return;
        }

        let was_defined = calculated.climb.last_thermal.is_defined();

        calculated.climb.last_thermal.start_time = calculated.circling_info.climb_start_time;
        calculated.climb.last_thermal.end_time = calculated.circling_info.cruise_start_time;
        calculated.climb.last_thermal.gain = gain;
        calculated.climb.last_thermal.duration = duration;
        calculated.climb.last_thermal.start_altitude = calculated.circling_info.climb_start_altitude_te + basic.energy_height;
        calculated.climb.last_thermal.calculate_lift_rate();
        debug_assert!(calculated.climb.last_thermal.lift_rate > 0.0);

        if !was_defined {
            calculated.climb.last_thermal_average_smooth = calculated.climb.last_thermal.lift_rate;
        } else {
            calculated.climb.last_thermal_average_smooth = low_pass_filter(
                calculated.climb.last_thermal_average_smooth,
                calculated.climb.last_thermal.lift_rate,
                LOW_PASS_FILTER_THERMAL_AVERAGE_ALPHA,
            );
        }

        Self::thermal_sources(terrain, basic, calculated);
    }

    fn process_sun(basic: &MoreData, calculated: &mut DerivedInfo, settings: &ComputerSettings) {
        if !basic.location_available.is_valid() || !basic.date_time_utc.is_date_plausible() {
            return;
        }

        // Azimut nur neu berechnen, wenn die Daten älter als 15 Minuten sind
        if !calculated.sun_data_available.is_older_than(basic.clock, 15 * 60 * 1_000_000_000) {
            return;
        }

        let dt = &basic.date_time_utc;
        let utc = math_core::BrokenDateTime::new(
            dt.date.year,
            dt.date.month,
            dt.date.day,
            dt.time.hour,
            dt.time.minute,
            dt.time.second,
        );
        let offset = math_core::RoughTimeDelta::from_minutes(settings.utc_offset.minutes);
        calculated.sun_azimuth = calc_azimuth(
            math_core::GeoPoint { longitude: basic.location.longitude, latitude: basic.location.latitude },
            utc,
            offset,
        );
        calculated.sun_data_available.update(basic.clock);
    }

    fn next_leg_eq_thermal(calculated: &mut DerivedInfo, settings: &ComputerSettings) {
        let vector_remaining = calculated.task_stats.current_leg.vector_remaining;
        let next_leg_vector = calculated.task_stats.current_leg.next_leg_vector;

        if !settings.polar.glide_polar_task.is_valid()
            || !next_leg_vector.is_valid()
            || !vector_remaining.is_valid()
            || !calculated.wind_available.is_valid()
        {
            // negativer Wert macht das Ergebnis ungültig
            calculated.next_leg_eq_thermal = -1.0;
            return;
        }

        // Windkomponente auf aktuellem und nächstem Schenkel
        let wind_comp = calculated.wind.norm * (calculated.wind.bearing - vector_remaining.bearing).fastcosine();
        let next_comp = calculated.wind.norm * (calculated.wind.bearing - next_leg_vector.bearing).fastcosine();

        calculated.next_leg_eq_thermal = settings.polar.glide_polar_task.get_next_leg_eq_thermal(wind_comp, next_comp);
    }
}

impl Default for GlideComputerAirData {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests_k12 {
    use super::*;

    #[test]
    fn zugriffe_und_default() {
        let a = GlideComputerAirData::default();
        let _ = a.flying_computer();
        let _ = a.wind_computer();
    }

    #[test]
    fn aktuelle_thermik_ohne_start_wird_geloescht() {
        let basic = MoreData::zeroed();
        let mut circling = crate::state::CirclingInfo::zeroed();
        circling.climb_start_time = basis_core::TimeStamp::undefined();
        let mut ct = crate::state::OneClimbInfo::zeroed();
        ct.gain = 5.0;
        ct.duration = 3.0;
        GlideComputerAirData::current_thermal(&basic, &circling, &mut ct);
        assert_eq!(ct.gain, 0.0);
        assert_eq!(ct.duration, 0.0);
    }
}
