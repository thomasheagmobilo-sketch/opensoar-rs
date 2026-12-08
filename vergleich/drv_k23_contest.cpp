// Referenz-Treiber (Welle k23b, Modul k23_contest): InfoBoxes/Content/Contest.cpp direkt aus dem Original (ohne Analyse-Dialog).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "BackendComponents.hpp"
#include "DataComponents.hpp"
#include "Widget/Widget.cpp"
#include "Widget/CallbackWidget.cpp"
#include "InfoBoxes/Content/Contest.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
BackendComponents *backend_components;
DataComponents *data_components;
static BackendComponents bc;
bool k23_apply(const std::string &k, uint64_t v) {
  auto &c = *k23_calculated; auto &s = *k23_settings;
  backend_components = &bc;
  if (k == "enable") s.contest.enable = v != 0;
  else if (k == "contest") s.contest.contest = static_cast<Contest>(v);
  else if (k == "ptm") bc.protected_task_manager = v ? reinterpret_cast<ProtectedTaskManager *>(1) : nullptr;
  else if (k.size() == 3 && k[0] == 'r' && k[1] >= '0' && k[1] <= '3') {
    auto &r = c.contest_stats.result[k[1] - '0'];
    if (k[2] == 's') r.score = K23D(v);
    else if (k[2] == 'd') r.distance = K23D(v);
    else if (k[2] == 't') r.time = FloatDuration(K23D(v));
    else return false;
  } else return false;
  return true;
}
bool k23_run(const std::string &f, InfoBoxData &d) {
  backend_components = &bc;
  if (f == "contest") InfoBoxContentContest().Update(d);
  else if (f == "speed") InfoBoxContentContestSpeed().Update(d);
  else return false;
  bc.protected_task_manager = nullptr;
  return true;
}
#include "k23_main.hpp"
