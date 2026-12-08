#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! w8a: NMEA-Empfangsteil (ParseNMEA) der Gerätetreiber aus src/Device/Driver.
//! NICHT übersetzt: Senden, Deklarieren, Port-I/O, Download, Volkslogger, LX, FLARM, CAI302, IMI.

pub mod util;
pub mod port;
pub mod buffered_port;
pub mod configured_port;
pub mod tty_enumerator;
pub mod crc16;
pub mod imi_types;
pub mod imi_checksum;
pub mod imi_message_parser;
pub mod decl;
pub mod imi_conversion;
pub mod imi_out;
pub mod imi_igc;
pub mod imi_communication;
pub mod imi_protocol;
pub mod imi_device;
pub mod registry;
pub mod westerboer;
pub mod vaulter;
pub mod eye;
pub mod b50;
pub mod zander;
pub mod levil;
pub mod cprobe;
pub mod condor;
pub mod flynet;
pub mod flymaster;
pub mod ilec;
pub mod posigraph;
pub mod thermalexpress;
pub mod leonardo;
pub mod ew_microrecorder;
pub mod altair_pro;
pub mod acd;
pub mod xcvario;
pub mod openvario;
pub mod larus;
pub mod flytec;
pub mod xctracer;
pub mod vega;
pub mod bluefly;
pub mod lx_eos;
pub mod lx_eos_declare;
pub mod lx_eos_download;
pub mod crc8;
pub mod cai_gps_nav;
pub mod dump_port;
pub mod multiple_devices;
pub mod nano_declare;
pub mod nano_logger;
pub mod nmea_reader;
pub mod vega_volatile;
pub mod vl_util;
pub mod vl_protocol;
pub mod vl_vlapihlp;
pub mod vl_vlconv;
pub mod vl_database;
pub mod vl_dbbconv;
pub mod vl_grecord;
pub mod vl_vlapi2;
pub mod vl_declare;
pub mod vl_logger;
pub mod vl_device;
pub mod flarm_binary;
pub mod flarm;
pub mod flarm_logger;
pub mod generic;
pub mod nmea_out;
pub mod xcom760;
pub mod atr833;
pub mod krt2;
pub mod ar62xx;
pub mod anemoi;
pub mod cailnav;
pub mod free_vario;
pub mod ew;
pub mod cai302;
pub mod nmea_formatter;

use nmea::info::NmeaInfo;

/// Entspricht `Device::ParseNMEA(const char *line, NMEAInfo &info)`.
pub trait Device {
    fn parse_nmea(&mut self, line: &[u8], info: &mut NmeaInfo) -> bool;
}
