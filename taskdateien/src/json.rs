// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Strenger JSON-Leser mit dem Verhalten von `boost::json::stream_parser` in der Voreinstellung
//! (`json/Parse.cxx`: Datei in 4096-Byte-Stuecken, am Ende `release()`):
//! maximale Tiefe 32, keine Kommentare, kein Komma am Ende, kein ungueltiges UTF-8/UTF-16,
//! Zahlen als int64, uint64 oder double (der Wert eines double wird nie gelesen, nur die Art).
//! Zeichen nach dem Dokument ausser Leerraum sind ein Fehler ("extra data").

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int64(i64),
    UInt64(u64),
    Double,
    Str(Vec<u8>),
    Array(Vec<Value>),
    /// Schluessel in Lesereihenfolge; spaetere gleiche Schluessel ersetzen frühere (siehe `get`)
    Object(Vec<(Vec<u8>, Value)>),
}

/// Schluessel-Liste eines Objekts
pub type Members = [(Vec<u8>, Value)];

/// `object::at` / `if_contains` (spaetere gleiche Schluessel ersetzen fruehere)
pub fn lookup<'a>(o: &'a Members, key: &[u8]) -> Option<&'a Value> {
    o.iter().rev().find(|(k, _)| k.as_slice() == key).map(|(_, x)| x)
}

const MAX_DEPTH: usize = 32;

struct P<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}

fn is_ws(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\n' || c == b'\r'
}

impl P<'_> {
    fn ws(&mut self) {
        while self.i < self.b.len() && is_ws(self.b[self.i]) {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn lit(&mut self, s: &[u8]) -> Result<(), ()> {
        if self.b.len() >= self.i + s.len() && &self.b[self.i..self.i + s.len()] == s {
            self.i += s.len();
            Ok(())
        } else {
            Err(())
        }
    }

    fn value(&mut self) -> Result<Value, ()> {
        match self.peek().ok_or(())? {
            b'n' => self.lit(b"null").map(|_| Value::Null),
            b't' => self.lit(b"true").map(|_| Value::Bool(true)),
            b'f' => self.lit(b"false").map(|_| Value::Bool(false)),
            b'"' => self.string().map(Value::Str),
            b'[' => self.array(),
            b'{' => self.object(),
            b'-' | b'0'..=b'9' => self.number(),
            _ => Err(()),
        }
    }

    fn digits(&mut self) -> usize {
        let s = self.i;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        self.i - s
    }

    fn number(&mut self) -> Result<Value, ()> {
        let start = self.i;
        let neg = self.peek() == Some(b'-');
        if neg {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(()),
        }
        let int_end = self.i;
        let mut is_double = false;
        if self.peek() == Some(b'.') {
            self.i += 1;
            if self.digits() == 0 {
                return Err(());
            }
            is_double = true;
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            self.i += 1;
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                self.i += 1;
            }
            if self.digits() == 0 {
                return Err(());
            }
            is_double = true;
        }
        if is_double {
            return Ok(Value::Double);
        }
        let digits = &self.b[start + neg as usize..int_end];
        let mut m: u128 = 0;
        for &c in digits {
            m = m * 10 + (c - b'0') as u128;
            if m > u64::MAX as u128 + 1 {
                return Ok(Value::Double);
            }
        }
        if neg {
            if m <= i64::MAX as u128 + 1 {
                Ok(Value::Int64((m as u64).wrapping_neg() as i64))
            } else {
                Ok(Value::Double)
            }
        } else if m <= i64::MAX as u128 {
            Ok(Value::Int64(m as i64))
        } else if m <= u64::MAX as u128 {
            Ok(Value::UInt64(m as u64))
        } else {
            Ok(Value::Double)
        }
    }

    fn hex4(&mut self) -> Result<u32, ()> {
        let mut v = 0u32;
        for _ in 0..4 {
            let c = self.peek().ok_or(())?;
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => return Err(()),
            };
            v = (v << 4) | d as u32;
            self.i += 1;
        }
        Ok(v)
    }

    fn push_utf8(out: &mut Vec<u8>, cp: u32) {
        let mut buf = [0u8; 4];
        let c = char::from_u32(cp).unwrap_or('\u{fffd}');
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }

    fn string(&mut self) -> Result<Vec<u8>, ()> {
        self.i += 1; // Anfuehrungszeichen
        let mut out = Vec::new();
        loop {
            let c = self.peek().ok_or(())?;
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.i += 1;
                    let e = self.peek().ok_or(())?;
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(10),
                        b'r' => out.push(13),
                        b't' => out.push(9),
                        b'u' => {
                            let u1 = self.hex4()?;
                            if !(0xd800..=0xdfff).contains(&u1) {
                                Self::push_utf8(&mut out, u1);
                            } else if u1 > 0xdbff {
                                return Err(());
                            } else {
                                if self.peek() != Some(b'\\') {
                                    return Err(());
                                }
                                self.i += 1;
                                if self.peek() != Some(b'u') {
                                    return Err(());
                                }
                                self.i += 1;
                                let u2 = self.hex4()?;
                                if !(0xdc00..=0xdfff).contains(&u2) {
                                    return Err(());
                                }
                                Self::push_utf8(&mut out, ((u1 - 0xd800) << 10) + (u2 - 0xdc00) + 0x10000);
                            }
                        }
                        _ => return Err(()),
                    }
                }
                0..=0x1f => return Err(()),
                0x20..=0x7f => {
                    out.push(c);
                    self.i += 1;
                }
                _ => {
                    // UTF-8-Folge pruefen
                    let n = match c {
                        0xc2..=0xdf => 2,
                        0xe0..=0xef => 3,
                        0xf0..=0xf4 => 4,
                        _ => return Err(()),
                    };
                    if self.i + n > self.b.len() || std::str::from_utf8(&self.b[self.i..self.i + n]).is_err() {
                        return Err(());
                    }
                    out.extend_from_slice(&self.b[self.i..self.i + n]);
                    self.i += n;
                }
            }
        }
    }

    fn enter(&mut self) -> Result<(), ()> {
        if self.depth == 0 {
            return Err(());
        }
        self.depth -= 1;
        Ok(())
    }

    fn array(&mut self) -> Result<Value, ()> {
        self.enter()?;
        self.i += 1;
        let mut v = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            self.depth += 1;
            return Ok(Value::Array(v));
        }
        loop {
            self.ws();
            v.push(self.value()?);
            self.ws();
            match self.peek().ok_or(())? {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    self.depth += 1;
                    return Ok(Value::Array(v));
                }
                _ => return Err(()),
            }
        }
    }

    fn object(&mut self) -> Result<Value, ()> {
        self.enter()?;
        self.i += 1;
        let mut v: Vec<(Vec<u8>, Value)> = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            self.depth += 1;
            return Ok(Value::Object(v));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(());
            }
            let k = self.string()?;
            self.ws();
            if self.peek() != Some(b':') {
                return Err(());
            }
            self.i += 1;
            self.ws();
            let x = self.value()?;
            v.push((k, x));
            self.ws();
            match self.peek().ok_or(())? {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    self.depth += 1;
                    return Ok(Value::Object(v));
                }
                _ => return Err(()),
            }
        }
    }
}

/// Fehler von `Json::Parse` (`system_error`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseFehler;

/// `Json::Parse`: ganze Datei als ein Dokument; `Err` = `system_error`
pub fn parse(bytes: &[u8]) -> Result<Value, ParseFehler> {
    let mut p = P { b: bytes, i: 0, depth: MAX_DEPTH };
    p.ws();
    let v = p.value().map_err(|()| ParseFehler)?;
    p.ws();
    if p.i != bytes.len() {
        return Err(ParseFehler);
    }
    Ok(v)
}
