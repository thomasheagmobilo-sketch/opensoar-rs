// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Port/TTYEnumerator.cpp: zählt TTY-Geräte aus dem Verzeichnis /dev auf.
//! Die Betriebssystem-Zugriffe (Verzeichnis lesen, Zeichengerät prüfen, `access(R_OK|W_OK)`) laufen über `TtyFs`,
//! damit die Bibliothek ohne `unsafe` auskommt und gegen ein Testverzeichnis prüfbar bleibt.

/// Größe des Pfadpuffers `char path[64]` des Originals.
pub const PATH_SIZE: usize = 64;

pub trait TtyFs {
    /// `opendir("/dev")` + alle `readdir`-Namen in Verzeichnisreihenfolge; `None` = opendir schlug fehl.
    fn read_dir(&mut self) -> Option<Vec<Vec<u8>>>;
    /// `File::IsCharDev(path)`: stat (folgt Symlinks) und S_ISCHR.
    fn is_char_dev(&mut self, path: &[u8]) -> bool;
    /// `access(path, R_OK|W_OK) == 0`
    fn access_rw(&mut self, path: &[u8]) -> bool;
}

fn is_lower_hex(c: u8) -> bool {
    c.is_ascii_digit() || (b'a'..=b'f').contains(&c)
}

/// `CheckTTYName(name)`: "tty*" (ohne Pseudo-Terminals und ohne Ziffer nach "tty") oder "rfcomm*".
pub fn check_tty_name(name: &[u8]) -> bool {
    if let Some(t) = name.strip_prefix(b"tty") {
        let at = |i: usize| t.get(i).copied().unwrap_or(0);
        if at(0) == 0 {
            // "/dev/tty" selbst
            return false;
        }
        // Pseudo-Terminal-Slaves
        if ((b'a'..=b'e').contains(&at(0)) || (b'p'..=b'z').contains(&at(0))) && is_lower_hex(at(1)) && at(2) == 0 {
            return false;
        }
        // "/dev/tty0", ...
        if at(0).is_ascii_digit() {
            return false;
        }
        true
    } else {
        name.starts_with(b"rfcomm")
    }
}

pub struct TtyEnumerator<F: TtyFs> {
    fs: F,
    entries: Option<std::vec::IntoIter<Vec<u8>>>,
    failed: bool,
}

impl<F: TtyFs> TtyEnumerator<F> {
    pub fn new(mut fs: F) -> Self {
        let list = fs.read_dir();
        let failed = list.is_none();
        Self { fs, entries: list.map(|l| l.into_iter()), failed }
    }

    /// `HasFailed()`
    pub fn has_failed(&self) -> bool {
        self.failed
    }

    /// `Next()`: absoluter Pfad des nächsten benutzbaren Geräts ("/dev/<name>"), `None` am Ende.
    pub fn next_path(&mut self) -> Option<Vec<u8>> {
        let entries = self.entries.as_mut()?;
        for name in entries {
            if !check_tty_name(&name) {
                continue;
            }
            let mut path = b"/dev/".to_vec();
            path.extend_from_slice(&name);
            // snprintf(path, 64, ...) >= 64: abgeschnitten, ignorieren
            if path.len() >= PATH_SIZE {
                continue;
            }
            if self.fs.is_char_dev(&path) && self.fs.access_rw(&path) {
                return Some(path);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fs(Vec<Vec<u8>>, bool);
    impl TtyFs for Fs {
        fn read_dir(&mut self) -> Option<Vec<Vec<u8>>> {
            if self.1 { Some(self.0.clone()) } else { None }
        }
        fn is_char_dev(&mut self, p: &[u8]) -> bool {
            !p.ends_with(b"S0")
        }
        fn access_rw(&mut self, p: &[u8]) -> bool {
            !p.ends_with(b"ACM1")
        }
    }

    #[test]
    fn namen_und_filter() {
        for (n, ok) in [("tty", false), ("ttya1", false), ("ttyp0", false), ("ttyq9", false), ("ttya", true), ("ttyaz", true), ("ttyabc", true), ("tty0", false), ("ttyUSB0", true), ("rfcomm0", true), ("rfcom", false), ("xtty", false)] {
            assert_eq!(check_tty_name(n.as_bytes()), ok, "{}", n);
        }
        let mut e = TtyEnumerator::new(Fs(vec![b"ttyUSB0".to_vec(), b"ttyS0".to_vec(), b"ttyACM1".to_vec(), b"ttyACM0".to_vec(), [b"tty".as_slice(), &[b'x'; 70]].concat(), [b"tty".as_slice(), &[b'x'; 56]].concat()], true));
        assert!(!e.has_failed());
        assert_eq!(e.next_path().unwrap(), b"/dev/ttyUSB0");
        assert_eq!(e.next_path().unwrap(), b"/dev/ttyACM0");
        assert_eq!(e.next_path(), None);
        let mut f = TtyEnumerator::new(Fs(vec![], false));
        assert!(f.has_failed());
        assert_eq!(f.next_path(), None);
    }
}
