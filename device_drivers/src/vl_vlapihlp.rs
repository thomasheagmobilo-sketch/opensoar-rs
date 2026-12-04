// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/vlapihlp.cpp. Zeichenketten sind hier Byte-Vektoren
//! mit dem Inhalt bis vor das NUL.

const ALPHABET: &[u8] =
    b" \"#%&'()+-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]_\x60abcdefghijklmnopqrstuvwxyz{|}";

fn is_allowed_igc_char(ch: u8) -> bool {
    ALPHABET.contains(&ch)
}

/// `igc_filter`: Nicht-IGC-Zeichen werden Leerzeichen, rechts wird gestrippt
/// (Zeichen <= 0x20 inklusive NUL).
pub fn igc_filter(st: &mut Vec<u8>) {
    if let Some(n) = st.iter().position(|&c| c == 0) {
        st.truncate(n);
    }
    for c in st.iter_mut() {
        if !is_allowed_igc_char(*c) {
            *c = b' ';
        }
    }
    let mut len = st.len();
    while len > 0 && st[len - 1] <= 0x20 {
        len -= 1;
    }
    st.truncate(len);
}

/// `wordtoserno`: base-36 Seriennummer aus 16-Bit (hier unsigned wie im Original).
pub fn wordtoserno(binaer: u32) -> Vec<u8> {
    const BASE36: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    vec![
        BASE36[((binaer / 36 / 36) % 36) as usize],
        BASE36[((binaer / 36) % 36) as usize],
        BASE36[(binaer % 36) as usize],
    ]
}

/// `pressure2altitude`
pub fn pressure2altitude(druck: u32) -> i64 {
    let gmr: f64 = 9.80665 * 28.9644 / 8314.32;
    let tgrad: f64 = -6.5E-3;
    let p0: f64 = 1013.25;
    let p11: f64 = 0.2233611050922 * p0;
    let t0: f64 = 288.15;
    let t11: f64 = 216.65;
    let p: f64 = 1100.0 * (druck as f64) / 4096.0;
    let hoehe: f64 = if p > p11 {
        t0 * (((tgrad / gmr) * (p0 / p).ln()).exp() - 1.0) / tgrad
    } else {
        t11 * (p11 / p).ln() / gmr + 11000.0
    };
    hoehe as i64
}
