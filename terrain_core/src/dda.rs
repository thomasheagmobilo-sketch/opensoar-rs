// SPDX-License-Identifier: GPL-2.0-or-later
//! tempo2: Schrittfolge `i * d / n` (i = 0, 1, 2, ...) ohne Ganzzahldivision je Punkt.
//!
//! Das Original rechnet je Punkt `(i * d) / n` in `int` (Division rundet gegen 0). `Dda` liefert
//! dieselben Werte durch Fortschreiben von Quotient und Rest (Bresenham/DDA):
//! mit `|d| = base * n + rem` ist `|i*d| / n` je Schritt `base`, plus 1 beim Rest-Übertrag.
//! Das Vorzeichen wird nach der Betragsrechnung angebracht, so rundet auch bei negativem `d`
//! gegen 0 (nicht gegen minus unendlich).
//!
//! Exakt nur, solange `|d| * n` in `i32` passt (dann läuft auch das Original ohne Überlauf).
//! Sonst (und bei `n <= 0`, `d == i32::MIN`) rechnet `Dda` die alte Formel mit denselben
//! Wrapping-Operationen; so bleibt jede Eingabe bitgleich zum Original.

#[derive(Clone, Copy, Debug)]
pub struct Dda {
    fast: bool,
    /// aktueller Wert (schneller Weg)
    sq: i32,
    /// Rest zum Zähler `n` (0 <= r < n)
    r: u32,
    /// Schrittweite des Quotienten mit Vorzeichen
    base_s: i32,
    /// Rest je Schritt (|d| % n)
    rem: u32,
    n: u32,
    /// +1 oder -1
    sgn: i32,
    /// Rückfallweg: alte Formel
    i: i32,
    d: i32,
    nn: i32,
}

impl Dda {
    #[inline]
    pub fn new(d: i32, n: i32) -> Self {
        let fast = n > 0 && d != i32::MIN && (d.unsigned_abs() as i64) * (n as i64) <= i32::MAX as i64;
        Self::build(d, n, fast)
    }

    /// Erzwingt den Rückfallweg (nur für Tests).
    #[cfg(test)]
    fn new_slow(d: i32, n: i32) -> Self {
        Self::build(d, n, false)
    }

    #[inline]
    fn build(d: i32, n: i32, fast: bool) -> Self {
        let (base_s, rem, nu, sgn) = if fast {
            let adx = d.unsigned_abs();
            let nu = n as u32;
            let sgn = if d < 0 { -1 } else { 1 };
            ((adx / nu) as i32 * sgn, adx % nu, nu, sgn)
        } else {
            (0, 0, 1, 1)
        };
        Dda { fast, sq: 0, r: 0, base_s, rem, n: nu, sgn, i: 0, d, nn: n }
    }

    /// Wert für den aktuellen Index `i`, danach `i + 1`.
    #[inline(always)]
    pub fn step(&mut self) -> i32 {
        if self.fast {
            let v = self.sq;
            let r = self.r + self.rem;
            if r >= self.n {
                self.r = r - self.n;
                self.sq = self.sq.wrapping_add(self.base_s).wrapping_add(self.sgn);
            } else {
                self.r = r;
                self.sq = self.sq.wrapping_add(self.base_s);
            }
            v
        } else {
            let v = self.i.wrapping_mul(self.d) / self.nn;
            self.i = self.i.wrapping_add(1);
            v
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dda;

    struct Lcg(u64);
    impl Lcg {
        fn step(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            self.0 >> 11
        }
    }

    fn alt(i: i32, d: i32, n: i32) -> i32 {
        i.wrapping_mul(d) / n
    }

    fn pruefe(d: i32, n: i32, slow: bool) -> u64 {
        let mut a = if slow { Dda::new_slow(d, n) } else { Dda::new(d, n) };
        for i in 0..=n {
            assert_eq!(a.step(), alt(i, d, n), "d={d} n={n} i={i} slow={slow}");
        }
        n as u64 + 1
    }

    /// Zufallsschleife gegen die alte Divisionsformel: > 10^6 Werte, negative und positive d,
    /// kleine und große Skalen, auch Überlauffälle (Rückfallweg) und Grenzfälle.
    #[test]
    fn gleich_alte_formel_zufall() {
        let mut g = Lcg(88172645463325252);
        let mut summe = 0u64;
        let mut neg = 0u64;
        let mut ueberlauf = 0u64;
        while summe < 4_000_000 {
            let n = match g.step() % 4 {
                0 => 1 + (g.step() % 8) as i32,
                1 => 1 + (g.step() % 400) as i32,
                2 => 1 + (g.step() % 4096) as i32,
                _ => 1 + (g.step() % 20000) as i32,
            };
            let d = match g.step() % 5 {
                0 => (g.step() % 2000) as i32 - 1000,
                1 => (g.step() % 2_000_000) as i32 - 1_000_000,
                2 => (g.step() % 200_000_000) as i32 - 100_000_000,
                3 => g.step() as i32,
                _ => (g.step() % 64) as i32 * n - 32 * n, // Vielfache von n: Rest 0
            };
            if d < 0 {
                neg += 1;
            }
            if (d.unsigned_abs() as i64) * (n as i64) > i32::MAX as i64 {
                ueberlauf += 1;
            }
            summe += pruefe(d, n, false);
        }
        assert!(neg > 100 && ueberlauf > 100, "Zufall deckt Fälle nicht ab: neg={neg} ueb={ueberlauf}");
    }

    #[test]
    fn gleich_alte_formel_grenzen() {
        for &d in &[0, 1, -1, 2, -2, 255, -256, 257, i32::MAX, i32::MIN + 1, 1 << 20, -(1 << 20), 1_048_575] {
            for &n in &[1, 2, 3, 7, 255, 2047, 2048, 4095, 65535] {
                pruefe(d, n, false);
            }
        }
        // Rückfallweg selbst ebenfalls gegen die alte Formel
        for &d in &[0, 5, -5, 1_000_003, -1_000_003] {
            for &n in &[1, 2, 7, 300] {
                pruefe(d, n, true);
            }
        }
    }

    /// Rundung gegen 0 bei negativem d (nicht Abrunden): -7/2 = -3, nicht -4.
    #[test]
    fn rundet_gegen_null() {
        let mut a = Dda::new(-7, 2);
        assert_eq!([a.step(), a.step(), a.step()], [0, -3, -7]);
        let mut b = Dda::new(-1, 3);
        assert_eq!([b.step(), b.step(), b.step(), b.step()], [0, 0, 0, -1]);
    }
}
