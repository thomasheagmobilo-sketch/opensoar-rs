// Referenz-Treiber k27_input: ORIGINAL Input/InputEvents.cpp, InputEventsPage.cpp, InputEventsThermalAssistant.cpp, InputEventsTraffic.cpp
// (zusammen mit InputParser/InputConfig/InputKeys/InputLookup/InputDefaults/InputQueue/MenuData aus k21). Oberflaeche (Fenster, Lua, Dialoge,
// Karte) und alle uebrigen Ereignisfunktionen sind Aufzeichnungs-Attrappen (ref/k27_in_stub, ref/k21_gen/event_rec.inc); das Protokoll steht in k27_log.
// Befehle (Text hex, "-" = leer):
//   reset | host <run> <pan> <map> <openok> <traffic> <luak> <luag> <luan> <luac> <luaig> | stopon <hex> | enqon <hex> <gce>
//   rf <hex|-|nofile> | mode <i> | moden <hex> | flavour <hex|nul> | isflavour <hex|nul> | isdef | modeid
//   key <code> | kname <hex> | pkey <mode> <code> | gest <hex> | isgest <hex> | proc <ev> | nmea <id> | gce <id> | enn <id> | eng <id>
//   timer | showmenu | hidemenu | getmenu <hex> | fmi <mode> <overlay> <ev>
#include <list>
#include <forward_list>
#include <string>
#include <string_view>
#include <memory>
#include <functional>
#include <chrono>
#include <deque>
#include <vector>
#include <exception>
#include <stdexcept>
#include <cstdint>
#include <cstdio>
#include <cstdarg>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <span>
#include <mutex>
#include <fmt/format.h>
#ifndef ANDROID
#ifndef USE_POLL_EVENT
#define USE_POLL_EVENT
#endif
#endif
#include "Input/InputEvents.hpp"
#include "Input/InputConfig.hpp"
#include "io/Reader.hxx"
#include "LogFile.hpp"
#include "k27_rec.hpp"
#include "Interface.hpp"
#include "Protection.hpp"

using namespace std;

static string g_log;
void LogString(std::string_view s) noexcept { g_log.append(s); g_log += '\n'; }
void LogFormat(const char *f, ...) noexcept {
  char b[4096]; va_list a; va_start(a, f); vsnprintf(b, sizeof(b) - 1, f, a); va_end(a); LogString(b);
}
void LogVFmt(fmt::string_view f, fmt::format_args a) noexcept {
  fmt::memory_buffer buffer; fmt::vformat_to(std::back_inserter(buffer), f, a); LogString({buffer.data(), buffer.size()});
}

std::string k27_log;
bool global_running = true;
bool k27_panning, k27_map_active, k27_open_ok, k27_has_traffic;
bool k27_lua_key, k27_lua_gesture, k27_lua_nmea, k27_lua_gce, k27_lua_isgesture;
std::string k27_file; bool k27_file_present;
GlueMapWindow k27_map; TrafficWidget k27_tw;
static MainWindow k27_mw;
MainWindow *CommonInterface::main_window = &k27_mw;
bool InMainThread() { return true; }
static string k27_stop_on, k27_enq_on; static int k27_enq_gce = -1;
static void k27_event(const char *name, const char *m) {
  k27_rec(name, m ? m : "<null>");
  if (!k27_stop_on.empty() && k27_stop_on == name) global_running = false;
  if (!k27_enq_on.empty() && k27_enq_on == name) InputEvents::processGlideComputer(k27_enq_gce);
}
#include "event_rec.inc"

#include "Menu/MenuData.cpp"
#include "io/BufferedReader.cxx"
#include "io/StringConverter.cpp"
#include "Input/InputKeys.cpp"
#include "Input/InputConfig.cpp"
#include "util/StringAPI.hxx"
static inline bool StringIsEqualNullSafe(const char *a, const char *b) noexcept { return b != nullptr && strcmp(a, b) == 0; }
#define StringIsEqual(a, b) StringIsEqualNullSafe(a, b)
#include "Input/InputLookup.cpp"
#undef StringIsEqual
#include "Input/InputDefaults.cpp"
#include "Input/InputParser.cpp"
#include "Input/InputQueue.cpp"
#include "Input/InputEvents.cpp"
#include "Input/InputEventsPage.cpp"
#include "Input/InputEventsThermalAssistant.cpp"
#include "Input/InputEventsTraffic.cpp"

static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}

int main() {
  void (*volatile read_fn)() = &InputEvents::readFile;
  void (*volatile timer_fn)() = &InputEvents::ProcessTimer;
  string line;
  while (getline(cin, line)) {
    vector<string> t; { size_t p = 0; while (p <= line.size()) { size_t q = line.find(' ', p); if (q == string::npos) q = line.size(); t.push_back(line.substr(p, q - p)); p = q + 1; } }
    const string &op = t[0];
    auto num = [&](size_t i) { return (unsigned)strtoul(t[i].c_str(), nullptr, 10); };
    k27_log.clear();
    const unsigned nmodes = (unsigned)input_config.modes.size();
    if (op == "reset") {
      global_running = true; k27_panning = k27_map_active = k27_open_ok = k27_has_traffic = false;
      k27_lua_key = k27_lua_gesture = k27_lua_nmea = k27_lua_gce = k27_lua_isgesture = false;
      k27_file.clear(); k27_file_present = false; k27_stop_on.clear(); k27_enq_on.clear(); k27_enq_gce = -1;
      InputEvents::setMode(InputEvents::MODE_DEFAULT); InputEvents::SetFlavour(nullptr);
      printf("R");
    } else if (op == "host") {
      global_running = num(1); k27_panning = num(2); k27_map_active = num(3); k27_open_ok = num(4); k27_has_traffic = num(5);
      k27_lua_key = num(6); k27_lua_gesture = num(7); k27_lua_nmea = num(8); k27_lua_gce = num(9); k27_lua_isgesture = num(10);
      printf("H");
    } else if (op == "stopon") { k27_stop_on = Txt(t[1]); printf("SO");
    } else if (op == "enqon") { k27_enq_on = Txt(t[1]); k27_enq_gce = (int)num(2); printf("EO");
    } else if (op == "rf") {
      k27_file_present = t[1] != "nofile"; k27_file = k27_file_present ? Txt(t[1]) : string(); g_log.clear();
      bool ok = true;
      try { read_fn(); } catch (const std::exception &) { ok = false; }
      printf("RF %s %zu %zu ", ok ? "ok" : "exc", input_config.modes.size(), input_config.events.size()); HX(g_log);
    } else if (op == "mode") {
      if (num(1) < nmodes) { InputEvents::setMode((InputEvents::Mode)num(1)); printf("M"); } else printf("skip");
    } else if (op == "moden") { InputEvents::setMode(Txt(t[1]).c_str()); printf("MN");
    } else if (op == "flavour") { static string store; store = Txt(t[1]); InputEvents::SetFlavour(t[1] == "nul" ? nullptr : store.c_str()); printf("F");
    } else if (op == "isflavour") { string f = Txt(t[1]); printf("IF %d", (int)InputEvents::IsFlavour(t[1] == "nul" ? nullptr : f.c_str()));
    } else if (op == "isdef") printf("ID %d", (int)InputEvents::IsDefault());
    else if (op == "modeid") printf("MI %d", (int)InputEvents::getModeID());
    else if (op == "key") printf("K %d", (int)InputEvents::processKey(num(1)));
    else if (op == "kname") printf("KN %d", (int)InputEvents::processKey(ParseKeyCode(Txt(t[1]).c_str())));
    else if (op == "pkey") { if (num(1) < nmodes) printf("PK %d", (int)InputEvents::ProcessKey((InputEvents::Mode)num(1), num(2))); else printf("skip"); }
    else if (op == "gest") printf("G %d", (int)InputEvents::processGesture(Txt(t[1]).c_str()));
    else if (op == "isgest") printf("IG %d", (int)InputEvents::IsGesture(Txt(t[1]).c_str()));
    else if (op == "proc") { unsigned e = num(1); if (e != 0 && e < input_config.events.size()) { InputEvents::ProcessEvent(e); printf("PE"); } else printf("skip"); }
    else if (op == "nmea") printf("N %d", (int)InputEvents::processNmea_real(num(1)));
    else if (op == "gce") printf("C %d", (int)InputEvents::processGlideComputer_real(num(1)));
    else if (op == "enn") printf("EN %d", (int)InputEvents::processNmea(num(1)));
    else if (op == "eng") printf("EG %d", (int)InputEvents::processGlideComputer(num(1)));
    else if (op == "timer") { timer_fn(); printf("T"); }
    else if (op == "showmenu") { InputEvents::ShowMenu(); printf("SM"); }
    else if (op == "hidemenu") { InputEvents::HideMenu(); printf("HM"); }
    else if (op == "getmenu") { Menu *m = InputEvents::GetMenu(Txt(t[1]).c_str()); printf("GM %d", m ? (int)(m - &input_config.menus[0]) : -1); }
    else if (op == "procall") { printf("PA"); for (unsigned e = 1; e < input_config.events.size(); ++e) InputEvents::ProcessEvent(e); }
    else if (op == "fmiall") { printf("FA"); for (unsigned m = 0; m < nmodes; ++m) for (unsigned o = 0; o < nmodes; ++o) for (unsigned e = 0; e < input_config.events.size(); ++e) { int v = FindMenuItemByEvent((InputEvents::Mode)m, (InputEvents::Mode)o, e); if (v >= 0) printf(" %u:%u:%u=%d", m, o, e, v); } }
    else if (op == "fmi") { if (num(1) < nmodes && num(2) < nmodes) printf("FM %d", FindMenuItemByEvent((InputEvents::Mode)num(1), (InputEvents::Mode)num(2), num(3))); else printf("skip"); }
    else printf("BAD");
    printf(" | %u %u %d |", (unsigned)InputEvents::current_mode, (unsigned)InputEvents::overlay_mode, InputEvents::flavour != nullptr ? 1 : 0);
    for (unsigned i = 0; i < MAX_GCE_QUEUE; i++) printf(" %d", GCE_Queue[i]);
    printf(" |");
    for (unsigned i = 0; i < MAX_NMEA_QUEUE; i++) printf(" %d", NMEA_Queue[i]);
    printf(" | "); HX(k27_log);
    printf("\n");
  }
  return 0;
}
