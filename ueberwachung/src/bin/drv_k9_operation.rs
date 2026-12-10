// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k9_operation (Rust-Seite); Format siehe vergleich/drv_k9_operation.cpp.
use std::io::{BufRead, Write};
use std::rc::Rc;
use ueberwachung::operation::*;

fn x(s: &str) -> u64 {
    if s.is_empty() { 0 } else { u64::from_str_radix(s, 16).unwrap_or(0) }
}

fn txt(s: &str) -> String {
    let mut r = String::new();
    if s == "-" {
        return r;
    }
    let mut i = 0;
    while i + 2 <= s.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0) as char);
        i += 2;
    }
    r
}

fn hex(s: &str) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    s.bytes().map(|b| format!("{:02x}", b)).collect()
}

fn chain(s: &str) -> ExceptionPtr {
    let mut v = Vec::new();
    for e in s.split(',') {
        let (k, rest) = e.split_at(1);
        v.push(match k {
            "S" => ExceptionKind::Std(txt(rest)),
            "C" => ExceptionKind::CStr(txt(rest)),
            "O" => ExceptionKind::Other,
            _ => ExceptionKind::Wrap,
        });
    }
    ExceptionPtr(v)
}

fn fmt_event(e: &OpEvent) -> String {
    match e {
        OpEvent::Text(t) => format!("T{}", hex(t)),
        OpEvent::Range(v) => format!("R{:x}", v),
        OpEvent::Position(v) => format!("P{:x}", v),
        OpEvent::ErrorMessage(t) => format!("E{}", hex(t)),
        OpEvent::Sleep(v) => format!("S{:x}", *v as u64),
        OpEvent::CancelHandler => "H".to_string(),
        OpEvent::HandlerFired(i) => format!("F{:x}", i),
        OpEvent::GlueCreate(Some(t)) => format!("GC{}", hex(t)),
        OpEvent::GlueCreate(None) => "GC.".to_string(),
        OpEvent::GlueRange(v) => format!("GR{:x}", v),
        OpEvent::GlueValue(v) => format!("GV{:x}", v),
        OpEvent::GlueClose => "GX".to_string(),
        OpEvent::MessageBox(t) => format!("M{}", hex(t)),
        OpEvent::Slept(v) => format!("Z{:x}", v),
    }
}

struct Ctx {
    log: OpLog,
    rec: RecordingEnvironment,
    out: String,
}

fn handler(log: &OpLog, id: u32) -> CancelHandler {
    let log = log.clone();
    Box::new(move || log.borrow_mut().push(OpEvent::HandlerFired(id)))
}

/// Gemeinsame Operationen auf einer Umgebung; `true`, wenn die Operation bekannt war.
fn common_op(c: &mut Ctx, env: &mut dyn OperationEnvironment, op: &str, a: &[&str]) -> bool {
    match op {
        "c" => c.out.push_str(if env.is_cancelled() { "c1" } else { "c0" }),
        "h" => {
            let h = handler(&c.log, x(a[0]) as u32);
            env.set_cancel_handler(h);
            c.out.push('h');
        }
        "z" => {
            env.sleep(x(a[0]) as i64);
            c.out.push('z');
        }
        "e" => {
            env.set_error_message(&txt(a[0]));
            c.out.push('e');
        }
        "x" => {
            env.set_error(&chain(a[0]));
            c.out.push('x');
        }
        "t" => {
            env.set_text(&txt(a[0]));
            c.out.push('t');
        }
        "r" => {
            env.set_progress_range(x(a[0]) as u32);
            c.out.push('r');
        }
        "p" => {
            env.set_progress_position(x(a[0]) as u32);
            c.out.push('p');
        }
        _ => return false,
    }
    c.out.push(' ');
    true
}

fn rec_op(c: &mut Ctx, rec: &RecordingEnvironment, op: &str, a: &[&str]) -> bool {
    match op {
        "k" => c.out.push('k'),
        "f" => c.out.push_str(if rec.fire() { "f1" } else { "f0" }),
        _ => return false,
    }
    if op == "k" {
        rec.cancelled.set(x(a[0]) != 0);
    }
    c.out.push(' ');
    true
}

fn run_chain(c: &mut Ctx, layers: &[&str], env: &mut dyn OperationEnvironment, ops: &[&str]) {
    let Some((first, rest)) = layers.split_first() else {
        for o in ops {
            let parts: Vec<&str> = o.split(':').collect();
            let rec = c.rec.clone();
            if !common_op(c, env, parts[0], &parts[1..]) && !rec_op(c, &rec, parts[0], &parts[1..]) {
                c.out.push_str("? ");
            }
        }
        return;
    };
    let p: Vec<&str> = first.split(':').collect();
    match p[0] {
        "P" => {
            let mut e = ProxyOperationEnvironment::new(env);
            run_chain(c, rest, &mut e, ops);
        }
        "S" => {
            let mut e = SubOperationEnvironment::new(env, x(p[1]) as u32, x(p[2]) as u32);
            run_chain(c, rest, &mut e, ops);
        }
        _ => {
            let mut e = NoCancelOperationEnvironment::new(env);
            run_chain(c, rest, &mut e, ops);
        }
    }
}

fn run_line(line: &str) -> String {
    let toks: Vec<&str> = line.split_whitespace().collect();
    let log: OpLog = Rc::new(std::cell::RefCell::new(Vec::new()));
    set_sleep_log(Some(log.clone()));
    let rec = RecordingEnvironment::new(log.clone());
    let mut c = Ctx { log: log.clone(), rec: rec.clone(), out: String::new() };
    match toks.first().copied().unwrap_or("") {
        "ch" => {
            let layers: Vec<&str> = if toks[1] == "-" { Vec::new() } else { toks[1].split(',').collect() };
            let mut root = rec.clone();
            run_chain(&mut c, &layers, &mut root, &toks[2..]);
        }
        "sa" => {
            let kind = toks[1];
            let mut null = NullOperationEnvironment;
            let mut quiet = QuietOperationEnvironment;
            let mut msg = MessageOperationEnvironment::new(log.clone());
            let mut verbose = VerboseOperationEnvironment::new(log.clone());
            for o in &toks[2..] {
                let parts: Vec<&str> = o.split(':').collect();
                let (op, a) = (parts[0], &parts[1..]);
                let env: &mut dyn OperationEnvironment = match kind {
                    "L" => &mut null,
                    "Q" => &mut quiet,
                    "M" => &mut msg,
                    _ => &mut verbose,
                };
                if op == "u" && kind == "V" {
                    verbose.update_layout();
                    c.out.push_str("u ");
                } else if op == "d" && kind == "V" {
                    verbose.hide();
                    c.out.push_str("d ");
                } else if !common_op(&mut c, env, op, a) {
                    c.out.push_str("? ");
                }
            }
        }
        _ => {
            let ra = RecordingEnvironment::new(log.clone());
            let rb = RecordingEnvironment::new(log.clone());
            let mut pl = PluggableOperationEnvironment::new();
            for o in &toks[1..] {
                let parts: Vec<&str> = o.split(':').collect();
                let (op, a) = (parts[0], &parts[1..]);
                match op {
                    "ga" => {
                        pl.set_operation_environment(Box::leak(Box::new(ra.clone())));
                        c.out.push_str("ga ");
                    }
                    "gb" => {
                        pl.set_operation_environment(Box::leak(Box::new(rb.clone())));
                        c.out.push_str("gb ");
                    }
                    "gn" => {
                        pl.clear_operation_environment();
                        c.out.push_str("gn ");
                    }
                    "ka" | "kb" | "fa" | "fb" => {
                        let r = if op.ends_with('a') { &ra } else { &rb };
                        let o2 = &op[..1];
                        if !rec_op(&mut c, r, o2, a) {
                            c.out.push_str("? ");
                        }
                    }
                    _ => {
                        if !common_op(&mut c, &mut pl, op, a) {
                            c.out.push_str("? ");
                        }
                    }
                }
            }
        }
    }
    let mut o = c.out;
    o.push('|');
    let evs: Vec<String> = log.borrow().iter().map(fmt_event).collect();
    o.push_str(&evs.join(","));
    o
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for l in stdin.lock().lines() {
        let l = l.unwrap_or_default();
        let _ = writeln!(w, "{}", run_line(&l));
    }
}
