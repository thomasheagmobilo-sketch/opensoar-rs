#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod wgs84;
pub mod gravity;
pub mod fai_sphere;
pub mod altitude_reference;
pub mod coordinate_format;
pub mod speed_vector;
pub mod geo_point;
pub mod geo_vector;
pub mod earth_math;
pub mod simplified_math;
pub mod geo_bounds;
pub mod quadrilateral;
pub mod search_point;
pub mod search_point_vector;
pub mod utm;
pub mod geoid;
pub mod geo_clip;
pub mod geo_ellipse;
pub mod flat;
pub mod convex_hull;
pub mod memento;

pub use wgs84::*;
pub use gravity::*;
pub use fai_sphere::*;
pub use fai_sphere as FAISphere;
pub use altitude_reference::*;
pub use coordinate_format::*;
pub use speed_vector::*;
pub use geo_point::{GeoPoint, AGeoPoint};
pub use geo_vector::*;
pub use earth_math::*;
pub use simplified_math::*;
pub use geo_bounds::*;
pub use quadrilateral::*;
pub use search_point::*;
pub use search_point_vector::*;
pub use utm::*;
pub use geoid::*;
pub use geo_clip::*;
pub use geo_ellipse::*;
