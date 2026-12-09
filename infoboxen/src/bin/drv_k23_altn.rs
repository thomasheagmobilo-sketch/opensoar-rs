// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_altn.cpp (InfoBoxes/Content/Alternate.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use engine_glide::glide_solvers::glide_result::Validity;
use engine_task::unordered::alternate_task::{AlternateList, AlternatePoint};
use engine_task::waypoint::Waypoint;
use geo_core::GeoPoint;
use infoboxen::content::alternate as al;
use infoboxen::data::InfoBoxData;
use math_core::Angle;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, Default)]
struct AltIn {
    nm: [u64; 4],
    bearing: f64,
    distance: f64,
    altd: f64,
    hc: f64,
    ph: f64,
    val: u64,
}

#[derive(Default)]
struct St {
    a: [AltIn; 8],
    na: u64,
    idx: u64,
    ptm: u64,
}

thread_local! { static ST: RefCell<St> = RefCell::new(St::default()); }

fn text(p: &[u64; 4]) -> Vec<u8> {
    let mut t: Vec<u8> = p.iter().flat_map(|x| x.to_le_bytes()).collect();
    while t.last() == Some(&0) {
        t.pop();
    }
    t
}

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "track" => c.basic.track = Angle::degrees(d(v)),
        "track_av" => val(&mut c.basic.track_available, v),
        "ptm" => ST.with(|s| s.borrow_mut().ptm = v),
        "na" => ST.with(|s| s.borrow_mut().na = v),
        "idx" => ST.with(|s| s.borrow_mut().idx = v),
        _ => {
            let b = k.as_bytes();
            if b.len() < 3 || b[0] != b'a' || !(b'0'..=b'7').contains(&b[1]) {
                return false;
            }
            let i = (b[1] - b'0') as usize;
            let r = &k[2..];
            return ST.with(|s| {
                let a = &mut s.borrow_mut().a[i];
                match r {
                    "n0" | "n1" | "n2" | "n3" => a.nm[(r.as_bytes()[1] - b'0') as usize] = v,
                    "b" => a.bearing = d(v),
                    "d" => a.distance = d(v),
                    "ad" => a.altd = d(v),
                    "hc" => a.hc = d(v),
                    "ph" => a.ph = d(v),
                    "v" => a.val = v,
                    _ => return false,
                }
                true
            });
        }
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let (list, idx, ptm): (AlternateList, u32, bool) = ST.with(|s| {
        let s = s.borrow();
        let mut l = AlternateList::new();
        for a in s.a.iter().take(s.na as usize) {
            let mut w = Waypoint::new(GeoPoint::new(Angle::degrees(0.0), Angle::degrees(0.0)));
            w.name = text(&a.nm);
            let mut ap = AlternatePoint::new(Rc::new(w));
            ap.solution.vector.bearing = Angle::degrees(a.bearing);
            ap.solution.vector.distance = a.distance;
            ap.solution.altitude_difference = a.altd;
            ap.solution.height_climb = a.hc;
            ap.solution.pure_glide_height = a.ph;
            ap.solution.validity = match a.val {
                0 => Validity::OK,
                1 => Validity::WIND_EXCESSIVE,
                2 => Validity::MACCREADY_INSUFFICIENT,
                _ => Validity::NO_SOLUTION,
            };
            l.push(ap);
        }
        (l, s.idx as u32, s.ptm != 0)
    });
    let alternates = ptm.then_some(&list);
    match f {
        "name" => al::update_alternate_name(data, idx, alternates, &c.basic),
        "gr" => al::update_alternate_gr(data, idx, alternates),
        _ => return false,
    }
    ST.with(|s| *s.borrow_mut() = St::default());
    true
}

fn main() {
    common::run(apply, exec);
}
