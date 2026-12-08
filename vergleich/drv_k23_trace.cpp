// Referenz-Treiber (Welle k23b, Modul k23_trace): InfoBoxes/Content/Trace.cpp direkt aus dem Original (Zeichnen und Dialog als Stub).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "Widget/Widget.cpp"
#include "Widget/CallbackWidget.cpp"
#include "InfoBoxes/Content/Altitude.cpp"  // Basisklasse von InfoBoxContentBarogram
#include "InfoBoxes/Content/Trace.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
std::unique_ptr<Widget> LoadAltitudeSimulatorPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadAltitudeInfoPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadAltitudeSetupPanel(unsigned) { return nullptr; }
BackendComponents *backend_components;
DataComponents *data_components;

bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &h = k23_calculated->trace_history;
  if (k == "bv") h.BruttoVario.push(K23D(v));
  else if (k == "nv") h.NettoVario.push(K23D(v));
  else if (k == "ca") h.CirclingAverage.push(K23D(v));
  else if (k == "va") h.vario_available.last = decltype(h.vario_available.last)(v);
  else if (k == "cav") h.circling_available.last = decltype(h.circling_available.last)(v);
  else if (k == "nav") b.nav_altitude = K23D(v);
  else if (k == "baro_av") K23V(b.baro_altitude_available, v);
  else if (k == "gps_av") K23V(b.gps_altitude_available, v);
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "pres_av") K23V(b.pressure_altitude_available, v);
  else if (k == "sp_av") K23V(b.static_pressure_available, v);
  else return false;
  return true;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "vario") InfoBoxContentVarioSpark().Update(d);
  else if (f == "netto") InfoBoxContentNettoVarioSpark().Update(d);
  else if (f == "circ") InfoBoxContentCirclingAverageSpark().Update(d);
  else if (f == "baro") InfoBoxContentBarogram().Update(d);
  else if (f == "tband") InfoBoxContentThermalBand().Update(d);
  else if (f == "tprog") InfoBoxContentTaskProgress().Update(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
