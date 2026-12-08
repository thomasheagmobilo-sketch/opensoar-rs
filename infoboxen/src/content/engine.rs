// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Engine.cpp: CHT, EGT, RPM.
use crate::data::{InfoBoxData, fmt_f};
use basis_core::units::units::{current, to_user_rotation};
use computer::state::MoreData;

/// fmt "{}" fuer double: kuerzeste Darstellung, Exponentform ab 1e16 und unter 1e-4 (wie {fmt}).
pub fn fmt_shortest(v: f64) -> Vec<u8> {
    if v.is_nan() {
        return if v.is_sign_negative() { b"-nan".to_vec() } else { b"nan".to_vec() };
    }
    if v.is_infinite() {
        return if v < 0.0 { b"-inf".to_vec() } else { b"inf".to_vec() };
    }
    let neg = v.is_sign_negative();
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if v == 0.0 {
        out.push('0');
        return out.into_bytes();
    }
    let e = format!("{:e}", v.abs());
    let (mant, exp) = e.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    if !(-4..16).contains(&exp) {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs()));
    } else if exp < 0 {
        out.push_str("0.");
        for _ in 0..(-exp - 1) {
            out.push('0');
        }
        out.push_str(&digits);
    } else if (digits.len() as i32) <= exp + 1 {
        out.push_str(&digits);
        for _ in 0..(exp + 1 - digits.len() as i32) {
            out.push('0');
        }
    } else {
        out.push_str(&digits[..(exp + 1) as usize]);
        out.push('.');
        out.push_str(&digits[(exp + 1) as usize..]);
    }
    out.into_bytes()
}

/// UpdateInfoBoxContentCHT
pub fn update_cht(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.engine.cht_temperature_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(3, 0, basic.engine.cht_temperature.to_user()));
    data.set_value_unit(current().temperature_unit);
}

/// UpdateInfoBoxContentEGT
pub fn update_egt(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.engine.egt_temperature_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(3, 0, basic.engine.egt_temperature.to_user()));
    data.set_value_unit(current().temperature_unit);
}

/// UpdateInfoBoxContentRPM
pub fn update_rpm(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.engine.revolutions_per_second_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_shortest(to_user_rotation(basic.engine.revolutions_per_second as f64)));
    data.set_value_unit(current().rotation_unit);
}
