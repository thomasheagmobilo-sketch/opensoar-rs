// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ContestStatistics.hpp

use crate::contest_result::ContestResult;
use crate::contest_trace::ContestTraceVector;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ContestStatistics {
    pub result: [ContestResult; Self::N],
    pub solution: [ContestTraceVector; Self::N],
}

impl ContestStatistics {
    pub const N: usize = 4;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        for i in self.result.iter_mut() {
            i.reset();
        }
        for i in self.solution.iter_mut() {
            i.clear();
        }
    }

    pub fn get_solution(&self, solution_index: i32) -> &ContestTraceVector {
        &self.solution[self.get_best_index_for(solution_index)]
    }

    pub fn get_result(&self, solution_index: i32) -> &ContestResult {
        &self.result[self.get_best_index_for(solution_index)]
    }

    fn get_best_index_for(&self, solution_index: i32) -> usize {
        if solution_index >= 0 {
            return solution_index as usize;
        }
        self.get_best_index()
    }

    fn get_best_index(&self) -> usize {
        // Search for best solution by score
        let mut best = 0.0;
        let mut i_best = 0;
        for i in 0..self.result.len() {
            if self.result[i].is_defined() && self.result[i].score > best {
                i_best = i;
                best = self.result[i].score;
            }
        }
        i_best
    }
}
