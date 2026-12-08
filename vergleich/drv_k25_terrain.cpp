// Referenz-Treiber (Welle k25, Modul k25_terrain): InfoBoxes/Content/Terrain.cpp direkt aus dem Original.
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Terrain.cpp"
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated;
  if (k == "terr_valid") c.terrain_valid = v != 0;
  else if (k == "terr_alt") c.terrain_altitude = K23D(v);
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "lat") b.location.latitude = Angle::Degrees(K23D(v));
  else if (k == "lon") b.location.longitude = Angle::Degrees(K23D(v));
  else if (k == "wlat") c.terrain_warning_location.latitude = Angle::Degrees(K23D(v));
  else if (k == "wlon") c.terrain_warning_location.longitude = Angle::Degrees(K23D(v));
  else if (k == "winv") { if (v) c.terrain_warning_location.SetInvalid(); }
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "height") UpdateInfoBoxTerrainHeight(d);
  else if (f == "collision") UpdateInfoBoxTerrainCollision(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
