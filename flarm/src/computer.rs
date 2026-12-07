// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Computer.cpp/.hpp: abgeleitete Werte der Flarm-Ziele (Ort, Höhe, Steigrate, Kurs, Drehrate, Geschwindigkeit).
use crate::calculations::FlarmCalculations;
use crate::details;
use crate::global::FlarmGlobal;
use basis_core::{RoughAltitude, RoughAngle};
use math_core::Angle;
use nmea::flarm::FlarmData;
use nmea::info::NmeaInfo;

#[derive(Default)]
pub struct FlarmComputer {
    pub flarm_calculations: FlarmCalculations,
}

/// Validity::GetTimeDifference: uint32-Ticks mit Umlauf, dann Sekunden (1/64 s)
fn time_difference(a: u32, b: u32) -> f64 {
    a.wrapping_sub(b) as f64 / 64.0
}

impl FlarmComputer {
    pub fn process(&mut self, g: &FlarmGlobal, flarm: &mut FlarmData, last_flarm: &FlarmData, basic: &NmeaInfo) {
        // Cleanup old calculation instances
        if basic.time_available.is_valid() {
            self.flarm_calculations.clean_up(basic.time);
        }

        if !flarm.is_detected() {
            return;
        }

        let mut north_to_latitude = 0.0;
        let mut east_to_longitude = 0.0;

        if basic.location_available.is_valid() {
            let delta_lat = Angle::degrees(0.01);
            let delta_lon = Angle::degrees(0.01);

            let mut plat = basic.location;
            plat.latitude += delta_lat;
            let mut plon = basic.location;
            plon.longitude += delta_lon;

            let dlat = basic.location.distance_s(&plat);
            let dlon = basic.location.distance_s(&plon);

            // Computer.cpp:39 `fabs(dlat) > 0 && fabs(dlon) > 0` ohne Verzweigung, gleiche Werte (Auswahl per Index);
            // der Nullfall tritt nur bei Abstand 0 auf (Pole, NaN) und ist im Differenztest nicht stabil erreichbar
            let ok = usize::from((dlat.abs() > 0.0) & (dlon.abs() > 0.0));
            north_to_latitude = [0.0, delta_lat.degrees_value() / dlat][ok];
            east_to_longitude = [0.0, delta_lon.degrees_value() / dlon][ok];
        }

        for i in 0..flarm.traffic.size {
            let traffic = &mut flarm.traffic.array[i];

            if !crate::traffic::has_name(traffic)
                && let Some(fname) = details::lookup_callsign(g, traffic.id)
            {
                traffic.name.set(&fname);
            }

            traffic.distance.set(traffic.relative_north.hypot(traffic.relative_east));

            traffic.location_available = basic.location_available.is_valid();
            if traffic.location_available {
                traffic.location.latitude =
                    Angle::degrees(traffic.relative_north * north_to_latitude) + basic.location.latitude;
                traffic.location.longitude =
                    Angle::degrees(traffic.relative_east * east_to_longitude) + basic.location.longitude;
            }

            traffic.altitude_available = basic.gps_altitude_available.is_valid();
            if traffic.altitude_available {
                traffic.altitude = traffic.relative_altitude + RoughAltitude::from_double(basic.gps_altitude);
            }

            traffic.climb_rate_avg30s_available = traffic.altitude_available;
            if traffic.climb_rate_avg30s_available {
                traffic.climb_rate_avg30s =
                    self.flarm_calculations.average_30s(traffic.id, basic.time, traffic.altitude.as_double());
            }

            if traffic.track_received
                && traffic.turn_rate_received
                && traffic.speed_received
                && traffic.climb_rate_received
            {
                continue;
            }

            let last_traffic = match last_flarm.traffic.find_traffic(traffic.id) {
                Some(j) if last_flarm.traffic.array[j].valid.is_valid() => &last_flarm.traffic.array[j],
                _ => continue,
            };

            let dt = time_difference(traffic.valid.last, last_traffic.valid.last);
            if dt > 0.0 {
                if !traffic.climb_rate_received {
                    traffic.climb_rate = (traffic.relative_altitude - last_traffic.relative_altitude) / dt;
                }
            } else if !traffic.climb_rate_received {
                traffic.climb_rate = last_traffic.climb_rate;
            }

            if dt > 0.0 && traffic.location_available && last_traffic.location_available {
                let vec = last_traffic.location.distance_bearing(&traffic.location);

                if !traffic.track_received {
                    traffic.track = RoughAngle::new(vec.bearing);
                }

                if !traffic.turn_rate_received {
                    let turn_rate = (traffic.track - last_traffic.track).to_angle();
                    traffic.turn_rate = turn_rate.as_delta().degrees_value() / dt;
                }

                if !traffic.speed_received {
                    traffic.speed.set(vec.distance / dt);
                }
            } else {
                if !traffic.track_received {
                    traffic.track = last_traffic.track;
                }
                if !traffic.turn_rate_received {
                    traffic.turn_rate = last_traffic.turn_rate;
                }
                if !traffic.speed_received {
                    traffic.speed = last_traffic.speed;
                }
            }
        }
    }
}

