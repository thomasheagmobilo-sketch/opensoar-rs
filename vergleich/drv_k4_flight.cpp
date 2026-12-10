// Referenz-Treiber fuer fluglogger (FlightLogger, FlightParser, NMEALogger, LoggerFRecord, IGCFilenameFormatter, LoggerSettings,
// UI-freie Teile von ExternalLogger). Jede Eingabezeile = ein Szenario (Befehle durch Leerzeichen, Felder durch ':') in frischem Ordner.
// Ausgabe je Szenario genau eine Zeile. Ruft die Original-Klassen aus src/Logger und src/Formatter auf.
// ExternalLogger.cpp haengt an Dialogen/Geraeten und ist nicht linkbar: ReadIGCMetaData und GetFlightNumber stehen hier WORTGLEICH
// (ExternalLogger.cpp Zeile 174-189 bzw. 191-207, jeweils ohne `static`) und rufen die Original-Parser auf; die Listenzeile ist Zeile 214-217.
#include "Logger/FlightLogger.hpp"
#include "Logger/FlightParser.hpp"
#include "Logger/NMEALogger.hpp"
#include "Logger/LoggerFRecord.hpp"
#include "Logger/Settings.hpp"
#include "Formatter/IGCFilenameFormatter.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "FlightInfo.hpp"
#include "Device/RecordedFlight.hpp"
#include "IGC/IGCParser.hpp"
#include "IGC/IGCHeader.hpp"
#include "io/FileLineReader.hpp"
#include "LocalPath.hpp"
#include "util/StaticString.hxx"
#include "system/Path.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <ctime>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <algorithm>
#include <dirent.h>
#include <unistd.h>
#include <sys/stat.h>
using namespace std;

static const char *TmpDir() { const char *t = getenv("OSRS_TMP"); if (!(t && *t)) t = getenv("TMPDIR"); return (t && *t) ? t : "/tmp"; }
static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static string Txt(const string &s){
  if (s == "-") return string();
  string r; for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static string HXs(const string &s){ if (s.empty()) return "-"; char b[3]; string r; for (unsigned char c : s) { snprintf(b, 3, "%02x", c); r += b; } return r; }
static vector<string> split(const string &s, char sep){
  vector<string> v; string cur; for (char c : s) { if (c == sep) { v.push_back(cur); cur.clear(); } else cur.push_back(c); }
  v.push_back(cur); return v;
}
static void SetV(Validity &v, const string &on){ if (on != "0") v.Update(TimeStamp{FloatDuration{1}}); else v.Clear(); }
static string ReadFile(const string &p){ ifstream in(p, ios::binary); stringstream ss; ss << in.rdbuf(); return ss.str(); }
static string FM(const char *fmt, long long a, long long b = 0, long long c = 0){ char buf[160]; snprintf(buf, sizeof buf, fmt, a, b, c); return buf; }
static string Today(){ time_t t = time(nullptr); struct tm g; gmtime_r(&t, &g); char b[16]; snprintf(b, 16, "%04d-%02d-%02d", g.tm_year + 1900, g.tm_mon + 1, g.tm_mday); return b; }

/* --- ExternalLogger.cpp, wortgleich (ohne static) --- */
void
ReadIGCMetaData(Path path, IGCHeader &header, BrokenDate &date)
try {
  strcpy(header.manufacturer, "XXX");
  strcpy(header.id, "000");
  header.flight = 0;

  FileLineReaderA reader(path);

  char *line = reader.ReadLine();
  if (line != nullptr)
    IGCParseHeader(line, header);

  line = reader.ReadLine();
  if (line == nullptr || !IGCParseDateRecord(line, date))
    date = BrokenDate::TodayUTC();
} catch (...) {
  date = BrokenDate::TodayUTC();
}

unsigned
GetFlightNumber(const RecordedFlightList &flight_list,
                const RecordedFlightInfo &flight)
{
  unsigned flight_number = 1;
  for (auto it = flight_list.begin(), end = flight_list.end(); it != end; ++it) {
    const RecordedFlightInfo &_flight = *it;
    if (flight.date == _flight.date &&
        flight.start_time > _flight.start_time)
      flight_number++;
  }
  return flight_number;
}

static string D3(const BrokenDate &d){ return FM("%lld.%lld.%lld", d.year, d.month, d.day); }
static string T3(const BrokenTime &t){ return FM("%lld:%lld:%lld", t.hour, t.minute, t.second); }

int main(){
  string line;
  const string today = Today();
  while (getline(cin, line)) {
    char tmpl[512]; snprintf(tmpl, sizeof tmpl, "%s/k4f_XXXXXX", TmpDir());
    if (!mkdtemp(tmpl)) { puts("TMPFEHLER"); continue; }
    string dir = tmpl; SetSingleDataPath(Path(dir.c_str()));
    string logs = dir + "/logs", flog = dir + "/flug.log";
    string out;
    {
      FlightLogger fl; fl.SetPath(Path(flog.c_str()));
      NMEALogger nl;
      LoggerFRecord fr;
      RecordedFlightList list;
      for (const string &tok : split(line, ' ')) {
        if (tok.empty()) continue;
        vector<string> f = split(tok, ':'); const string &op = f[0];
        if (op == "tick") {
          MoreData basic; basic.Reset(); DerivedInfo calc; calc.Reset();
          basic.gps.replay = f[1] != "0"; basic.gps.simulator = f[2] != "0";
          SetV(basic.time_available, f[3]);
          basic.date_time_utc = BrokenDateTime(stoul(f[4]), stoul(f[5]), stoul(f[6]), stoul(f[7]), stoul(f[8]), stoul(f[9]));
          basic.time = TimeStamp{FloatDuration{H(f[10])}};
          calc.flight.flying = f[11] != "0"; calc.flight.on_ground = f[12] != "0";
          fl.Tick(basic, calc);
        } else if (op == "flreset") fl.Reset();
        else if (op == "badpath") fl.SetPath(Path((dir + "/nodir/flug.log").c_str()));
        else if (op == "seed") { ofstream(flog, ios::binary | ios::app) << Txt(f[1]); }
        else if (op == "block") { ofstream(logs, ios::binary) << "x"; }   // regulaere Datei statt Ordner "logs": Anlegen schlaegt fehl
        else if (op == "nenable") { nl.Enable(); out += "e "; }
        else if (op == "ntoggle") { nl.ToggleEnabled(); }
        else if (op == "nlog") { nl.Log(Txt(f[1]).c_str()); }
        else if (op == "name") {
          char b1[128], b2[128]; BrokenDate d(stoul(f[1]), stoul(f[2]), stoul(f[3]));
          string id = Txt(f[5]), mf = Txt(f[6]); unsigned n = stoul(f[7]);
          FormatIGCFilename(b1, d, (char)stoul(f[4]), id.c_str(), n);
          FormatIGCFilenameLong(b2, d, mf.c_str(), id.c_str(), n);
          out += string("name ") + HXs(b1) + " " + HXs(b2) + " ";
        } else if (op == "fr") fr.Reset();
        else if (op == "fu") {
          GPSState g; memset((void *)&g, 0, sizeof g);
          SetV(g.satellite_ids_available, f[1]); SetV(g.satellites_used_available, f[2]); g.satellites_used = stoi(f[3]);
          vector<string> ids = split(f[4], ',');
          for (unsigned i = 0; i < GPSState::MAXSATELLITES; ++i) g.satellite_ids[i] = i < ids.size() ? stoi(ids[i]) : 0;
          out += fr.Update(g, TimeStamp{FloatDuration{H(f[5])}}, f[6] != "0") ? "F1 " : "F0 ";
        } else if (op == "defaults") {
          LoggerSettings s; s.SetDefaults();
          out += FM("def %lld %lld %lld ", (long long)s.enable_flight_logger, (long long)s.enable_nmea_logger, (long long)s.time_step_cruise.count());
          out += FM("%lld %lld %lld ", (long long)s.time_step_circling.count(), (long long)(int)s.auto_logger, (long long)s.crew_mass_template);
          out += HXs(s.logger_id.c_str()) + " " + HXs(s.pilot_name.c_str()) + " " + HXs(s.copilot_name.c_str()) + " ";
        } else if (op == "parse") {
          string p = dir + "/parse.txt"; { ofstream o(p, ios::binary); o << Txt(f[1]); }
          FileLineReaderA reader(Path(p.c_str())); FlightParser parser(reader);
          for (int k = 0; k < 300; ++k) {
            FlightInfo fi; bool r = parser.Read(fi);
            out += string(r ? "P1 " : "P0 ") + D3(fi.date) + " " + T3(fi.start_time) + " " + T3(fi.end_time) + " ";
            if (!r) break;
          }
        } else if (op == "meta") {
          string p = dir + "/meta.igc"; if (f[1] != "x") { ofstream o(p, ios::binary); o << Txt(f[1]); }
          IGCHeader h; memset((void *)&h, 0, sizeof h); BrokenDate d = BrokenDate::Invalid();
          if (f.size() > 2) d = BrokenDate(stoul(f[2]), stoul(f[3]), stoul(f[4]));
          ReadIGCMetaData(Path(p.c_str()), h, d);
          string ds = (d.year == stoul(today.substr(0, 4)) && d.month == stoul(today.substr(5, 2)) && d.day == stoul(today.substr(8, 2))) ? "TODAY" : D3(d);
          out += string("meta ") + HXs(h.manufacturer) + " " + HXs(h.id) + " " + FM("%lld ", h.flight) + ds + " ";
          unlink(p.c_str());
        } else if (op == "fadd") {
          RecordedFlightInfo r; memset((void *)&r, 0, sizeof r);
          r.date = BrokenDate(stoul(f[1]), stoul(f[2]), stoul(f[3]));
          r.start_time = BrokenTime(stoul(f[4]), stoul(f[5]), stoul(f[6]));
          r.end_time = BrokenTime(stoul(f[7]), stoul(f[8]), stoul(f[9]));
          if (!list.full()) list.append(r);
        } else if (op == "fnum") {
          for (const auto &r : list) {
            StaticString<64> buffer;
            buffer.UnsafeFormat("%04u/%02u/%02u %02u:%02u-%02u:%02u", r.date.year, r.date.month, r.date.day,
                                r.start_time.hour, r.start_time.minute, r.end_time.hour, r.end_time.minute);
            out += FM("n%lld ", GetFlightNumber(list, r)) + HXs(buffer.c_str()) + " ";
          }
        }
      }
    }
    // Ergebnisse: Flugbuch + NMEA-Dateien
    out += "; flug " + HXs(ReadFile(flog));
    vector<string> names;
    if (DIR *d = opendir(logs.c_str())) { while (auto *e = readdir(d)) if (e->d_name[0] != '.') names.push_back(e->d_name); closedir(d); }
    sort(names.begin(), names.end());
    struct stat st; if (stat(logs.c_str(), &st) == 0 && S_ISREG(st.st_mode)) { out += "; logs-ist-Datei"; unlink(logs.c_str()); }
    for (const string &nm : names) {
      bool ok = nm.size() == 20 && nm.substr(8, 1) == "-" && nm.substr(15) == ".nmea";
      for (size_t i = 0; ok && i < 15; ++i) if (i != 8 && !isdigit((unsigned char)nm[i])) ok = false;
      out += "; " + string(ok ? "<STAMP>.nmea" : HXs(nm)) + " " + HXs(ReadFile(logs + "/" + nm));
      unlink((logs + "/" + nm).c_str());
    }
    printf("%s END\n", out.c_str());
    unlink(flog.c_str()); rmdir(logs.c_str()); rmdir(dir.c_str());
  }
  return 0;
}
