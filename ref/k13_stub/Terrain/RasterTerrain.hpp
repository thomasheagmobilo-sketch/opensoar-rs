// Test-Attrappe (k13): echte RasterMap (Terrain/RasterMap.hpp des Originals, vom Treiber mit synthetischen Kacheln gefuellt)
// statt des Datei-/Zip-Ladens von RasterTerrain. Schnittstelle wie vom Original benutzt: map, Lease, GetTerrainHeight.
#pragma once
#include "Terrain/RasterMap.hpp"
#include "Terrain/Height.hpp"
#include "Geo/GeoPoint.hpp"
class RasterTerrain {
public:
  RasterMap map;
  class Lease {
    const RasterTerrain &t;
  public:
    explicit Lease(const RasterTerrain &_t) noexcept : t(_t) {}
    const RasterMap *operator->() const noexcept { return &t.map; }
  };
  TerrainHeight GetTerrainHeight(const GeoPoint location) const noexcept {
    Lease lease(*this);
    return lease->GetHeight(location);
  }
};
