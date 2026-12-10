// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Port/BufferedPort.cpp + util/StaticFifoBuffer.hxx (16384 Byte): abstrakter Port mit FIFO-Puffer.
//! Einthread-Modell wie in der C++-Prüfung (vergleich/drv_k22_bport.cpp): der Mutex entfällt, und
//! `Cond::wait_for` bedeutet "es meldet sich niemand" - die virtuelle Uhr (port.rs) läuft um die volle Restzeit ab.
//! Zeiten in Nanosekunden (i64), wie port.rs.

use crate::port::{advance_clock, timeout, PResult, PortError, TimeoutClock};

pub const BUFFER_SIZE: usize = 16384;

/// util/StaticFifoBuffer.hxx (nur was BufferedPort braucht)
pub struct StaticFifoBuffer {
    head: usize,
    tail: usize,
    data: Vec<u8>,
}

impl Default for StaticFifoBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl StaticFifoBuffer {
    pub fn new() -> Self {
        Self { head: 0, tail: 0, data: vec![0; BUFFER_SIZE] }
    }
    pub fn shift(&mut self) {
        if self.head == 0 {
            return;
        }
        self.data.copy_within(self.head..self.tail, 0);
        self.tail -= self.head;
        self.head = 0;
    }
    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }
    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }
    pub fn available(&self) -> usize {
        self.tail - self.head
    }
    /// `Write()`: bei leer Clear, bei tail==size Shift; liefert den freien Platz am Ende.
    pub fn write_space(&mut self) -> usize {
        if self.is_empty() {
            self.clear();
        } else if self.tail == BUFFER_SIZE {
            self.shift();
        }
        BUFFER_SIZE - self.tail
    }
    /// Schreibt ab `tail` (nach `write_space`) und ruft `Append(n)`.
    pub fn append(&mut self, src: &[u8]) {
        self.data[self.tail..self.tail + src.len()].copy_from_slice(src);
        self.tail += src.len();
    }
    pub fn read(&self) -> &[u8] {
        &self.data[self.head..self.tail]
    }
    pub fn consume(&mut self, n: usize) {
        self.head += n;
    }
}

/// Rückruf der Gegenseite (DataHandler::DataReceived).
pub type DataHandler = Box<dyn FnMut(&[u8]) -> bool>;

/// BufferedPort (ohne die rein virtuellen Teile von Port); `handler` = DataHandler::DataReceived der Gegenseite.
pub struct BufferedPort {
    buffer: StaticFifoBuffer,
    running: bool,
    handler: DataHandler,
}

impl BufferedPort {
    pub fn new(handler: DataHandler) -> Self {
        Self { buffer: StaticFifoBuffer::new(), running: false, handler }
    }

    pub fn available(&self) -> usize {
        self.buffer.available()
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn flush(&mut self) {
        self.buffer.clear();
    }

    pub fn stop_rx_thread(&mut self) -> bool {
        self.running = false;
        true
    }

    pub fn start_rx_thread(&mut self) -> bool {
        if !self.running {
            self.running = true;
            self.buffer.clear();
        }
        true
    }

    /// `Read(dest)`: höchstens `dest.len()` Byte aus dem Puffer.
    pub fn read(&mut self, dest: &mut [u8]) -> usize {
        let r = self.buffer.read();
        let n = r.len().min(dest.len());
        dest[..n].copy_from_slice(&r[..n]);
        self.buffer.consume(n);
        n
    }

    /// `WaitRead(timeout)`: wirft Cancelled (läuft der Empfang im Thread) oder DeviceTimeout("Timeout").
    pub fn wait_read(&mut self, timeout_ns: i64) -> PResult<()> {
        let clock = TimeoutClock::new(timeout_ns);
        while self.buffer.is_empty() {
            if self.running {
                return Err(PortError::Cancelled);
            }
            let remaining = clock.remaining_signed();
            if remaining <= 0 {
                return Err(timeout("Timeout"));
            }
            advance_clock(remaining);
        }
        Ok(())
    }

    /// `DataReceived(s)`
    pub fn data_received(&mut self, s: &[u8]) -> bool {
        if self.running {
            return (self.handler)(s);
        }
        self.buffer.shift();
        let space = self.buffer.write_space();
        if space == 0 {
            // der Puffer ist voll: Überschuss verwerfen
            return true;
        }
        let n = s.len().min(space);
        self.buffer.append(&s[..n]);
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fifo_standardwert() {
        let b = StaticFifoBuffer::default();
        assert!(b.is_empty());
        assert_eq!(b.available(), 0);
    }

    use super::*;
    use crate::port::reset_clock;

    #[test]
    fn puffer_und_zeit() {
        reset_clock();
        let mut p = BufferedPort::new(Box::new(|_| false));
        assert_eq!(p.wait_read(5), Err(timeout("Timeout")));
        assert!(p.data_received(&[1, 2, 3]));
        let mut b = [0u8; 2];
        assert_eq!(p.read(&mut b), 2);
        assert_eq!(p.available(), 1);
        assert!(p.start_rx_thread());
        assert_eq!(p.available(), 0);
        assert_eq!(p.wait_read(5), Err(PortError::Cancelled));
        assert!(!p.data_received(&[1]));
        assert!(p.start_rx_thread());
        assert!(p.stop_rx_thread());
        // Überlauf: 16384 Byte passen, der Rest wird verworfen
        assert!(p.data_received(&vec![7u8; 20000]));
        assert_eq!(p.available(), BUFFER_SIZE);
        assert!(p.data_received(&[1]));
        assert_eq!(p.available(), BUFFER_SIZE);
        let mut b = [0u8; 10];
        assert_eq!(p.read(&mut b), 10);
        assert!(p.data_received(&[9; 20])); // Shift schafft Platz für 10
        assert_eq!(p.available(), BUFFER_SIZE);
        p.flush();
        assert_eq!(p.available(), 0);
    }
}
