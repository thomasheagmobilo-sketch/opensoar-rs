// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! system/SystemLoad.cpp (Linux-Zweig): `SystemLoadCPU` über `/proc/stat`, dazu `File::ReadString`
//! (system/FileUtil.cpp: ein einziges `read()` von höchstens size-1 Byte).
//! Der Rückgabewert `OptionalPercent` ist ein `uint_least8_t`; 255 bedeutet "kein Wert", größere oder
//! negative Ergebnisse werden modulo 256 abgeschnitten wie im Original.
//! NICHT übersetzt: der Windows-Zweig (GetProcessTimes) und der Zweig für sonstige Systeme (immer "kein Wert").

use std::io::Read;
use std::path::Path;

const HISTORY_LENGTH: usize = 5;
const INVALID: u8 = 255;

#[derive(Clone, Copy, Default)]
struct Cpu {
    busy: i64,
    idle: i64,
}

/// `File::ReadString(path, buffer, size)`: öffnet, liest einmal höchstens `size - 1` Byte.
/// `None` = open oder read schlägt fehl (z. B. Verzeichnis, Datei fehlt).
pub fn read_string(path: &Path, size: usize) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut buf = vec![0u8; size - 1];
    let n = f.read(&mut buf).ok()?;
    buf.truncate(n);
    Some(buf)
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

fn skip_space(s: &[u8], p: &mut usize) {
    while *p < s.len() && is_space(s[*p]) {
        *p += 1;
    }
}

/// `%ld`: Leerraum überspringen, Vorzeichen, mindestens eine Ziffer (Überlauf: Sättigung wie strtol).
fn scan_long(s: &[u8], p: &mut usize) -> Option<i64> {
    skip_space(s, p);
    let mut q = *p;
    let mut neg = false;
    if q < s.len() && (s[q] == b'+' || s[q] == b'-') {
        neg = s[q] == b'-';
        q += 1;
    }
    let start = q;
    let mut v: i128 = 0;
    while q < s.len() && s[q].is_ascii_digit() {
        if v < (1i128 << 80) {
            v = v * 10 + (s[q] - b'0') as i128;
        }
        q += 1;
    }
    if q == start {
        return None;
    }
    *p = q;
    let v = if neg { -v } else { v };
    Some(v.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
}

/// `sscanf(line, "cpu  %ld %ld %ld %ld ", ...)` mit Ergebnis 4: (user, nice, system, idle).
fn parse_cpu_line(line: &[u8]) -> Option<(i64, i64, i64, i64)> {
    let end = line.iter().position(|&c| c == 0).unwrap_or(line.len());
    let s = &line[..end];
    if !s.starts_with(b"cpu") {
        return None;
    }
    let mut p = 3;
    skip_space(s, &mut p);
    let user = scan_long(s, &mut p)?;
    let nice = scan_long(s, &mut p)?;
    let system = scan_long(s, &mut p)?;
    let idle = scan_long(s, &mut p)?;
    Some((user, nice, system, idle))
}

/// Der Zustand der statischen Verlaufstabelle von `SystemLoadCPU`.
#[derive(Default)]
pub struct SystemLoad {
    history: [Cpu; HISTORY_LENGTH],
}

impl SystemLoad {
    pub fn new() -> Self {
        Self::default()
    }

    /// `SystemLoadCPU()`, wobei `stat` das Ergebnis von `ReadString("/proc/stat", 256)` ist.
    pub fn cpu(&mut self, stat: Option<&[u8]>) -> Option<u8> {
        let (user, nice, system, idle) = parse_cpu_line(stat?)?;
        let current = Cpu { busy: user.wrapping_add(nice).wrapping_add(system), idle };
        let last = self.history[0];
        self.history.copy_within(1.., 0);
        self.history[HISTORY_LENGTH - 1] = current;
        if last.idle == 0 {
            return None;
        }
        let diff_busy = current.busy.wrapping_sub(last.busy);
        let diff_idle = current.idle.wrapping_sub(last.idle);
        let total = diff_busy.wrapping_add(diff_idle);
        if total <= 0 {
            return None;
        }
        let r = (diff_busy.wrapping_mul(100) / total) as u8;
        if r == INVALID { None } else { Some(r) }
    }

    /// Wie `cpu`, liest aber selbst (`read_string(path, 256)`).
    pub fn cpu_from_path(&mut self, path: &Path) -> Option<u8> {
        let line = read_string(path, 256)?;
        self.cpu(Some(&line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Erste Zeile, vier Fueller (die Tabelle vergleicht mit dem Stand von vor 5 Aufrufen), dann die Zielzeile.
    fn nach_fuenf(s: &mut SystemLoad, erste: &[u8], ziel: &[u8]) -> Option<u8> {
        assert_eq!(s.cpu(Some(erste)), None); // Tabelle noch leer
        for _ in 0..4 {
            assert_eq!(s.cpu(Some(b"cpu  1 0 0 1")), None);
        }
        s.cpu(Some(ziel))
    }

    #[test]
    fn ablauf() {
        let mut s = SystemLoad::new();
        assert_eq!(nach_fuenf(&mut s, b"cpu  10 0 10 80 5", b"cpu  20 0 20 160 5"), Some(20)); // busy 20, idle 80
        assert_eq!(s.cpu(None), None);
        assert_eq!(s.cpu(Some(b"xcpu 1 2 3 4")), None);
        assert_eq!(s.cpu(Some(b"cpu 1 2 3")), None);
        assert_eq!(s.cpu(Some(b"cpu -")), None);
        assert_eq!(s.cpu(Some(b"cpu 1 2 x 4")), None); // dritte Zahl fehlt
    }

    #[test]
    fn wertebereich() {
        // busy sinkt: negatives Ergebnis, Abschneiden auf 8 Bit
        let mut t = SystemLoad::new();
        assert_eq!(nach_fuenf(&mut t, b"cpu  100 0 0 100", b"cpu  50 0 0 200"), Some((-50i64 * 100 / 50) as u8));
        // busy 3, idle -2 -> total 1 -> 300 -> 44
        let mut u = SystemLoad::new();
        assert_eq!(nach_fuenf(&mut u, b"cpu  0 0 0 100", b"cpu  3 0 0 98"), Some(44));
    }

    #[test]
    fn lesen() {
        assert!(read_string(Path::new("/gibt/es/nicht"), 256).is_none());
        assert!(read_string(Path::new("/"), 256).is_none());
    }

    #[test]
    fn scan() {
        assert_eq!(parse_cpu_line(b"cpu0 1 2 3 4"), Some((0, 1, 2, 3)));
        assert_eq!(parse_cpu_line(b"cpu\t+1\n-2 3 4 x"), Some((1, -2, 3, 4)));
        assert_eq!(parse_cpu_line(b"cpu 99999999999999999999999 0 0 0"), Some((i64::MAX, 0, 0, 0)));
        assert_eq!(parse_cpu_line(b"cpu 1 2 3 4\0zzz"), Some((1, 2, 3, 4)));
    }
}
