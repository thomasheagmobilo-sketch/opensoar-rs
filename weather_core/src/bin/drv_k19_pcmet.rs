// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k19_pcmet.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use basis_core::{BrokenDate, BrokenDateTime, BrokenTime};
use weather_core::pcmet::{collect_overlays, download_latest_image, download_overlay, PcmetNet, PcmetSettings};

/// mtime setzen wie das C++-Original (utimes mit tv_usec = 0). Unter Linux/Android direkt über utimensat:
/// `File::set_modified` der Rust-Standardbibliothek liefert auf Android bei statischem Bau (crt-static, CI
/// "Vergleich Android") still Unsupported (futimens wird dort per dlsym gesucht und fehlt), die Datei behielte
/// dann die Erzeugungszeit und der Testaufbau wäre falsch (529 Scheinabweichungen im Befehl ovc).
#[cfg(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64"))]
fn set_mtime(_f: &std::fs::File, p: &std::path::Path, secs: i64) {
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    unsafe extern "C" {
        fn utimensat(dirfd: i32, path: *const std::ffi::c_char, times: *const Timespec, flags: i32) -> i32;
    }
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else { return };
    let ts = [Timespec { tv_sec: secs, tv_nsec: 0 }, Timespec { tv_sec: secs, tv_nsec: 0 }];
    // AT_FDCWD = -100 (Linux/Android)
    let rc = unsafe { utimensat(-100, c.as_ptr(), ts.as_ptr(), 0) };
    assert!(rc == 0, "utimensat fehlgeschlagen: {}", io::Error::last_os_error());
}

#[cfg(not(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64")))]
fn set_mtime(f: &std::fs::File, _p: &std::path::Path, secs: i64) {
    let t = if secs >= 0 { UNIX_EPOCH + std::time::Duration::from_secs(secs as u64) } else { UNIX_EPOCH - std::time::Duration::from_secs((-secs) as u64) };
    let _ = f.set_modified(t);
}

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}
fn hx(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    let mut s = String::with_capacity(b.len() * 2);
    for c in b {
        s.push_str(&format!("{:02x}", c));
    }
    s
}
fn hv(b: &[u8]) -> String {
    if b.len() <= 300 {
        return hx(b);
    }
    let mut hh: u64 = 1469598103934665603;
    for &c in b {
        hh ^= c as u64;
        hh = hh.wrapping_mul(1099511628211);
    }
    format!("L{}:{:016x}", b.len(), hh)
}
fn cstr(b: &[u8]) -> &[u8] {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    &b[..n]
}
fn dt(d: &BrokenDateTime) -> String {
    format!("{} {} {} {} {} {}", d.date.year, d.date.month, d.date.day, d.time.hour, d.time.minute, d.time.second)
}
/// Cache-Ordner im Pfad durch "@" ersetzen (erster Treffer)
fn rel(s: &[u8], cache: &[u8]) -> Vec<u8> {
    if cache.is_empty() {
        return s.to_vec();
    }
    match s.windows(cache.len()).position(|w| w == cache) {
        Some(p) => {
            let mut v = s[..p].to_vec();
            v.push(b'@');
            v.extend_from_slice(&s[p + cache.len()..]);
            v
        }
        None => s.to_vec(),
    }
}

struct Net {
    cache: Vec<u8>,
    body: Vec<u8>,
    net_fail: bool,
    dl_fail: bool,
    rec: Vec<Vec<u8>>,
}

impl PcmetNet for Net {
    fn get(&mut self, url: &[u8], username: &[u8], password: &[u8]) -> Result<Vec<u8>, &'static str> {
        self.rec.push([b"GET ".as_slice(), url, b"|", username, b"|", password].concat());
        if self.net_fail {
            return Err("net");
        }
        Ok(self.body.clone())
    }
    fn download_to_file(&mut self, url: &[u8], path: &[u8], username: &[u8], password: &[u8]) -> Result<(), &'static str> {
        self.rec.push([b"DL ".as_slice(), url, b"|", path, b"|", username, b"|", password].concat());
        if self.dl_fail {
            return Err("dl");
        }
        Ok(())
    }
    fn make_cache_directory(&mut self) -> Vec<u8> {
        self.cache.clone()
    }
}

struct Made {
    name: Vec<u8>,
    dir: bool,
}

struct Cache {
    path: std::path::PathBuf,
    bytes: Vec<u8>,
    made: Vec<Made>,
}

impl Cache {
    fn new() -> Self {
        let t = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".to_string());
        let path = std::path::PathBuf::from(format!("{}/k19c", t));
        let _ = std::fs::create_dir(&path);
        Cache { bytes: path.to_string_lossy().as_bytes().to_vec(), path, made: Vec::new() }
    }
    fn file(&self, name: &[u8]) -> std::path::PathBuf {
        use std::os::unix::ffi::OsStrExt;
        self.path.join(std::ffi::OsStr::from_bytes(name))
    }
    fn make(&mut self, name: &[u8], dir: bool, off: i64) {
        let safe = !name.is_empty() && !name.contains(&b'/') && name != b"." && name != b".." && !name.contains(&0);
        if !safe {
            return;
        }
        let p = self.file(name);
        if dir {
            let _ = std::fs::create_dir(&p);
        } else if let Ok(f) = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(&p) {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
            set_mtime(&f, &p, now + off);
        }
        self.made.push(Made { name: name.to_vec(), dir });
    }
    fn clean(&mut self) {
        for m in std::mem::take(&mut self.made) {
            let p = self.file(&m.name);
            if m.dir {
                let _ = std::fs::remove_dir(&p);
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
        let _ = std::fs::remove_dir(&self.path);
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        if f.is_empty() || f[0].is_empty() {
            continue;
        }
        let c = f[0];
        let mut o = format!("{} ", c);
        let mut cache = Cache::new();
        let mut net = Net { cache: cache.bytes.clone(), body: Vec::new(), net_fail: false, dl_fail: false, rec: Vec::new() };
        let dump = |net: &Net, cache: &Cache| -> String {
            let mut s = " | ".to_string();
            for r in &net.rec {
                s += &hv(&rel(r, &cache.bytes));
                s += ";";
            }
            s
        };
        if c == "img" {
            let typ = txt(f[1]);
            let area = txt(f[2]);
            let mut st = PcmetSettings::default();
            st.www_credentials.username.assign(&txt(f[3]));
            st.www_credentials.password.assign(&txt(f[4]));
            net.body = txt(f[5]);
            net.net_fail = f[6] == "1";
            net.dl_fail = f[7] == "1";
            if f[8] != "-" {
                for s in f[8].split(',') {
                    let d = s.ends_with("+d");
                    cache.make(&txt(if d { &s[..s.len() - 2] } else { s }), d, -100);
                }
            }
            match download_latest_image(&mut net, cstr(&typ), cstr(&area), &st) {
                Ok(p) => o += &format!("OK {}", hv(&rel(&p, &cache.bytes))),
                Err(e) => o += &format!("E {}", hx(e.as_bytes())),
            }
            o += &dump(&net, &cache);
        } else if c == "ovl" {
            let info = weather_core::pcmet::OverlayInfo {
                type_: 0,
                area: f[3].parse().unwrap_or(0),
                level: f[1].parse().unwrap_or(0),
                step: f[2].parse().unwrap_or(0),
                label: Vec::new(),
                path: None,
            };
            let now = BrokenDateTime {
                date: BrokenDate { year: f[4].parse().unwrap_or(0), month: f[5].parse().unwrap_or(0), day: f[6].parse().unwrap_or(0), day_of_week: -1 },
                time: BrokenTime { hour: f[7].parse().unwrap_or(0), minute: 0, second: 0 },
            };
            let mut st = PcmetSettings::default();
            st.ftp_credentials.username.assign(&txt(f[8]));
            st.ftp_credentials.password.assign(&txt(f[9]));
            net.dl_fail = f[10] == "1";
            match download_overlay(&mut net, &info, now, &st) {
                Ok(ov) => o += &format!("OK {} {} {}", dt(&ov.run_time), dt(&ov.valid_time), hv(&rel(&ov.path, &cache.bytes))),
                Err(e) => o += &format!("E {}", hx(e.as_bytes())),
            }
            o += &dump(&net, &cache);
        } else if c == "ovc" {
            if f[1] != "-" {
                for s in f[1].split(',') {
                    let q: Vec<&str> = s.split(':').collect();
                    cache.make(&txt(q[0]), q[1] == "d", q[2].parse().unwrap_or(0));
                }
            }
            let now = weather_core::pcmet::system_now();
            for i in collect_overlays(&cache.bytes, now) {
                let p = match &i.path {
                    None => "N".to_string(),
                    Some(p) => hv(&rel(p, &cache.bytes)),
                };
                o += &format!("{}:{}:{}:{}:{} ", i.area, i.level, i.step, hx(&i.label), p);
            }
        }
        cache.clean();
        o.push('\n');
        out.write_all(o.as_bytes()).unwrap();
    }
}
