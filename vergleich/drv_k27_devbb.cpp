// Referenz-Treiber k27_devbb: ORIGINAL Blackboard/DeviceBlackboard.cpp und Device/Simulator.cpp.
// Eine Eingabezeile = ein Fall (Zustand je Zeile neu): "new y m d hh mm ss sim ; op ; op ...".
// Nach jedem Schritt eine Zustandszeile ("|"-getrennt). Uhr: die echte steady_clock (NMEAInfo::UpdateClock steht im
// Original-Objekt), deshalb werden Gueltigkeiten als Alter relativ zu "jetzt" gesetzt (Abstand >= 0,5 s zu jeder Schwelle).
// Mutex/TriggerMergeThread: Aufzeichnung (g_merges). Zeit/Datum des Konstruktors (NowUTC) setzt der Treiber danach selbst.
#include <chrono>
#include <cstdio>
#include <new>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <thread>
#include <vector>
#include <cstdint>

bool global_simulator_flag = false;
bool sim_set_in_cmd_line_flag = false;
static unsigned g_merges = 0;
void TriggerMergeThread() noexcept { ++g_merges; }

#include "Blackboard/DeviceBlackboard.cpp"
#include "Device/Simulator.cpp"

using namespace std;
static double DB(const string &s) { uint64_t u = strtoull(s.c_str(), nullptr, 16); double x; memcpy(&x, &u, 8); return x; }
static string HX(double d) { uint64_t u; memcpy(&u, &d, 8); char b[20]; snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b; }
static vector<string> split(const string &s, char c) { vector<string> r; string t; istringstream is(s); while (getline(is, t, c)) r.push_back(t); return r; }
static vector<string> words(const string &s) { vector<string> r; istringstream is(s); string t; while (is >> t) r.push_back(t); return r; }
static double nowc() { return chrono::duration<double>(chrono::steady_clock::now().time_since_epoch()).count(); }
static void setv(Validity &v, const string &t) { if (t == "-") v.Clear(); else v.Update(TimeStamp{FloatDuration{nowc() - DB(t)}}); }

static int Y, M, D;
static void fixtime(NMEAInfo &b, int hh, int mm, int ss) {
  b.date_time_utc = BrokenDateTime(BrokenDate(Y, M, D), BrokenTime(hh, mm, ss));
  b.time = TimeStamp{FloatDuration{(double)(hh * 3600 + mm * 60 + ss)}};
}

static string V(const Validity &v) { return v.IsValid() ? "1" : "0"; }
static string dumpinfo(const char *n, const NMEAInfo &b) {
  string s = string(n) + " " + V(b.alive) + V(b.location_available) + V(b.track_available) + V(b.ground_speed_available) +
             V(b.gps_altitude_available) + V(b.time_available) + (b.gps.simulator ? "1" : "0") + (b.gps.real ? "1" : "0");
  s += " " + HX(b.location.latitude.Native()) + " " + HX(b.location.longitude.Native()) + " " + HX(b.track.Native()) + " " +
       HX(b.ground_speed) + " " + HX(b.gps_altitude) + " " + HX(b.time.ToDuration().count());
  char d[64]; snprintf(d, sizeof d, " %d-%d-%d %d:%d:%d", (int)b.date_time_utc.year, (int)b.date_time_utc.month,
                       (int)b.date_time_utc.day, (int)b.date_time_utc.hour, (int)b.date_time_utc.minute, (int)b.date_time_utc.second);
  /* Uhr frisch? (UpdateClock() gerufen) */
  return s + d + (nowc() - b.clock.ToDuration().count() < 5 ? " k1" : " k0");
}

int main() {
  /* steady_clock = Zeit seit Rechnerstart. Auf einem frisch gestarteten Pruefrechner (< 40 s, groesstes Pruefalter) wuerde
     "jetzt - Alter" negativ und die Validity (uint32) ungueltig; die Rust-Uhr beginnt bei 100000 s. Deshalb einmal warten.
     Die Uhr selbst laesst sich nicht ersetzen: NMEAInfo::UpdateClock() liest sie im Original-Objekt. */
  if (nowc() < 60) this_thread::sleep_for(chrono::duration<double>(60 - nowc()));
  string line;
  while (getline(cin, line)) {
    vector<string> ops = split(line, ';');
    string out;
    DeviceBlackboard *bb = nullptr;
    g_merges = 0;
    for (size_t oi = 0; oi < ops.size(); ++oi) {
      vector<string> t = words(ops[oi]);
      if (t.empty()) continue;
      const string &op = t[0];
      if (op == "new") {
        Y = atoi(t[1].c_str()); M = atoi(t[2].c_str()); D = atoi(t[3].c_str());
        int hh = atoi(t[4].c_str()), mm = atoi(t[5].c_str()), ss = atoi(t[6].c_str());
        global_simulator_flag = t[7] == "1";
        if (bb) { bb->~DeviceBlackboard(); free(bb); }
        /* NMEAInfo::Reset() setzt u.a. location nicht: Speicher vorher nullen (Rust: zeroed()), sonst steht Heap-Muell im Vergleich */
        bb = new (calloc(1, sizeof(DeviceBlackboard))) DeviceBlackboard();
        out += string("N") + (bb->gps_info.time.ToDuration() == bb->gps_info.date_time_utc.DurationSinceMidnight() ? "1" : "0") + (bb->gps_info.date_time_utc.year > 0 ? "1" : "0") + " ";
        // Konstruktor liest NowUTC(): Zeit/Datum in allen Kopien auf feste Werte setzen
        fixtime(bb->gps_info, hh, mm, ss);
        for (auto &i : bb->per_device_data) fixtime(i, hh, mm, ss);
        fixtime(bb->real_data, hh, mm, ss); fixtime(bb->simulator_data, hh, mm, ss); fixtime(bb->replay_data, hh, mm, ss);
      } else if (op == "flying") {
        bb->calculated_info.flight.flying = t[1] == "1";
      } else if (op == "startup") {
        bb->SetStartupLocation(GeoPoint{Angle::Native(DB(t[2])), Angle::Native(DB(t[1]))}, DB(t[3]));
      } else if (op == "dev") {
        // dev i lat lon trk gs alt time ageAlive ageLoc ageGs ageTime flarm
        NMEAInfo &d = bb->SetRealState(atoi(t[1].c_str()));
        d.location = GeoPoint{Angle::Native(DB(t[3])), Angle::Native(DB(t[2]))};
        d.track = Angle::Native(DB(t[4])); d.ground_speed = DB(t[5]); d.gps_altitude = DB(t[6]);
        double tm = DB(t[7]);
        d.time = TimeStamp{FloatDuration{tm}};
        int sod = (int)tm;
        d.date_time_utc = BrokenDateTime(BrokenDate(Y, M, D), BrokenTime::FromSinceMidnight(std::chrono::seconds{sod}));
        setv(d.alive, t[8]); setv(d.location_available, t[9]); setv(d.track_available, t[10]);
        setv(d.ground_speed_available, t[10]); setv(d.gps_altitude_available, t[10]);
        setv(d.time_available, t[11]);
        d.gps.real = true;
        if (t[12] == "1") d.flarm.status.available.Update(d.clock); else d.flarm.status.available.Clear();
      } else if (op == "replay") {
        // replay ageAlive lat lon time ageTime ageLoc
        NMEAInfo &d = bb->SetReplayState();
        d.location = GeoPoint{Angle::Native(DB(t[3])), Angle::Native(DB(t[2]))};
        double tm = DB(t[4]);
        d.time = TimeStamp{FloatDuration{tm}};
        d.date_time_utc = BrokenDateTime(BrokenDate(Y, M, D), BrokenTime::FromSinceMidnight(std::chrono::seconds{(int)tm}));
        d.UpdateClock();
        setv(d.alive, t[1]); setv(d.time_available, t[5]); setv(d.location_available, t[6]);
      } else if (op == "simloc") {
        bb->SetSimulatorLocation(GeoPoint{Angle::Native(DB(t[2])), Angle::Native(DB(t[1]))});
      } else if (op == "speed") {
        bb->SetSpeed(DB(t[1]));
      } else if (op == "track") {
        bb->SetTrack(Angle::Native(DB(t[1])));
      } else if (op == "alt") {
        bb->SetAltitude(DB(t[1]));
      } else if (op == "process") {
        bb->ProcessSimulation();
      } else if (op == "stopreplay") {
        bb->StopReplay();
      } else if (op == "expire") {
        bb->ExpireWallClock();
      } else if (op == "merge") {
        bb->Merge();
      } else if (op == "readbb") {
        DerivedInfo di; memset((void *)&di, 0, sizeof di); di.flight.flying = t[1] == "1";
        bb->ReadBlackboard(di);
      } else if (op == "lockget") {
        NMEAInfo c = bb->LockGetDeviceDataUpdateClock(atoi(t[1].c_str()));
        out += "G " + V(c.alive) + V(c.location_available) + " " + HX(c.location.latitude.Native()) + (nowc() - c.clock.ToDuration().count() < 5 ? " k1" : " k0") + " | ";
      } else if (op == "alt_uhr") {
        int i = atoi(t[1].c_str());
        NMEAInfo &x = i < 6 ? bb->SetRealState(i) : i == 6 ? bb->SetSimulatorState() : i == 7 ? bb->real_data : bb->SetReplayState();
        x.clock = TimeStamp{FloatDuration{nowc() - 40}};
      } else if (op == "sim_alt") {
        bb->SetSimulatorState().location_available.Update(TimeStamp{FloatDuration{nowc() - 40}});
      } else if (op == "readset") {
        ComputerSettings s; memset((void *)&s, 0, sizeof s); s.average_eff_time = (AverageEffTime)atoi(t[1].c_str()); s.wind.circling_wind = t[2] == "1";
        bb->ReadComputerSettings(s);
        out += "CS " + to_string((int)bb->GetComputerSettings().average_eff_time) + (bb->GetComputerSettings().wind.circling_wind ? "1" : "0") + " | ";
      } else if (op == "lockset") {
        NMEAInfo c = bb->RealState(atoi(t[2].c_str()));
        bb->LockSetDeviceDataScheduleMerge(atoi(t[1].c_str()), c);
      } else if (op == "isflarm") {
        out += string("F ") + (bb->IsFLARM(atoi(t[1].c_str())) ? "1" : "0") + " | ";
      }
      out += "m" + to_string(g_merges) + " c" + (bb->Calculated().flight.flying ? "1" : "0") + " " + dumpinfo("B", bb->Basic()) + " " +
             dumpinfo("R", bb->RealState()) + " " + dumpinfo("S", bb->SetSimulatorState()) + " " + dumpinfo("P", bb->SetReplayState());
      out += " D";
      for (unsigned i = 0; i < NUMDEV; ++i) out += " " + V(bb->RealState(i).alive) + V(bb->RealState(i).location_available);
      out += " ;\n";
    }
    // eine Ausgabezeile je Eingabezeile: Zeilenumbrueche der Schritte durch Leerzeichen ersetzen
    for (auto &c : out) if (c == '\n') c = ' ';
    printf("%s\n", out.c_str());
    if (bb) { bb->~DeviceBlackboard(); free(bb); }
  }
  return 0;
}
