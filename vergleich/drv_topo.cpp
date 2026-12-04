// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefreiber fuer OpenSoar/src/Topography (Original, ohne Darstellung) samt shapelib.
// Gegenstueck: topography_core/src/bin/drv_topo.rs (gleiches Zeilenprotokoll).
// Eine Eingabezeile = eine Ausgabezeile, jede Zeile ist unabhaengig (eigenes Dateisystem im Speicher).
// Pruefstuetze: zzip_* ersetzt NUR die Datenquelle (Speicherdateien); die Rechnung bleibt original.
// Gebaut mit -fno-access-control (liest Member von ShapeFile, TopographyFile, TopographyStore, Serial).

#include "Topography/Index.hpp"
#include "Topography/ShapeFile.hpp"
#include "Topography/XShape.hpp"
#include "Topography/TopographyFile.hpp"
#include "Topography/TopographyStore.hpp"
#include "Topography/Convert.hpp"
#include "Projection/WindowProjection.hpp"
#include "Resources.hpp"
#include "Geo/GeoBounds.hpp"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include "io/LineReader.hpp"
#include "system/Path.hpp"
#include "LogFile.hpp"
#include "Topography/shapelib/mapserver.h"
#include "Topography/shapelib/mapshape.h"
#include <zzip/lib.h>

#include <cstdint>
#include <cstring>
#include <cstdio>
#include <exception>
#include <iostream>
#include <map>
#include <memory>
#include <optional>
#include <sstream>
#include <string>
#include <vector>

// ---------- Ressourcen-Symbole (nur Mac/UNIX: ResourceId zeigt auf diese Platzhalter) ----------
#ifndef ANDROID
#define RES(n) extern "C" { std::byte resource_##n[1]; const size_t resource_##n##_size = 1; }
RES(IDB_LANDABLE) RES(IDB_LANDABLE_HD) RES(IDB_LANDABLE_UHD)
RES(IDB_REACHABLE) RES(IDB_REACHABLE_HD) RES(IDB_REACHABLE_UHD)
RES(IDB_TURNPOINT) RES(IDB_TURNPOINT_HD) RES(IDB_TURNPOINT_UHD)
RES(IDB_SMALL) RES(IDB_SMALL_HD) RES(IDB_SMALL_UHD)
RES(IDB_CRUISE) RES(IDB_CRUISE_HD) RES(IDB_CRUISE_UHD)
RES(IDB_TOWN) RES(IDB_TOWN_HD) RES(IDB_TOWN_UHD)
RES(IDB_MARK) RES(IDB_MARK_HD) RES(IDB_MARK_UHD)
RES(IDB_TERRAINWARNING) RES(IDB_TERRAINWARNING_HD) RES(IDB_TERRAINWARNING_UHD)
RES(IDB_AIRPORT_REACHABLE) RES(IDB_AIRPORT_REACHABLE_HD) RES(IDB_AIRPORT_REACHABLE_UHD)
RES(IDB_AIRPORT_UNREACHABLE) RES(IDB_AIRPORT_UNREACHABLE_HD) RES(IDB_AIRPORT_UNREACHABLE_UHD)
RES(IDB_OUTFIELD_REACHABLE) RES(IDB_OUTFIELD_REACHABLE_HD) RES(IDB_OUTFIELD_REACHABLE_UHD)
RES(IDB_OUTFIELD_UNREACHABLE) RES(IDB_OUTFIELD_UNREACHABLE_HD) RES(IDB_OUTFIELD_UNREACHABLE_UHD)
RES(IDB_TARGET) RES(IDB_TARGET_HD) RES(IDB_TARGET_UHD)
RES(IDB_TEAMMATE_POS) RES(IDB_TEAMMATE_POS_HD) RES(IDB_TEAMMATE_POS_UHD)
RES(IDB_AIRPORT_UNREACHABLE2) RES(IDB_AIRPORT_UNREACHABLE2_HD) RES(IDB_AIRPORT_UNREACHABLE2_UHD)
RES(IDB_OUTFIELD_UNREACHABLE2) RES(IDB_OUTFIELD_UNREACHABLE2_HD) RES(IDB_OUTFIELD_UNREACHABLE2_UHD)
RES(IDB_AIRSPACEI) RES(IDB_AIRSPACEI_HD) RES(IDB_AIRSPACEI_UHD)
RES(IDB_MOUNTAIN_TOP) RES(IDB_MOUNTAIN_TOP_HD) RES(IDB_MOUNTAIN_TOP_UHD)
RES(IDB_BRIDGE) RES(IDB_BRIDGE_HD) RES(IDB_BRIDGE_UHD)
RES(IDB_TUNNEL) RES(IDB_TUNNEL_HD) RES(IDB_TUNNEL_UHD)
RES(IDB_TOWER) RES(IDB_TOWER_HD) RES(IDB_TOWER_UHD)
RES(IDB_POWER_PLANT) RES(IDB_POWER_PLANT_HD) RES(IDB_POWER_PLANT_UHD)
RES(IDB_AIRPORT_MARGINAL) RES(IDB_AIRPORT_MARGINAL_HD) RES(IDB_AIRPORT_MARGINAL_UHD)
RES(IDB_OUTFIELD_MARGINAL) RES(IDB_OUTFIELD_MARGINAL_HD) RES(IDB_OUTFIELD_MARGINAL_UHD)
RES(IDB_AIRPORT_MARGINAL2) RES(IDB_AIRPORT_MARGINAL2_HD) RES(IDB_AIRPORT_MARGINAL2_UHD)
RES(IDB_OUTFIELD_MARGINAL2) RES(IDB_OUTFIELD_MARGINAL2_HD) RES(IDB_OUTFIELD_MARGINAL2_UHD)
RES(IDB_MARGINAL) RES(IDB_MARGINAL_HD) RES(IDB_MARGINAL_UHD)
RES(IDB_TRAFFIC_SAFE) RES(IDB_TRAFFIC_SAFE_HD) RES(IDB_TRAFFIC_SAFE_UHD)
RES(IDB_TRAFFIC_WARNING) RES(IDB_TRAFFIC_WARNING_HD) RES(IDB_TRAFFIC_WARNING_UHD)
RES(IDB_TRAFFIC_ALARM) RES(IDB_TRAFFIC_ALARM_HD) RES(IDB_TRAFFIC_ALARM_UHD)
RES(IDB_TASKTURNPOINT) RES(IDB_TASKTURNPOINT_HD) RES(IDB_TASKTURNPOINT_UHD)
RES(IDB_OBSTACLE) RES(IDB_OBSTACLE_HD) RES(IDB_OBSTACLE_UHD)
RES(IDB_MOUNTAIN_PASS) RES(IDB_MOUNTAIN_PASS_HD) RES(IDB_MOUNTAIN_PASS_UHD)
RES(IDB_WEATHER_STATION) RES(IDB_WEATHER_STATION_HD) RES(IDB_WEATHER_STATION_UHD)
RES(IDB_THERMAL_HOTSPOT) RES(IDB_THERMAL_HOTSPOT_HD) RES(IDB_THERMAL_HOTSPOT_UHD)
RES(IDB_VOR) RES(IDB_VOR_HD) RES(IDB_VOR_UHD)
RES(IDB_NDB) RES(IDB_NDB_HD) RES(IDB_NDB_UHD)
RES(IDB_CASTLE) RES(IDB_CASTLE_HD) RES(IDB_CASTLE_UHD)
RES(IDB_INTERSECTION) RES(IDB_INTERSECTION_HD) RES(IDB_INTERSECTION_UHD)
RES(IDB_REPORTING_POINT) RES(IDB_REPORTING_POINT_HD) RES(IDB_REPORTING_POINT_UHD)
RES(IDB_PGTAKEOFF) RES(IDB_PGTAKEOFF_HD) RES(IDB_PGTAKEOFF_UHD)
RES(IDB_PGLANDING) RES(IDB_PGLANDING_HD) RES(IDB_PGLANDING_UHD)
#endif

std::optional<TopographyIndexEntry> ParseTopographyIndexLine_GL(const char *line) noexcept;

struct IconRow { const char *n; ResourceId a, b, c; };
static const IconRow icon_tab[] = {
  {"IDB_LANDABLE", IDB_LANDABLE_ALL},
  {"IDB_REACHABLE", IDB_REACHABLE_ALL},
  {"IDB_TURNPOINT", IDB_TURNPOINT_ALL},
  {"IDB_SMALL", IDB_SMALL_ALL},
  {"IDB_CRUISE", IDB_CRUISE_ALL},
  {"IDB_TOWN", IDB_TOWN_ALL},
  {"IDB_MARK", IDB_MARK_ALL},
  {"IDB_TERRAINWARNING", IDB_TERRAINWARNING_ALL},
  {"IDB_AIRPORT_REACHABLE", IDB_AIRPORT_REACHABLE_ALL},
  {"IDB_AIRPORT_UNREACHABLE", IDB_AIRPORT_UNREACHABLE_ALL},
  {"IDB_OUTFIELD_REACHABLE", IDB_OUTFIELD_REACHABLE_ALL},
  {"IDB_OUTFIELD_UNREACHABLE", IDB_OUTFIELD_UNREACHABLE_ALL},
  {"IDB_TARGET", IDB_TARGET_ALL},
  {"IDB_TEAMMATE_POS", IDB_TEAMMATE_POS_ALL},
  {"IDB_AIRPORT_UNREACHABLE2", IDB_AIRPORT_UNREACHABLE2_ALL},
  {"IDB_OUTFIELD_UNREACHABLE2", IDB_OUTFIELD_UNREACHABLE2_ALL},
  {"IDB_AIRSPACEI", IDB_AIRSPACEI_ALL},
  {"IDB_MOUNTAIN_TOP", IDB_MOUNTAIN_TOP_ALL},
  {"IDB_BRIDGE", IDB_BRIDGE_ALL},
  {"IDB_TUNNEL", IDB_TUNNEL_ALL},
  {"IDB_TOWER", IDB_TOWER_ALL},
  {"IDB_POWER_PLANT", IDB_POWER_PLANT_ALL},
  {"IDB_AIRPORT_MARGINAL", IDB_AIRPORT_MARGINAL_ALL},
  {"IDB_OUTFIELD_MARGINAL", IDB_OUTFIELD_MARGINAL_ALL},
  {"IDB_AIRPORT_MARGINAL2", IDB_AIRPORT_MARGINAL2_ALL},
  {"IDB_OUTFIELD_MARGINAL2", IDB_OUTFIELD_MARGINAL2_ALL},
  {"IDB_MARGINAL", IDB_MARGINAL_ALL},
  {"IDB_TRAFFIC_SAFE", IDB_TRAFFIC_SAFE_ALL},
  {"IDB_TRAFFIC_WARNING", IDB_TRAFFIC_WARNING_ALL},
  {"IDB_TRAFFIC_ALARM", IDB_TRAFFIC_ALARM_ALL},
  {"IDB_TASKTURNPOINT", IDB_TASKTURNPOINT_ALL},
  {"IDB_OBSTACLE", IDB_OBSTACLE_ALL},
  {"IDB_MOUNTAIN_PASS", IDB_MOUNTAIN_PASS_ALL},
  {"IDB_WEATHER_STATION", IDB_WEATHER_STATION_ALL},
  {"IDB_THERMAL_HOTSPOT", IDB_THERMAL_HOTSPOT_ALL},
  {"IDB_VOR", IDB_VOR_ALL},
  {"IDB_NDB", IDB_NDB_ALL},
  {"IDB_CASTLE", IDB_CASTLE_ALL},
  {"IDB_INTERSECTION", IDB_INTERSECTION_ALL},
  {"IDB_REPORTING_POINT", IDB_REPORTING_POINT_ALL},
  {"IDB_PGTAKEOFF", IDB_PGTAKEOFF_ALL},
  {"IDB_PGLANDING", IDB_PGLANDING_ALL},
};

static bool rid_eq(ResourceId x, ResourceId y) {
#ifdef ANDROID
  return std::strcmp((const char *)x, (const char *)y) == 0;
#else
  return x == y;
#endif
}

static std::string rid_name(ResourceId r) {
  if (!r.IsDefined()) return "-";
  for (const auto &t : icon_tab) {
    if (rid_eq(r, t.a)) return t.n;
    if (rid_eq(r, t.b)) return std::string(t.n) + "_HD";
    if (rid_eq(r, t.c)) return std::string(t.n) + "_UHD";
  }
  return "?";
}

// ---------- Hilfen ----------
static void mix(uint64_t &h, uint64_t v) { h ^= v; h *= 0x100000001b3ULL; }
static const uint64_t FNV0 = 0xcbf29ce484222325ULL;

static uint64_t bits(double d) { uint64_t u; std::memcpy(&u, &d, 8); return u; }
static std::string hx(double d) {
  if (d != d) return "nan";
  char b[17]; snprintf(b, sizeof b, "%016llx", (unsigned long long)bits(d));
  return b;
}
static double ud(const std::string &s) {
  uint64_t u = strtoull(s.c_str(), nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static std::string hexs(const std::string &s) {
  static const char *D = "0123456789abcdef";
  std::string o;
  for (unsigned char c : s) { o += D[c >> 4]; o += D[c & 15]; }
  return o;
}
static std::string unhex(const std::string &h) {
  std::string o;
  if (h == "-") return o;
  for (size_t i = 0; i + 1 < h.size(); i += 2)
    o += (char)strtoul(h.substr(i, 2).c_str(), nullptr, 16);
  return o;
}
static uint64_t splitmix(uint64_t z) {
  z += 0x9E3779B97F4A7C15ULL;
  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
  z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
  return z ^ (z >> 31);
}
static std::string hh(uint64_t h) { char b[17]; snprintf(b, sizeof b, "%016llx", (unsigned long long)h); return b; }

// ---------- Speicher-Dateisystem fuer zzip ----------
static std::map<std::string, std::shared_ptr<std::vector<uint8_t>>> g_files;

struct zzip_file { std::shared_ptr<std::vector<uint8_t>> d; size_t pos; };

extern "C" {
struct zzip_file *zzip_open_rb(struct zzip_dir *dir, const char *name) {
  if (dir == nullptr) return nullptr;
  auto it = g_files.find(name);
  if (it == g_files.end()) return nullptr;
  return new zzip_file{it->second, 0};
}
zzip_size_t zzip_fread(void *buf, zzip_size_t size, zzip_size_t nmemb, struct zzip_file *fp) {
  size_t total = size * nmemb;
  size_t rest = fp->d->size() - fp->pos;
  size_t n = total < rest ? total : rest;
  if (n) std::memcpy(buf, fp->d->data() + fp->pos, n);
  fp->pos += n;
  return size ? n / size : 0;
}
zzip_size_t zzip_pread(struct zzip_file *fp, void *buf, zzip_size_t len, zzip_off_t offset) {
  if (offset < 0 || (unsigned long long)offset > fp->d->size()) return 0;
  size_t off = (size_t)offset;
  size_t rest = fp->d->size() - off;
  size_t n = len < rest ? len : rest;
  if (n) std::memcpy(buf, fp->d->data() + off, n);
  return n;
}
zzip_off_t zzip_seek(struct zzip_file *fp, zzip_off_t offset, int whence) {
  long long base;
  switch (whence) {
  case 0: base = 0; break;
  case 1: base = (long long)fp->pos; break;
  case 2: base = (long long)fp->d->size(); break;
  default: return -1;
  }
  long long target = base + offset;
  if (target < 0 || target > (long long)fp->d->size()) return -1;
  fp->pos = (size_t)target;
  return target;
}
int zzip_close(struct zzip_file *fp) { delete fp; return 0; }
void zzip_dir_free(struct zzip_dir *) {}
}

static std::vector<std::string> g_log;
void LogError(std::exception_ptr e) noexcept {
  try { std::rethrow_exception(e); }
  catch (const std::exception &x) { g_log.push_back(x.what()); }
  catch (...) { g_log.push_back("?"); }
}
void LogError(std::exception_ptr e, const char *) noexcept { LogError(e); }

class VecLineReader : public NLineReader {
  std::vector<std::string> lines; size_t i = 0; std::string cur;
public:
  explicit VecLineReader(std::vector<std::string> l) : lines(std::move(l)) {}
  char *ReadLine() override {
    if (i >= lines.size()) return nullptr;
    cur = lines[i++];
    return cur.data();
  }
};

static zzip_dir g_dir{0};

// ---------- Tokenizer ----------
struct Tok {
  std::istringstream in;
  explicit Tok(const std::string &l) : in(l) {}
  std::string s() { std::string x; in >> x; return x; }
  long long n() { std::string x; in >> x; return strtoll(x.c_str(), nullptr, 10); }
  double d() { return ud(s()); }
};

static void load_fs(Tok &t) {
  g_files.clear(); g_log.clear();
  g_dir.refcount = 0;
  long long nf = t.n();
  for (long long i = 0; i < nf; i++) {
    std::string name = t.s();
    std::string tok = t.s();
    size_t colon = tok.find(':');  // "hex:n" = hex-Kopf plus n Nullbytes
    std::string data = unhex(colon == std::string::npos ? tok : tok.substr(0, colon));
    if (colon != std::string::npos) data.resize(data.size() + (size_t)std::stoll(tok.substr(colon + 1)), '\0');
    g_files[name] = std::make_shared<std::vector<uint8_t>>(data.begin(), data.end());
  }
}

// ---------- Ausgaben ----------
static std::string pts_str(const pointObj *p, long n) {
  std::string o = std::to_string(n) + ":";
  if (n <= 24) {
    for (long i = 0; i < n; i++) {
      if (i) o += ";";
      o += hx(p[i].x) + "," + hx(p[i].y) + "," + hx(p[i].z) + "," + hx(p[i].m);
    }
  } else {
    uint64_t h = FNV0;
    for (long i = 0; i < n; i++) { mix(h, bits(p[i].x)); mix(h, bits(p[i].y)); mix(h, bits(p[i].z)); mix(h, bits(p[i].m)); }
    o += "H" + hh(h);
  }
  return o;
}

static std::string shape_str(const shapeObj &s) {
  std::string o = "T" + std::to_string(s.type) + " i" + std::to_string(s.index) + " b" +
    hx(s.bounds.minx) + "," + hx(s.bounds.miny) + "," + hx(s.bounds.maxx) + "," + hx(s.bounds.maxy) +
    " L" + std::to_string(s.numlines);
  for (int l = 0; l < s.numlines; l++) o += " [" + pts_str(s.line[l].point, s.line[l].numpoints) + "]";
  return o;
}

static std::string xshape_str(const XShape &x) {
  std::string o = "b" + hx(x.get_bounds().GetWest().Native()) + "," + hx(x.get_bounds().GetEast().Native()) + "," +
    hx(x.get_bounds().GetSouth().Native()) + "," + hx(x.get_bounds().GetNorth().Native());
  o += " t" + std::to_string((int)x.get_type());
  auto lines = x.GetLines();
  o += " n" + std::to_string(lines.size()) + " l";
  size_t total = 0;
  for (size_t i = 0; i < lines.size(); i++) { if (i) o += ","; o += std::to_string(lines[i]); total += lines[i]; }
  const auto *p = x.GetPoints();
  o += " p" + std::to_string(total) + ":";
  if (total <= 24) {
    for (size_t i = 0; i < total; i++) {
      if (i) o += ";";
      o += hx(p[i].longitude.Native()) + "," + hx(p[i].latitude.Native());
    }
  } else {
    uint64_t h = FNV0;
    for (size_t i = 0; i < total; i++) { mix(h, bits(p[i].longitude.Native())); mix(h, bits(p[i].latitude.Native())); }
    o += "H" + hh(h);
  }
  const char *lab = x.GetLabel();
  o += " lab:";
  o += lab == nullptr ? std::string("N") : "L" + hexs(lab);
  return o;
}

static std::string geopt(const GeoPoint &g) { return hx(g.longitude.Native()) + "," + hx(g.latitude.Native()); }

static std::string iter_str(const TopographyFile &f) {
  std::string o; size_t n = 0;
  for (auto i = f.begin(); i != f.end(); ++i) {
    const XShape &x = *i;
    uint64_t h = FNV0;
    mix(h, bits(x.get_bounds().GetWest().Native())); mix(h, bits(x.get_bounds().GetEast().Native()));
    mix(h, bits(x.get_bounds().GetSouth().Native())); mix(h, bits(x.get_bounds().GetNorth().Native()));
    mix(h, (uint64_t)x.get_type());
    size_t total = 0;
    for (auto l : x.GetLines()) { mix(h, l); total += l; }
    const auto *p = x.GetPoints();
    for (size_t k = 0; k < total; k++) { mix(h, bits(p[k].longitude.Native())); mix(h, bits(p[k].latitude.Native())); }
    const char *lab = x.GetLabel();
    o += " " + std::to_string(x.get_type()) + "/" + std::to_string(x.GetLines().size()) + "/" + hh(h) + "/" +
         (lab ? "L" + hexs(lab) : std::string("N"));
    n++;
  }
  return "N" + std::to_string(n) + o;
}

static WindowProjection make_proj(unsigned w, unsigned h, double scale, const GeoBounds &b) {
  WindowProjection p;
  p.SetScreenSize({w, h});
  p.SetScale(scale);
  p.screen_bounds = b;
  return p;
}

static GeoBounds read_bounds(Tok &t) {
  double W = t.d(), E = t.d(), S = t.d(), N = t.d();
  return GeoBounds(Angle::Native(N), Angle::Native(E), Angle::Native(S), Angle::Native(W));
}

// ---------- Befehle ----------
static std::string cmd_shp(Tok &t) {
  load_fs(t);
  std::string name = t.s();
  try {
    ShapeFile f(&g_dir, name.c_str());
    std::string o = "ok " + std::to_string(f.size()) + " " + std::to_string(f.obj.type) + " " +
      hx(f.GetBounds().minx) + "," + hx(f.GetBounds().miny) + "," + hx(f.GetBounds().maxx) + "," + hx(f.GetBounds().maxy);
    long long ni = t.n();
    for (long long q = 0; q < ni; q++) {
      long long i = t.n();
      o += " | " + std::to_string(i) + " ";
      shapeObj shape; msInitShape(&shape);
      try { f.ReadShape(shape, (size_t)i); o += shape_str(shape); }
      catch (const std::exception &) { o += "F"; }
      msFreeShape(&shape);
      rectObj r; r.minx = r.miny = r.maxx = r.maxy = 0;
      int ret = msSHPReadBounds(f.obj.hSHP, (int)i, &r);
      o += " B" + std::to_string(ret);
      if (ret == 0) o += ":" + hx(r.minx) + "," + hx(r.miny) + "," + hx(r.maxx) + "," + hx(r.maxy);
    }
    msShapefileClose(&f.obj);
    msShapefileClose(&f.obj);
    return o;
  } catch (const std::exception &) { return "fail"; }
}

static std::string cmd_tree(Tok &t) {
  load_fs(t);
  std::string name = t.s();
  try {
    ShapeFile f(&g_dir, name.c_str());
    std::string o = "ok " + std::to_string(f.size());
    long long nr = t.n();
    for (long long q = 0; q < nr; q++) {
      rectObj r; r.minx = t.d(); r.miny = t.d(); r.maxx = t.d(); r.maxy = t.d();
      int ret = f.WhichShapes(&g_dir, r);
      o += " R" + std::to_string(ret) + ":";
      if (ret == MS_SUCCESS) {
        ms_const_bitarray st = f.GetStatus();
        bool first = true;
        for (int i = msGetNextBit(st, 0, (int)f.size()); i >= 0; i = msGetNextBit(st, i + 1, (int)f.size())) {
          if (!first) o += ",";
          o += std::to_string(i); first = false;
        }
      }
    }
    return o;
  } catch (const std::exception &) { return "fail"; }
}

static std::string cmd_dbf(Tok &t) {
  load_fs(t);
  std::string name = t.s();
  DBFHandle h = msDBFOpen(&g_dir, name.c_str(), "rb");
  if (!h) return "fail";
  std::string o = "ok " + std::to_string(h->nRecords) + " " + std::to_string(h->nFields) + " " +
    std::to_string(h->nRecordLength) + " " + std::to_string(h->nHeaderLength);
  long long nq = t.n();
  for (long long q = 0; q < nq; q++) {
    long long e = t.n(), fl = t.n();
    const char *v = msDBFReadStringAttribute(h, (int)e, (int)fl);
    o += " " + std::to_string(e) + "," + std::to_string(fl) + "=" + (v ? "L" + hexs(v) : std::string("N"));
  }
  return o;
}

static std::string cmd_xsh(Tok &t) {
  shapeObj shape; msInitShape(&shape);
  shape.type = (int)t.n();
  shape.bounds.minx = t.d(); shape.bounds.miny = t.d(); shape.bounds.maxx = t.d(); shape.bounds.maxy = t.d();
  double clon = t.d(); double clat = t.d();
  GeoPoint center(Angle::Native(clon), Angle::Native(clat));
  std::string lab = t.s();
  long long nl = t.n();
  shape.numlines = (int)nl;
  shape.line = new lineObj[nl > 0 ? nl : 1];
  for (long long l = 0; l < nl; l++) {
    long long np = t.n();
    std::string kind = t.s();
    shape.line[l].numpoints = (int)np;
    shape.line[l].point = new pointObj[np > 0 ? np : 1];
    if (kind == "G") {
      uint64_t seed = (uint64_t)t.n();
      for (long long k = 0; k < np; k++) {
        uint64_t a = splitmix(seed + 2 * k), b = splitmix(seed + 2 * k + 1);
        shape.line[l].point[k].x = ((double)(a % 3600000) / 10000.0) - 180.0;
        shape.line[l].point[k].y = ((double)(b % 1800000) / 10000.0) - 90.0;
        shape.line[l].point[k].z = 0; shape.line[l].point[k].m = 0;
      }
    } else {
      for (long long k = 0; k < np; k++) {
        shape.line[l].point[k].x = t.d(); shape.line[l].point[k].y = t.d();
        shape.line[l].point[k].z = 0; shape.line[l].point[k].m = 0;
      }
    }
  }
  std::string res;
  try {
    std::string lb;
    const char *lp = nullptr;
    if (lab != "N") { lb = unhex(lab.substr(1)); lp = lb.c_str(); }
    XShape x(shape, center, lp);
    res = "ok " + xshape_str(x);
  } catch (const std::exception &e) { res = std::string("exc ") + e.what(); }
  for (long long l = 0; l < nl; l++) delete[] shape.line[l].point;
  delete[] shape.line;
  shape.line = nullptr; shape.numlines = 0;
  return res;
}

static std::string cmd_upd(Tok &t) {
  load_fs(t);
  std::string name = t.s();
  double thr = t.d(), lthr = t.d(), ithr = t.d();
  unsigned r = (unsigned)t.n(), g = (unsigned)t.n(), b = (unsigned)t.n(), a = (unsigned)t.n();
  int lf = (int)t.n(); unsigned pen = (unsigned)t.n();
  std::unique_ptr<TopographyFile> f;
  try {
    f = std::make_unique<TopographyFile>(&g_dir, name.c_str(), thr, lthr, ithr,
                                         BGRA8Color(r, g, b, a), lf, ResourceId::Null(), ResourceId::Null(),
                                         ResourceId::Null(), pen);
  } catch (const std::exception &e) { return std::string("exc ") + e.what(); }
  std::string o = "ok c" + geopt(f->GetCenter()) + " rc" + std::to_string(g_dir.refcount) + " s" + std::to_string(f->serial.value);
  long long nq = t.n();
  for (long long q = 0; q < nq; q++) {
    std::string k = t.s();
    if (k == "A") {
      try { f->LoadAll(); o += " | A:ok"; } catch (const std::exception &e) { o += std::string(" | A:exc ") + e.what(); }
      o += " s" + std::to_string(f->serial.value) + " " + iter_str(*f);
      continue;
    }
    unsigned w = (unsigned)t.n(), h = (unsigned)t.n(); double scale = t.d();
    GeoBounds bb = read_bounds(t);
    WindowProjection p = make_proj(w, h, scale, bb);
    double ms = p.GetMapScale();
    o += " | U:";
    try { o += f->Update(p) ? "1" : "0"; } catch (const std::exception &e) { o += std::string("exc ") + e.what(); }
    o += " m" + hx(ms) + " s" + std::to_string(f->serial.value) + " v" + (f->IsVisible(ms) ? "1" : "0") +
         (f->IsLabelVisible(ms) ? "1" : "0") + (f->IsLabelImportant(ms) ? "1" : "0") +
         " nt" + hx(f->GetNextScaleThreshold(ms)) + " sk" + std::to_string(f->GetSkipSteps(ms)) + " " + iter_str(*f);
  }
  return o;
}

static std::string entry_str(const std::optional<TopographyIndexEntry> &e) {
  if (!e) return "none";
  std::string o = "n" + hexs(std::string(e->name)) + " sr" + hx(e->shape_range) + " lr" + hx(e->label_range) +
    " ir" + hx(e->important_label_range);
  if (e->icon.IsDefined())
    o += " ic" + rid_name(e->icon) + "," + rid_name(e->big_icon) + "," + rid_name(e->ultra_icon);
  else
    o += " ic-";
  o += " sf" + std::to_string(e->shape_field) + " c" + std::to_string(e->color.Red()) + "," +
       std::to_string(e->color.Green()) + "," + std::to_string(e->color.Blue()) + "," +
       std::to_string(e->color.Alpha()) + " pw" + std::to_string(e->pen_width);
  return o;
}

static std::string cmd_idx(Tok &t) {
  std::string line = unhex(t.s());
  return "A:" + entry_str(ParseTopographyIndexLine(line.c_str())) + " | G:" +
         entry_str(ParseTopographyIndexLine_GL(line.c_str()));
}

static std::string cmd_store(Tok &t, bool nodir = false) {
  load_fs(t);
  std::string dir = t.s();
  std::string tpl = unhex(t.s());
  bool safe = t.n() != 0;
  std::vector<std::string> lines;
  { size_t s = 0; while (s < tpl.size()) { size_t e = tpl.find('\n', s); if (e == std::string::npos) e = tpl.size(); lines.push_back(tpl.substr(s, e - s)); s = e + 1; } }
  VecLineReader rd(lines);
  TopographyStore st;
  zzip_dir *zd = nodir ? nullptr : &g_dir;
  if (dir == "-") st.Load(rd, nullptr, zd);
  else { std::string d = unhex(dir); st.Load(rd, Path(d.c_str()), zd); }
  std::string o = "ok";
  size_t nf = 0; for (auto i = st.begin(); i != st.end(); ++i) nf++;
  o += " files" + std::to_string(nf) + " log" + std::to_string(g_log.size());
  for (auto &m : g_log) o += ":" + hexs(m);
  o += " rc" + std::to_string(g_dir.refcount);
  for (auto i = st.begin(); i != st.end(); ++i) {
    const TopographyFile &f = *i;
    o += " [st" + hx(f.scale_threshold) + " lt" + hx(f.label_threshold) + " it" + hx(f.important_label_threshold) +
         " lf" + std::to_string(f.label_field) + " pw" + std::to_string(f.pen_width) + " c" +
         std::to_string(f.color.Red()) + "," + std::to_string(f.color.Green()) + "," + std::to_string(f.color.Blue()) + "," +
         std::to_string(f.color.Alpha()) + " ic" + rid_name(f.icon) +
         (f.icon.IsDefined() ? "," + rid_name(f.big_icon) + "," + rid_name(f.ultra_icon) : std::string()) +
         " sz" + std::to_string(f.file.size()) + " ctr" + geopt(f.center) + "]";
  }
  long long nq = t.n();
  for (long long q = 0; q < nq; q++) {
    std::string k = t.s();
    if (k == "T") {
      double ms = t.d();
      o += " | T" + hx(st.GetNextScaleThreshold(ms));
    } else if (k == "A") {
      if (safe) { st.LoadAll(); o += " | A"; for (auto i = st.begin(); i != st.end(); ++i) o += " " + iter_str(*i); }
      else o += " | A-";
    } else {
      unsigned w = (unsigned)t.n(), h = (unsigned)t.n(); double scale = t.d();
      GeoBounds bb = read_bounds(t);
      unsigned mx = (unsigned)t.n();
      WindowProjection p = make_proj(w, h, scale, bb);
      unsigned n = st.ScanVisibility(p, mx);
      o += " | S" + std::to_string(n) + " ss" + std::to_string(st.GetSerial()) + " lg" + std::to_string(g_log.size());
      for (auto i = st.begin(); i != st.end(); ++i) o += " " + std::to_string((*i).serial.value) + "/" + iter_str(*i);
    }
  }
  return o;
}

static std::string cmd_str(Tok &t) {
  std::string in = unhex(t.s());
  char *d = msStrdup(in.c_str());
  std::string o = "ok " + hexs(std::string(d));
  free(d);
  return o;
}

// ---------- Grundbausteine: Bitfeld, Rechteck, Shape-Freigabe ----------
static std::string cmd_bit(Tok &t) {
  int n = (int)t.n();
  ms_bitarray a = msAllocBitArray(n);
  std::string o = "ok";
  long long k = t.n();
  for (long long q = 0; q < k; q++) {
    std::string op = t.s();
    if (op == "S") { int i = (int)t.n(), v = (int)t.n(); msSetBit(a, i, v); }
    else if (op == "A") { int v = (int)t.n(); msSetAllBits(a, n, v); }
    else if (op == "F") { int i = (int)t.n(); msFlipBit(a, i); }
    else if (op == "G") { int i = (int)t.n(); o += " g" + std::to_string(msGetBit(a, i) ? 1 : 0); }
    else if (op == "N") { int i = (int)t.n(); o += " n" + std::to_string(msGetNextBit(a, i, n)); }
  }
  size_t w = msGetBitArraySize(n);
  o += " sz" + std::to_string(w);
  char buf[16];
  for (size_t i = 0; i < w; i++) { std::snprintf(buf, sizeof buf, " %08x", (unsigned)a[i]); o += buf; }
  free(a);
  return o;
}

static rectObj read_rect(Tok &t) {
  rectObj r; r.minx = t.d(); r.miny = t.d(); r.maxx = t.d(); r.maxy = t.d();
  return r;
}
static std::string rect_str(const rectObj &r) {
  return hx(r.minx) + "," + hx(r.miny) + "," + hx(r.maxx) + "," + hx(r.maxy);
}

static std::string cmd_rect(Tok &t) {
  rectObj a = read_rect(t), b = read_rect(t);
  pointObj p; p.x = t.d(); p.y = t.d(); p.z = 0; p.m = 0;
  std::string o = "ok ov" + std::to_string(msRectOverlap(&a, &b)) + " co" + std::to_string(msRectContained(&a, &b)) +
                  " pt" + std::to_string(msPointInRect(&p, &a));
  rectObj c = a;
  int r = msRectIntersect(&c, &b);
  o += " is" + std::to_string(r) + ":" + rect_str(c);
  return o;
}

static std::string cmd_prim(Tok &t) {
  shapeObj s; msInitShape(&s);
  std::string o = "ok init" + std::to_string(s.type) + "," + std::to_string(s.index) + "," + rect_str(s.bounds) + "," + std::to_string(s.numlines);
  long long nl = t.n();
  s.numlines = (int)nl;
  s.line = (lineObj *)malloc(sizeof(lineObj) * (nl > 0 ? nl : 1));
  for (long long l = 0; l < nl; l++) {
    long long np = t.n();
    s.line[l].numpoints = (int)np;
    s.line[l].point = (pointObj *)malloc(sizeof(pointObj) * (np > 0 ? np : 1));
    for (long long k = 0; k < np; k++) { s.line[l].point[k].x = (double)k; s.line[l].point[k].y = (double)l; s.line[l].point[k].z = 0; s.line[l].point[k].m = 0; }
  }
  o += " lines" + std::to_string(s.numlines);
  for (long long l = 0; l < nl; l++) o += " p" + std::to_string(s.line[l].numpoints);
  s.type = (int)t.n(); s.index = (int)t.n();
  msFreeShape(&s);
  o += " free" + std::to_string(s.type) + "," + std::to_string(s.index) + "," + rect_str(s.bounds) + "," + std::to_string(s.numlines) +
       (s.line == nullptr ? ",null" : ",set");
  return o;
}

static std::string cmd_vshp(Tok &t) {
  load_fs(t);
  std::string a = t.s(), b = t.s(), c = t.s(), nm = unhex(t.s());
  struct zzip_file *fa = zzip_open_rb(&g_dir, a.c_str());
  struct zzip_file *fb = zzip_open_rb(&g_dir, b.c_str());
  struct zzip_file *fc = zzip_open_rb(&g_dir, c.c_str());
  shapefileObj obj; memset(&obj, 0, sizeof obj);
  int r = msShapefileOpenVirtualFile(&obj, nm.c_str(), fa, fb, fc, 0);
  if (r != 0) return "fail";
  std::string o = "ok " + std::to_string(obj.numshapes) + " " + std::to_string(obj.type) + " " +
    hx(obj.bounds.minx) + "," + hx(obj.bounds.miny) + "," + hx(obj.bounds.maxx) + "," + hx(obj.bounds.maxy) + " " +
    std::to_string(strlen(obj.source)) + " " + std::to_string(obj.isopen) + " " + std::to_string(obj.lastshape);
  msShapefileClose(&obj);
  return o;
}

int main() {
  std::ios::sync_with_stdio(false);
  std::string line;
  while (std::getline(std::cin, line)) {
    Tok t(line);
    std::string cmd = t.s();
    std::string out;
    if (cmd == "shp") out = cmd_shp(t);
    else if (cmd == "tree") out = cmd_tree(t);
    else if (cmd == "dbf") out = cmd_dbf(t);
    else if (cmd == "xsh") out = cmd_xsh(t);
    else if (cmd == "upd") out = cmd_upd(t);
    else if (cmd == "idx") out = cmd_idx(t);
    else if (cmd == "store") out = cmd_store(t);
    else if (cmd == "store0") out = cmd_store(t, true);
    else if (cmd == "str") out = cmd_str(t);
    else if (cmd == "vshp") out = cmd_vshp(t);
    else if (cmd == "bit") out = cmd_bit(t);
    else if (cmd == "rect") out = cmd_rect(t);
    else if (cmd == "prim") out = cmd_prim(t);
    else out = "?";
    std::cout << out << "\n";
  }
  return 0;
}
