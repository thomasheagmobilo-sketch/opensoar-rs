// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/NmeaReplay.cpp/.hpp`

use crate::abstract_replay::AbstractReplay;
use crate::line_reader::{LineReader, cstr};
use basis_core::TimeStamp;
use basis_core::time::ReplayClock;
use device_drivers::Device;
use nmea::info::NmeaInfo;
use nmea::parser::NmeaParser;

pub struct NmeaReplay {
    reader: Box<dyn LineReader>,
    parser: NmeaParser,
    /// `Device *device`: `None`, wenn der Treiber kein `CreateOnPort` hat.
    device: Option<Box<dyn Device>>,
    clock: ReplayClock,
}

impl NmeaReplay {
    /// Das Original sucht den Treiber über `FindDriverByName(config.driver_name)` und ruft
    /// `CreateOnPort` mit leerer Konfiguration und `NullPort` auf. `Device/Register.cpp` gehört nicht zu
    /// `src/Replay`; der Aufrufer reicht das fertige Gerät herein (`None` = Treiber ohne `CreateOnPort`).
    pub fn new(reader: Box<dyn LineReader>, device: Option<Box<dyn Device>>) -> Self {
        let mut parser = NmeaParser::new();
        parser.real = false; // parser->SetReal(false)
        let mut clock = ReplayClock::new();
        clock.reset();
        Self { reader, parser, device, clock }
    }

    fn parse_line(&mut self, line: &[u8], data: &mut NmeaInfo) -> bool {
        data.clock = self.clock.next_clock(if data.time_available.is_valid() {
            data.time
        } else {
            TimeStamp::undefined()
        });

        let by_device = match self.device.as_mut() {
            Some(device) => device.parse_nmea(line, data),
            None => false,
        };
        if by_device || self.parser.parse_line(line, data) {
            data.gps.replay = true;
            data.alive.update(data.clock);
            true
        } else {
            false
        }
    }

    fn read_until_rmc(&mut self, data: &mut NmeaInfo) -> bool {
        while let Some(raw) = self.reader.read_line() {
            let buffer = cstr(&raw);
            self.parse_line(buffer, data);

            if (buffer.len() >= 6 && buffer.starts_with(b"$G") && buffer[3..].starts_with(b"RMC"))
                || buffer.starts_with(b"$FLYSEN")
            {
                return true;
            }
        }
        false
    }
}

impl AbstractReplay for NmeaReplay {
    fn update(&mut self, data: &mut NmeaInfo) -> bool {
        self.read_until_rmc(data)
    }
}
