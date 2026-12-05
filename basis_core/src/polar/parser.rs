// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::polar::{PolarInfo, PolarShape};
use crate::units::Unit;
use crate::units::system::{to_sys_unit, to_user_unit};

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

pub fn parse_double(s: &str) -> (f64, usize) {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    let start = i;
    let mut negative = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        negative = b[i] == b'-';
        i += 1;
    }
    let mut word_end = i;
    while word_end < b.len() && b[word_end].is_ascii_alphabetic() {
        word_end += 1;
    }
    if word_end > i {
        let word = &s[i..word_end];
        let lower = word.to_ascii_lowercase();
        if lower == "inf" || lower == "infinity" {
            return (if negative { f64::NEG_INFINITY } else { f64::INFINITY }, word_end);
        }
        if lower == "nan" {
            let mut end = word_end;
            if end < b.len() && b[end] == b'(' {
                if let Some(close) = s[end..].find(')') {
                    end += close + 1;
                }
            }
            return (if negative { -f64::NAN } else { f64::NAN }, end);
        }
        return (0.0, start);
    }

    let mut digits = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if !digits {
        return (0.0, start);
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut exponent_end = i + 1;
        if exponent_end < b.len() && (b[exponent_end] == b'+' || b[exponent_end] == b'-') {
            exponent_end += 1;
        }
        let exp_start = exponent_end;
        while exponent_end < b.len() && b[exponent_end].is_ascii_digit() {
            exponent_end += 1;
        }
        if exponent_end > exp_start {
            i = exponent_end;
        }
    }
    let value = s[start..i].parse::<f64>().unwrap_or(0.0);
    (value, i)
}

fn byte_at(s: &str, i: usize) -> u8 {
    s.as_bytes().get(i).copied().unwrap_or(0)
}

pub fn parse_polar_shape(shape: &mut PolarShape, s: &str) -> bool {
    let (v1, mut p) = parse_double(s);
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w1, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (v2, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w2, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (v3, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w3, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != 0 {
        return false;
    }

    shape.points[0].v = to_sys_unit(v1, Unit::KilometerPerHour);
    shape.points[0].w = w1;
    shape.points[1].v = to_sys_unit(v2, Unit::KilometerPerHour);
    shape.points[1].w = w2;
    shape.points[2].v = to_sys_unit(v3, Unit::KilometerPerHour);
    shape.points[2].w = w3;
    true
}

pub fn parse_polar(polar: &mut PolarInfo, s: &str) -> bool {
    if s.starts_with('*') {
        return false;
    }

    let (mass, mut p) = parse_double(s);
    if byte_at(s, p) != b',' {
        return false;
    }
    let (ballast, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (v1, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w1, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (v2, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w2, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (v3, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;
    if byte_at(s, p) != b',' {
        return false;
    }
    let (w3, p2) = parse_double(&s[p + 1..]);
    p += 1 + p2;

    let mut wing_area = 0.0;
    let mut v_no = 0.0;
    if byte_at(s, p) == b',' {
        let (value, p2) = parse_double(&s[p + 1..]);
        wing_area = value;
        p += 1 + p2;
    }
    if byte_at(s, p) == b',' {
        let (value, _) = parse_double(&s[p + 1..]);
        v_no = value;
    }

    polar.shape.reference_mass = mass;
    polar.max_ballast = ballast;
    polar.shape.points[0].v = to_sys_unit(v1, Unit::KilometerPerHour);
    polar.shape.points[0].w = w1;
    polar.shape.points[1].v = to_sys_unit(v2, Unit::KilometerPerHour);
    polar.shape.points[1].w = w2;
    polar.shape.points[2].v = to_sys_unit(v3, Unit::KilometerPerHour);
    polar.shape.points[2].w = w3;
    polar.wing_area = wing_area;
    polar.v_no = v_no;
    true
}

fn c_fmt(x: f64, prec: usize) -> String {
    if x.is_nan() {
        // bionic-printf gibt das Vorzeichen eines NaN aus ("-nan"), BSD/macOS nicht.
        if cfg!(target_os = "android") && x.is_sign_negative() {
            "-nan".to_string()
        } else {
            "nan".to_string()
        }
    } else {
        format!("{:.*}", prec, x)
    }
}

pub fn format_polar_shape(shape: &PolarShape) -> String {
    let v1 = to_user_unit(shape.points[0].v, Unit::KilometerPerHour);
    let v2 = to_user_unit(shape.points[1].v, Unit::KilometerPerHour);
    let v3 = to_user_unit(shape.points[2].v, Unit::KilometerPerHour);
    [v1, shape.points[0].w, v2, shape.points[1].w, v3, shape.points[2].w]
        .iter()
        .map(|x| c_fmt(*x, 3))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn format_polar(polar: &PolarInfo, include_v_no: bool) -> String {
    let v1 = to_user_unit(polar.shape.points[0].v, Unit::KilometerPerHour);
    let v2 = to_user_unit(polar.shape.points[1].v, Unit::KilometerPerHour);
    let v3 = to_user_unit(polar.shape.points[2].v, Unit::KilometerPerHour);
    if include_v_no {
        format!(
            "{},{},{},{},{},{},{},{},{},{}",
            c_fmt(polar.shape.reference_mass, 0), c_fmt(polar.max_ballast, 0),
            c_fmt(v1, 3), c_fmt(polar.shape.points[0].w, 3),
            c_fmt(v2, 3), c_fmt(polar.shape.points[1].w, 3),
            c_fmt(v3, 3), c_fmt(polar.shape.points[2].w, 3),
            c_fmt(polar.wing_area, 3), c_fmt(polar.v_no, 3)
        )
    } else {
        format!(
            "{},{},{},{},{},{},{},{},{}",
            c_fmt(polar.shape.reference_mass, 0), c_fmt(polar.max_ballast, 0),
            c_fmt(v1, 3), c_fmt(polar.shape.points[0].w, 3),
            c_fmt(v2, 3), c_fmt(polar.shape.points[1].w, 3),
            c_fmt(v3, 3), c_fmt(polar.shape.points[2].w, 3),
            c_fmt(polar.wing_area, 3)
        )
    }
}
