// Referenz-Treiber fuer das Crate weather_core: liest "befehl arg ..." je Zeile, gibt Ergebnis als Hex/Dezimal aus.
// Ruft ausschliesslich die Original-Klassen aus src/Weather (METARParser, NOAAFormatter, NOAAStore, Rasp/RaspStyle,
// Rasp/RaspStore, Rasp/Configured) und src/Formatter (Units, UserUnits) auf.
// Textargumente sind Hex der Bytes ("-" = leer), Zahlen dezimal. Der Zip-Zugriff des RaspStore laeuft ueber
// ref/zip_stub/io/ZipArchive.hpp (Namensliste statt Datei, ersetzt NUR die Datenquelle).
#include "Weather/METAR.hpp"
#include "Weather/ParsedMETAR.hpp"
#include "Weather/TAF.hpp"
#include "Weather/METARParser.hpp"
#include "Weather/NOAAFormatter.hpp"
#include "Weather/NOAAStore.hpp"
#include "Weather/Rasp/RaspStyle.hpp"
#include "Weather/Rasp/RaspStore.hpp"
#include "Weather/Rasp/Configured.hpp"
#include "io/ZipArchive.hpp"
#include "util/StaticString.hxx"
#include "ui/canvas/Ramp.hpp"
#include "Terrain/RasterRenderer.hpp"
#include "Units/Units.hpp"
#include "Formatter/Units.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Units/Settings.hpp"
#include "LocalPath.hpp"
#include "system/Path.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cmath>
#include <iterator>
#include <string>
#include <vector>

using namespace std;

extern int stub_logerror_count;

static void D(double d){ if (std::isnan(d)) { printf("nan"); return; } uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static void HX(const string &s){ if (s.empty()) { printf("-"); return; } for (unsigned char c : s) printf("%02x", c); }
// Werte ueber 300 Bytes: Laenge + FNV-1a-64
static void HV(const string &s){
  if (s.size() <= 300) { HX(s); return; }
  uint64_t h = 1469598103934665603ULL; for (unsigned char c : s) { h ^= c; h *= 1099511628211ULL; }
  printf("L%zu:%016llx", s.size(), (unsigned long long)h);
}
static void SP(){ printf(" "); }
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static void PStr(const char *p){ if (p == nullptr) printf("N"); else HV(string(p)); }

static void DumpParsed(const ParsedMETAR &p){
  HX(string(p.icao_code.c_str())); SP();
  printf("%u %u %u ", (unsigned)p.day_of_month, (unsigned)p.hour, (unsigned)p.minute);
  printf("%d%d%d%d%d%d%d ", (int)p.name_available, (int)p.qnh_available, (int)p.wind_available,
         (int)p.temperatures_available, (int)p.visibility_available, (int)p.location_available, (int)p.cavok);
  HX(string(p.name.c_str())); SP();
  D(p.qnh.GetHectoPascal()); SP();
  D(p.wind.bearing.Native()); SP(); D(p.wind.norm); SP();
  D(p.temperature); SP(); D(p.dew_point); SP();
  printf("%u ", p.visibility);
  D(p.location.longitude.Native()); SP(); D(p.location.latitude.Native());
}

static void SetNames(const string &arg){
  zipstub_arch_names.clear();
  if (arg != "-") for (auto &s : split(arg, ',')) zipstub_arch_names.push_back(Txt(s));
}

static void DumpRasp(const RaspStore &r){
  printf("%u", r.GetItemCount());
  for (unsigned i = 0; i < r.GetItemCount(); ++i) {
    const auto &m = r.GetItemInfo(i);
    SP(); HX(string(m.name.c_str())); printf(":"); PStr(m.label); printf(":"); PStr(m.help); printf(":");
    for (unsigned k = 0; k < 24; ++k) {
      unsigned n = 0; for (unsigned b = 0; b < 4; ++b) if (m.times[4 * k + b]) n |= 1u << b;
      printf("%x", n);
    }
  }
}

int main(){
  string cmdline;
  int ch;
  while (true) {
    cmdline.clear();
    while ((ch = getchar()) != EOF && ch != '\n') cmdline.push_back((char)ch);
    if (ch == EOF && cmdline.empty()) break;
    vector<string> f = split(cmdline, ' ');
    if (f.empty() || f[0].empty()) continue;
    const string &c = f[0];
    printf("%s ", c.c_str());
    if (c == "metar") {
      // metar C D
      METAR m{}; m.Clear();
      m.content.assign(Txt(f[1])); m.decoded.assign(Txt(f[2]));
      ParsedMETAR p{};
      bool r = METARParser::Parse(m, p);
      printf("%d ", (int)r); DumpParsed(p);
    } else if (c == "fmt") {
      // fmt dist wind temp pres mavail pmode tavail C D T
      UnitSetting u; u.SetDefaults();
      u.distance_unit = (Unit)atoi(f[1].c_str()); u.wind_speed_unit = (Unit)atoi(f[2].c_str());
      u.temperature_unit = (Unit)atoi(f[3].c_str()); u.pressure_unit = (Unit)atoi(f[4].c_str());
      Units::SetConfig(u);
      NOAAStore::Item it{};
      it.metar_available = f[5] != "0";
      int pmode = atoi(f[6].c_str());
      it.taf_available = f[7] != "0";
      it.metar.content.assign(Txt(f[8])); it.metar.decoded.assign(Txt(f[9])); it.taf.content.assign(Txt(f[10]));
      if (pmode == 1) it.parsed_metar_available = METARParser::Parse(it.metar, it.parsed_metar);
      else if (pmode == 2) { METARParser::Parse(it.metar, it.parsed_metar); it.parsed_metar_available = true; }
      else if (pmode == 3) it.parsed_metar_available = true;
      std::string out;
      NOAAFormatter::Format(it, out);
      HV(out);
    } else if (c == "fmtd" || c == "fmts" || c == "fmtt" || c == "fmtp" || c == "fmtds") {
      // fmtd|fmts|fmtt|fmtp unit valuebits include arg ; fmtds unit valuebits include small_thr_bits prec_thr_bits
      UnitSetting u; u.SetDefaults(); Units::SetConfig(u);
      Unit un = (Unit)atoi(f[1].c_str()); double v = H(f[2]); bool inc = f[3] != "0";
      char buf[256]; memset(buf, 0, sizeof buf);
      if (c == "fmtd") FormatDistance(buf, v, un, inc, atoi(f[4].c_str()));
      else if (c == "fmts") FormatSpeed(buf, v, un, inc, f[4] != "0");
      else if (c == "fmtt") FormatTemperature(buf, v, un, inc);
      else if (c == "fmtp") FormatPressure(buf, AtmosphericPressure::HectoPascal(v), un, inc);
      else { Unit r = FormatDistanceSmart(buf, v, un, inc, H(f[4]), H(f[5])); printf("%d ", (int)r); }
      HX(string(buf));
    } else if (c == "store") {
      // store tok...: v:code a:code e:n
      NOAAStore st;
      for (size_t k = 1; k < f.size(); ++k) {
        vector<string> t = split(f[k], ':'); char ty = t[0][0]; string a = t.size() > 1 ? t[1] : string();
        if (ty == 'v') { string code = Txt(a); printf("v%d", (int)NOAAStore::IsValidCode(code.c_str())); }
        else if (ty == 'a') {
          string code = Txt(a);
          if (NOAAStore::IsValidCode(code.c_str())) { auto i = st.AddStation(code.c_str()); printf("a%d", (int)std::distance(st.begin(), i)); }
          else printf("x");
        } else if (ty == 'e') {
          unsigned n = strtoul(a.c_str(), nullptr, 10);
          if (n < st.Count()) { auto i = st.begin(); std::advance(i, n); st.erase(i); printf("e%u", n); } else printf("x");
        }
        SP();
      }
      printf("%u", st.Count());
      for (auto &i : st) { SP(); HX(string(i.GetCodeT())); printf(":%d%d%d", (int)i.metar_available, (int)i.parsed_metar_available, (int)i.taf_available); }
    } else if (c == "style") {
      // style i
      unsigned i = strtoul(f[1].c_str(), nullptr, 10);
      const RaspStyle &s = rasp_styles[i];
      PStr(s.name); printf(" %u %d ", s.height_scale, (int)s.do_water);
      for (unsigned k = 0; k < NUM_COLOR_RAMP_LEVELS; ++k)
        printf("%d:%u:%u:%u ", (int)s.color_ramp[k].h, (unsigned)s.color_ramp[k].color.Red(), (unsigned)s.color_ramp[k].color.Green(), (unsigned)s.color_ramp[k].color.Blue());
    } else if (c == "rasp") {
      // rasp P M names
      zipstub_arch_missing = f[2] != "0"; SetNames(f[3]); stub_logerror_count = 0;
      string p = Txt(f[1]);
      RaspStore r{AllocatedPath(Path(p.c_str()))};
      r.ScanAll();
      DumpRasp(r); printf(" log%d ", stub_logerror_count); HV(zipstub_arch_last);
      zipstub_arch_missing = false;
    } else if (c == "rasp2") {
      // rasp2 P names1 names2: zweiter Lauf mit fehlender Datei darf den Zustand nicht aendern
      zipstub_arch_missing = false; SetNames(f[2]); stub_logerror_count = 0;
      string p = Txt(f[1]);
      RaspStore r{AllocatedPath(Path(p.c_str()))};
      r.ScanAll();
      DumpRasp(r); SP();
      zipstub_arch_missing = true; SetNames(f[3]);
      r.ScanAll();
      DumpRasp(r); printf(" log%d", stub_logerror_count);
      zipstub_arch_missing = false;
    } else if (c == "rnear") {
      // rnear names item time
      zipstub_arch_missing = false; SetNames(f[1]);
      RaspStore r{AllocatedPath(Path("/x"))};
      r.ScanAll();
      if (r.GetItemCount() == 0) printf("0");
      else {
        unsigned item = strtoul(f[2].c_str(), nullptr, 10) % r.GetItemCount();
        unsigned t = strtoul(f[3].c_str(), nullptr, 10) % RaspStore::MAX_WEATHER_TIMES;
        printf("%u %u %u %d", r.GetItemCount(), item, t, 0); SP();
        printf("%u ", r.GetNearestTime(item, t));
        unsigned cnt = 0; unsigned sum = 0;
        r.ForEachTime(item, [&](BrokenTime bt){ ++cnt; sum = sum * 31 + bt.hour * 60 + bt.minute; });
        printf("%u %u", cnt, sum);
      }
    } else if (c == "tafclear") {
      // tafclear Y M D W h m s text: TAF::clear() setzt alle Zeitfelder und den Inhalt zurueck
      TAF t{};
      t.last_update.year = atoi(f[1].c_str()); t.last_update.month = atoi(f[2].c_str()); t.last_update.day = atoi(f[3].c_str());
      t.last_update.day_of_week = atoi(f[4].c_str()); t.last_update.hour = atoi(f[5].c_str());
      t.last_update.minute = atoi(f[6].c_str()); t.last_update.second = atoi(f[7].c_str());
      t.content.assign(Txt(f[8]));
      printf("%u ", (unsigned)t.content.length()); HV(string(t.content.c_str())); SP();
      t.clear();
      printf("%u %u %u %d %u %u %u %u ", (unsigned)t.last_update.year, (unsigned)t.last_update.month, (unsigned)t.last_update.day,
             (int)t.last_update.day_of_week, (unsigned)t.last_update.hour, (unsigned)t.last_update.minute, (unsigned)t.last_update.second,
             (unsigned)t.content.length());
      HV(string(t.content.c_str()));
    } else if (c == "sstr") {
      // sstr text: StaticString<8>::SetASCII (verwirft Bytes >= 0x80, kuerzt auf 7 Zeichen)
      StaticString<8> s8; s8.SetASCII(std::string_view{Txt(f[1])});
      printf("%u ", (unsigned)s8.length()); HX(string(s8.c_str()));
    } else if (c == "rtime") {
      unsigned idx = strtoul(f[1].c_str(), nullptr, 10);
      BrokenTime t = RaspStore::IndexToTime(idx);
      printf("%u %u %u", (unsigned)t.hour, (unsigned)t.minute, (unsigned)t.second);
    } else if (c == "rfile") {
      // rfile P idx
      string p = Txt(f[1]); unsigned idx = strtoul(f[2].c_str(), nullptr, 10);
      static char buf[8192];
      memset(buf, 'X', sizeof buf);
      bool r = RaspStore::WeatherFilename(buf, Path(p.c_str()), idx);
      printf("%d ", (int)r);
      if (r) HV(string(buf));
    }
    printf("\n");
  }
  return 0;
}
