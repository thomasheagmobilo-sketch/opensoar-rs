// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ContestComputer.{hpp,cpp}. Die drei Traces gehören dem TraceComputer und werden je Aufruf
//! als `ContestTraces` übergeben (im Original hält der ContestManager Referenzen).

use engine_contest::{Contest, ContestManager, ContestSettings, ContestStatistics, ContestTraces};
use engine_trace_wp::trace::TracePoint;

use crate::trace_computer::TraceComputer;

pub struct ContestComputer {
    contest_manager: ContestManager,
}

impl Default for ContestComputer {
    fn default() -> Self {
        Self::new()
    }
}

/// Die Traces des TraceComputers in der Reihenfolge full, contest (triangle), sprint
pub fn contest_traces(trace: &TraceComputer) -> ContestTraces<'_> {
    ContestTraces { full: &trace.full, triangle: &trace.contest, sprint: &trace.sprint }
}

impl ContestComputer {
    pub fn new() -> Self {
        let mut contest_manager = ContestManager::new(Contest::OLC_SPRINT, true);
        contest_manager.set_incremental(true);
        Self { contest_manager }
    }

    pub fn set_incremental(&mut self, incremental: bool) {
        self.contest_manager.set_incremental(incremental);
    }

    pub fn reset(&mut self) {
        self.contest_manager.reset();
    }

    pub fn set_predicted(&mut self, trace: &TraceComputer, predicted: &TracePoint) {
        self.contest_manager.set_predicted(&contest_traces(trace), predicted);
    }

    pub fn solve(&mut self, trace: &TraceComputer, settings: &ContestSettings, contest_stats: &mut ContestStatistics) {
        if !settings.enable {
            return;
        }
        self.contest_manager.set_handicap(settings.handicap);
        self.contest_manager.set_contest(settings.contest);
        self.contest_manager.update_idle(&contest_traces(trace), false);
        *contest_stats = self.contest_manager.get_stats().clone();
    }

    pub fn solve_exhaustive(
        &mut self,
        trace: &TraceComputer,
        settings: &ContestSettings,
        contest_stats: &mut ContestStatistics,
    ) -> bool {
        if !settings.enable {
            return false;
        }
        self.contest_manager.set_handicap(settings.handicap);
        self.contest_manager.set_contest(settings.contest);
        let result = self.contest_manager.solve_exhaustive(&contest_traces(trace));
        *contest_stats = self.contest_manager.get_stats().clone();
        result
    }

    /// Lesezugriff für Prüfungen (Gegenstück zu -fno-access-control im Treiber)
    pub fn manager(&self) -> &ContestManager {
        &self.contest_manager
    }
}

#[cfg(test)]
mod tests_k12 {
    use super::*;

    #[test]
    fn default_und_inkrementell() {
        let mut c = ContestComputer::default();
        c.set_incremental(false);
        c.set_incremental(true);
        let _ = c.manager();
    }
}
