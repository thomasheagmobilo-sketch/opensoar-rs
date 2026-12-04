// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod sampled_task_point;
pub mod scored_task_point;
pub mod task_leg;
pub mod task_point;
pub mod task_point_type;
pub mod task_waypoint;

pub use sampled_task_point::SampledTaskPoint;
pub use scored_task_point::{ScoredTaskPoint, ScoredTaskPointHooks};
pub use task_leg::{LegPoint, TaskLeg};
pub use task_point::{TaskPoint, TaskPointExt};
pub use task_point_type::TaskPointType;
pub use task_waypoint::TaskWaypoint;
