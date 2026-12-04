// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ContestManager.{hpp,cpp}
//! Die drei Referenz-Member `trace_full`, `trace_triangle`, `trace_sprint` des Originals werden
//! jeder Methode als `ContestTraces` übergeben.

use crate::contest_result::ContestResult;
use crate::contest_statistics::ContestStatistics;
use crate::contest_trace::ContestTraceVector;
use crate::settings::Contest;
use crate::solvers::contest_dijkstra::ContestDijkstra;
use crate::solvers::olc_league::OLCLeague;
use crate::solvers::olc_plus::OLCPlus;
use crate::solvers::triangle_contest::TriangleContest;
use crate::solvers::weglide_free::WeglideFree;
use engine_glide::SolverResult;
use engine_trace_wp::trace::{Trace, TracePoint};

/// Die drei Traces, auf denen der ContestManager arbeitet
#[derive(Clone, Copy)]
pub struct ContestTraces<'a> {
    pub full: &'a Trace,
    pub triangle: &'a Trace,
    pub sprint: &'a Trace,
}

pub struct ContestManager {
    contest: Contest,
    stats: ContestStatistics,
    pub olc_sprint: ContestDijkstra,
    pub olc_fai: TriangleContest,
    pub olc_classic: ContestDijkstra,
    pub olc_league: OLCLeague,
    pub olc_plus: OLCPlus,
    pub dmst_quad: ContestDijkstra,
    pub xcontest_free: ContestDijkstra,
    pub xcontest_triangle: TriangleContest,
    pub dhv_xc_free: ContestDijkstra,
    pub dhv_xc_triangle: TriangleContest,
    pub sis_at: ContestDijkstra,
    pub net_coupe: ContestDijkstra,
    pub weglide_free: WeglideFree,
    pub weglide_distance: ContestDijkstra,
    pub weglide_fai: TriangleContest,
    pub weglide_or: ContestDijkstra,
    pub charron_small: ContestDijkstra,
    pub charron_large: ContestDijkstra,
}

/// RunContest (statische Hilfsfunktion): `r` ist das Ergebnis des Solve-Aufrufs
fn run_contest(
    r: SolverResult,
    best_result: &ContestResult,
    best_solution: &ContestTraceVector,
    result: &mut ContestResult,
    solution: &mut ContestTraceVector,
) -> bool {
    if r != SolverResult::VALID {
        return false;
    }
    *result = *best_result;
    *solution = best_solution.clone();
    true
}

impl ContestManager {
    /// Nur für den Prüftreiber: läuft ein Dreieckslöser (Branch-and-Bound über mehrere Ticks)?
    pub fn dreieck_laeuft(&self) -> bool {
        self.olc_fai.is_running()
            || self.xcontest_triangle.is_running()
            || self.dhv_xc_triangle.is_running()
            || self.weglide_fai.is_running()
    }

    /// ContestManager(contest, traces, predict_triangle) samt Reset()
    pub fn new(contest: Contest, predict_triangle: bool) -> Self {
        let mut m = Self {
            contest,
            stats: ContestStatistics::new(),
            olc_sprint: ContestDijkstra::olc_sprint(),
            olc_fai: TriangleContest::olc_fai(predict_triangle),
            olc_classic: ContestDijkstra::olc_classic(),
            olc_league: OLCLeague::new(),
            olc_plus: OLCPlus::new(),
            dmst_quad: ContestDijkstra::dmst_quad(),
            xcontest_free: ContestDijkstra::xcontest_free(false),
            xcontest_triangle: TriangleContest::xcontest_triangle(predict_triangle, false),
            dhv_xc_free: ContestDijkstra::xcontest_free(true),
            dhv_xc_triangle: TriangleContest::xcontest_triangle(predict_triangle, true),
            sis_at: ContestDijkstra::olc_sisat(),
            net_coupe: ContestDijkstra::net_coupe(),
            weglide_free: WeglideFree::new(),
            weglide_distance: ContestDijkstra::weglide_distance(),
            weglide_fai: TriangleContest::weglide_fai(predict_triangle),
            weglide_or: ContestDijkstra::weglide_or(),
            charron_small: ContestDijkstra::charron(false),
            charron_large: ContestDijkstra::charron(true),
        };
        m.reset();
        m
    }

    pub fn set_incremental(&mut self, incremental: bool) {
        self.olc_sprint.set_incremental(incremental);
        self.olc_fai.set_incremental(incremental);
        self.olc_classic.set_incremental(incremental);
        self.dmst_quad.set_incremental(incremental);
        self.xcontest_free.set_incremental(incremental);
        self.xcontest_triangle.set_incremental(incremental);
        self.dhv_xc_free.set_incremental(incremental);
        self.dhv_xc_triangle.set_incremental(incremental);
        self.sis_at.set_incremental(incremental);
        self.net_coupe.set_incremental(incremental);
        self.weglide_distance.set_incremental(incremental);
        self.weglide_fai.set_incremental(incremental);
        self.weglide_or.set_incremental(incremental);
        self.charron_small.set_incremental(incremental);
        self.charron_large.set_incremental(incremental);
    }

    pub fn set_predicted(&mut self, traces: &ContestTraces, predicted: &TracePoint) {
        let contest = self.contest;
        if self.olc_classic.set_predicted(traces.full, predicted) {
            self.olc_league.reset();
            self.olc_plus.reset();
            if contest == Contest::OLC_CLASSIC || contest == Contest::OLC_LEAGUE || contest == Contest::OLC_PLUS {
                self.stats.reset();
            }
        }

        if self.dmst_quad.set_predicted(traces.full, predicted) && contest == Contest::DMST {
            self.stats.reset();
        }

        if self.net_coupe.set_predicted(traces.full, predicted) && contest == Contest::NET_COUPE {
            self.stats.reset();
        }

        if self.weglide_distance.set_predicted(traces.full, predicted) {
            self.weglide_fai.reset();
            self.weglide_or.reset();
            self.weglide_free.reset();
            if contest == Contest::WEGLIDE_DISTANCE
                || contest == Contest::WEGLIDE_FAI
                || contest == Contest::WEGLIDE_OR
                || contest == Contest::WEGLIDE_FREE
            {
                self.stats.reset();
            }
        } else {
            if self.weglide_fai.set_predicted(traces.triangle, predicted) && contest == Contest::WEGLIDE_FAI {
                self.stats.reset();
            }
            if self.weglide_or.set_predicted(traces.full, predicted) && contest == Contest::WEGLIDE_OR {
                self.stats.reset();
            }
        }

        let reset_charron_large = self.charron_large.set_predicted(traces.triangle, predicted);
        let reset_charron_small = self.charron_small.set_predicted(traces.triangle, predicted);
        if reset_charron_large {
            self.charron_small.reset();
        }
        if (reset_charron_large || reset_charron_small) && contest == Contest::CHARRON {
            self.stats.reset();
        }
    }

    pub fn set_contest(&mut self, contest: Contest) {
        self.contest = contest;
    }

    pub fn set_handicap(&mut self, handicap: u32) {
        self.olc_sprint.set_handicap(handicap);
        self.olc_fai.set_handicap(handicap);
        self.olc_classic.set_handicap(handicap);
        self.olc_league.set_handicap(handicap);
        self.olc_plus.set_handicap(handicap);
        self.dmst_quad.set_handicap(handicap);
        self.xcontest_free.set_handicap(handicap);
        self.xcontest_triangle.set_handicap(handicap);
        self.dhv_xc_free.set_handicap(handicap);
        self.dhv_xc_triangle.set_handicap(handicap);
        self.sis_at.set_handicap(handicap);
        self.net_coupe.set_handicap(handicap);
        self.weglide_free.set_handicap(handicap);
        self.weglide_distance.set_handicap(handicap);
        self.weglide_fai.set_handicap(handicap);
        self.weglide_or.set_handicap(handicap);
        self.charron_small.set_handicap(handicap);
        self.charron_large.set_handicap(handicap);
    }

    pub fn update_idle(&mut self, traces: &ContestTraces, exhaustive: bool) -> bool {
        let mut retval = false;
        let stats = &mut self.stats;

        macro_rules! run_dijkstra {
            ($c:expr, $master:expr, $i:expr) => {{
                let r = $c.solve($master, exhaustive);
                run_contest(
                    r,
                    $c.get_best_result(),
                    $c.get_best_solution(),
                    &mut stats.result[$i],
                    &mut stats.solution[$i],
                )
            }};
        }
        macro_rules! run_triangle {
            ($c:expr, $master:expr, $i:expr) => {
                run_dijkstra!($c, $master, $i)
            };
        }

        match self.contest {
            Contest::NONE => {}
            Contest::OLC_SPRINT => {
                retval = run_dijkstra!(self.olc_sprint, traces.sprint, 0);
            }
            Contest::OLC_FAI => {
                retval = run_triangle!(self.olc_fai, traces.triangle, 0);
            }
            Contest::OLC_CLASSIC => {
                retval = run_dijkstra!(self.olc_classic, traces.full, 0);
            }
            Contest::OLC_LEAGUE => {
                retval = run_dijkstra!(self.olc_classic, traces.full, 1);
                let classic = stats.solution[1].clone();
                self.olc_league.feed(&classic);
                let r = self.olc_league.solve(traces.sprint, exhaustive);
                retval |= run_contest(
                    r,
                    self.olc_league.get_best_result(),
                    self.olc_league.get_best_solution(),
                    &mut stats.result[0],
                    &mut stats.solution[0],
                );
            }
            Contest::OLC_PLUS => {
                retval = run_dijkstra!(self.olc_classic, traces.full, 0);
                retval |= run_triangle!(self.olc_fai, traces.triangle, 1);
                if retval {
                    let (r0, s0, r1, s1) =
                        (stats.result[0], stats.solution[0].clone(), stats.result[1], stats.solution[1].clone());
                    self.olc_plus.feed(&r0, &s0, &r1, &s1);
                    let r = self.olc_plus.solve(exhaustive);
                    run_contest(
                        r,
                        self.olc_plus.get_best_result(),
                        self.olc_plus.get_best_solution(),
                        &mut stats.result[2],
                        &mut stats.solution[2],
                    );
                }
            }
            Contest::DMST => {
                retval = run_dijkstra!(self.dmst_quad, traces.full, 0);
            }
            Contest::XCONTEST => {
                retval = run_dijkstra!(self.xcontest_free, traces.full, 0);
                retval |= run_triangle!(self.xcontest_triangle, traces.triangle, 1);
            }
            Contest::DHV_XC => {
                retval = run_dijkstra!(self.dhv_xc_free, traces.full, 0);
                retval |= run_triangle!(self.dhv_xc_triangle, traces.triangle, 1);
            }
            Contest::SIS_AT => {
                retval = run_dijkstra!(self.sis_at, traces.full, 0);
            }
            Contest::NET_COUPE => {
                retval = run_dijkstra!(self.net_coupe, traces.full, 0);
            }
            Contest::WEGLIDE_FREE => {
                retval = run_dijkstra!(self.weglide_distance, traces.full, 0);
                retval |= run_triangle!(self.weglide_fai, traces.triangle, 1);
                retval |= run_dijkstra!(self.weglide_or, traces.full, 2);
                if retval {
                    let (r0, s0) = (stats.result[0], stats.solution[0].clone());
                    let (r1, s1) = (stats.result[1], stats.solution[1].clone());
                    let (r2, s2) = (stats.result[2], stats.solution[2].clone());
                    self.weglide_free.feed(&r0, &s0, &r1, &s1, &r2, &s2);
                    let r = self.weglide_free.solve(exhaustive);
                    run_contest(
                        r,
                        self.weglide_free.get_best_result(),
                        self.weglide_free.get_best_solution(),
                        &mut stats.result[3],
                        &mut stats.solution[3],
                    );
                }
            }
            Contest::WEGLIDE_DISTANCE => {
                retval = run_dijkstra!(self.weglide_distance, traces.full, 0);
            }
            Contest::WEGLIDE_FAI => {
                retval = run_triangle!(self.weglide_fai, traces.triangle, 0);
            }
            Contest::WEGLIDE_OR => {
                retval = run_dijkstra!(self.weglide_or, traces.full, 0);
            }
            Contest::CHARRON => {
                retval = run_dijkstra!(self.charron_large, traces.triangle, 0);
                retval |= run_dijkstra!(self.charron_small, traces.triangle, 1);
            }
        }
        retval
    }

    pub fn solve_exhaustive(&mut self, traces: &ContestTraces) -> bool {
        self.update_idle(traces, true)
    }

    pub fn solve_exhaustive_limits(&mut self, traces: &ContestTraces, max_iterations: u32, max_tree_size: u32) -> bool {
        self.olc_fai.set_max_iterations(max_iterations);
        self.olc_fai.set_max_tree_size(max_tree_size);
        self.dhv_xc_triangle.set_max_iterations(max_iterations);
        self.dhv_xc_triangle.set_max_tree_size(max_tree_size);
        self.weglide_fai.set_max_iterations(max_iterations);
        self.weglide_fai.set_max_tree_size(max_tree_size);
        self.solve_exhaustive(traces)
    }

    pub fn reset(&mut self) {
        self.stats.reset();
        self.olc_sprint.reset();
        self.olc_fai.reset();
        self.olc_classic.reset();
        self.olc_league.reset();
        self.olc_plus.reset();
        self.dmst_quad.reset();
        self.xcontest_free.reset();
        self.xcontest_triangle.reset();
        self.dhv_xc_free.reset();
        self.dhv_xc_triangle.reset();
        self.sis_at.reset();
        self.net_coupe.reset();
        self.weglide_free.reset();
        self.weglide_distance.reset();
        self.weglide_fai.reset();
        self.weglide_or.reset();
        self.charron_small.reset();
        self.charron_large.reset();
    }

    pub fn get_stats(&self) -> &ContestStatistics {
        &self.stats
    }
}
