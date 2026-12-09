// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Util/NMEAReader.cpp: PortNMEAReader liest `$...*XX`-Zeilen vom Port (256-Byte-Puffer, StaticFifoBuffer).
use crate::port::{Env, PResult, Port, TimeoutClock};
use nmea::c_parse::strtoul;

const SIZE: usize = 256;

/// util/StaticFifoBuffer.hxx (nur was der Leser braucht): head/tail über festem Feld.
struct Fifo {
    head: usize,
    tail: usize,
    data: [u8; SIZE],
}

impl Fifo {
    fn new() -> Self {
        Self { head: 0, tail: 0, data: [0; SIZE] }
    }
    fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }
    fn is_empty(&self) -> bool {
        self.head == self.tail
    }
    fn available(&self) -> usize {
        self.tail - self.head
    }
    /// Shift(): Daten an den Anfang schieben
    fn shift(&mut self) {
        if self.head == 0 {
            return;
        }
        self.data.copy_within(self.head..self.tail, 0);
        self.tail -= self.head;
        self.head = 0;
    }
    /// Write(): Bereich [tail, SIZE) zum Schreiben (leer = voll)
    fn write_start(&mut self) -> usize {
        if self.is_empty() {
            self.clear();
        } else if self.tail == SIZE {
            self.shift();
        }
        self.tail
    }
}

pub struct PortNmeaReader<'a> {
    port: &'a mut dyn Port,
    env: &'a mut dyn Env,
    buffer: Fifo,
}

impl<'a> PortNmeaReader<'a> {
    pub fn new(port: &'a mut dyn Port, env: &'a mut dyn Env) -> Self {
        Self { port, env, buffer: Fifo::new() }
    }

    /// Bytes, die noch im Puffer stehen (GetAvailable).
    pub fn available(&self) -> usize {
        self.buffer.available()
    }

    fn fill(&mut self, timeout: TimeoutClock) -> PResult<bool> {
        let w = self.buffer.write_start();
        if w == SIZE {
            // schon voll
            return Ok(false);
        }
        let nbytes = self.port.wait_and_read_clock(&mut self.buffer.data[w..], self.env, timeout)?;
        self.buffer.tail += nbytes;
        Ok(true)
    }

    /// GetLine: Index des Zeilenanfangs (hinter '$') im Datenfeld; Zeile endet beim '*' (dort wird 0 gesetzt).
    fn get_line(&mut self) -> Option<usize> {
        let (head, tail) = (self.buffer.head, self.buffer.tail);
        let src = &self.buffer.data[head..tail];
        // eine NMEA-Zeile beginnt mit '$' ...
        let dollar = match src.iter().position(|&c| c == b'$') {
            Some(p) => p,
            None => {
                self.buffer.clear();
                return None;
            }
        };
        let start = dollar + 1;
        // ... und endet mit '*'
        let asterisk = src[start..].iter().position(|&c| c == b'*').map(|p| start + p).unwrap_or(src.len());
        if asterisk + 3 > src.len() {
            // mehr Daten nötig
            return None;
        }
        // Prüfsumme (zwei Hexziffern) prüfen; Android-Zweig: über {start, asterisk}
        let calculated = nmea::checksum::nmea_checksum(&src[start..asterisk]);
        let cs = [src[asterisk + 1], src[asterisk + 2], 0u8];
        let (v, endptr) = strtoul(&cs, 0, 16);
        if endptr != 2 || (v as u8) != calculated {
            self.buffer.clear();
            return None;
        }
        // asterisk + 3 - src.data() Bytes verbrauchen, '*' durch NUL ersetzen
        self.buffer.data[head + asterisk] = 0;
        self.buffer.head += asterisk + 3;
        Some(head + start)
    }

    /// C-Zeichenkette ab Index `i` im Datenfeld (bis zum ersten NUL, spätestens Feldende).
    fn cstr_at(&self, i: usize) -> Vec<u8> {
        let d = &self.buffer.data[i..];
        let n = d.iter().position(|&c| c == 0).unwrap_or(d.len());
        d[..n].to_vec()
    }

    /// Port und Umgebung des Lesers (im Original halten Leser und Aufrufer dieselben Referenzen).
    pub fn port_env(&mut self) -> (&mut dyn Port, &mut dyn Env) {
        (&mut *self.port, &mut *self.env)
    }

    pub fn flush(&mut self) {
        self.port.flush();
        self.buffer.clear();
    }

    /// ReadLine: Zeile ohne '$' und ohne '*XX', None bei vollem Puffer ohne Zeile (nullptr).
    pub fn read_line(&mut self, timeout: TimeoutClock) -> PResult<Option<Vec<u8>>> {
        Ok(self.read_line_at(timeout)?.map(|i| self.cstr_at(i)))
    }

    fn read_line_at(&mut self, timeout: TimeoutClock) -> PResult<Option<usize>> {
        loop {
            if let Some(i) = self.get_line() {
                return Ok(Some(i));
            }
            if !self.fill(timeout)? {
                return Ok(None);
            }
        }
    }

    /// ExpectLine: wartet auf eine Zeile mit dem Präfix, liefert den Rest hinter dem Präfix.
    pub fn expect_line(&mut self, prefix: &[u8], timeout: TimeoutClock) -> PResult<Option<Vec<u8>>> {
        let end = prefix.iter().position(|&c| c == 0).unwrap_or(prefix.len());
        let prefix = &prefix[..end];
        loop {
            let i = match self.read_line_at(timeout)? {
                Some(i) => i,
                None => return Ok(None),
            };
            let line = self.cstr_at(i);
            if line.starts_with(prefix) {
                return Ok(Some(line[prefix.len()..].to_vec()));
            }
        }
    }
}
