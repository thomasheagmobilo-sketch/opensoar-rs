// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! w32: Mutanten durch den MO-Leser (Sprachdateien) und das Dateiverzeichnis.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use oberflaeche::file_repository::{FileRepository, NLineReader, parse_file_repository};
use oberflaeche::mo_file::MoFile;

fn mo(d: &[u8]) -> bool {
    let m = MoFile::new(d);
    for i in 0..(m.count() as usize).min(2000) {
        let ((o, l), _) = m.pair(i).expect("Eintrag");
        let _ = m.lookup(&d[o..o + l]);
    }
    let _ = m.pair(m.count() as usize);
    let _ = m.lookup(b"nicht da");
    !m.error()
}

/// "ab" -> "xyz" und "c" -> "d" in beiden Byte-Reihenfolgen.
fn mo_saat(drehen: bool) -> Vec<u8> {
    let mut v = Vec::new();
    for x in [0x950412de_u32, 0, 2, 28, 44, 0, 0, 2, 60, 1, 67, 3, 63, 1, 69] {
        v.extend_from_slice(&(if drehen { x.swap_bytes() } else { x }).to_le_bytes());
    }
    v.truncate(60);
    v.extend_from_slice(b"ab\0xyz\0c\0d\0");
    v
}

struct Zeilen<'a>(std::slice::Split<'a, u8, fn(&u8) -> bool>);

impl NLineReader for Zeilen<'_> {
    fn read_line(&mut self) -> Option<Vec<u8>> {
        self.0.next().map(<[u8]>::to_vec)
    }
}

fn verzeichnis(d: &[u8]) -> bool {
    let mut repo = FileRepository::default();
    let ende: fn(&u8) -> bool = |&c| c == b'\n';
    let _ = parse_file_repository(&mut repo, &mut Zeilen(d.split(ende)));
    for f in repo.files.iter().take(20) {
        let _ = repo.find_by_name(&f.name);
        let _ = f.has_hash();
    }
    !repo.files.is_empty()
}

#[test]
fn w32_mo() {
    let (a, b) = (mo_saat(false), mo_saat(true));
    assert!(mo(&a) && mo(&b), "Saat ist gültig");
    mutator::fuzz("mo", mo, &[&a, &b], &["\0", "\u{1}\0\0\0"], 3000, 10);
}

#[test]
fn w32_dateiverzeichnis() {
    const SAAT: &[u8] = b"# k\nname = a.cup\nuri = http://x/a\ndescription = d\narea = de\ntype = waypoint\n\
update = 2020-01-02\nsha256 = 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n\nname = b\nuri = u\ntype = map\n";
    let woerter = &["name = ", "uri = ", "update = ", "sha256 = ", "type = ", "area = ", "=", "\n", "-", "+", "\0"];
    mutator::fuzz("verzeichnis", verzeichnis, &[SAAT], woerter, 3000, 20);
}
