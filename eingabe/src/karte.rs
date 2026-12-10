// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputEventsMap.cpp (Stand acfb7099)
//
// Nur die Logik. Wirkungen nach außen gehen in Originalreihenfolge als `KartenAufruf` an `KartenHost`.

use profile_core::number_parser::strtod;
use std::f64::consts::SQRT_2;

/// Wirkungen in Originalreihenfolge
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KartenAufruf {
    /// `Message::AddMessage(text)`
    Meldung(&'static str),
    /// `Profile::Set(ProfileKeys::AutoZoom, wert)`
    ProfilAutoZoom(bool),
    /// `UIGlobals::GetMap()->SetPan(false)`
    SetPanAus,
    ActionSendMapSettings(bool),
    XcSendMapSettings(bool),
    TogglePan,
    EnterPan,
    LeavePan,
    /// `SetLocation(projection.ScreenToGeo({x, y}))`: der Host rechnet um
    SetLocationBildpunkt(i32, i32),
    SetMapScale(f64),
    QuickRedraw,
}

/// Gelesene bzw. geänderte Karteneinstellungen
#[derive(Debug, Clone, Copy, Default)]
pub struct KartenEinstellungen {
    pub auto_zoom_enabled: bool,
    pub circle_zoom_enabled: bool,
}

/// Schnittstelle zu Karte, Projektion und Seitenverwaltung
pub trait KartenHost {
    fn einstellungen(&mut self) -> &mut KartenEinstellungen;
    fn aufruf(&mut self, a: KartenAufruf);
    /// `PageActions::ShowMap() != nullptr` (schaltet ggf. auf die Karte um)
    fn show_map(&mut self) -> bool;
    /// `UIGlobals::GetMap() != nullptr`
    fn has_map(&self) -> bool;
    /// `UIGlobals::GetMapIfActive()`: None = nullptr, sonst `IsPanning()` der Karte
    fn active_map_panning(&self) -> Option<bool>;
    /// `VisibleProjection().IsValid()`
    fn projection_valid(&self) -> bool;
    /// `projection.GetScreenOrigin()`
    fn screen_origin(&self) -> (i32, i32);
    /// `Layout::FastScale(v)`
    fn fast_scale(&self, v: i32) -> i32;
    fn map_scale(&self) -> f64;
    fn have_scale_list(&self) -> bool;
    fn step_map_scale(&self, value: f64, step: i32) -> f64;
    /// `display_mode == DisplayMode::CIRCLING`
    fn circling(&self) -> bool;
    /// `IsPanning()` (Pan.hpp)
    fn is_panning(&self) -> bool;
    /// `glide_polar_task.GetVMin()`
    fn v_min(&self) -> f64;
    /// `Units::ToSysDistance(v)`
    fn to_sys_distance(&self, v: f64) -> f64;
}

/// `eventZoom`
pub fn zoom<H: KartenHost + ?Sized>(h: &mut H, misc: &[u8]) {
    match misc {
        b"auto toggle" => auto_zoom(h, -1),
        b"auto on" => auto_zoom(h, 1),
        b"auto off" => auto_zoom(h, 0),
        b"auto show" => {
            let t = if h.einstellungen().auto_zoom_enabled { "Auto. zoom on" } else { "Auto. zoom off" };
            h.aufruf(KartenAufruf::Meldung(t));
        }
        b"slowout" | b"out" | b"-" => scale_zoom(h, -1),
        b"slowin" | b"in" | b"+" => scale_zoom(h, 1),
        b"--" => scale_zoom(h, -2),
        b"++" => scale_zoom(h, 2),
        b"circlezoom toggle" => {
            let e = h.einstellungen();
            e.circle_zoom_enabled = !e.circle_zoom_enabled;
        }
        b"circlezoom on" => h.einstellungen().circle_zoom_enabled = true,
        b"circlezoom off" => h.einstellungen().circle_zoom_enabled = false,
        b"circlezoom show" => {
            let t = if h.einstellungen().circle_zoom_enabled { "Circling zoom on" } else { "Circling zoom off" };
            h.aufruf(KartenAufruf::Meldung(t));
        }
        _ => {
            let (zoom, end) = strtod(misc, 0);
            if end == 0 {
                return;
            }
            let v = h.to_sys_distance(zoom);
            set_zoom(h, v);
        }
    }
    h.aufruf(KartenAufruf::XcSendMapSettings(true));
}

/// `eventPan`
pub fn pan<H: KartenHost + ?Sized>(h: &mut H, misc: &[u8]) {
    match misc {
        b"toggle" => h.aufruf(KartenAufruf::TogglePan),
        b"on" => h.aufruf(KartenAufruf::EnterPan),
        b"off" => h.aufruf(KartenAufruf::LeavePan),
        b"up" => pan_cursor(h, 0, 1),
        b"down" => pan_cursor(h, 0, -1),
        b"left" => pan_cursor(h, 1, 0),
        b"right" => pan_cursor(h, -1, 0),
        _ => {}
    }
    h.aufruf(KartenAufruf::XcSendMapSettings(true));
}

/// `sub_PanCursor`
pub fn pan_cursor<H: KartenHost + ?Sized>(h: &mut H, dx: i32, dy: i32) {
    if h.active_map_panning() != Some(true) || !h.projection_valid() {
        return;
    }
    let (mut x, mut y) = h.screen_origin();
    x = x.wrapping_sub(dx.wrapping_mul(h.fast_scale(40)));
    y = y.wrapping_sub(dy.wrapping_mul(h.fast_scale(40)));
    h.aufruf(KartenAufruf::SetLocationBildpunkt(x, y));
    h.aufruf(KartenAufruf::QuickRedraw);
}

/// `sub_AutoZoom`: -1 umschalten, 0 aus, sonst an
pub fn auto_zoom<H: KartenHost + ?Sized>(h: &mut H, vswitch: i32) {
    let e = h.einstellungen();
    e.auto_zoom_enabled = if vswitch == -1 { !e.auto_zoom_enabled } else { vswitch != 0 };
    let an = e.auto_zoom_enabled;
    h.aufruf(KartenAufruf::ProfilAutoZoom(an));
    if an && h.has_map() {
        h.aufruf(KartenAufruf::SetPanAus);
    }
    h.aufruf(KartenAufruf::ActionSendMapSettings(true));
}

/// `sub_SetZoom`
pub fn set_zoom<H: KartenHost + ?Sized>(h: &mut H, value: f64) {
    if !h.show_map() {
        return;
    }
    let circling = h.circling();
    let e = *h.einstellungen();
    if e.auto_zoom_enabled && !(circling && e.circle_zoom_enabled) && !h.is_panning() {
        h.einstellungen().auto_zoom_enabled = false;
        h.aufruf(KartenAufruf::ProfilAutoZoom(false));
        h.aufruf(KartenAufruf::Meldung("Auto. zoom off"));
    }
    let two_min = h.v_min() * 120.0 / 10.0;
    const SCALE_100M: f64 = 10.0;
    const SCALE_1600KM: f64 = 160000.0;
    // std::max und std::clamp: NaN und min > max verhalten sich wie im Original (f64::clamp würde abbrechen)
    let min = if circling || two_min <= SCALE_100M || two_min.is_nan() { SCALE_100M } else { two_min };
    let v = if value < min {
        min
    } else if SCALE_1600KM < value {
        SCALE_1600KM
    } else {
        value
    };
    h.aufruf(KartenAufruf::SetMapScale(v));
    h.aufruf(KartenAufruf::QuickRedraw);
}

/// `sub_ScaleZoom`
pub fn scale_zoom<H: KartenHost + ?Sized>(h: &mut H, vswitch: i32) {
    if !h.show_map() || !h.projection_valid() {
        return;
    }
    let mut value = h.map_scale();
    if h.have_scale_list() {
        value = h.step_map_scale(value, -vswitch);
    } else {
        match vswitch {
            1 => value /= SQRT_2,
            -1 => value *= SQRT_2,
            2 => value /= 2.0,
            -2 => value *= 2.0,
            _ => {}
        }
    }
    set_zoom(h, value);
}

/// Führt das Ereignis aus, falls es in InputEventsMap.cpp steht
pub fn ausfuehren<H: KartenHost + ?Sized>(h: &mut H, name: &str, misc: &[u8]) -> bool {
    match name {
        "eventZoom" => zoom(h, misc),
        "eventPan" => pan(h, misc),
        _ => return false,
    }
    true
}
