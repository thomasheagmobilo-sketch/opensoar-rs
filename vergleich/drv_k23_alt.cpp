// Referenz-Treiber (Welle k23, Modul k23_alt): InfoBoxes/Content/Altitude.cpp direkt aus dem Original.
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Altitude.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
// Panel-/Factory-Symbole (nur Adressen bzw. UpdateInfoBoxAltitudeNav, das hier nicht geprueft wird)
std::unique_ptr<Widget> LoadAltitudeSimulatorPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadAltitudeInfoPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadAltitudeSetupPanel(unsigned) { return nullptr; }
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings;
  if (k == "gps_alt_av") K23V(b.gps_altitude_available, v);
  else if (k == "gps_alt") b.gps_altitude = K23D(v);
  else if (k == "baro_alt_av") K23V(b.baro_altitude_available, v);
  else if (k == "baro_alt") b.baro_altitude = K23D(v);
  else if (k == "pres_alt_av") K23V(b.pressure_altitude_available, v);
  else if (k == "pres_alt") b.pressure_altitude = K23D(v);
  else if (k == "agl_valid") c.altitude_agl_valid = v != 0;
  else if (k == "agl") c.altitude_agl = K23D(v);
  else if (k == "safety") s.task.route_planner.safety_height_terrain = K23D(v);
  else if (k == "takeoff") c.flight.takeoff_time = v ? TimeStamp(std::chrono::duration<double>(1.0)) : TimeStamp::Undefined();
  else if (k == "takeoff_alt") c.flight.takeoff_altitude = K23D(v);
  else if (k == "qnh_av") K23V(s.pressure_available, v);
  else if (k == "qnh") s.pressure = AtmosphericPressure::Pascal(K23D(v));
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "gps") { InfoBoxContentAltitudeGPS x; x.Update(d); }
  else if (f == "agl") UpdateInfoBoxAltitudeAGL(d);
  else if (f == "baro") UpdateInfoBoxAltitudeBaro(d);
  else if (f == "qfe") UpdateInfoBoxAltitudeQFE(d);
  else if (f == "fl") UpdateInfoBoxAltitudeFlightLevel(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
