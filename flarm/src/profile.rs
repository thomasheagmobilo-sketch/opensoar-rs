// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/FlarmProfile.cpp: Freundesfarben aus/in die Profilkarte.
use crate::color::{FlarmColor, FlarmColorDatabase};
use crate::id;
use profile_core::ProfileMap;

fn load_color(map: &ProfileMap, db: &mut FlarmColorDatabase, key: &[u8], color: FlarmColor) {
    let ids = match map.get(key) {
        Some(v) => v,
        None => return,
    };
    let ids = profile_core::cstr::c_str(ids);
    let mut p = 0usize;
    loop {
        let (fid, end) = id::parse(ids, p);
        if id::is_defined(fid) {
            db.set(fid, color);
        }
        match ids[end..].iter().position(|&c| c == b',') {
            None => break,
            Some(k) => p = end + k + 1,
        }
    }
}

pub fn load(map: &ProfileMap, db: &mut FlarmColorDatabase) {
    load_color(map, db, b"FriendsGreen", FlarmColor::Green);
    load_color(map, db, b"FriendsBlue", FlarmColor::Blue);
    load_color(map, db, b"FriendsYellow", FlarmColor::Yellow);
    load_color(map, db, b"FriendsMagenta", FlarmColor::Magenta);
}

pub fn save(map: &mut ProfileMap, db: &FlarmColorDatabase) {
    let mut ids: [Vec<u8>; 4] = Default::default();
    for (id, color) in db.iter() {
        if *color == FlarmColor::None {
            continue;
        }
        let idx = *color as usize - 1;
        ids[idx].extend_from_slice(&crate::id::format(*id));
        ids[idx].push(b',');
    }
    map.set(b"FriendsGreen", &ids[0]);
    map.set(b"FriendsBlue", &ids[1]);
    map.set(b"FriendsYellow", &ids[2]);
    map.set(b"FriendsMagenta", &ids[3]);
}
