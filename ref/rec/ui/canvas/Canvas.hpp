// karte2: Aufzeichnungs-Canvas (ersetzt ui/canvas/Canvas.hpp samt opengl/Canvas.hpp).
// Zustand (Pen/Brush/Font/Farben) wie im Original, Blattaufrufe schreiben eine Zeile in rec::Log().
// Inline-Zusammensetzungen des Originals (DrawRectangle, Clear*, DrawClippedText(rc), TextAutoClipped)
// bleiben unveraendert, damit nur Blattaufrufe protokolliert werden.
#pragma once

#include "ui/canvas/Color.hpp"
#include "ui/dim/Rect.hpp"
#include "ui/dim/BulkPoint.hpp"
#include "ui/opengl/System.hpp"
#include "ui/canvas/Brush.hpp"
#include "ui/canvas/Font.hpp"
#include "ui/canvas/Pen.hpp"
#include "ui/canvas/Bitmap.hpp"
#include "Math/Angle.hpp"
#include "rec/Rec.hpp"

#include <string_view>

namespace rec {
inline std::string C(const Color c) {
  char b[16];
  std::snprintf(b, sizeof b, "%02X%02X%02X%02X", c.Red(), c.Green(), c.Blue(), c.Alpha());
  return b;
}
inline std::string R(const PixelRect &r) {
  return D(r.left) + " " + D(r.top) + " " + D(r.right) + " " + D(r.bottom);
}
inline std::string P(const PixelPoint &p) { return D(p.x) + " " + D(p.y); }
inline std::string Pts(const BulkPixelPoint *p, unsigned n) {
  std::string s = U(n);
  for (unsigned i = 0; i < n; ++i) s += " " + D(p[i].x) + "," + D(p[i].y);
  return s;
}
}

class Canvas {
protected:
  PixelPoint offset = {0, 0};
  PixelSize size = {0, 0};

  Pen pen;
  Brush brush;
  const Font *font = nullptr;
  Color text_color = Color(0, 0, 0), background_color = Color(0, 0, 0);
  enum { OPAQUE_, TRANSPARENT_ } background_mode = OPAQUE_;

  void LogPen() const {
    rec::Emit("PEN " + rec::U(pen.GetWidth()) + " " + rec::C(pen.GetColor()) + " " + rec::U((unsigned)pen.GetStyle()));
  }
  void LogBrush() const { rec::Emit("BRUSH " + rec::C(brush.GetColor())); }

public:
  Canvas() noexcept = default;
  Canvas(PixelSize _size) noexcept : size(_size) {}
  Canvas(const Canvas &) = delete;
  Canvas &operator=(const Canvas &) = delete;

  void Create(PixelSize _size) noexcept { size = _size; }

  bool IsPenOverBrush() const noexcept {
    return pen.IsDefined() &&
      (brush.IsHollow() || brush.GetColor() != pen.GetColor());
  }

  bool IsDefined() const noexcept { return true; }
  PixelSize GetSize() const noexcept { return size; }
  unsigned GetWidth() const noexcept { return size.width; }
  unsigned GetHeight() const noexcept { return size.height; }
  PixelRect GetRect() const noexcept { return PixelRect(size); }

  void SelectNullPen() noexcept { pen = Pen(0, COLOR_BLACK); LogPen(); }
  void SelectWhitePen() noexcept { pen = Pen(1, COLOR_WHITE); LogPen(); }
  void SelectWhitePen(unsigned width) noexcept { pen = Pen(width, COLOR_WHITE); LogPen(); }
  void SelectBlackPen() noexcept { pen = Pen(1, COLOR_BLACK); LogPen(); }
  void SelectBlackPen(unsigned width) noexcept { pen = Pen(width, COLOR_BLACK); LogPen(); }

  void SelectHollowBrush() noexcept { brush.Destroy(); LogBrush(); }
  void SelectWhiteBrush() noexcept { brush = Brush(COLOR_WHITE); LogBrush(); }
  void SelectBlackBrush() noexcept { brush = Brush(COLOR_BLACK); LogBrush(); }

  void Select(const Pen &_pen) noexcept { pen = _pen; LogPen(); }
  void Select(const Brush &_brush) noexcept { brush = _brush; LogBrush(); }
  void Select(const Font &_font) noexcept {
    font = &_font;
    rec::Emit("FONT " + rec::U(_font.GetHeight()) + " " + (_font.IsBold() ? "1" : "0") + " " + (_font.IsItalic() ? "1" : "0"));
  }

  void SetTextColor(const Color c) noexcept { text_color = c; rec::Emit("TCOL " + rec::C(c)); }
  Color GetTextColor() const noexcept { return text_color; }
  void SetBackgroundColor(const Color c) noexcept { background_color = c; rec::Emit("BKCOL " + rec::C(c)); }
  Color GetBackgroundColor() const noexcept { return background_color; }
  void SetBackgroundOpaque() noexcept { background_mode = OPAQUE_; rec::Emit("BKO"); }
  void SetBackgroundTransparent() noexcept { background_mode = TRANSPARENT_; rec::Emit("BKT"); }

  void InvertRectangle(PixelRect r) noexcept { rec::Emit("INVRECT " + rec::R(r)); }

  void DrawRectangle(PixelRect r) noexcept {
    DrawFilledRectangle(r, brush);
    if (IsPenOverBrush())
      DrawOutlineRectangle(r);
  }

  void DrawFilledRectangle(PixelRect r, const Color color) noexcept {
    rec::Emit("FRECT " + rec::R(r) + " " + rec::C(color));
  }

  void DrawFilledRectangle(PixelRect r, const Brush &brush) noexcept {
    if (!brush.IsHollow())
      DrawFilledRectangle(r, brush.GetColor());
  }

  void DrawOutlineRectangleGL(PixelRect r) noexcept { rec::Emit("ORECTGL " + rec::R(r)); }
  void DrawOutlineRectangle(PixelRect r) noexcept { rec::Emit("ORECT " + rec::R(r)); }
  void DrawOutlineRectangle(PixelRect r, Color color) noexcept { rec::Emit("ORECTC " + rec::R(r) + " " + rec::C(color)); }

  void FadeToWhite(PixelRect rc, GLubyte alpha) noexcept { rec::Emit("FADE " + rec::R(rc) + " " + rec::U(alpha)); }
  void FadeToWhite(GLubyte alpha) noexcept { rec::Emit("FADEALL " + rec::U(alpha)); }

  void Clear() noexcept { DrawRectangle(PixelRect{GetSize()}); }
  void Clear(const Color color) noexcept { DrawFilledRectangle(PixelRect{GetSize()}, color); }
  void Clear(const Brush &brush) noexcept { DrawFilledRectangle(PixelRect{GetSize()}, brush); }
  void ClearWhite() noexcept { Clear(COLOR_WHITE); }

  void DrawRoundRectangle(PixelRect r, PixelSize e) noexcept {
    rec::Emit("RRECT " + rec::R(r) + " " + rec::U(e.width) + " " + rec::U(e.height));
  }

  void DrawPolyline(const BulkPixelPoint *p, unsigned n) noexcept { rec::Emit("POLYLINE " + rec::Pts(p, n)); }
  void DrawLineSegments(const BulkPixelPoint *p, unsigned n) noexcept { rec::Emit("SEGS " + rec::Pts(p, n)); }
  void DrawPolygon(const BulkPixelPoint *p, unsigned n) noexcept { rec::Emit("POLY " + rec::Pts(p, n)); }
  void DrawTriangleFan(const BulkPixelPoint *p, unsigned n) noexcept { rec::Emit("FAN " + rec::Pts(p, n)); }
  void DrawHLine(int x1, int x2, int y, Color color) noexcept {
    rec::Emit("HLINE " + rec::D(x1) + " " + rec::D(x2) + " " + rec::D(y) + " " + rec::C(color));
  }
  void DrawLine(PixelPoint a, PixelPoint b) noexcept { rec::Emit("LINE " + rec::P(a) + " " + rec::P(b)); }
  void DrawExactLine(PixelPoint a, PixelPoint b) noexcept { rec::Emit("XLINE " + rec::P(a) + " " + rec::P(b)); }
  void DrawLinePiece(const PixelPoint a, const PixelPoint b) noexcept { rec::Emit("PIECE " + rec::P(a) + " " + rec::P(b)); }
  void DrawTwoLines(PixelPoint a, PixelPoint b, PixelPoint c) noexcept {
    rec::Emit("TWO " + rec::P(a) + " " + rec::P(b) + " " + rec::P(c));
  }
  void DrawTwoLinesExact(PixelPoint a, PixelPoint b, PixelPoint c) noexcept {
    rec::Emit("TWOX " + rec::P(a) + " " + rec::P(b) + " " + rec::P(c));
  }
  void DrawCircle(PixelPoint c, unsigned r) noexcept { rec::Emit("CIRCLE " + rec::P(c) + " " + rec::U(r)); }
  void DrawSegment(PixelPoint c, unsigned r, Angle s, Angle e, bool horizon = false) noexcept {
    rec::Emit("SEG " + rec::P(c) + " " + rec::U(r) + " " + rec::HexD(s.Native()) + " " + rec::HexD(e.Native()) + " " + (horizon ? "1" : "0"));
  }
  void DrawAnnulus(PixelPoint c, unsigned sr, unsigned br, Angle s, Angle e) noexcept {
    rec::Emit("ANNULUS " + rec::P(c) + " " + rec::U(sr) + " " + rec::U(br) + " " + rec::HexD(s.Native()) + " " + rec::HexD(e.Native()));
  }
  void DrawKeyhole(PixelPoint c, unsigned sr, unsigned br, Angle s, Angle e) noexcept {
    rec::Emit("KEYHOLE " + rec::P(c) + " " + rec::U(sr) + " " + rec::U(br) + " " + rec::HexD(s.Native()) + " " + rec::HexD(e.Native()));
  }
  void DrawArc(PixelPoint c, unsigned r, Angle s, Angle e) noexcept {
    rec::Emit("ARC " + rec::P(c) + " " + rec::U(r) + " " + rec::HexD(s.Native()) + " " + rec::HexD(e.Native()));
  }

  /** karte3: Bitmap-Befehle mit Ressourcennummer und Rechtecken (Pixel selbst werden nicht verglichen) */
  void Copy(PixelPoint dp, PixelSize ds, const Bitmap &src, PixelPoint sp) noexcept {
    rec::Emit("COPY " + rec::U(src.GetId()) + " " + rec::P(dp) + " " + rec::U(ds.width) + " " + rec::U(ds.height) + " " + rec::P(sp));
  }
  void Copy(const Bitmap &src) noexcept { Copy({0, 0}, size, src, {0, 0}); }
  void StretchNot(const Bitmap &src) noexcept { rec::Emit("STRETCHNOT " + rec::U(src.GetId()) + " " + rec::U(size.width) + " " + rec::U(size.height)); }
  void Stretch(PixelPoint dp, PixelSize ds, const Bitmap &src, PixelPoint sp, PixelSize ss) noexcept {
    rec::Emit("STRETCH " + rec::U(src.GetId()) + " " + rec::P(dp) + " " + rec::U(ds.width) + " " + rec::U(ds.height) +
              " " + rec::P(sp) + " " + rec::U(ss.width) + " " + rec::U(ss.height));
  }
  void Stretch(PixelPoint dp, PixelSize ds, const Bitmap &src) noexcept { Stretch(dp, ds, src, {0, 0}, src.GetSize()); }
  void Stretch(const Bitmap &src) noexcept { Stretch({0, 0}, size, src); }

  void DrawFocusRectangle(PixelRect rc) noexcept { rec::Emit("FOCUS " + rec::R(rc)); }

  const PixelSize CalcTextSize(std::string_view text) const noexcept {
    return font != nullptr ? font->TextSize(text) : PixelSize{0, 0};
  }
  unsigned CalcTextWidth(std::string_view text) const noexcept { return CalcTextSize(text).width; }
  unsigned GetFontHeight() const noexcept { return font != nullptr ? font->GetHeight() : 0; }

  void DrawText(PixelPoint p, std::string_view t) noexcept { rec::Emit("TEXT " + rec::P(p) + " " + rec::HexBytes(t)); }
  void DrawTransparentText(PixelPoint p, std::string_view t) noexcept { rec::Emit("TTEXT " + rec::P(p) + " " + rec::HexBytes(t)); }
  void DrawOpaqueText(PixelPoint p, const PixelRect &rc, std::string_view t) noexcept {
    rec::Emit("OTEXT " + rec::P(p) + " " + rec::R(rc) + " " + rec::HexBytes(t));
  }

  void DrawClippedText(PixelPoint p, const PixelRect &rc, std::string_view text) noexcept {
    if (p.x < rc.right)
      DrawClippedText(p, rc.right - p.x, text);
  }
  void DrawClippedText(PixelPoint p, PixelSize s, std::string_view t) noexcept {
    rec::Emit("CTEXT " + rec::P(p) + " " + rec::U(s.width) + " " + rec::U(s.height) + " " + rec::HexBytes(t));
  }
  void DrawClippedText(PixelPoint p, unsigned width, std::string_view text) noexcept {
    DrawClippedText(p, {width, 16384u}, text);
  }
  void TextAutoClipped(PixelPoint p, std::string_view t) noexcept {
    if (p.x < (int)GetWidth() && p.y < (int)GetHeight())
      DrawClippedText(p, {GetWidth() - p.x, GetHeight() - p.y}, t);
  }

  unsigned DrawFormattedText(PixelRect r, std::string_view text, unsigned format) noexcept {
    rec::Emit("FTEXT " + rec::R(r) + " " + rec::U(format) + " " + rec::HexBytes(text));
    return GetFontHeight();
  }
};
