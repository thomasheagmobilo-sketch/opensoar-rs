// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsame Hilfen der k2e-Treiber (io, glue): Hex, Datenangaben, Fallordner, Ausnahmetext, Wegpunktdump.
#pragma once
#include "Waypoint/WaypointReader.hpp"
#include "Waypoint/WaypointFileType.hpp"
#include "Waypoint/Factory.hpp"
#include "Terrain/RasterTerrain.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/Waypoint/Origin.hpp"
#include "RadioFrequency.hpp"
#include "Operation/ProgressListener.hpp"
#include "io/ZipArchive.hpp"
#include "io/ZipReader.hpp"
#include "io/FileReader.hxx"
#include "io/ProgressReader.hpp"
#include "io/FileOutputStream.hxx"
#include "io/BufferedOutputStream.hxx"
#include "system/Path.hpp"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <dirent.h>
#include <filesystem>
#include <memory>
#include <algorithm>
#include <iostream>
#include <sstream>
#include <string>
#include <sys/stat.h>
#include <system_error>
#include <unistd.h>
#include <vector>
#include <stdexcept>

extern std::string k2e_log;

inline std::string D;  // Ordner des laufenden Falls

inline double h2d(const std::string &s) { uint64_t u = std::stoull(s, nullptr, 16); double d; std::memcpy(&d, &u, 8); return d; }
inline std::string d2h(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }
inline std::string tohex(const std::string &s) {
  std::string r = "x"; char b[4];
  for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; }
  return r;
}
inline std::string unhex(const std::string &s) {
  std::string r;
  for (size_t i = 1; i + 2 <= s.size(); i += 2) r.push_back((char)std::stoi(s.substr(i, 2), nullptr, 16));
  return r;
}
inline std::string scrub(std::string s) {
  size_t p;
  while (!D.empty() && (p = s.find(D)) != std::string::npos) s.replace(p, D.size(), "@D@");
  return s;
}
// Datenangabe -> Bytes
inline std::string spec(const std::string &t) {
  if (!t.empty() && t[0] == 'g') {
    size_t c = t.find(':'); size_t len = std::stoul(t.substr(1, c - 1)); unsigned long seed = std::stoul(t.substr(c + 1));
    std::string r(len, '\0');
    for (size_t i = 0; i < len; ++i) r[i] = (char)((i * 131 + seed * 17 + (i >> 8)) & 255);
    return r;
  }
  return unhex(t);
}
inline std::vector<size_t> chunks(const std::string &t) {
  std::vector<size_t> v;
  if (t == "-" || t.empty()) { v.push_back(4096); return v; }
  std::stringstream ss(t.substr(1)); std::string x;
  while (std::getline(ss, x, ',')) v.push_back(std::stoul(x));
  if (v.empty()) v.push_back(4096);
  return v;
}
inline std::string exc() {
  try { throw; }
  catch (const std::system_error &e) { return "SYS:" + std::to_string(e.code().value()) + ":" + tohex(scrub(e.what())); }
  catch (const std::exception &e) { return "RT:" + tohex(scrub(e.what())); }
  catch (...) { return "UNK"; }
}
inline uint64_t fnv(uint64_t h, const unsigned char *p, size_t n) { for (size_t i = 0; i < n; ++i) { h ^= p[i]; h *= 1099511628211ULL; } return h; }
inline std::string hex64(uint64_t h) { char b[20]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)h); return b; }

inline void wfile(const std::string &p, const std::string &d) {
  FILE *f = fopen(p.c_str(), "wb");
  if (f) { if (!d.empty()) fwrite(d.data(), 1, d.size(), f); fclose(f); }
}

template <class R>
inline void read_loop(R &r, const std::vector<size_t> &ch, std::ostringstream &o) {
  size_t total = 0; uint64_t h = 1469598103934665603ULL; size_t ci = 0;
  for (int it = 0; it < 400; ++it) {
    size_t want = ch[std::min(ci, ch.size() - 1)]; ++ci;
    std::vector<std::byte> buf(want ? want : 1);
    size_t n;
    try { n = r.Read(std::span<std::byte>(buf.data(), want)); }
    catch (...) { o << " X:" << exc(); return; }
    if (it < 40) o << " r" << want << ">" << n;
    h = fnv(h, (const unsigned char *)buf.data(), n); total += n;
    if (n == 0) break;
  }
  o << " len=" << total << " h=" << hex64(h);
}

class RecProgress final : public ProgressListener {
public:
  std::string seq;
  void SetProgressRange(unsigned r) noexcept override { seq += " R" + std::to_string(r); }
  void SetProgressPosition(unsigned p) noexcept override { seq += " P" + std::to_string(p); }
};

inline std::string dumpwp(const Waypoint &w) {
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
inline std::string dump_all(const Waypoints &wps) {
  std::ostringstream o;
  o << " n" << wps.size();
  for (const auto &p : wps) o << " " << dumpwp(*p);
  return o.str();
}

inline std::string tmpbase() {
  const char *t = getenv("OSRS_TMP"); if (!t || !*t) t = getenv("TMPDIR");
  return t && *t ? t : "/tmp";
}
inline void mkcase() {
  std::string t = tmpbase() + "/k2e_XXXXXX";
  std::vector<char> b(t.begin(), t.end()); b.push_back(0);
  D = mkdtemp(b.data());
}
inline void rmcase() {
  std::error_code ec; chmod(D.c_str(), 0755);
  std::filesystem::remove_all(D, ec);
}


inline std::string listing() {
  std::vector<std::string> names;
  std::ostringstream o;
  DIR *d = opendir(D.c_str());
  if (!d) return "nodir";
  while (auto *e = readdir(d)) { std::string n = e->d_name; if (n != "." && n != "..") names.push_back(n); }
  closedir(d);
  std::sort(names.begin(), names.end());
  for (auto &n : names) {
    std::string p = D + "/" + n; struct stat st;
    o << " " << tohex(n) << ":";
    if (lstat(p.c_str(), &st) != 0) { o << "?"; continue; }
    if (S_ISDIR(st.st_mode)) { o << "d"; continue; }
    if (S_ISLNK(st.st_mode)) { o << "l"; continue; }
    o << "f" << std::oct << (st.st_mode & 0777) << std::dec << ":" << st.st_size << ":";
    FILE *f = fopen(p.c_str(), "rb"); uint64_t h = 1469598103934665603ULL;
    if (f) { unsigned char b[4096]; size_t k; while ((k = fread(b, 1, sizeof b, f)) > 0) h = fnv(h, b, k); fclose(f); }
    o << hex64(h);
  }
  return o.str();
}
