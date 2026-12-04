// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod task_best_mc;
pub mod task_cruise_efficiency;
pub mod task_effective_mac_cready;
pub mod task_glide_required;
pub mod task_mac_cready;
pub mod task_mac_cready_remaining;
pub mod task_mac_cready_total;
pub mod task_mac_cready_travelled;
pub mod task_min_target;
pub mod task_opt_target;
pub mod task_solve_travelled;

pub use task_best_mc::TaskBestMc;
pub use task_cruise_efficiency::TaskCruiseEfficiency;
pub use task_effective_mac_cready::TaskEffectiveMacCready;
pub use task_glide_required::TaskGlideRequired;
pub use task_mac_cready::{TaskMacCready, TaskMacCreadyKind, MAX_SIZE};
pub use task_mac_cready_remaining::TaskMacCreadyRemaining;
pub use task_mac_cready_total::TaskMacCreadyTotal;
pub use task_mac_cready_travelled::TaskMacCreadyTravelled;
pub use task_min_target::TaskMinTarget;
pub use task_opt_target::TaskOptTarget;
pub use task_solve_travelled::TaskSolveTravelled;
