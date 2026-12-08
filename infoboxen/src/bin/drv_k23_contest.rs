// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_contest.cpp (InfoBoxes/Content/Contest.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d};
use engine_contest::settings::Contest;
use infoboxen::content::contest as ct;
use infoboxen::data::InfoBoxData;
use std::sync::atomic::{AtomicBool, Ordering};

static PTM: AtomicBool = AtomicBool::new(false);

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    match k {
        "enable" => c.settings.contest.enable = v != 0,
        "contest" => c.settings.contest.contest = Contest::from_index(v as u32).unwrap(),
        "ptm" => PTM.store(v != 0, Ordering::Relaxed),
        _ => {
            let b = k.as_bytes();
            if b.len() != 3 || b[0] != b'r' || !(b'0'..=b'3').contains(&b[1]) {
                return false;
            }
            let r = &mut c.calc.contest_stats.result[(b[1] - b'0') as usize];
            match b[2] {
                b's' => r.score = d(v),
                b'd' => r.distance = d(v),
                b't' => r.time = d(v),
                _ => return false,
            }
        }
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let ptm = PTM.load(Ordering::Relaxed);
    match f {
        "contest" => ct::update_contest(data, &c.settings, &c.calc, ptm),
        "speed" => ct::update_contest_speed(data, &c.settings, &c.calc, ptm),
        _ => return false,
    }
    PTM.store(false, Ordering::Relaxed);
    true
}

fn main() {
    common::run(apply, exec);
}
