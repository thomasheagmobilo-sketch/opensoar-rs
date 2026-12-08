// Treiber karte1_proj: ruft das ORIGINAL-C++ der Kartenprojektion (src/Projection/*) und der Pixel-Typen
// (src/ui/dim/Point.hpp, Size.hpp, Rect.hpp) auf. Die .cpp-Dateien der Projektion werden direkt eingebunden
// (sie liegen nicht in libref). Gebaut mit -fno-access-control (private Member werden ausgegeben) und ohne
// Release-Asserts (wie Android), IEEE-Maßstab (-ffp-contract=off, kein fast-math).
// Eingabe: eine Zeile = ein Fall. Fall-Typen (Doubles/Winkel als 16 Hex-Stellen = Bits, Winkel nativ in Radiant):
//   proj <Op...>   MapWindowProjection; Ops: L s1024 | S scale | O x y | G lon lat | A ang | Z w h | R l t r b | U
//                  | M x | F x | Q radius | g lon lat | s x y | v lon lat | p x y | d x m a | r y x | C i
//                  | T scale step | W art | c (Vollauszug)
//   chart l t r b west north east south faktor modus   ChartProjection::Set (modus 0: TaskProjection, 1: Grenzen/1.3)
//   cmp n <Schritt...>   CompareProjection; Schritte: B s lon lat ang scale w h ox oy | N c s | X c | Y a b | Yp a s
//                  | Z a b | Zp a s | D c
//   dim ...        Pixel-Typen (Rect/Size/Point/BulkPoint), siehe unten
#include <cstdint>
#include <cstring>
#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <string>
#include <sstream>
#include <iostream>
#include <vector>

#include "Math/Angle.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoBounds.hpp"
#include "Geo/Quadrilateral.hpp"
#include "Geo/Flat/TaskProjection.hpp"
#include "ui/dim/Rect.hpp"
#include "Screen/Layout.hpp"
#include "Engine/Waypoint/Waypoint.hpp"

namespace Layout { unsigned scale_1024 = 1024; }   // einzige Layout-Variable, die die Projektion liest

#include "Projection/Projection.cpp"
#include "Projection/WindowProjection.cpp"
#include "Projection/MapWindowProjection.cpp"
#include "Projection/ChartProjection.cpp"
#include "Projection/CompareProjection.cpp"

// GL-Fassung von BulkPixelPoint (ui/dim/opengl/BulkPoint.hpp, Android) mit GLvalue = GLshort (ui/opengl/Types.hpp),
// 1:1 abgeschrieben, weil die GL-Kopfdateien (System.hpp) hier nicht zur Verfügung stehen.
struct GLBulkPixelPoint : Point2D<short, int> {
  constexpr GLBulkPixelPoint() noexcept = default;
  constexpr GLBulkPixelPoint(int _x, int _y) noexcept : Point2D(_x, _y) {}
  constexpr GLBulkPixelPoint(PixelPoint src) noexcept : Point2D(src) {}
  constexpr operator PixelPoint() const noexcept { return PixelPoint(x, y); }
};

static double h2d(const std::string &s) {
  if (s == "nan") return std::nan("");
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static float h2f(const std::string &s) {
  uint32_t u = (uint32_t)std::stoul(s, nullptr, 16);
  float d; std::memcpy(&d, &u, 4); return d;
}
static void od(std::string &o, double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, " %016llx", (unsigned long long)u); o += b;
}
static void oi(std::string &o, long long v) { o += " " + std::to_string(v); }
static void oa(std::string &o, Angle a) { od(o, a.Native()); }
static void ogeo(std::string &o, const GeoPoint &g) { oa(o, g.longitude); oa(o, g.latitude); }
static void opt(std::string &o, PixelPoint p) { oi(o, p.x); oi(o, p.y); }
static void osz(std::string &o, PixelSize s) { oi(o, s.width); oi(o, s.height); }
static void orc(std::string &o, const PixelRect &r) { oi(o, r.left); oi(o, r.top); oi(o, r.right); oi(o, r.bottom); }
static void obounds(std::string &o, const GeoBounds &b) { oa(o, b.GetWest()); oa(o, b.GetEast()); oa(o, b.GetSouth()); oa(o, b.GetNorth()); }

static std::string tk(std::istringstream &in) { std::string s; in >> s; return s; }
static GeoPoint rgeo(std::istringstream &in) { double lon = h2d(tk(in)); double lat = h2d(tk(in)); return GeoPoint(Angle::Native(lon), Angle::Native(lat)); }

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

static void dump(std::string &o, const WindowProjection &w) {
  oi(o, w.IsValid());
  od(o, w.GetScale()); od(o, w.draw_scale); od(o, w.inv_draw_scale);
  opt(o, w.GetScreenOrigin());
  ogeo(o, w.GetGeoLocation());
  oa(o, w.GetScreenAngle());
  oi(o, w.screen_rotation.cost); oi(o, w.screen_rotation.sint);
  osz(o, w.GetScreenSize());
  orc(o, w.GetScreenRect());
  opt(o, w.GetScreenCenter());
  od(o, w.GetScreenWidthMeters());
  oi(o, w.GetScreenDistance()); oi(o, w.GetMinScreenDistance());
  od(o, w.GetScreenDistanceMeters());
  ogeo(o, w.GetGeoScreenCenter());
  GeoQuadrilateral q = w.GetGeoQuadrilateral();
  ogeo(o, q.top_left); ogeo(o, q.top_right); ogeo(o, q.bottom_left); ogeo(o, q.bottom_right);
  obounds(o, w.GetScreenBounds());
  od(o, w.GetMapScale());
  oi(o, w.GetMapResolutionFactor());
}

static void proj_case(std::istringstream &in, std::string &o) {
  auto *p = mk<MapWindowProjection>();
  std::string op;
  while (in >> op) {
    o += ";";
    if (op == "L") { Layout::scale_1024 = (unsigned)std::stoul(tk(in)); }
    else if (op == "S") p->SetScale(h2d(tk(in)));
    else if (op == "O") { int x = std::stoi(tk(in)); int y = std::stoi(tk(in)); p->SetScreenOrigin(x, y); }
    else if (op == "G") p->SetGeoLocation(rgeo(in));
    else if (op == "A") p->SetScreenAngle(Angle::Native(h2d(tk(in))));
    else if (op == "Z") { unsigned w = (unsigned)std::stoul(tk(in)); unsigned h = (unsigned)std::stoul(tk(in)); p->SetScreenSize(PixelSize(w, h)); }
    else if (op == "R") { int l = std::stoi(tk(in)); int t = std::stoi(tk(in)); int r = std::stoi(tk(in)); int b = std::stoi(tk(in)); p->SetMapRect(PixelRect(l, t, r, b)); }
    else if (op == "U") p->UpdateScreenBounds();
    else if (op == "M") p->SetMapScale(h2d(tk(in)));
    else if (op == "F") p->SetFreeMapScale(h2d(tk(in)));
    else if (op == "Q") p->SetScaleFromRadius(h2d(tk(in)));
    else if (op == "g") { GeoPoint g = rgeo(in); opt(o, p->GeoToScreen(g)); }
    else if (op == "s") { int x = std::stoi(tk(in)); int y = std::stoi(tk(in)); ogeo(o, p->ScreenToGeo(PixelPoint(x, y))); }
    else if (op == "v") {
      GeoPoint g = rgeo(in); oi(o, p->GeoVisible(g));
      auto r = p->GeoToScreenIfVisible(g); oi(o, r.has_value()); if (r) opt(o, *r);
    }
    else if (op == "p") { int x = std::stoi(tk(in)); int y = std::stoi(tk(in)); oi(o, p->ScreenVisible(PixelPoint(x, y))); }
    else if (op == "d") {
      int x = std::stoi(tk(in)); double m = h2d(tk(in)); Angle a = Angle::Native(h2d(tk(in)));
      od(o, p->DistancePixelsToMeters(x)); od(o, p->DistanceMetersToPixels(m));
      oa(o, p->PixelsToAngle(x)); od(o, p->AngleToPixels(a)); oi(o, p->GeoToScreenDistance(m));
    }
    else if (op == "r") { int y = std::stoi(tk(in)); int x = std::stoi(tk(in)); opt(o, PixelPoint(p->GetScreenAngleRotation(y).Rotate(x))); }
    else if (op == "C") { unsigned i = (unsigned)std::stoul(tk(in)); od(o, p->CalculateMapScale(i)); }
    else if (op == "T") { double s = h2d(tk(in)); int st = std::stoi(tk(in)); od(o, p->StepMapScale(s, st)); }
    else if (op == "W") {
      int art = std::stoi(tk(in));
      Waypoint wp(GeoPoint(Angle::Zero(), Angle::Zero()));
      wp.type = art == 1 ? Waypoint::Type::AIRFIELD : art == 2 ? Waypoint::Type::OUTLANDING : Waypoint::Type::NORMAL;
      oi(o, p->WaypointInScaleFilter(wp));
    }
    else if (op == "c") dump(o, *p);
  }
}

static void chart_case(std::istringstream &in, std::string &o) {
  int l = std::stoi(tk(in)), t = std::stoi(tk(in)), r = std::stoi(tk(in)), b = std::stoi(tk(in));
  double west = h2d(tk(in)), north = h2d(tk(in)), east = h2d(tk(in)), south = h2d(tk(in));
  double factor = h2d(tk(in)); int mode = std::stoi(tk(in));
  GeoBounds bounds(GeoPoint(Angle::Native(west), Angle::Native(north)), GeoPoint(Angle::Native(east), Angle::Native(south)));
  auto *c = mk<ChartProjection>();
  PixelRect rc(l, t, r, b);
  if (mode == 0) c->Set(rc, TaskProjection(bounds), factor);
  else {
    // Set(rc, const OrderedTaskPoint &): GeoBounds -> TaskProjection(bounds), 1.3 (siehe ChartProjection.cpp)
    c->Set(rc, TaskProjection(bounds), 1.3);
  }
  dump(o, *c);
}

static void cmp_dump(std::string &o, const CompareProjection &c) {
  oi(o, c.IsDefined()); od(o, c.max_delta); od(o, c.latitude_cos);
  ogeo(o, c.corners.top_left); ogeo(o, c.corners.top_right); ogeo(o, c.corners.bottom_left); ogeo(o, c.corners.bottom_right);
}

static void cmp_case(std::istringstream &in, std::string &o) {
  int n = std::stoi(tk(in));
  WindowProjection *wp[2] = { mk<WindowProjection>(), mk<WindowProjection>() };
  CompareProjection *cp[2] = { mk<CompareProjection>(), mk<CompareProjection>() };
  cp[0]->Clear(); cp[1]->Clear();
  for (int i = 0; i < n; i++) {
    std::string op = tk(in); o += ";";
    if (op == "B") {
      int s = std::stoi(tk(in)); GeoPoint g = rgeo(in); Angle a = Angle::Native(h2d(tk(in))); double sc = h2d(tk(in));
      unsigned w = (unsigned)std::stoul(tk(in)), h = (unsigned)std::stoul(tk(in)); int ox = std::stoi(tk(in)), oy = std::stoi(tk(in));
      WindowProjection &W = *wp[s];
      W.SetScale(sc); W.SetGeoLocation(g); W.SetScreenAngle(a); W.SetScreenSize(PixelSize(w, h)); W.SetScreenOrigin(ox, oy); W.UpdateScreenBounds();
    } else if (op == "N") { int c = std::stoi(tk(in)); int s = std::stoi(tk(in)); *cp[c] = CompareProjection(*wp[s]); cmp_dump(o, *cp[c]); }
    else if (op == "X") { int c = std::stoi(tk(in)); cp[c]->Clear(); oi(o, cp[c]->IsDefined()); }
    else if (op == "Y") { int a = std::stoi(tk(in)); int b = std::stoi(tk(in)); oi(o, cp[a]->Compare(*cp[b])); }
    else if (op == "Yp") { int a = std::stoi(tk(in)); int s = std::stoi(tk(in)); oi(o, cp[a]->Compare(*wp[s])); }
    else if (op == "Z") { int a = std::stoi(tk(in)); int b = std::stoi(tk(in)); oi(o, cp[a]->CompareAndUpdate(*cp[b])); cmp_dump(o, *cp[a]); }
    else if (op == "Zp") { int a = std::stoi(tk(in)); int s = std::stoi(tk(in)); oi(o, cp[a]->CompareAndUpdate(*wp[s])); cmp_dump(o, *cp[a]); }
    else if (op == "D") { int c = std::stoi(tk(in)); cmp_dump(o, *cp[c]); }
  }
}

// dim l t r b l2 t2 r2 b2 w h px py v W H fw fh f
//   Rechteck r, zweites Rechteck r2, Größe (w,h) (klein, <= 2^29), Punkt (px,py), Zahl v,
//   Größe (W,H) (voller 32-Bit-Bereich) fuer Größen-Rechnung, fw/fh (Größen fuer float-Rechnung), f (float-Bits, 8 Hex)
static void dim_case(std::istringstream &in, std::string &o) {
  int l = std::stoi(tk(in)), t = std::stoi(tk(in)), r = std::stoi(tk(in)), b = std::stoi(tk(in));
  int l2 = std::stoi(tk(in)), t2 = std::stoi(tk(in)), r2 = std::stoi(tk(in)), b2 = std::stoi(tk(in));
  unsigned w = (unsigned)std::stoul(tk(in)), h = (unsigned)std::stoul(tk(in));
  int px = std::stoi(tk(in)), py = std::stoi(tk(in)), v = std::stoi(tk(in));
  unsigned W = (unsigned)std::stoul(tk(in)), H = (unsigned)std::stoul(tk(in));
  unsigned fw = (unsigned)std::stoul(tk(in)), fh = (unsigned)std::stoul(tk(in));
  float f = h2f(tk(in));
  PixelRect R(l, t, r, b), R2(l2, t2, r2, b2);
  PixelSize S(w, h), BIG(W, H);
  PixelPoint P(px, py);
  o += ";";
  // Größen
  osz(o, PixelSize(w)); osz(o, PixelSize((int)W, (int)H)); osz(o, PixelSize((unsigned)W, (unsigned)H));
  osz(o, PixelSize((long)(int)W, (long)(int)H)); osz(o, PixelSize(UnsignedPoint2D(W, H)));
  oi(o, BIG == PixelSize(W, H)); oi(o, BIG != PixelSize(H, W));
  osz(o, BIG + S); osz(o, BIG * w); osz(o, S / (h ? h : 1u));
  { PixelSize F(fw, fh); osz(o, F * f); osz(o, F / f); }
  { UnsignedPoint2D u = (UnsignedPoint2D)BIG; oi(o, u.x); oi(o, u.y); }
  o += ";";
  // Punkte
  opt(o, P.At(v, -v)); opt(o, P + S); opt(o, P - S);
  { GLBulkPixelPoint bp(px, py); oi(o, bp.x); oi(o, bp.y); PixelPoint back = bp; opt(o, back);
    GLBulkPixelPoint bq(P); oi(o, bq.x); oi(o, bq.y); PixelPoint back2 = bq; opt(o, back2);
    GLBulkPixelPoint bz; (void)bz; }
  o += ";";
  // Rechteck: Konstruktoren
  orc(o, PixelRect(P, PixelPoint(v, py)));
  orc(o, PixelRect(P, S));
  orc(o, PixelRect(BIG));
  orc(o, PixelRect(P));
  orc(o, PixelRect::Centered(P, S));
  o += ";";
  // Rechteck: Abfragen
  oi(o, R.IsEmpty()); opt(o, R.GetOrigin()); osz(o, R.GetSize()); opt(o, R.GetCenter());
  opt(o, R.GetTopLeft()); opt(o, R.GetTopMiddle()); opt(o, R.GetTopRight());
  opt(o, R.GetMiddleLeft()); opt(o, R.GetMiddleRight());
  opt(o, R.GetBottomLeft()); opt(o, R.GetBottomMiddle()); opt(o, R.GetBottomRight());
  oi(o, R.GetWidth()); oi(o, R.GetHeight());
  oi(o, R.Contains(P)); oi(o, R.Contains(R2)); oi(o, R.OverlapsWith(R2)); oi(o, R2.OverlapsWith(R));
  oi(o, R.Contains(R.GetTopLeft())); oi(o, R.Contains(R.GetBottomRight())); oi(o, R.Contains(R.GetBottomRight().At(-1, -1)));
  orc(o, R.WithMargin(S)); orc(o, R.WithMargin(v)); orc(o, R.WithPadding(S)); orc(o, R.WithPadding(v));
  opt(o, R.CenteredTopLeft(S));
  o += ";";
  // Teilen
  { auto s = R.VerticalSplit(v); orc(o, s.first); orc(o, s.second); }
  { auto s = R.VerticalSplit(); orc(o, s.first); orc(o, s.second); }
  { auto s = R.HorizontalSplit(v); orc(o, s.first); orc(o, s.second); }
  { auto s = R.HorizontalSplit(); orc(o, s.first); orc(o, s.second); }
  orc(o, R.LeftAligned(w)); orc(o, R.RightAligned(w)); orc(o, R.TopAligned(h)); orc(o, R.BottomAligned(h));
  o += ";";
  // Rest-Rechtecke
  orc(o, R.RemainingLeftOf(v)); orc(o, R.RemainingLeftOf(R2));
  orc(o, R.RemainingLeftOfSafe(v, w)); orc(o, R.RemainingLeftOfSafe(R2, w));
  orc(o, R.RemainingLeftOfSafe(v)); orc(o, R.RemainingLeftOfSafe(R2));
  orc(o, R.RemainingRightOf(v)); orc(o, R.RemainingRightOf(R2));
  orc(o, R.RemainingRightOfSafe(v, w)); orc(o, R.RemainingRightOfSafe(R2, w));
  orc(o, R.RemainingRightOfSafe(v)); orc(o, R.RemainingRightOfSafe(R2));
  orc(o, R.Below(h));
  orc(o, R.RemainingAbove(v)); orc(o, R.RemainingAbove(R2));
  orc(o, R.RemainingAboveSafe(v, h)); orc(o, R.RemainingAboveSafe(R2, h));
  orc(o, R.RemainingAboveSafe(v)); orc(o, R.RemainingAboveSafe(R2));
  orc(o, R.RemainingBelow(v)); orc(o, R.RemainingBelow(R2));
  orc(o, R.RemainingBelowSafe(v, h)); orc(o, R.RemainingBelowSafe(R2, h));
  orc(o, R.RemainingBelowSafe(v)); orc(o, R.RemainingBelowSafe(R2));
  o += ";";
  // Abschneiden
  { PixelRect c = R; PixelRect a = c.CutLeftSafe(w, h); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutLeftSafe(w); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutRightSafe(w, h); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutRightSafe(w); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutTopSafe(h, w); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutTopSafe(h); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutBottomSafe(h, w); orc(o, a); orc(o, c); }
  { PixelRect c = R; PixelRect a = c.CutBottomSafe(h); orc(o, a); orc(o, c); }
  o += ";";
  // verändernde Funktionen
  { PixelRect c = R; c.Offset(px, py); orc(o, c); c.Grow(v); orc(o, c); c.Grow(px, py); orc(o, c); oi(o, c.IsEmpty()); c.SetEmpty(); orc(o, c); oi(o, c.IsEmpty()); }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    std::string o;
    if (typ == "proj") proj_case(in, o);
    else if (typ == "chart") chart_case(in, o);
    else if (typ == "cmp") cmp_case(in, o);
    else if (typ == "dim") dim_case(in, o);
    std::cout << o << "\n";
  }
}
