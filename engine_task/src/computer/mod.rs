// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod distance_stat_computer;
pub mod element_stat_computer;
pub mod incremental_speed_computer;
pub mod task_stats_computer;
pub mod task_vario_computer;
pub mod window_stats_computer;

pub use distance_stat_computer::DistanceStatComputer;
pub use element_stat_computer::ElementStatComputer;
pub use incremental_speed_computer::IncrementalSpeedComputer;
pub use task_stats_computer::TaskStatsComputer;
pub use task_vario_computer::TaskVarioComputer;
pub use window_stats_computer::WindowStatsComputer;
