// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von util/MD5.hpp / util/MD5.cpp (Variante mit eigenem
//! Startzustand und der XCSoar-Konstantentabelle k[]).

pub const DIGEST_LENGTH: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

const K: [u32; 64] = [
    3614090360, 3905402710, 606105819, 3250441966, 4118548399, 1200080426, 2821735955, 4249261313,
    1770035416, 2336552879, 4294925233, 2304563134, 1804603682, 4254626195, 2792965006, 1236535329,
    4129170786, 3225465664, 643717713, 3921069994, 3593408605, 38016083, 3634488961, 3889429448,
    568446438, 3275163606, 4107603335, 1163531501, 2850285829, 4243563512, 1735328473, 2368359562,
    4294588738, 2272392833, 1839030562, 4259657740, 2763975236, 1272893353, 4139469664, 3200236656,
    681279174, 3936430074, 3572445317, 76029189, 3654602809, 3873151461, 530742520, 3299628645,
    4096336452, 1126891415, 2878612391, 4237533241, 1700485571, 2399980690, 4293915773, 2240044497,
    1873313359, 4264355552, 2734768916, 1309151649, 4149444226, 3174756917, 718787259, 3951481745,
];

const R: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9,
    14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15,
    21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

pub const MD5_START: State = State { a: 0x67452301, b: 0xefcdab89, c: 0x98badcfe, d: 0x10325476 };

#[allow(clippy::manual_rotate)] // bitgleich zu C++: Ausdruck wie Original
const fn leftrotate(x: u32, c: u32) -> u32 {
    (x << c) | (x >> (32 - c))
}

#[derive(Clone, Debug)]
pub struct Md5 {
    buff512bits: [u8; 64],
    state: State,
    message_length: u64,
}

impl Md5 {
    /// Entspricht `Initialise(const State&)` (im C++ ohne Konstruktor).
    pub fn with_state(state: State) -> Self {
        Self { buff512bits: [0; 64], state, message_length: 0 }
    }

    /// `Initialise()` mit dem Standard-Schlüssel.
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self::with_state(MD5_START)
    }

    pub fn initialise(&mut self, state: State) {
        self.state = state;
        self.message_length = 0;
    }

    pub fn append(&mut self, ch: u8) {
        let mut position = (self.message_length as u32 as usize) % self.buff512bits.len();
        self.message_length = self.message_length.wrapping_add(1);
        self.buff512bits[position] = ch;
        position += 1;
        if position == self.buff512bits.len() {
            self.process512();
        }
    }

    pub fn append_slice(&mut self, src: &[u8]) {
        for &i in src {
            self.append(i);
        }
    }

    pub fn finalize(&mut self) {
        let buffer_left_over = (self.message_length % 64) as usize;

        if buffer_left_over < 64 - 8 {
            self.buff512bits[buffer_left_over] = 0x80;
            for b in &mut self.buff512bits[buffer_left_over + 1..] {
                *b = 0;
            }
        } else {
            self.buff512bits[buffer_left_over] = 0x80;
            for b in &mut self.buff512bits[buffer_left_over + 1..] {
                *b = 0;
            }
            self.process512();
            for b in &mut self.buff512bits {
                *b = 0;
            }
        }

        let bits = self.message_length.wrapping_mul(8);
        self.buff512bits[56..64].copy_from_slice(&bits.to_le_bytes());
        self.process512();
    }

    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn process512(&mut self) {
        let mut w = [0u32; 16];
        for j in 0..16 {
            w[j] = u32::from_le_bytes([
                self.buff512bits[4 * j],
                self.buff512bits[4 * j + 1],
                self.buff512bits[4 * j + 2],
                self.buff512bits[4 * j + 3],
            ]);
        }

        let (mut a, mut b, mut c, mut d) =
            (self.state.a, self.state.b, self.state.c, self.state.d);

        for i in 0..64usize {
            let f: u32;
            let g: usize;
            if i <= 15 {
                f = (b & c) | ((!b) & d);
                g = i;
            } else if i <= 31 {
                f = (d & b) | ((!d) & c);
                g = (5 * i + 1) % 16;
            } else if i <= 47 {
                f = b ^ c ^ d;
                g = (3 * i + 5) % 16;
            } else {
                f = c ^ (b | (!d));
                g = (7 * i) % 16;
            }

            let temp = d;
            d = c;
            c = b;
            b = b.wrapping_add(leftrotate(
                a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(w[g]),
                R[i],
            ));
            a = temp;
        }

        self.state.a = self.state.a.wrapping_add(a);
        self.state.b = self.state.b.wrapping_add(b);
        self.state.c = self.state.c.wrapping_add(c);
        self.state.d = self.state.d.wrapping_add(d);
    }

    /// `GetDigest`: 32 Hex-Zeichen (ohne Terminator).
    pub fn get_digest(&self) -> String {
        format!(
            "{:08x}{:08x}{:08x}{:08x}",
            self.state.a.swap_bytes(),
            self.state.b.swap_bytes(),
            self.state.c.swap_bytes(),
            self.state.d.swap_bytes()
        )
    }
}

