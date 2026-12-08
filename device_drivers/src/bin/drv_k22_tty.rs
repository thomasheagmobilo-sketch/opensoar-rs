// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k22_tty.cpp (gleiches Zeilenprotokoll). /dev wird auf ./dv im Wegwerf-Ordner abgebildet.
// Hier (und nur hier) wird unsafe gebraucht: access(2).
use device_drivers::tty_enumerator::{TtyEnumerator, TtyFs};
use std::io::{BufRead, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::FileTypeExt;
use std::path::PathBuf;

unsafe extern "C" {
    fn access(path: *const std::ffi::c_char, mode: i32) -> i32;
}

struct Fs;

fn map(p: &[u8]) -> PathBuf {
    // "/dev/<name>" -> "./dv/<name>"
    let rest = p.strip_prefix(b"/dev/").unwrap_or(p);
    let mut v = b"./dv/".to_vec();
    v.extend_from_slice(rest);
    PathBuf::from(std::ffi::OsStr::from_bytes(&v))
}

impl TtyFs for Fs {
    fn read_dir(&mut self) -> Option<Vec<Vec<u8>>> {
        let rd = std::fs::read_dir("./dv").ok()?;
        Some(rd.flatten().map(|e| e.file_name().as_bytes().to_vec()).collect())
    }
    fn is_char_dev(&mut self, path: &[u8]) -> bool {
        std::fs::metadata(map(path)).map(|m| m.file_type().is_char_device()).unwrap_or(false)
    }
    fn access_rw(&mut self, path: &[u8]) -> bool {
        let Ok(c) = std::ffi::CString::new(map(path).as_os_str().as_bytes()) else { return false };
        // R_OK|W_OK = 4|2
        unsafe { access(c.as_ptr(), 6) == 0 }
    }
}

fn name(h: &str) -> Vec<u8> {
    (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap_or(0)).collect()
}

fn main() {
    let base = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    let mut w = String::new();
    for i in 0..1000 {
        let c = format!("{}/k22t.rs{}_{}", base, std::process::id(), i);
        if std::fs::create_dir(&c).is_ok() {
            w = c;
            break;
        }
    }
    std::env::set_current_dir(&w).unwrap();
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        let a = |i: usize| f.get(i).copied().unwrap_or("");
        let reply = match f[0] {
            "mkdv" => ok(std::fs::create_dir("dv").is_ok()),
            "rmdv" => {
                let _ = std::fs::remove_dir_all("dv");
                "OK".to_string()
            }
            "mk" => {
                let p = PathBuf::from(std::ffi::OsStr::from_bytes(&[b"dv/".as_slice(), &name(a(1))].concat()));
                ok(match a(2) {
                    "c" => std::os::unix::fs::symlink("/dev/null", &p).is_ok(),
                    "f" => std::fs::File::create(&p).is_ok(),
                    "d" => std::fs::create_dir(&p).is_ok(),
                    "b" => std::os::unix::fs::symlink("/nonexistent/k22", &p).is_ok(),
                    _ => {
                        let _ = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open("regular");
                        std::os::unix::fs::symlink("../regular", &p).is_ok()
                    }
                })
            }
            "rm" => {
                let p = PathBuf::from(std::ffi::OsStr::from_bytes(&[b"dv/".as_slice(), &name(a(1))].concat()));
                ok(std::fs::remove_file(&p).is_ok() || std::fs::remove_dir(&p).is_ok())
            }
            "enum" => {
                let mut e = TtyEnumerator::new(Fs);
                if e.has_failed() {
                    "FAILED".to_string()
                } else {
                    let mut v: Vec<String> = Vec::new();
                    while let Some(p) = e.next_path() {
                        v.push(String::from_utf8_lossy(&p).into_owned());
                    }
                    v.sort();
                    if v.is_empty() { "-".to_string() } else { v.join(" ") }
                }
            }
            _ => "?".to_string(),
        };
        writeln!(out, "{}", reply).unwrap();
        out.flush().unwrap();
    }
    let _ = std::env::set_current_dir("/");
    let _ = std::fs::remove_dir_all(&w);
}

fn ok(b: bool) -> String {
    if b { "OK" } else { "E" }.to_string()
}
