// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Device/Util/LineSplitter.cpp (PortLineSplitter),
// util/StaticFifoBuffer.hxx (256 Byte) und ReadBufferedLine aus util/TextFile.hxx

const SIZE: usize = 256;

/// StaticFifoBuffer<char, 256>
struct Fifo {
    head: usize,
    tail: usize,
    data: [u8; SIZE],
}

impl Fifo {
    fn shift(&mut self) {
        if self.head == 0 {
            return;
        }
        self.data.copy_within(self.head..self.tail, 0);
        self.tail -= self.head;
        self.head = 0;
    }

    fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }

    fn empty(&self) -> bool {
        self.head == self.tail
    }

    /// Write(): Länge des freien Bereichs hinter dem Ende (der Bereich beginnt bei `tail`)
    fn write(&mut self) -> usize {
        if self.empty() {
            self.clear();
        } else if self.tail == SIZE {
            self.shift();
        }
        SIZE - self.tail
    }
}

/// PortLineSplitter: zerlegt empfangene Bytes in Zeilen und ruft für jede `line_received` auf.
pub struct PortLineSplitter {
    buffer: Fifo,
}

impl Default for PortLineSplitter {
    fn default() -> Self {
        Self::new()
    }
}

impl PortLineSplitter {
    pub fn new() -> Self {
        PortLineSplitter { buffer: Fifo { head: 0, tail: 0, data: [0; SIZE] } }
    }

    /// ReadBufferedLine(): Anfang der Zeile (Index) oder None. Der Terminator (NUL) steht bei '\n' bzw. bei einem '\r' davor.
    fn read_buffered_line(&mut self) -> Option<usize> {
        let b = &mut self.buffer;
        let data = b.head;
        let r = &b.data[b.head..b.tail];
        let nl = r.iter().position(|&c| c == b'\n')?;
        let mut newline = data + nl;
        b.head += nl + 1;
        if newline > data && b.data[newline - 1] == b'\r' {
            newline -= 1;
        }
        b.data[newline] = 0;
        Some(data)
    }

    /// DataReceived(): `line_received` bekommt die Zeile als C-String (bis zum ersten NUL, ohne dieses);
    /// gibt es false zurück, endet DataReceived mit false.
    pub fn data_received(&mut self, s: &[u8], mut line_received: impl FnMut(&[u8]) -> bool) -> bool {
        let mut pos = 0usize;
        loop {
            // alles in einem Durchlauf der do-while-Schleife des Originals
            let room = self.buffer.write();
            if room == 0 {
                // Überlauf: Puffer leeren; "continue" springt zur Bedingung data < end
                self.buffer.clear();
                if pos < s.len() {
                    continue;
                }
                break;
            }
            let nbytes = room.min(s.len() - pos);
            let t = self.buffer.tail;
            self.buffer.data[t..t + nbytes].copy_from_slice(&s[pos..pos + nbytes]);
            pos += nbytes;
            self.buffer.tail += nbytes;

            while let Some(start) = self.read_buffered_line() {
                let d = &mut self.buffer.data;
                // der Terminator (NUL) steht immer im Puffer (siehe read_buffered_line)
                let strlen = d[start..].iter().position(|&c| c == 0).unwrap();
                let mut end = start + strlen;
                // StripRight: Zeichen <= 0x20 am Ende entfernen
                while end > start && d[end - 1] <= 0x20 {
                    end -= 1;
                }
                // SanitiseLine: Steuerzeichen durch ' ' ersetzen
                for c in d[start..end].iter_mut() {
                    if *c < 0x20 {
                        *c = b' ';
                    }
                }
                // Der Rest des Originals (memchr nach NUL in [line,end)) ist wirkungslos: strlen hat vorher
                // am ersten NUL angehalten, in [line,end) liegt also keins.
                if !line_received(&d[start..start + strlen]) {
                    return false;
                }
            }
            if pos >= s.len() {
                break;
            }
        }
        true
    }
}
