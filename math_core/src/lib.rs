#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod constants;
pub mod trig;
pub mod angle;
pub mod fast_math;
pub mod fast_rotation;
pub mod fast_trig;

pub mod util;
pub mod quadratic;
pub mod line2d;
pub mod point2d;
pub mod shift;
pub mod classify;
pub mod arange;
pub mod xy_data_store;
pub mod least_squares;
pub mod low_pass_filter;
pub mod av_filter;
pub mod window_filter;
pub mod filter;
pub mod diff_filter;
pub mod differential_window_filter;
pub mod convex_filter;
pub mod histogram;
pub mod kalman_filter_1d;
pub mod self_timing_kalman_filter_1d;
pub mod zero_finder;
pub mod quadrilateral;
pub mod vector;
pub mod screen;
pub mod sun_ephemeris;

pub use angle::Angle;
pub use trig::sin_cos;
pub use fast_math::{compare_squared, ihypot, isqrt4};
pub use fast_rotation::{DoublePoint2D, FastIntegerRotation, FastRotation, FastRowRotation, IntPoint2D};
pub use fast_trig::{fastcosine, fastsine, ifastcosine, ifastsine, invfastcosine};

pub use util::{iround, uround, square, cubic, cathetus, space_diagonal, sigmoid};
pub use quadratic::Quadratic;
pub use line2d::Line2D;
pub use point2d::{dot_product, cross_product, manhattan_distance, FloatPoint2D, UnsignedPoint2D};
pub use shift::rounding_right_shift;
pub use classify::is_finite;
pub use arange::AngleRange;
pub use xy_data_store::XYDataStore;
pub use least_squares::{LeastSquares, ErrorEllipse};
pub use low_pass_filter::low_pass_filter;
pub use av_filter::AvFilter;
pub use window_filter::WindowFilter;
pub use filter::Filter;
pub use diff_filter::DiffFilter;
pub use differential_window_filter::DifferentialWindowFilter;
pub use convex_filter::ConvexFilter;
pub use histogram::Histogram;
pub use kalman_filter_1d::KalmanFilter1d;
pub use self_timing_kalman_filter_1d::SelfTimingKalmanFilter1d;
pub use zero_finder::ZeroFinder;
pub use quadrilateral::{map_in_quadrilateral, calc_quadrilateral_u};
pub use vector::Vector;
pub use screen::{screen_closest_point, polygon_rotate_shift, PixelPoint};
pub use sun_ephemeris::{calc_sun_times, calc_azimuth, GeoPoint, BrokenDateTime, RoughTimeDelta, SunResult};
