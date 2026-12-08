// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/BufferedReader.cxx + util/DynamicFifoBuffer.hxx + ForeignFifoBuffer.hxx + util/TextFile.hxx
//! (ReadBufferedLine) + io/FileLineReader: `FileLineReaderA::ReadLine`.
//! Der Puffer wird Zustand für Zustand nachgebildet (Anfangskapazität 16384, Verdopplung bis MAX_SIZE
//! 512 KiB, Shift bei tail == capacity), weil davon abhängt, ab welcher Zeilenlänge das Lesen endet.
//! Die "Datei" ist ein Byte-Slice; `FileReader::Read` liefert min(Platz, Rest) Bytes (reguläre Datei).
//! NICHT übersetzt: ReadFull/ReadFromBuffer (von Profile nicht benutzt; Read/Consume seit k2d als data_mut/consume), Rewind/Reset.

const MAX_SIZE: usize = 512 * 1024;

pub struct BufferedReader<'a> {
    src: &'a [u8],
    pos: usize,
    data: Vec<u8>,
    head: usize,
    tail: usize,
    eof: bool,
    line_number: u32,
}

impl<'a> BufferedReader<'a> {
    pub fn new(src: &'a [u8]) -> Self {
        BufferedReader { src, pos: 0, data: vec![0u8; 16384], head: 0, tail: 0, eof: false, line_number: 0 }
    }

    pub fn line_number(&self) -> u32 {
        self.line_number
    }

    fn shift(&mut self) {
        if self.head == 0 {
            return;
        }
        self.data.copy_within(self.head..self.tail, 0);
        self.tail -= self.head;
        self.head = 0;
    }

    /// ForeignFifoBuffer::Write(): leerer Puffer wird zurückgesetzt, bei tail == capacity wird verschoben.
    /// Liefert die freie Länge hinter tail.
    fn write_len(&mut self) -> usize {
        if self.head == self.tail {
            self.head = 0;
            self.tail = 0;
        } else if self.tail == self.data.len() {
            self.shift();
        }
        self.data.len() - self.tail
    }

    /// DynamicFifoBuffer::Grow
    fn grow(&mut self, new_capacity: usize) {
        let mut new_data = vec![0u8; new_capacity];
        new_data[..self.tail - self.head].copy_from_slice(&self.data[self.head..self.tail]);
        self.data = new_data;
        self.tail -= self.head;
        self.head = 0;
    }

    pub fn fill(&mut self, need_more: bool) -> bool {
        if self.eof {
            return !need_more;
        }
        let mut wlen = self.write_len();
        if wlen == 0 {
            if self.data.len() >= MAX_SIZE {
                return !need_more;
            }
            self.grow(self.data.len() * 2);
            wlen = self.write_len();
        }
        let n = wlen.min(self.src.len() - self.pos);
        if n == 0 {
            self.eof = true;
            return !need_more;
        }
        self.data[self.tail..self.tail + n].copy_from_slice(&self.src[self.pos..self.pos + n]);
        self.pos += n;
        self.tail += n;
        true
    }

    /// `BufferedReader::Read()`: die gepufferten Bytes (head..tail), veränderbar (k2d: ReadCsvRecord)
    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data[self.head..self.tail]
    }

    /// `BufferedReader::Consume(n)` (k2d)
    pub fn consume(&mut self, n: usize) {
        self.head += n;
    }

    /// ReadBufferedLine: eine Zeile bis '\n' (ein davorstehendes '\r' entfällt)
    fn read_buffered_line(&mut self) -> Option<Vec<u8>> {
        let r = &self.data[self.head..self.tail];
        let nl = r.iter().position(|&c| c == b'\n')?;
        let mut end = nl;
        if nl > 0 && r[nl - 1] == b'\r' {
            end -= 1;
        }
        let line = r[..end].to_vec();
        self.head += nl + 1;
        Some(line)
    }

    /// BufferedReader::ReadLine: `None` = nullptr (Ende oder Zeile länger als der Puffer).
    /// Die Zeile enthält alle Bytes (auch NUL); C-Code sieht nur den Teil bis zum ersten NUL.
    pub fn read_line(&mut self) -> Option<Vec<u8>> {
        loop {
            if let Some(line) = self.read_buffered_line() {
                self.line_number += 1;
                return Some(line);
            }
            if !self.fill(true) {
                break;
            }
        }
        if !self.eof || self.head == self.tail {
            return None;
        }
        let mut wlen = self.write_len();
        if wlen == 0 {
            self.grow(self.data.len() + 1);
            wlen = self.write_len();
        }
        let _ = wlen;
        // letzte Zeile terminieren (NUL hinter tail), unverändert zurückgeben
        let line = self.data[self.head..self.tail].to_vec();
        self.head = 0;
        self.tail = 0;
        self.line_number += 1;
        Some(line)
    }
}
