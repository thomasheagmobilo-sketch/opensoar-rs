// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k22_file.cpp (gleiches Zeilenprotokoll). Hier (und nur hier) wird unsafe gebraucht:
// utimensat zum Setzen der Änderungszeit (std::fs::File::set_modified ist unter statischem Android unbrauchbar).
use std::fs::OpenOptions;
use std::io::{self, BufRead, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use dateileser::file_cache::FileCache;
use dateileser::file_io::{FileError, FileOutputStream};
use dateileser::file_mapping::FileMapping;
use dateileser::file_transaction::FileTransaction;

#[cfg(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64"))]
fn set_mtime(p: &Path, secs: i64) -> bool {
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    unsafe extern "C" {
        fn utimensat(dirfd: i32, path: *const std::ffi::c_char, times: *const Timespec, flags: i32) -> i32;
    }
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else { return false };
    let ts = [Timespec { tv_sec: secs, tv_nsec: 0 }, Timespec { tv_sec: secs, tv_nsec: 0 }];
    // AT_FDCWD = -100 (Linux/Android)
    unsafe { utimensat(-100, c.as_ptr(), ts.as_ptr(), 0) == 0 }
}

#[cfg(not(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64")))]
fn set_mtime(p: &Path, secs: i64) -> bool {
    use std::time::{Duration, UNIX_EPOCH};
    let t = if secs >= 0 { UNIX_EPOCH + Duration::from_secs(secs as u64) } else { UNIX_EPOCH - Duration::from_secs((-secs) as u64) };
    match OpenOptions::new().read(true).open(p) {
        Ok(f) => f.set_modified(t).is_ok(),
        Err(_) => false,
    }
}

/// RLIMIT_FSIZE waehrend Save und Schreiben (SIGXFSZ ignoriert: zu grosses Schreiben meldet EFBIG); Drop setzt den alten Wert zurueck.
#[repr(C)]
#[derive(Clone, Copy)]
struct Rlimit {
    cur: u64,
    max: u64,
}
unsafe extern "C" {
    fn getrlimit(resource: i32, rl: *mut Rlimit) -> i32;
    fn setrlimit(resource: i32, rl: *const Rlimit) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
}
const RLIMIT_FSIZE: i32 = 1;
const SIGXFSZ: i32 = 25;

struct FsizeGuard(Option<Rlimit>);

impl FsizeGuard {
    fn new(arg: &str) -> Self {
        if arg.len() <= 1 {
            return FsizeGuard(None);
        }
        let mut old = Rlimit { cur: 0, max: 0 };
        // SAFETY: libc-Aufrufe mit gueltigen Zeigern auf lokale Strukturen.
        unsafe {
            signal(SIGXFSZ, 1);
            getrlimit(RLIMIT_FSIZE, &mut old);
            let new = Rlimit { cur: arg[1..].parse::<u64>().unwrap_or(0), max: old.max };
            setrlimit(RLIMIT_FSIZE, &new);
        }
        FsizeGuard(Some(old))
    }
    fn off(&mut self) {
        if let Some(old) = self.0.take() {
            // SAFETY: wie oben.
            unsafe {
                setrlimit(RLIMIT_FSIZE, &old);
            }
        }
    }
}

impl Drop for FsizeGuard {
    fn drop(&mut self) {
        self.off();
    }
}

/// FileCache::Save + Nutzdaten schreiben, bei gesetztem Zusatz (z. B. "c120") unter RLIMIT_FSIZE.
fn save_und_schreiben(fc: &FileCache, name: &str, orig: &str, data: &[u8], arg: &str) -> Result<(FileOutputStream, Result<(), FileError>), FileError> {
    let mut g = FsizeGuard::new(arg);
    let r = fc.save(name.as_bytes(), orig.as_bytes()).map(|mut os| {
        let w = if data.is_empty() { Ok(()) } else { os.write(data) };
        g.off();
        (os, w)
    });
    g.off();
    r
}

fn txt(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".to_string();
    }
    b.iter().map(|c| format!("{:02x}", c)).collect()
}

struct Env {
    w: String,
}

impl Env {
    fn p(&self, n: &str) -> String {
        format!("{}/{}", self.w, n)
    }
    fn norm(&self, s: &str) -> String {
        s.replace(&self.w, "$")
    }
    fn err(&self, e: &FileError) -> String {
        format!("E:{}", self.norm(&e.what()))
    }
}

fn ok(b: bool) -> String {
    if b { "OK" } else { "E" }.to_string()
}

fn walk(env: &Env, rel: &str, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(env.p(rel)) else { return };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let r = if rel.is_empty() { n } else { format!("{}/{}", rel, n) };
        let Ok(m) = std::fs::symlink_metadata(env.p(&r)) else { continue };
        if m.is_dir() {
            out.push(format!("d:{}", r));
            walk(env, &r, out);
        } else {
            out.push(format!("f:{}:{}", r, m.len()));
        }
    }
}

fn main() {
    let base = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    let mut w = String::new();
    for i in 0..1000 {
        let c = format!("{}/k22f.rs{}_{}", base, std::process::id(), i);
        if std::fs::create_dir(&c).is_ok() {
            w = c;
            break;
        }
    }
    let env = Env { w };
    let mut fc: Option<FileCache> = None;
    let mut fo: Option<FileOutputStream> = None;
    let mut ft: Vec<Option<FileTransaction>> = (0..8).map(|_| None).collect();
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        let a = |i: usize| f.get(i).copied().unwrap_or("");
        let slot = |i: usize| (a(i).parse::<i64>().unwrap_or(0) & 7) as usize;
        let reply: String = match f[0] {
            "mk" => ok(std::fs::write(env.p(a(1)), txt(a(2))).is_ok()),
            "mkd" => ok(std::fs::DirBuilder::new().create(env.p(a(1))).is_ok()),
            "mt" => ok(set_mtime(Path::new(&env.p(a(1))), a(2).parse::<i64>().unwrap_or(0))),
            "rm" => ok(std::fs::remove_file(env.p(a(1))).is_ok()),
            "rmd" => ok(std::fs::remove_dir(env.p(a(1))).is_ok()),
            "chm" => ok(std::fs::set_permissions(env.p(a(1)), std::fs::Permissions::from_mode(u32::from_str_radix(a(2), 8).unwrap_or(0))).is_ok()),
            "sparse" => ok(OpenOptions::new().write(true).create(true).truncate(true).open(env.p(a(1))).and_then(|f| f.set_len(a(2).parse::<u64>().unwrap_or(0))).is_ok()),
            "ls" => {
                let mut v = Vec::new();
                walk(&env, "", &mut v);
                v.retain(|e| e.get(2..).is_some_and(|r| r.starts_with(a(1))));
                v.sort();
                if v.is_empty() { "-".to_string() } else { v.join(" ") }
            }
            "cat" => match std::fs::read(env.p(a(1))) {
                Ok(b) => hex(&b),
                Err(_) => "M".to_string(),
            },
            "fc_new" => {
                fc = Some(FileCache::new(env.p(a(1)).as_bytes()));
                "OK".to_string()
            }
            "fc_save" => match save_und_schreiben(fc.as_ref().unwrap(), a(1), &env.p(a(2)), &txt(a(3)), a(4)) {
                Err(e) => env.err(&e),
                Ok((os, r)) => {
                    match r {
                        Err(e) => env.err(&e),
                        Ok(()) => {
                            if a(4).starts_with('c') {
                                match FileOutputStream::commit(os) {
                                    Ok(()) => "OK".to_string(),
                                    Err(e) => env.err(&e),
                                }
                            } else if a(4).starts_with('k') {
                                fo = Some(os);
                                "OK".to_string()
                            } else {
                                drop(os);
                                "OK".to_string()
                            }
                        }
                    }
                }
            },
            "fo_write" => match fo.as_mut() {
                None => "N".to_string(),
                Some(os) => {
                    let t = txt(a(1));
                    match if t.is_empty() { Ok(()) } else { os.write(&t) } {
                        Ok(()) => "OK".to_string(),
                        Err(e) => env.err(&e),
                    }
                }
            },
            "fo_commit" => match fo.take() {
                None => "N".to_string(),
                Some(os) => match FileOutputStream::commit(os) {
                    Ok(()) => "OK".to_string(),
                    Err(e) => env.err(&e),
                },
            },
            "fo_end" => {
                fo = None;
                "OK".to_string()
            }
            "md" => match std::fs::metadata(env.p(a(1))) {
                Err(_) => "M".to_string(),
                Ok(m) => format!("{:o}", m.permissions().mode() & 0o777),
            },
            "fc_load" => match fc.as_ref().unwrap().load(a(1).as_bytes(), env.p(a(2)).as_bytes()) {
                None => "N".to_string(),
                Some(mut f) => {
                    let mut s = Vec::new();
                    let _ = f.read_to_end(&mut s);
                    format!("R:{}", hex(&s))
                }
            },
            "fc_flush" => {
                fc.as_ref().unwrap().flush(a(1).as_bytes());
                "OK".to_string()
            }
            "ft_new" => {
                ft[slot(1)] = Some(FileTransaction::new(env.p(a(2)).as_bytes()));
                "OK".to_string()
            }
            "ft_tmp" => env.norm(&String::from_utf8_lossy(ft[slot(1)].as_ref().unwrap().temporary_path())),
            "ft_write" => {
                let t = String::from_utf8_lossy(ft[slot(1)].as_ref().unwrap().temporary_path()).into_owned();
                ok(OpenOptions::new().append(true).create(true).open(&t).and_then(|mut f| f.write_all(&txt(a(2)))).is_ok())
            }
            "ft_commit" => match ft[slot(1)].as_mut().unwrap().commit() {
                Ok(()) => "OK".to_string(),
                Err(e) => env.err(&e),
            },
            "ft_abandon" => {
                ft[slot(1)].as_mut().unwrap().abandon();
                "OK".to_string()
            }
            "ft_end" => {
                ft[slot(1)] = None;
                "OK".to_string()
            }
            "ft_set" => {
                ft[slot(1)].as_mut().unwrap().set_path(env.p(a(2)).as_bytes());
                "OK".to_string()
            }
            "fm" => match FileMapping::new(env.p(a(1)).as_bytes()) {
                Err(e) => env.err(&e),
                Ok(m) => {
                    let n = m.size();
                    let k = n.min(32);
                    format!("OK {} {} {}", n, hex(&m.read_at(0, k)), hex(&m.read_at(n - k, k)))
                }
            },
            _ => "?".to_string(),
        };
        writeln!(out, "{}", reply).unwrap();
        out.flush().unwrap();
    }
    drop(ft);
    let _ = std::fs::set_permissions(&env.w, std::fs::Permissions::from_mode(0o700));
    let _ = std::fs::remove_dir_all(&env.w);
}
