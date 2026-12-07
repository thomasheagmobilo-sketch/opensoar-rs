// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/LiveTrack24 (SessionID.cpp, Client.cpp, Protocol.hpp) ohne Netzwerk:
//! URL-Erzeugung und Antwort-Auswertung als reine Funktionen.

use geo_core::GeoPoint;
use math_core::Angle;

pub type UserId = u32;
pub type SessionId = u32;

/// Fahrzeugtypen (Protocol.hpp).
pub mod vehicle_type {
    pub const PARAGLIDER: u32 = 1;
    pub const FLEX_WING_FAI1: u32 = 2;
    pub const RIGID_WING_FAI5: u32 = 4;
    pub const GLIDER: u32 = 8;
    pub const PARAMOTOR: u32 = 16;
    pub const TRIKE: u32 = 32;
    pub const POWERED_AIRCRAFT: u32 = 64;
    pub const HOT_AIR_BALLOON: u32 = 128;
    pub const WALK: u32 = 16385;
    pub const RUN: u32 = 16386;
    pub const BIKE: u32 = 16388;
    pub const HIKE: u32 = 16400;
    pub const CYCLE: u32 = 16401;
    pub const MOUNTAIN_BIKE: u32 = 16402;
    pub const MOTORCYCLE: u32 = 16403;
    pub const WINDSURF: u32 = 16500;
    pub const KITESURF: u32 = 16501;
    pub const SAILING: u32 = 16502;
    pub const SNOWBOARD: u32 = 16600;
    pub const SKI: u32 = 16601;
    pub const SNOWKITE: u32 = 16602;
    pub const CAR: u32 = 17100;
    pub const CAR_4X4: u32 = 17101;
}

/// GenerateSessionID(): `r` ist das Ergebnis von rand().
pub fn generate_session_id(r: i32) -> SessionId {
    ((r & 0x7F00_0000) as u32) | 0x8000_0000
}

pub fn generate_session_id_with_user(r: i32, user_id: UserId) -> SessionId {
    generate_session_id(r) | (user_id & 0x00ff_ffff)
}

/// curl_easy_escape(): alles außer ALPHA, DIGIT, '-', '.', '_', '~' wird %XX (Großbuchstaben).
pub fn escape(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3);
    for &c in s {
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_' | b'~') {
            out.push(c);
        } else {
            out.extend_from_slice(format!("%{:02X}", c).as_bytes());
        }
    }
    out
}

/// StaticString<capacity>::Format(): Ergebnis auf capacity-1 Zeichen gekürzt.
fn clip(mut v: Vec<u8>, capacity: usize) -> Vec<u8> {
    v.truncate(capacity - 1);
    v
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// strtoul(body, &end, 10) auf 64-Bit-Zielen; liefert (Wert, Ziffern gelesen).
fn strtoul10(body: &[u8]) -> (u64, bool) {
    let mut i = 0;
    while i < body.len() && matches!(body[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < body.len() && (body[i] == b'+' || body[i] == b'-') {
        neg = body[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut v: u64 = 0;
    let mut overflow = false;
    while i < body.len() && body[i].is_ascii_digit() {
        let d = (body[i] - b'0') as u64;
        match v.checked_mul(10).and_then(|x| x.checked_add(d)) {
            Some(n) => v = n,
            None => overflow = true,
        }
        i += 1;
    }
    if i == start {
        return (0, false);
    }
    if overflow {
        return (u64::MAX, true);
    }
    (if neg { v.wrapping_neg() } else { v }, true)
}

#[derive(Clone, Debug)]
pub struct Client {
    server: Vec<u8>,
}

#[allow(clippy::new_without_default)] // kein Default im Original
impl Client {
    pub fn new() -> Self {
        Self { server: Vec::new() }
    }

    /// SetServer(): StaticString<256>::SetASCII (nur ASCII, höchstens 255 Zeichen).
    pub fn set_server(&mut self, server: &[u8]) {
        self.server.clear();
        for &c in server {
            if c >= 0x80 {
                continue;
            }
            if self.server.len() == 255 {
                break;
            }
            self.server.push(c);
        }
    }

    pub fn login_url(&self, username: &[u8], password: &[u8]) -> Vec<u8> {
        clip(
            cat(&[
                b"http://",
                &self.server,
                b"/client.php?op=login&user=",
                &escape(username),
                b"&pass=",
                &escape(password),
            ]),
            1024,
        )
    }

    /// Auswertung der Login-Antwort; Fehler = "Login failed".
    pub fn parse_user_id(body: &[u8]) -> Result<UserId, &'static str> {
        // c_str(): nur bis zum ersten NUL
        let end = body.iter().position(|&c| c == 0).unwrap_or(body.len());
        let (v, ok) = strtoul10(&body[..end]);
        let user_id = v as u32;
        if !ok || user_id == 0 {
            return Err("Login failed");
        }
        Ok(user_id)
    }

    pub fn start_tracking_url(
        &self,
        session: SessionId,
        username: &[u8],
        password: &[u8],
        vtype: u32,
        vname: &[u8],
        version: &[u8],
    ) -> Vec<u8> {
        clip(
            cat(&[
                b"http://",
                &self.server,
                format!("/track.php?leolive=2&sid={}&pid={}&client=XCSoar&v=", session, 1).as_bytes(),
                &escape(version),
                b"&user=",
                &escape(username),
                b"&pass=",
                &escape(password),
                format!("&vtype={}&vname=", vtype).as_bytes(),
                &escape(vname),
            ]),
            2048,
        )
    }

    /// `timestamp_us`: Mikrosekunden seit 1970 (to_time_t schneidet auf Sekunden ab).
    #[allow(clippy::too_many_arguments)] // Signatur wie im Original
    pub fn send_position_url(
        &self,
        session: SessionId,
        packet_id: u32,
        position: GeoPoint,
        altitude: u32,
        ground_speed: u32,
        track: Angle,
        timestamp_us: i64,
    ) -> Vec<u8> {
        let head = format!(
            "/track.php?leolive=4&sid={}&pid={}&lat={:.6}&lon={:.6}&alt={}&sog={}&cog={}&tm={}",
            session,
            packet_id,
            position.latitude.degrees_value(),
            position.longitude.degrees_value(),
            altitude as i32,
            ground_speed as i32,
            track.as_bearing().degrees_value() as u32,
            timestamp_us / 1_000_000
        );
        clip(cat(&[b"http://", &self.server, head.as_bytes()]), 2048)
    }

    pub fn end_tracking_url(&self, session: SessionId, packet_id: u32) -> Vec<u8> {
        clip(
            cat(&[
                b"http://",
                &self.server,
                format!("/track.php?leolive=3&sid={}&pid={}&prid=0", session, packet_id).as_bytes(),
            ]),
            1024,
        )
    }

    /// SendRequest(): Auswertung der Serverantwort; Fehlertext wie die C++-Ausnahme.
    #[allow(clippy::collapsible_if)] // Struktur wie im Original
    pub fn parse_send_response(body: &[u8]) -> Result<(), Vec<u8>> {
        if body.starts_with(b"OK") {
            return Ok(());
        }
        if let Some(rest) = body.strip_prefix(b"NOK : ") {
            if !rest.is_empty() {
                return Err(cat(&[b"Error from server: ", rest]));
            }
        }
        Err(b"Error from server".to_vec())
    }
}
