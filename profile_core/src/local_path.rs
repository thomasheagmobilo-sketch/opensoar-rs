// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! LocalPath.cpp (Datenpfad-Verwaltung, soweit Profile sie braucht) und die dafür nötigen Teile von
//! system/Path.cpp (Build, RelativeTo, GetBase, operator+). Pfade sind C-Strings als Bytes; `None` = nullptr.
//! NICHT übersetzt: InitialiseDataPath/FindDataPaths (Umgebung, Java), CreateDataPath, MakeLocalPath,
//! MakeCacheDirectory, VisitDataFiles (Dateisystem), Path::GetParent/IsAbsolute/Suffix-Funktionen.

use crate::cstr::{c_str, string_after_prefix, string_find_last};
use std::cell::RefCell;

const LOCAL_PATH_CODE: &[u8] = b"%LOCAL_PATH%\\";

thread_local! {
    /// data_paths: das erste Element ist der primäre Pfad
    static DATA_PATHS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static CACHE_PATH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// AllocatedPath::Build(a, b): a + '/' + b
pub fn path_build(a: &[u8], b: &[u8]) -> Vec<u8> {
    let (a, b) = (c_str(a), c_str(b));
    let mut r = Vec::with_capacity(a.len() + b.len() + 1);
    r.extend_from_slice(a);
    r.push(b'/');
    r.extend_from_slice(b);
    r
}

/// Path::operator+(const char *)
pub fn path_plus(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut r = c_str(a).to_vec();
    r.extend_from_slice(c_str(b));
    r
}

/// Path::RelativeTo(parent): Rest hinter "parent/", sonst None
pub fn path_relative_to(path: &[u8], parent: &[u8]) -> Option<Vec<u8>> {
    let path = c_str(path);
    let p = string_after_prefix(path, c_str(parent))?;
    if p < path.len() && path[p] == b'/' { Some(path[p + 1..].to_vec()) } else { None }
}

/// Path::GetBase(): Teil hinter dem letzten '/', leer ergibt None
pub fn path_get_base(path: &[u8]) -> Option<Vec<u8>> {
    let path = c_str(path);
    let result = match string_find_last(path, b'/') {
        Some(p) => &path[p + 1..],
        None => path,
    };
    if result.is_empty() { None } else { Some(result.to_vec()) }
}

fn update_cache_path() {
    let c = local_path(b"cache");
    CACHE_PATH.with_borrow_mut(|cp| *cp = c);
}

/// SetPrimaryDataPath: `path` darf nicht leer sein (assert im Original)
pub fn set_primary_data_path(path: &[u8]) {
    let path = c_str(path).to_vec();
    DATA_PATHS.with_borrow_mut(|dp| {
        if let Some(i) = dp.iter().position(|x| *x == path) {
            dp.remove(i);
        }
        dp.insert(0, path);
    });
    update_cache_path();
}

/// SetSingleDataPath
pub fn set_single_data_path(path: &[u8]) {
    let path = c_str(path).to_vec();
    DATA_PATHS.with_borrow_mut(|dp| {
        dp.clear();
        dp.insert(0, path);
    });
    update_cache_path();
}

/// DeinitialiseDataPath
pub fn deinitialise_data_path() {
    DATA_PATHS.with_borrow_mut(|dp| dp.clear());
}

/// GetPrimaryDataPath (im Original assert, wenn keiner gesetzt ist; hier leer)
pub fn get_primary_data_path() -> Vec<u8> {
    DATA_PATHS.with_borrow(|dp| dp.first().cloned().unwrap_or_default())
}

/// GetCachePath
pub fn get_cache_path() -> Vec<u8> {
    CACHE_PATH.with_borrow(|c| c.clone())
}

/// LocalPath(file)
pub fn local_path(file: &[u8]) -> Vec<u8> {
    path_build(&get_primary_data_path(), file)
}

/// RelativePath(path)
pub fn relative_path(path: &[u8]) -> Option<Vec<u8>> {
    path_relative_to(path, &get_primary_data_path())
}

/// AfterLocalPathCode: Position hinter "%LOCAL_PATH%\" und allen '/' und '\', None wenn nichts folgt
fn after_local_path_code(p: &[u8]) -> Option<usize> {
    let p = c_str(p);
    let mut i = string_after_prefix(p, LOCAL_PATH_CODE)?;
    while i < p.len() && (p[i] == b'/' || p[i] == b'\\') {
        i += 1;
    }
    if i >= p.len() { None } else { Some(i) }
}

/// ExpandLocalPath
pub fn expand_local_path(src: &[u8]) -> Vec<u8> {
    let src = c_str(src);
    match after_local_path_code(src) {
        None => src.to_vec(),
        Some(i) => {
            let src2: Vec<u8> = src[i..].iter().map(|&c| if c == b'\\' { b'/' } else { c }).collect();
            local_path(&src2)
        }
    }
}

/// ContractLocalPath
pub fn contract_local_path(src: &[u8]) -> Option<Vec<u8>> {
    let relative = relative_path(src)?;
    Some(path_plus(LOCAL_PATH_CODE, &relative))
}
