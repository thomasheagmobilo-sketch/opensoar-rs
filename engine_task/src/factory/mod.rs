// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Engine/Task/Factory/`: je C++-Datei eine Rust-Datei. Die Basisklasse
//! `AbstractTaskFactory` liegt als `TaskFactory` in `ordered/abstract_task_factory.rs`
//! (Huelle um `&mut OrderedTask`); die Unterklassen liefern hier ihre Daten
//! (Punkttyp-Mengen, Randbedingungen) und Ueberschreibungen.

pub mod aat_task_factory;
pub mod abstract_task_factory;
pub mod constraints;
pub mod create;
pub mod fai_goal_task_factory;
pub mod fai_or_task_factory;
pub mod fai_task_factory;
pub mod fai_triangle_task_factory;
pub mod legal_point_set;
pub mod mat_task_factory;
pub mod mixed_task_factory;
pub mod rt_task_factory;
pub mod task_factory_type;
pub mod task_point_factory_type;
pub mod touring_task_factory;
pub mod validation_error;
