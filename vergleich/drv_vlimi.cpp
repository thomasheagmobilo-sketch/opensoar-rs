// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für device_drivers (w8b: Volkslogger + IMI): ruft das ORIGINAL-C++.
// Eingabe je Zeile: <befehl> <arg>...; Argumente sind Hex ("-" = leer) oder Dezimalzahlen.
// Ausgabe je Zeile: Hex-Zahlen, Strings als 's'+Hex. Keine Tabs.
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
#include <stdexcept>
#define private public
#include "util/CRC16CCITT.hpp"
#include "Device/Driver/IMI/Protocol/Checksum.hpp"
#include "Device/Driver/IMI/Protocol/MessageParser.hpp"
#include "Device/Driver/IMI/Protocol/Types.hpp"
#include "Device/Driver/IMI/Protocol/IGC.hpp"
#include "Device/Driver/IMI/Protocol/Conversion.hpp"
#include "Device/Driver/IMI/Protocol/Communication.hpp"
#include "Device/Driver/IMI/Protocol/Protocol.hpp"
#include "Device/Driver/IMI/Internal.hpp"
#include "Device/RecordedFlight.hpp"
#include "system/Path.hpp"
#include "Device/Driver/Volkslogger/Internal.hpp"
#include "Device/Driver/Volkslogger.hpp"
#include "Device/Config.hpp"
#include "Device/Register.hpp"
#include <unistd.h>
#include "Device/Declaration.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include <new>
#include <deque>
#include "Device/Port/Port.hpp"
#include "Device/Error.hpp"
#include "Operation/Operation.hpp"
#include "Operation/Cancelled.hpp"
#include "Device/Driver/Volkslogger/Protocol.hpp"
#include "io/DataHandler.hpp"
#include "time/TimeoutClock.hpp"
#include "Device/Driver/Volkslogger/vlapi2.h"
#include "Device/Driver/Volkslogger/dbbconv.h"
#include "Device/Driver/Volkslogger/Database.hpp"
#include "io/BufferedOutputStream.hxx"
#include "io/FileOutputStream.hxx"
#include "io/OutputStream.hxx"
#include "Device/Driver/Volkslogger/grecord.h"
#include "Device/Driver/Volkslogger/vlconv.h"
#include "Device/Driver/Volkslogger/vlapihlp.h"
#include "Device/Driver/Volkslogger/Util.hpp"
#include "NMEA/Info.hpp"
#undef private

static std::string out;
static void U(uint64_t x) { char b[24]; std::snprintf(b, sizeof b, "%llx ", (unsigned long long)x); out += b; }
static void I(int64_t x) { U((uint64_t)x); }
static void SB(const void *p, size_t n) { out += 's'; char b[4]; for (size_t i = 0; i < n; i++) { std::snprintf(b, sizeof b, "%02x", ((const unsigned char *)p)[i]); out += b; } out += ' '; }
static void SS(const std::string &s) { SB(s.data(), s.size()); }

static std::vector<uint8_t> unhex(const std::string &s) {
  std::vector<uint8_t> v;
  if (s == "-") return v;
  for (size_t i = 0; i + 1 < s.size(); i += 2) v.push_back((uint8_t)std::stoi(s.substr(i, 2), nullptr, 16));
  return v;
}

typedef std::vector<std::string> Args;

// ---------- rein funktionale Befehle ----------
static void c_crc(const Args &a) {
  auto d = unhex(a[1]);
  uint16_t init = (uint16_t)std::stoul(a[2]);
  U(UpdateCRC16CCITT(d.data(), d.size(), init));
  uint16_t c = init;
  for (auto b : d) c = UpdateCRC16CCITT(b, c);
  U(c);
  uint16_t c2 = init;
  for (auto b : d) c2 = UpdateCRC16CCITT((std::byte)b, c2);
  U(c2);
}
static void c_crctab(const Args &) { for (int i = 0; i < 256; i++) U(crc16ccitt_table[i]); }
static void c_icrc(const Args &a) {
  auto d = unhex(a[1]);
  U(IMI::CRC16Checksum(d.data(), d.size()));
  U(IMI::FixChecksum(d.data(), d.size()));
}

static void dump_msg(const IMI::TMsg &m) {
  U(m.syncChar1); U(m.syncChar2); U(m.sn); U(m.msgID); U(m.parameter1); U(m.parameter2); U(m.parameter3); U(m.payloadSize);
  SB(m.payload, m.payloadSize);
}

static void c_imsg(const Args &a) {
  alignas(16) static unsigned char mem[sizeof(IMI::MessageParser)];
  std::memset(mem, 0, sizeof mem);
  IMI::MessageParser &mp = *new (mem) IMI::MessageParser();
  // Chunks durch ',' getrennt; Zustand bleibt über Chunks erhalten
  std::stringstream ss(a[1]);
  std::string ch;
  while (std::getline(ss, ch, ',')) {
    auto d = unhex(ch);
    auto m = mp.Parse(d.data(), (int)d.size());
    if (!m) { out += "- "; continue; }
    out += "m ";
    dump_msg(*m);
  }
}

static std::string memfile(const std::function<void(FILE *)> &fn) {
  char *buf = nullptr; size_t sz = 0;
  FILE *f = open_memstream(&buf, &sz);
  fn(f);
  fclose(f);
  std::string r(buf, sz);
  free(buf);
  return r;
}

static void c_grec(const Args &a) {
  auto d = unhex(a[1]);
  std::string r = memfile([&](FILE *f) {
    GRECORD g(f);
    for (auto b : d) g.update(b);
    g.finish();
  });
  SS(r);
}

static void c_vlconv(const Args &a) {
  auto d = unhex(a[1]);
  size_t len = d.size();
  // mut3: Argument 2 = 0/1 (Fuellbyte 0x5a) oder 2/3 (Fuellbyte 0xff wie im Betrieb: read_bulk fuellt den Puffer mit 0xff); 1 und 3 = fillin
  d.resize(len + 64, (a[2] == "2" || a[2] == "3") ? 0xff : 0x5a);
  bool fill = a[2] == "1" || a[2] == "3";
  size_t ret = 0;
  std::string r = memfile([&](FILE *f) { ret = convert_gcs(f, d.data(), len, fill); });
  U(ret);
  SS(r);
}

static void dump_dt(const BrokenDateTime &t) {
  U(t.year); U(t.month); U(t.day); I(t.day_of_week); U(t.hour); U(t.minute); U(t.second);
}
static void c_vldir(const Args &a) {
  auto d = unhex(a[1]);
  size_t len = d.size();
  d.resize(len + 64, 0x5a);
  std::vector<DIRENTRY> fl;
  bool ok = conv_dir(fl, d.data(), len);
  U(ok);
  U(fl.size());
  for (auto &e : fl) {
    U(e.serno); dump_dt(e.firsttime); dump_dt(e.lasttime); I(e.recordingtime); I(e.takeoff);
    SS(std::string(e.pilot, strnlen(e.pilot, 65)));
    SS(std::string(e.competitionid, strnlen(e.competitionid, 4)));
    SS(std::string(e.gliderid, strnlen(e.gliderid, 8)));
  }
}

// vlapihlp / Util
static void c_igcf(const Args &a) {
  auto d = unhex(a[1]);
  std::string s(d.begin(), d.end());
  std::vector<char> buf(s.begin(), s.end()); buf.push_back(0);
  igc_filter(buf.data());
  SS(std::string(buf.data()));
}
static void c_w2s(const Args &a) { char b[8] = {0}; wordtoserno(b, (unsigned)std::stoul(a[1])); SS(std::string(b)); }
static void c_p2a(const Args &a) { I(pressure2altitude((unsigned)std::stoul(a[1]))); }
static void c_cpad(const Args &a) {
  auto d = unhex(a[1]); std::string s(d.begin(), d.end());
  size_t n = std::stoul(a[2]);
  std::vector<char> dst(n + 1, 'Q');
  copy_padded(dst.data(), n, s.c_str());
  SB(dst.data(), n + 1);
}
static void c_cpadup(const Args &a) {
  auto d = unhex(a[1]); std::string s(d.begin(), d.end());
  size_t n = std::stoul(a[2]);
  std::vector<char> dst(n + 1, 'Q');
  CopyPaddedUpper(dst.data(), n, s.c_str());
  SB(dst.data(), n + 1);
}
static void c_cterm(const Args &a) {
  auto d = unhex(a[1]);
  size_t n = std::stoul(a[2]);
  std::vector<char> src(d.begin(), d.end());
  if (src.size() < n) src.resize(n, 'Z');   // die Quelle hat mindestens `size` lesbare Bytes
  std::vector<char> dst(n + 2, 'Q');
  CopyTerminatedUpper(dst.data(), src.data(), n);
  SB(dst.data(), n + 2);
}


// ---------- IMI IGC (Statics des Originals bleiben über Zeilen bestehen) ----------
namespace IMI {
void WriteSerialNumber(BufferedOutputStream &os, IMIWORD sn);
const IMICHAR *GetDeviceName(unsigned i);
const IMICHAR *GetGPSName(unsigned i);
const IMICHAR *GetSensorName(unsigned i);
}
struct StrOS : OutputStream {
  std::string s;
  void Write(std::span<const std::byte> src) override { s.append((const char *)src.data(), src.size()); }
};
static void c_ihdr(const Args &a) {
  auto d = unhex(a[1]);
  alignas(16) static unsigned char buf[sizeof(IMI::TDeclaration)];
  std::memset(buf, 0, sizeof buf);
  std::memcpy(buf, d.data(), std::min(d.size(), sizeof buf));
  StrOS so;
  { BufferedOutputStream bos(so); IMI::WriteHeader(bos, *(const IMI::TDeclaration *)buf, (IMI::IMIBYTE)std::stoul(a[2])); bos.Flush(); }
  SS(so.s);
}
static void c_ifix(const Args &a) {
  auto d = unhex(a[1]);
  alignas(16) static unsigned char buf[sizeof(IMI::Fix)];
  std::memset(buf, 0, sizeof buf);
  std::memcpy(buf, d.data(), std::min(d.size(), sizeof buf));
  StrOS so;
  { BufferedOutputStream bos(so); IMI::WriteFix(bos, *(const IMI::Fix *)buf, std::stoi(a[2]) != 0, std::stoi(a[3])); bos.Flush(); }
  SS(so.s);
}
static void c_isig(const Args &a) {
  auto d = unhex(a[1]);
  alignas(16) static unsigned char buf[sizeof(IMI::Signature)];
  std::memset(buf, 0, sizeof buf);
  std::memcpy(buf, d.data(), std::min(d.size(), sizeof buf));
  StrOS so;
  { BufferedOutputStream bos(so); IMI::WriteSignature(bos, *(const IMI::Signature *)buf, (IMI::IMIWORD)std::stoul(a[2])); bos.Flush(); }
  SS(so.s);
}
static void c_isn(const Args &a) {
  StrOS so;
  { BufferedOutputStream bos(so); IMI::WriteSerialNumber(bos, (IMI::IMIWORD)std::stoul(a[1])); bos.Flush(); }
  SS(so.s);
}
static void c_inames(const Args &a) {
  unsigned i = (unsigned)std::stoul(a[1]);
  SS(IMI::GetDeviceName(i)); SS(IMI::GetGPSName(i)); SS(IMI::GetSensorName(i));
}

// ---------- IMI Konversion ----------
static void c_iang(const Args &a) {
  IMI::AngleConverter c(Angle::Degrees(std::strtod(a[1].c_str(), nullptr)));
  U(c.value & 0x1ffffff);
}
static void c_idt(const Args &a) {
  BrokenDateTime t = IMI::ConvertToDateTime((IMI::IMIDATETIMESEC)std::stoull(a[1]));
  U(t.year); U(t.month); U(t.day); U(t.hour); U(t.minute); U(t.second);
}
static void c_ictc(const Args &a) {
  auto d = unhex(a[1]);
  unsigned n = (unsigned)std::stoul(a[2]);
  std::vector<char> src(d.begin(), d.end());
  src.resize(src.size() + n + 8, 0);
  std::vector<char> dst(n, 0x5a);
  IMI::ConvertToChar(src.data(), dst.data(), (int)n);
  SB(dst.data(), n);
}
static void c_iwp(const Args &a) {
  auto pre = unhex(a[1]);
  alignas(16) static unsigned char buf[sizeof(IMI::TWaypoint)];
  std::memset(buf, 0, sizeof buf);
  std::memcpy(buf, pre.data(), std::min(pre.size(), sizeof buf));
  auto nm = unhex(a[4]);
  Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(a[2].c_str(), nullptr)), Angle::Degrees(std::strtod(a[3].c_str(), nullptr))));
  wp.name.assign((const char *)nm.data(), nm.size());
  IMI::ConvertWaypoint(wp, *(IMI::TWaypoint *)buf);
  SB(buf, sizeof buf);
}
static void c_ioz(const Args &a) {
  auto pre = unhex(a[1]);
  alignas(16) static unsigned char buf[sizeof(IMI::TWaypoint)];
  std::memset(buf, 0, sizeof buf);
  std::memcpy(buf, pre.data(), std::min(pre.size(), sizeof buf));
  Waypoint wp(GeoPoint(Angle::Zero(), Angle::Zero()));
  Declaration::TurnPoint tp(wp);
  tp.shape = (Declaration::TurnPoint::Shape)std::stoi(a[2]);
  tp.radius = (unsigned)std::stoul(a[3]);
  IMI::ConvertOZ(tp, std::stoi(a[4]) != 0, std::stoi(a[5]) != 0, *(IMI::TWaypoint *)buf);
  SB(buf, sizeof buf);
}

// ---------- Volkslogger vlapi2 / DBB ----------
static void D(double x) { uint64_t u; std::memcpy(&u, &x, 8); U(u); }
static void dumpW(const VLAPI_DATA::WPT &w) {
  SB(w.name, strnlen(w.name, sizeof w.name));
  D(w.location.longitude.Degrees()); D(w.location.latitude.Degrees());
  U(w.typ);
}
static void dumpDW(const VLAPI_DATA::DCLWPT &w) {
  dumpW(w); U(w.lw); U(w.rz); U(w.rs); U(w.ws); U((unsigned)w.oztyp);
}
static GeoPoint geo2(const std::string &lon, const std::string &lat) {
  return GeoPoint(Angle::Degrees(std::strtod(lon.c_str(), nullptr)), Angle::Degrees(std::strtod(lat.c_str(), nullptr)));
}
static std::vector<uint8_t> pad(std::vector<uint8_t> v, size_t n) { v.resize(std::max(v.size(), n), 0); return v; }
static void c_vwpt(const Args &a) {
  auto d = pad(unhex(a[1]), 13);
  VLAPI_DATA::WPT w{}; w.get(d.data()); dumpW(w);
  uint8_t o[13]; std::memset(o, 0x5a, sizeof o); w.put(o); SB(o, 13);
}
static void c_vwptp(const Args &a) {   // name lon lat typ
  VLAPI_DATA::WPT w{};
  auto nm = unhex(a[1]);
  std::memcpy(w.name, nm.data(), std::min<size_t>(nm.size(), 6));
  w.location = geo2(a[2], a[3]);
  w.typ = (uint8_t)std::stoul(a[4]);
  uint8_t o[13]; std::memset(o, 0x5a, sizeof o); w.put(o); SB(o, 13);
}
static void c_vdwpt(const Args &a) {
  auto d = pad(unhex(a[1]), 16);
  VLAPI_DATA::DCLWPT w{}; w.get(d.data()); dumpDW(w);
  uint8_t o[16]; std::memset(o, 0x5a, sizeof o); w.put(o); SB(o, 16);
}
static void c_vdwptp(const Args &a) {   // name lon lat typ oztyp lw rz rs ws
  VLAPI_DATA::DCLWPT w{};
  auto nm = unhex(a[1]);
  std::memcpy(w.name, nm.data(), std::min<size_t>(nm.size(), 6));
  w.location = geo2(a[2], a[3]);
  w.typ = (uint8_t)std::stoul(a[4]);
  w.oztyp = (VLAPI_DATA::DCLWPT::OZTYP)std::stoi(a[5]);
  w.lw = (unsigned)std::stoul(a[6]); w.rz = (unsigned)std::stoul(a[7]); w.rs = (unsigned)std::stoul(a[8]); w.ws = (unsigned)std::stoul(a[9]);
  uint8_t o[16]; std::memset(o, 0x5a, sizeof o); w.put(o); SB(o, 16);
}
static void c_vroute(const Args &a) {
  auto d = pad(unhex(a[1]), 144);
  VLAPI_DATA::ROUTE r{}; r.get(d.data());
  SB(r.name, strnlen(r.name, sizeof r.name));
  for (int i = 0; i < 10; i++) dumpW(r.wpt[i]);
  uint8_t o[144]; std::memset(o, 0x5a, sizeof o); r.put(o); SB(o, 144);
}
static void c_vpilot(const Args &a) {
  auto d = pad(unhex(a[1]), 16);
  VLAPI_DATA::PILOT p{}; p.get(d.data());
  SB(p.name, strnlen(p.name, sizeof p.name));
  uint8_t o[16]; std::memset(o, 0x5a, sizeof o); p.put(o); SB(o, 16);
}

static void dumpDBB(const DBB &b) {
  U(b.dbcursor); U(b.fdfcursor);
  for (int i = 0; i < 8; i++) { U(b.header[i].dsanzahl); U(b.header[i].dslaenge); U(b.header[i].keylaenge); U(b.header[i].dsfirst); U(b.header[i].dslast); }
  uint64_t hsh = 1469598103934665603ULL;
  for (size_t i = 0; i < DBB::SIZE; i++) { hsh ^= b.buffer[i]; hsh *= 1099511628211ULL; }
  U(hsh);
  SB(b.buffer, 48);
  SB(b.buffer + DBB::FrmBeg, 96);
}
static void dumpDecl(const VLAPI_DATA::DECLARATION &d) {
  SB(d.flightinfo.pilot, 65); SB(d.flightinfo.gliderid, 8); SB(d.flightinfo.glidertype, 13);
  SB(d.flightinfo.competitionclass, 13); SB(d.flightinfo.competitionid, 4);
  dumpW(d.flightinfo.homepoint);
  dumpDW(d.task.startpoint); dumpDW(d.task.finishpoint);
  U(d.task.nturnpoints);
  for (int i = 0; i < 12; i++) dumpDW(d.task.turnpoints[i]);
}
static std::vector<std::string> split(const std::string &s, char c) {
  std::vector<std::string> v; std::stringstream ss(s); std::string t;
  while (std::getline(ss, t, c)) v.push_back(t);
  if (!s.empty() && s.back() == c) v.push_back("");
  return v;
}
// vdbb <op>;<op>;...   Ops: o | a:K:hex | f:id:len:hex | u:id:hex | c:K | p:off:hex | s:id | n | cf | ct | dg | dp | ds:...
// Der Original-Code lässt in fdfwpt (DECLARATION::put) Bytes unbelegt (UB); Rust nimmt Nullen an. Stapel vorher mit 0 füllen.
__attribute__((noinline)) static void scrub_stack() {
  volatile unsigned char buf[16384];
  for (size_t i = 0; i < sizeof buf; i++) buf[i] = 0;
}
static void c_vdbb(const Args &a) {
  std::unique_ptr<DBB> b0(new DBB()), b1(new DBB());
  DBB *cur = b0.get();
  VLAPI_DATA::DATABASE db{};
  static VLAPI_DATA::DECLARATION decl;
  std::memset(&decl, 0, sizeof decl);
  for (auto &op : split(a[1], ';')) {
    auto f = split(op, ':');
    const std::string &k = f[0];
    if (k == "o") cur->open_dbb();
    else if (k == "a") { auto d = pad(unhex(f[2]), 256); cur->add_ds(std::stoi(f[1]), d.data()); }
    else if (k == "f") { size_t n = std::stoul(f[2]); auto d = pad(unhex(f[3]), n); cur->add_fdf(std::stoi(f[1]), n, d.data()); }
    else if (k == "u") { auto d = unhex(f[2]); std::string t(d.begin(), d.end()); cur->AddFDFStringUpper((uint8_t)std::stoi(f[1]), t.c_str()); }
    else if (k == "c") cur->close_db(std::stoi(f[1]));
    else if (k == "p") { auto d = unhex(f[2]); std::memcpy(cur->buffer + std::stoul(f[1]), d.data(), d.size()); }
    else if (k == "s") U((int64_t)cur->fdf_findfield((uint8_t)std::stoi(f[1])));
    else if (k == "n") cur = b1.get();
    else if (k == "x") std::memcpy(b1->buffer, b0->buffer, DBB::SIZE);
    else if (k == "z") new (cur) DBB();
    else if (k == "cf") {
      db.CopyFrom(*cur);
      U(db.nwpts); for (int i = 0; i < db.nwpts; i++) dumpW(db.wpts[i]);
      U(db.nroutes); for (int i = 0; i < db.nroutes; i++) { SB(db.routes[i].name, strnlen(db.routes[i].name, 15)); for (int j = 0; j < 10; j++) dumpW(db.routes[i].wpt[j]); }
      U(db.npilots); for (int i = 0; i < db.npilots; i++) SB(db.pilots[i].name, strnlen(db.pilots[i].name, 17));
    }
    else if (k == "ct") { scrub_stack(); db.CopyTo(*cur); }
    else if (k == "dg") { decl.get(*cur); dumpDecl(decl); }
    else if (k == "dp") { scrub_stack(); decl.put(cur); }
    else if (k == "ds") {   // ds:pilot:gid:gty:ccl:cid:hp16:st16:fi16:ntp:tp16,tp16,...
      auto cp = [&](char *dst, size_t n, const std::string &h) { auto d = unhex(h); std::memcpy(dst, d.data(), std::min(d.size(), n)); };
      cp(decl.flightinfo.pilot, 64, f[1]); cp(decl.flightinfo.gliderid, 7, f[2]); cp(decl.flightinfo.glidertype, 12, f[3]);
      cp(decl.flightinfo.competitionclass, 12, f[4]); cp(decl.flightinfo.competitionid, 3, f[5]);
      decl.flightinfo.homepoint.get(pad(unhex(f[6]), 16).data());
      decl.task.startpoint.get(pad(unhex(f[7]), 16).data());
      decl.task.finishpoint.get(pad(unhex(f[8]), 16).data());
      decl.task.nturnpoints = (unsigned)std::stoul(f[9]);
      auto tps = split(f[10], ',');
      for (size_t i = 0; i < tps.size() && i < 12; i++) decl.task.turnpoints[i].get(pad(unhex(tps[i]), 16).data());
    }
  }
  dumpDBB(*cur);
  if (cur != b0.get()) dumpDBB(*b0);
  delete[] db.wpts; delete[] db.routes; delete[] db.pilots;
}

// ================= Port-Prüfstütze (ScriptPort) =================
// Skript a[1]: Ereignisse ','-getrennt: R<hex> (RX-Bytes bei WaitRead), T (DeviceTimeout), A (Abbruch + Timeout); "-" = leer.
static bool g_bad = false;
// Optionen a[2]: k=v,...: chunk=N (max Bytes je Read), werr=N (N-ter Write wirft), wpart=N (Teilschreiben),
// baud=N (Startbaudrate), can=N (IsCancelled ab N-tem Aufruf true). "-" = keine.
struct Ev { char k; std::vector<uint8_t> d; };
struct SState {
  std::deque<uint8_t> rx; std::vector<Ev> ev; size_t ei = 0; size_t chunk = (size_t)-1;
  long werr = 0, wcount = 0; size_t wpart = 0; unsigned baud = 0; long can = 0, ccount = 0; bool cancelled = false;
  std::string log;
};
static SState S;
static std::vector<uint8_t> GB; static bool gbu = false;
static std::string hexs(const uint8_t *p, size_t n) { std::string r; char b[4]; for (size_t i = 0; i < n; i++) { std::snprintf(b, sizeof b, "%02x", p[i]); r += b; } return r; }
static void lg(const std::string &s) { S.log += s; S.log += ' '; }
static void sc_init(const Args &a) {
  S = SState(); g_bad = false;
  GB.clear(); gbu = false;
  if (a[1] != "-") for (auto &e : split(a[1], ',')) {
    Ev x; x.k = e[0]; if (e[0] == 'R' || e[0] == 'V' || e[0] == 'P') x.d = unhex(e.substr(1).empty() ? "-" : e.substr(1));
    if (e[0] == 'P') { for (auto b : x.d) S.rx.push_back(b); } else S.ev.push_back(x);   // P<hex>: beim Start schon im Empfangspuffer
  }
  if (a[2] != "-") for (auto &o : split(a[2], ',')) {
    auto kv = split(o, '='); long v = std::stol(kv[1]);
    if (kv[0] == "chunk") S.chunk = (size_t)v; else if (kv[0] == "werr") S.werr = v; else if (kv[0] == "wpart") S.wpart = (size_t)v;
    else if (kv[0] == "baud") S.baud = (unsigned)v; else if (kv[0] == "can") S.can = v; else if (kv[0] == "bad") g_bad = true;
  }
}
struct NullDH : DataHandler { bool DataReceived(std::span<const std::byte>) noexcept override { return true; } };
static NullDH gdh;
struct SPort : Port {
  SPort() : Port(nullptr, gdh) {}
  using Port::Write; using Port::WaitRead;
  PortState GetState() const noexcept override { return PortState::READY; }
  std::size_t Write(std::span<const std::byte> src) override {
    S.wcount++;
    if (S.werr && S.wcount == S.werr) throw std::runtime_error("WERR");
    size_t n = S.wpart ? std::min(S.wpart, src.size()) : src.size();
    lg("X" + hexs((const uint8_t *)src.data(), n));
    return n;
  }
  bool Drain() override { lg("D"); return true; }
  void Flush() override { lg("F"); S.rx.clear(); }
  void SetBaudrate(unsigned b) override { lg("B" + std::to_string(b)); S.baud = b; }
  unsigned GetBaudrate() const noexcept override { return S.baud; }
  bool StopRxThread() override { lg("PR"); return true; }
  bool StartRxThread() override { lg("PP"); return true; }
  std::size_t Read(std::span<std::byte> dest) override {
    size_t n = std::min({S.rx.size(), dest.size(), S.chunk});
    lg("r" + std::to_string(n));
    for (size_t i = 0; i < n; i++) { dest[i] = (std::byte)S.rx.front(); S.rx.pop_front(); }
    return n;
  }
  void WaitRead(std::chrono::steady_clock::duration t) override {
    lg("W" + std::to_string((long long)t.count()));
    if (!S.rx.empty()) return;
    if (S.ei >= S.ev.size()) throw std::runtime_error("SCRIPT_END");
    Ev e = S.ev[S.ei++];
    if (e.k == 'V') { w8c_vnow_ns() += 1000000000000LL; for (auto b : e.d) S.rx.push_back(b); return; }   // V<hex>: Bytes + virtuelle Uhr 1000 s vor
    if (e.k == 'R') { for (auto b : e.d) S.rx.push_back(b); return; }
    if (e.k == 'A') S.cancelled = true;
    throw DeviceTimeout("t");
  }
};
struct SEnv : OperationEnvironment {
  bool IsCancelled() const noexcept override {
    S.ccount++; if (S.can && S.ccount >= S.can) S.cancelled = true;
    lg(S.cancelled ? "Y" : "n"); return S.cancelled;
  }
  void SetCancelHandler(std::function<void()>) noexcept override {}
  void Sleep(std::chrono::steady_clock::duration d) noexcept override { lg("S" + std::to_string((long long)d.count())); }
  void SetErrorMessage(const char *) noexcept override {}
  void SetText(const char *) noexcept override {}
  void SetProgressRange(unsigned n) noexcept override { lg("Pr" + std::to_string(n)); }
  void SetProgressPosition(unsigned n) noexcept override { lg("Pp" + std::to_string(n)); }
};
static uint64_t fnv(const uint8_t *p, size_t n) { uint64_t h = 1469598103934665603ULL; for (size_t i = 0; i < n; i++) { h ^= p[i]; h *= 1099511628211ULL; } return h; }
template <class F> static void runp(const Args &a, F f) {
  sc_init(a);
  SPort p; SEnv e; std::string ex = "-";
  try { f(p, e); }
  catch (const DeviceTimeout &) { ex = "T"; }
  catch (const OperationCancelled &) { ex = "C"; }
  catch (const std::runtime_error &er) { ex = std::string("R") + er.what(); }
  out += "e"; SS(ex); SS(S.log); U(S.rx.size()); U(S.ei); U(S.baud);
  if (gbu) { U(GB.size()); U(fnv(GB.data(), GB.size())); SB(GB.data(), std::min<size_t>(GB.size(), 40)); }
}
typedef std::chrono::steady_clock::duration Dur;
static Dur ns(const std::string &s) { return Dur(std::stoll(s)); }
static std::span<std::byte> bspan(std::vector<uint8_t> &v) { return std::span<std::byte>((std::byte *)v.data(), v.size()); }
static std::span<const std::byte> cspan(const std::vector<uint8_t> &v) { return std::span<const std::byte>((const std::byte *)v.data(), v.size()); }
static std::string_view sv(const std::vector<uint8_t> &v) { return std::string_view((const char *)v.data(), v.size()); }

static void c_pfw(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { p.FullWrite(cspan(d), e, ns(a[4])); }); }
static void c_pfws(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { p.FullWrite(sv(d), e, ns(a[4])); }); }
static void c_pwb(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &) { p.Write((std::byte)d[0]); p.Write((char)d[0]); p.Write(sv(d)); }); }
static void c_prb(const Args &a) { runp(a, [&](SPort &p, SEnv &) { U((uint8_t)p.ReadByte()); }); }
static void c_pff(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { p.FullFlush(e, ns(a[3]), ns(a[4])); }); }
static void c_pfr(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[3]), 0xee); gbu = true;
    if (a.size() > 6) p.FullRead(bspan(GB), e, ns(a[4]), ns(a[5]), ns(a[6])); else p.FullRead(bspan(GB), e, ns(a[4]));
  });
}
static void c_pwr(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { p.WaitRead(e, ns(a[3])); }); }
static void c_pwar(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[3]), 0xee); gbu = true;
    size_t n = a.size() > 5 ? p.WaitAndRead(bspan(GB), e, TimeoutClock(ns(a[4]))) : p.WaitAndRead(bspan(GB), e, ns(a[4]));
    U(n);
  });
}
static void c_pexp(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { if (a.size() > 4) p.ExpectString(sv(d), e, ns(a[4])); else p.ExpectString(sv(d), e); }); }
static void c_pwfb(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { p.WaitForByte((std::byte)d[0], e, ns(a[4])); p.WaitForChar((char)d[0], e, ns(a[4])); }); }

// ---- Volkslogger-Protokoll ----
static void c_vreset(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { Volkslogger::Reset(p, e, (unsigned)std::stoul(a[3])); }); }
static void c_vhand(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { Volkslogger::Handshake(p, e, ns(a[3])); }); }
static void c_vconn(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { Volkslogger::Connect(p, e, ns(a[3])); }); }
static void c_vcf(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { Volkslogger::ConnectAndFlush(p, e, ns(a[3])); }); }
static void c_vcmd(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::SendCommand(p, e, (Volkslogger::Command)std::stoi(a[3]), (uint8_t)std::stoi(a[4]), (uint8_t)std::stoi(a[5]))); });
}
static void c_vrst(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::Reset(p, e)); }); }
static void c_vsw(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::SendCommandSwitchBaudRate(p, e, (Volkslogger::Command)std::stoi(a[3]), (uint8_t)std::stoi(a[4]), (unsigned)std::stoul(a[5]))); });
}
static void c_vsw2(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::SendCommandSwitchBaudRate(p, e, (Volkslogger::Command)std::stoi(a[3]), (unsigned)std::stoul(a[4]))); });
}
static void c_vack(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { Volkslogger::WaitForACK(p, e); }); }
static void c_vrb(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[3]), 0xee); gbu = true;
    I(a.size() > 4 ? Volkslogger::ReadBulk(p, e, GB.data(), GB.size(), ns(a[4])) : Volkslogger::ReadBulk(p, e, GB.data(), GB.size()));
  });
}
static void c_vwb(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { Volkslogger::WriteBulk(p, e, d.data(), (unsigned)d.size()); }); }
static void c_vcrb(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[4]), 0xee); gbu = true;
    I(a.size() > 5 ? Volkslogger::SendCommandReadBulk(p, e, (Volkslogger::Command)std::stoi(a[3]), GB.data(), GB.size(), ns(a[5]))
                   : Volkslogger::SendCommandReadBulk(p, e, (Volkslogger::Command)std::stoi(a[3]), GB.data(), GB.size()));
  });
}
static void c_vcrbb(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[6]), 0xee); gbu = true;
    I(a.size() > 7 ? Volkslogger::SendCommandReadBulk(p, (unsigned)std::stoul(a[3]), e, (Volkslogger::Command)std::stoi(a[4]), (uint8_t)std::stoi(a[5]), GB.data(), GB.size(), ns(a[7]))
                   : Volkslogger::SendCommandReadBulk(p, (unsigned)std::stoul(a[3]), e, (Volkslogger::Command)std::stoi(a[4]), (uint8_t)std::stoi(a[5]), GB.data(), GB.size()));
  });
}
static void c_vcrbb2(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[5]), 0xee); gbu = true;
    I(Volkslogger::SendCommandReadBulk(p, (unsigned)std::stoul(a[3]), e, (Volkslogger::Command)std::stoi(a[4]), GB.data(), GB.size()));
  });
}
static void c_vcwb(const Args &a) {
  auto d = unhex(a[4]);
  runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::SendCommandWriteBulk(p, e, (Volkslogger::Command)std::stoi(a[3]), d.data(), d.size())); });
}
static void c_vinfo(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { GB.assign(std::stoul(a[3]), 0xee); gbu = true; I(Volkslogger::ReadInfo(p, e, GB.data(), GB.size())); }); }
static void c_vrdb(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { GB.assign(std::stoul(a[4]), 0xee); gbu = true; I(Volkslogger::ReadDatabase(p, (unsigned)std::stoul(a[3]), e, GB.data(), GB.size())); }); }
static void c_vwdb(const Args &a) { auto d = unhex(a[3]); runp(a, [&](SPort &p, SEnv &e) { I(Volkslogger::WriteDatabase(p, e, d.data(), d.size())); }); }
static void c_vflist(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { GB.assign(std::stoul(a[3]), 0xee); gbu = true; I(Volkslogger::ReadFlightList(p, e, GB.data(), GB.size())); }); }
static void c_vrf(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    GB.assign(std::stoul(a[6]), 0xee); gbu = true;
    U(Volkslogger::ReadFlight(p, (unsigned)std::stoul(a[3]), e, (unsigned)std::stoul(a[4]), a[5] == "1", GB.data(), GB.size()));
  });
}
static void c_vall(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { GB.assign(std::stoul(a[4]), 0xee); gbu = true; I(Volkslogger::ReadAllFlights(p, (unsigned)std::stoul(a[3]), e, GB.data(), GB.size())); }); }

// ================= IMI: Kommunikation, Protokoll, Gerät über die Prüfstütze =================
namespace IMI { extern IMIWORD _serialNumber; }
static void setsn(const std::string &s) { IMI::_serialNumber = (IMI::IMIWORD)std::stoul(s); }
static std::string tmpname() {
  if (const char *dp = getenv("VLIMI_DLPATH")) { if (*dp) return dp; }
  if (g_bad) return "/nonexistent_w8b/x.igc";
  const char *t = getenv("TMPDIR"); std::string d = t && *t ? t : (access("/data/local/tmp", W_OK) == 0 ? "/data/local/tmp" : "/tmp");
  return d + "/vlimi_dl_" + std::to_string((long)getpid()) + ".igc";
}
static void dump_list(const RecordedFlightList &l) {
  U(l.size());
  for (unsigned i = 0; i < l.size(); i++) {
    const auto &f = l[i];
    U(f.date.year); U(f.date.month); U(f.date.day);
    U(f.start_time.hour); U(f.start_time.minute); U(f.start_time.second);
    U(f.end_time.hour); U(f.end_time.minute); U(f.end_time.second);
    U(f.internal.imi);
  }
}
static void dump_list_v(const RecordedFlightList &l) {
  U(l.size());
  for (unsigned i = 0; i < l.size(); i++) {
    const auto &f = l[i];
    U(f.date.year); U(f.date.month); U(f.date.day);
    U(f.start_time.hour); U(f.start_time.minute); U(f.start_time.second);
    U(f.end_time.hour); U(f.end_time.minute); U(f.end_time.second);
    U(f.internal.volkslogger);
  }
}
static Declaration &mkdecl(const Args &a, size_t i0) {
  alignas(Declaration) static unsigned char dbuf[sizeof(Declaration)];
  static bool init = false;
  Declaration &d = *reinterpret_cast<Declaration *>(dbuf);
  if (init) d.turnpoints.~vector();
  std::memset(dbuf, 0, sizeof dbuf);
  new (&d.turnpoints) std::vector<Declaration::TurnPoint>();
  init = true;
  auto str = [&](size_t i) { auto v = unhex(a[i]); return std::string(v.begin(), v.end()); };
  d.pilot_name.assign(str(i0)); d.aircraft_type.assign(str(i0 + 1)); d.aircraft_registration.assign(str(i0 + 2)); d.competition_id.assign(str(i0 + 3));
  if (a[i0 + 4] != "-") for (auto &tp : split(a[i0 + 4], ';')) {
    auto f = split(tp, ',');   // namehex,lon,lat,shape,radius
    auto nm = unhex(f[0]);
    Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[2].c_str(), nullptr))));
    wp.name.assign((const char *)nm.data(), nm.size());
    Declaration::TurnPoint t(wp);
    t.shape = (Declaration::TurnPoint::Shape)std::stoi(f[3]);
    t.radius = (unsigned)std::stoul(f[4]);
    d.turnpoints.push_back(t);
  }
  return d;
}
static void c_isend(const Args &a) { auto d = unhex(a[5]); runp(a, [&](SPort &p, SEnv &e) { setsn(a[3]); IMI::Send(p, e, (IMI::IMIBYTE)std::stoul(a[4]), cspan(d), (IMI::IMIBYTE)std::stoul(a[6]), (IMI::IMIWORD)std::stoul(a[7]), (IMI::IMIWORD)std::stoul(a[8])); }); }
static void c_ircv(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { auto m = IMI::Receive(p, e, ns(a[3]), (unsigned)std::stoul(a[4])); dump_msg(m); }); }
static void c_isr(const Args &a) {
  auto d = unhex(a[5]);
  runp(a, [&](SPort &p, SEnv &e) {
    setsn(a[3]);
    auto m = IMI::SendRet(p, e, (IMI::IMIBYTE)std::stoul(a[4]), cspan(d), (IMI::IMIBYTE)std::stoul(a[6]), (IMI::IMIWORD)std::stoul(a[7]),
                          (IMI::IMIBYTE)std::stoul(a[8]), (IMI::IMIWORD)std::stoul(a[9]), (IMI::IMIWORD)std::stoul(a[10]), ns(a[11]), std::stoi(a[12]));
    dump_msg(m);
  });
}
static void c_iflash(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    setsn(a[3]); GB.assign(std::stoul(a[5]), 0xee); gbu = true;
    I(IMI::FlashRead(p, GB.data(), (unsigned)std::stoul(a[4]), (unsigned)std::stoul(a[5]), e));
  });
}
static void c_iconn(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { setsn(a[3]); I(IMI::Connect(p, e)); U(IMI::_serialNumber); }); }
static void c_idis(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { setsn(a[3]); IMI::Disconnect(p, e); }); }
static void c_idecl(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { setsn(a[3]); IMI::DeclarationWrite(p, mkdecl(a, 4), e); }); }
static void c_ilist(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { setsn(a[3]); RecordedFlightList l; I(IMI::ReadFlightList(p, l, e)); dump_list(l); });
}
static void dl_out() {
  std::string fn = tmpname(); FILE *f = fopen(fn.c_str(), "rb"); std::string c;
  if (f) { char b[4096]; size_t n; while ((n = fread(b, 1, sizeof b, f)) > 0) c.append(b, n); fclose(f); }
  SS(c); unlink(fn.c_str());
}
static RecordedFlightInfo mkfi(const Args &a, size_t i) { RecordedFlightInfo f; std::memset(&f, 0, sizeof f); f.internal.imi = (uint32_t)std::stoul(a[i]); return f; }
static void c_idl(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    setsn(a[3]); auto f = mkfi(a, 4); std::string fn = tmpname(); unlink(fn.c_str());
    try { I(IMI::FlightDownload(p, f, Path(fn.c_str()), e)); } catch (...) { dl_out(); throw; }
    dl_out();
  });
}
// cova15: Pufferkante direkt. a[1] = Liste "n" (Write von n Byte), "F" (Flush), a[2] = "c" (Flush+Commit) oder "n" (nur Zerstoerer).
static void c_ibos(const Args &a) {
  std::string fn = tmpname(); unlink(fn.c_str()); std::string ex = "-";
  try {
    FileOutputStream fos(Path(fn.c_str()));
    BufferedOutputStream bos(fos);
    unsigned k = 0;
    for (auto &t : split(a[1], ',')) {
      if (t == "F") { bos.Flush(); continue; }
      std::vector<uint8_t> v(std::stoul(t)); for (size_t j = 0; j < v.size(); j++) v[j] = (uint8_t)(k * 7 + j);
      k++; bos.Write(cspan(v));
    }
    if (a[2] == "c") { bos.Flush(); fos.Commit(); }
  } catch (const std::runtime_error &er) { ex = std::string("R") + er.what(); }
  SS(ex);
  FILE *f = fopen(fn.c_str(), "rb"); std::string c;
  if (f) { char b[4096]; size_t n; while ((n = fread(b, 1, sizeof b, f)) > 0) c.append(b, n); fclose(f); }
  U(c.size()); U(fnv((const uint8_t *)c.data(), c.size())); U(access((fn + ".tmp").c_str(), F_OK) == 0); unlink(fn.c_str());
}
static void c_idevlist(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { IMIDevice d(p); IMI::_serialNumber = 0; RecordedFlightList l; I(d.ReadFlightList(l, e)); dump_list(l); });
}
static void c_idevdl(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) {
    IMIDevice d(p); IMI::_serialNumber = 0; auto f = mkfi(a, 3); std::string fn = tmpname(); unlink(fn.c_str());
    try { I(d.DownloadFlight(f, Path(fn.c_str()), e)); } catch (...) { dl_out(); throw; }
    dl_out();
  });
}
static void c_idevdecl(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { IMIDevice d(p); IMI::_serialNumber = 0; I(d.Declare(mkdecl(a, 3), nullptr, e)); }); }
static void c_idevenable(const Args &a) { runp(a, [&](SPort &p, SEnv &e) { IMIDevice d(p); IMI::_serialNumber = (IMI::IMIWORD)std::stoul(a[3]); I(d.EnableNMEA(e)); }); }

// ---- VolksloggerDevice über die Prüfstütze ----
static RecordedFlightInfo mkfv(const Args &a, size_t i) { RecordedFlightInfo f; std::memset(&f, 0, sizeof f); f.internal.volkslogger = (uint8_t)std::stoul(a[i]); return f; }
static std::string badpath() { return "/nonexistent_dir_vlimi/x.igc"; }
static void c_nmea(const Args &a) {   // a[1]=v|i, a[2]=Zeile hex
  auto d = unhex(a[2]); std::string s(d.begin(), d.end());
  SPort p; NMEAInfo info; std::memset(&info, 0, sizeof info); info.Reset();
  info.clock = TimeStamp{FloatDuration{1.25}};
  bool r;
  if (a[1] == "v") { VolksloggerDevice dev(p, 9600); r = dev.ParseNMEA(s.c_str(), info); }
  else { IMIDevice dev(p); r = dev.ParseNMEA(s.c_str(), info); }
  uint64_t bits; double v = info.pressure_altitude; std::memcpy(&bits, &v, 8);
  I(r); I(info.pressure_altitude_available ? 1 : 0); U(bits); I(info.pressure_altitude_weak ? 1 : 0);
}
static void c_vdevlist(const Args &a) {
  runp(a, [&](SPort &p, SEnv &e) { VolksloggerDevice d(p, 9600); RecordedFlightList l; I(d.ReadFlightList(l, e)); dump_list_v(l); });
}
static void c_vdevdl(const Args &a) {   // a[3]=bulkrate, a[4]=Flugnummer, a[5]=Datei ok (1/0)
  runp(a, [&](SPort &p, SEnv &e) {
    VolksloggerDevice d(p, (unsigned)std::stoul(a[3])); auto f = mkfv(a, 4);
    std::string fn = a[5] == "1" ? tmpname() : badpath(); unlink(fn.c_str());
    try { I(d.DownloadFlight(f, Path(fn.c_str()), e)); } catch (...) { if (a[5] == "1") dl_out(); throw; }
    if (a[5] == "1") dl_out();
  });
}
static void c_vregdl(const Args &a) {   // a[3]=baud_rate, a[4]=bulk_baud_rate, a[5]=Flugnummer
  runp(a, [&](SPort &p, SEnv &e) {
    DeviceConfig cfg; cfg.Clear(); cfg.baud_rate = (unsigned)std::stoul(a[3]); cfg.bulk_baud_rate = (unsigned)std::stoul(a[4]);
    std::unique_ptr<Device> d(volkslogger_driver.CreateOnPort(cfg, p)); auto f = mkfv(a, 5);
    std::string fn = tmpname(); unlink(fn.c_str());
    try { I(d->DownloadFlight(f, Path(fn.c_str()), e)); } catch (...) { dl_out(); throw; }
    dl_out();
  });
}
static void c_vdevdecl(const Args &a) {   // a[3]=bulkrate, a[4]=Heimat ("-" oder namehex,lon,lat), ab a[5] wie mkdecl
  runp(a, [&](SPort &p, SEnv &e) {
    VolksloggerDevice d(p, (unsigned)std::stoul(a[3]));
    Declaration &dc = mkdecl(a, 5);
    if (a[4] == "-") I(d.Declare(dc, nullptr, e));
    else {
      auto f = split(a[4], ','); auto nm = unhex(f[0]);
      Waypoint wp(GeoPoint(Angle::Degrees(std::strtod(f[1].c_str(), nullptr)), Angle::Degrees(std::strtod(f[2].c_str(), nullptr))));
      wp.name.assign((const char *)nm.data(), nm.size());
      I(d.Declare(dc, &wp, e));
    }
  });
}

typedef void (*Fn)(const Args &);
static std::map<std::string, Fn> &table() {
  static std::map<std::string, Fn> t = {
    {"crc", c_crc}, {"crctab", c_crctab}, {"icrc", c_icrc}, {"imsg", c_imsg}, {"grec", c_grec},
    {"vlconv", c_vlconv}, {"vldir", c_vldir}, {"igcf", c_igcf}, {"w2s", c_w2s}, {"p2a", c_p2a},
    {"ihdr", c_ihdr}, {"ifix", c_ifix}, {"isig", c_isig}, {"isn", c_isn}, {"inames", c_inames},
    {"iang", c_iang}, {"idt", c_idt}, {"ictc", c_ictc}, {"iwp", c_iwp}, {"ioz", c_ioz},
    {"vwpt", c_vwpt}, {"vwptp", c_vwptp}, {"vdwpt", c_vdwpt}, {"vdwptp", c_vdwptp}, {"vroute", c_vroute}, {"vpilot", c_vpilot}, {"vdbb", c_vdbb},
    {"pfw", c_pfw}, {"pfws", c_pfws}, {"pwb", c_pwb}, {"prb", c_prb}, {"pff", c_pff}, {"pfr", c_pfr}, {"pwr", c_pwr}, {"pwar", c_pwar}, {"pexp", c_pexp}, {"pwfb", c_pwfb}, {"vreset", c_vreset}, {"vhand", c_vhand}, {"vconn", c_vconn}, {"vcf", c_vcf}, {"vcmd", c_vcmd}, {"vrst", c_vrst}, {"vsw", c_vsw}, {"vsw2", c_vsw2}, {"vack", c_vack}, {"vrb", c_vrb}, {"vwb", c_vwb}, {"vcrb", c_vcrb}, {"vcrbb", c_vcrbb}, {"vcrbb2", c_vcrbb2}, {"vcwb", c_vcwb}, {"vinfo", c_vinfo}, {"vrdb", c_vrdb}, {"vwdb", c_vwdb}, {"vflist", c_vflist}, {"vrf", c_vrf}, {"vall", c_vall}, {"isend", c_isend}, {"ircv", c_ircv}, {"isr", c_isr}, {"iflash", c_iflash}, {"iconn", c_iconn}, {"idis", c_idis}, {"idecl", c_idecl}, {"ilist", c_ilist}, {"idl", c_idl}, {"ibos", c_ibos}, {"idevlist", c_idevlist}, {"idevdl", c_idevdl}, {"idevdecl", c_idevdecl}, {"idevenable", c_idevenable}, {"vdevlist", c_vdevlist}, {"vdevdl", c_vdevdl}, {"vregdl", c_vregdl}, {"vdevdecl", c_vdevdecl}, {"nmea", c_nmea},
    {"cpad", c_cpad}, {"cpadup", c_cpadup}, {"cterm", c_cterm},
  };
  return t;
}

int main() {
  std::ios::sync_with_stdio(false);
  std::string line;
  while (std::getline(std::cin, line)) {
    out.clear();
    Args a;
    std::stringstream ss(line);
    std::string t;
    while (ss >> t) a.push_back(t);
    if (a.empty()) { std::cout << "\n"; continue; }
    auto it = table().find(a[0]);
    if (it == table().end()) { std::cout << "?\n"; continue; }
    try {
      it->second(a);
    } catch (const std::exception &e) {
      out += "EXC ";
    }
    std::cout << out << "\n";
  }
  return 0;
}
