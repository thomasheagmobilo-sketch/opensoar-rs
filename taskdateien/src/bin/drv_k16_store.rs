// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k16_store.cpp (gleiches Zeilenprotokoll).
#[path = "common/dump.rs"]
mod dump;

use dateileser::treiber::{hx, txt};
use engine_task::task_behaviour::TaskBehaviour;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::{self, BufRead, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use taskdateien::task_store::TaskStore;

fn p(b: &[u8]) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(b))
}

fn main() {
    let td = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    let dir = PathBuf::from(format!("{}/k16_rs_store_{}", td, std::process::id()));
    let _ = std::fs::create_dir(&dir);
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        let extra = f[1] == "1";
        let n: usize = f[2].parse().unwrap_or(0);
        let mut files: Vec<PathBuf> = Vec::new();
        let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
        for i in 0..n {
            let rel = txt(f[3 + 2 * i]);
            for (k, &c) in rel.iter().enumerate() {
                if c == b'/' {
                    let d = dir.join(p(&rel[..k]));
                    let _ = std::fs::create_dir(&d);
                    dirs.insert(d);
                }
            }
            let full = dir.join(p(&rel));
            let _ = std::fs::write(&full, txt(f[4 + 2 * i]));
            files.push(full);
        }
        let mut store = TaskStore::new();
        store.scan(&[dir.as_path()], extra);
        let tb = TaskBehaviour::default();
        let mut o = format!("STORE {}", store.size());
        let prefix = {
            let mut s = dir.as_os_str().as_bytes().to_vec();
            s.push(b'/');
            s
        };
        for i in 0..store.size() {
            o.push_str(&format!(" [{}|", hx(store.get_name(i))));
            let path = store.get_path(i).to_vec();
            let rel = if path.starts_with(&prefix) { path[prefix.len()..].to_vec() } else { path };
            o.push_str(&format!("{}|", hx(&rel)));
            let mut d1 = String::new();
            match store.get_task(i, &tb, None) {
                None => d1.push_str("NULL"),
                Some(t) => dump::dump_task(t, &mut d1),
            }
            let mut d2 = String::new();
            match store.get_task(i, &tb, None) {
                None => d2.push_str("NULL"),
                Some(t) => dump::dump_task(t, &mut d2),
            }
            o.push_str(&format!("{}|{}]", d1, (d1 == d2) as i32));
        }
        writeln!(out, "{}", o).unwrap();
        for fl in &files {
            let _ = std::fs::remove_file(fl);
        }
        for d in dirs.iter().rev() {
            let _ = std::fs::remove_dir(d);
        }
    }
    let _ = std::fs::remove_dir(&dir);
}
