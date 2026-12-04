// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/OLCLeague.{hpp,cpp}

use super::abstract_contest::AbstractContest;
use crate::contest_result::ContestResult;
use crate::contest_trace::{ContestTracePoint, ContestTraceVector};
use engine_glide::SolverResult;
use engine_trace_wp::trace::Trace;

#[derive(Clone, Debug)]
pub struct OLCLeague {
    pub abstract_contest: AbstractContest,
    solution_classic: ContestTraceVector,
    solution: ContestTraceVector,
}

impl OLCLeague {
    /// OLCLeague(trace) samt Reset() (die App ruft Reset im Konstruktor des ContestManager)
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut s = Self {
            abstract_contest: AbstractContest::new(0),
            solution_classic: Vec::new(),
            solution: Vec::new(),
        };
        s.reset();
        s
    }

    pub fn feed(&mut self, solution_classic: &ContestTraceVector) {
        self.solution_classic = solution_classic.clone();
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
        self.solution.clear();
        for _ in 0..5 {
            let mut p = ContestTracePoint::new();
            p.clear();
            self.solution.push(p);
        }
    }

    pub fn solve(&mut self, master: &Trace, _exhaustive: bool) -> SolverResult {
        if master.size() < 2 {
            return SolverResult::FAILED;
        }

        let first = master.front();
        let last = master.back();

        if !self.abstract_contest.is_finish_altitude_valid(first, last) {
            return SolverResult::FAILED;
        }

        // solution found, so set start/finish points
        self.solution[0] = ContestTracePoint::from(first);
        self.solution[4] = ContestTracePoint::from(last);

        // scan through classic solution to find points there to add
        let last_c = ContestTracePoint::from(last);
        let mut index_fill = 1usize;
        let mut index_classic = 1usize;
        while index_classic + 1 < self.solution_classic.len() {
            if self.solution_classic[index_classic].is_newer_than(&self.solution[index_fill - 1])
                && self.solution_classic[index_classic].is_older_than(&last_c)
            {
                self.solution[index_fill] = self.solution_classic[index_classic];
                index_fill += 1;
                if index_fill == 4 {
                    break;
                }
            }
            index_classic += 1;
        }

        // if insufficient points found, add repeats of previous points
        while index_fill < 4 {
            self.solution[index_fill] = self.solution[index_fill - 1];
            index_fill += 1;
        }

        let result = self.calculate_result();
        let path = self.solution.clone();
        self.abstract_contest.save_solution(result, &path);
        SolverResult::VALID
    }

    pub fn get_current_path(&self) -> &ContestTraceVector {
        &self.solution
    }

    pub fn calculate_result(&self) -> ContestResult {
        let mut result = ContestResult::default();
        if !self.solution[4].is_defined() {
            result.reset();
            return result;
        }

        result.time = self.solution[4].delta_time(&self.solution[0]) as f64;
        result.distance = 0.0;
        for i in 0..4 {
            result.distance += self.solution[i].distance_to(&self.solution[i + 1].location);
        }
        result.score = self.abstract_contest.apply_shifted_handicap(result.distance / 2000.0);
        result
    }
}

