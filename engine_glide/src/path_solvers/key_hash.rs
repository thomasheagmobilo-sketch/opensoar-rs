// SPDX-License-Identifier: GPL-2.0-or-later
//! Billiger Hash fuer kleine, intern erzeugte Ganzzahlschluessel (`ScanTaskPoint`).
//!
//! Die Standardtabelle nimmt SipHash gegen fremdgesteuerte Schluessel; hier sind die
//! Schluessel Stufen- und Punktindizes. Die Tabelle wird nie iteriert, die Wahl des
//! Hashes aendert also keine Ergebnisse (w34, Messung in `berichte/w34.md`).

use std::hash::{BuildHasherDefault, Hasher};

/// Ungerade Konstante nahe 2^64 / goldener Schnitt (multiplikatives Streuen).
const STREUEN: u64 = 0x9E37_79B9_7F4A_7C15;

#[derive(Clone, Copy, Debug, Default)]
pub struct KeyHasher(u64);

impl Hasher for KeyHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.write_u64(u64::from(i));
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(32) ^ i).wrapping_mul(STREUEN);
    }

    /// Die Tabelle nimmt die unteren Bits fuer den Platz und die oberen sieben zum
    /// Vorfiltern; nach der Multiplikation sind nur die oberen gut gemischt.
    #[inline]
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

pub type KeyBuildHasher = BuildHasherDefault<KeyHasher>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path_solvers::ScanTaskPoint;
    use std::collections::HashSet;
    use std::hash::BuildHasher;

    /// Alle Schluessel eines grossen Netzes (32 Stufen x 4096 Punkte) bleiben verschieden
    /// und verteilen sich in den unteren Bits ohne grobe Haeufung.
    #[test]
    fn streut_stufen_und_punkte() {
        let b = KeyBuildHasher::default();
        let mut voll = HashSet::new();
        let mut faecher = vec![0u32; 1 << 12];
        for stufe in 0..32 {
            for punkt in 0..4096 {
                let h = b.hash_one(ScanTaskPoint::new(stufe, punkt));
                assert!(voll.insert(h));
                faecher[(h & 0xfff) as usize] += 1;
            }
        }
        // Mittel 32 je Fach
        assert!(faecher.iter().all(|&n| n < 96), "{:?}", faecher.iter().max());
    }
}
