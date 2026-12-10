// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Tracking/SkyLines/Protocol.hpp: Paketformat (alle Felder Big-Endian).
//! Pakete sind Byte-Felder mit den Offsets der C++-Strukturen.

pub const MAGIC: u32 = 0x5df4b67b;

pub const PING: u16 = 1;
pub const ACK: u16 = 2;
pub const FIX: u16 = 3;
pub const TRAFFIC_REQUEST: u16 = 4;
pub const TRAFFIC_RESPONSE: u16 = 5;
pub const USER_NAME_REQUEST: u16 = 6;
pub const USER_NAME_RESPONSE: u16 = 7;
pub const WAVE_SUBMIT: u16 = 8;
pub const WAVE_REQUEST: u16 = 9;
pub const WAVE_RESPONSE: u16 = 10;
pub const THERMAL_SUBMIT: u16 = 11;
pub const THERMAL_REQUEST: u16 = 12;
pub const THERMAL_RESPONSE: u16 = 13;

pub const HEADER_SIZE: usize = 16;
pub const PING_SIZE: usize = 24;
pub const ACK_SIZE: usize = 24;
pub const FIX_SIZE: usize = 48;
pub const TRAFFIC_REQUEST_SIZE: usize = 24;
pub const TRAFFIC_RESPONSE_SIZE: usize = 24;
pub const TRAFFIC_SIZE: usize = 24;
pub const USER_NAME_REQUEST_SIZE: usize = 24;
pub const USER_NAME_RESPONSE_SIZE: usize = 40;
pub const WAVE_SIZE: usize = 32;
pub const THERMAL_SIZE: usize = 32;
pub const WAVE_SUBMIT_SIZE: usize = 48;
pub const THERMAL_SUBMIT_SIZE: usize = 48;
pub const WAVE_REQUEST_SIZE: usize = 24;
pub const THERMAL_REQUEST_SIZE: usize = 24;
pub const WAVE_RESPONSE_SIZE: usize = 24;
pub const THERMAL_RESPONSE_SIZE: usize = 24;

pub const ACK_FLAG_BAD_KEY: u32 = 0x1;
pub const FIX_FLAG_LOCATION: u32 = 0x1;
pub const FIX_FLAG_TRACK: u32 = 0x2;
pub const FIX_FLAG_GROUND_SPEED: u32 = 0x4;
pub const FIX_FLAG_AIRSPEED: u32 = 0x8;
pub const FIX_FLAG_ALTITUDE: u32 = 0x10;
pub const FIX_FLAG_VARIO: u32 = 0x20;
pub const FIX_FLAG_ENL: u32 = 0x40;
pub const TRAFFIC_FLAG_FOLLOWEES: u32 = 0x1;
pub const TRAFFIC_FLAG_CLUB: u32 = 0x2;
pub const TRAFFIC_FLAG_NEAR: u32 = 0x4;
pub const USER_NAME_FLAG_NOT_FOUND: u32 = 0x1;

pub type FixPacket = [u8; FIX_SIZE];
pub type PingPacket = [u8; PING_SIZE];
pub type AckPacket = [u8; ACK_SIZE];
pub type TrafficRequestPacket = [u8; TRAFFIC_REQUEST_SIZE];
pub type UserNameRequestPacket = [u8; USER_NAME_REQUEST_SIZE];
pub type ThermalRequestPacket = [u8; THERMAL_REQUEST_SIZE];
pub type ThermalSubmitPacket = [u8; THERMAL_SUBMIT_SIZE];
pub type Thermal = [u8; THERMAL_SIZE];

pub fn be16(b: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([b[o], b[o + 1]])
}

pub fn be32(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn be64(b: &[u8], o: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[o..o + 8]);
    u64::from_be_bytes(a)
}

pub fn put16(b: &mut [u8], o: usize, v: u16) {
    b[o..o + 2].copy_from_slice(&v.to_be_bytes());
}

pub fn put32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_be_bytes());
}

pub fn put64(b: &mut [u8], o: usize, v: u64) {
    b[o..o + 8].copy_from_slice(&v.to_be_bytes());
}

/// Kopf mit crc=0 (Offsets: magic 0, crc 4, type 6, key 8).
pub fn header(ty: u16, key: u64, size: usize) -> Vec<u8> {
    let mut p = vec![0u8; size];
    put32(&mut p, 0, MAGIC);
    put16(&mut p, 4, 0);
    put16(&mut p, 6, ty);
    put64(&mut p, 8, key);
    p
}
