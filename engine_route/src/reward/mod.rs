// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Reward-Routenplaner (Punkt-zu-Punkt): sucht den Weg mit minimaler Zeit ueber ein Steigwert-Feld.
// Stufen A (A*), B (Heuristik), C (Hoehendominanz + Aussenlande-Reserve), D (Zeitdimension + Wartekanten).

pub mod felder;
pub mod parameter;
pub mod planer;
pub mod planer_exakt;
pub mod planer_wert;
pub mod referenz;
pub mod risiko;
pub mod speicher;

pub use felder::{ConfidenceField, Felder, HazardField, LandableField, Punkt, RewardField, TerrainField};
pub use parameter::{Aufgabe, Gebiet, Genau, Gleitpolare, Parameter, PlanerFehler, Risiko, Stufen, Wind};
pub use planer::{Abbruch, Art, Ergebnis, KEINE_LOESUNG, Pfadpunkt, gleitgeschwindigkeit, heuristik, plane};
pub use planer_wert::{Schranken, plane_schranken};
pub use referenz::{RefErgebnis, referenz};
pub use speicher::Zwischenspeicher;
