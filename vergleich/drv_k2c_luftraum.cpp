// Referenz-Treiber fuer das Crate luftraumleser (Modul k2c_luftraum): ruft ParseAirspaceFile (OpenAir + TNP),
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

static void Dump(const AbstractAirspace &a){
  printf(" [%d %d ", (int)a.GetClass(), (int)a.GetType()); HX(string(a.GetName())); printf(" ");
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

static void File(const string &bytes){
  Airspaces airspaces;
  MemReader mr(bytes); BufferedReader br(mr);
  try {
    ParseAirspaceFile(airspaces, br);
    printf("OK - -");
  } catch (const TempAirspace::CommitError &e) {
    printf("ERRF "); HX(string(e.msg)); printf(" -");
  } catch (const exception &e) {
    string outer = e.what(); string nested = "-"; bool has = false;
    try { rethrow_if_nested(e); } catch (const exception &n) { nested = n.what(); has = true; } catch (...) {}
    if (outer.rfind("Error in airspace at line", 0) == 0) printf("ERRC ");
    else if (outer == "Unknown airspace filetype") printf("ERRU ");
    else printf("ERRL ");
    HX(outer); printf(" "); if (has) HX(nested); else printf("-");
  }
  printf(" N=%zu", airspaces.tmp_as.size());
  for (const auto &p : airspaces.tmp_as) Dump(*p);
}

static void Vis(const vector<string> &t){
  auto n = [&](size_t i){ return strtoll(t[i].c_str(), nullptr, 10); };
  AirspaceAltitude base, top;
  base.altitude = H(t[3]); base.flight_level = H(t[4]); base.altitude_above_terrain = H(t[5]); base.reference = (AltitudeReference)n(6);
  top.altitude = H(t[7]); top.flight_level = H(t[8]); top.altitude_above_terrain = H(t[9]); top.reference = (AltitudeReference)n(10);
  AirspaceRendererSettings rs{};
  rs.altitude_mode = (AirspaceDisplayMode)n(11); rs.clip_altitude = (unsigned)n(12);
  for (size_t i = 0; i < t[16].size() && i < AIRSPACECLASSCOUNT; i++) rs.classes[i].display = t[16][i] == '1';
  AirspaceComputerSettings cs{};
  cs.warnings.altitude_warning_margin = (unsigned)n(13);
  AltitudeState st{}; st.altitude = H(t[14]); st.altitude_agl = H(t[15]);
  AirspaceCircle a(GeoPoint(Angle::Degrees(0), Angle::Degrees(0)), 1000.0);
  a.SetProperties(string(), (AirspaceClass)n(1), (AirspaceClass)n(2), base, top);
  bool tv = IsAirspaceTypeVisible(a, rs);
  bool av = IsAirspaceAltitudeVisible(a, st, cs, rs);
  bool v = AirspaceVisibility(cs, rs, st)(a);
  bool act = ActiveAirspacePredicate(nullptr)(a);
  printf("%d %d %d %d", (int)tv, (int)av, (int)v, (int)act);
}

int main() {
  string line;
  while (getline(cin, line)) {
    if (line.empty()) { printf("\n"); continue; }
    vector<string> t = split(line, ' ');
    if (t[0] == "file") File(Txt(t[1]));
    else if (t[0] == "vis") Vis(t);
    else if (t[0] == "rd") { RadioFrequency f = RadioFrequency::Parse(Txt(t[1])); printf("%u", f.IsDefined() ? (unsigned)f.GetKiloHertz() : 0u); }
    else printf("?");
    printf("\n");
  }
}
