// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Repository/FileType.hpp, AvailableFile.hpp, FileRepository.cpp und Parser.cpp.
//! Texte sind Bytes; C-Strings enden am ersten NUL-Byte. `HAVE_RASP` ist in keiner Zielplattform gesetzt
//! (Weather/Features.hpp: auskommentiert), daher gibt es weder `FileType::RASP` noch den Typ „rasp“.

use basis_core::time::BrokenDate;

/// Zeilenleser (`NLineReader`): nächste Zeile ohne Zeilenende oder `None` am Ende.
pub trait NLineReader {
    fn read_line(&mut self) -> Option<Vec<u8>>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FileType {
    Unknown,
    Airspace,
    Waypoint,
    WaypointDetails,
    Map,
    Flarmnet,
    Igc,
    Xci,
    Task,
    Image,
    Frequencies,
}

#[derive(Clone, Debug)]
pub struct AvailableFile {
    pub name: Vec<u8>,
    pub description: Vec<u8>,
    pub uri: Vec<u8>,
    /// `StaticString<8>`: höchstens 7 Bytes.
    pub area: Vec<u8>,
    pub file_type: FileType,
    pub update_date: BrokenDate,
    pub sha256_hash: [u8; 32],
}

impl Default for AvailableFile {
    fn default() -> Self {
        let mut f = AvailableFile {
            name: Vec::new(),
            description: Vec::new(),
            uri: Vec::new(),
            area: Vec::new(),
            file_type: FileType::Unknown,
            update_date: BrokenDate::invalid(),
            sha256_hash: [0; 32],
        };
        f.clear();
        f
    }
}

impl AvailableFile {
    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
    }

    pub fn is_valid(&self) -> bool {
        !self.name.is_empty() && !self.uri.is_empty()
    }

    pub fn has_hash(&self) -> bool {
        self.sha256_hash.iter().any(|&b| b != 0)
    }

    /// Wie das Original: `description` bleibt unverändert.
    pub fn clear(&mut self) {
        self.name.clear();
        self.uri.clear();
        self.area.clear();
        self.file_type = FileType::Unknown;
        self.update_date = BrokenDate::invalid();
        self.sha256_hash = [0; 32];
    }
}

#[derive(Clone, Debug, Default)]
pub struct FileRepository {
    pub files: Vec<AvailableFile>,
}

impl FileRepository {
    pub fn clear(&mut self) {
        self.files.clear();
    }

    /// `name` ist ein C-String.
    pub fn find_by_name(&self, name: &[u8]) -> Option<&AvailableFile> {
        let name = cstr(name);
        self.files.iter().find(|f| f.name == name)
    }
}

fn cstr(s: &[u8]) -> &[u8] {
    &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]
}

/// `StripLeft(const char *)`: `IsWhitespaceNotNull` (1..=0x20; NUL endet den C-String).
fn strip_left(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|&&c| c > 0 && c <= 0x20).count();
    &s[n..]
}

/// `StripRight`: `IsWhitespaceOrNull` (<= 0x20).
fn strip_right(s: &[u8]) -> &[u8] {
    let mut e = s.len();
    while e > 0 && s[e - 1] <= 0x20 {
        e -= 1;
    }
    &s[..e]
}

/// `ParseLine`: (Name, Wert) oder `None` bei fehlerhafter Zeile.
fn parse_line(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let sep = line.iter().position(|&c| c == b'=')?;
    let name = strip_right(&line[..sep]);
    if name.is_empty() {
        return None; // empty name
    }
    let value = strip_right(strip_left(&line[sep + 1..]));
    Some((name, value))
}

fn commit(repository: &mut FileRepository, file: &mut AvailableFile) -> bool {
    if file.is_empty() {
        return true;
    }
    if !file.is_valid() {
        return false;
    }
    let mut moved = file.clone();
    moved.description = std::mem::take(&mut file.description); // verschobener String ist leer
    repository.files.push(moved);
    file.clear();
    true
}

/// `ParseHexString<32>`: `None` bei falscher Länge oder ungültiger Hexziffer (Ausnahme im Original).
fn parse_hex_string32(hex: &[u8]) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let digit = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'A'..=b'F' => Some(c - b'A' + 10),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    };
    let mut raw = [0u8; 32];
    for (i, r) in raw.iter_mut().enumerate() {
        let hi = digit(hex[2 * i])?;
        let lo = digit(hex[2 * i + 1])?;
        *r = (hi << 4) | lo;
    }
    Some(raw)
}

/// `%0Nu` von sscanf: Leerraum überspringen, optionales Vorzeichen (zählt zur Breite), Ziffern bis zur Breite.
fn scan_unsigned(s: &[u8], pos: &mut usize, width: usize) -> Option<u32> {
    while *pos < s.len() && matches!(s[*pos], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        *pos += 1;
    }
    let mut left = width;
    let mut neg = false;
    if *pos < s.len() && (s[*pos] == b'+' || s[*pos] == b'-') {
        neg = s[*pos] == b'-';
        *pos += 1;
        left -= 1;
    }
    let mut v: u64 = 0;
    let mut digits = 0;
    while left > 0 && *pos < s.len() && s[*pos].is_ascii_digit() {
        v = v * 10 + (s[*pos] - b'0') as u64;
        *pos += 1;
        left -= 1;
        digits += 1;
    }
    if digits == 0 {
        return None;
    }
    Some(if neg { (v as u32).wrapping_neg() } else { v as u32 })
}

/// `sscanf(value, "%04u-%02u-%02u", ...) == 3`
fn scan_date(s: &[u8]) -> Option<(u32, u32, u32)> {
    let mut pos = 0;
    let y = scan_unsigned(s, &mut pos, 4)?;
    if s.get(pos) != Some(&b'-') {
        return None;
    }
    pos += 1;
    let m = scan_unsigned(s, &mut pos, 2)?;
    if s.get(pos) != Some(&b'-') {
        return None;
    }
    pos += 1;
    let d = scan_unsigned(s, &mut pos, 2)?;
    Some((y, m, d))
}

/// `ParseFileRepository`: hängt die gelesenen Dateien an `repository` an; `false` bei fehlerhafter Zeile
/// oder ungültigem Eintrag (bereits übernommene Einträge bleiben).
pub fn parse_file_repository(repository: &mut FileRepository, reader: &mut dyn NLineReader) -> bool {
    let mut file = AvailableFile::default();
    file.clear();

    while let Some(raw) = reader.read_line() {
        let line = strip_left(cstr(&raw));
        if line.is_empty() || line[0] == b'#' {
            continue;
        }

        let Some((name, value)) = parse_line(line) else {
            return false;
        };

        if name == b"name" {
            if !commit(repository, &mut file) {
                return false;
            }
            file.name = value.to_vec();
        } else if file.is_empty() {
            // ignore
        } else if name == b"uri" {
            file.uri = value.to_vec();
        } else if name == b"description" {
            file.description = value.to_vec();
        } else if name == b"area" {
            file.area = value[..value.len().min(7)].to_vec();
        } else if name == b"type" {
            match value {
                b"airspace" => file.file_type = FileType::Airspace,
                b"waypoint-details" => file.file_type = FileType::WaypointDetails,
                b"waypoint" => file.file_type = FileType::Waypoint,
                b"map" => file.file_type = FileType::Map,
                b"flarmnet" => file.file_type = FileType::Flarmnet,
                b"xci" => file.file_type = FileType::Xci,
                b"task" => file.file_type = FileType::Task,
                _ => {}
            }
        } else if name == b"update" {
            if let Some((y, m, d)) = scan_date(value) {
                file.update_date = BrokenDate::new(y, m, d);
            }
        } else if name == b"sha256" {
            // Fehler: der Hash bleibt, wie er war (die Ausnahme tritt vor dem Zuweisen auf)
            if let Some(h) = parse_hex_string32(value) {
                file.sha256_hash = h;
            }
        }
    }

    commit(repository, &mut file)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct R(Vec<Vec<u8>>, usize);
    impl NLineReader for R {
        fn read_line(&mut self) -> Option<Vec<u8>> {
            let l = self.0.get(self.1)?.clone();
            self.1 += 1;
            Some(l)
        }
    }

    fn parse(text: &str) -> (bool, FileRepository) {
        let mut repo = FileRepository::default();
        let mut r = R(text.split('\n').map(|l| l.as_bytes().to_vec()).collect(), 0);
        let ok = parse_file_repository(&mut repo, &mut r);
        (ok, repo)
    }

    #[test]
    fn eintrag_mit_allen_feldern() {
        let h = "0123456789abcdefABCDEF0123456789abcdef0123456789abcdef0123456789";
        let (ok, r) = parse(&format!(
            "# k\n  name =  a.txt \nuri= http://x/a \t\ndescription = d = e\narea = abcdefghij\ntype = waypoint-details\nupdate = 2020-01-02\nsha256 = {h}\n"
        ));
        assert!(ok);
        let f = &r.files[0];
        assert_eq!(f.name, b"a.txt");
        assert_eq!(f.uri, b"http://x/a");
        assert_eq!(f.description, b"d = e");
        assert_eq!(f.area, b"abcdefg");
        assert_eq!(f.file_type, FileType::WaypointDetails);
        assert_eq!((f.update_date.year, f.update_date.month, f.update_date.day), (2020, 1, 2));
        assert!(f.has_hash());
        assert_eq!(f.sha256_hash[0], 0x01);
        assert_eq!(f.sha256_hash[31], 0x89);
    }

    #[test]
    fn fehlerzeilen() {
        assert!(!parse("name = a\nuri = b\nohne gleich").0);
        assert!(!parse("name = a\nuri = b\n = x").0);
        assert!(!parse("name = a\nname = b\nuri = u").0, "Eintrag ohne uri ist ungültig");
        assert!(parse("").0);
        assert!(parse("# nur Kommentar\n\n   \n").0);
        assert!(!parse("name = a\n").0, "letzter Eintrag ohne uri");
    }

    #[test]
    fn schluessel_vor_name_werden_ignoriert_und_nicht_gemerkt() {
        let (ok, r) = parse("uri = x\nname = a\nuri = b\n");
        assert!(ok);
        assert_eq!(r.files.len(), 1);
        assert_eq!(r.files[0].uri, b"b");
    }

    #[test]
    fn werte_werden_nach_commit_geleert() {
        let (ok, r) = parse("name = a\nuri = u\ntype = map\nupdate = 2020-01-02\narea = xy\nname = b\nuri = v\n");
        assert!(ok);
        let b = &r.files[1];
        assert_eq!(b.file_type, FileType::Unknown);
        assert!(b.area.is_empty());
        assert_eq!(b.update_date, BrokenDate::invalid());
        assert!(!b.has_hash());
    }

    #[test]
    fn typen_und_unbekannte() {
        for (t, e) in [
            ("airspace", FileType::Airspace),
            ("waypoint", FileType::Waypoint),
            ("map", FileType::Map),
            ("flarmnet", FileType::Flarmnet),
            ("xci", FileType::Xci),
            ("task", FileType::Task),
            ("igc", FileType::Unknown),
            ("rasp", FileType::Unknown),
            ("Map", FileType::Unknown),
        ] {
            let (ok, r) = parse(&format!("name = a\nuri = u\ntype = {t}\n"));
            assert!(ok);
            assert_eq!(r.files[0].file_type, e, "{t}");
        }
    }

    #[test]
    fn datum_wie_sscanf() {
        assert_eq!(scan_date(b"2020-01-02"), Some((2020, 1, 2)));
        assert_eq!(scan_date(b"2020-1-2"), Some((2020, 1, 2)));
        assert_eq!(scan_date(b"  2020-01-02"), Some((2020, 1, 2)));
        assert_eq!(scan_date(b"2020-01"), None);
        assert_eq!(scan_date(b"2020/01/02"), None);
        assert_eq!(scan_date(b"12345-01-02"), None, "Breite 4: danach muss '-' folgen");
        assert_eq!(scan_date(b"2020-001-02"), None, "Breite 2 für den Monat");
        assert_eq!(scan_date(b"2020-01-002"), Some((2020, 1, 0)));
        assert_eq!(scan_date(b"+202-01-02"), Some((202, 1, 2)), "Vorzeichen zählt zur Breite");
        assert_eq!(scan_date(b"-1-01-02"), Some((1u32.wrapping_neg(), 1, 2)));
        assert_eq!(scan_date(b"2020-01- 2"), Some((2020, 1, 2)));
    }

    #[test]
    fn hash_nur_bei_genau_64_gueltigen_ziffern() {
        let g = "ab".repeat(32);
        assert_eq!(parse_hex_string32(g.as_bytes()), Some([0xab; 32]));
        assert_eq!(parse_hex_string32("AB".repeat(32).as_bytes()), Some([0xab; 32]));
        assert_eq!(parse_hex_string32("ab".repeat(33).as_bytes()), None);
        assert_eq!(parse_hex_string32(&g.as_bytes()[..63]), None);
        let mut bad = g.clone().into_bytes();
        bad[10] = b'g';
        assert_eq!(parse_hex_string32(&bad), None);
        // ungültiger zweiter Hash lässt den ersten stehen
        let (ok, r) = parse(&format!("name = a\nuri = u\nsha256 = {g}\nsha256 = zz\n"));
        assert!(ok);
        assert_eq!(r.files[0].sha256_hash, [0xab; 32]);
    }

    #[test]
    fn suche_erster_treffer_und_c_string() {
        let (ok, r) = parse("name = a\nuri = 1\ndescription = x\nname = a\nuri = 2\n");
        assert!(ok);
        assert_eq!(r.find_by_name(b"a").unwrap().uri, b"1");
        assert_eq!(r.find_by_name(b"a\0zz").unwrap().uri, b"1");
        assert!(r.find_by_name(b"b").is_none());
    }

    #[test]
    fn trennzeichen_erstes_gleich() {
        let (ok, r) = parse("name = a=b\nuri = c\n");
        assert!(ok);
        assert_eq!(r.files[0].name, b"a=b");
        let (ok, r) = parse("name=a\nuri=u=v\n");
        assert!(ok);
        assert_eq!(r.files[0].uri, b"u=v");
    }

    #[test]
    fn stripp_grenzen() {
        // Zeichen 0x20 und 0x01 werden gestrippt, 0x21 nicht
        let (ok, r) = parse("name = \x01a\x20\nuri = \x21u\x1f\n");
        assert!(ok);
        assert_eq!(r.files[0].name, b"a");
        assert_eq!(r.files[0].uri, b"\x21u");
    }
}
