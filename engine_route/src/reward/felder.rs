// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Eingaben des Planers als Traits. Koordinaten: ebene Meter (x nach Osten, y nach Norden), Zeit in Sekunden
// (Uhrzeit = Planzeit + Uhr-Versatz). Hoehen in m MSL.

/// Ort in der Planungsebene (Meter).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Punkt {
    pub x: f64,
    pub y: f64,
}

/// Nutzbare Steigrate (m/s) an Ort und Zeit; Werte <= 0 oder unter der Mindeststeigrate bieten keine Steigkante.
pub trait RewardField {
    fn steigrate(&self, ort: Punkt, zeit_s: f64) -> f64;
}

/// Landbare Orte (Aussenlande-Reserve).
pub trait LandableField {
    fn landbar(&self, ort: Punkt) -> bool;
}

/// Gelaendehoehe in m MSL (Bodenabstand).
pub trait TerrainField {
    fn hoehe(&self, ort: Punkt) -> f64;
}

/// Zeitabhaengig gesperrte Punkte (Luftraum, Absprung, Gewitter).
pub trait HazardField {
    fn gesperrt(&self, ort: Punkt, zeit_s: f64) -> bool;
}

/// Vertrauen 0..1; daempft die Steigrate (Werte ausserhalb werden begrenzt).
pub trait ConfidenceField {
    fn vertrauen(&self, ort: Punkt, zeit_s: f64) -> f64;
}

/// Gebuendelte, jeweils optionale Felder. Ohne Reward-Feld gibt es nur Gleitkanten.
#[derive(Clone, Copy, Default)]
pub struct Felder<'a> {
    pub reward: Option<&'a dyn RewardField>,
    pub landbar: Option<&'a dyn LandableField>,
    pub gelaende: Option<&'a dyn TerrainField>,
    pub gefahr: Option<&'a dyn HazardField>,
    pub vertrauen: Option<&'a dyn ConfidenceField>,
}
