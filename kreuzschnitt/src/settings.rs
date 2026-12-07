// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/AirspaceRendererSettings.{hpp,cpp}: nur die Felder, die Vertikalschnitt und AirspaceLook lesen
//! (black_outline, classes[].display/border_color/fill_color/border_width/fill_mode). Weggelassen: enable, altitude_mode,
//! clip_altitude, fill_mode (global), label_selection (werden im Vertikalschnitt nie gelesen).

use engine_airspace::class::AirspaceClass;

/// `AIRSPACECLASSCOUNT`
pub const AIRSPACE_CLASS_COUNT: usize = 47;

/// `RGB8Color`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb8 {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `RGB8Color::Darken()`
    pub const fn darken(self) -> Self {
        Self { r: self.r >> 1, g: self.g >> 1, b: self.b >> 1 }
    }
}

pub const RGB8_LIGHT_GRAY: Rgb8 = Rgb8::new(0xc0, 0xc0, 0xc0);
pub const RGB8_RED: Rgb8 = Rgb8::new(0xff, 0x00, 0x00);
pub const RGB8_MAGENTA: Rgb8 = Rgb8::new(0xff, 0x00, 0xff);
pub const RGB8_GRAYISH_VIOLET: Rgb8 = Rgb8::new(0xb3, 0xa8, 0xd0);

/// `AirspaceClassRendererSettings::FillMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassFillMode {
    All = 0,
    Padding = 1,
    None = 2,
}

impl ClassFillMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::All,
            1 => Self::Padding,
            _ => Self::None,
        }
    }
}

/// `AirspaceClassRendererSettings`
#[derive(Clone, Copy, Debug)]
pub struct AirspaceClassRendererSettings {
    pub display: bool,
    pub border_color: Rgb8,
    pub fill_color: Rgb8,
    pub border_width: u32,
    pub fill_mode: ClassFillMode,
}

impl AirspaceClassRendererSettings {
    /// `SetDefaults()`
    pub fn set_defaults(&mut self) {
        self.display = true;
        self.border_color = RGB8_RED;
        self.fill_color = RGB8_RED;
        self.border_width = 2;
        self.fill_mode = ClassFillMode::Padding;
    }

    /// `SetColors(color)`
    pub fn set_colors(&mut self, color: Rgb8) {
        self.border_color = color;
        self.fill_color = color;
    }
}

/// `AirspaceRendererSettings` (Auszug, siehe Kopf)
#[derive(Clone, Debug)]
pub struct AirspaceRendererSettings {
    pub black_outline: bool,
    pub classes: [AirspaceClassRendererSettings; AIRSPACE_CLASS_COUNT],
}

impl AirspaceRendererSettings {
    /// Entspricht einem nullgefüllten Objekt (`memset 0`), wie es der C++-Treiber anlegt.
    pub fn zeroed() -> Self {
        let c = AirspaceClassRendererSettings {
            display: false,
            border_color: Rgb8::new(0, 0, 0),
            fill_color: Rgb8::new(0, 0, 0),
            border_width: 0,
            fill_mode: ClassFillMode::All,
        };
        Self { black_outline: false, classes: [c; AIRSPACE_CLASS_COUNT] }
    }

    /// `SetDefaults()` (Palette der WeGlide-CoPilot-Fassung)
    pub fn set_defaults(&mut self) {
        use AirspaceClass as C;
        self.black_outline = false;
        for it in self.classes.iter_mut() {
            it.set_defaults();
        }
        self.classes[C::CLASSG as usize].display = false;
        let as_red_a = Rgb8::new(197, 40, 40);
        let as_red = Rgb8::new(192, 40, 40);
        let as_orange_b = Rgb8::new(192, 80, 40);
        let as_orange_c = Rgb8::new(192, 120, 40);
        let as_orange_d = Rgb8::new(192, 160, 40);
        let as_yellow = Rgb8::new(255, 233, 34);
        let as_fis = Rgb8::new(255, 196, 34);
        let table: [(C, Rgb8); 47] = [
            (C::OTHER, RGB8_MAGENTA),
            (C::RESTRICTED, as_red),
            (C::PROHIBITED, as_red),
            (C::DANGER, as_red),
            (C::CLASSA, as_red_a),
            (C::CLASSB, as_orange_b),
            (C::CLASSC, as_orange_c),
            (C::CLASSD, as_orange_d),
            (C::NOGLIDER, as_red),
            (C::CTR, as_red),
            (C::WAVE, as_yellow),
            // HasColors() ist auf Android/Linux true (Asset.hpp:207 `return !IsKobo()`), Zweig RGB8_MAGENTA unerreichbar
            (C::AATASK, as_yellow),
            (C::CLASSE, as_orange_d),
            (C::CLASSF, as_orange_d),
            (C::TMZ, as_orange_b),
            (C::CLASSG, RGB8_GRAYISH_VIOLET),
            (C::MATZ, as_orange_b),
            (C::RMZ, as_orange_b),
            (C::UNCLASSIFIED, RGB8_MAGENTA.darken()),
            (C::TMA, as_orange_d),
            (C::TRA, as_red),
            (C::TSA, as_red),
            (C::FIR, as_fis),
            (C::UIR, as_fis),
            (C::ADIZ, as_red),
            (C::ATZ, as_red),
            (C::AWY, as_orange_d),
            (C::MTR, RGB8_LIGHT_GRAY),
            (C::ALERT, as_fis),
            (C::WARNING, as_fis),
            (C::PROTECTED, as_yellow),
            (C::HTZ, as_yellow),
            (C::GLIDING_SECTOR, as_yellow),
            (C::TRP, as_red),
            (C::TIZ, as_fis),
            (C::TIA, as_fis),
            (C::MTA, as_fis),
            (C::CTA, as_orange_d),
            (C::ACC_SECTOR, as_orange_d),
            (C::AERIAL_SPORTING_RECREATIONAL, as_yellow),
            (C::OVERFLIGHT_RESTRICTION, as_red),
            (C::MRT, as_red),
            (C::TFR, as_red),
            (C::VFR_SECTOR, as_orange_d),
            (C::FIS_SECTOR, as_fis),
            (C::LTA, as_orange_d),
            (C::UTA, as_orange_d),
        ];
        for (c, color) in table {
            self.classes[c as usize].set_colors(color);
        }
    }
}
