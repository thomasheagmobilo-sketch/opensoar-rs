// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/grecord.h/.cpp: G-Record (Base64-Variante) in einen Byte-Puffer.

const BASE64TAB: &[u8; 64] = b"0123456789@ABCDEFGHIJKLMNOPQRSTUVWXYZ`abcdefghijklmnopqrstuvwxyz";

fn byte_bas64(b: &[u8; 3]) -> [u8; 4] {
    [
        BASE64TAB[(b[0] >> 2) as usize],
        BASE64TAB[(((b[0] & 0x03) << 4) | (b[1] >> 4)) as usize],
        BASE64TAB[(((b[1] & 0x0f) << 2) | (b[2] >> 6)) as usize],
        BASE64TAB[(b[2] & 0x3f) as usize],
    ]
}

pub struct Grecord<'a> {
    grecord: Vec<u8>,
    tricnt: usize,
    gcnt: i32,
    ba: [u8; 3],
    ausgabe: &'a mut Vec<u8>,
}

impl<'a> Grecord<'a> {
    pub fn new(ausgabe: &'a mut Vec<u8>) -> Self {
        Self { grecord: Vec::new(), tricnt: 0, gcnt: 0, ba: [0xff; 3], ausgabe }
    }

    pub fn update(&mut self, b: u8) {
        self.ba[self.tricnt] = b;
        self.tricnt += 1;
        if self.tricnt == 3 {
            self.tricnt = 0;
            self.grecord.extend_from_slice(&byte_bas64(&self.ba));
            self.ba = [0xff; 3];
            self.gcnt += 1;
            if self.gcnt == 18 {
                self.gcnt = 0;
                self.ausgabe.push(b'G');
                self.ausgabe.extend_from_slice(&self.grecord);
                self.ausgabe.push(b'\n');
                self.grecord.clear();
            }
        }
    }

    /// finish: hängt auch bei tricnt == 0, gcnt > 0 einen Block aus 0xff an (Original-Verhalten).
    pub fn finish(&mut self) {
        if self.tricnt != 0 || self.gcnt != 0 {
            self.grecord.extend_from_slice(&byte_bas64(&self.ba));
            self.ausgabe.push(b'G');
            self.ausgabe.extend_from_slice(&self.grecord);
            self.ausgabe.push(b'\n');
        }
    }
}

pub fn print_g_record(datei: &mut Vec<u8>, puffer: &[u8], puflen: usize) {
    let mut g1 = Grecord::new(datei);
    for &b in &puffer[..puflen] {
        g1.update(b);
    }
    g1.finish();
}
