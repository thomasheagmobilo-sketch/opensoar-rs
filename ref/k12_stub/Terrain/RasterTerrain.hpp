// Test-Attrappe (k12_airdata): kleine Testkarte statt RasterTerrain/RasterMap. Nur die von Computer/ThermalBase.cpp
// benutzte Schnittstelle: RasterTerrain::Lease -> RasterMap::GetHeight(GeoPoint). Die Hoehenfunktion steht im Treiber.
#pragma once
#include "Terrain/Height.hpp"
#include "Geo/GeoPoint.hpp"
class RasterMap {
public:
  TerrainHeight GetHeight(const GeoPoint &p) const noexcept;
};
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
