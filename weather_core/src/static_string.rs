// SPDX-License-Identifier: BSD-2-Clause (Original: util/StaticString.hxx, Max Kellermann)
// Übersetzt aus OpenSoar/XCSoar

//! util/StaticString.hxx (nur der benutzte Teil) mit CopyString (StringUtil.cpp) und CopyASCII (ASCII.cxx).
//! Der Puffer hat feste Größe `N`; `c_str()` endet am ersten NUL-Byte. Anders als das Original (Puffer
//! uninitialisiert) beginnt der Puffer hier mit Nullen.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticString<const N: usize> {
    buf: [u8; N],
}

impl<const N: usize> StaticString<N> {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub const fn new() -> Self {
        Self { buf: [0; N] }
    }

    pub const fn capacity(&self) -> usize {
        N
    }

    /// empty(): front() == NUL
    pub fn is_empty(&self) -> bool {
        self.buf[0] == 0
    }

    /// clear()
    pub fn clear(&mut self) {
        self.buf[0] = 0;
    }

    /// c_str() bis zum ersten NUL
    pub fn c_str(&self) -> &[u8] {
        let n = self.buf.iter().position(|&b| b == 0).unwrap_or(N);
        &self.buf[..n]
    }

    /// length()
    pub fn length(&self) -> usize {
        self.c_str().len()
    }

    /// CopyString(dest, dest_size, src): kürzt auf dest_size-1 Bytes, hängt NUL an
    fn copy_string(dest: &mut [u8], src: &[u8]) {
        let dest_size = dest.len();
        let src = if src.len() >= dest_size { &src[..dest_size - 1] } else { src };
        dest[..src.len()].copy_from_slice(src);
        dest[src.len()] = 0;
    }

    /// assign(string_view)
    pub fn assign(&mut self, value: &[u8]) {
        Self::copy_string(&mut self.buf, value);
    }

    /// append(string_view)
    pub fn append(&mut self, value: &[u8]) {
        let len = self.length();
        Self::copy_string(&mut self.buf[len..], value);
    }

    /// SetASCII(src): verwirft Nicht-ASCII-Bytes, kürzt auf N-1 Bytes
    pub fn set_ascii(&mut self, src: &[u8]) {
        let dest_size = N - 1;
        let mut n = 0;
        for &ch in src {
            if ch >= 0x80 {
                continue;
            }
            if n == dest_size {
                break;
            }
            self.buf[n] = ch;
            n += 1;
        }
        self.buf[n] = 0;
    }

    /// Format(fmt, ...): snprintf in den Puffer; `text` ist das schon formatierte Ergebnis
    /// (Kürzung auf N-1 Bytes wie snprintf)
    pub fn format(&mut self, text: &[u8]) {
        Self::copy_string(&mut self.buf, text);
    }

    /// AppendFormat(fmt, ...): snprintf hinter den bisherigen Text
    pub fn append_format(&mut self, text: &[u8]) {
        let l = self.length();
        Self::copy_string(&mut self.buf[l..], text);
    }
}
