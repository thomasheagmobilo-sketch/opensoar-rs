// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::RoughTimeSpan;
use engine_glide::FloatDuration;
use geo_core::GeoVector;

use super::task_summary::TaskSummary;
use crate::task_type::TaskType;

#[derive(Clone, Debug)]
pub struct CommonStats {
    pub start_open_time_span: RoughTimeSpan,
    pub landable_reachable: bool,
    pub time_under_start_max_height: basis_core::TimeStamp,
    pub aat_time_remaining: FloatDuration,
    pub aat_speed_target: f64,
    pub aat_speed_max: f64,
    pub aat_speed_min: f64,
    pub vector_home: GeoVector,
    pub task_type: TaskType,
    pub active_has_next: bool,
    pub active_has_previous: bool,
    pub next_is_last: bool,
    pub previous_is_first: bool,
    pub v_block: f64,
    pub v_dolphin: f64,
    pub current_risk_mc: f64,
    pub height_min_working: f64,
    pub height_max_working: f64,
    pub height_fraction_working: f64,
    pub ordered_summary: TaskSummary,
    pub pev_start: i64,
    pub pev_open: i64,
    pub pev_closed: i64,
    pub vario_scale_positive: f64,
    pub vario_scale_negative: f64,
}

impl CommonStats {
    pub fn reset_task(&mut self) {
        self.start_open_time_span = RoughTimeSpan::invalid();
        self.landable_reachable = false;
        self.time_under_start_max_height = basis_core::TimeStamp::undefined();
        self.aat_time_remaining = 0.0;
        self.aat_speed_target = -1.0;
        self.aat_speed_max = -1.0;
        self.aat_speed_min = -1.0;
        self.task_type = TaskType::NONE;

        self.active_has_next = false;
        self.active_has_previous = false;
        self.next_is_last = false;
        self.previous_is_first = false;
        self.ordered_summary.clear();
    }

    pub fn reset(&mut self) {
        self.vector_home.set_invalid();

        self.v_block = 0.0;
        self.v_dolphin = 0.0;

        self.current_risk_mc = 0.0;
        self.height_min_working = 0.0;
        self.height_max_working = 0.0;
        self.height_fraction_working = 1.0;

        self.vario_scale_positive = 0.0;
        self.vario_scale_negative = 0.0;

        self.pev_start = 0;
        self.pev_open = 0;
        self.pev_closed = 0;

        self.reset_task();
    }


}

impl Default for CommonStats {
    fn default() -> Self {
        let mut result = Self {
            start_open_time_span: RoughTimeSpan::invalid(),
            landable_reachable: false,
            time_under_start_max_height: basis_core::TimeStamp::undefined(),
            aat_time_remaining: 0.0,
            aat_speed_target: -1.0,
            aat_speed_max: -1.0,
            aat_speed_min: -1.0,
            vector_home: GeoVector::zero(),
            task_type: TaskType::NONE,
            active_has_next: false,
            active_has_previous: false,
            next_is_last: false,
            previous_is_first: false,
            v_block: 0.0,
            v_dolphin: 0.0,
            current_risk_mc: 0.0,
            height_min_working: 0.0,
            height_max_working: 0.0,
            height_fraction_working: 1.0,
            ordered_summary: TaskSummary::default(),
            pev_start: 0,
            pev_open: 0,
            pev_closed: 0,
            vario_scale_positive: 0.0,
            vario_scale_negative: 0.0,
        };
        result.reset();
        result
    }
}
