// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/PCMet/Images.cpp und Weather/PCMet/Overlays.cpp: URL-Bau, Auswertung der HTML-Seite mit dem
//! Bildverweis, Overlay-Liste (Beschriftung, neueste Datei im Cache) und der Bau von Lauf- und Gültigkeitszeit.
//! Der Netzabruf bleibt draußen (Merkmal `PcmetNet`); der Cache-Ordner wird gelesen wie im Original
//! (`File::Exists`, `File::GetLastModification`, `Directory::VisitSpecificFiles` aus system/FileUtil.cpp, POSIX-Zweig).
//! Texte sind Bytes; C-Strings enden am ersten NUL-Byte.

use crate::static_string::StaticString;
use basis_core::{BrokenDateTime, BrokenTime};
use std::os::unix::fs::MetadataExt;
use std::time::{SystemTime, UNIX_EPOCH};

/// `char url[256]`: snprintf kürzt auf 255 Bytes
const URL_MAX: usize = 255;

const PCMET_URI: &[u8] = b"https://www.flugwetter.de";
const PCMET_FTP: &[u8] = b"ftp://ftp.pcmet.de";

/// struct PCMet::ImageArea
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageArea {
    pub name: &'static str,
    pub display_name: &'static str,
}

/// struct PCMet::ImageType
#[derive(Clone, Copy, Debug)]
pub struct ImageType {
    pub uri: &'static str,
    pub display_name: &'static str,
    pub areas: &'static [ImageArea],
}

const fn a(name: &'static str, display_name: &'static str) -> ImageArea {
    ImageArea { name, display_name }
}

pub static RAD_LOKAL_AREAS: [ImageArea; 33] = [
    a("pro", "Prötzel"),
    a("drs", "Dresden"),
    a("eis", "Eisberg"),
    a("emd", "Emden"),
    a("ess", "Essen"),
    a("fbg", "Feldberg"),
    a("fld", "Flechtdorf"),
    a("boo", "Boostedt"),
    a("hnr", "Hannover"),
    a("mem", "Memmingen"),
    a("isn", "Isen"),
    a("neu", "Neuhaus"),
    a("nhb", "Neuheilenbach"),
    a("oft", "Offenthal"),
    a("ros", "Rostock"),
    a("tur", "Türkheim"),
    a("umd", "Ummendorf"),
    a("eddb", "EDDB"),
    a("eddc", "EDDC"),
    a("edde", "EDDE"),
    a("eddf", "EDDF"),
    a("eddg", "EDDG"),
    a("eddh", "EDDH"),
    a("eddk", "EDDK"),
    a("eddl", "EDDL"),
    a("eddm", "EDDM"),
    a("eddn", "EDDN"),
    a("eddp", "EDDP"),
    a("eddr", "EDDR"),
    a("edds", "EDDS"),
    a("eddt", "EDDT"),
    a("eddv", "EDDV"),
    a("eddw", "EDDW"),
];

pub static RAD_AREAS: [ImageArea; 2] = [a("de", "Deutschland"), a("eu", "Europa")];

pub static SAT_AREAS: [ImageArea; 15] = [
    a("vis_hrv_eu", "Mitteleuropa HRV"),
    a("ir_rgb_eu", "Mitteleuropa RGB"),
    a("ir_108_eu", "Mitteleuropa IR"),
    a("vis_hrv_ce", "Mitteleuropa HRV"),
    a("ir_rgb_ce", "Mitteleuropa RGB"),
    a("ir_108_ce", "Mitteleuropa IR"),
    a("vis_hrv_mdl", "Deutschland HRV"),
    a("ir_rgb_mdl", "Deutschland RGB"),
    a("ir_108_mdl", "Deutschland IR"),
    a("vis_hrv_ndl", "Deutschland Nord HRV"),
    a("ir_rgb_ndl", "Deutschland Nord RGB"),
    a("ir_108_ndl", "Deutschland Nord IR"),
    a("vis_hrv_sdl", "Deutschland Süd HRV"),
    a("ir_rgb_sdl", "Deutschland Süd RGB"),
    a("ir_108_sdl", "Deutschland Süd IR"),
];

/// PCMet::image_types[] (ohne den Abschluss mit nullptr)
pub static IMAGE_TYPES: [ImageType; 3] = [
    ImageType { uri: "rad_lokal/einzelstandorte.htm", display_name: "Lokale RADAR-Bilder", areas: &RAD_LOKAL_AREAS },
    ImageType { uri: "rad/index.htm", display_name: "RADAR", areas: &RAD_AREAS },
    ImageType { uri: "sat/index.htm", display_name: "Satellitenbilder", areas: &SAT_AREAS },
];

/// struct PCMetSettings::Credentials
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credentials {
    pub username: StaticString<64>,
    pub password: StaticString<64>,
}

impl Default for Credentials {
    fn default() -> Self {
        Self { username: StaticString::new(), password: StaticString::new() }
    }
}

/// struct PCMetSettings
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PcmetSettings {
    pub www_credentials: Credentials,
    pub ftp_credentials: Credentials,
}

/// Netzzugriff (Curl/CoRequest/CoDownloadToFile) und Cache-Ordner (MakeCacheDirectory("pc_met"))
pub trait PcmetNet {
    /// CoGet: Antworttext der URL (Fehler = Ausnahme)
    fn get(&mut self, url: &[u8], username: &[u8], password: &[u8]) -> Result<Vec<u8>, &'static str>;
    /// Net::CoDownloadToFile
    fn download_to_file(
        &mut self,
        url: &[u8],
        path: &[u8],
        username: &[u8],
        password: &[u8],
    ) -> Result<(), &'static str>;
    /// MakeCacheDirectory("pc_met")
    fn make_cache_directory(&mut self) -> Vec<u8>;
}

fn cstr(b: &[u8]) -> &[u8] {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    &b[..n]
}

/// AllocatedPath::Build(a, b)
pub fn build_path(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut v = a.to_vec();
    v.push(b'/');
    v.extend_from_slice(b);
    v
}

/// URL der HTML-Seite: PCMET_URI "/fw/bilder/%s?type=%s"
pub fn image_page_url(type_: &[u8], area: &[u8]) -> Vec<u8> {
    let mut v = PCMET_URI.to_vec();
    v.extend_from_slice(b"/fw/bilder/");
    v.extend_from_slice(cstr(type_));
    v.extend_from_slice(b"?type=");
    v.extend_from_slice(cstr(area));
    v.truncate(URL_MAX);
    v
}

/// PCMet::DownloadLatestImage: Pfad der Bilddatei (lädt sie, wenn sie im Cache fehlt)
pub fn download_latest_image<N: PcmetNet>(
    net: &mut N,
    type_: &[u8],
    area: &[u8],
    settings: &PcmetSettings,
) -> Result<Vec<u8>, &'static str> {
    let url = image_page_url(type_, area);
    let www = &settings.www_credentials;
    let response = net.get(&url, www.username.c_str(), www.password.c_str())?;
    // response.body.c_str(): am ersten NUL ist Schluss
    let body = cstr(&response);

    const IMG_NEEDLE: &[u8] = b"<img name=\"bild\" src=\"/";
    let Some(img) = body.windows(IMG_NEEDLE.len()).position(|w| w == IMG_NEEDLE) else {
        return Err("No IMG tag found in pc_met HTML");
    };
    // img + sizeof(img_needle) - 2: zeigt auf den Schrägstrich
    let src_start = img + IMG_NEEDLE.len() - 1;
    let Some(end_rel) = body[src_start + 1..].iter().position(|&c| c == b'"') else {
        return Err("Malformed IMG tag in pc_met HTML");
    };
    let end = src_start + 1 + end_rel;
    let src = &body[src_start..end];
    // SplitLast(src, '/').second
    // src beginnt mit dem Schrägstrich der Nadel, `rposition` findet also immer einen
    let name = &src[src.iter().rposition(|&c| c == b'/').unwrap_or(src.len() - 1) + 1..];
    if name.is_empty() {
        return Err("Malformed IMG tag in pc_met HTML");
    }
    let cache_path = net.make_cache_directory();
    let path = build_path(&cache_path, name);
    if !file_exists(&path) {
        let mut url2 = PCMET_URI.to_vec();
        url2.extend_from_slice(src);
        url2.truncate(URL_MAX);
        net.download_to_file(&url2, &path, www.username.c_str(), www.password.c_str())?;
    }
    Ok(path)
}

// ---- system/FileUtil.cpp (POSIX) ----

/// File::Exists: stat() und `st_mode & S_IFREG` (Bit 0100000, wie im Original)
pub fn file_exists(path: &[u8]) -> bool {
    match std::fs::metadata(path_of(path)) {
        Ok(m) => m.mode() & 0o100000 != 0,
        Err(_) => false,
    }
}

fn path_of(p: &[u8]) -> &std::path::Path {
    use std::os::unix::ffi::OsStrExt;
    std::path::Path::new(std::ffi::OsStr::from_bytes(cstr(p)))
}

/// fnmatch(pattern, name, FNM_CASEFOLD): '*' und '?' sowie Zeichen (ASCII ohne Groß-/Kleinschreibung);
/// die Muster dieses Moduls enthalten nur Buchstaben, Ziffern, '_', '.' und '*'.
pub fn fnmatch_casefold(pattern: &[u8], name: &[u8]) -> bool {
    match pattern.first() {
        None => name.is_empty(),
        Some(b'*') => (0..=name.len()).any(|i| fnmatch_casefold(&pattern[1..], &name[i..])),
        Some(b'?') => !name.is_empty() && fnmatch_casefold(&pattern[1..], &name[1..]),
        Some(&c) => {
            !name.is_empty()
                && c.eq_ignore_ascii_case(&name[0])
                && fnmatch_casefold(&pattern[1..], &name[1..])
        }
    }
}

/// Directory::VisitSpecificFiles(path, filter, visitor, recursive=false): Dateiname und Volltext-Pfad aller
/// regulären Dateien, die zum Muster passen; Namen mit '.' am Anfang entfallen. Reihenfolge wie readdir().
pub fn visit_specific_files(dir: &[u8], filter: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    use std::os::unix::ffi::OsStrExt;
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(path_of(dir)) else {
        return out;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().as_bytes().to_vec();
        if name.first() == Some(&b'.') {
            continue;
        }
        let full = build_path(cstr(dir), &name);
        let Ok(st) = std::fs::metadata(path_of(&full)) else {
            continue;
        };
        if st.is_file() && fnmatch_casefold(filter, &name) {
            out.push((full, name));
        }
    }
    out
}

/// File::GetLastModification: Sekunden seit 1970 (st_mtime); `None` für Nicht-reguläre Dateien (Original: {} = 1970)
pub fn get_last_modification(path: &[u8]) -> Option<i64> {
    let st = std::fs::metadata(path_of(path)).ok()?;
    if !st.is_file() {
        return None;
    }
    Some(st.mtime())
}

// ---- PCMet/Overlays.cpp ----

const TYPE_NAMES: [&str; 1] = ["nb_cosde_ome"];
const TYPE_LABELS: [&str; 1] = ["Vertikal"];
const AREA_NAMES: [&str; 2] = ["nord", "sued"];
const AREA_LABELS: [&str; 2] = ["Nord", "Süd"];

/// struct OverlayInfo (Type hat nur VERTICAL = 0, Area GERMANY_NORTH = 0 und GERMANY_SOUTH = 1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayInfo {
    pub type_: u32,
    pub area: u32,
    pub level: u32,
    pub step: u32,
    pub label: Vec<u8>,
    pub path: Option<Vec<u8>>,
}

/// struct Overlay
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub run_time: BrokenDateTime,
    pub valid_time: BrokenDateTime,
    pub path: Vec<u8>,
}

/// MakeOverlayLabel: "%s %s %um +%uh" in StaticString<64>
pub fn make_overlay_label(info: &mut OverlayInfo) {
    let mut label = StaticString::<64>::new();
    let text = format!(
        "{} {} {}m +{}h",
        TYPE_LABELS[info.type_ as usize], AREA_LABELS[info.area as usize], info.level, info.step
    );
    label.format(text.as_bytes());
    info.label = label.c_str().to_vec();
}

/// Suchmuster der Overlay-Dateien: "%s_%s_lv_%06u_p_%03u_*.tiff" in StaticString<256>
pub fn overlay_pattern(info: &OverlayInfo) -> Vec<u8> {
    let mut pattern = StaticString::<256>::new();
    let text = format!(
        "{}_{}_lv_{:06}_p_{:03}_*.tiff",
        TYPE_NAMES[info.type_ as usize], AREA_NAMES[info.area as usize], info.level, info.step
    );
    pattern.format(text.as_bytes());
    pattern.c_str().to_vec()
}

/// FindLatestOverlay: `now` ist die Uhr (system_clock::now()) als (Sekunden, Nanosekunden)
pub fn find_latest_overlay(info: &mut OverlayInfo, cache_path: &[u8], now: (i64, u32)) {
    let now_ns = now.0 as i128 * 1_000_000_000 + now.1 as i128;
    let mut latest: Option<i128> = None; // time_point::min()
    let pattern = overlay_pattern(info);
    for (full, _name) in visit_specific_files(cache_path, &pattern) {
        // File::GetLastModification: für nicht reguläre Dateien {} = 1970
        let last = get_last_modification(&full).unwrap_or(0) as i128 * 1_000_000_000;
        if latest.is_none_or(|l| last > l) && last <= now_ns {
            latest = Some(last);
            info.path = Some(full);
        }
    }
}

/// Uhr des Systems als (Sekunden, Nanosekunden)
pub fn system_now() -> (i64, u32) {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() as i64, d.subsec_nanos())
}

/// PCMet::CollectOverlays
pub fn collect_overlays(cache_path: &[u8], now: (i64, u32)) -> Vec<OverlayInfo> {
    let mut list = Vec::new();
    for area in 0..AREA_NAMES.len() as u32 {
        for step in 2..=6u32 {
            let mut info = OverlayInfo { type_: 0, area, level: 3000, step, label: Vec::new(), path: None };
            make_overlay_label(&mut info);
            find_latest_overlay(&mut info, cache_path, now);
            list.push(info);
        }
    }
    list
}

/// PCMet::DownloadOverlay
pub fn download_overlay<N: PcmetNet>(
    net: &mut N,
    info: &OverlayInfo,
    now_utc: BrokenDateTime,
    settings: &PcmetSettings,
) -> Result<Overlay, &'static str> {
    let run_hour = (now_utc.time.hour as u32 / 3) * 3;
    let run = (now_utc.time.hour as u32 / 3) * 300;

    let mut url = StaticString::<256>::new();
    let mut text = PCMET_FTP.to_vec();
    text.extend_from_slice(
        format!(
            "/{}_{}_lv_{:06}_p_{:03}_{:04}.tiff",
            TYPE_NAMES[info.type_ as usize], AREA_NAMES[info.area as usize], info.level, info.step, run
        )
        .as_bytes(),
    );
    url.format(&text);

    let cache_path = net.make_cache_directory();
    // url.c_str() + sizeof(PCMET_FTP): hinter dem Schrägstrich
    let path = build_path(&cache_path, &url.c_str()[PCMET_FTP.len() + 1..]);

    let ftp = &settings.ftp_credentials;
    net.download_to_file(url.c_str(), &path, ftp.username.c_str(), ftp.password.c_str())?;

    let mut run_time = BrokenDateTime::from_date_time(now_utc.date, BrokenTime::new(run_hour, 0, 0));
    if run_hour < now_utc.time.hour as u32 {
        run_time.date.decrement_day();
    }

    let mut valid_time = run_time;
    valid_time.time.hour = (valid_time.time.hour as u32).wrapping_add(info.step) as u8;
    if valid_time.time.hour >= 24 {
        valid_time.time.hour -= 24;
        valid_time.date.increment_day();
    }

    Ok(Overlay { run_time, valid_time, path })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("k19_pcmet_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn fnmatch_fragezeichen_und_stern() {
        assert!(fnmatch_casefold(b"a?c", b"aXc"));
        assert!(!fnmatch_casefold(b"a?c", b"ac"));
        assert!(!fnmatch_casefold(b"?", b""));
        assert!(fnmatch_casefold(b"A*.TIFF", b"abc.tiff"));
        assert!(!fnmatch_casefold(b"a*", b"b"));
    }

    #[test]
    fn tabellen_konstruktor_zur_laufzeit() {
        let x = a("n", "d");
        assert_eq!((x.name, x.display_name), ("n", "d"));
    }

    #[test]
    fn besuch_ohne_ordner_ist_leer() {
        assert!(visit_specific_files(b"/gibt/es/nicht/k19", b"*").is_empty());
    }

    #[test]
    fn besuch_ueberspringt_kaputte_verweise_und_ordner() {
        let d = tmp("besuch");
        std::fs::write(d.join("a.tiff"), b"x").unwrap();
        std::fs::create_dir(d.join("b.tiff")).unwrap();
        std::fs::write(d.join(".c.tiff"), b"x").unwrap();
        std::os::unix::fs::symlink(d.join("gibt_es_nicht"), d.join("d.tiff")).unwrap();
        let r = visit_specific_files(d.as_os_str().as_bytes(), b"*.tiff");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].1, b"a.tiff");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn aenderungszeit_nur_fuer_dateien() {
        let d = tmp("mtime");
        std::fs::write(d.join("f"), b"x").unwrap();
        assert!(get_last_modification(d.join("f").as_os_str().as_bytes()).is_some());
        assert_eq!(get_last_modification(d.as_os_str().as_bytes()), None);
        assert_eq!(get_last_modification(d.join("fehlt").as_os_str().as_bytes()), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
