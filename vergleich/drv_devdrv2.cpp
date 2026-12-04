// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8c (portbasierte Gerätetreiber, bisher FLARM): ruft das ORIGINAL-C++ gegen einen Skript-Port.
// Zeile: <op> <mode> <sq> <cs> <ws> <cancel> <rx> <pre> <args...>   (Hex-Felder, "-" = leer)
//  mode: Anfangsmodus 0..3 des Geräts, sq: Anfangs-Folgenummer (hex), cs: Lese-Stückgrößen (komma), ws: max. Bytes je Write,
//  cancel: IsCancelled wird ab dem k-ten Aufruf wahr (0 = nie), rx: Skript der Empfangsdaten (Segmente durch '/'):
//   b<hex> rohe Bytes | e<hex> Bytes mit Escape | T Zeitüberschreitung | Z Read liefert 0 | R<n> der Rest wird n-mal wiederholt
//   f<typ>,<seqoff>,<extra>,<crcxor>,<lenxor>,<ver>,<hseq>: Rahmen mit Nutzdaten LE16(letzte gesendete Folgenr.+seqoff)+extra
//   g...: wie f, aber Nutzdaten nur extra.   (Startbyte 0x73 + Escape-Kodierung; CRC bitweise unabhängig berechnet)
//  pre: Liste von NMEA-Zeilen (hex, komma), vor der Operation durch ParseNMEA eingelesen.
// Operationsgrenze: nach 3000 WaitRead-Aufrufen wirft der Port HarnessStop (der Original-Treiber kann sonst endlos laufen).
#include <sys/stat.h>
#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
#include <list>
#include <optional>
#include <span>
#include <string_view>
#include <functional>
#include <map>
#include <set>
#include <type_traits>
#include <utility>
#include <limits>
#include <iterator>
#include <tuple>
#include <atomic>
#include <system_error>
#include <stdexcept>
#include <dirent.h>
#include <unistd.h>
#include "Device/Driver/FLARM/Device.hpp"
#include "Device/Driver/FLARM/BinaryProtocol.hpp"
#include "Device/Driver/FLARM/CRC16.hpp"
#include "Device/Driver/FLARM/TextProtocol.hpp"
#include "Device/Port/NullPort.hpp"
#include "Device/Error.hpp"
#include "Device/Declaration.hpp"
#include "Device/RecordedFlight.hpp"
#include "Operation/Operation.hpp"
#include "Operation/Cancelled.hpp"
#include "NMEA/Info.hpp"
#include "system/Path.hpp"
#include "Logger/Settings.hpp"
#include "Plane/Plane.hpp"

// Zeiger auf nichtinitialisierten Speicher: alle new[]-Puffer sind in der Prüfung mit 0 belegt (Rust: vec![0; n]).
void *operator new[](std::size_t n) { void *p = std::calloc(n ? n : 1, 1); if (!p) throw std::bad_alloc(); return p; }
void operator delete[](void *p) noexcept { std::free(p); }
void operator delete[](void *p, std::size_t) noexcept { std::free(p); }

#include "system/Sleep.h"
#include "time/TimeoutClock.hpp"

struct HarnessStop {};

static std::string hexs(const std::string &s) { std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r.empty() ? "-" : r; }
static std::string unhex(const std::string &t) { std::string r; if (t == "-") return r; for (size_t i = 0; i + 1 < t.size(); i += 2) r += (char)std::strtoul(t.substr(i, 2).c_str(), nullptr, 16); return r; }
static unsigned long hnum(const std::string &t) { return t == "-" ? 0 : std::strtoul(t.c_str(), nullptr, 16); }
static std::vector<std::string> split(const std::string &s, char c) { std::vector<std::string> v; std::string cur; for (char ch : s) { if (ch == c) { v.push_back(cur); cur.clear(); } else cur += ch; } v.push_back(cur); return v; }

// unabhängiges bitweises CRC16-CCITT (Polynom 0x1021, Anfangswert 0)
static uint16_t crc_ref(const std::string &d) { uint16_t c = 0; for (unsigned char b : d) { c ^= (uint16_t)b << 8; for (int i = 0; i < 8; i++) c = (c & 0x8000) ? (c << 1) ^ 0x1021 : (c << 1); } return c; }
static std::string esc(const std::string &s) { std::string r; for (unsigned char c : s) { if (c == 0x73) { r += (char)0x78; r += (char)0x31; } else if (c == 0x78) { r += (char)0x78; r += (char)0x55; } else r += (char)c; } return r; }
static std::string le16(unsigned v) { std::string r; r += (char)(v & 255); r += (char)((v >> 8) & 255); return r; }

struct Seg { char kind; std::string bytes; unsigned type = 0xA0, seqoff = 0, crcxor = 0, lenxor = 0, ver = 0, hseq = 0; std::string extra; };

static std::vector<Seg> parse_script(const std::string &rx) {
  std::vector<Seg> out;
  if (rx == "-") return out;
  std::vector<std::string> parts = split(rx, '/');
  size_t rep_at = parts.size(); unsigned rep_n = 1;
  std::vector<Seg> all;
  for (size_t i = 0; i < parts.size(); i++) {
    const std::string &p = parts[i]; Seg s; s.kind = p.empty() ? 'b' : p[0];
    if (s.kind == 'R') { rep_at = out.size(); rep_n = std::strtoul(p.c_str() + 1, nullptr, 10); continue; }
    if (s.kind == 'A') s.seqoff = std::strtoul(p.c_str() + 1, nullptr, 10);
    else if (s.kind == 'b' || s.kind == 'e') s.bytes = unhex(p.substr(1));
    else if (s.kind == 'f' || s.kind == 'g') {
      std::vector<std::string> f = split(p.substr(1), ',');
      f.resize(7, "-");
      s.type = f[0] == "-" ? 0xA0 : hnum(f[0]); s.seqoff = hnum(f[1]); s.extra = unhex(f[2]); s.crcxor = hnum(f[3]); s.lenxor = hnum(f[4]); s.ver = hnum(f[5]); s.hseq = hnum(f[6]);
    }
    out.push_back(s);
  }
  if (rep_at < out.size()) { std::vector<Seg> tail(out.begin() + rep_at, out.end()); out.resize(rep_at); for (unsigned k = 0; k < rep_n; k++) out.insert(out.end(), tail.begin(), tail.end()); }
  return out;
}

struct SPort : NullPort {
  std::vector<Seg> segs; size_t si = 0; std::string buf; size_t bp = 0;
  std::vector<unsigned> cs; size_t ci = 0; unsigned ws = 0, wadv = 0, wfail = 0, rfail = 0, wcnt = 0, rcnt = 0; bool zero_mark = false;
  std::string tx; unsigned waits = 0, init_seq = 0; int stops = 0, starts = 0, flushes = 0, drains = 0; unsigned baud = 0;
  PortState GetState() const noexcept override { return PortState::READY; }
  unsigned lastseq() const {
    size_t p = tx.rfind((char)0x73); if (p == std::string::npos) return init_seq;
    std::vector<uint8_t> b;
    for (size_t i = p + 1; i < tx.size() && b.size() < 8; i++) {
      if ((unsigned char)tx[i] == 0x78 && i + 1 < tx.size()) { unsigned char n = tx[i + 1]; b.push_back(n == 0x31 ? 0x73 : n == 0x55 ? 0x78 : n); i++; }
      else b.push_back((unsigned char)tx[i]);
    }
    if (b.size() < 5) return init_seq;
    return b[3] | (b[4] << 8);
  }
  std::string build(const Seg &s) const {
    std::string payload = (s.kind == 'f' ? le16(lastseq() + s.seqoff) : std::string()) + s.extra;
    std::string h; h += le16((8 + payload.size()) ^ s.lenxor); h += (char)s.ver; h += le16(s.hseq); h += (char)s.type;
    unsigned crc = crc_ref(h + payload) ^ s.crcxor; h += le16(crc);
    return std::string(1, (char)0x73) + esc(h + payload);
  }
  std::size_t Write(std::span<const std::byte> src) override {
    if (++waits > 3000) throw HarnessStop{};
    if (wfail && ++wcnt == wfail) throw std::runtime_error("w8c write failed");
    size_t n = src.size(); if (ws && n > ws) n = ws;
    w8c_vnow_ns() += (long long)wadv * 1000000LL;
    tx.append((const char *)src.data(), n); return n;
  }
  bool Drain() override { drains++; return true; }
  void Flush() override { flushes++; }
  unsigned GetBaudrate() const noexcept override { return baud; }
  void SetBaudrate(unsigned b) override { baud = b; }
  bool StopRxThread() override { stops++; return true; }
  bool StartRxThread() override { starts++; return true; }
  std::size_t Read(std::span<std::byte> dest) override {
    if (rfail && ++rcnt == rfail) throw std::runtime_error("w8c read failed");
    if (zero_mark) { zero_mark = false; return 0; }
    size_t n = std::min(dest.size(), buf.size() - bp);
    if (!cs.empty()) { unsigned c = cs[ci++ % cs.size()]; if (c > 0 && n > c) n = c; }
    std::memcpy(dest.data(), buf.data() + bp, n); bp += n; return n;
  }
  void WaitRead(std::chrono::steady_clock::duration) override {
    if (++waits > 3000) throw HarnessStop{};
    while (bp == buf.size()) {
      if (si == segs.size()) throw DeviceTimeout{"Port read timeout"};
      const Seg &s = segs[si++];
      if (s.kind == 'T') throw DeviceTimeout{"Port read timeout"};
      if (s.kind == 'A') { w8c_vnow_ns() += (long long)s.seqoff * 1000000LL; continue; }
      if (s.kind == 'Z') { zero_mark = true; return; }
      buf.clear(); bp = 0;
      if (s.kind == 'b') buf = s.bytes; else if (s.kind == 'e') buf = esc(s.bytes); else buf = build(s);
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

static const char *WHICH[] = {"pilot", "copilot", "type", "reg", "compid", "compclass"};

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::vector<std::string> t; std::string w; while (is >> w) t.push_back(w);
    if (t.size() < 8) { std::puts("BAD"); continue; }
    const std::string op = t[0]; size_t ai = 8;
    SPort port; SEnv env; FlarmDevice dev(port);
    dev.mode = (FlarmDevice::Mode)hnum(t[1]); dev.sequence_number = (uint16_t)hnum(t[2]); port.init_seq = (uint16_t)hnum(t[2]);
    if (t[3] != "-") for (auto &c : split(t[3], ',')) port.cs.push_back(std::strtoul(c.c_str(), nullptr, 10));
    if (t[4] != "-") { char *e; port.ws = std::strtoul(t[4].c_str(), &e, 10); if (*e == ':') { port.wadv = std::strtoul(e + 1, &e, 10); if (*e == ':') { port.wfail = std::strtoul(e + 1, &e, 10); if (*e == ':') port.rfail = std::strtoul(e + 1, nullptr, 10); } } }
    w8c_vnow_ns() = 1000000000000000LL;
    env.cancel_after = std::atoi(t[5].c_str());
    port.segs = parse_script(t[6]);
    static NMEAInfo info; std::memset((void *)&info, 0, sizeof info);
    if (t[7] != "-") for (auto &pl : split(t[7], ',')) { std::string l = unhex(pl); dev.ParseNMEA(l.c_str(), info); }
    auto arg = [&](size_t k) -> std::string { return ai + k < t.size() ? t[ai + k] : std::string("-"); };
    w8c_sleep_total_ref() = 0;
    std::string res, exc = "-";
    const std::string d = dir(); const std::string fpath = d + "/w8c_dl.igc"; std::string fcontent = "-";
    try {
      if (op == "crc") {
        std::string h = unhex(arg(0)); std::string p = unhex(arg(1)); FLARM::FrameHeader fh; std::memset(&fh, 0, sizeof fh); std::memcpy(&fh, h.data(), std::min<size_t>(8, h.size()));
        char b[16]; std::snprintf(b, sizeof b, "%04x", FLARM::CalculateCRC(fh, std::span<const std::byte>((const std::byte *)p.data(), p.size()))); res = b;
      } else if (op == "prep") {
        std::string p = unhex(arg(2)); auto fh = FLARM::PrepareFrameHeader((unsigned)hnum(arg(0)), (FLARM::MessageType)hnum(arg(1)), std::span<const std::byte>((const std::byte *)p.data(), p.size()));
        res = hexs(std::string((const char *)&fh, 8));
      } else if (op == "send") {
        std::string p = unhex(arg(0)); FLARM::SendEscaped(port, std::span<const std::byte>((const std::byte *)p.data(), p.size()), env, std::chrono::seconds(1));
      } else if (op == "recv") {
        size_t n = std::strtoul(arg(0).c_str(), nullptr, 10); std::string dst(n, (char)0xEE);
        bool r = FLARM::ReceiveEscaped(port, std::span<std::byte>((std::byte *)dst.data(), n), env, std::chrono::seconds(5)); res = std::string(r ? "1 " : "0 ") + hexs(dst);
      } else if (op == "ping") { res = dev.BinaryPing(env, std::chrono::milliseconds(500)) ? "1" : "0";
      } else if (op == "reset") { dev.BinaryReset(env, std::chrono::milliseconds(500)); res = "-";
      } else if (op == "enable") { res = dev.EnableNMEA(env) ? "1" : "0";
      } else if (op == "binary") { res = dev.BinaryMode(env) ? "1" : "0";
      } else if (op == "textmode") { res = dev.TextMode(env) ? "1" : "0";
      } else if (op == "link") { dev.LinkTimeout(); res = "-";
      } else if (op == "pilotevent") { res = dev.PutPilotEvent(env) ? "1" : "0";
      } else if (op == "restart") { dev.Restart(env); res = "-";
      } else if (op == "get") {
        unsigned wi = hnum(arg(0)); size_t n = std::strtoul(arg(1).c_str(), nullptr, 10); std::string b(n, (char)0xEE); char *bp = b.data(); bool r = false;
        switch (wi) { case 0: r = dev.GetPilot(bp, n, env); break; case 1: r = dev.GetCoPilot(bp, n, env); break; case 2: r = dev.GetPlaneType(bp, n, env); break;
          case 3: r = dev.GetPlaneRegistration(bp, n, env); break; case 4: r = dev.GetCompetitionId(bp, n, env); break; default: r = dev.GetCompetitionClass(bp, n, env); }
        res = std::string(r ? "1 " : "0 ") + hexs(b);
      } else if (op == "set") {
        unsigned wi = hnum(arg(0)); std::string v = unhex(arg(1)); const char *c = v.c_str(); bool r = false;
        switch (wi) { case 0: r = dev.SetPilot(c, env); break; case 1: r = dev.SetCoPilot(c, env); break; case 2: r = dev.SetPlaneType(c, env); break;
          case 3: r = dev.SetPlaneRegistration(c, env); break; case 4: r = dev.SetCompetitionId(c, env); break; default: r = dev.SetCompetitionClass(c, env); }
        res = r ? "1" : "0";
      } else if (op == "cfgget") {
        std::string nm = unhex(arg(0)); size_t n = std::strtoul(arg(1).c_str(), nullptr, 10); std::string b(n, (char)0xEE); bool r = dev.GetConfig(nm.c_str(), b.data(), n, env); res = std::string(r ? "1 " : "0 ") + hexs(b);
      } else if (op == "cfgset") {
        std::string nm = unhex(arg(0)), v = unhex(arg(1)); res = dev.SetConfig(nm.c_str(), v.c_str(), env) ? "1" : "0";
      } else if (op == "stealth_get") { bool e = false; bool r = dev.GetStealthMode(e, env); res = std::string(r ? "1 " : "0 ") + (e ? "1" : "0");
      } else if (op == "stealth_set") { res = dev.SetStealthMode(arg(0) == "1", env) ? "1" : "0";
      } else if (op == "range_get") { unsigned v = 0xEEEEEEEE; bool r = dev.GetRange(v, env); char b[32]; std::snprintf(b, sizeof b, "%u", v); res = std::string(r ? "1 " : "0 ") + b;
      } else if (op == "range_set") { res = dev.SetRange((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), env) ? "1" : "0";
      } else if (op == "baud_get") { unsigned v = 0xEEEEEEEE; bool r = dev.GetBaudRate(v, env); char b[32]; std::snprintf(b, sizeof b, "%u", v); res = std::string(r ? "1 " : "0 ") + b;
      } else if (op == "baud_set") { res = dev.SetBaudRate((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10), env) ? "1" : "0";
      } else if (op == "decl") {
        // pilot copilot type reg compid tp... ; tp = latbits:lonbits:namehex:shorthex
        LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
        decl.pilot_name = unhex(arg(0)).c_str(); decl.copilot_name = unhex(arg(1)).c_str(); decl.aircraft_type = unhex(arg(2)).c_str();
        decl.aircraft_registration = unhex(arg(3)).c_str(); decl.competition_id = unhex(arg(4)).c_str();
        for (size_t k = 5; ai + k < t.size(); k++) {
          std::vector<std::string> f = split(t[ai + k], ':'); f.resize(4, "-");
          uint64_t la = std::strtoull(f[0].c_str(), nullptr, 16), lo = std::strtoull(f[1].c_str(), nullptr, 16); double dla, dlo; std::memcpy(&dla, &la, 8); std::memcpy(&dlo, &lo, 8);
          Waypoint wp(GeoPoint(Angle::Degrees(dlo), Angle::Degrees(dla))); wp.name = unhex(f[2]).c_str(); wp.shortname = unhex(f[3]).c_str(); decl.Append(wp);
        }
        res = dev.Declare(decl, nullptr, env) ? "1" : "0";
      } else if (op == "nullport") {
        NullPort np; std::byte w[3] = {std::byte{1}, std::byte{2}, std::byte{3}}; std::byte b[4]; std::memset(b, 0xEE, 4);
        res = std::to_string(np.Write(std::span<const std::byte>(w, 3))) + " " + std::to_string((int)np.Drain()) + " ";
        np.Flush(); res += std::to_string((int)(np.GetState() == PortState::READY)) + " " + std::to_string(np.GetBaudrate()) + " "; np.SetBaudrate(9600);
        res += std::to_string((int)np.StopRxThread()) + " " + std::to_string((int)np.StartRxThread()) + " ";
        char hb[8]; size_t rn = np.Read(std::span<std::byte>(b, 4)); std::snprintf(hb, sizeof hb, "%02x", (unsigned)(unsigned char)b[0]); res += std::to_string(rn) + " " + hb + " ";
        try { np.FullFlush(env, std::chrono::milliseconds(500), std::chrono::milliseconds(1000)); res += "ok"; }
        catch (const std::runtime_error &e) { res += std::string("rt:") + e.what(); }
      } else if (op == "getstate") { res = port.GetState() == PortState::READY ? "1" : "0";
      } else if (op == "fflush") {
        port.FullFlush(env, std::chrono::milliseconds(std::strtol(arg(0).c_str(), nullptr, 10)), std::chrono::milliseconds(std::strtol(arg(1).c_str(), nullptr, 10))); res = "-";
      } else if (op == "getname") {
        LoggerSettings ls; Plane plane; Declaration decl(ls, plane, nullptr);
        for (size_t k = 1; ai + k < t.size(); k++) {
          std::vector<std::string> f = split(t[ai + k], ':'); f.resize(4, "-");
          Waypoint wp(GeoPoint(Angle::Degrees(0), Angle::Degrees(0))); wp.name = unhex(f[2]).c_str(); wp.shortname = unhex(f[3]).c_str(); decl.Append(wp);
        }
        res = hexs(std::string(decl.GetName((unsigned)std::strtoul(arg(0).c_str(), nullptr, 10))));
      } else if (op == "rsleep") { res = "-";
      } else if (op == "sset") { std::string n = unhex(arg(0)), v = unhex(arg(1)); dev.SendSetting(n.c_str(), v.c_str(), env); res = "-";
      } else if (op == "sreq") { std::string n = unhex(arg(0)); dev.RequestSetting(n.c_str(), env); res = "-";
      } else if (op == "sall") {
        std::vector<std::string> names; for (size_t k = 0; ai + k < t.size(); k++) names.push_back(unhex(t[ai + k]));
        std::vector<const char *> p; for (auto &s : names) p.push_back(s.c_str()); p.push_back(nullptr); res = dev.RequestAllSettings(p.data(), env) ? "1" : "0";
      } else if (op == "swait") { std::string n = unhex(arg(0)); res = dev.WaitForSetting(n.c_str(), (unsigned)std::strtoul(arg(1).c_str(), nullptr, 10)) ? "1" : "0";
      } else if (op == "sexists") { std::string n = unhex(arg(0)); res = dev.SettingExists(n.c_str()) ? "1" : "0";
      } else if (op == "sget") { std::string n = unhex(arg(0)); auto v = dev.GetSetting(n.c_str()); res = v ? "1 " + hexs(*v) : "0";
      } else if (op == "suns") { std::string n = unhex(arg(0)); char b[32]; std::snprintf(b, sizeof b, "%u", dev.GetUnsignedValue(n.c_str(), (unsigned)std::strtoul(arg(1).c_str(), nullptr, 10))); res = b;
      } else if (op == "parse") { std::string l = unhex(arg(0)); res = dev.ParseNMEA(l.c_str(), info) ? "1" : "0";
      } else if (op == "clean") {
        std::string s = unhex(arg(0)); size_t mx = std::strtoul(arg(1).c_str(), nullptr, 10); std::string b(90, (char)0xEE); char *e = CopyCleanFlarmString(b.data(), s.c_str(), mx); char x[16]; std::snprintf(x, sizeof x, "%d ", (int)(e - b.data())); res = x + hexs(b);
      } else if (op == "info" || op == "select" || op == "list" || op == "download") {
        char b[512];
        if (op == "info") {
          RecordedFlightInfo fi; std::memset((void *)&fi, 0xEE, sizeof fi); bool r = dev.ReadFlightInfo(fi, env);
          std::snprintf(b, sizeof b, "%d %u %u %u %u %u %u %u %u %u", (int)r, (unsigned)fi.date.year, (unsigned)fi.date.month, (unsigned)fi.date.day, (unsigned)fi.start_time.hour, (unsigned)fi.start_time.minute, (unsigned)fi.start_time.second, (unsigned)fi.end_time.hour, (unsigned)fi.end_time.minute, (unsigned)fi.end_time.second); res = b;
        } else if (op == "select") { std::snprintf(b, sizeof b, "%02x", (unsigned)dev.SelectFlight((uint8_t)hnum(arg(0)), env)); res = b;
        } else if (op == "list") {
          RecordedFlightList fl; bool r = dev.ReadFlightList(fl, env); res = std::to_string((int)r) + " " + std::to_string(fl.size());
          for (unsigned i = 0; i < fl.size(); i++) { const auto &fi = fl[i]; std::snprintf(b, sizeof b, " [%u %u %u %u %u %u %u %u %u %u]", (unsigned)fi.internal.flarm, (unsigned)fi.date.year, (unsigned)fi.date.month, (unsigned)fi.date.day, (unsigned)fi.start_time.hour, (unsigned)fi.start_time.minute, (unsigned)fi.start_time.second, (unsigned)fi.end_time.hour, (unsigned)fi.end_time.minute, (unsigned)fi.end_time.second); res += b; }
        } else {
          // download <flarmidx> <ok|bad|pre>
          RecordedFlightInfo fi; std::memset((void *)&fi, 0, sizeof fi); fi.internal.flarm = (uint8_t)hnum(arg(0)); std::string pk = arg(1);
          std::string use = pk == "bad" ? d + "/w8c_nodir/w8c_dl.igc" : fpath; unlink(fpath.c_str()); if (pk == "dir") mkdir(fpath.c_str(), 0755);
          if (pk == "pre") { FILE *f = fopen(fpath.c_str(), "wb"); fputs("OLD", f); fclose(f); }
          try { res = dev.DownloadFlight(fi, Path(use.c_str()), env) ? "1" : "0"; } catch (...) { if (pk == "dir") rmdir(fpath.c_str()); bool ok; fcontent = rdfile(fpath, ok); fcontent = ok ? hexs(fcontent) : "absent"; unlink(fpath.c_str()); res = "x"; std::string sc = std::to_string(stray(d)); fcontent += "/" + sc; throw; }
          if (pk == "dir") rmdir(fpath.c_str());
          bool ok; fcontent = rdfile(fpath, ok); fcontent = ok ? hexs(fcontent) : "absent"; fcontent += "/" + std::to_string(stray(d)); unlink(fpath.c_str());
        }
      } else res = "?";
    } catch (const HarnessStop &) { exc = "STOP";
    } catch (const DeviceTimeout &e) { exc = std::string("TIMEOUT:") + hexs(e.what());
    } catch (const OperationCancelled &) { exc = "CANCEL";
    } catch (const std::system_error &) { exc = "SYS";
    } catch (const std::runtime_error &e) { exc = std::string("RT:") + hexs(e.what());
    } catch (...) { exc = "OTHER"; }
    // Einstellungen sortiert ausgeben
    std::string sd; { std::vector<std::pair<std::string, std::string>> v; for (auto &kv : dev.settings.map) v.push_back({kv.first, kv.second.value}); std::sort(v.begin(), v.end()); for (auto &kv : v) sd += hexs(kv.first) + "=" + hexs(kv.second) + ","; if (sd.empty()) sd = "-"; }
    char tail[256]; std::snprintf(tail, sizeof tail, "MODE:%u SEQ:%04x SLP:%lu SLN:%lu RXL:%zu/%zu CAN:%d PS:%d,%d,%d,%d,%u W:%u", (unsigned)dev.mode, (unsigned)dev.sequence_number, w8c_sleep_total_ref(), env.sleep_ns, port.buf.size() - port.bp, port.segs.size() - port.si, env.calls, port.stops, port.starts, port.flushes, port.drains, port.baud, port.waits);
    std::printf("%s | EX:%s TX:%s EV:%s F:%s S:%s %s\n", res.c_str(), exc.c_str(), hexs(port.tx).c_str(), env.log.empty() ? "-" : env.log.c_str(), fcontent.c_str(), sd.c_str(), tail);
  }
  return 0;
}
