// Referenz-Treiber (Welle k23b, Modul k23_team): InfoBoxes/Content/Team.cpp direkt aus dem Original (ohne Dialog, ohne HandleKey-Wirkung).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "Widget/Widget.cpp"
#include "Widget/CallbackWidget.cpp"
#include "InfoBoxes/Content/Team.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
static void put(TeamCode &t, uint64_t lo, uint64_t hi) {
  char b[10]; std::memcpy(b, &lo, 8); std::memcpy(b + 8, &hi, 2); b[9] = 0;
  std::memcpy(t.code.buffer(), b, 10);
}
bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic; auto &c = *k23_calculated; auto &s = k23_settings->team_code;
  auto &fl = b.flarm.traffic;
  static uint64_t lo_own, lo_fl, lo_tc;
  if (k == "ref") s.team_code_reference_waypoint = static_cast<int32_t>(static_cast<uint32_t>(v));
  else if (k == "fid") s.team_flarm_id = FlarmId(static_cast<uint32_t>(v));
  else if (k == "cs") { char x[4]; std::memcpy(x, &v, 4); x[3] = 0; /* wie Rust: 4 Bytes, letzte NUL */ std::memcpy(s.team_flarm_callsign.buffer(), x, 4); }
  else if (k == "tc0") lo_tc = v;
  else if (k == "tc1") put(s.team_code, lo_tc, v);
  else if (k == "own0") lo_own = v;
  else if (k == "own1") put(c.own_teammate_code, lo_own, v);
  else if (k == "fc0") lo_fl = v;
  else if (k == "fc1") put(c.flarm_teammate_code, lo_fl, v);
  else if (k == "cur") c.flarm_teammate_code_current = v != 0;
  else if (k == "avail") c.teammate_available = v != 0;
  else if (k == "vb") c.teammate_vector.bearing = Angle::Degrees(K23D(v));
  else if (k == "vd") c.teammate_vector.distance = K23D(v);
  else if (k == "trk_av") K23V(b.track_available, v);
  else if (k == "trk") b.track = Angle::Degrees(K23D(v));
  else if (k == "tn") { fl.list.clear(); for (uint64_t i = 0; i < v; i++) { fl.list.append(); fl.list.back() = FlarmTraffic(); } }
  else if (k.size() == 2 && k[0] == 't' && k[1] >= '0' && k[1] <= '2') { fl.list[k[1] - '0'].id = FlarmId(static_cast<uint32_t>(v)); }
  else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "code") InfoBoxContentTeamCode().Update(d);
  else if (f == "brg") UpdateInfoBoxTeamBearing(d);
  else if (f == "bdiff") UpdateInfoBoxTeamBearingDiff(d);
  else if (f == "dist") UpdateInfoBoxTeamDistance(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
