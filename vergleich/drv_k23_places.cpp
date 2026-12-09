// Referenz-Treiber (Welle k23b, Modul k23_places): InfoBoxes/Content/Places.cpp direkt aus dem Original (Panel-Lader als Stub).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "InfoBoxes/Content/Places.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }

static uint64_t polar_on;
static double mc_v;

bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings; auto &p = s.poi;
  if (k == "track") b.track = Angle::Degrees(K23D(v));
  else if (k == "track_av") K23V(b.track_available, v);
  else if (k == "lat") b.location.latitude = Angle::Degrees(K23D(v));
  else if (k == "lon") b.location.longitude = Angle::Degrees(K23D(v));
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "baro_av") K23V(b.baro_altitude_available, v);
  else if (k == "gps_av") K23V(b.gps_altitude_available, v);
  else if (k == "nav") b.nav_altitude = K23D(v);
  else if (k == "polar") polar_on = v;
  else if (k == "mc") mc_v = K23D(v);
  else if (k == "safety") s.task.safety_height_arrival = K23D(v);
  else if (k == "wind_av") K23V(c.wind_available, v);
  else if (k == "wind_n") c.wind.norm = K23D(v);
  else if (k == "wind_b") c.wind.bearing = Angle::Degrees(K23D(v));
  else if (k == "vh_d") c.common_stats.vector_home.distance = K23D(v);
  else if (k == "vh_b") c.common_stats.vector_home.bearing = Angle::Degrees(K23D(v));
  else if (k == "home_av") p.home_location_available = v != 0;
  else if (k == "hlat") p.home_location.latitude = Angle::Degrees(K23D(v));
  else if (k == "hlon") p.home_location.longitude = Angle::Degrees(K23D(v));
  else if (k == "helev_av") p.home_elevation_available = v != 0;
  else if (k == "helev") p.home_elevation = K23D(v);
  else if (k == "alat") p.atc_reference.latitude = Angle::Degrees(K23D(v));
  else if (k == "alon") p.atc_reference.longitude = Angle::Degrees(K23D(v));
  else if (k == "decl") p.magnetic_declination = Angle::Degrees(K23D(v));
  else if (k == "flying") c.flight.flying = v != 0;
  else if (k == "tlat") c.flight.takeoff_location.latitude = Angle::Degrees(K23D(v));
  else if (k == "tlon") c.flight.takeoff_location.longitude = Angle::Degrees(K23D(v));
  else return false;
  return true;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  if (polar_on) k23_settings->polar.glide_polar_task = GlidePolar(mc_v);
  polar_on = 0; mc_v = 0;
  if (f == "home") UpdateInfoBoxHomeDistance(d);
  else if (f == "hdiff") UpdateInfoBoxHomeAltitudeDiff(d);
  else if (f == "takeoff") UpdateInfoBoxTakeoffDistance(d);
  else if (f == "atc") UpdateInfoBoxATCRadial(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
