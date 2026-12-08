// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k22_cport.cpp (gleiches Zeilenprotokoll, Aufzeichner-Ports wie die Attrappen in ref/k22c_stub).
use device_drivers::configured_port::{open_port, DeviceConfig, PortBackend, PortType, UnlinkError};
use std::io::{BufRead, Write};

fn strerr(e: &std::io::Error) -> String {
    let s = e.to_string();
    match s.find(" (os error") {
        Some(i) => s[..i].to_string(),
        None => s,
    }
}

struct Be;

impl PortBackend for Be {
    fn tty_open(&mut self, path: &str, baud: u32) -> Result<String, String> {
        if path.contains("bad") {
            return Err("Open failed".into());
        }
        Ok(format!("TTY open {} {}", path, baud))
    }
    fn tty_pseudo(&mut self) -> (String, String) {
        ("TTY pseudo".into(), "/dev/pts/k22".into())
    }
    fn udp(&mut self, port: u32) -> Result<String, String> {
        if port == 0 { Err("Cannot bind".into()) } else { Ok(format!("UDP:{}", port)) }
    }
    fn tcp(&mut self, port: u32) -> Result<String, String> {
        if port == 0 { Err("Cannot bind".into()) } else { Ok(format!("TCPL:{}", port)) }
    }
    fn tcp_client(&mut self, host: &str, port: u32) -> Result<String, String> {
        if host == "bad" { Err("Cannot resolve".into()) } else { Ok(format!("TCPC:{}:{}", host, port)) }
    }
    fn unlink(&mut self, path: &str) -> Result<(), UnlinkError> {
        std::fs::remove_file(path).map_err(|e| UnlinkError { enoent: e.kind() == std::io::ErrorKind::NotFound, text: strerr(&e) })
    }
    fn symlink(&mut self, target: &str, path: &str) -> Result<(), String> {
        std::os::unix::fs::symlink(target, path).map_err(|e| strerr(&e))
    }
}

fn main() {
    let base = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    let mut w = String::new();
    for i in 0..1000 {
        let c = format!("{}/k22c.rs{}_{}", base, std::process::id(), i);
        if std::fs::create_dir(&c).is_ok() {
            w = c;
            break;
        }
    }
    std::env::set_current_dir(&w).unwrap();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        let a = |i: usize| f.get(i).copied().unwrap_or("");
        let num = |i: usize| a(i).parse::<i64>().unwrap_or(0);
        let reply = match f[0] {
            "mkd" => if std::fs::create_dir(a(1)).is_ok() { "OK" } else { "E" }.to_string(),
            "mkf" => if std::fs::File::create(a(1)).is_ok() { "OK" } else { "E" }.to_string(),
            "open" => {
                let opt = |i: usize| if a(i) == "-" { String::new() } else { a(i).to_string() };
                let cfg = DeviceConfig { port_type: PortType::from_u8(num(1) as u8), baud_rate: num(2) as u32, k6bt: num(3) != 0, ip_address: opt(4), tcp_port: num(5) as u32, path: opt(6) };
                let mut s = match open_port(&cfg, &mut Be) {
                    Ok(Some(d)) => format!("OK {}", d),
                    Ok(None) => "NULL".to_string(),
                    Err(e) => format!("E:{}", e),
                };
                if a(6) != "-" && !a(6).is_empty() {
                    match std::fs::symlink_metadata(a(6)) {
                        Err(_) => s += " L=-",
                        Ok(m) if m.file_type().is_symlink() => s += &format!(" L=l:{}", std::fs::read_link(a(6)).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()),
                        Ok(m) => s += if m.is_dir() { " L=d" } else { " L=f" },
                    }
                }
                s
            }
            _ => "?".to_string(),
        };
        writeln!(out, "{}", reply).unwrap();
        out.flush().unwrap();
    }
    let _ = std::env::set_current_dir("/");
    let _ = std::fs::remove_dir_all(&w);
}
