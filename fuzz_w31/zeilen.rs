// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: gemeinsame Zeilenaufbereitung der NMEA-Fuzzer: Pruefsumme neu setzen, damit Mutanten bis in die Auswertung kommen.

pub fn mit_pruefsumme(zeile: &[u8]) -> Vec<u8> {
    let z = &zeile[..zeile.iter().position(|&c| c == 0 || c == b'\r').unwrap_or(zeile.len())];
    if z.first() != Some(&b'$') && z.first() != Some(&b'!') {
        return z.to_vec();
    }
    // Jede achte Zeile bleibt, wie sie ist (falsche oder fehlende Pruefsumme)
    if z.len() % 8 == 7 {
        return z.to_vec();
    }
    let ende = z.iter().rposition(|&c| c == b'*').unwrap_or(z.len());
    let mut aus = z[..ende].to_vec();
    let summe = aus[1..].iter().fold(0u8, |a, &c| a ^ c);
    aus.extend_from_slice(format!("*{summe:02X}").as_bytes());
    aus
}
