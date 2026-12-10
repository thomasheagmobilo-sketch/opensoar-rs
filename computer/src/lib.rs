#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod auto_qnh;
pub mod average_vario_computer;
pub mod climb_average_calculator;
pub mod cu_computer;
pub mod glide_ratio_calculator;
pub mod glide_ratio_computer;
pub mod ground_speed_computer;
pub mod plane;
pub mod settings;
pub mod state;
pub mod state_clock;
pub mod flying_computer;
pub mod thermal_base;
pub mod thermal_recency;
pub mod thermal_locator;
pub mod least_squares;
pub mod wave_computer;
pub mod circling_computer;
pub mod thermal_band_computer;
pub mod lift_database_computer;
pub mod wind;

pub mod basic_computer;

pub mod aircraft;
pub mod condition_monitor;
pub mod events;

pub mod flight_statistics;
pub mod log_computer;
pub mod stats_computer;

pub mod warning_computer;
pub mod nearest_airspace;
pub mod glide_computer_air_data;
pub mod trace_computer;
pub mod contest_computer;
pub mod route_planner_glue;
pub mod protected_route_planner;
pub mod protected_task_manager;
pub mod route_computer;
pub mod task_computer;
pub mod glide_computer_blackboard;
pub mod glide_computer;
