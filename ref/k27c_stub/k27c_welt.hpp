#pragma once
// k27c: Attrappen-Welt fuer die ORIGINALE InputEventsMap.cpp (nur aus dem Referenzstand). Wirkungen nach aussen werden
// in k27c_log aufgezeichnet. Alle Klassen heissen K27c..., alles mit interner Bindung (siehe k27b: gleichnamige Symbole
// in stubs.o/libref verdraengen sonst die Attrappen).
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include "util/StringAPI.hxx"

#define _(x) (x)
#define GlueMapWindow K27cMapWindow
#define MapWindowProjection K27cProjection
#define WindowProjection K27cProjection
#define MapSettings K27cMapSettings
#define DisplayMode K27cDisplayMode

namespace {

inline std::string k27c_log;
inline void rec(const std::string &s) { k27c_log += s; k27c_log += '\n'; }
// NaN: Vorzeichen/Nutzlast zaehlen nicht
inline std::string bits(double v) {
  if (v != v) return "nan";
  uint64_t u; std::memcpy(&u, &v, 8); char b[20]; snprintf(b, sizeof(b), "%016llx", (unsigned long long)u); return b;
}

struct K27cWelt {
  bool showmap, hasmap, active, mappan, valid, list, circling, panning;
  int ox, oy, scale;
  double mapscale, vmin, dist;
};
inline K27cWelt W;

enum class K27cDisplayMode { CRUISE, CIRCLING };
struct K27cMapSettings { bool auto_zoom_enabled, circle_zoom_enabled; };
struct K27cPoint { int x, y; };
struct K27cGeo { int x, y; };

struct K27cProjection {
  bool IsValid() const { return W.valid; }
  K27cPoint GetScreenOrigin() const { return {W.ox, W.oy}; }
  K27cGeo ScreenToGeo(K27cPoint p) const { return {p.x, p.y}; }
  double GetMapScale() const { return W.mapscale; }
  bool HaveScaleList() const { return W.list; }
  // beliebige, von beiden Argumenten abhaengige Vorschrift
  double StepMapScale(double v, int step) const { return v * 1.5 + step * 1000.0; }
};
inline K27cProjection k27c_projection;
struct K27cMapWindow {
  bool IsPanning() const { return W.mappan; }
  const K27cProjection &VisibleProjection() const { return k27c_projection; }
  void SetLocation(K27cGeo g) { rec("setloc " + std::to_string(g.x) + " " + std::to_string(g.y)); }
  void SetPan(bool b) { rec("setpan " + std::to_string((int)b)); }
  void SetMapScale(double v) { rec("setscale " + bits(v)); }
  void QuickRedraw() { rec("redraw"); }
};
inline K27cMapWindow k27c_map;

namespace Message { inline void AddMessage(const char *a) { rec(std::string("msg ") + a); } }
namespace ProfileKeys { inline constexpr const char *AutoZoom = "AutoZoom"; }
namespace Profile { inline void Set(const char *k, bool v) { rec(std::string("set ") + k + " " + std::to_string((int)v)); } }
namespace CommonInterface {
inline K27cMapSettings map;
struct Ui { K27cDisplayMode display_mode; };
inline Ui ui;
struct Polar { double GetVMin() const { return W.vmin; } };
struct Computer { struct { Polar glide_polar_task; } polar; };
inline Computer computer;
inline K27cMapSettings &SetMapSettings() { return map; }
inline const Ui &GetUIState() { return ui; }
inline const Computer &GetComputerSettings() { return computer; }
}
namespace ActionInterface { inline void SendMapSettings(bool b) { rec("ai.send " + std::to_string((int)b)); } }
namespace XCSoarInterface { inline void SendMapSettings(bool b) { rec("xc.send " + std::to_string((int)b)); } }
namespace UIGlobals {
inline K27cMapWindow *GetMap() { return W.hasmap ? &k27c_map : nullptr; }
inline K27cMapWindow *GetMapIfActive() { return W.active ? &k27c_map : nullptr; }
}
namespace PageActions { inline K27cMapWindow *ShowMap() { rec("showmap"); return W.showmap ? &k27c_map : nullptr; } }
namespace Units { inline double ToSysDistance(double v) { return v * W.dist; } }
namespace Layout { inline int FastScale(int v) { return v * W.scale; } }
inline void TogglePan() { rec("togglepan"); }
inline void EnterPan() { rec("enterpan"); }
inline void LeavePan() { rec("leavepan"); }
inline bool IsPanning() { return W.panning; }

} // namespace
