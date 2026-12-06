// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/BufferedReader (mit util/DynamicFifoBuffer, ForeignFifoBuffer, TextFile::ReadBufferedLine).
//! Der Lesepuffer wird wie im Original verschoben, verdoppelt und von `read_csv_record` an Ort
//! und Stelle verändert.

use crate::io_error::IoError;

/// Entspricht `Reader::Read(std::span<std::byte>)`: liefert 0 am Ende.
pub trait ByteSource {
    fn read(&mut self, dest: &mut [u8]) -> usize;

    /// Fehler des letzten `read` (C++: Exception). Quellen ohne Fehlermöglichkeit liefern None.
    fn take_error(&mut self) -> Option<IoError> {
        None
    }
}

/// Speicherquelle; `chunk` > 0 begrenzt die Lieferung je Aufruf (FileReader liefert min(Platz, Rest)).
pub struct SliceSource<'a> {
    data: &'a [u8],
    pos: usize,
    chunk: usize,
}

impl<'a> SliceSource<'a> {
    pub fn new(data: &'a [u8], chunk: usize) -> Self {
        Self { data, pos: 0, chunk }
    }
}

impl ByteSource for SliceSource<'_> {
    fn read(&mut self, dest: &mut [u8]) -> usize {
        let mut n = dest.len().min(self.data.len() - self.pos);
        if self.chunk > 0 {
            n = n.min(self.chunk);
        }
        dest[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        n
    }
}

const MAX_SIZE: usize = 512 * 1024;

pub struct BufferedReader<'a> {
    src: &'a mut dyn ByteSource,
    pub(crate) buf: Vec<u8>,
    pub(crate) head: usize,
    pub(crate) tail: usize,
    eof: bool,
    line_number: u32,
    error: Option<IoError>,
}

impl<'a> BufferedReader<'a> {
    pub fn new(src: &'a mut dyn ByteSource) -> Self {
        Self { src, buf: vec![0u8; 16384], head: 0, tail: 0, eof: false, line_number: 0, error: None }
    }

    pub fn get_line_number(&self) -> u32 {
        self.line_number
    }

    /// Eine Lesequelle hat einen Fehler gemeldet (im Original eine Exception, die alles abbricht)
    pub fn has_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn take_error(&mut self) -> Option<IoError> {
        self.error.take()
    }

    /// ForeignFifoBuffer::Shift
    fn shift(&mut self) {
        if self.head == 0 {
            return;
        }
        self.buf.copy_within(self.head..self.tail, 0);
        self.tail -= self.head;
        self.head = 0;
    }

    /// ForeignFifoBuffer::Write() (ohne den Bereich zurückzugeben): liefert den freien Platz
    fn prepare_write(&mut self) -> usize {
        if self.head == self.tail {
            self.head = 0;
            self.tail = 0;
        } else if self.tail == self.buf.len() {
            self.shift();
        }
        self.buf.len() - self.tail
    }

    /// DynamicFifoBuffer::Grow
    fn grow(&mut self, new_capacity: usize) {
        let mut nb = vec![0u8; new_capacity];
        nb[..self.tail - self.head].copy_from_slice(&self.buf[self.head..self.tail]);
        self.buf = nb;
        self.tail -= self.head;
        self.head = 0;
    }

    pub fn fill(&mut self, need_more: bool) -> bool {
        if self.eof {
            return !need_more;
        }
        let mut w = self.prepare_write();
        if w == 0 {
            if self.buf.len() >= MAX_SIZE {
                return !need_more;
            }
            let c = self.buf.len() * 2;
            self.grow(c);
            w = self.prepare_write();
            assert!(w != 0);
        }
        let cap = self.buf.len();
        let tail = self.tail;
        let nbytes = self.src.read(&mut self.buf[tail..cap]);
        if let Some(e) = self.src.take_error() {
            self.error = Some(e);
            self.eof = true;
            return !need_more;
        }
        if nbytes == 0 {
            self.eof = true;
            return !need_more;
        }
        self.tail += nbytes;
        true
    }

    /// Anzahl ungelesener Bytes (`Read().size()`)
    pub fn available(&self) -> usize {
        self.tail - self.head
    }

    pub fn read(&self) -> &[u8] {
        &self.buf[self.head..self.tail]
    }

    pub fn consume(&mut self, n: usize) {
        assert!(self.head + n <= self.tail);
        self.head += n;
    }

    /// ReadBufferedLine: Zeile ohne Zeilenende (\n oder \r\n), `None` wenn kein \n im Puffer
    fn read_buffered_line(&mut self) -> Option<Vec<u8>> {
        let r = &self.buf[self.head..self.tail];
        let nl = r.iter().position(|&c| c == b'\n')?;
        let mut end = nl;
        if nl > 0 && r[nl - 1] == b'\r' {
            end -= 1;
        }
        let line = r[..end].to_vec();
        self.head += nl + 1;
        Some(line)
    }

    /// BufferedReader::ReadLine; die Zeile wird (anders als im Original) kopiert und endet nicht auf NUL.
    pub fn read_line(&mut self) -> Option<Vec<u8>> {
        if self.error.is_some() {
            return None;
        }
        loop {
            if let Some(line) = self.read_buffered_line() {
                self.line_number += 1;
                return Some(line);
            }
            if !self.fill(true) {
                break;
            }
        }
        if self.error.is_some() || !self.eof || self.head == self.tail {
            return None;
        }
        if self.prepare_write() == 0 {
            let c = self.buf.len() + 1;
            self.grow(c);
            let w = self.prepare_write();
            assert!(w != 0);
        }
        let line = self.buf[self.head..self.tail].to_vec();
        self.head = 0;
        self.tail = 0;
        self.line_number += 1;
        Some(line)
    }
}
