// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für das Crate wegpunkte (Welle k2b): ruft das ORIGINAL-C++ src/Waypoint (+ io/BufferedCsvReader, StringConverter).
// Eine Eingabezeile = ein Fall, eine Ausgabezeile. Zeichenketten als "x"+Hex ("x" allein = leer), Zahlen als Hex der Bits.
#include "Waypoint/WaypointReader.hpp"
#include <cstdlib>
#include <new>

// BufferedReader (DynamicFifoBuffer, new[]) liefert nichtinitialisierten Speicher; ParseLocationUTM liest bei einer abgeschnittenen
// Zeile ("W NAME 3") hinter das Zeilenende (Original-UB). Damit die Referenz nicht vom Heap-Zustand des Laeufers abhaengt
// (GitHub macOS meldete dort n2 statt n1), sind alle new[]-Puffer mit 0 belegt (Rust: vec![0; n]), wie in drv_devdrv2.
void *operator new[](std::size_t n) { void *p = std::calloc(n ? n : 1, 1); if (!p) throw std::bad_alloc(); return p; }
void operator delete[](void *p) noexcept { std::free(p); }
void operator delete[](void *p, std::size_t) noexcept { std::free(p); }
#include "Waypoint/WaypointFileType.hpp"
#include "Waypoint/Factory.hpp"
#include "Waypoint/CupParser.hpp"
#include "Waypoint/CupWriter.hpp"
#include "Waypoint/LastUsed.hpp"
#include "Waypoint/WaypointDetailsReader.hpp"
#include "Waypoint/WaypointFilter.hpp"
#include "Waypoint/WaypointList.hpp"
#include "Waypoint/WaypointListBuilder.hpp"
#include "Terrain/RasterTerrain.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/Waypoint/Origin.hpp"
#include "RadioFrequency.hpp"
#include "Operation/ProgressListener.hpp"
#include "io/StringConverter.hpp"
#include "io/BufferedReader.hxx"
#include "io/MemoryReader.hxx"
#include "io/BufferedOutputStream.hxx"
#include "io/StringOutputStream.hxx"
#include "system/Path.hpp"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <unistd.h>
#include <sys/stat.h>
#include <vector>
#include <stdexcept>
#include "io/ZipReader.hpp"

#include "io/ConfiguredFile.hpp"
#include "io/MapFile.hpp"
// Pruefstuetze: Profil/Kartendatei (ReadFileFromProfile) wird nicht getestet
std::unique_ptr<FileReader> OpenConfiguredFile(std::string_view) { return nullptr; }
std::optional<ZipReader> OpenInMapFile(const char *) { return std::nullopt; }
// Pruefstuetze: ReadWaypointFile(zzip_dir...) wird nicht getestet; ZipReader.cpp braucht zzip-Typen (ZZIP_STAT).
ZipReader::ZipReader(struct zzip_dir *, const char *) : file(nullptr) { throw std::runtime_error("zip"); }
ZipReader::~ZipReader() {}
uint_least64_t ZipReader::GetSize() const { return 0; }
uint_least64_t ZipReader::GetPosition() const { return 0; }
std::size_t ZipReader::Read(std::span<std::byte>) { return 0; }

static double h2d(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double d; std::memcpy(&d, &u, 8); return d;
}
static std::string d2h(double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}
static std::string unhex(const std::string &s) {
  std::string r;
  for (size_t i = 1; i + 2 <= s.size(); i += 2) r.push_back((char)std::stoi(s.substr(i, 2), nullptr, 16));
  return r;
}
static std::string tohex(const std::string &s) {
  std::string r = "x"; char b[4];
  for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; }
  return r;
}
static GeoPoint geo_native(double lon, double lat) {
  return GeoPoint(Angle::Native(lon), Angle::Native(lat));
}

class NullProgress final : public ProgressListener {
public:
  void SetProgressRange(unsigned) noexcept override {}
  void SetProgressPosition(unsigned) noexcept override {}
};

static std::string dumpwp(const Waypoint &w) {
  std::ostringstream o;
  o << "{" << w.id << ":" << w.original_id << ":" << tohex(w.name) << ":" << tohex(w.shortname) << ":"
    << tohex(w.comment) << ":" << tohex(w.details) << ":";
  bool any = false;
  for (const auto &s : w.files_embed) { o << (any ? "," : "") << tohex(s); any = true; }
  if (!any) o << "-";
  o << ":"; any = false;
  for (const auto &s : w.files_external) { o << (any ? "," : "") << tohex(s); any = true; }
  if (!any) o << "-";
  o << ":" << d2h(w.location.longitude.Native()) << ":" << d2h(w.location.latitude.Native())
    << ":" << w.has_elevation << ":" << (w.has_elevation ? d2h(w.elevation) : std::string("-")) << ":" << (unsigned)w.type << ":"
    << w.flags.turn_point << w.flags.home << w.flags.start_point << w.flags.finish_point << w.flags.watched << ":";
  if (w.runway.IsDirectionDefined()) o << w.runway.GetDirectionDegrees() << "/" << d2h(w.runway.GetDirection().Native());
  else o << "-";
  o << ":";
  if (w.runway.IsLengthDefined()) o << w.runway.GetLength(); else o << "-";
  o << ":" << (w.radio_frequency.IsDefined() ? (long)w.radio_frequency.GetKiloHertz() : -1L)
    << ":" << (unsigned)w.origin << "}";
  return o.str();
}

static std::string dump_all(const Waypoints &wps) {
  std::ostringstream o;
  o << " n" << wps.size();
  for (const auto &p : wps) o << " " << dumpwp(*p);
  return o.str();
}

static std::string tmpdir() {
  const char *t = getenv("OSRS_TMP"); if (!t || !*t) t = getenv("TMPDIR");
  return t && *t ? t : "/tmp";
}

static std::string write_tmp(const std::string &name, const std::string &data) {
  std::string p = tmpdir() + "/k2b_" + std::to_string((long)getpid()) + "_" + name;
  FILE *f = fopen(p.c_str(), "wb");
  if (f) { if (!data.empty()) fwrite(data.data(), 1, data.size(), f); fclose(f); }
  return p;
}

static std::string rd(std::istringstream &in) {
  unsigned type, origin, mode; std::string hx;
  in >> type >> origin >> mode >> hx;
  std::string data = unhex(hx);
  std::string path = write_tmp("rd.bin", data);
  Waypoints wps;
  RasterTerrain terrain;
  w52_terrain_mode = mode > 0 ? (int)(mode - 1) : 0;
  WaypointFactory factory((WaypointOrigin)origin, mode > 0 ? &terrain : nullptr);
  NullProgress progress;
  std::string res = "OK";
  try {
    ReadWaypointFile(Path(path.c_str()), (WaypointFileType)type, wps, factory, progress);
  } catch (...) {
    res = "EXC";
  }
  unlink(path.c_str());
  return res + dump_all(wps);
}

static std::string ft(std::istringstream &in) {
  std::string nx, cx; in >> nx >> cx;
  std::string name = unhex(nx);
  std::string dir = tmpdir() + "/k2b_ft_" + std::to_string((long)getpid());
  mkdir(dir.c_str(), 0777);
  std::string path = dir + "/" + name;
  bool have = cx != "-";
  if (have) {
    FILE *f = fopen(path.c_str(), "wb");
    std::string data = unhex(cx);
    if (f) { if (!data.empty()) fwrite(data.data(), 1, data.size(), f); fclose(f); }
  }
  auto t = DetermineWaypointFileType(Path(path.c_str()));
  if (have) unlink(path.c_str());
  rmdir(dir.c_str());
  return "t" + std::to_string((unsigned)t);
}

static Waypoint make_wp(std::istringstream &in) {
  std::string a[15];
  for (auto &x : a) in >> x;
  Waypoint w(geo_native(h2d(a[0]), h2d(a[1])));
  w.elevation = h2d(a[2]);
  w.has_elevation = std::stoi(a[3]) != 0;
  w.type = (Waypoint::Type)std::stoi(a[4]);
  w.origin = (WaypointOrigin)std::stoi(a[5]);
  w.name = unhex(a[6]);
  w.shortname = unhex(a[7]);
  w.comment = unhex(a[8]);
  int f = std::stoi(a[9]);
  w.flags.turn_point = f & 1; w.flags.home = f & 2; w.flags.start_point = f & 4;
  w.flags.finish_point = f & 8; w.flags.watched = f & 16;
  int dir = std::stoi(a[10]);
  if (dir >= 0) w.runway.SetDirectionDegrees((unsigned)dir);
  long len = std::stol(a[11]);
  if (len >= 0) w.runway.SetLength((unsigned)len);
  long fr = std::stol(a[12]);
  if (fr >= 0) w.radio_frequency = RadioFrequency::FromKiloHertz((unsigned)fr);
  w.details = unhex(a[13]);
  w.original_id = (unsigned)std::stoul(a[14]);
  w.id = 0;
  return w;
}

static std::string cw(std::istringstream &in) {
  unsigned n, origin; in >> n >> origin;
  Waypoints wps;
  StringOutputStream sos;
  BufferedOutputStream bos(sos);
  for (unsigned i = 0; i < n; ++i) {
    Waypoint w = make_wp(in);
    WriteCup(bos, w);
    wps.Append(std::move(w));
  }
  WriteCup(bos, wps, (WaypointOrigin)origin);
  bos.Flush();
  return "c" + tohex(sos.GetValue());
}

static std::string cp(std::istringstream &in) {
  std::string lx; unsigned n; in >> n >> lx;
  std::string line = unhex(lx);
  std::vector<std::string_view> cols(n);
  CupSplitColumns(line, cols);
  std::ostringstream o;
  o << "p";
  for (auto &c : cols) o << " " << tohex(std::string(c));
  std::string_view sv = line;
  o << " |";
  for (int i = 0; i < 20; ++i) {
    auto c = CupNextColumn(sv);
    o << " " << tohex(std::string(c));
    if (sv.empty()) break;
  }
  return o.str();
}

static std::string lu(std::istringstream &in) {
  unsigned n; in >> n;
  for (unsigned i = 0; i < n; ++i) { unsigned id; in >> id; LastUsedWaypoints::Add(id); }
  std::ostringstream o; o << "l";
  for (unsigned id : LastUsedWaypoints::GetList()) o << " " << id;
  return o.str();
}

static void read_seeyou(Waypoints &wps, const std::string &data, unsigned origin) {
  std::string path = write_tmp("sy.cup", data);
  WaypointFactory factory((WaypointOrigin)origin);
  NullProgress progress;
  try { ReadWaypointFile(Path(path.c_str()), WaypointFileType::SEEYOU, wps, factory, progress); } catch (...) {}
  unlink(path.c_str());
}

// k2e2: Daten mit Kopf "WP\n" werden als WinPilot-Datei gelesen (dort lassen sich Start-/Zielpunkt-Flags setzen)
static void read_fl(Waypoints &wps, const std::string &data) {
  if (data.compare(0, 3, "WP\n") != 0) { read_seeyou(wps, data, 1); return; }
  std::string path = write_tmp("sy.dat", data.substr(3));
  WaypointFactory factory((WaypointOrigin)1);
  NullProgress progress;
  try { ReadWaypointFile(Path(path.c_str()), WaypointFileType::WINPILOT, wps, factory, progress); } catch (...) {}
  unlink(path.c_str());
}

static std::string dt(std::istringstream &in) {
  std::string sx, dx; in >> sx >> dx;
  Waypoints wps;
  read_seeyou(wps, unhex(sx), 1);
  std::string d = unhex(dx);
  MemoryReader mr(std::as_bytes(std::span<const char>(d.data(), d.size())));
  BufferedReader br(mr);
  std::string res = "OK";
  try { WaypointDetails::ReadFile(br, wps); } catch (...) { res = "EXC"; }
  return "d" + res + dump_all(wps);
}

static std::string fl(std::istringstream &in) {
  std::string sx, nx, dist, dir, lon, lat;
  unsigned ftype, sortmode, uniq, tindex;
  in >> sx >> nx >> dist >> dir >> ftype >> lon >> lat >> sortmode >> uniq >> tindex;
  Waypoints wps;
  read_fl(wps, unhex(sx));
  wps.Optimise();
  WaypointFilter filter;
  filter.Clear();
  filter.name = unhex(nx).c_str();
  filter.distance = h2d(dist);
  filter.direction = Angle::Native(h2d(dir));
  filter.type_index = (TypeFilter)ftype;
  GeoPoint loc = geo_native(h2d(lon), h2d(lat));
  WaypointList list;
  WaypointListBuilder builder(filter, loc, list, nullptr, tindex);
  builder.Visit(wps);
  std::ostringstream o;
  o << "f" << list.size();
  if (sortmode == 1) list.SortByDistance(loc);
  else if (sortmode == 2) list.SortByName();
  if (uniq) list.MakeUnique();
  o << ":" << list.size();
  for (auto &i : list) {
    o << " " << i.waypoint->id;
    if (sortmode == 1) o << "/" << d2h(i.GetVector(loc).distance);
  }
  return o.str();
}

// sc cs mode Hx1 Hx2: zwei Convert-Aufrufe mit demselben StringConverter
static std::string sc(std::istringstream &in) {
  int cs, mode; std::string a, b; in >> cs >> mode >> a >> b;
  StringConverter conv((Charset)cs);
  std::ostringstream o;
  o << "s";
  for (const std::string &hx : {a, b}) {
    std::string d = unhex(hx);
    try {
      if (mode == 0) {
        std::vector<char> buf(d.begin(), d.end()); buf.push_back(0);
        char *r = conv.Convert(buf.data());
        o << " " << tohex(std::string(r));
      } else {
        std::string_view r = conv.Convert(std::string_view(d));
        o << " " << tohex(std::string(r));
      }
    } catch (const std::exception &) { o << " EXC"; }
  }
  return o.str();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string op; in >> op;
    std::string out;
    if (op == "rd") out = rd(in);
    else if (op == "ft") out = ft(in);
    else if (op == "cw") out = cw(in);
    else if (op == "cp") out = cp(in);
    else if (op == "lu") out = lu(in);
    else if (op == "dt") out = dt(in);
    else if (op == "fl") out = fl(in);
    else if (op == "sc") out = sc(in);
    else out = "?";
    std::cout << out << "\n";
  }
  return 0;
}
