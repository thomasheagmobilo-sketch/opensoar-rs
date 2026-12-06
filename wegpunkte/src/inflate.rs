// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Roher Inflate-Strom mit dem Verhalten von zlib `inflate(Z_NO_FLUSH)` (inflateInit2(-15)):
//! gleiche Zustandsfolge, gleiche Fehlergründe, gleiche Stellen, an denen mehr Eingabe oder mehr
//! Ausgabe gebraucht wird (Z_BUF_ERROR bei null Fortschritt). Eigene Fassung, kein Fremdcode.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ret {
    Ok,
    StreamEnd,
    DataError,
    BufError,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Type,
    Stored,
    Copy,
    Table,
    LenLens,
    CodeLens,
    Len,
    LenExt,
    Dist,
    DistExt,
    Match,
    Lit,
    Done,
    Bad,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Codes,
    Lens,
    Dists,
}

/// Kanonischer Huffman-Code wie ihn `inflate_table` zulässt
#[derive(Clone)]
struct Huff {
    count: [u16; 16],
    symbol: Vec<u16>,
    /// wirksame größte Länge (mindestens 1)
    maxlen: usize,
    /// keine Symbole (max == 0)
    none: bool,
    kind: Kind,
}

enum Dec {
    /// Symbol und Länge
    Sym(u16, usize),
    Invalid,
}

impl Huff {
    /// None = `inflate_table` meldet einen Fehler (überbelegt oder unvollständig)
    fn build(lens: &[u8], kind: Kind) -> Option<Huff> {
        let mut count = [0u16; 16];
        for &l in lens {
            count[l as usize] += 1;
        }
        let mut max = 15usize;
        while max >= 1 && count[max] == 0 {
            max -= 1;
        }
        if max == 0 {
            return Some(Huff { count, symbol: Vec::new(), maxlen: 1, none: true, kind });
        }
        let mut left: i32 = 1;
        for &c in &count[1..=15] {
            left <<= 1;
            left -= c as i32;
            if left < 0 {
                return None;
            }
        }
        if left > 0 && (kind == Kind::Codes || max != 1) {
            return None;
        }
        let mut offs = [0u16; 16];
        for len in 1..15 {
            offs[len + 1] = offs[len] + count[len];
        }
        let mut symbol = vec![0u16; lens.len()];
        for (sym, &l) in lens.iter().enumerate() {
            if l != 0 {
                symbol[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
            }
        }
        Some(Huff { count, symbol, maxlen: max, none: false, kind })
    }
}

const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049,
    3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
];

#[derive(Default)]
struct Bitbuf {
    hold: u64,
    bits: u32,
}

impl Bitbuf {
    /// PULLBYTE: false = keine Eingabe mehr
    fn pull(&mut self, input: &[u8], ip: &mut usize) -> bool {
        if *ip >= input.len() {
            return false;
        }
        self.hold |= (input[*ip] as u64) << self.bits;
        *ip += 1;
        self.bits += 8;
        true
    }

    /// NEEDBITS(n)
    fn need(&mut self, n: u32, input: &[u8], ip: &mut usize) -> bool {
        while self.bits < n {
            if !self.pull(input, ip) {
                return false;
            }
        }
        true
    }

    fn peek(&self, n: u32) -> usize {
        (self.hold & ((1u64 << n) - 1)) as usize
    }

    fn drop_bits(&mut self, n: u32) {
        self.hold >>= n;
        self.bits -= n;
    }

    fn take(&mut self, n: u32) -> usize {
        let v = self.peek(n);
        self.drop_bits(n);
        v
    }

    /// Ein Symbol entschlüsseln (ohne die Codebits zu verwerfen, das tut der Aufrufer); es werden nur so viele Bytes gezogen, wie zur Entscheidung nötig sind
    /// (wie die Tabellensuche von zlib). None = mehr Eingabe nötig.
    fn decode(&mut self, h: &Huff, input: &[u8], ip: &mut usize) -> Option<Dec> {
        if h.none {
            if !self.need(1, input, ip) {
                return None;
            }
            return Some(if h.kind == Kind::Codes { Dec::Sym(0, 1) } else { Dec::Invalid });
        }
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..=h.maxlen {
            if !self.need(len as u32, input, ip) {
                return None;
            }
            code |= ((self.hold >> (len - 1)) & 1) as i32;
            let count = h.count[len] as i32;
            if code - count < first {
                let sym = h.symbol[(index + (code - first)) as usize];
                return Some(Dec::Sym(sym, len));
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        // unbelegtes Muster eines unvollständigen Codes: ungültig nach maxlen Bit
        Some(Dec::Invalid)
    }
}

pub struct Inflate {
    mode: Mode,
    last: bool,
    bb: Bitbuf,
    length: usize,
    offset: usize,
    extra: u32,
    nlen: usize,
    ndist: usize,
    ncode: usize,
    have: usize,
    lens: [u8; 320],
    lencode: Option<Huff>,
    distcode: Option<Huff>,
    hist: Vec<u8>,
}

impl Default for Inflate {
    fn default() -> Self {
        Self::new()
    }
}

fn fixed_tables() -> (Huff, Huff) {
    let mut l = [0u8; 288];
    for (i, v) in l.iter_mut().enumerate() {
        *v = if i < 144 {
            8
        } else if i < 256 {
            9
        } else if i < 280 {
            7
        } else {
            8
        };
    }
    let d = [5u8; 32];
    (Huff::build(&l, Kind::Lens).unwrap(), Huff::build(&d, Kind::Dists).unwrap())
}

impl Inflate {
    /// inflateInit2(&strm, -MAX_WBITS)
    pub fn new() -> Self {
        Self {
            mode: Mode::Type,
            last: false,
            bb: Bitbuf::default(),
            length: 0,
            offset: 0,
            extra: 0,
            nlen: 0,
            ndist: 0,
            ncode: 0,
            have: 0,
            lens: [0; 320],
            lencode: None,
            distcode: None,
            hist: Vec::new(),
        }
    }

    fn emit(&mut self, out: &mut [u8], op: &mut usize, b: u8) {
        out[*op] = b;
        *op += 1;
        self.hist.push(b);
        if self.hist.len() > 65536 {
            let cut = self.hist.len() - 32768;
            self.hist.drain(..cut);
        }
    }

    /// inflate(strm, Z_NO_FLUSH): `ip`/`op` sind die Zeiger in Ein- und Ausgabe (next_in/next_out)
    pub fn inflate(&mut self, input: &[u8], ip: &mut usize, out: &mut [u8], op: &mut usize) -> Ret {
        let in0 = *ip;
        let out0 = *op;
        let mut ret = Ret::Ok;
        'main: loop {
            match self.mode {
                Mode::Type => {
                    if self.last {
                        // BYTEBITS(); CHECK -> LENGTH -> DONE (roher Strom)
                        let r = self.bb.bits & 7;
                        self.bb.drop_bits(r);
                        self.mode = Mode::Done;
                        continue;
                    }
                    if !self.bb.need(3, input, ip) {
                        break 'main;
                    }
                    self.last = self.bb.take(1) == 1;
                    match self.bb.take(2) {
                        0 => self.mode = Mode::Stored,
                        1 => {
                            let (l, d) = fixed_tables();
                            self.lencode = Some(l);
                            self.distcode = Some(d);
                            self.mode = Mode::Len;
                        }
                        2 => self.mode = Mode::Table,
                        _ => self.mode = Mode::Bad,
                    }
                }
                Mode::Stored => {
                    let r = self.bb.bits & 7;
                    self.bb.drop_bits(r);
                    if !self.bb.need(32, input, ip) {
                        break 'main;
                    }
                    let h = self.bb.hold;
                    if (h & 0xffff) != ((h >> 16) & 0xffff) ^ 0xffff {
                        self.mode = Mode::Bad;
                        continue;
                    }
                    self.length = (h & 0xffff) as usize;
                    self.bb.hold = 0;
                    self.bb.bits = 0;
                    self.mode = Mode::Copy;
                }
                Mode::Copy => {
                    let mut copy = self.length;
                    if copy != 0 {
                        copy = copy.min(input.len() - *ip).min(out.len() - *op);
                        if copy == 0 {
                            break 'main;
                        }
                        for k in 0..copy {
                            let b = input[*ip + k];
                            self.emit(out, op, b);
                        }
                        *ip += copy;
                        self.length -= copy;
                        continue;
                    }
                    self.mode = Mode::Type;
                }
                Mode::Table => {
                    if !self.bb.need(14, input, ip) {
                        break 'main;
                    }
                    self.nlen = self.bb.take(5) + 257;
                    self.ndist = self.bb.take(5) + 1;
                    self.ncode = self.bb.take(4) + 4;
                    if self.nlen > 286 || self.ndist > 30 {
                        self.mode = Mode::Bad;
                        continue;
                    }
                    self.have = 0;
                    self.mode = Mode::LenLens;
                }
                Mode::LenLens => {
                    while self.have < self.ncode {
                        if !self.bb.need(3, input, ip) {
                            break 'main;
                        }
                        self.lens[ORDER[self.have]] = self.bb.take(3) as u8;
                        self.have += 1;
                    }
                    while self.have < 19 {
                        self.lens[ORDER[self.have]] = 0;
                        self.have += 1;
                    }
                    match Huff::build(&self.lens[..19], Kind::Codes) {
                        None => {
                            self.mode = Mode::Bad;
                            continue;
                        }
                        Some(h) => self.lencode = Some(h),
                    }
                    self.have = 0;
                    self.mode = Mode::CodeLens;
                }
                Mode::CodeLens => {
                    let total = self.nlen + self.ndist;
                    let mut bad = false;
                    while self.have < total {
                        let d = {
                            let h = self.lencode.as_ref().unwrap();
                            match self.bb.decode(h, input, ip) {
                                None => break 'main,
                                Some(d) => d,
                            }
                        };
                        let (val, clen) = match d {
                            Dec::Sym(s, l) => (s, l as u32),
                            Dec::Invalid => (0, 1),
                        };
                        if val < 16 {
                            self.bb.drop_bits(clen);
                            self.lens[self.have] = val as u8;
                            self.have += 1;
                        } else {
                            let (len, copy);
                            if val == 16 {
                                if !self.bb.need(clen + 2, input, ip) {
                                    break 'main;
                                }
                                self.bb.drop_bits(clen);
                                if self.have == 0 {
                                    bad = true;
                                    break;
                                }
                                len = self.lens[self.have - 1];
                                copy = 3 + self.bb.take(2);
                            } else if val == 17 {
                                if !self.bb.need(clen + 3, input, ip) {
                                    break 'main;
                                }
                                self.bb.drop_bits(clen);
                                len = 0;
                                copy = 3 + self.bb.take(3);
                            } else {
                                if !self.bb.need(clen + 7, input, ip) {
                                    break 'main;
                                }
                                self.bb.drop_bits(clen);
                                len = 0;
                                copy = 11 + self.bb.take(7);
                            }
                            if self.have + copy > total {
                                bad = true;
                                break;
                            }
                            for _ in 0..copy {
                                self.lens[self.have] = len;
                                self.have += 1;
                            }
                        }
                    }
                    if bad {
                        self.mode = Mode::Bad;
                        continue;
                    }
                    if self.lens[256] == 0 {
                        self.mode = Mode::Bad;
                        continue;
                    }
                    let l = Huff::build(&self.lens[..self.nlen], Kind::Lens);
                    let l = match l {
                        None => {
                            self.mode = Mode::Bad;
                            continue;
                        }
                        Some(l) => l,
                    };
                    let d = Huff::build(&self.lens[self.nlen..self.nlen + self.ndist], Kind::Dists);
                    let d = match d {
                        None => {
                            self.mode = Mode::Bad;
                            continue;
                        }
                        Some(d) => d,
                    };
                    self.lencode = Some(l);
                    self.distcode = Some(d);
                    self.mode = Mode::Len;
                }
                Mode::Len => {
                    let d = {
                        let h = self.lencode.as_ref().unwrap();
                        match self.bb.decode(h, input, ip) {
                            None => break 'main,
                            Some(d) => d,
                        }
                    };
                    match d {
                        Dec::Invalid => self.mode = Mode::Bad,
                        Dec::Sym(s, l) => {
                            self.bb.drop_bits(l as u32);
                            let s = s as usize;
                            if s < 256 {
                                self.length = s;
                                self.mode = Mode::Lit;
                            } else if s == 256 {
                                self.mode = Mode::Type;
                            } else if s <= 285 {
                                self.length = LBASE[s - 257] as usize;
                                self.extra = LEXT[s - 257] as u32;
                                self.mode = Mode::LenExt;
                            } else {
                                self.mode = Mode::Bad;
                            }
                        }
                    }
                }
                Mode::LenExt => {
                    if self.extra != 0 {
                        if !self.bb.need(self.extra, input, ip) {
                            break 'main;
                        }
                        self.length += self.bb.take(self.extra);
                    }
                    self.mode = Mode::Dist;
                }
                Mode::Dist => {
                    let d = {
                        let h = self.distcode.as_ref().unwrap();
                        match self.bb.decode(h, input, ip) {
                            None => break 'main,
                            Some(d) => d,
                        }
                    };
                    match d {
                        Dec::Invalid => self.mode = Mode::Bad,
                        Dec::Sym(s, l) => {
                            self.bb.drop_bits(l as u32);
                            let s = s as usize;
                            if s >= 30 {
                                self.mode = Mode::Bad;
                            } else {
                                self.offset = DBASE[s] as usize;
                                self.extra = DEXT[s] as u32;
                                self.mode = Mode::DistExt;
                            }
                        }
                    }
                }
                Mode::DistExt => {
                    if self.extra != 0 {
                        if !self.bb.need(self.extra, input, ip) {
                            break 'main;
                        }
                        self.offset += self.bb.take(self.extra);
                    }
                    self.mode = Mode::Match;
                }
                Mode::Match => {
                    if *op >= out.len() {
                        break 'main;
                    }
                    if self.offset > self.hist.len() {
                        self.mode = Mode::Bad;
                        continue;
                    }
                    let mut copy = self.length.min(out.len() - *op);
                    self.length -= copy;
                    while copy > 0 {
                        let b = self.hist[self.hist.len() - self.offset];
                        self.emit(out, op, b);
                        copy -= 1;
                    }
                    if self.length == 0 {
                        self.mode = Mode::Len;
                    }
                }
                Mode::Lit => {
                    if *op >= out.len() {
                        break 'main;
                    }
                    let b = self.length as u8;
                    self.emit(out, op, b);
                    self.mode = Mode::Len;
                }
                Mode::Done => {
                    ret = Ret::StreamEnd;
                    break 'main;
                }
                Mode::Bad => {
                    ret = Ret::DataError;
                    break 'main;
                }
            }
        }
        if ret == Ret::Ok && *ip == in0 && *op == out0 {
            ret = Ret::BufError;
        }
        ret
    }
}
