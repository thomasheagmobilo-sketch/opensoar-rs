// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für das Crate wegpunkte (Welle k2e, Teil glue): ORIGINAL Waypoint/WaypointGlue.cpp (LoadWaypoints), SaveGlue.cpp,
// HomeGlue.cpp (SetHome, SaveHome), io/MapFile.cpp, io/ConfiguredFile.cpp. Profil = echtes Profile::map, Pfad per
// SetSingleDataPath(Fallordner). Alle Meldungen (LogString/LogFormat/LogError) werden aufgezeichnet (ref/k2e_stubs.cpp).
#include "k2e_common.hpp"
#include <sys/resource.h>
#include <signal.h>
#include "Waypoint/WaypointGlue.hpp"
#include "Waypoint/LastUsed.hpp"
#include "Computer/Settings.hpp"
#include "TeamCode/Settings.hpp"
#include "Blackboard/DeviceBlackboard.hpp"
#include "Profile/Profile.hpp"
#include "Profile/Current.hpp"
#include "Profile/Map.hpp"
#include "LocalPath.hpp"
#include "io/MapFile.hpp"
#include "io/ConfiguredFile.hpp"
#include "io/FileReader.hxx"
#include "io/ZipArchive.hpp"
#include "io/ZipReader.hpp"

static GeoPoint geo_native(double lon, double lat) { return GeoPoint(Angle::Native(lon), Angle::Native(lat)); }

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

static std::string logtxt() { return " L:" + tohex(scrub(k2e_log)); }

static std::string dump_profile(const ProfileMap &m) {
  std::vector<std::pair<std::string, std::string>> v;
  for (auto &i : m) v.emplace_back(std::string(i.first), std::string(i.second));
  std::sort(v.begin(), v.end());
  std::ostringstream o;
  o << " pm" << v.size();
  for (auto &kv : v) o << " " << tohex(kv.first) << "=" << tohex(scrub(kv.second));
  return o.str();
}

static std::string replace_d(std::string s) {
  size_t p;
  while ((p = s.find("@D@")) != std::string::npos) s.replace(p, 3, D);
  return s;
}

// ---------------------------------------------------------------- load
// load <tm> <files> <profile>   files: "-" oder name:art:spec,...   art f=Datei d=Ordner u=unlesbar
//                               profile: "-" oder key:valhex,...  (Wert darf @D@ enthalten)
static std::string op_load(std::istringstream &in) {
  std::string tm, files, prof; in >> tm >> files >> prof;
  if (files != "-") {
    std::stringstream ss(files); std::string it;
    while (std::getline(ss, it, ',')) {
      size_t c1 = it.find(':'), c2 = it.find(':', c1 + 1);
      std::string name = unhex(it.substr(0, c1)); char art = it[c1 + 1];
      std::string p = D + "/" + name;
      if (art == 'd') mkdir(p.c_str(), 0777);
      else { wfile(p, spec(it.substr(c2 + 1))); if (art == 'u') chmod(p.c_str(), 0); }
    }
  }
  SetSingleDataPath(Path(D.c_str()));
  Profile::map.Clear();
  if (prof != "-") {
    std::stringstream ss(prof); std::string it;
    while (std::getline(ss, it, ',')) {
      size_t c = it.find(':');
      Profile::map.Set(unhex(it.substr(0, c)), replace_d(unhex(it.substr(c + 1))).c_str());
    }
  }
  int mode = std::stoi(tm);
  RasterTerrain terrain; w52_terrain_mode = mode > 0 ? mode - 1 : 0;
  Waypoints wps;
  RecProgress pr;
  k2e_log.clear();
  std::string res;
  try { bool f = WaypointGlue::LoadWaypoints(wps, mode > 0 ? &terrain : nullptr, pr); res = f ? "found" : "none"; }
  catch (...) { res = "EXC:" + exc(); }
  return res + " P:" + pr.seq + logtxt() + " |" + dump_all(wps);
}

// ---------------------------------------------------------------- home
// home <n> <wp15 x n> <home_wp> <hla> <hlon> <hlat> <hea> <hel> <team> <reset> <dev> <tm> <clon> <clat> <nlu> <ids...>
static std::string op_home(std::istringstream &in) {
  unsigned n; in >> n;
  Waypoints wps;
  for (unsigned i = 0; i < n; ++i) { Waypoint w = make_wp(in); wps.Append(std::move(w)); }
  wps.Optimise();
  PlacesOfInterestSettings poi; TeamCodeSettings team;
  int hw, hla, hea, tref, reset, dev, tm; std::string hlon, hlat, hel, clon, clat;
  in >> hw >> hla >> hlon >> hlat >> hea >> hel >> tref >> reset >> dev >> tm >> clon >> clat;
  poi.home_waypoint = hw; poi.home_location_available = hla != 0; poi.home_location = geo_native(h2d(hlon), h2d(hlat));
  poi.home_elevation_available = hea != 0; poi.home_elevation = h2d(hel);
  team.team_code_reference_waypoint = tref;
  unsigned nlu; in >> nlu;
  for (unsigned i = 0; i < nlu; ++i) { unsigned id; in >> id; LastUsedWaypoints::Add(id); }
  RasterTerrain terrain; w52_terrain_mode = tm > 0 ? tm - 1 : 0; k2e_terrain_center = geo_native(h2d(clon), h2d(clat));
  DeviceBlackboard db; k2e_start_calls = 0; k2e_start_loc = geo_native(0.0, 0.0); k2e_start_alt = 0;
  k2e_log.clear();
  WaypointGlue::SetHome(wps, tm > 0 ? &terrain : nullptr, poi, team, dev ? &db : nullptr, reset != 0);
  std::ostringstream o;
  o << "H: hw=" << poi.home_waypoint << " hla=" << poi.home_location_available << " hl=" << d2h(poi.home_location.longitude.Native()) << "," << d2h(poi.home_location.latitude.Native())
    << " hea=" << poi.home_elevation_available << " he=" << d2h(poi.home_elevation) << " team=" << team.team_code_reference_waypoint
    << " start=" << k2e_start_calls << "," << d2h(k2e_start_loc.longitude.Native()) << "," << d2h(k2e_start_loc.latitude.Native()) << "," << d2h(k2e_start_alt)
    << " lu:";
  for (unsigned id : LastUsedWaypoints::GetList()) o << " " << id;
  o << logtxt();
  ProfileMap pm;
  WaypointGlue::SaveHome(pm, poi, team);
  o << dump_profile(pm) << " |" << dump_all(wps);
  return o.str();
}

// ---------------------------------------------------------------- poi (k2e2: PlacesOfInterestSettings::ClearHome)
static std::string op_poi(std::istringstream &in) {
  int hw, hla, hea; std::string hlon, hlat, hel;
  in >> hw >> hla >> hlon >> hlat >> hea >> hel;
  PlacesOfInterestSettings poi;
  poi.home_waypoint = hw; poi.home_location_available = hla != 0; poi.home_location = geo_native(h2d(hlon), h2d(hlat));
  poi.home_elevation_available = hea != 0; poi.home_elevation = h2d(hel);
  poi.ClearHome();
  std::ostringstream o;
  o << "PO: hw=" << poi.home_waypoint << " hla=" << poi.home_location_available << " hl=" << d2h(poi.home_location.longitude.Native()) << "," << d2h(poi.home_location.latitude.Native())
    << " hea=" << poi.home_elevation_available << " he=" << d2h(poi.home_elevation);
  return o.str();
}

// ---------------------------------------------------------------- save
// save <state> <n> <wp15 x n> <ops>   ops: s=SaveWaypoints a<i>=SaveWaypoint(Wegpunkt i)
static std::string op_save(std::istringstream &in) {
  int state; unsigned n; in >> state >> n;
  Waypoints wps; std::vector<Waypoint> v;
  for (unsigned i = 0; i < n; ++i) { Waypoint w = make_wp(in); v.push_back(w); wps.Append(std::move(w)); }
  wps.Optimise();
  std::string ops; in >> ops;
  std::string target = D + "/user.cup";
  if (state == 1) wfile(target, "OLD");
  else if (state == 2) mkdir(target.c_str(), 0777);
  else if (state == 3) mkdir((target + ".tmp").c_str(), 0777);
  else if (state == 4) { wfile(target, "OLD"); chmod(target.c_str(), 0444); }
  else if (state == 6) { wfile(target, "OLD"); wfile(target + ".tmp", "STALE"); }
  if (state == 5) chmod(D.c_str(), 0555);
  struct rlimit old_fsize {};   // k2e2: Zustand 10 = Dateigroessengrenze 10 Byte (Schreibfehler EFBIG), SIGXFSZ ignoriert
  if (state == 10) { getrlimit(RLIMIT_FSIZE, &old_fsize); struct rlimit nw = old_fsize; nw.rlim_cur = 10; setrlimit(RLIMIT_FSIZE, &nw); }
  SetSingleDataPath(Path(D.c_str()));
  k2e_log.clear();
  std::ostringstream o;
  std::stringstream ss(ops); std::string it;
  while (std::getline(ss, it, ',')) {
    if (it.empty()) continue;
    try {
      if (it[0] == 's') { WaypointGlue::SaveWaypoints(wps); o << " s"; }
      else if (it[0] == 'a') { unsigned i = std::stoul(it.substr(1)); if (i < v.size()) { WaypointGlue::SaveWaypoint(v[i]); o << " a"; } }
    } catch (...) { o << " " << it[0] << ":" << exc(); }
  }
  if (state == 10) setrlimit(RLIMIT_FSIZE, &old_fsize);
  if (state == 5) chmod(D.c_str(), 0755);
  return o.str() + logtxt() + " |" + listing();
}

// ---------------------------------------------------------------- Dateizugriffe über das Profil
// cfg <files> <profile> <what>   what: c<key> = OpenConfiguredFile, m = OpenMapFile, i<name> = OpenInMapFile
static std::string op_cfg(std::istringstream &in) {
  std::string files, prof, what; in >> files >> prof >> what;
  if (files != "-") {
    std::stringstream ss(files); std::string it;
    while (std::getline(ss, it, ',')) {
      size_t c1 = it.find(':'), c2 = it.find(':', c1 + 1);
      std::string name = unhex(it.substr(0, c1)); char art = it[c1 + 1];
      std::string p = D + "/" + name;
      if (art == 'd') mkdir(p.c_str(), 0777);
      else { wfile(p, spec(it.substr(c2 + 1))); if (art == 'u') chmod(p.c_str(), 0); }
    }
  }
  SetSingleDataPath(Path(D.c_str()));
  Profile::map.Clear();
  if (prof != "-") {
    std::stringstream ss(prof); std::string it;
    while (std::getline(ss, it, ',')) {
      size_t c = it.find(':');
      Profile::map.Set(unhex(it.substr(0, c)), replace_d(unhex(it.substr(c + 1))).c_str());
    }
  }
  std::ostringstream o;
  try {
    if (what[0] == 'c') {
      auto r = OpenConfiguredFile(unhex(what.substr(1)));
      if (!r) o << "none";
      else { o << "file sz=" << r->GetSize(); read_loop(*r, std::vector<size_t>{4096}, o); }
    } else if (what[0] == 'm') {
      auto a = OpenMapFile();
      if (!a) o << "none";
      else { o << "archive"; for (int i = 0; i < 300; ++i) { std::string n = a->NextName(); if (n.empty()) break; o << " N:" << tohex(n); } }
    } else {
      auto r = OpenInMapFile(unhex(what.substr(1)).c_str());
      if (!r) o << "none";
      else { o << "zip sz=" << r->GetSize(); read_loop(*r, std::vector<size_t>{4096}, o); }
    }
  } catch (...) { o << "X:" << exc(); }
  return o.str();
}

int main() {
  std::ios::sync_with_stdio(false);
  signal(SIGXFSZ, SIG_IGN);
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string op; in >> op;
    mkcase();
    std::string r;
    if (op == "load") r = op_load(in);
    else if (op == "home") r = op_home(in);
    else if (op == "save") r = op_save(in);
    else if (op == "poi") r = op_poi(in);
    else if (op == "cfg") r = op_cfg(in);
    else if (op == "keys") { r = std::string(ProfileKeys::WaypointFile) + "|" + std::string(ProfileKeys::AdditionalWaypointFile) + "|" + std::string(ProfileKeys::WatchedWaypointFile) + "|" + std::string(ProfileKeys::MapFile) + "|" + std::string(ProfileKeys::HomeWaypoint) + "|" + std::string(ProfileKeys::HomeLocation) + "|" + std::string(ProfileKeys::TeamcodeRefWaypoint); }
    else r = "?";
    std::cout << r << "\n";
    rmcase();
  }
  return 0;
}
