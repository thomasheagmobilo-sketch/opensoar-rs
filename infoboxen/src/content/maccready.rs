// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/MacCready.cpp: InfoBoxContentMacCready::Update (Panels nicht übersetzt).
use super::thermal::set_vspeed;
use crate::data::InfoBoxData;
use computer::settings::ComputerSettings;
use computer::state::DerivedInfo;

pub fn update_mac_cready(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    data.set_title(if settings.task.auto_mc { &b"MC AUTO"[..] } else { &b"MC MANUAL"[..] });
    data.set_value_color(if settings.task.auto_mc { 2 } else { 3 });
    set_vspeed(data, settings.polar.glide_polar_task.get_mc());
    data.set_comment_from_speed(calc.common_stats.v_block, false);
}
