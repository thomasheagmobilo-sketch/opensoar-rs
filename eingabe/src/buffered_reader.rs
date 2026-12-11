// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/io/BufferedReader.cxx/.hxx,
// util/DynamicFifoBuffer.hxx, util/ForeignFifoBuffer.hxx, ReadBufferedLine aus util/TextFile.hxx
//
// Liest aus einem Byte-Speicher statt aus einem Reader. Der Reader des Originals liefert pro Read() so viele Bytes,
// wie in den freien Bereich passen (Speicherleser der Prüftreiber); genauso hier.

const MAX_SIZE: usize = 512 * 1024;

pub struct BufferedReader<'a> {
    src: &'a [u8],
    src_pos: usize,
    data: Vec<u8>,
    head: usize,
    tail: usize,
    eof: bool,
    pub line_number: u32,
}

impl<'a> BufferedReader<'a> {
    pub fn new(src: &'a [u8]) -> Self {
        BufferedReader { src, src_pos: 0, data: vec![0; 16384], head: 0, tail: 0, eof: false, line_number: 0 }
    }

    fn write_room(&mut self) -> usize {
        if self.head == self.tail {
            self.head = 0;
            self.tail = 0;
        } else if self.tail == self.data.len() {
            self.data.copy_within(self.head..self.tail, 0);
            self.tail -= self.head;
            self.head = 0;
        }
        self.data.len() - self.tail
    }

    /// Fill(need_more)
    fn fill(&mut self, need_more: bool) -> bool {
        if self.eof {
            return !need_more;
        }
        let mut room = self.write_room();
        if room == 0 {
            if self.data.len() >= MAX_SIZE {
                return !need_more;
            }
            let n = self.data.len() * 2;
            // Grow(): Inhalt nach vorn, neue Kapazität
            let mut nd = vec![0u8; n];
            nd[..self.tail - self.head].copy_from_slice(&self.data[self.head..self.tail]);
            self.data = nd;
            self.tail -= self.head;
            self.head = 0;
            room = self.write_room();
        }
        let nbytes = room.min(self.src.len() - self.src_pos);
        if nbytes == 0 {
            self.eof = true;
            return !need_more;
        }
        self.data[self.tail..self.tail + nbytes].copy_from_slice(&self.src[self.src_pos..self.src_pos + nbytes]);
        self.src_pos += nbytes;
        self.tail += nbytes;
        true
    }

    /// ReadBufferedLine(): Zeile als (Start, Terminator-Position); der Terminator wurde als NUL geschrieben
    fn read_buffered_line(&mut self) -> Option<usize> {
        let data = self.head;
        let nl = self.data[self.head..self.tail].iter().position(|&c| c == b'\n')?;
        let mut newline = data + nl;
        self.head += nl + 1;
        if newline > data && self.data[newline - 1] == b'\r' {
            newline -= 1;
        }
        self.data[newline] = 0;
        Some(data)
    }

    /// ReadLine(): die Zeile als C-String (bis zum ersten NUL, ohne dieses) oder None am Ende
    pub fn read_line(&mut self) -> Option<Vec<u8>> {
        loop {
            if let Some(start) = self.read_buffered_line() {
                self.line_number += 1;
                return Some(cstr(&self.data[start..]));
            }
            if !self.fill(true) {
                break;
            }
        }
        if !self.eof || self.head == self.tail {
            return None;
        }
        // letzte Zeile ohne Zeilenende: terminieren
        if self.write_room() == 0 {
            let n = self.data.len() + 1;
            let mut nd = vec![0u8; n];
            nd[..self.tail - self.head].copy_from_slice(&self.data[self.head..self.tail]);
            self.data = nd;
            self.tail -= self.head;
            self.head = 0;
        }
        self.data[self.tail] = 0;
        let start = self.head;
        let line = cstr(&self.data[start..]);
        self.head = 0;
        self.tail = 0;
        self.line_number += 1;
        Some(line)
    }
}

/// Bytes bis zum ersten NUL
fn cstr(b: &[u8]) -> Vec<u8> {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..n].to_vec()
}
