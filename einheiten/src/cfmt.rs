// SPDX-License-Identifier: GPL-2.0-or-later
// Eigene Arbeit (Welle k6): Nachbau der printf-Familie, soweit src/Formatter sie braucht.

//! `snprintf`-Nachbau (Umwandlungen `%d %i %u %X %f %s %c`, Flags `0 +`, Breite, Genauigkeit
//! auch als `*`). Bewusst KEIN `format!` in den Formattern: Rusts `format!` weicht bei nicht endlichen Werten
//! (`NaN` statt `nan`, `-nan`), bei Vorzeichen von `+nan` und beim Abschneiden auf Puffergröße (byteweise, auch
//! mitten in UTF-8) von C ab. Gleitkomma-Rundung: Rust rundet `{:.N}` exakt auf dem Binärwert (ties-to-even),
//! wie die libc der Zielgeräte; das belegt der Differenztest k6_format byteweise.

/// Argument eines Formats; der Aufrufer wählt den Typ wie der C-Aufruf (int, unsigned, double, char *, char).
/// Bewusst eine Struktur statt einer Aufzählung: die Umwandlung liest genau das Feld, das ihr Buchstabe verlangt
/// (kein Laufzeit-Typtest, kein Panik-Pfad); falscher Typ ist wie in C ein Aufruferfehler.
#[derive(Clone, Copy, Debug)]
pub struct Arg<'a> {
    i: i64,
    u: u64,
    f: f64,
    s: &'a [u8],
}

impl<'a> Arg<'a> {
    const fn new() -> Self {
        Arg { i: 0, u: 0, f: 0.0, s: &[] }
    }
    pub fn i(v: i64) -> Self {
        Arg { i: v, ..Self::new() }
    }
    pub fn u(v: u64) -> Self {
        Arg { u: v, ..Self::new() }
    }
    pub fn f(v: f64) -> Self {
        Arg { f: v, ..Self::new() }
    }
    pub fn s(v: &'a [u8]) -> Self {
        Arg { s: v, ..Self::new() }
    }
    pub fn c(v: u8) -> Self {
        Arg { u: v as u64, ..Self::new() }
    }
}

#[derive(Default, Clone, Copy)]
struct Spec {
    plus: bool,
    zero: bool,
    width: usize,
    prec: Option<usize>,
}

fn pad(out: &mut Vec<u8>, body: &[u8], sign: &[u8], sp: &Spec, zero_ok: bool) {
    let len = sign.len() + body.len();
    let fill = sp.width.saturating_sub(len);
    if sp.zero && zero_ok {
        out.extend_from_slice(sign);
        out.extend(std::iter::repeat_n(b'0', fill));
        out.extend_from_slice(body);
    } else {
        out.extend(std::iter::repeat_n(b' ', fill));
        out.extend_from_slice(sign);
        out.extend_from_slice(body);
    }
}

fn sign_of(neg: bool, sp: &Spec) -> &'static [u8] {
    if neg {
        b"-"
    } else if sp.plus {
        b"+"
    } else {
        b""
    }
}

/// `%f`: nicht endliche Werte als `nan`/`inf` (Vorzeichen nach Vorzeichenbit), nie mit Nullen aufgefüllt.
fn conv_f(out: &mut Vec<u8>, v: f64, sp: &Spec) {
    let neg = v.is_sign_negative();
    let sign = sign_of(neg, sp);
    if v.is_nan() {
        pad(out, b"nan", sign, sp, false);
    } else if v.is_infinite() {
        pad(out, b"inf", sign, sp, false);
    } else {
        let body = format!("{:.*}", sp.prec.unwrap_or(6), v.abs());
        pad(out, body.as_bytes(), sign, sp, true);
    }
}

fn conv_int(out: &mut Vec<u8>, neg: bool, mag: u64, radix: u32, upper: bool, sp: &Spec) {
    let body = if upper { format!("{mag:X}") } else { format!("{mag}") };
    let sign = if radix == 10 { sign_of(neg, sp) } else { b"" };
    pad(out, body.as_bytes(), sign, sp, true);
}

/// `vsnprintf`-Ergebnis ohne NUL, auf `size - 1` Bytes abgeschnitten (`size == 0`: nichts).
pub fn snprintf(fmt: &str, args: &[Arg], size: usize) -> Vec<u8> {
    let mut out = sprintf(fmt, args);
    if out.len() > size.saturating_sub(1) {
        out.truncate(size - 1);
    }
    out
}

/// `sprintf` (unbegrenzt).
pub fn sprintf(fmt: &str, args: &[Arg]) -> Vec<u8> {
    let f = fmt.as_bytes();
    let mut out = Vec::new();
    let mut ai = 0usize;
    let mut i = 0usize;
    while i < f.len() {
        if f[i] != b'%' {
            out.push(f[i]);
            i += 1;
            continue;
        }
        i += 1;
        let mut sp = Spec::default();
        while i < f.len() {
            match f[i] {
                b'+' => sp.plus = true,
                b'0' => sp.zero = true,
                _ => break,
            }
            i += 1;
        }
        while i < f.len() && f[i].is_ascii_digit() {
            sp.width = sp.width * 10 + (f[i] - b'0') as usize;
            i += 1;
        }
        if i < f.len() && f[i] == b'.' {
            i += 1;
            if i < f.len() && f[i] == b'*' {
                let p = args[ai].i;
                sp.prec = if p < 0 { None } else { Some(p as usize) };
                ai += 1;
                i += 1;
            } else {
                let mut p = 0usize; // "%.f": fehlende Ziffern = Genauigkeit 0
                while i < f.len() && f[i].is_ascii_digit() {
                    p = p * 10 + (f[i] - b'0') as usize;
                    i += 1;
                }
                sp.prec = Some(p);
            }
        }
        let conv = f[i];
        i += 1;
        let arg = args[ai];
        ai += 1;
        match conv {
            b'f' => conv_f(&mut out, arg.f, &sp),
            b'd' | b'i' => conv_int(&mut out, arg.i < 0, arg.i.unsigned_abs(), 10, false, &sp),
            b'u' => conv_int(&mut out, false, arg.u, 10, false, &sp),
            b'X' => conv_int(&mut out, false, arg.u, 16, true, &sp),
            b's' => pad(&mut out, arg.s, b"", &sp, false),
            _ => pad(&mut out, &[arg.u as u8], b"", &sp, false),
        }
    }
    out
}

/// `(int)lround(x)`: lround liefert 64 Bit (arm64: Sättigung, NaN = 0), der Zeiger auf int kürzt modulo 2^32.
pub fn iround_c(x: f64) -> i32 {
    (x.round() as i64) as i32
}

/// `lround(x)` als long (64 Bit).
pub fn lround_c(x: f64) -> i64 {
    x.round() as i64
}

/// `(unsigned)(x + 0.5)` (`uround`).
pub fn uround_c(x: f64) -> u32 {
    (x + 0.5) as u32
}

/// Bis zum ersten NUL (strlen-Sicht eines Puffers).
pub fn cstr(b: &[u8]) -> &[u8] {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    &b[..n]
}

/// `snprintf(buf, size, ...)` in einen Puffer: schreibt Ergebnis (auf size-1 gekürzt) und NUL; bei size == 0 nichts.
pub fn snprintf_into(buf: &mut [u8], size: usize, fmt: &str, args: &[Arg]) {
    if size == 0 {
        return;
    }
    let s = snprintf(fmt, args, size);
    buf[..s.len()].copy_from_slice(&s);
    buf[s.len()] = 0;
}
