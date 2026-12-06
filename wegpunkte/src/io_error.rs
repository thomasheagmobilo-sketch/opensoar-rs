// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Fehlerart der Dateizugriffe: `std::runtime_error` (Runtime) oder `std::system_error` mit errno (System).
//! `what()` eines Systemfehlers lautet "<Meldung>: <strerror>", wie bei `FmtErrno`/`MakeErrno`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrKind {
    Runtime,
    System(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoError {
    pub kind: ErrKind,
    pub msg: Vec<u8>,
}

/// strerror(errno) ohne das Rust-Anhängsel " (os error N)"
pub fn strerror(errno: i32) -> String {
    let s = std::io::Error::from_raw_os_error(errno).to_string();
    match s.rfind(" (os error ") {
        Some(p) => s[..p].to_string(),
        None => s,
    }
}

impl IoError {
    /// std::runtime_error{msg}
    pub fn runtime(msg: &[u8]) -> Self {
        Self { kind: ErrKind::Runtime, msg: msg.to_vec() }
    }

    /// FmtErrno / MakeErrno: what() = "<msg>: <strerror(errno)>"
    pub fn system(errno: i32, msg: &[u8]) -> Self {
        let mut m = msg.to_vec();
        m.extend_from_slice(b": ");
        m.extend_from_slice(strerror(errno).as_bytes());
        Self { kind: ErrKind::System(errno), msg: m }
    }

    pub fn from_io(e: &std::io::Error, msg: &[u8]) -> Self {
        Self::system(e.raw_os_error().unwrap_or(5), msg)
    }

    pub fn what(&self) -> &[u8] {
        &self.msg
    }
}
