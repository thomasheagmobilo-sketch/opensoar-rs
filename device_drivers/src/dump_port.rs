// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Port/DumpPort.cpp + Util/HexDump.hpp: Port-Hülle, die jeden Zugriff ins Protokoll schreibt.
use crate::port::{Env, PResult, Port, PortError, PortState};
use std::time::{Duration, Instant};

/// `until` des Originals: aus (Zeitpunkt 0), für immer (max) oder bis zu einem Zeitpunkt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Until {
    Off,
    Forever,
    At(Instant),
}

pub struct DumpPort<P: Port> {
    pub port: P,
    until: Until,
    /// Protokollzeilen (LogString/LogFmt/LogFormat des Originals), ohne Zeilenende.
    pub log: Vec<String>,
}

fn is_printable(c: u8) -> bool {
    (0x20..0x80).contains(&c)
}

impl<P: Port> DumpPort<P> {
    /// Standard: Protokoll für immer an.
    pub fn new(port: P) -> Self {
        Self { port, until: Until::Forever, log: Vec::new() }
    }

    pub fn disable(&mut self) {
        self.until = Until::Off;
    }

    pub fn enable_forever(&mut self) {
        self.until = Until::Forever;
    }

    pub fn enable_temporarily(&mut self, duration: Duration) {
        self.until = Until::At(Instant::now() + duration);
    }

    pub fn is_enabled(&self) -> bool {
        self.until != Until::Off
    }

    fn check_enabled(&mut self) -> bool {
        match self.until {
            Until::Off => false,
            Until::Forever => true,
            Until::At(t) => {
                if Instant::now() >= t {
                    // Dauer abgelaufen; löschen, damit die Uhr nicht erneut gelesen wird
                    self.until = Until::Off;
                    false
                } else {
                    true
                }
            }
        }
    }

    fn hex_dump_line(&mut self, prefix: &str, offset: u32, src: &[u8]) {
        let mut line = String::new();
        for (i, &c) in src.iter().enumerate() {
            if i & 7 == 0 {
                line.push(' ');
            }
            line.push_str(&format!(" {:02x}", c));
        }
        for i in src.len()..0x10 {
            if i & 7 == 0 {
                line.push(' ');
            }
            line.push_str("   ");
        }
        line.push(' ');
        for (i, &c) in src.iter().enumerate() {
            if i & 7 == 0 {
                line.push(' ');
            }
            line.push(if is_printable(c) { c as char } else { '.' });
        }
        self.log.push(format!("{}{:04x}{}", prefix, offset, line));
    }

    /// HexDump(prefix, src): 16 Byte je Zeile
    fn hex_dump(&mut self, prefix: &str, src: &[u8]) {
        let mut offset = 0u32;
        let mut src = src;
        while !src.is_empty() {
            let n = src.len().min(0x10);
            self.hex_dump_line(prefix, offset, &src[..n]);
            src = &src[n..];
            offset += 0x10;
        }
    }
}

impl<P: Port> Port for DumpPort<P> {
    fn get_state_ready(&self) -> bool {
        self.port.get_state_ready()
    }

    fn get_state(&self) -> PortState {
        self.port.get_state()
    }

    fn wait_connected(&mut self, env: &mut dyn Env) -> PResult<bool> {
        self.port.wait_connected(env)
    }

    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        let enabled = self.check_enabled();
        if enabled {
            self.log.push(format!("Write({})", src.len()));
        }
        let nbytes = match self.port.write(src) {
            Ok(n) => n,
            Err(e) => {
                if enabled {
                    self.log.push(format!("Write({})=error", src.len()));
                }
                return Err(e);
            }
        };
        if enabled {
            self.log.push(format!("Write({})={}", src.len(), nbytes));
            self.hex_dump("W ", &src[..nbytes]);
        }
        Ok(nbytes)
    }

    fn drain(&mut self) -> bool {
        if self.check_enabled() {
            self.log.push("Drain".to_string());
        }
        self.port.drain()
    }

    fn flush(&mut self) {
        if self.check_enabled() {
            self.log.push("Flush".to_string());
        }
        self.port.flush();
    }

    fn get_baudrate(&self) -> u32 {
        self.port.get_baudrate()
    }

    fn set_baudrate(&mut self, baud: u32) {
        if self.check_enabled() {
            self.log.push(format!("SetBaudrate {}", baud));
        }
        self.port.set_baudrate(baud);
    }

    fn stop_rx_thread(&mut self) -> bool {
        if self.check_enabled() {
            self.log.push("StopRxThread".to_string());
        }
        self.port.stop_rx_thread()
    }

    fn start_rx_thread(&mut self) -> bool {
        if self.check_enabled() {
            self.log.push("StartRxThread".to_string());
        }
        self.port.start_rx_thread()
    }

    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        let enabled = self.check_enabled();
        if enabled {
            self.log.push(format!("Read({})", dest.len()));
        }
        let nbytes = self.port.read(dest)?;
        if enabled {
            self.log.push(format!("Read({})={}", dest.len(), nbytes));
            if nbytes > 0 {
                let d = dest[..nbytes].to_vec();
                self.hex_dump("R ", &d);
            }
        }
        Ok(nbytes)
    }

    fn wait_read_raw(&mut self, timeout: i64) -> PResult<()> {
        let enabled = self.check_enabled();
        if enabled {
            self.log.push(format!("WaitRead {}", timeout));
        }
        match self.port.wait_read_raw(timeout) {
            Ok(()) => Ok(()),
            Err(PortError::Timeout(m)) => {
                if enabled {
                    self.log.push(format!("WaitRead {} = timeout", timeout));
                }
                Err(PortError::Timeout(m))
            }
            Err(e) => {
                if enabled {
                    self.log.push(format!("WaitRead {} = error", timeout));
                }
                Err(e)
            }
        }
    }
}
