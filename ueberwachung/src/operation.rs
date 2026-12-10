// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! `src/Operation`: Fortschritts-/Abbruchumgebungen ohne UI und Threads.
//! Dialog- und Fortschrittsfenster-Aufrufe (`ShowMessageBox`, `ProgressGlue`)
//! werden als [`OpEvent`] in einem gemeinsamen Protokoll aufgezeichnet.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// `std::chrono::steady_clock::duration` in Nanosekunden.
pub type SteadyDuration = i64;

/// `std::function<void()>` des Abbruchhandlers.
pub type CancelHandler = Box<dyn FnMut()>;

/// Aufgezeichnetes Ereignis (UI-Aufrufe, die das Original ausloest).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpEvent {
    /// `SetText` an der aufzeichnenden Umgebung.
    Text(String),
    /// `SetProgressRange` an der aufzeichnenden Umgebung.
    Range(u32),
    /// `SetProgressPosition` an der aufzeichnenden Umgebung.
    Position(u32),
    /// `SetErrorMessage` an der aufzeichnenden Umgebung.
    ErrorMessage(String),
    /// `Sleep` an der aufzeichnenden Umgebung (Nanosekunden).
    Sleep(i64),
    /// `SetCancelHandler` an der aufzeichnenden Umgebung.
    CancelHandler,
    /// Der gespeicherte Abbruchhandler wurde ausgeloest (Kennung).
    HandlerFired(u32),
    /// `ProgressGlue::Create(text)` (`None` = nullptr).
    GlueCreate(Option<String>),
    /// `ProgressGlue::SetRange`.
    GlueRange(u32),
    /// `ProgressGlue::SetValue`.
    GlueValue(u32),
    /// `ProgressGlue::Close`.
    GlueClose,
    /// `ShowMessageBox(text, "", MB_OK|MB_ICONERROR)`.
    MessageBox(String),
    /// `::Sleep(ms)` im Aufzeichnungsmodus (nur mit `set_sleep_log`).
    Slept(u32),
}

/// Gemeinsames Ereignisprotokoll.
pub type OpLog = Rc<RefCell<Vec<OpEvent>>>;

/// Art einer C++-Ausnahme in der verschachtelten Kette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExceptionKind {
    /// `std::exception` mit `what()`.
    Std(String),
    /// Geworfener `const char *`.
    CStr(String),
    /// Beliebiger anderer Typ (z. B. `int`).
    Other,
    /// Nicht von `std::exception` abgeleiteter Typ, mit `std::nested_exception` gekoppelt.
    Wrap,
}

/// `std::exception_ptr` einer verschachtelten Kette (aeusserste zuerst).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExceptionPtr(pub Vec<ExceptionKind>);

const FALLBACK: &str = "Unknown exception";
const SEPARATOR: &str = "; ";

fn append_nested_message(result: &mut String, chain: &[ExceptionKind], i: usize) {
    // Aufrufer rufen nur mit Std/Wrap bei Index i auf; rethrow_if_nested wirkt nur mit Nachfolger
    let Some(nested) = chain.get(i + 1) else {
        return;
    };
    match nested {
        ExceptionKind::Std(w) => {
            result.push_str(SEPARATOR);
            result.push_str(w);
            append_nested_message(result, chain, i + 1);
        }
        ExceptionKind::Wrap => append_nested_message(result, chain, i + 1),
        ExceptionKind::CStr(s) => {
            result.push_str(SEPARATOR);
            result.push_str(s);
        }
        ExceptionKind::Other => {
            result.push_str(SEPARATOR);
            result.push_str(FALLBACK);
        }
    }
}

/// `GetFullMessage(std::exception_ptr)`; die Kette darf nicht leer sein.
pub fn get_full_message(chain: &[ExceptionKind]) -> String {
    match &chain[0] {
        ExceptionKind::Std(w) => {
            let mut result = w.clone();
            append_nested_message(&mut result, chain, 0);
            result
        }
        ExceptionKind::Wrap => get_full_message(&chain[1..]),
        ExceptionKind::CStr(s) => s.clone(),
        ExceptionKind::Other => FALLBACK.to_string(),
    }
}

/// `class ProgressListener`.
pub trait ProgressListener {
    fn set_progress_range(&mut self, range: u32);
    fn set_progress_position(&mut self, position: u32);
}

/// `class OperationEnvironment`.
pub trait OperationEnvironment: ProgressListener {
    /// `SetError(std::exception_ptr)`.
    fn set_error(&mut self, e: &ExceptionPtr) {
        let m = get_full_message(&e.0);
        self.set_error_message(&m);
    }
    fn is_cancelled(&self) -> bool;
    fn set_cancel_handler(&mut self, handler: CancelHandler);
    fn sleep(&mut self, duration: SteadyDuration);
    fn set_error_message(&mut self, text: &str);
    fn set_text(&mut self, text: &str);
}

/// `duration_cast<milliseconds>(d).count()` als `unsigned` fuer `::Sleep`.
fn duration_ms(duration: SteadyDuration) -> u32 {
    (duration / 1_000_000) as u32
}

thread_local! {
    static SLEEP_LOG: RefCell<Option<OpLog>> = const { RefCell::new(None) };
}

/// Testhilfe: zeichnet `::Sleep` im Protokoll auf, statt zu schlafen (`None` = echtes Schlafen).
pub fn set_sleep_log(log: Option<OpLog>) {
    SLEEP_LOG.with(|s| *s.borrow_mut() = log);
}

/// `::Sleep(ms)` (`system/Sleep.h`).
fn system_sleep(ms: u32) {
    let rec = SLEEP_LOG.with(|s| s.borrow().clone());
    match rec {
        Some(log) => log.borrow_mut().push(OpEvent::Slept(ms)),
        None => std::thread::sleep(std::time::Duration::from_millis(u64::from(ms))),
    }
}

/// `NullOperationEnvironment`.
#[derive(Default)]
pub struct NullOperationEnvironment;

impl ProgressListener for NullOperationEnvironment {
    fn set_progress_range(&mut self, _range: u32) {}
    fn set_progress_position(&mut self, _position: u32) {}
}

impl OperationEnvironment for NullOperationEnvironment {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn set_cancel_handler(&mut self, _handler: CancelHandler) {}
    fn sleep(&mut self, _duration: SteadyDuration) {}
    fn set_error_message(&mut self, _text: &str) {}
    fn set_text(&mut self, _text: &str) {}
}

/// `QuietOperationEnvironment`: wie Null, aber `Sleep` schlaeft wirklich.
#[derive(Default)]
pub struct QuietOperationEnvironment;

impl ProgressListener for QuietOperationEnvironment {
    fn set_progress_range(&mut self, _range: u32) {}
    fn set_progress_position(&mut self, _position: u32) {}
}

impl OperationEnvironment for QuietOperationEnvironment {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn set_cancel_handler(&mut self, _handler: CancelHandler) {}
    fn sleep(&mut self, duration: SteadyDuration) {
        system_sleep(duration_ms(duration));
    }
    fn set_error_message(&mut self, _text: &str) {}
    fn set_text(&mut self, _text: &str) {}
}

/// `MessageOperationEnvironment`: Fehlermeldung als Meldungsfenster.
pub struct MessageOperationEnvironment {
    log: OpLog,
    quiet: QuietOperationEnvironment,
}

impl MessageOperationEnvironment {
    pub fn new(log: OpLog) -> Self {
        Self { log, quiet: QuietOperationEnvironment }
    }
}

impl ProgressListener for MessageOperationEnvironment {
    fn set_progress_range(&mut self, range: u32) {
        self.quiet.set_progress_range(range);
    }
    fn set_progress_position(&mut self, position: u32) {
        self.quiet.set_progress_position(position);
    }
}

impl OperationEnvironment for MessageOperationEnvironment {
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
        self.log.borrow_mut().push(OpEvent::MessageBox(text.to_string()));
    }
    fn set_text(&mut self, text: &str) {
        self.quiet.set_text(text);
    }
}

/// `VerboseOperationEnvironment`: Text und Fortschritt im Fortschrittsfenster.
pub struct VerboseOperationEnvironment {
    base: MessageOperationEnvironment,
}

impl VerboseOperationEnvironment {
    pub fn new(log: OpLog) -> Self {
        Self { base: MessageOperationEnvironment::new(log) }
    }

    fn push(&self, e: OpEvent) {
        self.base.log.borrow_mut().push(e);
    }

    /// `UpdateLayout()`: Fenster schliessen und ohne Text neu anlegen.
    pub fn update_layout(&mut self) {
        self.push(OpEvent::GlueClose);
        self.push(OpEvent::GlueCreate(None));
    }

    /// `Hide()`.
    pub fn hide(&mut self) {
        self.push(OpEvent::GlueClose);
    }
}

impl ProgressListener for VerboseOperationEnvironment {
    fn set_progress_range(&mut self, range: u32) {
        self.push(OpEvent::GlueRange(range));
    }
    fn set_progress_position(&mut self, position: u32) {
        self.push(OpEvent::GlueValue(position));
    }
}

impl OperationEnvironment for VerboseOperationEnvironment {
    fn is_cancelled(&self) -> bool {
        self.base.is_cancelled()
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        self.base.set_cancel_handler(handler);
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        self.base.sleep(duration);
    }
    fn set_error_message(&mut self, text: &str) {
        self.base.set_error_message(text);
    }
    fn set_text(&mut self, text: &str) {
        self.push(OpEvent::GlueCreate(Some(text.to_string())));
    }
}

/// `ProxyOperationEnvironment`: leitet alles an `other` weiter.
pub struct ProxyOperationEnvironment<'a> {
    pub other: &'a mut dyn OperationEnvironment,
}

impl<'a> ProxyOperationEnvironment<'a> {
    pub fn new(other: &'a mut dyn OperationEnvironment) -> Self {
        Self { other }
    }
}

impl ProgressListener for ProxyOperationEnvironment<'_> {
    fn set_progress_range(&mut self, range: u32) {
        self.other.set_progress_range(range);
    }
    fn set_progress_position(&mut self, position: u32) {
        self.other.set_progress_position(position);
    }
}

impl OperationEnvironment for ProxyOperationEnvironment<'_> {
    fn is_cancelled(&self) -> bool {
        self.other.is_cancelled()
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        self.other.set_cancel_handler(handler);
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        self.other.sleep(duration);
    }
    fn set_error_message(&mut self, text: &str) {
        self.other.set_error_message(text);
    }
    fn set_text(&mut self, text: &str) {
        self.other.set_text(text);
    }
}

/// `SubOperationEnvironment`: bildet den Fortschritt auf einen Teilbereich des Elternfortschritts ab.
pub struct SubOperationEnvironment<'a> {
    proxy: ProxyOperationEnvironment<'a>,
    parent_start: u32,
    parent_range: u32,
    range: u32,
}

impl<'a> SubOperationEnvironment<'a> {
    pub fn new(other: &'a mut dyn OperationEnvironment, start: u32, end: u32) -> Self {
        Self {
            proxy: ProxyOperationEnvironment::new(other),
            parent_start: start,
            // unsigned-Arithmetik wie im Original (Ueberlauf umlaufend)
            parent_range: end.wrapping_sub(start),
            range: 0,
        }
    }
}

impl ProgressListener for SubOperationEnvironment<'_> {
    fn set_progress_range(&mut self, range: u32) {
        self.range = range;
    }
    fn set_progress_position(&mut self, position: u32) {
        // Division durch 0 (range == 0) ist im Original undefiniert; hier Panik wie bei Ganzzahl-Division.
        let scaled = self
            .parent_start
            .wrapping_add(position.wrapping_mul(self.parent_range) / self.range);
        self.proxy.set_progress_position(scaled);
    }
}

impl OperationEnvironment for SubOperationEnvironment<'_> {
    fn is_cancelled(&self) -> bool {
        self.proxy.is_cancelled()
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        self.proxy.set_cancel_handler(handler);
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        self.proxy.sleep(duration);
    }
    fn set_error_message(&mut self, text: &str) {
        self.proxy.set_error_message(text);
    }
    fn set_text(&mut self, text: &str) {
        self.proxy.set_text(text);
    }
}

/// `NoCancelOperationEnvironment`: Abbruch wird unterdrueckt, `Sleep` immer echt.
pub struct NoCancelOperationEnvironment<'a> {
    proxy: ProxyOperationEnvironment<'a>,
}

impl<'a> NoCancelOperationEnvironment<'a> {
    pub fn new(other: &'a mut dyn OperationEnvironment) -> Self {
        Self { proxy: ProxyOperationEnvironment::new(other) }
    }
}

impl ProgressListener for NoCancelOperationEnvironment<'_> {
    fn set_progress_range(&mut self, range: u32) {
        self.proxy.set_progress_range(range);
    }
    fn set_progress_position(&mut self, position: u32) {
        self.proxy.set_progress_position(position);
    }
}

impl OperationEnvironment for NoCancelOperationEnvironment<'_> {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn set_cancel_handler(&mut self, _handler: CancelHandler) {}
    fn sleep(&mut self, duration: SteadyDuration) {
        system_sleep(duration_ms(duration));
    }
    fn set_error_message(&mut self, text: &str) {
        self.proxy.set_error_message(text);
    }
    fn set_text(&mut self, text: &str) {
        self.proxy.set_text(text);
    }
}

/// `PluggableOperationEnvironment`: Ziel jederzeit austauschbar (auch keines).
#[derive(Default)]
pub struct PluggableOperationEnvironment<'a> {
    other: Option<&'a mut dyn OperationEnvironment>,
}

impl<'a> PluggableOperationEnvironment<'a> {
    pub fn new() -> Self {
        Self { other: None }
    }
    /// `SetOperationEnvironment(OperationEnvironment &)`.
    pub fn set_operation_environment(&mut self, other: &'a mut dyn OperationEnvironment) {
        self.other = Some(other);
    }
    /// `SetOperationEnvironment(nullptr)`.
    pub fn clear_operation_environment(&mut self) {
        self.other = None;
    }
}

impl ProgressListener for PluggableOperationEnvironment<'_> {
    fn set_progress_range(&mut self, range: u32) {
        if let Some(o) = self.other.as_mut() {
            o.set_progress_range(range);
        }
    }
    fn set_progress_position(&mut self, position: u32) {
        if let Some(o) = self.other.as_mut() {
            o.set_progress_position(position);
        }
    }
}

impl OperationEnvironment for PluggableOperationEnvironment<'_> {
    fn is_cancelled(&self) -> bool {
        self.other.as_ref().is_some_and(|o| o.is_cancelled())
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        if let Some(o) = self.other.as_mut() {
            o.set_cancel_handler(handler);
        }
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        if let Some(o) = self.other.as_mut() {
            o.sleep(duration);
        } else {
            system_sleep(duration_ms(duration));
        }
    }
    fn set_error_message(&mut self, text: &str) {
        if let Some(o) = self.other.as_mut() {
            o.set_error_message(text);
        }
    }
    fn set_text(&mut self, text: &str) {
        if let Some(o) = self.other.as_mut() {
            o.set_text(text);
        }
    }
}

/// `class OperationCancelled {}`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OperationCancelled;

/// Aufzeichnende Wurzelumgebung der Pruefung (ersetzt die UI-Umgebung des Programms).
/// Kopien teilen Protokoll, Abbruchflagge und Handler.
#[derive(Clone)]
pub struct RecordingEnvironment {
    pub log: OpLog,
    pub cancelled: Rc<Cell<bool>>,
    pub handler: Rc<RefCell<Option<CancelHandler>>>,
}

impl RecordingEnvironment {
    pub fn new(log: OpLog) -> Self {
        Self {
            log,
            cancelled: Rc::new(Cell::new(false)),
            handler: Rc::new(RefCell::new(None)),
        }
    }

    fn push(&self, e: OpEvent) {
        self.log.borrow_mut().push(e);
    }

    /// Loest den gespeicherten Handler aus; `true`, wenn einer gesetzt war.
    pub fn fire(&self) -> bool {
        match self.handler.borrow_mut().as_mut() {
            Some(f) => {
                f();
                true
            }
            None => false,
        }
    }
}

impl ProgressListener for RecordingEnvironment {
    fn set_progress_range(&mut self, range: u32) {
        self.push(OpEvent::Range(range));
    }
    fn set_progress_position(&mut self, position: u32) {
        self.push(OpEvent::Position(position));
    }
}

impl OperationEnvironment for RecordingEnvironment {
    fn is_cancelled(&self) -> bool {
        self.cancelled.get()
    }
    fn set_cancel_handler(&mut self, handler: CancelHandler) {
        self.push(OpEvent::CancelHandler);
        *self.handler.borrow_mut() = Some(handler);
    }
    fn sleep(&mut self, duration: SteadyDuration) {
        self.push(OpEvent::Sleep(duration));
    }
    fn set_error_message(&mut self, text: &str) {
        self.push(OpEvent::ErrorMessage(text.to_string()));
    }
    fn set_text(&mut self, text: &str) {
        self.push(OpEvent::Text(text.to_string()));
    }
}

#[cfg(test)]
mod sleep_tests {
    use super::*;

    #[test]
    fn system_sleep_ohne_aufzeichnung_schlaeft_wirklich() {
        let log: OpLog = Default::default();
        set_sleep_log(Some(log.clone()));
        system_sleep(7);
        assert_eq!(log.borrow().as_slice(), &[OpEvent::Slept(7)]);
        set_sleep_log(None);
        let t = std::time::Instant::now();
        system_sleep(2);
        assert!(t.elapsed() >= std::time::Duration::from_millis(2));
    }
}
