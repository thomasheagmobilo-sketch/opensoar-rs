// Pruefstuetze (nicht aus OpenSoar): feste Verzeichnisse statt Profil/Datenordner
#pragma once
#include "system/Path.hpp"
#include <string>

inline std::string k19_datadir = "/k19data";
inline std::string k19_cachedir = "/k19cache";
inline AllocatedPath k19_LocalPath(const char *name) { return AllocatedPath::Build(std::string_view{k19_datadir}, std::string_view{name}); }
inline AllocatedPath k19_MakeCacheDirectory(const char *) { return AllocatedPath(std::string_view{k19_cachedir}); }
#define LocalPath k19_LocalPath
#define MakeCacheDirectory k19_MakeCacheDirectory
