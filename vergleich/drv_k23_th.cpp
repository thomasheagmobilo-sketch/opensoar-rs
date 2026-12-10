// Referenz-Treiber (Welle k23, Modul k23_th): InfoBoxes/Content/Thermal.cpp, MacCready.cpp, Engine.cpp direkt aus dem Original.
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "InfoBoxes/Content/Thermal.cpp"
#define SetVSpeed SetVSpeedMC
#include "InfoBoxes/Content/MacCready.cpp"
#undef SetVSpeed
#include "InfoBoxes/Content/Engine.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
std::unique_ptr<Widget> LoadMacCreadyEditPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadMacCreadySetupPanel(unsigned) { return nullptr; }
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = *k23_settings;
  if (k == "brutto") b.brutto_vario = K23D(v);
  else if (k == "netto") b.netto_vario = K23D(v);
  else if (k == "avg") c.average = K23D(v);
  else if (k == "risk") c.common_stats.current_risk_mc = K23D(v);
  else if (k == "cur_rate") c.current_thermal.lift_rate = K23D(v);
  else if (k == "cur_gain") c.current_thermal.gain = K23D(v);
  else if (k == "cur_dur") c.current_thermal.duration = FloatDuration(K23D(v));
  else if (k == "last_rate") c.last_thermal.lift_rate = K23D(v);
  else if (k == "last_gain") c.last_thermal.gain = K23D(v);
  else if (k == "last_dur") c.last_thermal.duration = FloatDuration(K23D(v));
  else if (k == "t_circ") c.time_circling = FloatDuration(K23D(v));
  else if (k == "gain_total") c.total_height_gain = K23D(v);
  else if (k == "circ_pct") c.circling_percentage = K23D(v);
  else if (k == "circ_climb_pct") c.circling_climb_percentage = K23D(v);
  else if (k == "nc_climb_pct") c.noncircling_climb_percentage = K23D(v);
  else if (k == "task_valid") c.task_stats.task_valid = v != 0;
  else if (k == "task_vario") c.task_stats.total.vario.value = K23D(v);
  else if (k == "next_leg") c.next_leg_eq_thermal = K23D(v);
  else if (k == "stf_mode") s.stf_switch.stf_mode = (TriState)(uint8_t)v;
  else if (k == "as_av") K23V(b.airspeed_available, v);
  else if (k == "tas") b.true_airspeed = K23D(v);
  else if (k == "turn") c.turn_rate_heading_smoothed = Angle::Degrees(K23D(v));
  else if (k == "auto_mc") s.task.auto_mc = v != 0;
  else if (k == "mc") s.polar.glide_polar_task.SetMC(K23D(v));
  else if (k == "vblock") c.common_stats.V_block = K23D(v);
  else if (k == "cht_av") K23V(b.engine.cht_temperature_available, v);
  else if (k == "cht") b.engine.cht_temperature = Temperature::FromKelvin(K23D(v));
  else if (k == "egt_av") K23V(b.engine.egt_temperature_available, v);
  else if (k == "egt") b.engine.egt_temperature = Temperature::FromKelvin(K23D(v));
  else if (k == "rps_av") K23V(b.engine.revolutions_per_second_available, v);
  else if (k == "rps") b.engine.revolutions_per_second = (float)K23D(v);
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "vario") UpdateInfoBoxVario(d);
  else if (f == "netto") UpdateInfoBoxVarioNetto(d);
  else if (f == "t30") UpdateInfoBoxThermal30s(d);
  else if (f == "tlavg") UpdateInfoBoxThermalLastAvg(d);
  else if (f == "tlgain") UpdateInfoBoxThermalLastGain(d);
  else if (f == "tltime") UpdateInfoBoxThermalLastTime(d);
  else if (f == "taall") UpdateInfoBoxThermalAllAvg(d);
  else if (f == "tavg") UpdateInfoBoxThermalAvg(d);
  else if (f == "tgain") UpdateInfoBoxThermalGain(d);
  else if (f == "ttime") UpdateInfoBoxThermalTime(d);
  else if (f == "tratio") UpdateInfoBoxThermalRatio(d);
  else if (f == "ncratio") UpdateInfoBoxNonCirclingClimbRatio(d);
  else if (f == "vdist") UpdateInfoBoxVarioDistance(d);
  else if (f == "nextleg") UpdateInfoBoxNextLegEqThermal(d);
  else if (f == "stf") UpdateInfoBoxSTFSwitch(d);
  else if (f == "circd") UpdateInfoBoxCircleDiameter(d);
  else if (f == "mcr") { InfoBoxContentMacCready x; x.Update(d); }
  else if (f == "cht") UpdateInfoBoxContentCHT(d);
  else if (f == "egt") UpdateInfoBoxContentEGT(d);
  else if (f == "rpm") UpdateInfoBoxContentRPM(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
