#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod abstract_task;
pub mod computer;
pub mod factory;
pub mod observation_zones;
pub mod ordered;
pub mod path_solvers;
pub mod points;
pub mod shapes;
pub mod solvers;
pub mod stats;
pub mod visitors;
pub mod waypoint;
pub mod waypoint_source;

pub mod route_config;
pub mod task_behaviour;
pub mod task_events;
pub mod task_interface;
pub mod task_manager;
pub mod task_type;
pub mod unordered;

pub use computer::{
    DistanceStatComputer, ElementStatComputer, IncrementalSpeedComputer, TaskStatsComputer,
    TaskVarioComputer, WindowStatsComputer,
};
pub use observation_zones::{
    AnnularSectorZone, Boundary, CylinderZone, KeyholeZone, LineSectorZone, ObservationZone,
    ObservationZoneClient, ObservationZonePoint, SectorZone, Shape, SymmetricSectorZone,
};
pub use points::{ScoredTaskPoint, SampledTaskPoint, TaskLeg, TaskPoint, TaskPointType, TaskWaypoint};
pub use route_config::RoutePlannerConfig;
pub use shapes::{
    FAITrianglePointValidator, FAITriangleRules, FAITriangleSettings, FAI_TRIANGLE_SECTOR_MAX,
};
pub use stats::{
    CommonStats, DistanceStat, ElementStat, StartStats, TaskStats, TaskSummary, TaskSummaryPoint,
    TaskVario, WindowStats,
};
pub use task_behaviour::{AbortTaskMode, SectorDefaults, TaskBehaviour, TaskStartMargins};
pub use task_events::TaskEvents;
pub use task_interface::TaskInterface;
pub use task_type::TaskType;
pub use waypoint::Waypoint;
