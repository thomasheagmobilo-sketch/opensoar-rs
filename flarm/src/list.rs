// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/List.hpp/.cpp: Abfragen über nmea::flarm::TrafficList. Zeiger des Originals sind Indizes in die Liste;
//! `None` ist der Nullzeiger.
use basis_core::RoughDistance;
use nmea::flarm::TrafficList;
use profile_core::cstr::{c_str, string_is_equal};

pub fn active_traffic_count(l: &TrafficList) -> u32 {
    l.size as u32
}

/// FindTraffic(const char *name): name.equals(name) = strcmp
pub fn find_traffic_by_name(l: &TrafficList, name: &[u8]) -> Option<usize> {
    (0..l.size).find(|&i| string_is_equal(l.array[i].name.as_bytes(), c_str(name)))
}

/// PreviousTraffic: der Eintrag vor `t`; bei nicht gefundenem `t` nullptr
pub fn previous_traffic(l: &TrafficList, t: Option<usize>) -> Option<usize> {
    let mut ret = None;
    for i in 0..l.size {
        if Some(i) == t {
            return ret;
        }
        ret = Some(i);
    }
    None
}

/// NextTraffic: der Eintrag nach `t`
pub fn next_traffic(l: &TrafficList, t: Option<usize>) -> Option<usize> {
    let mut found = false;
    for i in 0..l.size {
        if Some(i) == t {
            found = true;
        } else if found {
            return Some(i);
        }
    }
    None
}

pub fn first_traffic(l: &TrafficList) -> Option<usize> {
    if l.size == 0 { None } else { Some(0) }
}

pub fn last_traffic(l: &TrafficList) -> Option<usize> {
    if l.size == 0 { None } else { Some(l.size - 1) }
}

/// FindMaximumAlert: höchste Alarmstufe, bei Gleichstand die kleinere Entfernung; bei erneutem Gleichstand gewinnt der frühere
pub fn find_maximum_alert(l: &TrafficList) -> Option<usize> {
    let mut alert: Option<usize> = None;
    for i in 0..l.size {
        let t = &l.array[i];
        if t.alarm_level != 0 {
            match alert {
                None => alert = Some(i),
                Some(a) => {
                    let o = &l.array[a];
                    if (t.alarm_level as u32) > (o.alarm_level as u32)
                        || (t.alarm_level == o.alarm_level && t.distance < o.distance)
                    {
                        alert = Some(i);
                    }
                }
            }
        }
    }
    alert
}

/// TrafficIndex (clang-Zweig USE_LIST_ITERATOR=1): Index des ersten Eintrags mit gleicher Id, sonst 0
pub fn traffic_index(l: &TrafficList, t: usize) -> u32 {
    let id = l.array[t].id;
    // t selbst hat diese Id: die Suche findet immer einen Eintrag (der Rückfall 0 des Originals ist unerreichbar)
    (0..l.size).position(|i| l.array[i].id == id).unwrap_or_default() as u32
}

/// InCloseRange: irgendein Eintrag mit distance < 4000
pub fn in_close_range(l: &TrafficList) -> bool {
    let limit = RoughDistance::new(4000.0);
    (0..l.size).any(|i| l.array[i].distance < limit)
}
