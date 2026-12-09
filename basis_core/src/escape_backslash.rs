// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! util/EscapeBackslash.cpp: `UnescapeBackslash`.
//! Ersetzt `\r`, `\n` und `\\`; jeder andere Backslash bleibt stehen. Der Puffer fasst 2048 Byte,
//! es werden nur Zeichen übernommen, solange weniger als 2045 belegt sind (der Rest wird verworfen).
//! Das Ergebnis ist ein C-String (`strdup`): es endet am ersten NUL.
//! Ein Backslash am Ende liest im Original das Zeichen hinter dem View; mit `std::string` als Quelle ist
//! das der Terminator NUL, der Backslash bleibt also stehen (hier: fehlendes Zeichen = 0).

const LIMIT: usize = 2045;

pub fn unescape_backslash(old: &[u8]) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < old.len() {
        if buf.len() < LIMIT {
            if old[i] == b'\\' {
                let next = old.get(i + 1).copied().unwrap_or(0);
                match next {
                    b'r' => {
                        buf.push(b'\r');
                        i += 1;
                    }
                    b'n' => {
                        buf.push(b'\n');
                        i += 1;
                    }
                    b'\\' => {
                        buf.push(b'\\');
                        i += 1;
                    }
                    _ => buf.push(old[i]),
                }
            } else {
                buf.push(old[i]);
            }
        }
        i += 1;
    }
    if let Some(p) = buf.iter().position(|&c| c == 0) {
        buf.truncate(p);
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ersetzungen() {
        assert_eq!(unescape_backslash(b"a\\nb\\rc\\\\d"), b"a\nb\rc\\d");
        assert_eq!(unescape_backslash(b"x\\t"), b"x\\t");
        assert_eq!(unescape_backslash(b"end\\"), b"end\\");
        assert_eq!(unescape_backslash(b""), b"");
        assert_eq!(unescape_backslash(b"a\0b"), b"a");
    }

    #[test]
    fn grenze() {
        let v = vec![b'a'; 3000];
        assert_eq!(unescape_backslash(&v).len(), 2045);
        // Paar am Rand: Zeichen 2044 belegt -> Paar wird noch aufgenommen (Ergebnis 2045 lang)
        let mut w = vec![b'a'; 2044];
        w.extend_from_slice(b"\\nxyz");
        let r = unescape_backslash(&w);
        assert_eq!(r.len(), 2045);
        assert_eq!(r[2044], b'\n');
    }
}
