// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefreiber fuer OpenSoar/src/Terrain (Original), Gegenstueck: terrain_core/src/bin/drv_terrain.rs
// Eine Eingabezeile = eine Ausgabezeile. Zustand bleibt ueber Zeilen erhalten.
// Gebaut mit -fno-access-control (liest Member von RasterTileCache, RasterTile, RasterMap).

#include "Terrain/RasterMap.hpp"
#include "Terrain/RasterTileCache.hpp"
#include "Terrain/RasterProjection.hpp"
#define ENABLE_OPENGL 1
#include "Terrain/HeightMatrix.hpp"
#undef ENABLE_OPENGL
#include "Terrain/WorldFile.hpp"
#include "Terrain/TerrainSettings.hpp"
#include "Geo/GeoBounds.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include "jasper/jas_seq.h"
#include "io/BufferedReader.hxx"
#include "io/BufferedOutputStream.hxx"
#include "io/MemoryReader.hxx"
#include "io/OutputStream.hxx"
#include "../ref/zip_stub/io/ZipLineReader.hpp"

#include <algorithm>
#include <cstdint>
#include <numeric>
#include <vector>
#include <cstring>
#include <iostream>
#include <memory>
#include <new>
#include <sstream>
#include <string>
#include <vector>

// ---------- Hilfen ----------

static void mix(uint64_t &h, uint64_t v) { h ^= v; h *= 0x100000001b3ULL; }
static const uint64_t FNV0 = 0xcbf29ce484222325ULL;

static std::string hx(double d) {
  if (d != d) return "nan";
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[17]; snprintf(b, sizeof b, "%016llx", (unsigned long long)u);
  return b;
}
static double ud(const std::string &s) {
  uint64_t u = strtoull(s.c_str(), nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}

static uint64_t splitmix(uint64_t z) {
  z += 0x9E3779B97F4A7C15ULL;
  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
  z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
  return z ^ (z >> 31);
}

static int32_t genval(uint64_t seed, int mode, uint64_t x, uint64_t y) {
  uint64_t h = splitmix(seed ^ (x * 0x9E3779B1ULL) ^ (y << 32) ^ (y * 0x85EBCA6BULL));
  uint64_t r = h % 1000;
  static const int32_t tab[6] = {40000, -40000, 65543, 32768, 32767, -32767};
  if (r < 20) return -32768;
  if (r < 30) return tab[(h >> 20) % 6];
  if (r < 80) return -(int32_t)((h >> 24) % 700);
  if (mode == 0) return (int32_t)((h >> 32) % 4000);
  uint64_t base = 300 + ((x / 4) * 37 + (y / 4) * 61 + (seed % 97) * 11) % 1700;
  return (int32_t)(base + (h >> 40) % 7);
}

struct Mat {
  std::vector<jas_seqent_t> data;
  std::vector<jas_seqent_t *> rows;
  jas_matrix m;
  Mat(unsigned nrows, unsigned ncols, uint64_t seed, int mode)
    :data((size_t)nrows * ncols + 1), rows(nrows + 1) {
    for (unsigned y = 0; y < nrows; ++y) {
      rows[y] = data.data() + (size_t)y * ncols;
      for (unsigned x = 0; x < ncols; ++x)
        rows[y][x] = genval(seed, mode, x, y);
    }
    std::memset(&m, 0, sizeof m);
    m.numrows_ = nrows;
    m.numcols_ = ncols;
    m.rows_ = rows.data();
  }
};

struct VecWriter : OutputStream {
  std::vector<std::byte> v;
  void Write(std::span<const std::byte> src) override { v.insert(v.end(), src.begin(), src.end()); }
};

// ---------- Zustand ----------

static std::unique_ptr<RasterMap> mp(new RasterMap());
static size_t ov_cap = 0, tiles_cap = 0;
static std::vector<std::byte> saved;
static HeightMatrix hm;

static RasterTileCache &C() { return mp->GetTileCache(); }

static void norm_tiles() {
  auto &c = C();
  for (size_t i = 0, n = c.tiles.GetSize(); i < n; ++i) {
    RasterTile &t = c.tiles.GetLinear(i);
    t.distance = 0;
    t.request = false;
    if (!t.IsDefined()) t.end = RasterLocation(0, 0);
  }
}

static std::string bounds_str(const GeoBounds &b) {
  if (!b.IsValid()) return "inv";
  return hx(b.GetWest().Native()) + " " + hx(b.GetEast().Native()) + " " +
         hx(b.GetSouth().Native()) + " " + hx(b.GetNorth().Native());
}

static std::string state(bool data) {
  auto &c = C();
  std::ostringstream o;
  o << "S " << c.size.x << ' ' << c.size.y << ' ' << c.tile_size.x << ' ' << c.tile_size.y << ' '
    << c.tiles.GetWidth() << ' ' << c.tiles.GetHeight() << ' ' << bounds_str(c.bounds) << ' '
    << c.dirty << ' ' << c.serial.value << ' ' << c.overview.GetSize().x << ' ' << c.overview.GetSize().y;
  uint64_t hs = FNV0;
  for (size_t i = 0; i < c.segments.size(); ++i) {
    mix(hs, c.segments[i].file_offset); mix(hs, c.segments[i].tile); mix(hs, c.segments[i].count);
  }
  o << " seg " << c.segments.size() << ' ' << hs;
  uint64_t ht = FNV0; unsigned nd = 0, nl = 0;
  for (size_t i = 0, n = c.tiles.GetSize(); i < n; ++i) {
    const RasterTile &t = c.tiles.GetLinear(i);
    mix(ht, t.IsDefined()); mix(ht, t.start.x); mix(ht, t.start.y);
    mix(ht, t.request); mix(ht, t.distance);
    if (t.IsDefined()) { ++nd; mix(ht, t.end.x); mix(ht, t.end.y); mix(ht, t.size.x); mix(ht, t.size.y); }
    mix(ht, t.IsLoaded());
    if (t.IsLoaded()) {
      ++nl;
      mix(ht, t.buffer.GetSize().x); mix(ht, t.buffer.GetSize().y);
      if (data) {
        const TerrainHeight *p = t.buffer.GetData();
        for (size_t k = 0, m = (size_t)t.buffer.GetSize().x * t.buffer.GetSize().y; k < m; ++k)
          mix(ht, (uint16_t)p[k].GetValue());
      }
    }
  }
  o << " tiles " << nd << ' ' << nl << ' ' << ht;
  if (data && c.overview.IsDefined()) {
    uint64_t hv = FNV0;
    const TerrainHeight *p = c.overview.GetData();
    for (size_t k = 0, m = (size_t)c.overview.GetSize().x * c.overview.GetSize().y; k < m; ++k)
      mix(hv, (uint16_t)p[k].GetValue());
    o << " ov " << hv << " max " << (int)c.GetMaxElevation().GetValue();
  }
  return o.str();
}

static void setsize(unsigned sx, unsigned sy, unsigned tsx, unsigned tsy, unsigned ntx, unsigned nty) {
  auto &c = C();
  c.SetSize({sx, sy}, {(uint_least16_t)tsx, (uint_least16_t)tsy}, {ntx, nty});
  size_t area = (size_t)c.overview.GetSize().x * c.overview.GetSize().y;
  if (area > ov_cap) {
    std::memset((void *)c.overview.GetData(), 0, area * sizeof(TerrainHeight));
    ov_cap = area;
  }
  size_t nt = (size_t)ntx * nty;
  if (nt > tiles_cap) { tiles_cap = nt; norm_tiles(); }
}

static GeoPoint gp(double lon, double lat) {
  return GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
}

static GeoBounds mkbounds(double lon_min, double lon_max, double lat_min, double lat_max) {
  Angle a = Angle::Degrees(lon_min), b = Angle::Degrees(lon_max);
  Angle c = Angle::Degrees(lat_min), d = Angle::Degrees(lat_max);
  return GeoBounds(GeoPoint(std::min(a, b), std::max(c, d)), GeoPoint(std::max(a, b), std::min(c, d)));
}

static std::string vals(const std::vector<TerrainHeight> &v) {
  uint64_t h = FNV0;
  for (auto &t : v) mix(h, (uint16_t)t.GetValue());
  std::ostringstream o;
  o << "V " << v.size() << ' ' << h;
  char b[8];
  for (size_t i = 0; i < v.size() && i < 4; ++i) { snprintf(b, sizeof b, " %04x", (uint16_t)v[i].GetValue()); o << b; }
  return o.str();
}

static std::string geop(const GeoPoint &p) {
  if (!p.IsValid()) return "inv";
  return hx(p.longitude.Native()) + " " + hx(p.latitude.Native());
}

static std::string hexbytes_to(const std::string &s, std::vector<std::byte> &out) {
  out.clear();
  for (size_t i = 0; i + 1 < s.size(); i += 2)
    out.push_back((std::byte)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return "";
}

int main() {
  std::cout << std::unitbuf;
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string cmd;
    if (!(is >> cmd)) continue;
    auto &c = C();

    if (cmd == "setup") {
      unsigned sx, sy, tsx, tsy, ntx, nty; std::string a, b, cc, d;
      is >> sx >> sy >> tsx >> tsy >> ntx >> nty >> a >> b >> cc >> d;
      mp.reset(new RasterMap());
      ov_cap = 0; tiles_cap = 0;
      setsize(sx, sy, tsx, tsy, ntx, nty);
      auto &c2 = C();
      c2.SetLatLonBounds(ud(a), ud(b), ud(cc), ud(d));
      mp->UpdateProjection();
      std::cout << state(true) << "\n";
    } else if (cmd == "resize") {
      unsigned sx, sy, tsx, tsy, ntx, nty;
      is >> sx >> sy >> tsx >> tsy >> ntx >> nty;
      setsize(sx, sy, tsx, tsy, ntx, nty);
      std::cout << state(true) << "\n";
    } else if (cmd == "bounds") {
      std::string a, b, cc, d; is >> a >> b >> cc >> d;
      c.SetLatLonBounds(ud(a), ud(b), ud(cc), ud(d));
      mp->UpdateProjection();
      std::cout << state(true) << "\n";
    } else if (cmd == "reset") {
      c.Reset();
      ov_cap = 0;
      std::cout << state(true) << "\n";
    } else if (cmd == "seg") {
      unsigned off, tile, cnt; is >> off >> tile >> cnt;
      auto &s = c.segments.append();
      s = RasterTileCache::MarkerSegmentInfo(off, (int)tile);
      s.count = (uint16_t)cnt;
      std::cout << state(true) << "\n";
    } else if (cmd == "starttile") {
      unsigned idx; is >> idx;
      c.StartTile(idx);
      std::cout << state(true) << "\n";
    } else if (cmd == "findseg") {
      unsigned off; is >> off;
      auto *s = c.FindMarkerSegment(off);
      if (!s) std::cout << "FS none\n";
      else std::cout << "FS " << s->file_offset << ' ' << s->tile << ' ' << s->count << "\n";
    } else if (cmd == "ovtile") {
      unsigned idx, sx, sy, ex, ey, nr, nc; unsigned long long seed; int mode;
      is >> idx >> sx >> sy >> ex >> ey >> nr >> nc >> seed >> mode;
      Mat m(nr, nc, seed, mode);
      c.PutOverviewTile(idx, RasterLocation(sx, sy), RasterLocation(ex, ey), m.m);
      std::cout << state(true) << "\n";
    } else if (cmd == "poll") {
      int px, py; unsigned rad; is >> px >> py >> rad;
      bool r = c.PollTiles(SignedRasterLocation(px, py), rad);
      std::ostringstream o;
      o << "P " << r << ' ' << c.dirty << ' ' << c.request_tiles.size();
      for (size_t i = 0; i < c.request_tiles.size(); ++i) o << ' ' << c.request_tiles[i];
      std::cout << o.str() << ' ' << state(true) << "\n";
    } else if (cmd == "tdata") {
      unsigned idx; unsigned long long seed; int mode; is >> idx >> seed >> mode;
      RasterTile &t = c.tiles.GetLinear(idx);
      if (t.IsDefined()) {
        Mat m(t.size.y, t.size.x, seed, mode);
        c.PutTileData(idx, m.m);
      }
      std::cout << state(true) << "\n";
    } else if (cmd == "tdatas") {
      unsigned long long seed; int mode; is >> seed >> mode;
      unsigned idx;
      while (is >> idx) {
        RasterTile &t = c.tiles.GetLinear(idx);
        if (t.IsDefined()) {
          Mat m(t.size.y, t.size.x, seed + idx, mode);
          c.PutTileData(idx, m.m);
        }
      }
      std::cout << state(true) << "\n";
    } else if (cmd == "finish") {
      c.FinishTileUpdate();
      std::cout << state(true) << "\n";
    } else if (cmd == "height") {
      unsigned x, y; is >> x >> y;
      std::cout << "H " << (int)c.GetHeight(RasterLocation(x, y)).GetValue() << "\n";
    } else if (cmd == "interp") {
      unsigned x, y; is >> x >> y;
      std::cout << "H " << (int)c.GetInterpolatedHeight(RasterLocation(x, y)).GetValue() << "\n";
    } else if (cmd == "scan") {
      unsigned sx, sy, ex, ey, n; int ip; is >> sx >> sy >> ex >> ey >> n >> ip;
      std::vector<TerrainHeight> v(n, TerrainHeight((int16_t)0x5555));
      c.ScanLine(RasterLocation(sx, sy), RasterLocation(ex, ey), v.data(), n, ip != 0);
      std::cout << vals(v) << "\n";
    } else if (cmd == "fint") {
      int ox, oy, dx, dy, ho, hd, sf, hc, hs, cl;
      is >> ox >> oy >> dx >> dy >> ho >> hd >> sf >> hc >> hs >> cl;
      auto r = c.FirstIntersection(SignedRasterLocation(ox, oy), SignedRasterLocation(dx, dy),
                                   ho, hd, sf, hc, hs, cl != 0);
      if (!r) std::cout << "F none\n";
      else std::cout << "F " << r->location.x << ' ' << r->location.y << ' ' << r->height << "\n";
    } else if (cmd == "gint") {
      int ox, oy, dx, dy, ho, sf, fl;
      is >> ox >> oy >> dx >> dy >> ho >> sf >> fl;
      auto r = c.GroundIntersection(SignedRasterLocation(ox, oy), SignedRasterLocation(dx, dy), ho, sf, fl);
      std::cout << "G " << r.x << ' ' << r.y << "\n";
    } else if (cmd == "mheight" || cmd == "minterp") {
      std::string a, b; is >> a >> b;
      GeoPoint p(Angle::Native(ud(a)), Angle::Native(ud(b)));
      TerrainHeight h = cmd == "mheight" ? mp->GetHeight(p) : mp->GetInterpolatedHeight(p);
      std::cout << "H " << (int)h.GetValue() << "\n";
    } else if (cmd == "mscan") {
      std::string a, b, cc, d; unsigned n; int ip; is >> a >> b >> cc >> d >> n >> ip;
      std::vector<TerrainHeight> v(n, TerrainHeight((int16_t)0x5555));
      mp->ScanLine(GeoPoint(Angle::Native(ud(a)), Angle::Native(ud(b))),
                   GeoPoint(Angle::Native(ud(cc)), Angle::Native(ud(d))), v.data(), n, ip != 0);
      std::cout << vals(v) << "\n";
    } else if (cmd == "mfint") {
      std::string a, b, cc, d; int ho, hd, hv, hc, hs;
      is >> a >> b >> ho >> cc >> d >> hd >> hv >> hc >> hs;
      auto r = mp->FirstIntersection(GeoPoint(Angle::Native(ud(a)), Angle::Native(ud(b))), ho,
                                     GeoPoint(Angle::Native(ud(cc)), Angle::Native(ud(d))), hd, hv, hc, hs);
      std::cout << "MF " << geop(r.location) << ' ' << r.height << "\n";
    } else if (cmd == "mgint") {
      std::string a, b, cc, d; int ho, hg, fl;
      is >> a >> b >> ho >> hg >> cc >> d >> fl;
      auto r = mp->GroundIntersection(GeoPoint(Angle::Native(ud(a)), Angle::Native(ud(b))), ho, hg,
                                      GeoPoint(Angle::Native(ud(cc)), Angle::Native(ud(d))), fl);
      std::cout << "MG " << geop(r) << "\n";
    } else if (cmd == "mmisc") {
      std::string a, b; unsigned px; is >> a >> b >> px;
      GeoPoint p(Angle::Native(ud(a)), Angle::Native(ud(b)));
      std::cout << "MM " << mp->IsDefined() << ' ' << mp->IsInside(p) << ' ' << geop(mp->GetMapCenter())
                << ' ' << mp->IsDirty() << ' ' << hx(mp->PixelDistance(p, px));
      { auto &rc = mp->raster_tile_cache;
        std::cout << " | " << rc.IsValid() << ' ' << rc.IsDirty() << ' ' << rc.GetSerial().value << ' ' << mp->GetSerial().value << ' '
                  << rc.GetSize().x << ' ' << rc.GetSize().y << ' ' << rc.GetFineSize().x << ' ' << rc.GetFineSize().y << ' '
                  << (rc.IsValid() ? bounds_str(rc.GetBounds()) : std::string("inv")); }
      std::cout << "\n";
    } else if (cmd == "tundef") {
      unsigned idx; is >> idx;
      if (idx < c.tiles.GetSize()) {
        RasterTile &t = c.tiles.GetLinear(idx);
        if (!t.IsDefined()) {
          t.SetRequest();
          Mat m(1, 1, 5, 0);
          c.PutTileData(idx, m.m);
          t.ClearRequest();
        }
      }
      std::cout << state(true) << "\n";
    } else if (cmd == "acc") {
      unsigned idx, x, y; std::string a, b, cc, d; is >> idx >> x >> y >> a >> b >> cc >> d;
      std::ostringstream o; o << "ACC";
      { auto fresh = std::make_unique<RasterTile>();
        o << ' ' << fresh->IsDefined(); }  // request/distance sind im Original uninitialisiert
      if (idx < c.tiles.GetSize()) {
        RasterTile &t = c.tiles.GetLinear(idx);
        bool r0 = t.IsRequested();
        o << ' ' << r0 << ' ' << t.GetDistance();
        t.SetRequest(); o << ' ' << t.IsRequested();
        t.ClearRequest(); o << ' ' << t.IsRequested();
        if (r0) t.SetRequest();
      }
      if (x < c.tiles.GetWidth() && y < c.tiles.GetHeight()) o << " g" << c.tiles.Get(x, y).IsDefined();
      { auto dc = std::make_unique<RasterTileCache>(); o << " d" << dc->IsValid() << dc->GetSerial().value; /* dirty im Original uninitialisiert */ }
      o << " me" << (int)c.GetMaxElevation().GetValue();
      o << " cap1";
      GeoBounds bb = mkbounds(ud(a), ud(b), ud(cc), ud(d));
      if (bb.IsValid()) { c.SetBounds(bb); o << ' ' << bounds_str(c.GetBounds()); }
      std::cout << o.str() << "\n";
    } else if (cmd == "proj") {
      std::string a, b, cc, d, e, f, dd; unsigned sx, sy, px; is >> a >> b >> cc >> d >> sx >> sy >> e >> f >> px >> dd;
      RasterProjection pr;
      GeoBounds bb = mkbounds(ud(a), ud(b), ud(cc), ud(d));
      pr.Set(bb, {sx, sy});
      GeoPoint p = gp(ud(e), ud(f));
      auto fi = pr.ProjectFine(p); auto co = pr.ProjectCoarse(p); auto ro = pr.ProjectCoarseRound(p);
      auto uf = pr.UnprojectFine(fi); auto uc = pr.UnprojectCoarse(co);
      std::ostringstream o;
      o << "PR " << pr.left << ' ' << pr.top << ' ' << hx(pr.x_scale) << ' ' << hx(pr.y_scale)
        << ' ' << fi.x << ' ' << fi.y << ' ' << co.x << ' ' << co.y << ' ' << ro.x << ' ' << ro.y
        << ' ' << geop(uf) << ' ' << geop(uc)
        << ' ' << hx(pr.FinePixelDistance(p, px)) << ' ' << hx(pr.CoarsePixelDistance(p, px))
        << ' ' << pr.DistancePixelsFine(ud(dd)) << ' ' << pr.DistancePixelsCoarse(ud(dd))
        << ' ' << pr.AngleToWidth(Angle::Degrees(ud(f))) << ' ' << pr.AngleToHeight(Angle::Degrees(ud(f)))
        << ' ' << hx(pr.WidthToAngle((double)px).Native()) << ' ' << hx(pr.HeightToAngle((double)px).Native());
      std::cout << o.str() << "\n";
    } else if (cmd == "save") {
      try {
        VecWriter w; BufferedOutputStream bos(w);
        c.SaveCache(bos); bos.Flush();
        saved = w.v;
        uint64_t h = FNV0;
        for (auto b : saved) mix(h, (uint8_t)b);
        std::cout << "SAVE " << saved.size() << ' ' << h << "\n";
      } catch (const std::exception &e) {
        std::cout << "SAVE err " << e.what() << "\n";
      }
    } else if (cmd == "load") {
      int mode = 0; unsigned long long a = 0, b = 0; is >> mode >> a >> b;
      std::vector<std::byte> buf = saved;
      if (mode == 1) { if (a < buf.size()) buf.resize(a); }
      else if (mode == 2) { if (a < buf.size()) buf[a] = (std::byte)((uint8_t)buf[a] ^ (uint8_t)b); }
      else if (mode == 3) { if (a + 4 <= buf.size()) { uint32_t v = (uint32_t)b; std::memcpy(&buf[a], &v, 4); } }
      mp.reset(new RasterMap());
      ov_cap = 0; tiles_cap = 0;
      bool ok = true; std::string msg;
      try {
        MemoryReader mr(std::span<const std::byte>(buf.data(), buf.size()));
        BufferedReader br(mr);
        mp->LoadCache(br);
      } catch (const std::exception &e) { ok = false; msg = e.what(); }
      norm_tiles();
      ov_cap = (size_t)C().overview.GetSize().x * C().overview.GetSize().y;
      tiles_cap = C().tiles.GetSize();
      std::cout << "L " << (ok ? "ok" : "err " + msg) << ' ' << state(ok) << "\n";
    } else if (cmd == "hmfill") {
      std::string a, b, cc, d; unsigned w, h; int ip; is >> a >> b >> cc >> d >> w >> h >> ip;
      GeoBounds bb = mkbounds(ud(a), ud(b), ud(cc), ud(d));
      hm.Fill(*mp, bb, UnsignedPoint2D(w, h), ip != 0);
      std::vector<TerrainHeight> v(hm.GetData(), hm.GetData() + (size_t)w * h);
      std::cout << "HM " << hm.GetSize().x << ' ' << hm.GetSize().y << ' ' << vals(v) << "\n";
    } else if (cmd == "th") {
      int v, di, dw; is >> v >> di >> dw;
      TerrainHeight h((int16_t)v);
      std::cout << "TH " << h.IsInvalid() << ' ' << h.IsWater() << ' ' << h.IsSpecial() << ' ' << (h.GetType() == TerrainType::GROUND ? 0 : h.GetType() == TerrainType::WATER ? 1 : 2) << ' '
                << h.GetValue() << ' ' << h.GetValueOr0() << ' ' << (long long)h.ToDouble(di, dw) << ' '
                << TerrainHeight::Invalid().IsInvalid() << "\n";
    } else if (cmd == "rl") {
      unsigned x, y, x2, y2, bits; is >> x >> y >> x2 >> y2 >> bits;
      RasterLocation a(x, y), b(x2, y2);
      RasterLocation r1 = a >> bits, r2 = a << bits, r3 = a.RoundingRightShift(bits), r4 = a - b, r5 = a + b;
      std::cout << "RL " << r1.x << ' ' << r1.y << ' ' << r2.x << ' ' << r2.y << ' ' << r3.x << ' ' << r3.y << ' ' << r4.x << ' ' << r4.y
                << ' ' << r5.x << ' ' << r5.y << ' ' << ManhattanDistance(a, b) << "\n";
    } else if (cmd == "hmq") {
      unsigned w, h, q; is >> w >> h >> q;
      HeightMatrix m2;
      m2.SetSize(UnsignedPoint2D(w, h), q);
      std::cout << "HQ " << m2.GetSize().x << ' ' << m2.GetSize().y << "\n";
    } else if (cmd == "wf") {
      std::string hexs; unsigned w, h; is >> hexs >> w >> h;
      if (hexs == "-") { zipstub_missing = true; zipstub_content.clear(); }
      else { zipstub_missing = false; hexbytes_to(hexs, zipstub_content); }
      GeoBounds b = LoadWorldFile(nullptr, "x", w, h);
      std::cout << "WF " << bounds_str(b) << "\n";
    } else if (cmd == "ts") {
      int a, b, cc, d, e, f, a2, b2, c2, d2, e2, f2;
      is >> a >> b >> cc >> d >> e >> f >> a2 >> b2 >> c2 >> d2 >> e2 >> f2;
      TerrainRendererSettings s1, s2;
      s1.enable = a & 1; s1.slope_shading = (SlopeShading)(b & 3); s1.contrast = (short)cc;
      s1.brightness = (short)d; s1.ramp = (unsigned short)e; s1.contours = (Contours)(f & 1);
      s2.enable = a2 & 1; s2.slope_shading = (SlopeShading)(b2 & 3); s2.contrast = (short)c2;
      s2.brightness = (short)d2; s2.ramp = (unsigned short)e2; s2.contours = (Contours)(f2 & 1);
      TerrainRendererSettings s3; s3.SetDefaults();
      std::cout << "TS " << (s1 == s2) << (s1 != s2) << (s1 == s1) << ' ' << s3.enable << ' '
                << (int)s3.slope_shading << ' ' << s3.contrast << ' ' << s3.brightness << ' '
                << s3.ramp << ' ' << (int)s3.contours << ' ' << TerrainRendererSettings::NUM_RAMPS << "\n";
    } else if (cmd == "sort") {
      // std::sort (libc++) auf Indizes nach Schluessel, mit Gleichstaenden: Ausgabe = Reihenfolge der Indizes
      unsigned n; is >> n; std::vector<int> key(n);
      for (auto &k : key) is >> k;
      std::vector<uint16_t> idx(n); std::iota(idx.begin(), idx.end(), (uint16_t)0);
      std::sort(idx.begin(), idx.end(), [&](uint16_t a, uint16_t b) { return key[a] < key[b]; });
      std::cout << "SORT";
      for (auto i : idx) std::cout << ' ' << i;
      std::cout << "\n";
    } else if (cmd == "anti") {
      // antiqsort nach McIlroy gegen dieses std::sort: liefert Schluessel, die die Sortierung quadratisch machen
      unsigned n; is >> n; std::vector<int> val(n, (int)n); int nsolid = 0; int cand = 0;
      std::vector<uint16_t> idx(n); std::iota(idx.begin(), idx.end(), (uint16_t)0);
      std::sort(idx.begin(), idx.end(), [&](uint16_t x, uint16_t y) {
        if (val[x] == (int)n && val[y] == (int)n) { if ((int)x == cand) val[x] = nsolid++; else val[y] = nsolid++; }
        if (val[x] == (int)n) cand = x; else if (val[y] == (int)n) cand = y;
        return val[x] < val[y]; });
      std::cout << "ANTI";
      for (auto v : val) std::cout << ' ' << v;
      std::cout << "\n";
    } else {
      std::cout << "unbekannt\n";
    }
  }
  return 0;
}
