// Referenz-Treiber k21_input: ORIGINAL Input/InputParser.cpp, InputConfig.cpp, InputKeys.cpp, InputLookup.cpp, InputDefaults.cpp,
// Menu/MenuData.cpp, io/BufferedReader.cxx, io/StringConverter.cpp. Der Zustand (eine InputConfig) lebt ueber alle Zeilen.
// Befehle (Text hex, "-" = leer): reset | defs | parse <hex> | key <modus> <code> | kn <hex> | fe <hex> | fg <hex> | fn <hex> |
//   lm <hex> | mm <hex> | am <hex> | mi <modus> <ort> | fbe <modus> <ereignis> | ae <ereignis> <hex> <next> | ak <modus> <code> <ev> | am2 <modus> <ort> <hex> <ev> | dump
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

using namespace std;

static string g_log;
void LogString(std::string_view s) noexcept { g_log.append(s); g_log += '\n'; }
void LogFormat(const char *f, ...) noexcept {
  char b[4096]; va_list a; va_start(a, f); vsnprintf(b, sizeof(b) - 1, f, a); va_end(a); LogString(b);
}
void LogVFmt(fmt::string_view f, fmt::format_args a) noexcept {
  fmt::memory_buffer buffer; fmt::vformat_to(std::back_inserter(buffer), f, a); LogString({buffer.data(), buffer.size()});
}

#include "event_stubs.inc"
#include "Menu/MenuData.cpp"
#include "io/BufferedReader.cxx"
#include "io/StringConverter.cpp"
#include "Input/InputKeys.cpp"
#include "Input/InputConfig.cpp"
// findNE() laeuft im Original ueber NE_COUNT=132 Plaetze bei 131 Namen (letzter Eintrag nullptr): ein unbekannter Name ergibt
// strcmp(data, NULL) = Absturz. Nur hier (nicht in den Quellen) wird der Vergleich mit NULL zu "ungleich", damit der Treiber weiterlaeuft
// (Rust: -1). Siehe berichte/k21.md.
#include "util/StringAPI.hxx"
static inline bool StringIsEqualNullSafe(const char *a, const char *b) noexcept { return b != nullptr && strcmp(a, b) == 0; }
#define StringIsEqual(a, b) StringIsEqualNullSafe(a, b)
#include "Input/InputLookup.cpp"
#undef StringIsEqual
#include "Input/InputDefaults.cpp"
#include "Input/InputParser.cpp"

static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
class MemReader final : public Reader {
  const string &d; size_t pos = 0;
public:
  explicit MemReader(const string &_d) : d(_d) {}
  size_t Read(std::span<std::byte> dest) override {
    size_t n = min(dest.size(), d.size() - pos);
    memcpy(dest.data(), d.data() + pos, n); pos += n; return n;
  }
};

static int EvIndex(pt2Event e) {
  if (e == nullptr) return -1;
  for (unsigned i = 0; Text2Event[i].text != nullptr; ++i) if (Text2Event[i].event == e) return (int)i;
  return -2;
}

static void Dump(const InputConfig &c) {
  printf("M%zu", (size_t)c.modes.size());
  for (size_t i = 0; i < c.modes.size(); i++) { printf(" "); HX(string(c.modes[i].c_str())); }
  printf(" E%zu", (size_t)c.events.size());
  for (size_t i = 0; i < c.events.size(); i++) {
    printf(" %d:", EvIndex(c.events[i].event)); HX(c.events[i].misc ? string(c.events[i].misc) : string()); printf(":%u", c.events[i].next);
  }
  printf(" K");
  for (unsigned m = 0; m < InputConfig::MAX_MODE; m++) for (unsigned k = 0; k < InputConfig::MAX_KEY; k++)
    if (c.Key2Event[m][k]) printf(" %u.%u=%u", m, k, (unsigned)c.Key2Event[m][k]);
  printf(" G");
  auto vis = [](const char *k, unsigned v) { printf(" "); HX(string(k)); printf("=%u", v); };
  c.Gesture2Event.VisitAllPairs(vis);
  printf(" C");
  for (unsigned i = 0; i < c.GC2Event.size(); i++) if (c.GC2Event[i]) printf(" %u=%d", i, (int)c.GC2Event[i]);
  printf(" N");
  for (unsigned i = 0; i < c.N2Event.size(); i++) if (c.N2Event[i]) printf(" %u=%d", i, (int)c.N2Event[i]);
  printf(" L");
  for (unsigned m = 0; m < InputConfig::MAX_MODE; m++) for (unsigned l = 0; l < Menu::MAX_ITEMS; l++) {
    const MenuItem &it = c.menus[m][l];
    if (it.label != nullptr || it.event != 0) {
      printf(" %u.%u=", m, l); if (it.label) HX(string(it.label)); else printf("N"); printf(":%u", it.event);
    }
  }
}

static InputConfig *g_cfg;
static InputConfig *(*volatile get_cfg)() = []() { return g_cfg; };

int main() {
  g_cfg = new InputConfig();
  memset((void *)g_cfg, 0, sizeof(InputConfig));
  g_cfg = new (g_cfg) InputConfig();   // Konstruktor nach dem Nullen: gleicher Anfangszustand wie bei Rust
  g_cfg->SetDefaults();
  void (*volatile parse_fn)(InputConfig &, BufferedReader &) = &ParseInputFile;
  void (*volatile defaults_fn)(InputConfig &) = &InputEvents::LoadDefaults;
  string line;
  while (getline(cin, line)) {
    vector<string> t; { size_t p = 0; while (p <= line.size()) { size_t q = line.find(' ', p); if (q == string::npos) q = line.size(); t.push_back(line.substr(p, q - p)); p = q + 1; } }
    InputConfig &c = *get_cfg();
    const string &op = t[0];
    auto num = [&](size_t i) { return (unsigned)strtoul(t[i].c_str(), nullptr, 10); };
    if (op == "reset") { c.SetDefaults(); printf("R"); }
    else if (op == "defs") { defaults_fn(c); printf("D"); }
    else if (op == "parse") {
      string d = Txt(t[1]); MemReader mr(d); BufferedReader br(mr); g_log.clear();
      bool ok = true;
      try { parse_fn(c, br); } catch (const std::exception &) { ok = false; }
      printf(ok ? "P ok " : "P exc "); HX(g_log); printf(" "); Dump(c);
    }
    else if (op == "key") printf("K %u", c.GetKeyEvent(num(1), num(2)));
    else if (op == "kn") printf("N %u", ParseKeyCode(Txt(t[1]).c_str()));
    else if (op == "fe") printf("FE %d", EvIndex(InputEvents::findEvent(Txt(t[1]))));
    else if (op == "fg") printf("FG %d", InputEvents::findGCE(Txt(t[1]).c_str()));
    else if (op == "fn") printf("FN %d", InputEvents::findNE(Txt(t[1]).c_str()));
    else if (op == "lm") printf("LM %d", c.LookupMode(Txt(t[1])));
    else if (op == "mm") printf("MM %d", c.MakeMode(Txt(t[1])));
    else if (op == "am") printf("AM %d", c.AppendMode(Txt(t[1])));
    else if (op == "ae") { string m = Txt(t[2]); char *dup = strdup(m.c_str()); printf("AE %zu", c.AppendEvent(Text2Event[num(1)].event, dup, num(3))); }
    else if (op == "ak") { c.SetKeyEvent(num(1), num(2), num(3)); printf("AK"); }
    else if (op == "ad") { string l = Txt(t[3]); c.AppendMenu(num(1), strdup(l.c_str()), num(2), num(4)); printf("AD"); }
    else if (op == "mi") { const MenuItem &it = c.GetMenuItem(num(1), num(2)); printf("MI "); if (it.label) HX(string(it.label)); else printf("N"); printf(" %u %d %d", it.event, (int)it.IsDefined(), (int)it.IsDynamic()); }
    else if (op == "fbe") printf("FB %d", c.menus[num(1)].FindByEvent(num(2)));
    else if (op == "dump") Dump(c);
    else printf("BAD");
    printf("\n");
  }
  return 0;
}
