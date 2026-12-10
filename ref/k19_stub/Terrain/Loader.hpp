// Pruefstuetze (nicht aus OpenSoar): LoadTerrainOverview wirft fuer Namen aus k19_bad_names
#pragma once
#include "Terrain/RasterMap.hpp"
#include <stdexcept>
#include <vector>

class OperationEnvironment {};
inline std::vector<std::string> k19_bad_names;

inline void
LoadTerrainOverview(struct zzip_dir *, const char *path, const char *, RasterTileCache &tc, bool, OperationEnvironment &)
{
  for (const auto &b : k19_bad_names)
    if (b == path) throw std::runtime_error("bad");
  tc.name = path;
}
