// Referenz-Treiber (Welle k23, Modul k23_fz): InfoBoxes/Content/Speed.cpp, Time.cpp, Glide.cpp, Direction.cpp direkt aus dem Original.
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "BackendComponents.hpp"
BackendComponents *backend_components;
#include "InfoBoxes/Content/Speed.cpp"
#include "InfoBoxes/Content/Time.cpp"
#include "InfoBoxes/Content/Glide.cpp"
#include "InfoBoxes/Content/Direction.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
#include "Formatter/LocalTimeFormatter.cpp"
#include "time/LocalTime.cpp"
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings;
  if (k == "gs_av") K23V(b.ground_speed_available, v);
  else if (k == "gs") b.ground_speed = K23D(v);
  else if (k == "hw_av") K23V(c.head_wind_available, v);
  else if (k == "hw") c.head_wind = K23D(v);
  else if (k == "as_av") K23V(b.airspeed_available, v);
  else if (k == "ias") b.indicated_airspeed = K23D(v);
  else if (k == "tas") b.true_airspeed = K23D(v);
  else if (k == "vblock") c.common_stats.V_block = K23D(v);
  else if (k == "vstf") c.V_stf = K23D(v);
  else if (k == "block_stf") s.features.block_stf_enabled = v != 0;
  else if (k == "time_av") K23V(b.time_available, v);
  else if (k == "time") b.time = TimeStamp(std::chrono::duration<double>(K23D(v)));
  else if (k == "dt_h") b.date_time_utc.hour = (uint8_t)v;
  else if (k == "dt_m") b.date_time_utc.minute = (uint8_t)v;
  else if (k == "dt_s") b.date_time_utc.second = (uint8_t)v;
  else if (k == "utc_off") s.utc_offset = RoughTimeDelta::FromMinutes((int)(int64_t)v);
  else if (k == "flight_time") c.flight.flight_time = FloatDuration(K23D(v));
  else if (k == "gr") c.gr = K23D(v);
  else if (k == "cruise_gr") c.cruise_gr = K23D(v);
  else if (k == "avg_gr") c.average_gr = K23D(v);
  else if (k == "ld_vario") c.ld_vario = K23D(v);
  else if (k == "te_av") K23V(b.total_energy_vario_available, v);
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "lat") b.location.latitude = Angle::Degrees(K23D(v));
  else if (k == "lon") b.location.longitude = Angle::Degrees(K23D(v));
  else if (k == "clat") c.cruise_start_location.latitude = Angle::Degrees(K23D(v));
  else if (k == "clon") c.cruise_start_location.longitude = Angle::Degrees(K23D(v));
  else if (k == "track_av") K23V(b.track_available, v);
  else if (k == "track") b.track = Angle::Degrees(K23D(v));
  else if (k == "head_av") K23V(b.attitude.heading_available, v);
  else if (k == "head") b.attitude.heading = Angle::Degrees(K23D(v));
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "gnd") { InfoBoxContentSpeedGround x; x.Update(d); }
  else if (f == "ias") UpdateInfoBoxSpeedIndicated(d);
  else if (f == "tas") UpdateInfoBoxSpeed(d);
  else if (f == "mc") UpdateInfoBoxSpeedMacCready(d);
  else if (f == "dolphin") UpdateInfoBoxSpeedDolphin(d);
  else if (f == "tlocal") UpdateInfoBoxTimeLocal(d);
  else if (f == "tutc") UpdateInfoBoxTimeUTC(d);
  else if (f == "tflight") UpdateInfoBoxTimeFlight(d);
  else if (f == "gri") UpdateInfoBoxGRInstant(d);
  else if (f == "grc") UpdateInfoBoxGRCruise(d);
  else if (f == "gra") UpdateInfoBoxGRAvg(d);
  else if (f == "ldv") UpdateInfoBoxLDVario(d);
  else if (f == "track") { InfoBoxContentTrack x; x.Update(d); }
  else if (f == "drift") { InfoBoxDrift x; x.Update(d); }
  else return false;
  return true;
}
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
#include "k23_main.hpp"
