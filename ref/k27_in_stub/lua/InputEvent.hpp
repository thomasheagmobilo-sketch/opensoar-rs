#pragma once
#include "k27_rec.hpp"
namespace Lua {
inline bool FireGlideComputerEvent(unsigned e) { k27_rec("Lua::FireGlideComputerEvent", std::to_string(e).c_str()); return k27_lua_gce; }
inline bool FireNMEAEvent(unsigned e) { k27_rec("Lua::FireNMEAEvent", std::to_string(e).c_str()); return k27_lua_nmea; }
inline bool FireGesture(const char *g) { k27_rec("Lua::FireGesture", g); return k27_lua_gesture; }
inline bool FireKey(unsigned k) { k27_rec("Lua::FireKey", std::to_string(k).c_str()); return k27_lua_key; }
inline bool IsGesture(const char *g) { k27_rec("Lua::IsGesture", g); return k27_lua_isgesture; }
}
