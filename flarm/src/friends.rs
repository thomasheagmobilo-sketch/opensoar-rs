// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Friends.cpp/.hpp (namespace FlarmFriends)
use crate::color::FlarmColor;
use crate::global::FlarmGlobal;

pub fn get_friend_color(g: &FlarmGlobal, id: u32) -> FlarmColor {
    match g.traffic_databases.as_ref() {
        None => FlarmColor::None,
        Some(db) => db.get_color(id),
    }
}

pub fn set_friend_color(g: &mut FlarmGlobal, id: u32, color: FlarmColor) {
    let db = g.traffic_databases.as_mut().expect("traffic_databases");
    if color == FlarmColor::None {
        db.flarm_colors.remove(id);
    } else {
        db.flarm_colors.set(id, color);
    }
}
