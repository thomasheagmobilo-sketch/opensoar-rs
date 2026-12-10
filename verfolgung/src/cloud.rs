// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Cloud/Serialiser.{hpp,cpp}, Cloud/Client.{hpp,cpp}, Cloud/Thermal.{hpp,cpp}, Cloud/Data.{hpp,cpp}
//! und die KML-Ausgabe aus Cloud/ToKML.cpp - ohne Netzwerk, Sender und ohne R*-Baum.
//!
//! Zeiten sind ganze Zahlen: `steady` in Nanosekunden (std::chrono::steady_clock unter libc++),
//! `system` in Mikrosekunden (system_clock unter libc++, siehe AGENTS.md). Die Uhren werden
//! ausdruecklich uebergeben (Serialiser/Deserialiser lesen sie im Konstruktor, Make() beim Anlegen).
//! Ueberlaeufe der Zeitumrechnung laufen wie im Original um (wrapping).
//!
//! Nicht uebernommen: `QueryWithinRange` und der R*-Baum (geographische Double-Punkte, nur fuer
//! Netz-Abfragen), `DumpClients`/`Dump.hpp` (std::cout), `main()` von ToKML.cpp (Dateien),
//! Duplikate des Schluessels beim Laden (das Original zerstoert dabei seine intrusiven Mengen: UB).

use std::collections::VecDeque;

use geo_core::GeoPoint;
use math_core::Angle;

use crate::assemble::{make_fix, make_thermal};
use crate::export_import::import_geo_point;
use crate::protocol::{FIX_FLAG_ALTITUDE, FIX_FLAG_LOCATION, FIX_SIZE, THERMAL_SIZE, be16, be32, be64};

pub const CLOUD_MAGIC: u32 = 0x5753f60f;
pub const CLOUD_VERSION: u32 = 1;
/// MAX_TRAFFIC_AGE und MAX_THERMAL_AGE in ToKML.cpp: 12 Stunden in Nanosekunden.
pub const MAX_AGE_NS: i64 = 12 * 3600 * 1_000_000_000;

/// Fehler, die das Original als std::runtime_error wirft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudError {
    /// BufferedReader::ReadFull: "Premature end of file"
    Eof,
    BadMagic,
    BadVersion,
    MalformedString,
    /// Resolve(): "Failed to resolve '<host>':'<port>': <libc-Text>" (den libc-Text gibt es hier nicht)
    Resolve { host: Vec<u8>, port: u32 },
}

impl CloudError {
    pub fn message(&self) -> String {
        match self {
            CloudError::Eof => "Premature end of file".to_string(),
            CloudError::BadMagic => "Bad magic".to_string(),
            CloudError::BadVersion => "Bad version".to_string(),
            CloudError::MalformedString => "Malformed string".to_string(),
            CloudError::Resolve { host, port } => {
                format!("Failed to resolve '{}':'{}'", String::from_utf8_lossy(host), port)
            }
        }
    }
}

pub type Res<T> = Result<T, CloudError>;

// ------------------------------------------------------------------ Adresse

/// Der Teil von SocketAddress, den die Datenbank kennt: Familie, Adresse, Port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addr {
    /// leere AllocatedSocketAddress: getnameinfo schlaegt fehl
    None,
    V4([u8; 4], u16),
    V6([u8; 16], u16),
}

impl Addr {
    pub fn port(&self) -> u16 {
        match self {
            Addr::None => 0,
            Addr::V4(_, p) | Addr::V6(_, p) => *p,
        }
    }

    /// getnameinfo(..., NI_NUMERICHOST): Text der Adresse, None = Fehler.
    pub fn host(&self) -> Option<String> {
        match self {
            Addr::None => None,
            Addr::V4(a, _) => Some(ntop4(a)),
            Addr::V6(a, _) => Some(ntop6(a)),
        }
    }
}

fn ntop4(a: &[u8]) -> String {
    format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3])
}

/// inet_ntop6 (BSD/bionic): laengste Nullfolge (mindestens 2 Gruppen) wird zu "::".
fn ntop6(a: &[u8; 16]) -> String {
    let mut words = [0u16; 8];
    for (i, w) in words.iter_mut().enumerate() {
        *w = u16::from_be_bytes([a[2 * i], a[2 * i + 1]]);
    }
    let (mut best_base, mut best_len) = (-1i32, 0i32);
    let (mut cur_base, mut cur_len) = (-1i32, 0i32);
    for (i, w) in words.iter().enumerate() {
        if *w == 0 {
            if cur_base == -1 {
                cur_base = i as i32;
                cur_len = 1;
            } else {
                cur_len += 1;
            }
        } else if cur_base != -1 {
            if best_base == -1 || cur_len > best_len {
                best_base = cur_base;
                best_len = cur_len;
            }
            cur_base = -1;
        }
    }
    if cur_base != -1 && (best_base == -1 || cur_len > best_len) {
        best_base = cur_base;
        best_len = cur_len;
    }
    if best_base != -1 && best_len < 2 {
        best_base = -1;
    }
    let mut s = String::new();
    let mut i = 0i32;
    while i < 8 {
        if best_base != -1 && i >= best_base && i < best_base + best_len {
            if i == best_base {
                s.push(':');
            }
            i += 1;
            continue;
        }
        if i != 0 {
            s.push(':');
        }
        if i == 6
            && best_base == 0
            && (best_len == 6
                || (best_len == 7 && words[7] != 0x0001)
                || (best_len == 5 && words[5] == 0xffff))
        {
            s.push_str(&ntop4(&a[12..16]));
            break;
        }
        s.push_str(&format!("{:x}", words[i as usize]));
        i += 1;
    }
    if best_base != -1 && best_base + best_len == 8 {
        s.push(':');
    }
    s
}

fn pton4(t: &[u8]) -> Option<[u8; 4]> {
    let mut out = [0u8; 4];
    let mut n = 0usize;
    let mut cur: u32 = 0;
    let mut digits = 0;
    for &c in t.iter().chain(std::iter::once(&b'.')) {
        if c.is_ascii_digit() {
            if digits > 0 && cur == 0 {
                return None; /* fuehrende Null */
            }
            cur = cur * 10 + (c - b'0') as u32;
            digits += 1;
            if cur > 255 {
                return None;
            }
        } else if c == b'.' {
            if digits == 0 || n >= 4 {
                return None;
            }
            out[n] = cur as u8;
            n += 1;
            cur = 0;
            digits = 0;
        } else {
            return None;
        }
    }
    if n == 4 { Some(out) } else { None }
}

fn pton6(t: &[u8]) -> Option<[u8; 16]> {
    let mut out = [0u8; 16];
    let s = t;
    let mut i = 0usize;
    let mut tp = 0usize;
    let mut colonp: Option<usize> = None;
    if s.first() == Some(&b':') {
        if s.get(1) != Some(&b':') {
            return None;
        }
        i = 1;
    }
    let mut curtok = i;
    let mut saw_xdigit = false;
    let mut val: u32 = 0;
    let mut digits = 0;
    while i < s.len() {
        let ch = s[i];
        i += 1;
        if let Some(d) = (ch as char).to_digit(16) {
            if digits == 4 {
                return None;
            }
            val = (val << 4) | d;
            digits += 1;
            saw_xdigit = true;
            continue;
        }
        if ch == b':' {
            curtok = i;
            if !saw_xdigit {
                if colonp.is_some() {
                    return None;
                }
                colonp = Some(tp);
                continue;
            } else if i >= s.len() {
                return None;
            }
            if tp + 2 > 16 {
                return None;
            }
            out[tp] = (val >> 8) as u8;
            out[tp + 1] = val as u8;
            tp += 2;
            saw_xdigit = false;
            val = 0;
            digits = 0;
            continue;
        }
        if ch == b'.' && tp + 4 <= 16 {
            let v4 = pton4(&s[curtok..])?;
            out[tp..tp + 4].copy_from_slice(&v4);
            tp += 4;
            saw_xdigit = false;
            break;
        }
        return None;
    }
    if saw_xdigit {
        if tp + 2 > 16 {
            return None;
        }
        out[tp] = (val >> 8) as u8;
        out[tp + 1] = val as u8;
        tp += 2;
    }
    if let Some(cp) = colonp {
        if tp == 16 {
            return None;
        }
        let n = tp - cp;
        for k in 1..=n {
            out[16 - k] = out[cp + n - k];
            out[cp + n - k] = 0;
        }
        tp = 16;
    }
    if tp != 16 { None } else { Some(out) }
}

/// Resolve(node, port, AI_NUMERICHOST/AF_UNSPEC): nur die strenge Schreibweise (inet_pton).
pub fn resolve(host: &[u8], port: u32) -> Res<Addr> {
    let p = port as u16;
    if let Some(a) = pton4(host) {
        return Ok(Addr::V4(a, p));
    }
    if let Some(a) = pton6(host) {
        return Ok(Addr::V6(a, p));
    }
    Err(CloudError::Resolve { host: host.to_vec(), port })
}

// ------------------------------------------------------------------ Serialiser

/// Serialiser.hpp: schreibt in einen Byte-Vektor (Ersatz fuer BufferedOutputStream).
pub struct Serialiser {
    pub buf: Vec<u8>,
    steady_now: i64,
    system_now: i64,
}

impl Serialiser {
    pub fn new(steady_now_ns: i64, system_now_us: i64) -> Self {
        Self { buf: Vec::new(), steady_now: steady_now_ns, system_now: system_now_us }
    }
    pub fn write8(&mut self, v: u8) {
        self.buf.push(v);
    }
    pub fn write16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write_float(&mut self, v: f32) {
        self.write32(v.to_bits());
    }
    pub fn write_double(&mut self, v: f64) {
        self.write64(v.to_bits());
    }
    pub fn write_bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }
    /// Serialiser.cpp WriteString: laenger als 0xff00 wird abgeschnitten.
    pub fn write_string(&mut self, s: &[u8]) {
        let s = if s.len() > 0xff00 { &s[..0xff00] } else { s };
        self.write16(s.len() as u16);
        self.write_bytes(s);
    }
    /// operator<<(system_clock::time_point): to_time_t = auf ganze Sekunden zur Null hin.
    pub fn write_system(&mut self, t_us: i64) {
        self.write64((t_us / 1_000_000) as u64);
    }
    /// operator<<(steady_clock::time_point)
    pub fn write_steady(&mut self, t_ns: i64) {
        let delta_ns = self.steady_now.wrapping_sub(t_ns);
        let delta_us = delta_ns / 1000;
        let u = self.system_now.wrapping_sub(delta_us);
        self.write_system(u);
    }
}

/// Deserialiser.hpp: liest aus einem Byte-Abschnitt (Ersatz fuer BufferedReader).
pub struct Deserialiser<'a> {
    data: &'a [u8],
    pos: usize,
    steady_now: i64,
    system_now: i64,
}

impl<'a> Deserialiser<'a> {
    pub fn new(data: &'a [u8], steady_now_ns: i64, system_now_us: i64) -> Self {
        Self { data, pos: 0, steady_now: steady_now_ns, system_now: system_now_us }
    }
    fn take(&mut self, n: usize) -> Res<&'a [u8]> {
        if self.data.len() - self.pos < n {
            return Err(CloudError::Eof);
        }
        let r = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(r)
    }
    pub fn read_bytes(&mut self, n: usize) -> Res<&'a [u8]> {
        self.take(n)
    }
    pub fn read8(&mut self) -> Res<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn read16(&mut self) -> Res<u16> {
        Ok(be16(self.take(2)?, 0))
    }
    pub fn read32(&mut self) -> Res<u32> {
        Ok(be32(self.take(4)?, 0))
    }
    pub fn read64(&mut self) -> Res<u64> {
        Ok(be64(self.take(8)?, 0))
    }
    pub fn read_float(&mut self) -> Res<f32> {
        Ok(f32::from_bits(self.read32()?))
    }
    pub fn read_double(&mut self) -> Res<f64> {
        Ok(f64::from_bits(self.read64()?))
    }
    pub fn read_string(&mut self) -> Res<Vec<u8>> {
        let length = self.read16()? as usize;
        if length > 0xff00 {
            return Err(CloudError::MalformedString);
        }
        Ok(self.take(length)?.to_vec())
    }
    /// operator>>(system_clock::time_point&): Mikrosekunden
    pub fn read_system(&mut self) -> Res<i64> {
        Ok((self.read64()? as i64).wrapping_mul(1_000_000))
    }
    /// operator>>(steady_clock::time_point&): Nanosekunden
    pub fn read_steady(&mut self) -> Res<i64> {
        let u = self.read_system()?;
        let delta_us = self.system_now.wrapping_sub(u);
        Ok(self.steady_now.wrapping_sub(delta_us.wrapping_mul(1000)))
    }
}

// ------------------------------------------------------------------ Client

#[derive(Clone, Debug, PartialEq)]
pub struct CloudClient {
    pub address: Addr,
    pub key: u64,
    pub id: u32,
    /// steady, ns
    pub stamp: i64,
    pub wants_traffic: i64,
    pub wants_thermals: i64,
    pub location: GeoPoint,
    pub altitude: i32,
}

impl CloudClient {
    pub fn new(address: Addr, key: u64, id: u32, location: GeoPoint, altitude: i32, now: i64) -> Self {
        Self {
            address,
            key,
            id,
            stamp: now,
            wants_traffic: i64::MIN,
            wants_thermals: i64::MIN,
            location,
            altitude,
        }
    }

    pub fn save(&self, s: &mut Serialiser) {
        s.write32(self.id);
        s.write_steady(self.stamp);
        let mut flags = FIX_FLAG_LOCATION;
        if self.altitude != -1 {
            flags |= FIX_FLAG_ALTITUDE;
        }
        let fix = make_fix(self.key, flags, 0, self.location, Angle::zero(), 0.0, 0.0, self.altitude, 0.0, 0);
        s.write_bytes(&fix);
        /* operator<<(Serialiser&, SocketAddress): getnameinfo schlaegt fehl -> "unkown" */
        match self.address.host() {
            Some(h) => s.write_string(h.as_bytes()),
            None => s.write_string(b"unkown"),
        }
        s.write16(self.address.port());
        s.write8(0);
    }

    pub fn load(d: &mut Deserialiser) -> Res<CloudClient> {
        let id = d.read32()?;
        let stamp = d.read_steady()?;
        let fix = d.read_bytes(FIX_SIZE)?;
        /* operator>>(Deserialiser&, AllocatedSocketAddress&) */
        let node = d.read_string()?;
        let port = d.read16()? as u32;
        let node_c: &[u8] = match node.iter().position(|&b| b == 0) {
            Some(i) => &node[..i],
            None => &node,
        };
        let address = resolve(node_c, port)?;
        d.read8()?;
        let mut c = CloudClient::new(
            address,
            be64(fix, 8),
            id,
            import_geo_point(fix, 24),
            be16(fix, 42) as i16 as i32,
            0,
        );
        c.stamp = stamp;
        Ok(c)
    }
}

/// CloudClientContainer: `list` mit dem neuesten Eintrag vorn (push_front).
#[derive(Default)]
pub struct CloudClientContainer {
    pub list: VecDeque<CloudClient>,
    pub next_id: u32,
}

impl CloudClientContainer {
    pub fn new() -> Self {
        Self { list: VecDeque::new(), next_id: 1 }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }


    pub fn find(&self, key: u64) -> Option<&CloudClient> {
        self.list.iter().find(|c| c.key == key)
    }

    /// Make(): neuer Eintrag oder Auffrischen (Adresse, Stempel, Ort, Hoehe; nach vorn).
    pub fn make(&mut self, address: Addr, key: u64, location: GeoPoint, altitude: i32, now: i64) -> &CloudClient {
        if let Some(i) = self.list.iter().position(|c| c.key == key) {
            let mut c = self.list.remove(i).unwrap();
            c.address = address;
            c.stamp = now;
            /* Refresh(): nur bei "location != client.location" (+0 gegen -0 bleibt unveraendert, NaN immer) */
            if location != c.location {
                c.location = location;
            }
            c.altitude = altitude;
            self.list.push_front(c);
        } else {
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            self.list.push_front(CloudClient::new(address, key, id, location, altitude, now));
        }
        &self.list[0]
    }

    pub fn expire(&mut self, before: i64) {
        while self.list.back().is_some_and(|c| c.stamp < before) {
            self.list.pop_back();
        }
    }

    pub fn save(&self, s: &mut Serialiser) {
        s.write32(self.next_id);
        for c in &self.list {
            s.write8(1);
            c.save(s);
        }
        s.write8(0);
        s.write8(0);
    }

    pub fn load(&mut self, d: &mut Deserialiser) -> Res<()> {
        self.next_id = d.read32()?;
        while d.read8()? != 0 {
            let c = CloudClient::load(d)?;
            self.list.push_front(c);
        }
        d.read8()?;
        Ok(())
    }
}

// ------------------------------------------------------------------ Thermal

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AGeoPoint {
    pub location: GeoPoint,
    pub altitude: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CloudThermal {
    pub client_key: u64,
    /// steady, ns
    pub time: i64,
    pub bottom_location: AGeoPoint,
    pub top_location: AGeoPoint,
    pub lift: f64,
}

impl CloudThermal {
    pub fn new(client_key: u64, bottom: AGeoPoint, top: AGeoPoint, lift: f64, now: i64) -> Self {
        Self { client_key, time: now, bottom_location: bottom, top_location: top, lift }
    }

    /// Pack(): MakeThermal(0, ...) (Hoehen als int: wie ARM64 saturierend)
    pub fn pack(&self) -> [u8; THERMAL_SIZE] {
        make_thermal(
            0,
            self.bottom_location.location,
            self.bottom_location.altitude as i32,
            self.top_location.location,
            self.top_location.altitude as i32,
            self.lift,
        )
    }

    pub fn save(&self, s: &mut Serialiser) {
        s.write8(1);
        s.write64(self.client_key);
        s.write_steady(self.time);
        s.write_bytes(&self.pack());
    }

    pub fn load(d: &mut Deserialiser) -> Res<CloudThermal> {
        d.read8()?;
        let client_key = d.read64()?;
        let time = d.read_steady()?;
        let t = d.read_bytes(THERMAL_SIZE)?;
        /* FromBE16 liefert uint16_t: die Hoehen sind hier vorzeichenlos, Auftrieb /256 */
        let mut th = CloudThermal::new(
            client_key,
            AGeoPoint { location: import_geo_point(t, 8), altitude: be16(t, 24) as f64 },
            AGeoPoint { location: import_geo_point(t, 16), altitude: be16(t, 26) as f64 },
            be16(t, 28) as f64 / 256.0,
            0,
        );
        th.time = time;
        Ok(th)
    }
}

#[derive(Default)]
pub struct CloudThermalContainer {
    pub list: VecDeque<CloudThermal>,
}

impl CloudThermalContainer {
    pub fn new() -> Self {
        Self { list: VecDeque::new() }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }


    pub fn make(&mut self, client_key: u64, bottom: AGeoPoint, top: AGeoPoint, lift: f64, now: i64) -> &CloudThermal {
        self.list.push_front(CloudThermal::new(client_key, bottom, top, lift, now));
        &self.list[0]
    }

    pub fn expire(&mut self, before: i64) {
        while self.list.back().is_some_and(|t| t.time < before) {
            self.list.pop_back();
        }
    }

    pub fn save(&self, s: &mut Serialiser) {
        s.write8(1);
        for t in &self.list {
            s.write8(1);
            t.save(s);
        }
        s.write8(0);
        s.write8(0);
    }

    pub fn load(&mut self, d: &mut Deserialiser) -> Res<()> {
        d.read8()?;
        while d.read8()? != 0 {
            let t = CloudThermal::load(d)?;
            self.list.push_front(t);
        }
        d.read8()?;
        Ok(())
    }
}

// ------------------------------------------------------------------ Data

#[derive(Default)]
pub struct CloudData {
    pub clients: CloudClientContainer,
    pub thermals: CloudThermalContainer,
}

impl CloudData {
    pub fn new() -> Self {
        Self { clients: CloudClientContainer::new(), thermals: CloudThermalContainer::new() }
    }

    pub fn save(&self, s: &mut Serialiser) {
        s.write32(CLOUD_MAGIC);
        s.write32(CLOUD_VERSION);
        self.clients.save(s);
        s.write8(1);
        self.thermals.save(s);
        s.write8(0);
    }

    pub fn load(&mut self, d: &mut Deserialiser) -> Res<()> {
        if d.read32()? != CLOUD_MAGIC {
            return Err(CloudError::BadMagic);
        }
        if d.read32()? != CLOUD_VERSION {
            return Err(CloudError::BadVersion);
        }
        self.clients.load(d)?;
        if d.read8()? != 0 {
            self.thermals.load(d)?;
            d.read8()?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------------ KML (ToKML.cpp)

/// fmt "{:f}" fuer double: sechs Nachkommastellen, "nan"/"-nan"/"inf"/"-inf" wie {fmt}.
pub fn fmt_f(x: f64) -> String {
    if x.is_nan() {
        return if x.is_sign_negative() { "-nan".to_string() } else { "nan".to_string() };
    }
    if x.is_infinite() {
        return if x < 0.0 { "-inf".to_string() } else { "inf".to_string() };
    }
    format!("{:.6}", x)
}

fn point_kml(out: &mut String, p: &AGeoPoint) {
    out.push_str(&format!(
        "<Point><coordinates>{},{},{}</coordinates></Point>",
        fmt_f(p.location.longitude.degrees_value()),
        fmt_f(p.location.latitude.degrees_value()),
        fmt_f(p.altitude)
    ));
}

const KML_HEAD: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<kml xmlns=\"http://www.opengis.net/kml/2.2\">\n",
    "  <Document>\n",
);
const KML_SCHEMA_TRAFFIC: &str = concat!(
    "    <Schema name=\"traffic\" id=\"traffic\">\n",
    "      <SimpleField name=\"lift\" type=\"float\"/>\n",
    "    </Schema>\n",
);
const KML_SCHEMA_THERMAL: &str = concat!(
    "    <Schema name=\"thermal\" id=\"thermal\">\n",
    "      <SimpleField name=\"id\" type=\"int\"/>\n",
    "    </Schema>\n",
);
const KML_FOOT: &str = concat!("  </Document>\n", "</kml>");
const CLIENT_PLACEMARK: &str = concat!(
    "<Placemark>\n",
    "  <name>%u</name>\n",
    "  <ExtendedData>\n",
    "    <SchemaData schemaUrl=\"#traffic\">\n",
    "      <SimpleData name=\"id\">%u</SimpleData>\n",
    "    </SchemaData>\n",
    "  </ExtendedData>\n",
);

/// ToKML(os, CloudClientContainer): "%u" bleibt woertlich stehen (fmt kennt kein printf).
pub fn clients_to_kml(clients: &CloudClientContainer, now: i64) -> String {
    let mut o = String::new();
    o.push_str(KML_HEAD);
    o.push_str(KML_SCHEMA_TRAFFIC);
    o.push_str("    <Folder>\n      <name>Traffic</name>\n");
    let min_stamp = now.wrapping_sub(MAX_AGE_NS);
    for c in &clients.list {
        if c.stamp >= min_stamp {
            o.push_str(CLIENT_PLACEMARK);
            point_kml(&mut o, &AGeoPoint { location: c.location, altitude: c.altitude as f64 });
            o.push_str("</Placemark>\n");
        }
    }
    o.push_str("    </Folder>\n");
    o.push_str(KML_FOOT);
    o
}

pub fn thermals_to_kml(thermals: &CloudThermalContainer, now: i64) -> String {
    let mut o = String::new();
    o.push_str(KML_HEAD);
    o.push_str(KML_SCHEMA_THERMAL);
    o.push_str("    <Folder>\n      <name>Thermals</name>\n");
    let min_time = now.wrapping_sub(MAX_AGE_NS);
    for t in &thermals.list {
        if t.time >= min_time {
            let l = fmt_f(t.lift);
            o.push_str(&format!(
                "<Placemark>\n  <name>{} m/s</name>\n  <ExtendedData>\n    <SchemaData schemaUrl=\"#thermal\">\n      <SimpleData name=\"lift\">{}</SimpleData>\n    </SchemaData>\n  </ExtendedData>\n",
                l, l
            ));
            point_kml(&mut o, &t.bottom_location);
            o.push_str("</Placemark>\n");
        }
    }
    o.push_str("    </Folder>\n");
    o.push_str(KML_FOOT);
    o
}

/// ToKML(os, CloudData): beide Schemata, danach die beiden vollstaendigen Dokumente (wie im Original).
pub fn data_to_kml(data: &CloudData, now: i64) -> String {
    let mut o = String::new();
    o.push_str(KML_HEAD);
    o.push_str(KML_SCHEMA_TRAFFIC);
    o.push_str(KML_SCHEMA_THERMAL);
    o.push_str(&clients_to_kml(&data.clients, now));
    o.push_str(&thermals_to_kml(&data.thermals, now));
    o.push_str(KML_FOOT);
    o
}
