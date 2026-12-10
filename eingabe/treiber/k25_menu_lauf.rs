// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k25_menu.cpp (Menu/ExpandMacros.cpp), gleiches Zeilenprotokoll.
use basis_core::units::units as un;
use basis_core::{Unit, UnitSetting};
use dateileser::treiber::txt;
use eingabe::menu::*;
use std::io::{self, BufRead, Write};

pub fn lauf(no_http: bool) {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let Some(vu) = it.next().and_then(|t| t.parse::<u8>().ok()) else { continue };
        let destlen: usize = it.next().unwrap().parse().unwrap();
        let input = txt(it.next().unwrap());
        un::set_config(UnitSetting::new(
            Unit::Kilometer, Unit::Meter, Unit::DegreesCelcius, Unit::KilometerPerHour, Unit::from_u8(vu),
            Unit::KilometerPerHour, Unit::KilometerPerHour, Unit::Hectopascal, Unit::KgPerM2, Unit::Kg, Unit::Rpm,
        ));
        let mut s = MenuState { no_http, ..MenuState::default() };
        let rest: Vec<&str> = it.collect();
        for kv in rest.chunks(2) {
            let (k, hv) = (kv[0], kv[1]);
            let v = if k == "ptitle" { 0 } else { u64::from_str_radix(hv, 16).unwrap() };
            let b = v != 0;
            match k {
                "task_valid" => s.task_valid = b,
                "ord_valid" => s.ordered_task_valid = b,
                "opt_starts" => s.has_optional_starts = b,
                "task_type" => s.task_type = [TaskType::None, TaskType::Ordered, TaskType::Abort, TaskType::Goto][v as usize],
                "has_next" => s.active_has_next = b,
                "has_prev" => s.active_has_previous = b,
                "next_last" => s.next_is_last = b,
                "prev_first" => s.previous_is_first = b,
                "started" => s.started = b,
                "circling" => s.circling = b,
                "terrain_valid" => s.terrain_valid = b,
                "auto_mc" => s.auto_mc = b,
                "auto_mc_mode" => s.auto_mc_mode = [AutoMcMode::FinalGlide, AutoMcMode::ClimbAverage, AutoMcMode::Both][v as usize],
                "mc" => s.mc = f64::from_bits(v),
                "stf" => s.stf_mode = [TriState::False, TriState::True, TriState::Unknown][v as usize],
                "flarm" => s.flarm_available = b,
                "replay" => s.gps_replay = b,
                "ptm" => s.have_task_manager = b,
                "task" => s.has_active_task = b,
                "adv" => {
                    s.advance = [AdvanceState::Manual, AdvanceState::Auto, AdvanceState::StartArmed, AdvanceState::StartDisarmed, AdvanceState::TurnArmed, AdvanceState::TurnDisarmed][v as usize]
                }
                "as_empty" => s.airspaces_empty = b,
                "wp_empty" => s.waypoints_empty = b,
                "rasp" => {
                    s.rasp_items = (v >> 1) as u32;
                    s.have_rasp = v & 1 != 0;
                }
                "dev" => s.have_devices = b,
                "vega" => s.has_vega = b,
                "logger" => s.have_logger = b,
                "logger_on" => s.logger_active = b,
                "movement" => s.movement_detected = b,
                "traffic" => s.traffic_widget = b,
                "tz_auto" => s.traffic_auto_zoom = b,
                "tz_north" => s.traffic_north_up = b,
                "full" => s.full_screen = b,
                "vol" => s.vario_volume = v as u8,
                "vario_on" => s.vario_enabled = b,
                "gauge" => s.traffic_gauge = b,
                "trail" => s.trail = [TrailLength::Off, TrailLength::Long, TrailLength::Short, TrailLength::Full][v as usize],
                "as_on" => s.airspace_enabled = b,
                "as_mode" => {
                    s.airspace_mode = [AirspaceMode::AllOn, AirspaceMode::Clip, AirspaceMode::Auto, AirspaceMode::AllBelow, AirspaceMode::Inside, AirspaceMode::AllOff][v as usize]
                }
                "topo" => s.topography_enabled = b,
                "terrain_on" => s.terrain_enabled = b,
                "autozoom" => s.auto_zoom = b,
                "label" => s.label_selection = v as u8,
                "aux" => s.auxiliary_enabled = b,
                "dmode" => s.force_display_mode = [DisplayMode::None, DisplayMode::Circling, DisplayMode::Cruise, DisplayMode::FinalGlide][v as usize],
                "page" => {}
                "ptitle" => s.next_page_title = txt(hv),
                _ => {
                    let _ = writeln!(out, "FEHLER Schluessel {k}");
                    return;
                }
            }
        }
        let mut dest = vec![0xAAu8; destlen];
        let invalid = expand_macros(&input, &mut dest, &s);
        let mut h = String::with_capacity(destlen * 2);
        for c in &dest {
            h.push_str(&format!("{c:02x}"));
        }
        let _ = writeln!(out, "{} {}", invalid as i32, h);
    }
}
