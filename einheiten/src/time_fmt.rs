// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/TimeFormatter.cpp vollständig.
use crate::cfmt::{Arg, sprintf, uround_c};
use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime};

/// duration_cast<seconds>(double) (Abschneiden zur Null), dann `unsigned` (Wrap) und `% 86400`.
fn broken_time_checked(secs: i64) -> BrokenTime {
    BrokenTime::from_second_of_day_checked(secs as u32)
}

/// FormatISO8601(char *, const BrokenDate &)
pub fn format_iso8601_date(date: &BrokenDate) -> Vec<u8> {
    sprintf(
        "%04u-%02u-%02u",
        &[Arg::u(date.year as u64), Arg::u(date.month as u64), Arg::u(date.day as u64)],
    )
}

/// FormatISO8601(char *, const BrokenDateTime &)
pub fn format_iso8601_date_time(stamp: &BrokenDateTime) -> Vec<u8> {
    sprintf(
        "%04u-%02u-%02uT%02u:%02u:%02uZ",
        &[
            Arg::u(stamp.date.year as u64),
            Arg::u(stamp.date.month as u64),
            Arg::u(stamp.date.day as u64),
            Arg::u(stamp.time.hour as u64),
            Arg::u(stamp.time.minute as u64),
            Arg::u(stamp.time.second as u64),
        ],
    )
}

/// FormatISO8601(char *, const time_t &): `strftime("%Y-%m-%dT%H:%M:%SZ")` auf gmtime, strncpy 21.
pub fn format_iso8601_time_t(stamp: i64) -> Vec<u8> {
    let dt = BrokenDateTime::from_unix_time(stamp);
    let mut s = format_iso8601_date_time(&dt);
    s.truncate(20);
    s
}

fn with_sign(negative: bool, mut rest: Vec<u8>) -> Vec<u8> {
    if negative {
        let mut v = vec![b'-'];
        v.append(&mut rest);
        v
    } else {
        rest
    }
}

/// FormatTime(buffer, FloatDuration)
pub fn format_time(time: f64) -> Vec<u8> {
    let negative = time < 0.0;
    let t = if negative { -time } else { time };
    let bt = broken_time_checked(t as i64);
    with_sign(
        negative,
        sprintf("%02u:%02u:%02u", &[Arg::u(bt.hour as u64), Arg::u(bt.minute as u64), Arg::u(bt.second as u64)]),
    )
}

/// FormatTimeLong(buffer, FloatDuration)
pub fn format_time_long(time: f64) -> Vec<u8> {
    let negative = time < 0.0;
    let mut t = if negative { -time } else { time };
    let bt = broken_time_checked(t as i64);
    t -= t.trunc();
    let millisecond = uround_c(t * 1000.0);
    with_sign(
        negative,
        sprintf(
            "%02u:%02u:%02u.%03u",
            &[Arg::u(bt.hour as u64), Arg::u(bt.minute as u64), Arg::u(bt.second as u64), Arg::u(millisecond as u64)],
        ),
    )
}

/// FormatSignedTimeHHMM(buffer, seconds)
pub fn format_signed_time_hhmm(time: i64) -> Vec<u8> {
    let negative = time < 0;
    let t = if negative { -time } else { time };
    let bt = broken_time_checked(t);
    with_sign(negative, sprintf("%02u:%02u", &[Arg::u(bt.hour as u64), Arg::u(bt.minute as u64)]))
}

/// FormatTimeTwoLines(buffer1, buffer2, seconds)
pub fn format_time_two_lines(time: i64) -> (Vec<u8>, Vec<u8>) {
    if time >= 24 * 3600 {
        return (b">24h".to_vec(), Vec::new());
    }
    if time <= -24 * 3600 {
        return (b"<-24h".to_vec(), Vec::new());
    }
    let negative = time < 0;
    let t = if negative { -time } else { time };
    let bt = BrokenTime::from_since_midnight(t);
    if bt.hour > 0 {
        (
            with_sign(negative, sprintf("%02u:%02u", &[Arg::u(bt.hour as u64), Arg::u(bt.minute as u64)])),
            sprintf("%02u", &[Arg::u(bt.second as u64)]),
        )
    } else {
        (
            with_sign(negative, sprintf("%02u'%02u", &[Arg::u(bt.minute as u64), Arg::u(bt.second as u64)])),
            Vec::new(),
        )
    }
}

/// CalculateTimespanComponents
fn calculate_timespan_components(mut timespan: u32) -> (u32, u32, u32, u32) {
    let days = if timespan >= 24 * 60 * 60 {
        let d = timespan / (24 * 60 * 60);
        timespan -= d * (24 * 60 * 60);
        d
    } else {
        0
    };
    let hours = if timespan >= 60 * 60 {
        let h = timespan / (60 * 60);
        timespan -= h * (60 * 60);
        h
    } else {
        0
    };
    let minutes = if timespan >= 60 {
        let m = timespan / 60;
        timespan -= m * 60;
        m
    } else {
        0
    };
    (days, hours, minutes, timespan)
}

/// FormatTimespanSmart(buffer, seconds, max_tokens, separator)
pub fn format_timespan_smart(timespan: i64, max_tokens: u32, separator: &[u8]) -> Vec<u8> {
    assert!(max_tokens > 0 && max_tokens <= 4);

    let (days, hours, minutes, seconds) = calculate_timespan_components(timespan.unsigned_abs() as u32);

    let mut token = 0u32;
    let (mut show_days, mut show_hours, mut show_minutes, mut show_seconds) = (false, false, false, false);

    if days != 0 {
        show_days = true;
        token += 1;
    }

    if token < max_tokens {
        if hours != 0 {
            show_hours = true;
            token += 1;
        } else if token != 0 {
            if (token + 1 < max_tokens && minutes != 0) || (token + 2 < max_tokens && seconds != 0) {
                show_hours = true;
            }
            token += 1;
        }
    }

    if token < max_tokens {
        if minutes != 0 {
            show_minutes = true;
            token += 1;
        } else if token != 0 {
            if token + 1 < max_tokens && seconds != 0 {
                show_minutes = true;
            }
            token += 1;
        }
    }

    if token < max_tokens && (seconds != 0 || token == 0) {
        show_seconds = true;
    }

    let mut buffer: Vec<u8> = Vec::new();
    // Original: `*buffer = '-'; buffer++;` - StringIsEmpty(buffer) prüft danach NUR den Teil hinter dem Minuszeichen.
    let start = usize::from(timespan < 0);
    if timespan < 0 {
        buffer.push(b'-');
    }

    let append = |show: bool, text: Vec<u8>, buffer: &mut Vec<u8>| {
        if show {
            if buffer.len() > start {
                buffer.extend_from_slice(separator);
            }
            buffer.extend_from_slice(&text);
        }
    };
    // Tage: kein Trenner-Test im Original (Puffer ist dort leer oder nur "-"); StringIsEmpty gilt erst ab Stunden.
    if show_days {
        buffer.extend_from_slice(&sprintf("%u days", &[Arg::u(days as u64)]));
    }
    append(show_hours, sprintf("%u h", &[Arg::u(hours as u64)]), &mut buffer);
    append(show_minutes, sprintf("%u min", &[Arg::u(minutes as u64)]), &mut buffer);
    append(show_seconds, sprintf("%u sec", &[Arg::u(seconds as u64)]), &mut buffer);
    buffer
}
