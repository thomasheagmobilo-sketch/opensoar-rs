// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Nachbildung von printf("%g") (Standardgenauigkeit 6) und snprintf-Abschneiden. Die Ziffern kommen
//! aus Rusts exakter `{:e}`-Rundung (richtig gerundet wie glibc/bionic/Apple-libc).

/// printf("%.<prec>g") mit prec >= 1
pub fn format_g(value: f64, prec: usize) -> Vec<u8> {
    if value.is_nan() {
        return if value.is_sign_negative() { b"-nan".to_vec() } else { b"nan".to_vec() };
    }
    if value.is_infinite() {
        return if value < 0.0 { b"-inf".to_vec() } else { b"inf".to_vec() };
    }
    let p = if prec == 0 { 1 } else { prec };
    let neg = value.is_sign_negative();
    let a = value.abs();
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if a == 0.0 {
        out.push('0');
        return out.into_bytes();
    }
    // Exponent nach dem Runden auf p signifikante Stellen
    let e = format!("{:.*e}", p - 1, a);
    let (mant, exp) = e.split_once('e').unwrap();
    let x: i32 = exp.parse().unwrap();
    if x < -4 || x >= p as i32 {
        let mut m = mant.to_string();
        if m.contains('.') {
            while m.ends_with('0') {
                m.pop();
            }
            if m.ends_with('.') {
                m.pop();
            }
        }
        out.push_str(&m);
        out.push('e');
        out.push(if x < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", x.abs()));
    } else {
        let decimals = (p as i32 - 1 - x) as usize;
        let mut f = format!("{:.*}", decimals, a);
        if f.contains('.') {
            while f.ends_with('0') {
                f.pop();
            }
            if f.ends_with('.') {
                f.pop();
            }
        }
        out.push_str(&f);
    }
    out.into_bytes()
}

/// printf("%g")
pub fn format_g6(value: f64) -> Vec<u8> {
    format_g(value, 6)
}
