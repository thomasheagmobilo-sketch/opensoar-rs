// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputQueue.cpp (nur die Warteschlangenlogik;
// Mutex und InMainThread-Prüfung entfallen, es gibt hier nur einen Aufrufer)

pub const MAX_GCE_QUEUE: usize = 10;
pub const MAX_NMEA_QUEUE: usize = 10;

/// Die beiden Warteschlangen. Wie die statischen Felder des Originals zunächst mit 0 belegt (nicht -1):
/// erst clear_queues() macht sie leer.
pub struct InputQueues {
    pub gce_queue: [i32; MAX_GCE_QUEUE],
    pub nmea_queue: [i32; MAX_NMEA_QUEUE],
}

impl Default for InputQueues {
    fn default() -> Self {
        Self::new()
    }
}

impl InputQueues {
    pub fn new() -> Self {
        InputQueues { gce_queue: [0; MAX_GCE_QUEUE], nmea_queue: [0; MAX_NMEA_QUEUE] }
    }

    /// InputEvents::ClearQueues()
    pub fn clear_queues(&mut self) {
        self.gce_queue = [-1; MAX_GCE_QUEUE];
        self.nmea_queue = [-1; MAX_NMEA_QUEUE];
    }

    /// InputEvents::processNmea(): erster freier Platz, bei voller Schlange wird verworfen
    pub fn process_nmea(&mut self, ne_id: u32) -> bool {
        for q in self.nmea_queue.iter_mut() {
            if *q == -1 {
                *q = ne_id as i32;
                break;
            }
        }
        true
    }

    /// InputEvents::processGlideComputer()
    pub fn process_glide_computer(&mut self, gce_id: u32) -> bool {
        for q in self.gce_queue.iter_mut() {
            if *q == -1 {
                *q = gce_id as i32;
                break;
            }
        }
        true
    }

    /// InputEvents::DoQueuedEvents(): erst die GCE-Schlange (Kopie, danach leer), dann die NMEA-Schlange in Indexreihenfolge
    pub fn do_queued_events(&mut self, mut gce_real: impl FnMut(u32), mut nmea_real: impl FnMut(u32)) {
        let copy = self.gce_queue;
        self.gce_queue = [-1; MAX_GCE_QUEUE];
        for &id in copy.iter() {
            if id != -1 {
                gce_real(id as u32);
            }
        }
        for i in 0..MAX_NMEA_QUEUE {
            if self.nmea_queue[i] != -1 {
                let id = self.nmea_queue[i];
                self.nmea_queue[i] = -1;
                nmea_real(id as u32);
            }
        }
    }
}
