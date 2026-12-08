// Pruefstuetze (nicht aus OpenSoar): Karte mit Namen und festem Rechteck 0..10 Grad Ost, 40..50 Grad Nord
#pragma once
#include "Geo/GeoPoint.hpp"
#include <string>

inline int k19_projection_updates = 0;

class RasterTileCache { public: std::string name; };

class RasterMap {
  RasterTileCache tc;
public:
  RasterTileCache &GetTileCache() noexcept { return tc; }
  const std::string &Name() const noexcept { return tc.name; }
  void UpdateProjection() noexcept { ++k19_projection_updates; }
  bool IsInside(GeoPoint p) const noexcept {
    const double lo = p.longitude.Degrees(), la = p.latitude.Degrees();
    return lo >= 0 && lo < 10 && la >= 40 && la < 50;
  }
};
