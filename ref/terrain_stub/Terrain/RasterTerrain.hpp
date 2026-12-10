// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefhilfe w5.2: synthetisches Gelaende statt Rasterdatei. Ersetzt NUR beim Bau von
// Engine/Airspace/AirspacesTerrain.cpp (und im Treiber) das Original Terrain/RasterTerrain.hpp.
// Die Hoehenfunktion ist reine Ganzzahlrechnung auf floor(Bogenmass*1e5); Rust nutzt dieselbe Formel.
#pragma once
#include "Terrain/Height.hpp"
#include "Geo/GeoPoint.hpp"
#include <cmath>
#include <cstdint>

inline int w52_terrain_mode = 0;
inline GeoPoint k2e_terrain_center; // k2e: vom Treiber gesetzt (Mitte der Rasterdatei) // Bit 0: ungueltige Punkte, Bit 1: Wasserpunkte

class RasterTerrain {
public:
  GeoPoint GetTerrainCenter() const noexcept { return k2e_terrain_center; }
  TerrainHeight GetTerrainHeight(const GeoPoint location) const noexcept {
    int64_t a = (int64_t)std::floor(location.longitude.Native() * 1e5);
    int64_t b = (int64_t)std::floor(location.latitude.Native() * 1e5);
    if ((w52_terrain_mode & 1) && (((a + b) % 5) + 5) % 5 == 0)
      return TerrainHeight::Invalid();
    if ((w52_terrain_mode & 2) && ((a % 7) + 7) % 7 == 0)
      return TerrainHeight(-30500);
    int64_t h = (((a * 7 + b * 13) % 4001) + 4001) % 4001 - 500;
    return TerrainHeight((int16_t)h);
  }
};
