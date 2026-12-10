// Referenz-Treiber (Welle k23b, Modul k23_wx): InfoBoxes/Content/Weather.cpp direkt aus dem Original (ohne Zeichnen, ohne Panel).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "InfoBoxes/Content/Weather.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
// Zeichnen wird nicht geprueft: nur Linkstuetzen fuer PaintWindArrow/OnCustomPaint
std::unique_ptr<Widget> LoadWindEditPanel(unsigned) { return nullptr; }
void RadarRenderer::UpdateLayout(const PixelRect &) noexcept {}
void WindArrowRenderer::DrawArrow(Canvas &, PixelPoint, Angle, unsigned, unsigned, unsigned, WindArrowStyle, int, unsigned, const Brush &) noexcept {}
namespace Layout { unsigned scale_1024 = 1024, scale = 1; }
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings;
  if (k == "hum_av") b.humidity_available = v != 0;
  else if (k == "hum") b.humidity = K23D(v);
  else if (k == "temp_av") b.temperature_available = v != 0;
  else if (k == "temp") b.temperature = Temperature::FromKelvin(K23D(v));
  else if (k == "fc_temp") s.forecast_temperature = Temperature::FromKelvin(K23D(v));
  else if (k == "wind_av") K23V(c.wind_available, v);
  else if (k == "wind_n") c.wind.norm = K23D(v);
  else if (k == "wind_b") c.wind.bearing = Angle::Degrees(K23D(v));
  else if (k == "iw_av") K23V(b.external_instantaneous_wind_available, v);
  else if (k == "iw_n") b.external_instantaneous_wind.norm = K23D(v);
  else if (k == "iw_b") b.external_instantaneous_wind.bearing = Angle::Degrees(K23D(v));
  else if (k == "hw_av") K23V(c.head_wind_available, v);
  else if (k == "hw") c.head_wind = K23D(v);
  else if (k == "gs_av") K23V(b.ground_speed_available, v);
  else if (k == "gs") b.ground_speed = K23D(v);
  else if (k == "as_av") K23V(b.airspeed_available, v);
  else if (k == "tas") b.true_airspeed = K23D(v);
  else if (k == "hd_av") K23V(b.attitude.heading_available, v);
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "hum") UpdateInfoBoxHumidity(d);
  else if (f == "temp") UpdateInfoBoxTemperature(d);
  else if (f == "fctemp") InfoBoxContentTemperatureForecast().Update(d);
  else if (f == "wspd") UpdateInfoBoxWindSpeed(d);
  else if (f == "wbrg") UpdateInfoBoxWindBearing(d);
  else if (f == "iwspd") UpdateInfoBoxInstWindSpeed(d);
  else if (f == "iwbrg") UpdateInfoBoxInstWindBearing(d);
  else if (f == "hwind") UpdateInfoBoxHeadWind(d);
  else if (f == "hwinds") UpdateInfoBoxHeadWindSimplified(d);
  else if (f == "warrow") InfoBoxContentWindArrow().Update(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
