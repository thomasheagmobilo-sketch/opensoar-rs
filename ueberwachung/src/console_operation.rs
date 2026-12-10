// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! `src/Operation/ConsoleOperationEnvironment`: Fortschritt und Texte auf Standardausgabe/-fehler.
//! `printf`/`fprintf(stderr)` gehen hier an frei wählbare Schreiber, damit die Ausgabe vergleichbar ist.
use crate::operation::{
    CancelHandler, OperationEnvironment, ProgressListener, QuietOperationEnvironment, SteadyDuration,
};
use std::io::Write;

/// `ConsoleOperationEnvironment` (abgeleitet von `QuietOperationEnvironment`).
pub struct ConsoleOperationEnvironment {
    quiet: QuietOperationEnvironment,
    out: Box<dyn Write>,
    err: Box<dyn Write>,
    /// Im Original uninitialisiert (UB vor `SetProgressRange`); der Treiber des Originals nullt es.
    range: u32,
}

impl ConsoleOperationEnvironment {
    /// `out` = stdout, `err` = stderr.
    pub fn new(out: Box<dyn Write>, err: Box<dyn Write>) -> Self {
        Self { quiet: QuietOperationEnvironment, out, err, range: 0 }
    }
}

impl ProgressListener for ConsoleOperationEnvironment {
    fn set_progress_range(&mut self, range: u32) {
        self.range = range;
    }
    fn set_progress_position(&mut self, position: u32) {
        // `position * 100 / range` in unsigned (umlaufend); range == 0 ist im Original undefiniert (hier Panik).
        let percent = position.wrapping_mul(100) / self.range;
        let _ = self.out.write_all(format!("{percent:4}%\n").as_bytes());
    }
}

impl OperationEnvironment for ConsoleOperationEnvironment {
    fn is_cancelled(&self) -> bool {
        self.quiet.is_cancelled()
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        self.quiet.set_cancel_handler(handler);
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        self.quiet.sleep(duration);
    }
    fn set_error_message(&mut self, text: &str) {
        let _ = self.err.write_all(format!("ERROR: {text}\n").as_bytes());
    }
    fn set_text(&mut self, text: &str) {
        let _ = self.out.write_all(format!("{text}\n").as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Sink(Rc<RefCell<Vec<u8>>>);
    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    type Buf = Rc<RefCell<Vec<u8>>>;

    fn env() -> (ConsoleOperationEnvironment, Buf, Buf) {
        let o: Buf = Rc::new(RefCell::new(Vec::new()));
        let e: Buf = Rc::new(RefCell::new(Vec::new()));
        (ConsoleOperationEnvironment::new(Box::new(Sink(o.clone())), Box::new(Sink(e.clone()))), o, e)
    }

    #[test]
    fn text_fehler_und_prozent_gehen_an_die_richtigen_ausgaben() {
        let (mut c, o, e) = env();
        c.set_text("hallo");
        c.set_error_message("kaputt");
        c.set_progress_range(8);
        c.set_progress_position(1);
        c.set_progress_position(8);
        assert_eq!(String::from_utf8(o.borrow().clone()).unwrap(), "hallo\n  12%\n 100%\n");
        assert_eq!(String::from_utf8(e.borrow().clone()).unwrap(), "ERROR: kaputt\n");
    }

    #[test]
    fn prozent_rechnet_unsigned_umlaufend() {
        let (mut c, o, _) = env();
        c.set_progress_range(7);
        // 0x0300_0000 * 100 laeuft ueber 32 Bit; das Original rechnet in unsigned
        let p: u32 = 0x0300_0000;
        c.set_progress_position(p);
        assert_eq!(String::from_utf8(o.borrow().clone()).unwrap(), format!("{:4}%\n", p.wrapping_mul(100) / 7));
        assert_ne!(u64::from(p) * 100 / 7, u64::from(p.wrapping_mul(100) / 7));
    }

    #[test]
    fn abbruch_ist_nie_gesetzt_und_sleep_wird_aufgezeichnet() {
        let (mut c, _, _) = env();
        assert!(!c.is_cancelled());
        c.set_cancel_handler(Box::new(|| {}));
        let log = Rc::new(RefCell::new(Vec::new()));
        crate::operation::set_sleep_log(Some(log.clone()));
        c.sleep(2_500_000);
        crate::operation::set_sleep_log(None);
        assert_eq!(log.borrow().as_slice(), &[crate::operation::OpEvent::Slept(2)]);
    }

    #[test]
    #[should_panic]
    fn bereich_null_ist_im_original_undefiniert() {
        let (mut c, _, _) = env();
        c.set_progress_position(5);
    }
}
