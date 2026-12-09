// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k25_console (Rust-Seite); Format siehe vergleich/drv_k25_console.cpp.
use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;
use ueberwachung::console_operation::ConsoleOperationEnvironment;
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

fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    s.iter().map(|b| format!("{:02x}", b)).collect()
}

type Log = OpLog;

struct Sink {
    log: Log,
    tag: &'static str,
}

impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.log.borrow_mut().push(OpEvent::Text(format!("{}{}", self.tag, hex(b))));
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn ops(log: &Log, out: &mut String, env: &mut dyn OperationEnvironment, t: &[&str]) {
    for o in &t[2..] {
        let p: Vec<&str> = o.split(':').collect();
        match p[0] {
            "c" => out.push_str(if env.is_cancelled() { "c1" } else { "c0" }),
            "h" => {
                let id = x(p[1]) as u32;
                let l = log.clone();
                env.set_cancel_handler(Box::new(move || l.borrow_mut().push(OpEvent::HandlerFired(id))));
                out.push('h');
            }
            "z" => {
                env.sleep(x(p[1]) as i64);
                out.push('z');
            }
            "e" => {
                env.set_error_message(&txt(p[1]));
                out.push('e');
            }
            "t" => {
                env.set_text(&txt(p[1]));
                out.push('t');
            }
            "r" => {
                env.set_progress_range(x(p[1]) as u32);
                out.push('r');
            }
            "p" => {
                env.set_progress_position(x(p[1]) as u32);
                out.push('p');
            }
            _ => out.push('?'),
        }
        out.push(' ');
    }
}

fn run_chain(log: &Log, out: &mut String, layers: &[&str], env: &mut dyn OperationEnvironment, t: &[&str]) {
    let Some((first, rest)) = layers.split_first() else {
        ops(log, out, env, t);
        return;
    };
    let p: Vec<&str> = first.split(':').collect();
    match p[0] {
        "P" => {
            let mut e = ProxyOperationEnvironment::new(env);
            run_chain(log, out, rest, &mut e, t);
        }
        "S" => {
            let mut e = SubOperationEnvironment::new(env, x(p[1]) as u32, x(p[2]) as u32);
            run_chain(log, out, rest, &mut e, t);
        }
        _ => {
            let mut e = NoCancelOperationEnvironment::new(env);
            run_chain(log, out, rest, &mut e, t);
        }
    }
}

fn run_line(l: &str) -> String {
    let t: Vec<&str> = l.split_whitespace().collect();
    if t.len() < 3 {
        return "|".to_string();
    }
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    set_sleep_log(Some(log.clone()));
    let mut con = ConsoleOperationEnvironment::new(
        Box::new(Sink { log: log.clone(), tag: "O" }),
        Box::new(Sink { log: log.clone(), tag: "X" }),
    );
    if t[1] != "-" {
        con.set_progress_range(x(t[1]) as u32);
    }
    let layers: Vec<&str> = if t[0] == "-" { Vec::new() } else { t[0].split(',').collect() };
    let mut out = String::new();
    run_chain(&log, &mut out, &layers, &mut con, &t);
    set_sleep_log(None);
    out.push('|');
    let evs: Vec<String> = log
        .borrow()
        .iter()
        .map(|e| match e {
            OpEvent::Text(t) => t.clone(),
            OpEvent::Slept(v) => format!("Z{:x}", v),
            OpEvent::HandlerFired(i) => format!("F{:x}", i),
            _ => "?".to_string(),
        })
        .collect();
    out.push_str(&evs.join(","));
    out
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
