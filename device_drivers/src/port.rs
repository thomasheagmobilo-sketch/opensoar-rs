// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Port/Port.hpp + Port.cpp (nicht-virtuelle Helfer als Default-Methoden), Operation/Operation.hpp
//! (OperationEnvironment), Device/Error.hpp (DeviceTimeout), Operation/Cancelled.hpp (OperationCancelled),
//! time/TimeoutClock.hpp (Uhr eingefroren: es vergeht nie Zeit, Zeitablauf kommt nur aus Port-Timeouts).
//! Alle Zeiten sind in Nanosekunden (i64).

pub const MS: i64 = 1_000_000;
pub const SEC: i64 = 1_000_000_000;

/// C++-Ausnahmen: `DeviceTimeout`, `OperationCancelled`, `std::runtime_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    Timeout(String),
    Cancelled,
    Runtime(String),
}

pub type PResult<T> = Result<T, PortError>;

pub fn timeout(msg: &str) -> PortError {
    PortError::Timeout(msg.to_string())
}

pub fn runtime(msg: &str) -> PortError {
    PortError::Runtime(msg.to_string())
}

/// OperationEnvironment (nur die benutzten Methoden).
pub trait Env {
    fn is_cancelled(&self) -> bool;
    fn sleep(&mut self, duration: i64);
    fn set_progress_range(&mut self, range: u32);
    fn set_progress_position(&mut self, position: u32);
    /// OperationEnvironment::SetError(exception_ptr) -> SetErrorMessage(GetFullMessage(e))
    fn set_error_message(&mut self, text: &[u8]);
}

/// Virtuelle Uhr (ns): es vergeht nie Zeit, außer der Prüftreiber stellt sie vor (`advance_clock`).
/// Gegenstück zu ref/time/TimeoutClock.hpp (C++-Prüfstütze). Anfangswert wie dort.
static VNOW: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(CLOCK_BASE);
pub const CLOCK_BASE: i64 = 1_000_000_000_000_000;

pub fn advance_clock(ns: i64) {
    VNOW.fetch_add(ns, std::sync::atomic::Ordering::Relaxed);
}

/// Stand der virtuellen Uhr (ns).
pub fn clock_now() -> i64 {
    VNOW.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn reset_clock() {
    VNOW.store(CLOCK_BASE, std::sync::atomic::Ordering::Relaxed);
}

/// TimeoutClock auf der virtuellen Uhr: last = jetzt + Dauer, Elapsed = jetzt - last.
#[derive(Clone, Copy, Debug)]
pub struct TimeoutClock {
    last: i64,
}

impl TimeoutClock {
    pub fn new(max_duration: i64) -> Self {
        Self { last: VNOW.load(std::sync::atomic::Ordering::Relaxed) + max_duration }
    }
    /// Elapsed() > 0
    pub fn has_expired(&self) -> bool {
        self.remaining_signed() < 0
    }
    pub fn remaining_signed(&self) -> i64 {
        -(VNOW.load(std::sync::atomic::Ordering::Relaxed) - self.last)
    }
    pub fn remaining_or_zero(&self) -> i64 {
        self.remaining_signed().max(0)
    }
}

/// Device/Port/State.hpp
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortState {
    Ready,
    Failed,
    Limbo,
}

pub trait Port {
    /// virtuell: Write(span) -> Anzahl geschriebener Bytes (darf Fehler werfen)
    fn write(&mut self, src: &[u8]) -> PResult<usize>;
    fn drain(&mut self) -> bool;
    fn flush(&mut self);
    /// virtuell: GetState() == PortState::READY
    fn get_state_ready(&self) -> bool;
    fn set_baudrate(&mut self, baud: u32);
    fn get_baudrate(&self) -> u32;
    fn stop_rx_thread(&mut self) -> bool;
    fn start_rx_thread(&mut self) -> bool;
    /// virtuell: Read(span) -> Anzahl Bytes
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize>;
    /// virtuell: WaitRead(duration), wirft DeviceTimeout
    fn wait_read_raw(&mut self, timeout: i64) -> PResult<()>;

    // ---- nicht-virtuelle Helfer des Originals ----

    /// virtuell: GetState(); Vorgabe aus get_state_ready (READY/FAILED), Ports mit LIMBO überschreiben.
    fn get_state(&self) -> PortState {
        if self.get_state_ready() { PortState::Ready } else { PortState::Failed }
    }

    /// Port::WaitConnected (Port.cpp:28)
    fn wait_connected(&mut self, env: &mut dyn Env) -> PResult<bool> {
        while self.get_state() == PortState::Limbo {
            if env.is_cancelled() {
                return Err(PortError::Cancelled);
            }
            env.sleep(200 * MS);
        }
        Ok(self.get_state() == PortState::Ready)
    }

    fn write_byte(&mut self, ch: u8) -> PResult<()> {
        self.write(&[ch])?;
        Ok(())
    }

    /// Port::FullFlush (Port.cpp:111-130)
    fn full_flush(&mut self, env: &mut dyn Env, timeout_d: i64, total_timeout_d: i64) -> PResult<()> {
        self.flush();
        let total = TimeoutClock::new(total_timeout_d);
        loop {
            match self.wait_read(env, timeout_d) {
                Ok(()) => {}
                Err(PortError::Timeout(_)) => return Ok(()),
                Err(e) => return Err(e),
            }
            let mut buffer = [0u8; 0x100];
            if self.read(&mut buffer)? == 0 {
                return Err(runtime("Port read failed"));
            }
            if total.has_expired() {
                return Ok(());
            }
        }
    }

    fn full_write(&mut self, src: &[u8], env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        let timeout = TimeoutClock::new(timeout_d);
        let mut src = src;
        while !src.is_empty() {
            if timeout.has_expired() {
                return Err(self::timeout("Port write timeout"));
            }
            let nbytes = self.write(src)?;
            // assert(nbytes > 0) im Original: Treiber erzeugt nie 0
            if env.is_cancelled() {
                return Err(PortError::Cancelled);
            }
            src = &src[nbytes..];
        }
        Ok(())
    }

    fn read_byte(&mut self) -> PResult<u8> {
        let mut b = [0u8; 1];
        if self.read(&mut b)? != 1 {
            return Err(runtime("Port read failed"));
        }
        Ok(b[0])
    }

    fn full_read(
        &mut self,
        dest: &mut [u8],
        env: &mut dyn Env,
        first_timeout: i64,
        subsequent_timeout: i64,
        total_timeout: i64,
    ) -> PResult<()> {
        let full_timeout = TimeoutClock::new(total_timeout);
        let mut off = 0usize;
        let nbytes = self.wait_and_read(&mut dest[off..], env, first_timeout)?;
        off += nbytes;
        while off < dest.len() {
            let ft = full_timeout.remaining_signed();
            if ft < 0 {
                return Err(timeout("Port read timeout"));
            }
            let t = ft.min(subsequent_timeout);
            let nbytes = self.wait_and_read(&mut dest[off..], env, t)?;
            off += nbytes;
        }
        Ok(())
    }

    /// FullRead(dest, env, timeout): dreimal derselbe Timeout.
    fn full_read_single(&mut self, dest: &mut [u8], env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        self.full_read(dest, env, timeout_d, timeout_d, timeout_d)
    }

    fn wait_read(&mut self, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        let mut remaining = timeout_d;
        loop {
            let t = remaining.min(500 * MS);
            match self.wait_read_raw(t) {
                Ok(()) => return Ok(()),
                Err(PortError::Timeout(_)) => {}
                Err(e) => return Err(e),
            }
            if env.is_cancelled() {
                return Err(PortError::Cancelled);
            }
            remaining -= t;
            if remaining <= 0 {
                break;
            }
        }
        Err(timeout("Port read timeout"))
    }

    fn wait_and_read(&mut self, dest: &mut [u8], env: &mut dyn Env, timeout_d: i64) -> PResult<usize> {
        self.wait_read(env, timeout_d)?;
        let nbytes = self.read(dest)?;
        if nbytes == 0 {
            return Err(runtime("Port read failed"));
        }
        Ok(nbytes)
    }

    fn wait_and_read_clock(&mut self, dest: &mut [u8], env: &mut dyn Env, timeout: TimeoutClock) -> PResult<usize> {
        let remaining = timeout.remaining_signed();
        if remaining < 0 {
            return Err(self::timeout("Port read timeout"));
        }
        self.wait_and_read(dest, env, remaining)
    }

    fn expect_string(&mut self, token: &[u8], env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        let timeout = TimeoutClock::new(timeout_d);
        let mut buffer = [0u8; 256];
        let mut p = 0usize;
        loop {
            let len = (token.len() - p).min(buffer.len());
            let nbytes = self.wait_and_read_clock(&mut buffer[..len], env, timeout)?;
            for &ch in &buffer[..nbytes] {
                if p >= token.len() || ch != token[p] {
                    p = 0;
                } else {
                    p += 1;
                    if p == token.len() {
                        return Ok(());
                    }
                }
            }
        }
    }

    fn wait_for_byte(&mut self, token: u8, env: &mut dyn Env, timeout_d: i64) -> PResult<()> {
        let timeout = TimeoutClock::new(timeout_d);
        loop {
            self.wait_read(env, timeout.remaining_or_zero())?;
            let b = self.read_byte()?;
            if b == token {
                break;
            }
            if timeout.has_expired() {
                return Err(self::timeout("Port read timeout"));
            }
        }
        Ok(())
    }
}

/// Device/Util/NMEAWriter.cpp: PortWriteNMEA(port, line, env). `line` ohne abschließendes NUL
/// (Aufrufer liefern C-Zeichenketten ohne NUL).
pub fn port_write_nmea(port: &mut dyn Port, line: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.write_byte(b'$')?;
    port.full_write(line, env, SEC)?;
    let checksum = format!("*{:02X}\r\n", nmea::checksum::nmea_checksum(line));
    port.full_write(checksum.as_bytes(), env, SEC)
}

/// NullPort (Device/Port/NullPort.cpp): nimmt alles an, liefert nichts, WaitRead wirft runtime_error.
#[derive(Default)]
pub struct NullPort;

impl Port for NullPort {
    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        Ok(src.len())
    }
    fn drain(&mut self) -> bool {
        true
    }
    fn flush(&mut self) {}
    fn get_state_ready(&self) -> bool {
        true
    }
    fn set_baudrate(&mut self, _baud: u32) {}
    fn get_baudrate(&self) -> u32 {
        0
    }
    fn stop_rx_thread(&mut self) -> bool {
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        true
    }
    fn read(&mut self, _dest: &mut [u8]) -> PResult<usize> {
        Ok(0)
    }
    fn wait_read_raw(&mut self, _timeout: i64) -> PResult<()> {
        Err(runtime("Cannot read from NullPort"))
    }
}
