// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/LiftDatabaseComputer.{hpp,cpp}

use crate::state::{CirclingInfo, LiftDatabase, MoreData};
use engine_glide::navigation::trace_history::TraceVariableHistory;
use math_core::Angle;

pub struct LiftDatabaseComputer {
    pub last_circling: bool,
    pub last_heading: Angle,
}

/// Wandelt einen Kurs in den Index der LiftDatabase (357 = 0, 4 = 0, 5 = 1, ...).
fn heading_to_index(heading: Angle) -> usize {
    let afive = Angle::degrees(5.0);
    let index = ((heading + afive).as_bearing().degrees_value() / 10.0) as u32;
    // std::clamp(index, 0u, 35u)
    if 35 < index {
        35
    } else {
        index as usize
    }
}

impl LiftDatabaseComputer {
    /// memset(0)
    pub fn zeroed() -> Self {
        Self { last_circling: false, last_heading: Angle::zero() }
    }

    fn clear(lift_database: &mut LiftDatabase, circling_average_trace: &mut TraceVariableHistory) {
        lift_database.clear();
        circling_average_trace.clear();
    }

    pub fn reset(&mut self, lift_database: &mut LiftDatabase, circling_average_trace: &mut TraceVariableHistory) {
        self.last_circling = false;
        self.last_heading = Angle::zero();
        Self::clear(lift_database, circling_average_trace);
    }

    pub fn compute(
        &mut self,
        lift_database: &mut LiftDatabase,
        circling_average_trace: &mut TraceVariableHistory,
        basic: &MoreData,
        circling_info: &CirclingInfo,
    ) {
        // If we just started circling
        // -> reset the database because this is a new thermal
        if !circling_info.circling && self.last_circling {
            Self::clear(lift_database, circling_average_trace);
        }

        // Determine the direction in which we are circling
        let left = circling_info.turning_left();

        // Depending on the direction set the step size sign for the
        // following loop
        let heading_step = if left { Angle::degrees(-10.0) } else { Angle::degrees(10.0) };

        let heading = basic.attitude.heading;

        // Start at the last heading and add heading_step until the current heading
        // is reached. For each heading save the current lift value into the
        // LiftDatabase.
        let mut h = self.last_heading;
        while left == (heading - h).as_delta().is_negative() {
            let index = heading_to_index(h);
            lift_database.0[index] = basic.brutto_vario;
            h += heading_step;
        }

        // detect zero crossing
        if (heading < Angle::quarter_circle() && self.last_heading.degrees_value() > 270.0)
            || (self.last_heading < Angle::quarter_circle() && heading.degrees_value() > 270.0)
        {
            let mut h_av = 0.0_f64;
            for i in lift_database.0.iter() {
                h_av += *i;
            }
            h_av /= lift_database.0.len() as f64;
            circling_average_trace.push(h_av);
        }

        self.last_circling = circling_info.circling;
        self.last_heading = basic.attitude.heading;
    }
}
