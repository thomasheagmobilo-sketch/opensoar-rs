// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_radio.cpp (InfoBoxes/Content/Radio.cpp).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::Ctx;
use infoboxen::content::radio as rd;
use infoboxen::data::InfoBoxData;
use nmea::ext::{TransponderCode, TransponderMode, TransponderModeKind};

const NAMEN: [&[u8]; 8] = [
    b"",
    b"Delta",
    b"Muenchen Info",
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ01234",
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
    "ÄÖÜÄÖÜÄÖÜÄÖÜÄÖÜÄÖÜÄÖÜÄÖÜ".as_bytes(),
    "AäB".as_bytes(),
    b"Segelflug 123.5",
];

fn set_name(dst: &mut [u8; 32], i: u64) {
    let s = NAMEN[(i % NAMEN.len() as u64) as usize];
    let n = s.len().min(31);
    *dst = [0; 32];
    dst[..n].copy_from_slice(&s[..n]);
}

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    let r = &mut c.settings.radio;
    match k {
        "af" => r.active_frequency.set_kilo_hertz(v as u32),
        "sf" => r.standby_frequency.set_kilo_hertz(v as u32),
        "an" => set_name(&mut r.active_name, v),
        "sn" => set_name(&mut r.standby_name, v),
        "tc" => c.settings.transponder.transponder_code = TransponderCode::new(v as u16),
        "tm" => {
            let m = match v {
                0 => TransponderModeKind::Undefined,
                1 => TransponderModeKind::Off,
                2 => TransponderModeKind::Sby,
                3 => TransponderModeKind::Gnd,
                4 => TransponderModeKind::On,
                5 => TransponderModeKind::Alt,
                _ => TransponderModeKind::Ident,
            };
            c.settings.transponder.transponder_mode = TransponderMode::new(m);
        }
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    match f {
        "active" => rd::update_active_radio_frequency(data, &c.settings),
        "standby" => rd::update_standby_radio_frequency(data, &c.settings),
        "transponder" => rd::update_transponder(data, &c.settings),
        _ => return false,
    }
    true
}

fn main() {
    common::run(apply, exec);
}
