// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_klang (Rust-Seite); Format siehe vergleich/drv_k8_klang.cpp.
use klang::audio_algorithms::{
    byte_swap_and_lower_volume, byte_swap_and_mix_pcm, clip, lower_volume, mix_pcm, upmix_mono_pcm,
};
use klang::pcm_buffer_data_source::PcmBufferDataSource;
use klang::pcm_mixer::{PcmMixer, PcmPlayer};
use klang::pcm_mixer_data_source::{PcmMixerDataSource, SharedSource};
use klang::pcm_synthesiser::{PcmDataSource, PcmSynthesiser};
use klang::settings::SoundSettings;
use klang::tone_synthesiser::ToneSynthesiser;
use klang::vario_synthesiser::VarioSynthesiser;
use klang::volume_controller::VolumeController;
use std::cell::{Cell, RefCell};
use std::fmt::Write as _;
use std::io::{BufRead, Write};
use std::rc::Rc;

struct ScriptSrc {
    be: bool,
    sr: u32,
    d: Vec<i16>,
    pos: usize,
}

impl PcmDataSource for ScriptSrc {
    fn is_big_endian(&self) -> bool {
        self.be
    }
    fn sample_rate(&self) -> u32 {
        self.sr
    }
    fn get_data(&mut self, buf: &mut [i16], n: usize) -> usize {
        let c = n.min(self.d.len() - self.pos);
        buf[..c].copy_from_slice(&self.d[self.pos..self.pos + c]);
        self.pos += c;
        c
    }
}

struct FakePlayer {
    res: Rc<Cell<bool>>,
    calls: Rc<Cell<u32>>,
}

impl PcmPlayer for FakePlayer {
    fn start(&mut self, _source: &mut PcmMixerDataSource) -> bool {
        self.calls.set(self.calls.get() + 1);
        self.res.get()
    }
    fn stop(&mut self) {}
}

fn x(s: &str) -> u64 {
    if s.is_empty() { 0 } else { u64::from_str_radix(s, 16).unwrap_or(0) }
}
fn h(s: &str) -> f64 {
    f64::from_bits(x(s))
}
fn hexs(s: &str) -> Vec<i16> {
    let mut v = Vec::new();
    if s == "-" {
        return v;
    }
    let mut i = 0;
    while i + 4 <= s.len() {
        v.push(u16::from_str_radix(&s[i..i + 4], 16).unwrap_or(0) as i16);
        i += 4;
    }
    v
}
fn ps(o: &mut String, p: &[i16]) {
    if p.is_empty() {
        o.push('-');
        return;
    }
    for v in p {
        let _ = write!(o, "{:04x}", *v as u16);
    }
}
fn ph(o: &mut String, p: &[i16]) {
    let mut hh: u64 = 1469598103934665603;
    for v in p {
        let u = *v as u16;
        hh ^= (u & 0xff) as u64;
        hh = hh.wrapping_mul(1099511628211);
        hh ^= (u >> 8) as u64;
        hh = hh.wrapping_mul(1099511628211);
    }
    let _ = write!(o, "{:x} {:016x} ", p.len(), hh);
    for (i, v) in p.iter().take(4).enumerate() {
        let _ = write!(o, "{}{:04x}", if i > 0 { "," } else { "" }, *v as u16);
    }
    if p.is_empty() {
        o.push('-');
    }
}

struct Src {
    d: SharedSource,
    tone: Option<Rc<RefCell<ToneSynthesiser>>>,
    buf: Option<Rc<RefCell<PcmBufferDataSource>>>,
}

fn st(o: &mut String, v: &VarioSynthesiser) {
    let (ac, sc, ar, sr) = v.counts();
    let _ = write!(o, "{:x}:{:x}:{:x}:{:x}:{:x}:{:x}", ac, sc, ar, sr, v.tone().increment(), v.tone().angle());
}

fn bits(srcs: &[Option<Src>], md: &PcmMixerDataSource) -> u32 {
    let mut b = 0;
    for (s, sr) in srcs.iter().enumerate() {
        if let Some(sr) = sr
            && md.has_source(&sr.d)
        {
            b |= 1 << s;
        }
    }
    b
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut o = String::new();
        let mut tone: Option<ToneSynthesiser> = None;
        let mut vario: Option<VarioSynthesiser> = None;
        let mut src: [Option<Src>; 4] = [None, None, None, None];
        let mut md: Option<PcmMixerDataSource> = None;
        let mut mx: Option<PcmMixer> = None;
        let fres = Rc::new(Cell::new(true));
        let fcalls = Rc::new(Cell::new(0u32));
        let mut buf = [0i16; 4096];
        for opfull in line.split_whitespace() {
            let mut parts = opfull.split(':');
            let op = parts.next().unwrap_or("");
            let a: Vec<&str> = parts.collect();
            let arg = |i: usize| -> &str { a.get(i).copied().unwrap_or("") };
            match op {
                "tn" => {
                    tone = Some(ToneSynthesiser::new(x(arg(0)) as u32));
                    o.push('-');
                }
                "tv" => {
                    tone.as_mut().unwrap().set_volume(x(arg(0)) as u32);
                    o.push('-');
                }
                "tt" => {
                    let t = tone.as_mut().unwrap();
                    t.set_tone(x(arg(0)) as u32);
                    let _ = write!(o, "{:x}", t.increment());
                }
                "ts" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let t = tone.as_mut().unwrap();
                    t.synthesise(&mut buf[..n]);
                    ph(&mut o, &buf[..n]);
                    let _ = write!(o, " {:x}", t.angle());
                }
                "tz" => {
                    let _ = write!(o, "{:x}", tone.as_ref().unwrap().to_zero());
                }
                "tr" => {
                    let t = tone.as_mut().unwrap();
                    t.restart();
                    let _ = write!(o, "{:x}", t.angle());
                }
                "tg" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let t = tone.as_mut().unwrap();
                    let c = t.get_data(&mut buf, n);
                    let _ = write!(o, "{:x} ", c);
                    ph(&mut o, &buf[..n]);
                    let _ = write!(o, " {}", t.is_big_endian() as i32);
                }
                "vn" => {
                    vario = Some(VarioSynthesiser::new(x(arg(0)) as u32));
                    o.push('-');
                }
                "vv" => {
                    let v = vario.as_mut().unwrap();
                    v.set_vario(h(arg(0)));
                    st(&mut o, v);
                }
                "vs" => {
                    let v = vario.as_mut().unwrap();
                    v.set_silence();
                    st(&mut o, v);
                }
                "vd" => {
                    vario.as_mut().unwrap().set_dead_band(x(arg(0)) != 0);
                    o.push('-');
                }
                "vf" => {
                    vario.as_mut().unwrap().set_frequencies(x(arg(0)) as u32, x(arg(1)) as u32, x(arg(2)) as u32);
                    o.push('-');
                }
                "vp" => {
                    vario.as_mut().unwrap().set_periods(x(arg(0)) as u32, x(arg(1)) as u32);
                    o.push('-');
                }
                "vr" => {
                    let v = vario.as_mut().unwrap();
                    v.set_dead_band_range(h(arg(0)), h(arg(1)));
                    let (mn, mxd) = v.dead_band();
                    let _ = write!(o, "{}:{}", mn, mxd);
                }
                "vl" => {
                    vario.as_mut().unwrap().set_volume(x(arg(0)) as u32);
                    o.push('-');
                }
                "vy" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let v = vario.as_mut().unwrap();
                    v.synthesise(&mut buf[..n]);
                    ph(&mut o, &buf[..n]);
                    o.push(' ');
                    st(&mut o, v);
                }
                "vg" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let v = vario.as_mut().unwrap();
                    let c = v.get_data(&mut buf, n);
                    let _ = write!(o, "{:x} ", c);
                    ph(&mut o, &buf[..n]);
                    let _ = write!(o, " {} {}", v.is_big_endian() as i32, v.sample_rate());
                }
                "ac" => {
                    let _ = write!(o, "{:04x}", clip(x(arg(0)) as u32 as i32) as u16);
                }
                "am" | "abm" => {
                    let vol = x(arg(0)) as u32;
                    let mut d = hexs(arg(1));
                    let s = hexs(arg(2));
                    let n = d.len().min(s.len());
                    if op == "am" {
                        mix_pcm(&mut d, &s, n, vol);
                    } else {
                        byte_swap_and_mix_pcm(&mut d, &s, n, vol);
                    }
                    ps(&mut o, &d);
                }
                "al" | "abl" => {
                    let vol = x(arg(0)) as u32;
                    let mut d = hexs(arg(1));
                    let n = d.len();
                    if op == "al" {
                        lower_volume(&mut d, n, vol);
                    } else {
                        byte_swap_and_lower_volume(&mut d, n, vol);
                    }
                    ps(&mut o, &d);
                }
                "au" => {
                    let ch = x(arg(0)) as usize;
                    let mut d = hexs(arg(1));
                    let nm = d.len();
                    d.resize(nm * ch + 8, 0x7777);
                    upmix_mono_pcm(&mut d, nm, ch);
                    ps(&mut o, &d);
                }
                "sk" => {
                    let id = x(arg(0)) as usize;
                    let s = Rc::new(RefCell::new(ScriptSrc { be: x(arg(1)) != 0, sr: x(arg(2)) as u32, d: hexs(arg(3)), pos: 0 }));
                    src[id] = Some(Src { d: s, tone: None, buf: None });
                    o.push('-');
                }
                "st" => {
                    let id = x(arg(0)) as usize;
                    let mut t = ToneSynthesiser::new(x(arg(1)) as u32);
                    t.set_tone(x(arg(2)) as u32);
                    t.set_volume(x(arg(3)) as u32);
                    let t = Rc::new(RefCell::new(t));
                    src[id] = Some(Src { d: t.clone(), tone: Some(t), buf: None });
                    o.push('-');
                }
                "sb" => {
                    let id = x(arg(0)) as usize;
                    let b = Rc::new(RefCell::new(PcmBufferDataSource::default()));
                    src[id] = Some(Src { d: b.clone(), tone: None, buf: Some(b) });
                    o.push('-');
                }
                "bd" => {
                    let id = x(arg(0)) as usize;
                    let v = hexs(arg(1));
                    let r = src[id].as_ref().unwrap().buf.as_ref().unwrap().borrow_mut().add(&v);
                    let _ = write!(o, "{}", r);
                }
                "bc" => {
                    src[x(arg(0)) as usize].as_ref().unwrap().buf.as_ref().unwrap().borrow_mut().clear();
                    o.push('-');
                }
                "gd" => {
                    let id = x(arg(0)) as usize;
                    let n = x(arg(1)) as usize;
                    buf.fill(0);
                    let s = &src[id].as_ref().unwrap().d;
                    let c = s.borrow_mut().get_data(&mut buf, n);
                    let _ = write!(o, "{:x} ", c);
                    ph(&mut o, &buf[..c]);
                    let _ = write!(o, " {} {}", s.borrow().is_big_endian() as i32, s.borrow().sample_rate());
                }
                "mn" => {
                    let m = PcmMixerDataSource::new(x(arg(0)) as u32);
                    let _ = write!(o, "{:x} {}", m.vol_percent(), m.is_big_endian() as u32);
                    md = Some(m);
                }
                "ma" => {
                    let r = md.as_mut().unwrap().add_source(&src[x(arg(0)) as usize].as_ref().unwrap().d);
                    let _ = write!(o, "{}", r as i32);
                }
                "mr" => {
                    md.as_mut().unwrap().remove_source(&src[x(arg(0)) as usize].as_ref().unwrap().d);
                    o.push('-');
                }
                "mv" => {
                    md.as_mut().unwrap().set_volume(x(arg(0)) as u32);
                    o.push('-');
                }
                "mg" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let m = md.as_mut().unwrap();
                    let c = m.get_data(&mut buf, n);
                    let _ = write!(o, "{:x} ", c);
                    ph(&mut o, &buf[..c]);
                    let _ = write!(o, " {:x} {:x}", m.vol_percent(), bits(&src, m));
                }
                "xn" => {
                    let m = PcmMixer::new(x(arg(0)) as u32, Box::new(FakePlayer { res: fres.clone(), calls: fcalls.clone() }));
                    let _ = write!(o, "{:x}", m.mixer_data_source().vol_percent());
                    mx = Some(m);
                }
                "xp" => {
                    fres.set(x(arg(0)) != 0);
                    o.push('-');
                }
                "xs" => {
                    let m = mx.as_mut().unwrap();
                    let r = m.start(&src[x(arg(0)) as usize].as_ref().unwrap().d);
                    let _ = write!(o, "{} {} {:x}", r as i32, fcalls.get(), bits(&src, m.mixer_data_source()));
                }
                "xt" => {
                    let m = mx.as_mut().unwrap();
                    m.stop(&src[x(arg(0)) as usize].as_ref().unwrap().d);
                    let _ = write!(o, "{:x}", bits(&src, m.mixer_data_source()));
                }
                "xv" => {
                    let m = mx.as_mut().unwrap();
                    m.set_volume(x(arg(0)) as u32);
                    let _ = write!(o, "{:x}", m.mixer_data_source().vol_percent());
                }
                "xl" => {
                    let m = mx.as_mut().unwrap();
                    VolumeController.set_volume(m, x(arg(0)) as u32);
                    let _ = write!(o, "{:x}", m.mixer_data_source().vol_percent());
                }
                "xm" => {
                    let _ = write!(o, "{:x} {:x}", PcmMixer::max_safe_volume(), VolumeController::max_value());
                }
                "xg" => {
                    let n = x(arg(0)) as usize;
                    buf.fill(0);
                    let m = mx.as_mut().unwrap();
                    let c = m.mixer_data_source_mut().get_data(&mut buf, n);
                    let _ = write!(o, "{:x} ", c);
                    ph(&mut o, &buf[..c]);
                    let _ = write!(o, " {:x}", bits(&src, m.mixer_data_source()));
                }
                "se" => {
                    let mut s = SoundSettings::default();
                    s.set_defaults();
                    let _ = write!(
                        o,
                        "{} {} {} {} | {} {} {} {} {} {} {} {} {:x} {:x}",
                        s.sound_task_enabled as i32,
                        s.sound_modes_enabled as i32,
                        s.sound_deadband,
                        s.master_volume,
                        s.vario.enabled as i32,
                        s.vario.volume,
                        s.vario.dead_band_enabled as i32,
                        s.vario.min_frequency,
                        s.vario.zero_frequency,
                        s.vario.max_frequency,
                        s.vario.min_period_ms,
                        s.vario.max_period_ms,
                        s.vario.min_dead.to_bits(),
                        s.vario.max_dead.to_bits()
                    );
                }
                _ => o.push('?'),
            }
            o.push(' ');
        }
        // nicht benutzte Felder (Tonquellen) werden nur zur Typprüfung gehalten
        for s in src.iter().flatten() {
            let _ = (&s.tone, &s.buf);
        }
        let _ = (&tone, &vario);
        let _ = writeln!(w, "{}", o);
    }
    let _ = w.flush();
}
