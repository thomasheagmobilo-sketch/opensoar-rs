// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/StatsComputer.{hpp,cpp}

use basis_core::time::gps_clock::GpsClock;
use basis_core::TimeStamp;
use geo_core::GeoPoint;
use nmea::info::NmeaInfo;

use crate::flight_statistics::FlightStatistics;
use crate::state::{CirclingMode, DerivedInfo, MoreData};

/// StatsComputer::PERIOD = 1 Minute
const PERIOD: f64 = 60.0;

pub struct StatsComputer {
    pub last_location: GeoPoint,
    pub last_climb_start_time: TimeStamp,
    pub last_cruise_start_time: TimeStamp,
    pub last_thermal_end_time: TimeStamp,
    pub flightstats: FlightStatistics,
    stats_clock: GpsClock,
}

impl StatsComputer {
    pub fn new() -> Self {
        Self {
            last_location: GeoPoint::invalid(),
            last_climb_start_time: TimeStamp::new(0.0),
            last_cruise_start_time: TimeStamp::new(0.0),
            last_thermal_end_time: TimeStamp::new(0.0),
            flightstats: FlightStatistics::zeroed(),
            stats_clock: GpsClock::new(),
        }
    }

    pub fn get_flight_stats(&self) -> &FlightStatistics {
        &self.flightstats
    }

    pub fn get_flight_stats_mut(&mut self) -> &mut FlightStatistics {
        &mut self.flightstats
    }

    pub fn reset_flight(&mut self, full: bool) {
        self.last_location = GeoPoint::invalid();
        self.last_climb_start_time = TimeStamp::undefined();
        self.last_cruise_start_time = TimeStamp::undefined();
        self.last_thermal_end_time = TimeStamp::undefined();

        if full {
            self.flightstats.reset();
        }
    }

    pub fn start_task(&mut self, _basic: &NmeaInfo) {
        self.flightstats.start_task();
    }

    /// Logs GPS fixes for stats; true if valid fix (fix distance <= 200m), false otherwise
    pub fn do_logging(&mut self, basic: &MoreData, calculated: &DerivedInfo) -> bool {
        // @todo consider putting this sanity check inside Parser
        let location_jump = basic.location_available.is_valid()
            && self.last_location.is_valid()
            && basic.location.distance_s(&self.last_location) > 200.0;

        self.last_location = basic.get_location_or_invalid();

        if location_jump || !basic.location_available.is_valid() {
            // prevent bad fixes from being logged or added to contest store
            return false;
        }

        if calculated.flight.flying && self.stats_clock.check_advance(basic.time, PERIOD) {
            self.flightstats
                .add_altitude_terrain(calculated.flight.flight_time, calculated.terrain.terrain_altitude);

            if basic.nav_altitude_available() {
                self.flightstats.add_altitude(
                    calculated.flight.flight_time,
                    basic.nav_altitude,
                    calculated.task_stats.flight_mode_final_glide,
                );
            }

            if calculated.task_stats.task_valid && calculated.task_stats.inst_speed_slow >= 0.0 {
                self.flightstats
                    .add_task_speed(calculated.flight.flight_time, calculated.task_stats.inst_speed_slow);
            }
        }

        if calculated.flight.flying {
            self.flightstats.add_climb_rate(
                calculated.flight.flight_time,
                calculated.vario.average,
                calculated.circling_info.turn_mode == CirclingMode::Climb,
            );
        }

        true
    }

    fn on_climb_base(&mut self, _calculated: &DerivedInfo) {
        // nothing to do here now
    }

    fn on_climb_ceiling(&mut self, _calculated: &DerivedInfo) {
        // nothing to do here now
    }

    /// This function is called when leaving a thermal and handles the
    /// calculation of all related statistics
    fn on_departed_thermal(&mut self, calculated: &DerivedInfo) {
        let last = &calculated.climb.last_thermal;
        debug_assert!(last.is_defined());

        let t_start = last.start_time - calculated.flight.takeoff_time;
        let t_end = last.end_time - calculated.flight.takeoff_time;

        self.flightstats.add_thermal_average(t_start, t_end, last.lift_rate);

        // ignore failed climbs
        if last.gain <= 0.0 {
            return;
        }

        self.flightstats.add_climb_ceiling(t_end, last.gain + last.start_altitude);
        self.flightstats.add_climb_base(t_start, last.start_altitude);
    }

    pub fn process_climb_events(&mut self, calculated: &DerivedInfo) {
        match calculated.circling_info.turn_mode {
            CirclingMode::Climb => {
                if calculated.circling_info.climb_start_time > self.last_climb_start_time {
                    // set altitude for start of circling (as base of climb)
                    self.on_climb_base(calculated);
                }
            }
            #[allow(clippy::collapsible_match)] // Struktur des Originals beibehalten
            CirclingMode::Cruise => {
                if calculated.circling_info.cruise_start_time > self.last_cruise_start_time {
                    self.on_climb_ceiling(calculated);
                }
            }
            _ => {}
        }

        if calculated.climb.last_thermal.is_defined()
            && (!self.last_thermal_end_time.is_defined()
                || calculated.climb.last_thermal.end_time > self.last_thermal_end_time)
        {
            self.on_departed_thermal(calculated);
        }

        self.last_climb_start_time = calculated.circling_info.climb_start_time;
        self.last_cruise_start_time = calculated.circling_info.cruise_start_time;
        self.last_thermal_end_time = if calculated.climb.last_thermal.is_defined() {
            calculated.climb.last_thermal.end_time
        } else {
            TimeStamp::undefined()
        };
    }
}

impl Default for StatsComputer {
    fn default() -> Self {
        Self::new()
    }
}
