// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Gegenstück zu vergleich/drv_karte2_cv.cpp (Befehle siehe dort).
use std::io::{BufRead, Write};
use std::str::SplitWhitespace;

use canvas_core::emit;
use canvas_core::{Brush, Canvas, Color, Font, GlApi, Pen, PenStyle, RecordingCanvas, RecordingGl, new_log};
use math_core::Angle;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect, PixelSize};
use projection_core::layout::Layout;
use renderer_core::label_block::LabelBlock;
use renderer_core::text_in_box::{
    Alignment, LabelShape, TextInBoxMode, VerticalPosition, render_shadowed_text, text_in_box, text_in_box_size,
};

fn h2d(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn unhex(h: &str) -> String {
    if h == "-" {
        return String::new();
    }
    let b: Vec<u8> = (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect();
    String::from_utf8(b).unwrap()
}
fn col(h: &str) -> Color {
    let v = u32::from_str_radix(h, 16).unwrap();
    Color::rgba((v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8)
}
fn num<T: std::str::FromStr>(t: &mut SplitWhitespace) -> T
where
    T::Err: std::fmt::Debug,
{
    t.next().unwrap().parse().unwrap()
}
fn rect(t: &mut SplitWhitespace) -> PixelRect {
    let l = num(t);
    let tt = num(t);
    let r = num(t);
    let b = num(t);
    PixelRect { left: l, top: tt, right: r, bottom: b }
}
fn pt(t: &mut SplitWhitespace) -> PixelPoint {
    let x = num(t);
    let y = num(t);
    PixelPoint::new(x, y)
}
fn ang(t: &mut SplitWhitespace) -> Angle {
    Angle::native(h2d(t.next().unwrap()))
}
fn pts(t: &mut SplitWhitespace) -> Vec<BulkPixelPoint> {
    let n: u32 = num(t);
    (0..n)
        .map(|_| {
            let x: i32 = num(t);
            let y: i32 = num(t);
            BulkPixelPoint::new(x, y)
        })
        .collect()
}
fn txt(t: &mut SplitWhitespace) -> String {
    unhex(t.next().unwrap())
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let cmds: Vec<&str> = line.split(" | ").collect();
        let mut hd = cmds[0].split_whitespace();
        if hd.next() != Some("cv") {
            writeln!(out).unwrap();
            continue;
        }
        let w: u32 = num(&mut hd);
        let h: u32 = num(&mut hd);
        let mut layout = Layout::default();
        let log = new_log();
        let mut canvas = RecordingCanvas::with_size(log.clone(), PixelSize::new(w, h));
        let gl = RecordingGl::new(log.clone());
        let mut lb = LabelBlock::new();
        for c in &cmds[1..] {
            let mut t = c.split_whitespace();
            let op = t.next().unwrap();
            let t = &mut t;
            match op {
                "layout" => {
                    layout.pen_width_scale = num(t);
                    layout.vpt_scale = num(t);
                    layout.text_padding = num(t);
                }
                "font" => {
                    let h: u32 = num(t);
                    let b: u32 = num(t);
                    let i: u32 = num(t);
                    canvas.select_font(&Font::new(h, b != 0, i != 0));
                }
                "pen" => {
                    let w: u32 = num(t);
                    let c = col(t.next().unwrap());
                    let st: u8 = num(t);
                    canvas.select_pen(Pen::new(PenStyle::from_u8(st), w, c));
                }
                "pen1" => {
                    let w: u32 = num(t);
                    let c = col(t.next().unwrap());
                    canvas.select_pen(Pen::solid(w, c));
                }
                "brush" => canvas.select_brush(Brush::new(col(t.next().unwrap()))),
                "hollow" => canvas.select_hollow_brush(),
                "nullpen" => canvas.select_null_pen(),
                "wpen" => canvas.select_white_pen(),
                "wpenw" => canvas.select_white_pen_width(num(t)),
                "bpen" => canvas.select_black_pen(),
                "bpenw" => canvas.select_black_pen_width(num(t)),
                "wbrush" => canvas.select_white_brush(),
                "bbrush" => canvas.select_black_brush(),
                "tcol" => canvas.set_text_color(col(t.next().unwrap())),
                "bkcol" => canvas.set_background_color(col(t.next().unwrap())),
                "bko" => canvas.set_background_opaque(),
                "bkt" => canvas.set_background_transparent(),
                "invrect" => canvas.invert_rectangle(rect(t)),
                "frect" => {
                    let r = rect(t);
                    let c = col(t.next().unwrap());
                    canvas.draw_filled_rectangle_color(r, c);
                }
                "fbrect" => {
                    let r = rect(t);
                    let b = Brush::new(col(t.next().unwrap()));
                    canvas.draw_filled_rectangle_brush(r, &b);
                }
                "rect" => canvas.draw_rectangle(rect(t)),
                "orect" => canvas.draw_outline_rectangle(rect(t)),
                "orectc" => {
                    let r = rect(t);
                    let c = col(t.next().unwrap());
                    canvas.draw_outline_rectangle_color(r, c);
                }
                "orectgl" => canvas.draw_outline_rectangle_gl(rect(t)),
                "fade" => {
                    let r = rect(t);
                    canvas.fade_to_white_rect(r, num::<u32>(t) as u8);
                }
                "fadeall" => canvas.fade_to_white(num::<u32>(t) as u8),
                "rrect" => {
                    let r = rect(t);
                    let w: u32 = num(t);
                    let h: u32 = num(t);
                    canvas.draw_round_rectangle(r, PixelSize::new(w, h));
                }
                "clear" => canvas.clear(),
                "clearc" => canvas.clear_color(col(t.next().unwrap())),
                "clearb" => canvas.clear_brush(&Brush::new(col(t.next().unwrap()))),
                "clearw" => canvas.clear_white(),
                "polyline" => canvas.draw_polyline(&pts(t)),
                "segs" => canvas.draw_line_segments(&pts(t)),
                "poly" => canvas.draw_polygon(&pts(t)),
                "fan" => canvas.draw_triangle_fan(&pts(t)),
                "hline" => {
                    let x1: i32 = num(t);
                    let x2: i32 = num(t);
                    let y: i32 = num(t);
                    canvas.draw_hline(x1, x2, y, col(t.next().unwrap()));
                }
                "line" => {
                    let a = pt(t);
                    let b = pt(t);
                    canvas.draw_line(a, b);
                }
                "xline" => {
                    let a = pt(t);
                    let b = pt(t);
                    canvas.draw_exact_line(a, b);
                }
                "piece" => {
                    let a = pt(t);
                    let b = pt(t);
                    canvas.draw_line_piece(a, b);
                }
                "two" => {
                    let a = pt(t);
                    let b = pt(t);
                    let c = pt(t);
                    canvas.draw_two_lines(a, b, c);
                }
                "twox" => {
                    let a = pt(t);
                    let b = pt(t);
                    let c = pt(t);
                    canvas.draw_two_lines_exact(a, b, c);
                }
                "circle" => {
                    let c = pt(t);
                    canvas.draw_circle(c, num(t));
                }
                "seg" => {
                    let c = pt(t);
                    let r: u32 = num(t);
                    let s = ang(t);
                    let e = ang(t);
                    let hz: u32 = num(t);
                    canvas.draw_segment(c, r, s, e, hz != 0);
                }
                "annulus" => {
                    let c = pt(t);
                    let sr: u32 = num(t);
                    let br: u32 = num(t);
                    let s = ang(t);
                    let e = ang(t);
                    canvas.draw_annulus(c, sr, br, s, e);
                }
                "keyhole" => {
                    let c = pt(t);
                    let sr: u32 = num(t);
                    let br: u32 = num(t);
                    let s = ang(t);
                    let e = ang(t);
                    canvas.draw_keyhole(c, sr, br, s, e);
                }
                "arc" => {
                    let c = pt(t);
                    let r: u32 = num(t);
                    let s = ang(t);
                    let e = ang(t);
                    canvas.draw_arc(c, r, s, e);
                }
                "focus" => canvas.draw_focus_rectangle(rect(t)),
                "text" => {
                    let p = pt(t);
                    canvas.draw_text(p, &txt(t));
                }
                "ttext" => {
                    let p = pt(t);
                    canvas.draw_transparent_text(p, &txt(t));
                }
                "otext" => {
                    let p = pt(t);
                    let r = rect(t);
                    canvas.draw_opaque_text(p, &r, &txt(t));
                }
                "ctextr" => {
                    let p = pt(t);
                    let r = rect(t);
                    canvas.draw_clipped_text_rect(p, &r, &txt(t));
                }
                "ctextw" => {
                    let p = pt(t);
                    let w: u32 = num(t);
                    canvas.draw_clipped_text_width(p, w, &txt(t));
                }
                "ctexts" => {
                    let p = pt(t);
                    let w: u32 = num(t);
                    let h: u32 = num(t);
                    canvas.draw_clipped_text_size(p, PixelSize::new(w, h), &txt(t));
                }
                "autoclip" => {
                    let p = pt(t);
                    canvas.text_auto_clipped(p, &txt(t));
                }
                "ftext" => {
                    let r = rect(t);
                    let f: u32 = num(t);
                    let n = canvas.draw_formatted_text(r, &txt(t), f);
                    emit(&log, &format!("FRET {}", n));
                }
                "calc" => {
                    let s = txt(t);
                    let sz = canvas.calc_text_size(&s);
                    let tc = canvas.text_color();
                    let bc = canvas.background_color();
                    let cs = |c: Color| format!("{:02X}{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue(), c.alpha());
                    emit(
                        &log,
                        &format!(
                            "CALC {} {} {} {} {} {} {} {} {}",
                            sz.width,
                            sz.height,
                            canvas.calc_text_width(&s),
                            canvas.font_height(),
                            if canvas.is_pen_over_brush() { 1 } else { 0 },
                            canvas.size().width,
                            canvas.size().height,
                            cs(tc),
                            cs(bc)
                        ),
                    );
                }
                "glscissor" => {
                    let x: i32 = num(t);
                    let y: i32 = num(t);
                    let w: i32 = num(t);
                    let h: i32 = num(t);
                    gl.scissor(x, y, w, h);
                }
                "glenable" => gl.enable(u32::from_str_radix(t.next().unwrap(), 16).unwrap()),
                "gldisable" => gl.disable(u32::from_str_radix(t.next().unwrap(), 16).unwrap()),
                "glbfunc" => {
                    let a = u32::from_str_radix(t.next().unwrap(), 16).unwrap();
                    let b = u32::from_str_radix(t.next().unwrap(), 16).unwrap();
                    gl.blend_func(a, b);
                }
                "glbcolor" => {
                    let mut f = [0f32; 4];
                    for v in f.iter_mut() {
                        *v = f32::from_bits(u32::from_str_radix(t.next().unwrap(), 16).unwrap());
                    }
                    gl.blend_color(f[0], f[1], f[2], f[3]);
                }
                "lbreset" => lb.reset(),
                "lbcheck" => {
                    let r = rect(t);
                    emit(&log, &format!("LB {}", if lb.check(r) { 1 } else { 0 }));
                }
                "shadow" => {
                    let p = pt(t);
                    let inv: u32 = num(t);
                    render_shadowed_text(&mut canvas, &txt(t), p, inv != 0);
                }
                "tib" | "tibs" => {
                    let p = pt(t);
                    let r = rect(t);
                    let shape: u8 = num(t);
                    let al: u32 = num(t);
                    let vp: u32 = num(t);
                    let miv: u32 = num(t);
                    let use_lb: u32 = num(t);
                    let s = txt(t);
                    let m = TextInBoxMode {
                        shape: LabelShape::from_u8(shape),
                        align: match al {
                            0 => Alignment::Left,
                            1 => Alignment::Center,
                            _ => Alignment::Right,
                        },
                        vertical_position: match vp {
                            0 => VerticalPosition::Above,
                            1 => VerticalPosition::Centered,
                            _ => VerticalPosition::Below,
                        },
                        move_in_view: miv != 0,
                    };
                    let lbo = if use_lb != 0 { Some(&mut lb) } else { None };
                    let ok = if op == "tib" {
                        text_in_box(&mut canvas, &gl, &layout, &s, p, m, &r, lbo)
                    } else {
                        text_in_box_size(&mut canvas, &gl, &layout, &s, p, m, PixelSize::new(r.right as u32, r.bottom as u32), lbo)
                    };
                    emit(&log, &format!("TIB {}", if ok { 1 } else { 0 }));
                }
                _ => {}
            }
        }
        let l = log.borrow();
        writeln!(out, "{}", if l.is_empty() { "EMPTY" } else { l.as_str() }).unwrap();
    }
}
