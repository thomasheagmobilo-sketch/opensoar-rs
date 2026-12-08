// Referenz-Treiber fuer fluglogger (LoggerImpl): Jede Eingabezeile ist ein Szenario in frischem Ordner, Ausgabe = Dateiliste + Inhalt (Hex).
// Ruft das ORIGINAL Logger/LoggerImpl.cpp (+ LoggerFRecord, IGCWriter, IGCFilenameFormatter) auf. Ersetzt sind nur Interface.hpp
// (ref/k4_stub: devices[0]) und LogFormat/LogString. Textargumente = Hex der Bytes ("-" = leer), Doubles = Hex der Bits.
#include "Logger/LoggerImpl.hpp"
#include "Logger/Settings.hpp"
#include "Device/Declaration.hpp"
#include "Plane/Plane.hpp"
#include "Waypoint/Waypoint.hpp"
#include "Interface.hpp"
#include "Simulator.hpp"
#include "NMEA/Info.hpp"
#include "Math/Angle.hpp"
#include "Geo/GeoPoint.hpp"
#include "time/BrokenDateTime.hpp"
#include "LocalPath.hpp"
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

/* 34 Felder: 30 wie drv_igc::MakeNmea, dann alive, real, time, satellite_ids_available */
static NMEAInfo MakeNmea(const vector<string> &f, size_t o){
  NMEAInfo b;
  b.gps.fix_quality = (FixQuality)stoi(f[o++]);
  b.gps.satellites_used = stoi(f[o++]);
  SetV(b.gps.satellites_used_available, f[o++]);
  b.gps.hdop = H(f[o++]);
  SetV(b.location_available, f[o++]);
  double lat = H(f[o++]), lon = H(f[o++]);
  b.location = GeoPoint(Angle::Degrees(lon), Angle::Degrees(lat));
  SetV(b.track_available, f[o++]); b.track = Angle::Degrees(H(f[o++]));
  SetV(b.ground_speed_available, f[o++]); b.ground_speed = H(f[o++]);
  SetV(b.airspeed_available, f[o++]); b.true_airspeed = H(f[o++]); b.indicated_airspeed = H(f[o++]);
  SetV(b.gps_altitude_available, f[o++]); b.gps_altitude = H(f[o++]);
  SetV(b.baro_altitude_available, f[o++]); b.baro_altitude = H(f[o++]);
  SetV(b.pressure_altitude_available, f[o++]); b.pressure_altitude = H(f[o++]);
  SetV(b.time_available, f[o++]);
  unsigned y = stoul(f[o++]), mo = stoul(f[o++]), d = stoul(f[o++]), h = stoul(f[o++]), mi = stoul(f[o++]), s = stoul(f[o++]);
  b.date_time_utc = BrokenDateTime(y, mo, d, h, mi, s);
  SetV(b.engine_noise_level_available, f[o++]); b.engine_noise_level = stoul(f[o++]);
  vector<string> ids = split(f[o++], ',');
  for (unsigned i = 0; i < GPSState::MAXSATELLITES; ++i) b.gps.satellite_ids[i] = i < ids.size() ? stoi(ids[i]) : 0;
  SetV(b.alive, f[o++]);
  b.gps.real = f[o++] != "0";
  b.time = TimeStamp{FloatDuration{H(f[o++])}};
  SetV(b.gps.satellite_ids_available, f[o++]);
  return b;
}
static const size_t NF = 34;

static string ReadFile(const string &p){ ifstream in(p, ios::binary); stringstream ss; ss << in.rdbuf(); return ss.str(); }
static string Today(){ time_t t = time(nullptr); struct tm g; gmtime_r(&t, &g); char b[16]; snprintf(b, 16, "%04d-%02d-%02d", g.tm_year + 1900, g.tm_mon + 1, g.tm_mday); return b; }
static string Repl(string s, const string &a, const string &b){ size_t p; while ((p = s.find(a)) != string::npos) s.replace(p, a.size(), b); return s; }

int main(){
  string line; unsigned n = 0;
  const string today = Today();
  while (getline(cin, line)) {
    char tmpl[512]; snprintf(tmpl, sizeof tmpl, "%s/k4l_XXXXXX", TmpDir());
    if (!mkdtemp(tmpl)) { puts("TMPFEHLER"); continue; }
    string dir = tmpl; SetSingleDataPath(Path(dir.c_str()));
    string logs = dir + "/logs";
    global_simulator_flag = false;
    CommonInterface::k4_system_settings = SystemSettings();
    {
      LoggerImpl lg;
      string out;
      for (const string &tok : split(line, ' ')) {
        if (tok.empty()) continue;
        vector<string> f = split(tok, ':'); const string &op = f[0];
        try {
          if (op == "pt") { NMEAInfo i = MakeNmea(f, 1); lg.LogPoint(i); }
          else if (op == "ev") { NMEAInfo i = MakeNmea(f, 1); lg.LogEvent(i, Txt(f[1 + NF]).c_str()); }
          else if (op == "sta" || op == "fin" || op == "pev") { NMEAInfo i = MakeNmea(f, 1); lg.LogEvent(i, op == "sta" ? "STA" : op == "fin" ? "FIN" : "PEV"); }   // Logger.cpp LogStartEvent/LogFinishEvent/LogPilotEvent
          else if (op == "note") { lg.LoggerNote(Txt(f[1]).c_str()); }
          else if (op == "stop") { NMEAInfo i = MakeNmea(f, 1); lg.StopLogger(i); }
          else if (op == "block") { ofstream(logs, ios::binary) << "x"; }   // regulaere Datei statt Ordner "logs": Anlegen schlaegt fehl
          else if (op == "clear") { lg.ClearBuffer(); }
          else if (op == "touch") {
            string nm = Repl(Txt(f[1]), "<TODAY>", today);
            mkdir(logs.c_str(), 0777);
            ofstream(logs + "/" + nm, ios::binary) << "x";
          } else if (op == "start" || op == "gstart") {
            size_t o = 1; NMEAInfo i = MakeNmea(f, o); o += NF;
            LoggerSettings ls; ls.SetDefaults();
            ls.logger_id = Txt(f[o++]).c_str();
            string asset = Txt(f[o++]);
            unsigned port = stoul(f[o++]);
            string drv = Txt(f[o++]);
            bool sim = f[o++] != "0";
            global_simulator_flag = sim;
            CommonInterface::k4_system_settings.devices[0].port_type = (DeviceConfig::PortType)port;
            CommonInterface::k4_system_settings.devices[0].driver_name = drv.c_str();
            Plane plane; LoggerSettings dls; Declaration decl(dls, plane, nullptr);
            decl.pilot_name = Txt(f[o++]).c_str(); decl.copilot_name = Txt(f[o++]).c_str();
            decl.aircraft_type = Txt(f[o++]).c_str(); decl.aircraft_registration = Txt(f[o++]).c_str();
            decl.competition_id = Txt(f[o++]).c_str();
            unsigned ntp = stoul(f[o++]);
            for (unsigned k = 0; k < ntp; ++k) {
              string nm = Txt(f[o++]); double la = H(f[o++]), lo = H(f[o++]);
              Waypoint wp(GeoPoint(Angle::Degrees(lo), Angle::Degrees(la))); wp.name = nm.c_str(); decl.Append(wp);
            }
            if (op == "gstart" && (lg.IsActive() || i.gps.replay)) { /* Logger.cpp GUIStartLogger: Rueckkehr */ }
            else lg.StartLogger(i, ls, asset.c_str(), decl);
          }
        } catch (...) { out += "EXC "; }
        out += lg.IsActive() ? "1 " : "0 ";
      }
      printf("%s", out.c_str());
    }
    // Dateiliste (sortiert) + Inhalt
    vector<string> names;
    if (DIR *d = opendir(logs.c_str())) { while (auto *e = readdir(d)) if (e->d_name[0] != '.') names.push_back(e->d_name); closedir(d); }
    sort(names.begin(), names.end());
    { struct stat st; if (stat(logs.c_str(), &st) == 0 && S_ISREG(st.st_mode)) { printf("; logs-ist-Datei"); unlink(logs.c_str()); } }
    for (const string &nm : names) {
      printf("; %s %s", HXs(Repl(nm, today, "<TODAY>")).c_str(), HXs(ReadFile(logs + "/" + nm)).c_str());
      unlink((logs + "/" + nm).c_str());
    }
    printf(" END\n");
    rmdir(logs.c_str()); rmdir(dir.c_str());
    ++n;
  }
  return 0;
}
