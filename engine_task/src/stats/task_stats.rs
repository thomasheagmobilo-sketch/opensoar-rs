// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use engine_glide::FloatDuration;
use geo_core::GeoBounds;

use super::element_stat::ElementStat;
use super::start_stats::StartStats;
use super::window_stats::WindowStats;
use crate::task_behaviour::TaskBehaviour;

const FLIGHT_MODE_HEIGHT_MARGIN: i32 = 120;

#[derive(Clone, Debug)]
pub struct TaskStats {
    pub bounds: GeoBounds,
    pub total: ElementStat,
    pub current_leg: ElementStat,
    pub glide_required: f64,
    pub cruise_efficiency: f64,
    pub effective_mc: f64,
    pub mc_best: f64,
    pub distance_nominal: f64,
    pub distance_max_total: f64,
    pub distance_max: f64,
    pub distance_min: f64,
    pub distance_scored: f64,
    pub inst_speed_slow: f64,
    pub inst_speed_fast: f64,
    pub active_index: u32,
    pub task_valid: bool,
    pub has_targets: bool,
    pub is_mat: bool,
    pub has_optional_starts: bool,
    pub task_finished: bool,
    pub inside_oz: bool,
    pub need_to_arm: bool,
    pub flight_mode_final_glide: bool,
    pub start: StartStats,
    pub last_hour: WindowStats,
}

impl TaskStats {
    pub const fn get_estimated_total_time(&self) -> FloatDuration {
        self.total.time_elapsed + self.total.time_remaining_start
    }

    pub fn reset(&mut self) {
        self.bounds.set_invalid();
        self.total.reset();
        self.current_leg.reset();

        self.glide_required = 0.0;
        self.cruise_efficiency = 1.0;
        self.effective_mc = 0.0;
        self.mc_best = 0.0;
        self.distance_nominal = 0.0;
        // TaskStats.cpp:13-40: das Original setzt distance_max_total hier NIE, der Wert des letzten
        // Voll-Updates bleibt stehen (vor dem ersten uninitialisiert = Original-UB; Port: Default 0).
        self.distance_max = 0.0;
        self.distance_min = 0.0;
        self.distance_scored = 0.0;

        self.inst_speed_slow = -1.0;
        self.inst_speed_fast = -1.0;

        self.active_index = 0;
        self.task_valid = false;
        self.has_targets = false;
        self.is_mat = false;
        self.has_optional_starts = false;
        self.task_finished = false;
        self.inside_oz = false;
        self.need_to_arm = false;
        self.flight_mode_final_glide = false;
        self.start.reset();
        self.last_hour.reset();
    }

    pub fn calc_flight_mode(&mut self, settings: &TaskBehaviour) -> bool {
        let margin = if self.flight_mode_final_glide {
            FLIGHT_MODE_HEIGHT_MARGIN
        } else {
            0
        };

        let solution = if settings.is_auto_mc_final_glide_enabled() {
            &self.total.solution_mc0
        } else {
            &self.total.solution_remaining
        };

        let this_is_final = solution.is_ok()
            && solution.altitude_difference + margin as f64 > 0.0;

        if self.flight_mode_final_glide == this_is_final {
            return false;
        }

        self.flight_mode_final_glide = this_is_final;
        true
    }

}

impl Default for TaskStats {
    fn default() -> Self {
        let mut result = Self {
            bounds: GeoBounds::invalid(),
            total: ElementStat::default(),
            current_leg: ElementStat::default(),
            glide_required: 0.0,
            cruise_efficiency: 1.0,
            effective_mc: 0.0,
            mc_best: 0.0,
            distance_nominal: 0.0,
            distance_max_total: 0.0,
            distance_max: 0.0,
            distance_min: 0.0,
            distance_scored: 0.0,
            inst_speed_slow: -1.0,
            inst_speed_fast: -1.0,
            active_index: 0,
            task_valid: false,
            has_targets: false,
            is_mat: false,
            has_optional_starts: false,
            task_finished: false,
            inside_oz: false,
            need_to_arm: false,
            flight_mode_final_glide: false,
            start: StartStats::default(),
            last_hour: WindowStats::default(),
        };
        result.reset();
        result
    }
}

#[cfg(test)]
mod tests_w27 {
    use super::*;

    /// TaskStats.cpp reset(): distance_max_total wird nicht angefasst, der Wert des letzten
    /// Voll-Updates bleibt über ein Rücksetzen hinweg stehen.
    #[test]
    fn reset_laesst_distance_max_total_stehen() {
        let mut s = TaskStats::default();
        assert_eq!(s.distance_max_total, 0.0);
        s.distance_max_total = 41_234.5;
        s.distance_nominal = 1.0;
        s.reset();
        assert_eq!(s.distance_nominal, 0.0);
        assert_eq!(s.distance_max_total, 41_234.5);
    }
}
