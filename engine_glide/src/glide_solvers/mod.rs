// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod glide_polar;
pub mod glide_result;
pub mod glide_settings;
pub mod glide_state;
pub mod glue_glide_state;
pub mod instant_speed;
pub mod mac_cready;
pub mod polar_coefficients;

pub use glide_polar::GlidePolar;
pub use glide_result::{GlideResult, Validity};
pub use glide_settings::GlideSettings;
pub use glide_state::GlideState;
pub use glue_glide_state::{TaskPointLike, glide_state_remaining};
pub use instant_speed::instant_speed;
pub use mac_cready::MacCready;
pub use polar_coefficients::PolarCoefficients;
