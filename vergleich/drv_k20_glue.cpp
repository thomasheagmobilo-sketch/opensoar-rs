// Referenz-Treiber (Welle k20, Modul k20_glue): ruft ParseAirspaceFile (OpenAir + TNP),
// ActiveAirspacePredicate und AirspaceVisibility der Originale auf. Zeilenprotokoll siehe
// luftraumleser/src/bin/drv_k2c_luftraum.rs (file / vis / rd). Textargumente Hex der Bytes ("-" = leer).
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
#include <cstring>
#include <cstdlib>
#include <iostream>
#include "Airspace/AirspaceParser.hpp"
#include "Airspace/ActivePredicate.hpp"
#include "Airspace/AirspaceVisibility.hpp"
#include "Airspace/AirspaceComputerSettings.hpp"
#include "Renderer/AirspaceRendererSettings.hpp"
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AbstractAirspace.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspaceAltitude.hpp"
#include "Engine/Airspace/AirspaceActivity.hpp"
#include "RadioFrequency.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "io/BufferedReader.hxx"
#include "io/Reader.hxx"
#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"

using namespace std;

// Die CommitError des abschliessenden temp_area.Commit() entweicht (keine std::exception); gleicher Name wie im Original.
struct TempAirspace { struct CommitError { const char *msg; }; };

static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static void D(double d){ uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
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

static void Alt(const AirspaceAltitude &a){
  D(a.altitude); printf(","); D(a.flight_level); printf(","); D(a.altitude_above_terrain); printf(",%d", (int)a.reference);
}
static void GP(const GeoPoint &p){ D(p.longitude.Native()); printf(","); D(p.latitude.Native()); }

// Der Rust-Luftraum haelt den Namen als String: ungueltiges UTF-8 wird dort zu U+FFFD (EF BF BD). Fuer den Vergleich
// wird so ein Name (ungueltig oder mit EF BF BD) als "!" ausgegeben; die Namensbytes selbst prueft k2c_luftraum.
static bool ValidUtf8(const string &s){
  size_t i = 0, n = s.size();
  while (i < n) {
    unsigned char c = s[i]; size_t l; unsigned cp;
    if (c < 0x80) { i++; continue; }
    else if (c >= 0xC2 && c <= 0xDF) { l = 2; cp = c & 0x1F; }
    else if (c >= 0xE0 && c <= 0xEF) { l = 3; cp = c & 0x0F; }
    else if (c >= 0xF0 && c <= 0xF4) { l = 4; cp = c & 0x07; }
    else return false;
    if (i + l > n) return false;
    for (size_t k = 1; k < l; k++) { unsigned char d = s[i + k]; if ((d & 0xC0) != 0x80) return false; cp = (cp << 6) | (d & 0x3F); }
    if ((l == 3 && cp < 0x800) || (l == 4 && (cp < 0x10000 || cp > 0x10FFFF)) || (cp >= 0xD800 && cp <= 0xDFFF)) return false;
    i += l;
  }
  return true;
}
static void NameOut(const string &s){
  if (!ValidUtf8(s) || s.find("\xef\xbf\xbd") != string::npos) { printf("!"); return; }
  HX(s);
}

static void Dump(const AbstractAirspace &a){
  printf(" [%d %d ", (int)a.GetClass(), (int)a.GetType()); NameOut(string(a.GetName())); printf(" ");
  Alt(a.GetBase()); printf(" "); Alt(a.GetTop()); printf(" %u ", a.GetRadioFrequency().IsDefined() ? (unsigned)a.GetRadioFrequency().GetKiloHertz() : 0u);
  for (int day = 0; day < 7; day++) printf("%c", a.days_of_operation.Matches(AirspaceActivity((int8_t)day)) ? '1' : '0');
  if (a.GetShape() == AbstractAirspace::Shape::CIRCLE) {
    const AirspaceCircle &c = static_cast<const AirspaceCircle &>(a);
    printf(" C "); GP(c.GetCenter()); printf(" "); D(c.GetRadius());
  } else {
    const auto &pts = a.GetPoints();
    printf(" P %zu", pts.size());
    for (const auto &p : pts) { printf(" "); GP(p.GetLocation()); }
  }
  printf("]");
}


// Nachbildung von ReadAirspace (Airspace/AirspaceGlue.cpp) ohne Profil/Dateien/Archiv: gleiche Reihenfolge,
// gleiches ODER der Erfolge, gleiches Optimise/SetFlightLevels bzw. Clear; die echte ParseAirspaceFile(Airspaces&, BufferedReader&).
// Quelle: "N" fehlt, "!" unlesbar, "-" leerer Text, sonst Hex der Bytes.
static string Outcome(Airspaces &as_, const string &tok, bool &ok){
  if (tok == "N") return "-";
  if (tok == "!") return "U";
  string bytes = Txt(tok);
  MemReader mr(bytes); BufferedReader br(mr);
  string res;
  try {
    ParseAirspaceFile(as_, br);
    ok = true; return "ok";
  } catch (const TempAirspace::CommitError &e) {
    return string("EF:") + [&]{ string h; char b[4]; for (unsigned char c : string(e.msg)) { snprintf(b, sizeof b, "%02x", c); h += b; } return h.empty() ? string("-") : h; }() + ":-";
  } catch (const exception &e) {
    string outer = e.what(); string nested = "-"; bool has = false;
    try { rethrow_if_nested(e); } catch (const exception &n) { nested = n.what(); has = true; } catch (...) {}
    const char *tag = outer.rfind("Error in airspace at line", 0) == 0 ? "EC" : outer == "Unknown airspace filetype" ? "EU" : "EL";
    auto hx = [](const string &s){ if (s.empty()) return string("-"); string h; char b[4]; for (unsigned char c : s) { snprintf(b, sizeof b, "%02x", c); h += b; } return h; };
    return string(tag) + ":" + hx(outer) + ":" + (has ? hx(nested) : string("-"));
  }
}

static void Glue(const vector<string> &t){
  Airspaces as_;
  int rounds = atoi(t[1].c_str());
  size_t k = 2;
  for (int r = 0; r < rounds; r++) {
    double press = H(t[k++]);
    bool ok = false;
    string o[3];
    for (int i = 0; i < 3; i++) o[i] = Outcome(as_, t[k++], ok);
    if (ok) { as_.Optimise(); as_.SetFlightLevels(AtmosphericPressure::HectoPascal(press)); }
    else as_.Clear();
    printf("%sOK=%d S=%s,%s,%s SZ=%u E=%d", r ? " | " : "", (int)ok, o[0].c_str(), o[1].c_str(), o[2].c_str(), as_.GetSize(), (int)as_.IsEmpty());
    size_t n = 0; for (const auto &i : as_.QueryAll()) { (void)i; n++; }
    printf(" N=%zu", n);
    for (const auto &i : as_.QueryAll()) Dump(i.GetAirspace());
  }
}

int main() {
  string line;
  while (getline(cin, line)) {
    if (line.empty()) { printf("\n"); continue; }
    vector<string> t = split(line, ' ');
    if (t[0] == "glue") Glue(t);
    else printf("?");
    printf("\n");
  }
}
