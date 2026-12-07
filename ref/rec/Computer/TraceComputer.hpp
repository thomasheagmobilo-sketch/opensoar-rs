// karte3: Ersatz fuer Computer/TraceComputer.hpp (nur das, was TrailRenderer liest): die volle Trace und
// LockedCopyTo ohne Mutex. Der Treiber befuellt `full` (per -fno-access-control bzw. oeffentlich).
#pragma once
#include "Engine/Trace/Trace.hpp"

class TraceComputer {
public:
  Trace full;

  void LockedCopyTo(TracePointVector &v) const { full.GetPoints(v); }

  void LockedCopyTo(TracePointVector &v, std::chrono::duration<unsigned> min_time,
                    const GeoPoint &location, double resolution) const {
    full.GetPoints(v, min_time, location, resolution);
  }
};
