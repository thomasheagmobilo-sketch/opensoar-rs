// Treiber karte2_cv: ruft die Aufzeichnungs-Canvas (ref/rec) und das ORIGINAL TextInBox/LabelBlock direkt auf.
// Eingabe (eine Zeile): cv W H | Befehl ... | Befehl ...   (Befehle siehe switch unten; Farben RRGGBBAA, Doubles als
// Hex-Bits, Text als UTF-8-Hex, "-" = leerer Text). Ausgabe: die aufgezeichneten Zeilen (" | ", "EMPTY" wenn leer).
#include "k2_common.hpp"

static std::vector<std::string> split_bar(const std::string &s) {
  std::vector<std::string> v; size_t a = 0;
  for (;;) {
    size_t b = s.find(" | ", a);
    if (b == std::string::npos) { v.push_back(s.substr(a)); break; }
    v.push_back(s.substr(a, b - a)); a = b + 3;
  }
  return v;
}

static std::vector<BulkPixelPoint> pts(std::istringstream &in) {
  unsigned n; in >> n; std::vector<BulkPixelPoint> p;
  for (unsigned i = 0; i < n; ++i) { int x, y; in >> x >> y; p.push_back(BulkPixelPoint(x, y)); }
  return p;
}
static PixelRect rect(std::istringstream &in) { int l, t, r, b; in >> l >> t >> r >> b; return PixelRect(l, t, r, b); }
static PixelPoint pt(std::istringstream &in) { int x, y; in >> x >> y; return PixelPoint(x, y); }
static Angle ang(std::istringstream &in) { std::string s; in >> s; return Angle::Native(h2d(s)); }

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::vector<std::string> cmds = split_bar(line);
    std::istringstream hd(cmds[0]);
    std::string typ; hd >> typ;
    if (typ != "cv") { std::cout << "\n"; continue; }
    unsigned W, H; hd >> W >> H;
    Layout::scale_1024 = 1024; Layout::pen_width_scale = 1024; Layout::vpt_scale = 1024; Layout::text_padding = 2;
    Canvas canvas(PixelSize(W, H));
    Font font; font.Set(10, false, false);
    LabelBlock lb;
    for (size_t ci = 1; ci < cmds.size(); ++ci) {
      std::istringstream in(cmds[ci]);
      std::string op; in >> op;
      if (op == "layout") { in >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::text_padding; }
      else if (op == "font") { unsigned h, b, i; in >> h >> b >> i; font.Set(h, b != 0, i != 0); canvas.Select(font); }
      else if (op == "pen") { unsigned w, st; std::string c; in >> w >> c >> st; canvas.Select(Pen(Pen::Style(st), w, rcol(c))); }
      else if (op == "pen1") { unsigned w; std::string c; in >> w >> c; canvas.Select(Pen(w, rcol(c))); }
      else if (op == "brush") { std::string c; in >> c; canvas.Select(Brush(rcol(c))); }
      else if (op == "hollow") canvas.SelectHollowBrush();
      else if (op == "nullpen") canvas.SelectNullPen();
      else if (op == "wpen") canvas.SelectWhitePen();
      else if (op == "wpenw") { unsigned w; in >> w; canvas.SelectWhitePen(w); }
      else if (op == "bpen") canvas.SelectBlackPen();
      else if (op == "bpenw") { unsigned w; in >> w; canvas.SelectBlackPen(w); }
      else if (op == "wbrush") canvas.SelectWhiteBrush();
      else if (op == "bbrush") canvas.SelectBlackBrush();
      else if (op == "tcol") { std::string c; in >> c; canvas.SetTextColor(rcol(c)); }
      else if (op == "bkcol") { std::string c; in >> c; canvas.SetBackgroundColor(rcol(c)); }
      else if (op == "bko") canvas.SetBackgroundOpaque();
      else if (op == "bkt") canvas.SetBackgroundTransparent();
      else if (op == "invrect") canvas.InvertRectangle(rect(in));
      else if (op == "frect") { PixelRect r = rect(in); std::string c; in >> c; canvas.DrawFilledRectangle(r, rcol(c)); }
      else if (op == "fbrect") { PixelRect r = rect(in); std::string c; in >> c; Brush b(rcol(c)); canvas.DrawFilledRectangle(r, b); }
      else if (op == "rect") canvas.DrawRectangle(rect(in));
      else if (op == "orect") canvas.DrawOutlineRectangle(rect(in));
      else if (op == "orectc") { PixelRect r = rect(in); std::string c; in >> c; canvas.DrawOutlineRectangle(r, rcol(c)); }
      else if (op == "orectgl") canvas.DrawOutlineRectangleGL(rect(in));
      else if (op == "fade") { PixelRect r = rect(in); unsigned a; in >> a; canvas.FadeToWhite(r, a); }
      else if (op == "fadeall") { unsigned a; in >> a; canvas.FadeToWhite(a); }
      else if (op == "rrect") { PixelRect r = rect(in); unsigned w, h; in >> w >> h; canvas.DrawRoundRectangle(r, PixelSize(w, h)); }
      else if (op == "clear") canvas.Clear();
      else if (op == "clearc") { std::string c; in >> c; canvas.Clear(rcol(c)); }
      else if (op == "clearb") { std::string c; in >> c; Brush b(rcol(c)); canvas.Clear(b); }
      else if (op == "clearw") canvas.ClearWhite();
      else if (op == "polyline") { auto p = pts(in); canvas.DrawPolyline(p.data(), p.size()); }
      else if (op == "segs") { auto p = pts(in); canvas.DrawLineSegments(p.data(), p.size()); }
      else if (op == "poly") { auto p = pts(in); canvas.DrawPolygon(p.data(), p.size()); }
      else if (op == "fan") { auto p = pts(in); canvas.DrawTriangleFan(p.data(), p.size()); }
      else if (op == "hline") { int x1, x2, y; std::string c; in >> x1 >> x2 >> y >> c; canvas.DrawHLine(x1, x2, y, rcol(c)); }
      else if (op == "line") { auto a = pt(in); auto b = pt(in); canvas.DrawLine(a, b); }
      else if (op == "xline") { auto a = pt(in); auto b = pt(in); canvas.DrawExactLine(a, b); }
      else if (op == "piece") { auto a = pt(in); auto b = pt(in); canvas.DrawLinePiece(a, b); }
      else if (op == "two") { auto a = pt(in); auto b = pt(in); auto c = pt(in); canvas.DrawTwoLines(a, b, c); }
      else if (op == "twox") { auto a = pt(in); auto b = pt(in); auto c = pt(in); canvas.DrawTwoLinesExact(a, b, c); }
      else if (op == "circle") { auto c = pt(in); unsigned r; in >> r; canvas.DrawCircle(c, r); }
      else if (op == "seg") { auto c = pt(in); unsigned r, hz; in >> r; auto s = ang(in); auto e = ang(in); in >> hz; canvas.DrawSegment(c, r, s, e, hz != 0); }
      else if (op == "annulus") { auto c = pt(in); unsigned sr, br; in >> sr >> br; auto s = ang(in); auto e = ang(in); canvas.DrawAnnulus(c, sr, br, s, e); }
      else if (op == "keyhole") { auto c = pt(in); unsigned sr, br; in >> sr >> br; auto s = ang(in); auto e = ang(in); canvas.DrawKeyhole(c, sr, br, s, e); }
      else if (op == "arc") { auto c = pt(in); unsigned r; in >> r; auto s = ang(in); auto e = ang(in); canvas.DrawArc(c, r, s, e); }
      else if (op == "focus") canvas.DrawFocusRectangle(rect(in));
      else if (op == "text") { auto p = pt(in); std::string t = unhex(tk(in)); canvas.DrawText(p, t); }
      else if (op == "ttext") { auto p = pt(in); std::string t = unhex(tk(in)); canvas.DrawTransparentText(p, t); }
      else if (op == "otext") { auto p = pt(in); auto r = rect(in); std::string t = unhex(tk(in)); canvas.DrawOpaqueText(p, r, t); }
      else if (op == "ctextr") { auto p = pt(in); auto r = rect(in); std::string t = unhex(tk(in)); canvas.DrawClippedText(p, r, t); }
      else if (op == "ctextw") { auto p = pt(in); unsigned w; in >> w; std::string t = unhex(tk(in)); canvas.DrawClippedText(p, w, t); }
      else if (op == "ctexts") { auto p = pt(in); unsigned w, h; in >> w >> h; std::string t = unhex(tk(in)); canvas.DrawClippedText(p, PixelSize(w, h), t); }
      else if (op == "autoclip") { auto p = pt(in); std::string t = unhex(tk(in)); canvas.TextAutoClipped(p, t); }
      else if (op == "ftext") { auto r = rect(in); unsigned f; in >> f; std::string t = unhex(tk(in)); unsigned n = canvas.DrawFormattedText(r, t, f); rec::Emit("FRET " + rec::U(n)); }
      else if (op == "calc") {
        std::string t = unhex(tk(in)); PixelSize s = canvas.CalcTextSize(t);
        rec::Emit("CALC " + rec::U(s.width) + " " + rec::U(s.height) + " " + rec::U(canvas.CalcTextWidth(t)) + " " +
                  rec::U(canvas.GetFontHeight()) + " " + rec::U(canvas.IsPenOverBrush() ? 1 : 0) + " " +
                  rec::U(canvas.GetWidth()) + " " + rec::U(canvas.GetHeight()) + " " + rec::C(canvas.GetTextColor()) +
                  " " + rec::C(canvas.GetBackgroundColor()));
      }
      else if (op == "glscissor") { int x, y, w, h; in >> x >> y >> w >> h; glScissor(x, y, w, h); }
      else if (op == "glenable") { unsigned c; in >> std::hex >> c; glEnable(c); }
      else if (op == "gldisable") { unsigned c; in >> std::hex >> c; glDisable(c); }
      else if (op == "glbfunc") { unsigned a, b; in >> std::hex >> a >> b; glBlendFunc(a, b); }
      else if (op == "glbcolor") {
        float f[4];
        for (int i = 0; i < 4; ++i) { std::string x; in >> x; uint32_t u = (uint32_t)std::stoul(x, nullptr, 16); std::memcpy(&f[i], &u, 4); }
        glBlendColor(f[0], f[1], f[2], f[3]);
      }
      else if (op == "lbreset") lb.reset();
      else if (op == "lbcheck") { auto r = rect(in); rec::Emit(std::string("LB ") + (lb.check(r) ? "1" : "0")); }
      else if (op == "shadow") { auto p = pt(in); unsigned inv; in >> inv; std::string t = unhex(tk(in)); RenderShadowedText(canvas, t.c_str(), p, inv != 0); }
      else if (op == "tib" || op == "tibs") {
        auto p = pt(in); PixelRect r = rect(in);
        unsigned shape, al, vp, miv, useLb; in >> shape >> al >> vp >> miv >> useLb;
        std::string t = unhex(tk(in));
        TextInBoxMode m; m.shape = LabelShape(shape); m.align = TextInBoxMode::Alignment(al);
        m.vertical_position = TextInBoxMode::VerticalPosition(vp); m.move_in_view = miv != 0;
        bool ok;
        if (op == "tib") ok = TextInBox(canvas, t.c_str(), p, m, r, useLb ? &lb : nullptr);
        else ok = TextInBox(canvas, t.c_str(), p, m, PixelSize(r.right, r.bottom), useLb ? &lb : nullptr);
        rec::Emit(std::string("TIB ") + (ok ? "1" : "0"));
      }
    }
    emit_log();
  }
}
