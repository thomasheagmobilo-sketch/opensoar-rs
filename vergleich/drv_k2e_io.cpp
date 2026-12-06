// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für das Crate wegpunkte (Welle k2e, Teil io): ruft das ORIGINAL-C++ (zzip, io/ZipArchive, io/ZipReader, io/FileReader,
// io/ProgressReader, io/FileOutputStream, io/BufferedOutputStream, Waypoint/WaypointReader mit Datei/Zip).
// Eine Eingabezeile = ein Fall = eine Ausgabezeile. Jeder Fall bekommt einen eigenen Ordner (mkdtemp); sein Pfad wird in
// jeder Ausgabe durch @D@ ersetzt. Datenangabe: "x"+Hex oder "g<Länge>:<Startwert>" (erzeugte Bytes).
#include "k2e_common.hpp"
#include <sys/resource.h>
#include <sys/stat.h>
#include <csignal>

// ---------------------------------------------------------------- zip
static std::string op_zip(std::istringstream &in) {
  std::string zh, var, nh, ck; in >> zh >> var >> nh >> ck;
  std::string zip = spec(zh), name = unhex(nh);
  std::string open_path;
  int v = std::stoi(var);
  if (v == 0) { wfile(D + "/a.zip", zip); open_path = D + "/a.zip"; }
  else if (v == 1) { wfile(D + "/a.zip", zip); open_path = D + "/a"; }
  else if (v == 2) { wfile(D + "/a.ZIP", zip); open_path = D + "/a"; }
  else if (v == 3) { open_path = D + "/a.zip"; }
  else if (v == 4) { mkdir((D + "/a.zip").c_str(), 0777); open_path = D + "/a.zip"; }
  else { wfile(D + "/a.zip", zip); open_path = D + "/a.zip"; chmod((D + "/a.zip").c_str(), 0); }
  std::ostringstream o;
  try {
    ZipArchive za{Path(open_path.c_str())};
    o << "A:OK";
    for (int i = 0; i < 300; ++i) {
      std::string n = za.NextName();
      if (n.empty()) break;
      o << " N:" << tohex(n);
    }
    o << " E:" << (za.Exists(name.c_str()) ? 1 : 0);
    try {
      ZipReader zr(za.get(), name.c_str());
      o << " R:OK sz=" << zr.GetSize() << " pos=" << zr.GetPosition();
      read_loop(zr, chunks(ck), o);
      o << " pos=" << zr.GetPosition();
    } catch (...) { o << " R:" << exc(); }
  } catch (...) { o << "A:" << exc(); }
  return o.str();
}

// ---------------------------------------------------------------- Dateileser
static std::string op_fr(std::istringstream &in) {
  std::string mode, dh, ck; in >> mode >> dh >> ck;
  std::string p = D + "/a.bin";
  int m = std::stoi(mode);
  if (m == 0) wfile(p, spec(dh));
  else if (m == 2) mkdir(p.c_str(), 0777);
  else if (m == 3) { wfile(p, spec(dh)); chmod(p.c_str(), 0); }
  std::ostringstream o;
  try {
    FileReader fr{Path(p.c_str())};
    o << "F:OK sz=" << fr.GetSize() << " pos=" << fr.GetPosition();
    read_loop(fr, chunks(ck), o);
    o << " pos=" << fr.GetPosition();
  } catch (...) { o << "F:" << exc(); }
  return o.str();
}

// ---------------------------------------------------------------- Fortschritt
static uint64_t total_of(const std::string &t, uint64_t size) {
  if (t == "s") return size;
  if (t == "h") return size / 2;
  if (t == "d") return size * 2;
  if (t == "a") return size + 1;
  if (t == "b") return size ? size - 1 : 0;
  return std::stoull(t.substr(1));  // t<N>
}
static std::string op_pr(std::istringstream &in) {
  std::string tot, dh, ck; in >> tot >> dh >> ck;
  std::string data = spec(dh);
  std::string p = D + "/a.bin"; wfile(p, data);
  RecProgress pr;
  std::ostringstream o;
  try {
    FileReader fr{Path(p.c_str())};
    ProgressReader rd(fr, total_of(tot, data.size()), pr);
    read_loop(rd, chunks(ck), o);
  } catch (...) { o << " X:" << exc(); }
  return "P:" + pr.seq + " |" + o.str();
}
static std::string op_prz(std::istringstream &in) {
  std::string tot, zh, nh, ck; in >> tot >> zh >> nh >> ck;
  std::string zip = spec(zh), name = unhex(nh);
  wfile(D + "/a.zip", zip);
  RecProgress pr;
  std::ostringstream o;
  try {
    ZipArchive za{Path((D + "/a.zip").c_str())};
    ZipReader zr(za.get(), name.c_str());
    ProgressReader rd(zr, total_of(tot, zr.GetSize()), pr);
    read_loop(rd, chunks(ck), o);
  } catch (...) { o << " X:" << exc(); }
  return "P:" + pr.seq + " |" + o.str();
}

// ---------------------------------------------------------------- Wegpunktleser mit Datei/Zip
static std::string op_rwf(std::istringstream &in) {
  std::string kind, type, origin, tmode, ext, dh, nh;
  in >> kind >> type >> origin >> tmode >> ext >> dh;
  if (kind == "z") in >> nh;
  std::string data = spec(dh);
  std::string e = unhex(ext);
  Waypoints wps; RasterTerrain terrain;
  int mode = std::stoi(tmode); w52_terrain_mode = mode > 0 ? mode - 1 : 0;
  WaypointFactory factory((WaypointOrigin)std::stoi(origin), mode > 0 ? &terrain : nullptr);
  RecProgress pr;
  std::string res = "OK";
  try {
    if (kind == "z") {
      wfile(D + "/a.zip", data);
      ZipArchive za{Path((D + "/a.zip").c_str())};
      ReadWaypointFile(za.get(), unhex(nh).c_str(), (WaypointFileType)std::stoi(type), wps, factory, pr);
    } else {
      std::string p = D + "/wp" + e;
      if (kind == "d") mkdir(p.c_str(), 0755); else { wfile(p, data); if (kind == "c") chmod(p.c_str(), 0); }   // d: Verzeichnis statt Datei (open geht, read schlaegt fehl)
      if (kind == "p") ReadWaypointFile(Path(p.c_str()), (WaypointFileType)std::stoi(type), wps, factory, pr);
      else ReadWaypointFile(Path(p.c_str()), wps, factory, pr);
    }
  } catch (...) { res = exc(); }
  return res + " P:" + pr.seq + " |" + dump_all(wps);
}

// ---------------------------------------------------------------- Ausgabe
static std::string op_fo(std::istringstream &in) {
  std::string state, mode, ops; in >> state >> mode >> ops;
  int s = std::stoi(state);
  std::string target = D + "/t.bin";
  if (s == 1) wfile(target, "OLD");
  else if (s == 2) mkdir(target.c_str(), 0777);
  else if (s == 3) mkdir((target + ".tmp").c_str(), 0777);
  else if (s == 4) target = D + "/nodir/t.bin";
  else if (s == 6) { wfile(target, "OLD"); wfile(target + ".tmp", "STALE"); }
  else if (s == 7) { wfile(target, "OLD"); chmod(target.c_str(), 0444); }
  else if (s == 8) { mkdir((target + ".tmp").c_str(), 0777); wfile(target, "OLD"); }
  else if (s == 9) { wfile(target + ".tmp", "STALE"); }
  if (s == 5) chmod(D.c_str(), 0555);
  struct rlimit old_fsize {}; // k2e2: Zustand 10 = Dateigroessengrenze 10 Byte (Schreibfehler EFBIG bzw. kurzer Schreibaufruf), SIGXFSZ ignoriert
  if (s == 10) { getrlimit(RLIMIT_FSIZE, &old_fsize); struct rlimit nw = old_fsize; nw.rlim_cur = 10; setrlimit(RLIMIT_FSIZE, &nw); }
  std::ostringstream o;
  FileOutputStream::Mode m = std::stoi(mode) == 0 ? FileOutputStream::Mode::CREATE : FileOutputStream::Mode::APPEND_OR_CREATE;
  {
    std::unique_ptr<FileOutputStream> fos;
    try { fos = std::make_unique<FileOutputStream>(Path(target.c_str()), m); o << "C:OK"; }
    catch (...) { o << "C:" << exc(); }
    if (fos) {
      BufferedOutputStream bos(*fos);
      std::stringstream ss(ops); std::string it;
      while (std::getline(ss, it, ',')) {
        if (it.empty()) continue;
        try {
          if (it[0] == 'w') { std::string d = spec(it.substr(2)); bos.Write(std::span<const std::byte>((const std::byte *)d.data(), d.size())); o << " w"; }
          else if (it[0] == 'W') { std::string d = spec(it.substr(2)); fos->Write(std::span<const std::byte>((const std::byte *)d.data(), d.size())); o << " W"; }
          else if (it[0] == 'f') { bos.Flush(); o << " f"; }
          else if (it[0] == 'c') { fos->Commit(); o << " c"; }
        } catch (...) { o << " " << it[0] << ":" << exc(); }
      }
    }
  }
  if (s == 5) chmod(D.c_str(), 0755);
  if (s == 10) setrlimit(RLIMIT_FSIZE, &old_fsize);
  return o.str() + " |" + listing();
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
    if (op == "zip") r = op_zip(in);
    else if (op == "fr") r = op_fr(in);
    else if (op == "pr") r = op_pr(in);
    else if (op == "prz") r = op_prz(in);
    else if (op == "rwf") r = op_rwf(in);
    else if (op == "fo") r = op_fo(in);
    else r = "?";
    std::cout << r << "\n";
    rmcase();
  }
  return 0;
}
