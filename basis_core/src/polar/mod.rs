// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod coefficients;
pub mod shape;
#[allow(clippy::module_inception)] // Dateistruktur 1:1 zu C++
pub mod polar;
pub mod parser;
pub mod store;
pub mod glue;
pub mod file_glue;

pub use coefficients::PolarCoefficients;
pub use shape::{PolarPoint, PolarShape};
pub use polar::PolarInfo;
pub use store::{Item, get_all, get_default, DEFAULT_POLAR, INTERNAL_POLARS};
pub use glue::{
    ProfileAccess, get_default as glue_get_default, load_from_profile,
    load_from_profile_or_default,
};
pub use file_glue::{
    LineReader, StdLineReader, StringLineReader, load_from_file, load_from_lines,
    load_from_reader, save_to_file, save_to_string,
};
