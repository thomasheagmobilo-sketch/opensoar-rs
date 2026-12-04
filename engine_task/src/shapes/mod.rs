// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod fai_triangle_area;
pub mod fai_triangle_point_validator;
pub mod fai_triangle_rules;
pub mod fai_triangle_settings;
pub mod fai_triangle_task;

pub use fai_triangle_area::{generate_fai_triangle_area, FAI_TRIANGLE_SECTOR_MAX};
pub use fai_triangle_point_validator::FAITrianglePointValidator;
pub use fai_triangle_rules::FAITriangleRules;
pub use fai_triangle_settings::{FAITriangleSettings, Threshold};
pub use fai_triangle_task::{FAITriangleValidator, OrderedTaskLike};
