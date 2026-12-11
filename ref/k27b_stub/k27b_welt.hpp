#pragma once
// k27b: Attrappen-Welt fuer die ORIGINALE InputEventsTask/Settings/Airspace.cpp. Jede Wirkung nach aussen wird in
// k27b_log aufgezeichnet. Echte Koepfe: MapSettings, Audio/Settings, TaskType. Die Klassen mit gleichem Namen wie in
// der Referenzbibliothek werden umbenannt (K27b...), damit nichts kollidiert.
#include <chrono>
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <exception>
#include <memory>
#include <stdexcept>
#include <string>
#include <utility>
#include "MapSettings.hpp"
#include "Audio/Settings.hpp"
#include "Engine/Task/TaskType.hpp"
#include "util/StringAPI.hxx"
#include "util/StringCompare.hxx"

#define GlidePolar K27bGlidePolar
#define Temperature K27bTemperature
#define Path K27bPath
#define Waypoints K27bWaypoints
#define Airspaces K27bAirspaces
#define TaskAdvance K27bTaskAdvance
#define OrderedTask K27bOrderedTask
#define ProtectedTaskManager K27bProtectedTaskManager

// Alles ab hier mit interner Bindung: die Referenz (stubs.o, libref) enthaelt gleichnamige Symbole (z. B.
// Message::AddMessage, LocalPath), die sonst beim Linken die inline-Attrappen verdraengen (vorab Android, 08.12.).
namespace {

inline std::string k27b_log;
inline void rec(const std::string &s) { k27b_log += s; k27b_log += '\n'; }
inline std::string bits(double v) { uint64_t u; std::memcpy(&u, &v, 8); char b[20]; snprintf(b, sizeof(b), "%016llx", (unsigned long long)u); return b; }

struct K27bWelt {
  bool tm, checkord, locav, wpok, taskok, started, saveok, soon;
  unsigned adv, mode, warn, pad;
  double alt, gs, time, mc, vstep;
  int utc;
};
inline K27bWelt W;

#define _(x) (x)
#define N_(x) (x)
#define gettext(x) (x)

namespace Message {
inline void AddMessage(const char *a) { rec(std::string("msg ") + a); }
inline void AddMessage(const char *a, const char *b) { rec(std::string("msg2 ") + a + "|" + b); }
inline void AddMessage(const char *a, const std::string &b) { AddMessage(a, b.c_str()); }
}

// Profilschluessel: nur der symbolische Name wird verglichen
namespace ProfileKeys {
inline constexpr const char *AutoMc = "AutoMc", *SoundAudioVario = "SoundAudioVario", *SoundDeadband = "SoundDeadband",
  *WaypointLabelSelection = "WaypointLabelSelection", *DrawTopography = "DrawTopography", *DrawTerrain = "DrawTerrain";
}
namespace Profile {
inline int map;
inline void Set(const char *k, long long v) { rec(std::string("set ") + k + " " + std::to_string(v)); }
}
struct K27bPath { std::string s; explicit K27bPath(const char *p) : s(p) {} };
namespace Profile {
inline void LoadFile(K27bPath p) { rec("loadfile " + p.s); }
inline void SaveFile(K27bPath p) { rec("savefile " + p.s); if (!W.saveok) throw std::runtime_error("x"); }
inline void Use(int &) { rec("use"); }
}
inline void ShowError(std::exception_ptr, const char *msg) { rec(std::string("error ") + msg); }
inline bool MapFileChanged, WaypointFileChanged, AirspaceFileChanged, AirfieldFileChanged;
inline void ForceCalculation() { rec("forcecalc"); }
inline void TriggerMapUpdate() { rec("mapupdate"); }
namespace AudioVarioGlue {
inline void Configure(const VarioSoundSettings &s) { rec("vario " + std::to_string((int)s.enabled) + " " + std::to_string((int)s.volume)); }
}

struct K27bTemperature {
  double v;
  static K27bTemperature FromKelvin(double k) { return {k}; }
  K27bTemperature &operator+=(K27bTemperature o) { v += o.v; return *this; }
  K27bTemperature &operator-=(K27bTemperature o) { v -= o.v; return *this; }
  double ToUser() const { return v - 273.15; }
};
struct K27bGlidePolar {
  double mc = 0, ballast = 0;
  double GetMC() const { return mc; }
  void SetMC(double m) { mc = m; }
  double GetBallast() const { return ballast; }
  void SetBallast(double b) { ballast = b; rec("setballast " + bits(b)); }
};
struct TaskBehaviour { bool auto_mc; };
struct PolarSettings {
  double bugs; K27bGlidePolar glide_polar_task;
  void SetBugs(double b) { bugs = b; rec("setbugs " + bits(b)); }
};
struct AirspaceComputerSettings {};
struct ComputerSettings {
  TaskBehaviour task; PolarSettings polar; K27bTemperature forecast_temperature; int utc_offset; AirspaceComputerSettings airspace;
};
struct UISettings { SoundSettings sound; };
struct MoreData { bool location_available; int location; };
using NMEAInfo = MoreData;
struct StartStats { bool started; double altitude, ground_speed, time; bool HasStarted() const { return started; } };
struct DerivedInfo { struct { StartStats start; } ordered_task_stats; };
struct CommonStats {};

namespace CommonInterface {
inline ComputerSettings computer; inline MapSettings map; inline UISettings ui; inline MoreData basic; inline DerivedInfo calculated;
inline MapSettings &SetMapSettings() { return map; }
inline const MapSettings &GetMapSettings() { return map; }
inline UISettings &SetUISettings() { return ui; }
inline ComputerSettings &SetComputerSettings() { return computer; }
inline const ComputerSettings &GetComputerSettings() { return computer; }
inline const MoreData &Basic() { return basic; }
inline const DerivedInfo &Calculated() { return calculated; }
inline void ReadCommonStats(const CommonStats &) { rec("readstats"); }
}
namespace ActionInterface {
inline void SendMapSettings(bool b) { rec("ai.send " + std::to_string((int)b)); }
inline void OffsetManualMacCready(double d) { rec("offsetmc " + bits(d)); }
}
namespace XCSoarInterface { inline void SendMapSettings(bool b) { rec("xc.send " + std::to_string((int)b)); } }

inline std::string fmtv(char art, double v) { return art + bits(v) + std::string(W.pad, 'x'); }
inline std::string FormatUserAltitude(double v) { return fmtv('A', v); }
inline std::string FormatUserSpeed(double v, bool p) { return fmtv('S', v) + (p ? "1" : "0"); }
inline std::string FormatUserVerticalSpeed(double v, bool sign) { return fmtv('V', v) + (sign ? "1" : "0"); }
inline std::string FormatLocalTimeHHMM(double t, int off) { return fmtv('T', t) + "/" + std::to_string(off); }
inline double GetUserVerticalSpeedStep() { return W.vstep; }
namespace Units { inline double ToSysVSpeed(double v) { return v * 0.3; } }
inline std::string LocalPath(const char *m) { rec(std::string("localpath ") + m); return m; }

struct K27bTaskAdvance {
  enum State { MANUAL, AUTO, START_ARMED, START_DISARMED, TURN_ARMED, TURN_DISARMED };
  void SetArmed(bool b) { rec("setarmed " + std::to_string((int)b)); }
  void ToggleArmed() { rec("togglearmed"); }
  State GetState() const { return (State)W.adv; }
};
struct TaskManager {
  K27bTaskAdvance advance; CommonStats stats;
  K27bTaskAdvance &SetTaskAdvance() { rec("setadvance"); return advance; }
  void UpdateCommonStatsTask() { rec("updatestats"); }
  const CommonStats &GetCommonStats() { rec("getstats"); return stats; }
  void Abort() { rec("abort"); }
  void Resume() { rec("resume"); }
  TaskType GetMode() const { return (TaskType)W.mode; }
  bool CheckOrderedTask() { rec("checkordered"); return W.checkord; }
};
struct K27bWaypoints { void Optimise() { rec("optimise"); } };
struct K27bOrderedTask { void CheckDuplicateWaypoints(K27bWaypoints &) { rec("checkdup"); } };
using WaypointPtr = std::shared_ptr<int>;
inline WaypointPtr ShowWaypointListDialog(K27bWaypoints &, int) { rec("wpdialog"); return W.wpok ? std::make_shared<int>(1) : nullptr; }
namespace TaskFile {
inline std::unique_ptr<K27bOrderedTask> GetTask(const std::string &, const TaskBehaviour &, K27bWaypoints *, unsigned) {
  rec("gettask"); return W.taskok ? std::make_unique<K27bOrderedTask>() : nullptr;
}
}
struct ScopeSuspendAllThreads { ScopeSuspendAllThreads() { rec("suspend+"); } ~ScopeSuspendAllThreads() { rec("suspend-"); } };
struct K27bProtectedTaskManager {
  TaskManager tm;
  struct ExclusiveLease {
    K27bProtectedTaskManager &p;
    ExclusiveLease(K27bProtectedTaskManager &p_) : p(p_) { rec("lease+"); }
    ~ExclusiveLease() { rec("lease-"); }
    TaskManager *operator->() { return &p.tm; }
  };
  void DoGoto(WaypointPtr) { rec("dogoto"); }
  void IncrementActiveTaskPoint(int n) { rec("incr " + std::to_string(n)); }
  void IncrementActiveTaskPointArm(int n) { rec("incrarm " + std::to_string(n)); }
  void TaskCommit(const K27bOrderedTask &) { rec("commit"); }
  void TaskSave(const std::string &p) { rec("tasksave " + p); }
  void ResetTask() { rec("resettask"); }
};
inline void dlgTaskManagerShowModal() { rec("taskdialog"); }

struct ProtectedAirspaceWarningManager {
  bool IsEmpty() const { return W.warn == 1; }
  void AcknowledgeAll() { rec("ackall"); }
};
struct K27bAirspaces {};
struct BackendComponents {
  std::unique_ptr<K27bProtectedTaskManager> protected_task_manager;
  ProtectedAirspaceWarningManager warnings;
  ProtectedAirspaceWarningManager *GetAirspaceWarnings() { return W.warn ? &warnings : nullptr; }
  void SetTaskPolar(const PolarSettings &) { rec("settaskpolar"); }
};
struct DataComponents { std::unique_ptr<K27bWaypoints> waypoints; std::unique_ptr<K27bAirspaces> airspaces; };
inline BackendComponents *backend_components;
inline DataComponents *data_components;

struct AircraftState {};
inline AircraftState ToAircraftState(const MoreData &, const DerivedInfo &) { rec("toaircraft"); return {}; }
struct AirspaceVisiblePredicate {
  AirspaceVisiblePredicate(const AirspaceComputerSettings &, const AirspaceRendererSettings &, const AircraftState &) { rec("visible"); }
};
struct AirspaceAircraftPerformance { double mc; explicit AirspaceAircraftPerformance(const K27bGlidePolar &p) : mc(p.mc) {} };
using ConstAirspacePtr = std::shared_ptr<int>;
inline ConstAirspacePtr FindSoonestAirspace(const K27bAirspaces &, const AircraftState &, const AirspaceAircraftPerformance &perf,
                                            AirspaceVisiblePredicate, std::chrono::duration<double> t) {
  rec("findsoonest " + bits(perf.mc) + " " + std::to_string((int)(t.count() / 60)));
  return W.soon ? std::make_shared<int>(1) : nullptr;
}
inline void ShowAirspaceListDialog(const K27bAirspaces &, ProtectedAirspaceWarningManager *) { rec("aslist"); }
inline void dlgAirspaceWarningsShowModal(ProtectedAirspaceWarningManager &) { rec("warndialog"); }
inline void dlgAirspaceDetails(ConstAirspacePtr, ProtectedAirspaceWarningManager *) { rec("asdetails"); }

}  // namespace
