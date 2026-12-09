// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_team.cpp (InfoBoxes/Content/Team.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use basis_core::team_code::TeamCode;
use common::{Ctx, d, val};
use infoboxen::content::team as tm;
use infoboxen::data::InfoBoxData;
use math_core::Angle;
use std::sync::atomic::{AtomicU64, Ordering};

static LO_OWN: AtomicU64 = AtomicU64::new(0);
static LO_FL: AtomicU64 = AtomicU64::new(0);
static LO_TC: AtomicU64 = AtomicU64::new(0);

/// 10 Bytes: 8 aus `lo`, 2 aus `hi`, das letzte immer NUL
fn put(t: &mut TeamCode, lo: u64, hi: u64) {
    let mut b = [0u8; 10];
    b[..8].copy_from_slice(&lo.to_le_bytes());
    b[8..].copy_from_slice(&hi.to_le_bytes()[..2]);
    b[9] = 0;
    t.code = b;
}

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "ref" => c.settings.team_code.team_code_reference_waypoint = v as u32 as i32,
        "fid" => c.settings.team_code.team_flarm_id = v as u32,
        "cs" => {
            let b = (v as u32).to_le_bytes();
            c.settings.team_code.team_flarm_callsign = [b[0], b[1], b[2], 0];
        }
        "tc0" => LO_TC.store(v, Ordering::Relaxed),
        "tc1" => put(&mut c.settings.team_code.team_code, LO_TC.load(Ordering::Relaxed), v),
        "own0" => LO_OWN.store(v, Ordering::Relaxed),
        "own1" => put(&mut c.calc.team.own_teammate_code, LO_OWN.load(Ordering::Relaxed), v),
        "fc0" => LO_FL.store(v, Ordering::Relaxed),
        "fc1" => put(&mut c.calc.team.flarm_teammate_code, LO_FL.load(Ordering::Relaxed), v),
        "cur" => c.calc.team.flarm_teammate_code_current = v != 0,
        "avail" => c.calc.team.teammate_available = v != 0,
        "vb" => c.calc.team.teammate_vector.bearing = Angle::degrees(d(v)),
        "vd" => c.calc.team.teammate_vector.distance = d(v),
        "trk_av" => val(&mut c.basic.track_available, v),
        "trk" => c.basic.track = Angle::degrees(d(v)),
        "tn" => c.basic.flarm.traffic.size = v as usize,
        "t0" | "t1" | "t2" => c.basic.flarm.traffic.array[(k.as_bytes()[1] - b'0') as usize].id = v as u32,
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let s = &c.settings.team_code;
    match f {
        "code" => tm::update_team_code(data, s, &c.calc),
        "brg" => tm::update_team_bearing(data, s, &c.basic, &c.calc),
        "bdiff" => tm::update_team_bearing_diff(data, s, &c.basic, &c.calc),
        "dist" => tm::update_team_distance(data, s, &c.calc),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
