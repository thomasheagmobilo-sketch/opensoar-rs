// Referenz-Treiber (Welle k23b, Modul k23_altn): InfoBoxes/Content/Alternate.cpp direkt aus dem Original. Die Ausweichliste steht wie im
// Original im echten TaskManager (AlternateTask::alternates, per -fno-access-control befuellt), Zugriff ueber echten ProtectedTaskManager::Lease.
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "BackendComponents.hpp"
#include "DataComponents.hpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/Unordered/AlternateTask.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Task/ProtectedTaskManager.hpp"
#include "Task/ProtectedTaskManager.cpp"
#include "Task/ProtectedRoutePlanner.cpp"
#include "Task/RoutePlannerGlue.cpp"
#include "Widget/Widget.cpp"
#include "Widget/CallbackWidget.cpp"
#include "InfoBoxes/Content/Alternate.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
BackendComponents *backend_components;
DataComponents *data_components;

struct AltIn { uint64_t nm[4] = {0, 0, 0, 0}; double bearing = 0, distance = 0, altd = 0, hc = 0, ph = 0; uint64_t val = 0; };
static AltIn ex_a[8];
static uint64_t ex_na, ex_idx, ex_ptm;

bool k23_apply(const std::string &k, uint64_t v) {
  auto &b = *k23_basic;
  if (k == "track") b.track = Angle::Degrees(K23D(v));
  else if (k == "track_av") K23V(b.track_available, v);
  else if (k == "ptm") ex_ptm = v;
  else if (k == "na") ex_na = v;
  else if (k == "idx") ex_idx = v;
  else if (k.size() >= 3 && k[0] == 'a' && k[1] >= '0' && k[1] <= '7') {
    AltIn &a = ex_a[k[1] - '0']; std::string r = k.substr(2);
    if (r.size() == 2 && r[0] == 'n') a.nm[r[1] - '0'] = v;
    else if (r == "b") a.bearing = K23D(v);
    else if (r == "d") a.distance = K23D(v);
    else if (r == "ad") a.altd = K23D(v);
    else if (r == "hc") a.hc = K23D(v);
    else if (r == "ph") a.ph = K23D(v);
    else if (r == "v") a.val = v;
    else return false;
  } else return false;
  return true;
}

static std::string k23_text(const uint64_t *p) {
  std::string t;
  for (int i = 0; i < 4; i++) for (int j = 0; j < 8; j++) t.push_back((char)((p[i] >> (8 * j)) & 0xff));
  while (!t.empty() && t.back() == 0) t.pop_back();
  return t;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  TaskBehaviour tb; tb.SetDefaults();
  Waypoints wps;
  auto *tm = new TaskManager(tb, wps);
  for (uint64_t i = 0; i < ex_na; i++) {
    Waypoint w(GeoPoint(Angle::Degrees(0), Angle::Degrees(0)));
    w.name = k23_text(ex_a[i].nm);
    AlternatePoint ap(std::make_shared<Waypoint>(std::move(w)));
    auto &g = ap.solution;
    g.vector.bearing = Angle::Degrees(ex_a[i].bearing);
    g.vector.distance = ex_a[i].distance;
    g.altitude_difference = ex_a[i].altd;
    g.height_climb = ex_a[i].hc;
    g.pure_glide_height = ex_a[i].ph;
    g.validity = ex_a[i].val == 0 ? GlideResult::Validity::OK : ex_a[i].val == 1 ? GlideResult::Validity::WIND_EXCESSIVE : ex_a[i].val == 2 ? GlideResult::Validity::MACCREADY_INSUFFICIENT : GlideResult::Validity::NO_SOLUTION;
    tm->abort_task->alternates.push_back(ap);
  }
  static BackendComponents bc;
  bc.protected_task_manager = ex_ptm ? new ProtectedTaskManager(*tm, tb) : nullptr;
  backend_components = &bc;
  bool ok = true;
  if (f == "name") InfoBoxContentAlternateName(ex_idx).Update(d);
  else if (f == "gr") InfoBoxContentAlternateGR(ex_idx).Update(d);
  else ok = false;
  return ok;
}
#include "k23_main.hpp"
