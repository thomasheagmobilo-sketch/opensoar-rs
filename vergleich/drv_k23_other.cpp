// Referenz-Treiber (Welle k23b, Modul k23_other): InfoBoxes/Content/Other.cpp direkt aus dem Original
// (Zeichnen als Stub; CPU-Last und Geraete-Batterie aus Treibereingaben). Mit -DK23_NOBAT ohne HAVE_BATTERY (Treiber k23_othernb).
#include "k23_common.hpp"
#ifndef K23_NOBAT
#define HAVE_BATTERY
#endif
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "system/SystemLoad.hpp"
#include "Hardware/PowerInfo.hpp"
#include "InfoBoxes/Content/Other.cpp"
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }

static K23UISettings ui_settings_obj;
static K23UIState ui_state_obj;
K23UISettings *k23_ui_settings = &ui_settings_obj;
K23UIState *k23_ui_state = &ui_state_obj;
#ifdef HAVE_BATTERY
Power::Info Power::global_info;
#endif
static uint64_t cpu_v = 255;

OptionalPercent SystemLoadCPU() noexcept {
  if (cpu_v > 100) return std::nullopt;
  return OptionalPercent((uint_least8_t)cpu_v);
}

bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic;
  if (k == "hr_av") K23V(b.heart_rate_available, v);
  else if (k == "hr") b.heart_rate = (unsigned)v;
  else if (k == "acc_av") b.acceleration.available = v != 0;
  else if (k == "g") b.acceleration.g_load = K23D(v);
  else if (k == "volt_av") K23V(b.voltage_available, v);
  else if (k == "volt") b.voltage = K23D(v);
  else if (k == "bat_av") K23V(b.battery_level_available, v);
  else if (k == "bat") b.battery_level = K23D(v);
  else if (k == "bank_av") K23V(b.attitude.bank_angle_available, v);
  else if (k == "pitch_av") K23V(b.attitude.pitch_angle_available, v);
  else if (k == "alive") K23V(b.alive, v);
  else if (k == "loc_av") K23V(b.location_available, v);
  else if (k == "gps_av") K23V(b.gps_altitude_available, v);
  else if (k == "sat_av") K23V(b.gps.satellites_used_available, v);
  else if (k == "sat") b.gps.satellites_used = (int)(int32_t)v;
  else if (k == "cpu") cpu_v = v;
  else if (k == "pg_n") ui_settings_obj.pages.n_pages = (unsigned)v;
  else if (k == "pg_i") ui_state_obj.pages.current_index = (unsigned)v;
  else if (k == "pg_main") ui_settings_obj.pages.pages[ui_state_obj.pages.current_index % PageSettings::MAX_PAGES].main = (PageLayout::Main)v;
#ifdef HAVE_BATTERY
  else if (k == "ext") Power::global_info.external.status = (Power::ExternalInfo::Status)v;
  else if (k == "pct") { if (v > 100) Power::global_info.battery.remaining_percent = std::nullopt; else Power::global_info.battery.remaining_percent = OptionalPercent((uint_least8_t)v); }
#endif
  else return false;
  return true;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "hr") UpdateInfoBoxHeartRate(d);
  else if (f == "g") UpdateInfoBoxGLoad(d);
  else if (f == "battery") UpdateInfoBoxBattery(d);
  else if (f == "exp1") UpdateInfoBoxExperimental1(d);
  else if (f == "exp2") UpdateInfoBoxExperimental2(d);
  else if (f == "cpu") UpdateInfoBoxCPULoad(d);
  else if (f == "ram") UpdateInfoBoxFreeRAM(d);
  else if (f == "horizon") InfoBoxContentHorizon().Update(d);
  else if (f == "sat") UpdateInfoBoxNbrSat(d);
  else if (f == "page") UpdateInfoBoxPageIndex(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
