// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/WeglideFree.{hpp,cpp}

use super::abstract_contest::AbstractContest;
use crate::contest_result::ContestResult;
use crate::contest_trace::ContestTraceVector;
use engine_glide::SolverResult;

#[derive(Clone, Debug)]
pub struct WeglideFree {
    pub abstract_contest: AbstractContest,
    solution_distance: ContestTraceVector,
    solution_fai: ContestTraceVector,
    solution_or: ContestTraceVector,
    result_distance: ContestResult,
    result_fai: ContestResult,
    result_or: ContestResult,
}

impl WeglideFree {
    /// WeglideFree() samt Reset()
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut s = Self {
            abstract_contest: AbstractContest::new(0),
            solution_distance: Vec::new(),
            solution_fai: Vec::new(),
            solution_or: Vec::new(),
            result_distance: ContestResult::default(),
            result_fai: ContestResult::default(),
            result_or: ContestResult::default(),
        };
        s.reset();
        s
    }

    pub fn feed(
        &mut self,
        result_distance: &ContestResult,
        solution_distance: &ContestTraceVector,
        result_fai: &ContestResult,
        solution_fai: &ContestTraceVector,
        result_or: &ContestResult,
        solution_or: &ContestTraceVector,
    ) {
        self.result_distance = *result_distance;
        self.solution_distance = solution_distance.clone();
        self.result_fai = *result_fai;
        self.solution_fai = solution_fai.clone();
        self.result_or = *result_or;
        self.solution_or = solution_or.clone();
    }

    pub fn set_handicap(&mut self, handicap: u32) {
        self.abstract_contest.set_handicap(handicap);
    }

    pub fn get_best_result(&self) -> &ContestResult {
        self.abstract_contest.get_best_result()
    }

    pub fn get_best_solution(&self) -> &ContestTraceVector {
        self.abstract_contest.get_best_solution()
    }

    pub fn reset(&mut self) {
        self.abstract_contest.reset();
        self.solution_distance.clear();
        self.solution_or.clear();
        self.solution_fai.clear();
        self.result_distance.reset();
        self.result_or.reset();
        self.result_fai.reset();
    }

    pub fn solve(&mut self, _exhaustive: bool) -> SolverResult {
        let result = self.calculate_result();
        let path = self.solution_distance.clone();
        if self.abstract_contest.save_solution(result, &path) {
            SolverResult::VALID
        } else {
            SolverResult::FAILED
        }
    }

    pub fn get_current_path(&self) -> &ContestTraceVector {
        &self.solution_distance
    }

    pub fn calculate_result(&self) -> ContestResult {
        let mut result = self.result_distance;
        let area_score = if self.result_or.distance * 0.2 > self.result_fai.distance * 0.3 {
            self.result_or.distance * 0.2
        } else {
            self.result_fai.distance * 0.3
        };
        result.score = self
            .abstract_contest
            .apply_handicap((self.result_distance.distance + area_score) / 1000.0);
        result
    }
}

