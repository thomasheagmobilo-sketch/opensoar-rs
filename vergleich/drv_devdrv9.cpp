// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (CAI302): ruft das ORIGINAL-C++ gegen einen Skript-Port. Ein Gerät je Zeile, mehrere Operationen (Modus-Cache!).
// Zeile: <ws[:adv[:fail]]> <cancel> <baud> <cfg> <rx> <ops>
//  cfg = <speed 0|1>:<bulk>:<mode 0-4>:<nodrain 0|1>   (UsesSpeed, bulk_baud_rate, Anfangsmodus, Drain() liefert false)
//  ops = Operationen durch ';', Argumente durch ',' (Hex "-" = leer):
//   reg | clk,<s> | parse,<hex> | link | nmea | mc,<d> | bugs,<d> | ballast,<d>
//   decl,<pilot>,<type>,<reg>,<lat:lon:elev|-:name>... | ginfo | reboot | poweroff | startlog | stoplog | vol,<n> | clrpts | clrpilot | clrlog
//   plist | apilot | wapilot,<hex50> | wpilot,<i>,<hex50> | addpilot,<hex50> | npc | navp,<i> | wnav,<id>,<lat:lon:elev|-:typ:flags:name:remark> | closenav
//   flist | dflight,<idx>,<ok|bad|pre|dir> | bulkon | bulkoff | unit,<hex50>,<which>,<val> | rsleep
//  rx: Skript der Empfangsdaten (Segmente durch '/'): b<hex> Bytes | T Zeitüberschreitung | A<ms> Uhr vorstellen
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <span>
#include <functional>
#include <stdexcept>
#include "Device/Driver.hpp"
#include "Device/Config.hpp"
#include "Device/Driver/CAI302.hpp"
#include "Device/Driver/CAI302/Internal.hpp"
#include "Device/RecordedFlight.hpp"
#include <dirent.h>
#include <unistd.h>
#include <sys/stat.h>
#include <system_error>
#include "system/Sleep.h"
#include "system/Path.hpp"
#include "Device/Declaration.hpp"
#include "Waypoint/Waypoint.hpp"
#include "Logger/Settings.hpp"
#include "Plane/Plane.hpp"
#include "Device/Port/NullPort.hpp"
#include "Device/Error.hpp"
#include "Operation/Operation.hpp"
#include "Operation/NoCancelOperationEnvironment.hpp"
#include "Operation/Cancelled.hpp"
#include "NMEA/Info.hpp"
#include "RadioFrequency.hpp"
#include "TransponderCode.hpp"
#include "time/TimeoutClock.hpp"

struct HarnessStop {};
static std::string hexs(const std::string &s) { std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r.empty() ? "-" : r; }
static std::string hexm(const void *p, size_t n) { return hexs(std::string((const char *)p, n)); }
static std::string unhex(const std::string &t) { std::string r; if (t == "-") return r; for (size_t i = 0; i + 1 < t.size(); i += 2) r += (char)std::strtoul(t.substr(i, 2).c_str(), nullptr, 16); return r; }
static std::vector<std::string> split(const std::string &s, char c) { std::vector<std::string> v; std::string cur; for (char ch : s) { if (ch == c) { v.push_back(cur); cur.clear(); } else cur += ch; } v.push_back(cur); return v; }
static std::string dbits(double d) { uint64_t u; std::memcpy(&u, &d, 8); char b[20]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }

struct Seg { char kind; std::string bytes; unsigned adv = 0; };
static std::vector<Seg> parse_script(const std::string &rx) {
  std::vector<Seg> out; if (rx == "-") return out;
  for (auto &p : split(rx, '/')) {
    Seg s; s.kind = p.empty() ? 'b' : p[0];
    if (s.kind == 'b') s.bytes = unhex(p.substr(1)); else if (s.kind == 'A') s.adv = std::strtoul(p.c_str() + 1, nullptr, 10);
    out.push_back(s);
  }
  return out;
}

struct SPort : NullPort {
  std::vector<Seg> segs; size_t si = 0; std::string buf; size_t bp = 0;
  unsigned ws = 0, wadv = 0, waits = 0, wfail = 0, wcnt = 0, baud = 0; int stops = 0, flushes = 0, drains = 0; bool nodrain = false; std::string tx, bd;
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> src) override {
    if (++waits > 3000) throw HarnessStop{};
    if (wfail && ++wcnt == wfail) throw std::runtime_error("w8d write failed");
    size_t n = src.size(); if (ws && n > ws) n = ws;
    w8c_vnow_ns() += (long long)wadv * 1000000LL;
    tx.append((const char *)src.data(), n);
    return n;
  }
  void Flush() override { flushes++; }
  bool Drain() override { drains++; return !nodrain; }
  unsigned GetBaudrate() const noexcept override { return baud; }
  void SetBaudrate(unsigned b) override { bd += "B" + std::to_string(b) + ";"; baud = b; }
  bool StopRxThread() override { stops++; return true; }
  std::size_t Read(std::span<std::byte> dest) override {
    if (bp == buf.size() && si < segs.size() && segs[si].kind == 'R') { si++; throw std::runtime_error("w8d read failed"); }
    size_t n = std::min(dest.size(), buf.size() - bp);
    std::memcpy(dest.data(), buf.data() + bp, n); bp += n; return n;
  }
  void WaitRead(std::chrono::steady_clock::duration) override {
    if (++waits > 3000) throw HarnessStop{};
    while (bp == buf.size()) {
      if (si == segs.size()) throw DeviceTimeout{"Port read timeout"};
      const Seg &s = segs[si++];
      if (s.kind == 'T') throw DeviceTimeout{"Port read timeout"};
      if (s.kind == 'A') { w8c_vnow_ns() += (long long)s.adv * 1000000LL; continue; }
      buf = s.bytes; bp = 0;
    }
  }
};

struct SEnv : OperationEnvironment {
  mutable int calls = 0; int cancel_after = 0; unsigned long sleep_ns = 0; std::string log;
  bool IsCancelled() const noexcept override { calls++; return cancel_after && calls >= cancel_after; }
  void SetCancelHandler(std::function<void()>) noexcept override {}
  void Sleep(std::chrono::steady_clock::duration d) noexcept override { sleep_ns += std::chrono::duration_cast<std::chrono::nanoseconds>(d).count(); }
  void SetErrorMessage(const char *t) noexcept override { log += "ER" + hexs(t) + ";"; }
  void SetText(const char *) noexcept override {}
  void SetProgressRange(unsigned n) noexcept override { log += "PR" + std::to_string(n) + ";"; }
  void SetProgressPosition(unsigned n) noexcept override { log += "PP" + std::to_string(n) + ";"; }
};

static std::string dir() { const char *t = getenv("TMPDIR"); std::string d = t && *t ? t : "/tmp";
#ifdef ANDROID
  if (!(t && *t)) d = "/data/local/tmp";
#endif
  while (d.size() > 1 && d.back() == '/') d.pop_back(); return d; }
static unsigned stray(const std::string &d) { unsigned n = 0; if (DIR *D = opendir(d.c_str())) { while (dirent *e = readdir(D)) if (!std::strncmp(e->d_name, "w8c_dl", 6)) n++; closedir(D); } return n; }
static std::string rdfile(const std::string &p, bool &ok) { FILE *f = fopen(p.c_str(), "rb"); ok = f; std::string r; if (f) { char b[4096]; size_t n; while ((n = fread(b, 1, sizeof b, f)) > 0) r.append(b, n); fclose(f); } return r; }

static std::string dumpinfo(const NMEAInfo &i) {
  const auto &s = i.settings; std::string r;
  auto V = [&](const Validity &v) { r += std::to_string((unsigned)v.ToInteger()) + ","; };
  r += dbits(i.external_wind.bearing.Native()) + "," + dbits(i.external_wind.norm) + ","; V(i.external_wind_available);
  r += dbits(i.pressure_altitude) + ","; V(i.pressure_altitude_available);
  r += dbits(i.baro_altitude) + ","; V(i.baro_altitude_available);
  r += dbits(i.true_airspeed) + "," + dbits(i.indicated_airspeed) + ","; V(i.airspeed_available);
  r += dbits(i.total_energy_vario) + ","; V(i.total_energy_vario_available);
  r += std::to_string(i.engine_noise_level) + ","; V(i.engine_noise_level_available);
  r += dbits(s.qnh.GetPascal()) + ","; V(s.qnh_available);
  r += dbits(s.mac_cready) + ","; V(s.mac_cready_available);
  r += dbits(s.ballast_fraction) + ","; V(s.ballast_fraction_available);
  r += dbits(s.bugs) + ","; V(s.bugs_available);
  V(i.alive);
  return r;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 6) { std::puts("BAD"); continue; }
    SPort port; SEnv env;
    { char *e; port.ws = std::strtoul(t[0].c_str(), &e, 10); if (*e == ':') { port.wadv = std::strtoul(e + 1, &e, 10); if (*e == ':') port.wfail = std::strtoul(e + 1, nullptr, 10); } }
    w8c_vnow_ns() = 1000000000000000LL; w8c_sleep_total_ref() = 0;
    env.cancel_after = std::atoi(t[1].c_str());
    port.baud = std::strtoul(t[2].c_str(), nullptr, 10);
    port.segs = parse_script(t[4]);
    DeviceConfig cfg; cfg.Clear();
    unsigned mode0 = 0;
    { auto c = split(t[3], ':'); c.resize(4, "0"); cfg.port_type = std::atoi(c[0].c_str()) ? DeviceConfig::PortType::SERIAL : DeviceConfig::PortType::DISABLED; cfg.bulk_baud_rate = std::strtoul(c[1].c_str(), nullptr, 10); mode0 = std::strtoul(c[2].c_str(), nullptr, 10); port.nodrain = std::atoi(c[3].c_str()) != 0; cfg.baud_rate = port.baud; }
    CAI302Device dev(cfg, port); dev.mode = (CAI302Device::Mode)mode0;
    static NMEAInfo info; std::memset((void *)&info, 0, sizeof info);
    const std::string d = dir(); const std::string fpath = d + "/w8c_dl.igc";
    std::string res;
    for (const std::string &opl : split(t[5], ';')) {
      std::vector<std::string> a = split(opl, ','); const std::string op = a[0];
      auto arg = [&](size_t k) -> std::string { return k + 1 < a.size() ? a[k + 1] : std::string("-"); };
      std::string r, exc;
      try {
        if (op == "reg") { const DeviceRegister *g = &cai302_driver; char b[128]; std::snprintf(b, sizeof b, "%s|%s|%x|%d", g->name, g->display_name, (unsigned)g->flags, g->CreateOnPort != nullptr); r = b;
        } else if (op == "clk") { info.clock = TimeStamp{FloatDuration{std::atof(arg(0).c_str())}}; r = "ok";
        } else if (op == "parse") { std::string l = unhex(arg(0)); bool ok = dev.ParseNMEA(l.c_str(), info); r = std::string(ok ? "1" : "0") + ":" + dumpinfo(info);
        } else if (op == "link") { dev.LinkTimeout(); r = "ok";
        } else if (op == "nmea") { r = dev.EnableNMEA(env) ? "1" : "0";
        } else if (op == "mc") { r = dev.PutMacCready(std::strtod(arg(0).c_str(), nullptr), env) ? "1" : "0";
        } else if (op == "bugs") { r = dev.PutBugs(std::strtod(arg(0).c_str(), nullptr), env) ? "1" : "0";
        } else if (op == "ballast") { r = dev.PutBallast(std::strtod(arg(0).c_str(), nullptr), 1.0, env) ? "1" : "0";
        } else if (op == "decl") {
          LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
          decl.pilot_name = unhex(arg(0)).c_str(); decl.aircraft_type = unhex(arg(1)).c_str(); decl.aircraft_registration = unhex(arg(2)).c_str();
          for (size_t k = 3; k + 1 < a.size(); k++) {
            std::vector<std::string> f = split(a[k + 1], ':'); f.resize(4, "-");
            Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[0].c_str(), nullptr))));
            if (f[2] != "-") { wp.elevation = std::strtod(f[2].c_str(), nullptr); wp.has_elevation = true; }
            wp.name = unhex(f[3]).c_str(); decl.Append(wp);
          }
          r = dev.Declare(decl, nullptr, env) ? "1" : "0";
        } else if (op == "ginfo") { CAI302::GeneralInfo g; std::memset((void *)&g, 0xEE, sizeof g); bool ok = dev.ReadGeneralInfo(g, env); r = std::string(ok ? "1:" : "0:") + (ok ? hexm(&g, sizeof g) : "-");
        } else if (op == "reboot") { dev.Reboot(env); r = "ok";
        } else if (op == "poweroff") { dev.PowerOff(env); r = "ok";
        } else if (op == "startlog") { dev.StartLogging(env); r = "ok";
        } else if (op == "stoplog") { dev.StopLogging(env); r = "ok";
        } else if (op == "vol") { dev.SetVolume((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), env); r = "ok";
        } else if (op == "clrpts") { dev.ClearPoints(env); r = "ok";
        } else if (op == "clrpilot") { dev.ClearPilot(env); r = "ok";
        } else if (op == "clrlog") { dev.ClearLog(env); r = "ok";
        } else if (op == "plist") {
          std::vector<CAI302::Pilot> l; unsigned ai = 0xEEEE; bool ok = dev.ReadPilotList(l, ai, env);
          r = std::string(ok ? "1" : "0") + " " + std::to_string(l.size()) + " " + std::to_string(ai); for (auto &p : l) r += " " + hexm(&p, sizeof p);
        } else if (op == "apilot") { CAI302::Pilot p; std::memset((void *)&p, 0xEE, sizeof p); bool ok = dev.ReadActivePilot(p, env); r = std::string(ok ? "1:" : "0:") + (ok ? hexm(&p, sizeof p) : "-");
        } else if (op == "wapilot" || op == "wpilot" || op == "addpilot") {
          std::string h = unhex(arg(op == "wpilot" ? 1 : 0)); alignas(8) unsigned char buf[128]; std::memset(buf, 0, sizeof buf); std::memcpy(buf, h.data(), std::min<size_t>(h.size(), 50));
          const CAI302::Pilot &p = *(const CAI302::Pilot *)buf;
          bool ok = op == "wapilot" ? dev.WriteActivePilot(p, env) : op == "wpilot" ? dev.WritePilot((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), p, env) : dev.AddPilot(p, env);
          r = ok ? "1" : "0";
        } else if (op == "unit") {
          std::string h = unhex(arg(0)); alignas(8) unsigned char buf[128]; std::memset(buf, 0, sizeof buf); std::memcpy(buf, h.data(), std::min<size_t>(h.size(), 50));
          CAI302::Pilot &p = *(CAI302::Pilot *)buf; unsigned which = std::strtoul(arg(1).c_str(), nullptr, 10), v = std::strtoul(arg(2).c_str(), nullptr, 10);
          switch (which) { case 0: p.SetVarioUnit(v); break; case 1: p.SetAltitudeUnit(v); break; case 2: p.SetTemperatureUnit(v); break; case 3: p.SetPressureUnit(v); break; case 4: p.SetDistanceUnit(v); break; case 5: p.SetSpeedUnit(v); break; default: p.SetSinkTone(v); break; }
          char b[100]; std::snprintf(b, sizeof b, "%u,%u,%u,%u,%u,%u,%u:", p.GetVarioUnit(), p.GetAltitudeUnit(), p.GetTemperatureUnit(), p.GetPressureUnit(), p.GetDistanceUnit(), p.GetSpeedUnit(), p.GetSinkTone()); r = b + hexm(&p, sizeof p);
        } else if (op == "npc") { r = std::to_string(dev.ReadNavpointCount(env));
        } else if (op == "navp") { CAI302::Navpoint n; std::memset((void *)&n, 0xEE, sizeof n); bool ok = dev.ReadNavpoint((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), n, env); r = std::string(ok ? "1:" : "0:") + (ok ? hexm(&n, sizeof n) : "-");
        } else if (op == "wnav") {
          std::vector<std::string> f = split(arg(1), ':'); f.resize(7, "-");
          Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[0].c_str(), nullptr))));
          if (f[2] != "-") { wp.elevation = std::strtod(f[2].c_str(), nullptr); wp.has_elevation = true; }
          unsigned ty = std::strtoul(f[3].c_str(), nullptr, 10), fl = std::strtoul(f[4].c_str(), nullptr, 16);
          if (ty == 1) wp.type = Waypoint::Type::AIRFIELD; else if (ty == 2) wp.type = Waypoint::Type::OUTLANDING;
          wp.flags.turn_point = fl & 1; wp.flags.start_point = fl & 2; wp.flags.finish_point = fl & 4; wp.flags.home = fl & 8;
          wp.name = unhex(f[5]); wp.comment = unhex(f[6]);
          r = dev.WriteNavpoint((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), wp, env) ? "1" : "0";
        } else if (op == "closenav") { dev.CloseNavpoints(env); r = "ok";
        } else if (op == "bulkon") { r = dev.EnableBulkMode(env) ? "1" : "0";
        } else if (op == "bulkoff") { r = dev.DisableBulkMode(env) ? "1" : "0";
        } else if (op == "ufdata") { std::vector<std::byte> d(std::strtoul(arg(1).c_str(), nullptr, 10), (std::byte)0xEE); int n = CAI302::UploadFileData(port, arg(0) == "1", std::span<std::byte>(d), env); r = std::to_string(n) + ":" + hexm(d.data(), d.size());
        } else if (op == "logq") { CAI302::LogModeQuick(port, env); r = "ok";
        } else if (op == "ufbin") { CAI302::FileBinary d; std::memset((void *)&d, 0xEE, sizeof d); bool ok = CAI302::UploadFileBinary(port, (unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), d, env); r = std::string(ok ? "1:" : "0:") + (ok ? hexm(&d, sizeof d) : "-");
        } else if (op == "nce") { NoCancelOperationEnvironment n(env); n.SetProgressRange(7); n.SetProgressPosition(3); n.SetErrorMessage("ab"); bool c = n.IsCancelled(); n.Sleep(std::chrono::milliseconds(4)); r = std::string("nc=") + (c ? "1" : "0");
        } else if (op == "rsleep") { ::Sleep(0); r = "ok";
        } else if (op == "flist") {
          RecordedFlightList fl; bool ok = dev.ReadFlightList(fl, env); r = std::to_string((int)ok) + " " + std::to_string(fl.size()); char b[128];
          for (unsigned i = 0; i < fl.size(); i++) { const auto &fi = fl[i]; std::snprintf(b, sizeof b, " [%u %u %u %u %u %u %u %u %u %u]", (unsigned)fi.internal.cai302, (unsigned)fi.date.year, (unsigned)fi.date.month, (unsigned)fi.date.day, (unsigned)fi.start_time.hour, (unsigned)fi.start_time.minute, (unsigned)fi.start_time.second, (unsigned)fi.end_time.hour, (unsigned)fi.end_time.minute, (unsigned)fi.end_time.second); r += b; }
        } else if (op == "dflight") {
          RecordedFlightInfo fi; std::memset((void *)&fi, 0, sizeof fi); fi.internal.cai302 = (uint8_t)std::strtoul(arg(0).c_str(), nullptr, 10); std::string pk = arg(1);
          std::string use = pk == "bad" ? d + "/w8c_nodir/w8c_dl.igc" : fpath; unlink(fpath.c_str()); if (pk == "dir") mkdir(fpath.c_str(), 0755);
          if (pk == "pre") { FILE *f = fopen(fpath.c_str(), "wb"); fputs("OLD", f); fclose(f); }
          std::string fc;
          try { r = dev.DownloadFlight(fi, Path(use.c_str()), env) ? "1" : "0"; } catch (...) { if (pk == "dir") rmdir(fpath.c_str()); bool ok; fc = rdfile(fpath, ok); fc = ok ? hexs(fc) : "absent"; unlink(fpath.c_str()); fc += "/" + std::to_string(stray(d)); r = "F:" + fc; throw; }
          if (pk == "dir") rmdir(fpath.c_str());
          bool ok; fc = rdfile(fpath, ok); fc = ok ? hexs(fc) : "absent"; fc += "/" + std::to_string(stray(d)); unlink(fpath.c_str()); r += " F:" + fc;
        } else r = "?";
      } catch (const HarnessStop &) { exc = "STOP";
      } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what());
      } catch (const OperationCancelled &) { exc = "CANCEL";
      } catch (const std::system_error &) { exc = "SYS";
      } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what());
      } catch (...) { exc = "OTHER"; }
      res += (res.empty() ? "" : " ; ") + op + "=" + (exc.empty() ? r : (r.empty() ? "" : r + " ") + "EX:" + exc);
    }
    char tail[256]; std::snprintf(tail, sizeof tail, "MODE:%u SLP:%lu SLN:%lu RXL:%zu/%zu CAN:%d PS:%d,%d,%d,%u W:%u", (unsigned)dev.mode, w8c_sleep_total_ref(), env.sleep_ns, port.buf.size() - port.bp, port.segs.size() - port.si, env.calls, port.stops, port.flushes, port.drains, port.baud, port.waits);
    std::printf("%s | TX:%s EV:%s BD:%s %s\n", res.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), port.bd.empty() ? "-" : port.bd.c_str(), tail);
  }
  return 0;
}
