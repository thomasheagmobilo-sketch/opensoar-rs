// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: kleiner deterministischer Mutator fuer die Dateileser, nur std. Wird von den Tests `*/tests/w31_fuzz.rs`
//! per `#[path]` eingebunden.
//!
//! Umgebung: `W31_RUNDEN` (Mutanten je Lader), `W31_SAMEN` (Startwert), `W31_DUMP` (Ordner: jede Eingabe vor dem
//! Lauf nach `<name>.bin` schreiben, fuer Abbrueche, die `catch_unwind` nicht faengt).
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::Duration;

const MAX_LEN: usize = 8 * 1024;
const ZEITGRENZE: Duration = Duration::from_secs(10);

pub struct Zufall(u64);

impl Zufall {
    pub fn new(samen: u64) -> Self {
        Zufall(samen.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn naechster(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn bis(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.naechster() % n as u64) as usize }
    }
}

const ZAHLEN: &[&str] = &[
    "0", "1", "-1", "2", "9", "10", "60", "90", "99", "180", "181", "360", "-360", "720", "999", "1000", "32767",
    "32768", "-32768", "65535", "65536", "2147483647", "2147483648", "-2147483648", "4294967295", "4294967296",
    "9223372036854775807", "18446744073709551616", "99999999999999999999", "1e308", "-1e308", "1e-308", "nan", "inf",
    "-inf", "0.0", "-0", ".", "-", "+", "", "00000000000000000000000000000001", "1.5e9999",
];

fn zahl_ersetzen(z: &mut Zufall, d: &mut Vec<u8>) {
    let mut felder = Vec::new();
    let mut i = 0;
    while i < d.len() {
        if d[i].is_ascii_digit() {
            let a = i;
            while i < d.len() && d[i].is_ascii_digit() {
                i += 1;
            }
            felder.push((a, i));
        } else {
            i += 1;
        }
    }
    if felder.is_empty() {
        return;
    }
    let (a, b) = felder[z.bis(felder.len())];
    let neu = ZAHLEN[z.bis(ZAHLEN.len())].bytes().collect::<Vec<_>>();
    d.splice(a..b, neu);
}

fn zeilen(d: &[u8]) -> Vec<Vec<u8>> {
    d.split_inclusive(|&c| c == b'\n').map(<[u8]>::to_vec).collect()
}

pub fn mutiere(z: &mut Zufall, saat: &[&[u8]], woerter: &[&str]) -> Vec<u8> {
    let mut d = saat[z.bis(saat.len())].to_vec();
    let viele = if z.bis(4) == 0 { 8 } else { 3 };
    let schritte = 1 + z.bis(viele);
    for _ in 0..schritte {
        match z.bis(14) {
            0 if !d.is_empty() => {
                let i = z.bis(d.len());
                d[i] ^= 1 << z.bis(8);
            }
            1 if !d.is_empty() => {
                let i = z.bis(d.len());
                d[i] = z.naechster() as u8;
            }
            2 => {
                let i = z.bis(d.len() + 1);
                const S: &[u8] = b"\0\r\n ,;:=\"'<>/\\{}[]*$#.-+eE\x1a\xff\xc3\x80\t|";
                d.insert(i, S[z.bis(S.len())]);
            }
            3 if !d.is_empty() => {
                let a = z.bis(d.len());
                let lang = if z.bis(3) == 0 { 40 } else { 4 };
                let n = 1 + z.bis(lang);
                let b = (a + n).min(d.len());
                d.drain(a..b);
            }
            4 if !d.is_empty() => {
                let a = z.bis(d.len());
                let b = (a + 1 + z.bis(60)).min(d.len());
                let teil = d[a..b].to_vec();
                let mal = if z.bis(8) == 0 { 2 + z.bis(100) } else { 1 };
                let i = z.bis(d.len() + 1);
                d.splice(i..i, teil.repeat(mal));
            }
            5 if !d.is_empty() => d.truncate(z.bis(d.len())),
            6 | 7 => zahl_ersetzen(z, &mut d),
            8 | 9 if !woerter.is_empty() => {
                let w = woerter[z.bis(woerter.len())].bytes().collect::<Vec<_>>();
                let i = z.bis(d.len() + 1);
                let ende = if z.bis(2) == 0 { (i + w.len()).min(d.len()) } else { i };
                d.splice(i..ende, w);
            }
            10 => {
                let mut l = zeilen(&d);
                if !l.is_empty() {
                    let i = z.bis(l.len());
                    match z.bis(3) {
                        0 => {
                            l.remove(i);
                        }
                        1 => {
                            let k = l[i].clone();
                            let j = z.bis(l.len() + 1);
                            l.insert(j, k);
                        }
                        _ => {
                            let j = z.bis(l.len());
                            l.swap(i, j);
                        }
                    }
                    d = l.concat();
                }
            }
            11 => {
                let anderer = saat[z.bis(saat.len())];
                let a = z.bis(d.len() + 1);
                let b = z.bis(anderer.len() + 1);
                d.truncate(a);
                d.extend_from_slice(&anderer[b..]);
            }
            12 => {
                // Feld zwischen Trennzeichen leeren
                let trenner: Vec<usize> =
                    d.iter().enumerate().filter(|(_, c)| b",;= \"\n*:".contains(c)).map(|(i, _)| i).collect();
                if trenner.len() >= 2 {
                    let i = z.bis(trenner.len() - 1);
                    d.drain(trenner[i] + 1..trenner[i + 1]);
                }
            }
            _ => {
                if !d.is_empty() {
                    let i = z.bis(d.len());
                    let c = d[i];
                    let n = if z.bis(6) == 0 { 300 + z.bis(1200) } else { 1 + z.bis(20) };
                    d.splice(i..i, std::iter::repeat_n(c, n));
                }
            }
        }
        d.truncate(MAX_LEN);
    }
    d
}

thread_local! {
    static ORT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn hook_setzen() {
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        let alt = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().name() == Some("w31") {
                let ort = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
                let text = info
                    .payload()
                    .downcast_ref::<&str>()
                    .map(|m| m.to_string())
                    .or_else(|| info.payload().downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                ORT.with(|o| *o.borrow_mut() = format!("{ort} | {text}"));
            } else {
                alt(info);
            }
        }));
    });
}

/// Ergebnis eines Ladeversuchs: `true`, wenn die Eingabe am Parser-Anfang vorbeikam (Daten entstanden).
pub type Ziel = fn(&[u8]) -> bool;

type Antwort = Result<bool, String>;

struct Arbeiter {
    hin: SyncSender<Vec<u8>>,
    zurueck: Receiver<Antwort>,
}

impl Arbeiter {
    fn start(f: Ziel) -> Self {
        let (hin, ein) = sync_channel::<Vec<u8>>(0);
        let (aus, zurueck) = sync_channel::<Antwort>(0);
        std::thread::Builder::new()
            .name("w31".into())
            .stack_size(16 << 20)
            .spawn(move || {
                for d in ein {
                    let r = catch_unwind(AssertUnwindSafe(|| f(&d)))
                        .map_err(|_| ORT.with(|o| o.borrow().clone()));
                    if aus.send(r).is_err() {
                        break;
                    }
                }
            })
            .expect("Faden");
        Arbeiter { hin, zurueck }
    }

    /// `None`: Zeitgrenze ueberschritten.
    fn lauf(&self, d: &[u8]) -> Option<Antwort> {
        self.hin.send(d.to_vec()).expect("Arbeiter weg");
        self.zurueck.recv_timeout(ZEITGRENZE).ok()
    }
}

fn schluessel(meldung: &str) -> String {
    meldung.split(" | ").next().unwrap_or("").to_string()
}

/// Verkleinert die Eingabe, solange die Panik an derselben Stelle bleibt.
fn verkleinere(a: &Arbeiter, mut d: Vec<u8>, ort: &str) -> Vec<u8> {
    let gleich = |k: &[u8]| matches!(a.lauf(k), Some(Err(m)) if schluessel(&m) == ort);
    let mut versuche = 0;
    // erst ganze Zeilen, dann Bloecke
    let mut i = 0;
    loop {
        let l = zeilen(&d);
        if i >= l.len() || versuche > 3000 {
            break;
        }
        let mut k = l.clone();
        k.remove(i);
        let k = k.concat();
        versuche += 1;
        if gleich(&k) {
            d = k;
        } else {
            i += 1;
        }
    }
    let mut n = d.len() / 2;
    while n > 0 && versuche < 6000 {
        let mut i = 0;
        while i + n <= d.len() && versuche < 6000 {
            let mut k = d.clone();
            k.drain(i..i + n);
            versuche += 1;
            if gleich(&k) {
                d = k;
            } else {
                i += n;
            }
        }
        n /= 2;
    }
    d
}

pub fn umgebung(name: &str, sonst: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(sonst)
}

/// Laesst `runden` Mutanten (und alle Saaten) durch `f` laufen und schlaegt bei Panik oder Haenger fehl.
/// `mindest_prozent`: so viele Mutanten muessen am Parser-Anfang vorbeikommen.
pub fn fuzz(name: &str, f: Ziel, saat: &[&[u8]], woerter: &[&str], runden: u64, mindest_prozent: u64) {
    hook_setzen();
    let runden = umgebung("W31_RUNDEN", runden);
    let mut z = Zufall::new(umgebung("W31_SAMEN", 31) ^ name.bytes().fold(0u64, |h, c| h.wrapping_mul(131) + c as u64));
    let dump = std::env::var("W31_DUMP").ok();
    let mut a = Arbeiter::start(f);
    for (i, s) in saat.iter().enumerate() {
        match a.lauf(s) {
            Some(Ok(true)) => {}
            r => panic!("{name}: Saat {i} wird nicht angenommen: {r:?}"),
        }
    }
    let mut funde: BTreeMap<String, (String, Vec<u8>, u64)> = BTreeMap::new();
    let mut angenommen = 0;
    for _ in 0..runden {
        let d = mutiere(&mut z, saat, woerter);
        if let Some(o) = &dump {
            let _ = std::fs::write(format!("{o}/{name}.bin"), &d);
        }
        match a.lauf(&d) {
            Some(Ok(true)) => angenommen += 1,
            Some(Ok(false)) => {}
            Some(Err(m)) => {
                if !funde.contains_key(&schluessel(&m)) {
                    eprintln!("w31 neu {name}: {m} ({} Byte)", d.len());
                }
                let e = funde.entry(schluessel(&m)).or_insert_with(|| (m.clone(), d.clone(), 0));
                e.2 += 1;
                if d.len() < e.1.len() {
                    e.1 = d;
                }
            }
            None => {
                // Der haengende Faden laesst sich nicht beenden: Eingabe melden und diesen Lader abbrechen.
                eprintln!("w31 neu {name}: HAENGER ({} Byte): \"{}\"", d.len(), d.escape_ascii());
                funde.insert(format!("HAENGER {name}"), ("Zeitgrenze".into(), d.clone(), 1));
                a = Arbeiter::start(f);
                break;
            }
        }
    }
    eprintln!("w31 {name}: {runden} Mutanten, {angenommen} angenommen, {} Fundstellen", funde.len());
    if funde.is_empty() {
        assert!(angenommen * 100 >= runden * mindest_prozent, "{name}: nur {angenommen} von {runden} angenommen");
        return;
    }
    for (ort, (m, d, n)) in &funde {
        let klein = if ort.starts_with("HAENGER") { d.clone() } else { verkleinere(&a, d.clone(), ort) };
        eprintln!("w31 FUND {name} ({n}x): {m}\n     Eingabe ({} Byte): \"{}\"", klein.len(), klein.escape_ascii());
    }
    panic!("{name}: {} Fundstellen", funde.len());
}
