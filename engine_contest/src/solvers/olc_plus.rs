// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/OLCPlus.{hpp,cpp}

use super::abstract_contest::AbstractContest;
use crate::contest_result::ContestResult;
use crate::contest_trace::ContestTraceVector;
use engine_glide::SolverResult;

#[derive(Clone, Debug)]
pub struct OLCPlus {
    pub abstract_contest: AbstractContest,
    solution_classic: ContestTraceVector,
    solution_fai: ContestTraceVector,
    result_classic: ContestResult,
    result_fai: ContestResult,
}

impl OLCPlus {
    /// OLCPlus() samt Reset()
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut s = Self {
            abstract_contest: AbstractContest::new(0),
            solution_classic: Vec::new(),
            solution_fai: Vec::new(),
            result_classic: ContestResult::default(),
            result_fai: ContestResult::default(),
        };
        s.reset();
        s
    }

    pub fn feed(
        &mut self,
        result_classic: &ContestResult,
        solution_classic: &ContestTraceVector,
        result_fai: &ContestResult,
        solution_fai: &ContestTraceVector,
    ) {
        self.result_classic = *result_classic;
        self.solution_classic = solution_classic.clone();
        self.result_fai = *result_fai;
        self.solution_fai = solution_fai.clone();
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
        self.solution_classic.clear();
        self.solution_fai.clear();
        self.result_classic.reset();
        self.result_fai.reset();
    }

    pub fn solve(&mut self, _exhaustive: bool) -> SolverResult {
        let result = self.calculate_result();
        let path = self.solution_classic.clone();
        if self.abstract_contest.save_solution(result, &path) {
            SolverResult::VALID
        } else {
            SolverResult::FAILED
        }
    }

    pub fn get_current_path(&self) -> &ContestTraceVector {
        &self.solution_classic
    }

    pub fn calculate_result(&self) -> ContestResult {
        let mut result = self.result_classic;
        result.score = self
            .abstract_contest
            .apply_handicap((self.result_classic.distance + 0.3 * self.result_fai.distance) / 1000.0);
        result
    }
}

