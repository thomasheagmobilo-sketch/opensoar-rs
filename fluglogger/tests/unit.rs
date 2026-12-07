// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Kleine Einzeltests für Stellen, die der Differenztest gegen die C++-Referenz nicht erreicht
//! (Standardkonstruktoren, Android-Zweig des Gerätenamens, Abfrage `IsEnabled`).

use fluglogger::f_record::LoggerFRecord;
use fluglogger::flight_logger::FlightLogger;
use fluglogger::logger::Logger;
use fluglogger::logger_impl::{LoggerImpl, gps_device_name, gps_device_name_for, port_type, uses_driver};
use fluglogger::nmea_logger::NmeaLogger;
use fluglogger::ring_buffer::OverwritingRingBuffer;

#[test]
fn standardkonstruktoren() {
    assert!(!Logger::default().is_logger_active());
    assert!(!LoggerImpl::default().is_active());
    let _ = LoggerFRecord::default();
    let _ = FlightLogger::default();
    let mut rb: OverwritingRingBuffer<u32, 3> = OverwritingRingBuffer::default();
    rb.push(1);
    assert!(!NmeaLogger::default().is_enabled());
}

#[test]
fn nmea_logger_schalter() {
    let mut n = NmeaLogger::new();
    assert!(!n.is_enabled());
    n.enable();
    assert!(n.is_enabled());
    n.toggle_enabled();
    assert!(!n.is_enabled());
}

#[test]
fn geraetename_android() {
    // nur auf Android: interner GPS; sonst "Unknown" (GetGPSDeviceName, #ifdef ANDROID)
    assert_eq!(gps_device_name_for(true, false, port_type::INTERNAL, b""), b"Internal GPS (Android)");
    assert_eq!(gps_device_name_for(false, false, port_type::INTERNAL, b""), b"Unknown");
    assert_eq!(gps_device_name_for(true, true, port_type::INTERNAL, b""), b"Simulator");
    assert_eq!(gps_device_name_for(true, false, port_type::USB_SERIAL, b"LX\0zz"), b"LX");
    assert_eq!(gps_device_name(false, port_type::DISABLED, b"x"), b"Unknown");
    assert!(uses_driver(port_type::USB_SERIAL));
}
