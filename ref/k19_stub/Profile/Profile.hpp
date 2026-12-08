// Pruefstuetze (nicht aus OpenSoar): Profile::GetPath liefert den vom Treiber gesetzten Pfad oder nullptr
#pragma once
#include "system/Path.hpp"
#include <string>
inline bool k19_has_profile_path = false;
inline std::string k19_profile_path;
namespace Profile {
inline AllocatedPath GetPath(const char *) noexcept {
  return k19_has_profile_path ? AllocatedPath(std::string_view{k19_profile_path}) : AllocatedPath(nullptr);
}
}
