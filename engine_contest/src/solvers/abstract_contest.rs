// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/AbstractContest.{hpp,cpp}
//! Die virtuellen Methoden (CalculateResult, GetCurrentPath, Solve) liegen bei den abgeleiteten
//! Typen; `save_solution` bekommt Ergebnis und aktuellen Pfad vom Aufrufer.

use crate::contest_result::ContestResult;
use crate::contest_trace::ContestTraceVector;
use engine_trace_wp::trace::TracePoint;

#[derive(Clone, Debug)]
pub struct AbstractContest {
    handicap: u32,
    finish_alt_diff: u32,
    best_result: ContestResult,
    best_solution: ContestTraceVector,
}

impl AbstractContest {
    /// AbstractContest(finish_alt_diff = 1000); best_result ist im Original bis zum ersten
    /// Reset() uninitialisiert (die App ruft Reset im Konstruktor des ContestManager), hier null.
    pub fn new(finish_alt_diff: u32) -> Self {
        Self {
            handicap: 100,
            finish_alt_diff,
            best_result: ContestResult::default(),
            best_solution: Vec::new(),
        }
    }

    pub fn set_handicap(&mut self, handicap: u32) {
        self.handicap = handicap;
    }

    pub fn get_best_result(&self) -> &ContestResult {
        &self.best_result
    }

    pub fn get_best_solution(&self) -> &ContestTraceVector {
        &self.best_solution
    }

    /// AbstractContest::Reset: setzt nur best_result zurück
    pub fn reset(&mut self) {
        self.best_result.reset();
    }

    pub fn is_finish_altitude_valid(&self, start: &TracePoint, finish: &TracePoint) -> bool {
        finish.get_integer_altitude().wrapping_add(self.finish_alt_diff as i32) >= start.get_integer_altitude()
    }

    pub fn get_maximum_start_altitude(&self, finish: &TracePoint) -> i32 {
        finish.get_integer_altitude().wrapping_add(self.finish_alt_diff as i32)
    }

    pub fn get_minimum_finish_altitude(&self, start: &TracePoint) -> i32 {
        start.get_integer_altitude().wrapping_sub(self.finish_alt_diff as i32)
    }

    /// AbstractContest::SaveSolution (CalculateResult()/GetCurrentPath() vom Aufrufer geliefert)
    pub fn save_solution(&mut self, result: ContestResult, current_path: &ContestTraceVector) -> bool {
        let improved = result.score > self.best_result.score;
        if !improved {
            return false;
        }
        self.best_result = result;
        self.best_solution = current_path.clone();
        true
    }

    pub fn apply_handicap(&self, unhandicapped_score: f64) -> f64 {
        assert!(self.handicap != 0);
        100.0 * unhandicapped_score / (self.handicap as f64)
    }

    pub fn apply_shifted_handicap(&self, unhandicapped_score: f64) -> f64 {
        assert!(self.handicap != 0);
        400.0 * unhandicapped_score / ((3u32.wrapping_mul(self.handicap).wrapping_add(100)) as f64)
    }
}
