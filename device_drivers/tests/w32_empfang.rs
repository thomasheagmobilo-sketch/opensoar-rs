// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! w32 (a): binäre Empfänger der Funkgeräte und des Windmessers mit beliebig zerteilten Bytefolgen.

#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use device_drivers::port::{PResult, Port};
use device_drivers::anemoi::AnemoiDevice;
use device_drivers::ar62xx::{crc_bitwise, Ar62xxDevice};
use device_drivers::atr833::{Atr833Device, AtrBuffer, ALLDATA, SETACTIVE, SETSTANDBY};
use device_drivers::krt2::Krt2Device;
use nmea::info::NmeaInfo;

struct Stumm;

impl Port for Stumm {
    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        Ok(src.len())
    }
    fn drain(&mut self) -> bool {
        true
    }
    fn flush(&mut self) {}
    fn get_state_ready(&self) -> bool {
        true
    }
    fn set_baudrate(&mut self, _: u32) {}
    fn get_baudrate(&self) -> u32 {
        9600
    }
    fn stop_rx_thread(&mut self) -> bool {
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        true
    }
    fn read(&mut self, _: &mut [u8]) -> PResult<usize> {
        Ok(0)
    }
    fn wait_read_raw(&mut self, _: i64) -> PResult<()> {
        Err(device_drivers::port::timeout("Timeout"))
    }
}

/// Zerteilt nach dem ersten Byte und meldet, ob sich an den Daten etwas geändert hat.
fn fuettern(d: &[u8], mut f: impl FnMut(&[u8], &mut NmeaInfo)) -> bool {
    let mut info = NmeaInfo::zeroed();
    info.reset();
    let vorher = format!("{info:?}");
    let schritt = d.first().map_or(1, |&b| 1 + b as usize % 97);
    for t in d.chunks(schritt) {
        f(t, &mut info);
    }
    f(d, &mut info);
    format!("{info:?}") != vorher
}

fn krt2(d: &[u8]) -> bool {
    let mut p = Stumm;
    let mut g = Krt2Device::new(&mut p, Default::default());
    fuettern(d, |t, i| {
        g.data_received(t, i);
    })
}
fn atr833(d: &[u8]) -> bool {
    let mut p = Stumm;
    let mut g = Atr833Device::new(&mut p);
    fuettern(d, |t, i| {
        g.data_received(t, i);
    })
}
/// Der Treiber gibt nichts nach außen: gezählt wird, ob die Folge einen Rahmen enthält, den er annimmt.
fn ar62xx(d: &[u8]) -> bool {
    let mut p = Stumm;
    let mut g = Ar62xxDevice::new(&mut p);
    fuettern(d, |t, i| {
        g.data_received(t, i);
    });
    (0..d.len()).any(|a| {
        let r = &d[a..];
        r.len() >= 5 && r[0] == 0xa5 && r[1] == 0x14 && r.get(..r[2] as usize + 5).is_some_and(|r| {
            let crc = u16::from_be_bytes([r[r.len() - 2], r[r.len() - 1]]);
            crc == 0 || crc == crc_bitwise(&r[..r.len() - 2])
        })
    })
}
fn anemoi(d: &[u8]) -> bool {
    let mut g = AnemoiDevice::new();
    fuettern(d, |t, i| {
        g.data_received(t, i);
    })
}

/// Windmesser-Satz: `$`, Kennung, Nutzdaten, CRC-8 (Polynom 7) über alles.
fn windsatz(kennung: u8, nutz: usize) -> Vec<u8> {
    let mut s = vec![0x0a, b'$', kennung];
    s.extend((0..nutz).map(|i| i as u8 + 1));
    let crc = s[1..].iter().fold(0u8, |mut c, &b| {
        c ^= b;
        for _ in 0..8 {
            c = if c & 0x80 != 0 { (c << 1) ^ 7 } else { c << 1 };
        }
        c
    });
    s.push(crc);
    s
}

#[test]
fn w32_empfaenger() {
    let w: &[&str] = &["\u{2}", "\u{0}\u{0}", "\u{14}", "\u{7f}", "U", "R", "r", "$", "\u{1}"];
    // KRT2: Frequenz mit Namen (aktiv, bereit), Tausch
    let u: &[u8] = b"\x0a\x02U\x7b\x19EDXY    \x62";
    let r: &[u8] = b"\x0a\x02R\x76\x05EDDF    \x73\x02C";
    mutator::fuzz("krt2", krt2, &[u, r], w, 300, 5);
    let atr: Vec<Vec<u8>> = [(SETACTIVE, 2), (SETSTANDBY, 2), (ALLDATA, 12)]
        .iter()
        .map(|&(kennung, n)| {
            let mut b = AtrBuffer::new(kennung);
            for i in 0..n {
                b.put(120 + i);
            }
            let mut v = vec![0x0a];
            v.extend(b.finish());
            v
        })
        .collect();
    let atr: Vec<&[u8]> = atr.iter().map(Vec::as_slice).collect();
    mutator::fuzz("atr833", atr833, &atr, w, 300, 5);
    let a5: &[&[u8]] = &[b"\x0a\xa5\x14\x05\x00\x16\x12\x34\x56\x00\x00", b"\x03\xa5\x14\x00\x00\x00\x00"];
    mutator::fuzz("ar62xx", ar62xx, a5, w, 300, 5);
    let wind = [windsatz(b'w', 10), windsatz(b'a', 11), windsatz(b'd', 13)];
    let wind: Vec<&[u8]> = wind.iter().map(Vec::as_slice).collect();
    mutator::fuzz("anemoi", anemoi, &wind, w, 300, 5);
}
