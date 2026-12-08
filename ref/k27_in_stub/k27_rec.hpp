#pragma once
// k27: Aufzeichnung der Oberflaechen-Aufrufe (Attrappen). Das Protokoll steht in k27_log, eine Zeile je Aufruf.
#include <string>
extern std::string k27_log;
inline void k27_rec(const char *name, const char *arg = nullptr) {
  k27_log += name;
  if (arg) { k27_log += ' '; k27_log += arg; }
  k27_log += '\n';
}
extern bool k27_panning, k27_map_active, k27_open_ok, k27_has_traffic;
extern bool k27_lua_key, k27_lua_gesture, k27_lua_nmea, k27_lua_gce, k27_lua_isgesture;
