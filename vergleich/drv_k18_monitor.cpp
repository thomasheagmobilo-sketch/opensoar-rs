// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k18_monitor (Kopie k9) (C++-Referenz): src/Monitor/*.cpp und src/RateLimiter.cpp direkt eingebunden.
// Umgebung (Uhr, UI::Timer, Blackboard, PageActions/QuestionWidget, Dialoge, Ton, Meldungen, Formatierer) aus ref/k9_stub.
// Eine Zeile = ein Szenario; Operationen durch Leerzeichen, Argumente durch ':' (Doubles als Hex-Bitmuster, Texte als Hex-Bytes, "-" = leer):
//  v:<feld>:<wert..> Welt setzen | wpt:lon:lat:tp:name | asp:lon:lat:radius:name | new | tk:maxspeed:fai:aktiv:ids | cal | adv:<ns> | chk:<maske> | rst | clk:<i>
// Ausgabe je Operation: name[Ereignisse]S<Zustand>.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <memory>
#include <new>
#include <optional>
#include <sstream>
#include <string>
#include <vector>

#include "Geo/GeoPoint.hpp"
#include "Math/Angle.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "time/FloatDuration.hxx"
#include "time/Stamp.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Ordered/Settings.hpp"
#include "Engine/Task/Ordered/TaskAdvance.hpp"
#include "Engine/Task/Factory/AbstractTaskFactory.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Task/Ordered/Points/StartPoint.hpp"
#include "Engine/Task/Ordered/Points/FinishPoint.hpp"
#include "Engine/Task/Ordered/Points/IntermediatePoint.hpp"
#include "Engine/Airspace/AirspaceWarning.hpp"
#include "ui/event/Timer.hpp"
#include "Interface.hpp"
#include "Components.hpp"
#include "BackendComponents.hpp"
#include "DataComponents.hpp"
#include "PageActions.hpp"

std::int64_t k9_fake_now_ns = 1000000000;   /* muss > 0 sein (PeriodClock::IsDefined) */
std::vector<UI::Timer *> k9_timers;
MoreData *k9_basic;
DerivedInfo *k9_calculated;
K9ComputerSettings *k9_settings;
K9UISettings *k9_ui;
K9LiveBlackboard *k9_live;
std::optional<AirspaceWarning> k9_top_warning;
std::unique_ptr<Widget> k9_bottom;
bool k9_dialog_visible, k9_has_pointer;
BackendComponents *backend_components;
DataComponents *data_components;
static std::vector<std::string> EV;
void k9_log(const std::string &s) { EV.push_back(s); }
static std::vector<AirspacePtr> ASP;
int k9_airspace_index(const AbstractAirspace *a) {
  for (size_t i = 0; i < ASP.size(); ++i) if (ASP[i].get() == a) return (int)i;
  return -1;
}

#include "Monitor/WindMonitor.cpp"
#include "Monitor/TaskAdvanceMonitor.cpp"
#include "Monitor/TaskConstraintsMonitor.cpp"
#include "Monitor/MatTaskMonitor.cpp"
#include "Monitor/AirspaceWarningMonitor.cpp"
#include "Monitor/AllMonitors.cpp"
#include "Blackboard/BlackboardListener.cpp"
#include "RateLimiter.cpp"

static double DB(const std::string &s) { uint64_t u = std::strtoull(s.c_str(), nullptr, 16); double x; std::memcpy(&x, &u, 8); return x; }
static std::string TXT(const std::string &s) { std::string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)std::strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
static std::vector<std::string> split(const std::string &s, char c) { std::vector<std::string> r; std::string t; std::istringstream is(s); while (std::getline(is, t, c)) r.push_back(t); if (!s.empty() && s.back() == c) r.push_back(""); return r; }
template <class T> static T *zeroed() { void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T(); }
static void setv(Validity &v, uint64_t raw) { v.last = decltype(v.last)((uint32_t)raw); }

static void advance(int64_t ns) {
  const int64_t target = k9_fake_now_ns + ns;
  for (;;) {
    UI::Timer *best = nullptr;
    for (auto *t : k9_timers) if (t->pending && t->due_ns <= target && (!best || t->due_ns < best->due_ns)) best = t;
    if (!best) break;
    if (best->due_ns > k9_fake_now_ns) k9_fake_now_ns = best->due_ns;
    best->Fire();
  }
  k9_fake_now_ns = target;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::string OUT;
    EV.clear(); k9_timers.clear(); ASP.clear(); k9_top_warning.reset(); k9_bottom.reset();
    k9_fake_now_ns = 1000000000; k9_dialog_visible = false; k9_has_pointer = false;
    k9_basic = zeroed<MoreData>(); k9_calculated = zeroed<DerivedInfo>();
    k9_settings = zeroed<K9ComputerSettings>(); k9_ui = zeroed<K9UISettings>(); k9_live = new K9LiveBlackboard();
    auto *bc = new BackendComponents(); backend_components = bc;
    auto *dc = new DataComponents(); data_components = dc;
    auto *wps = new Waypoints(); dc->waypoints = wps;
    std::vector<WaypointPtr> ptrs;
    TaskBehaviour *tb = new TaskBehaviour(); tb->SetDefaults();
    TaskManager *tm = nullptr; ProtectedTaskManager *ptm = nullptr; ProtectedAirspaceWarningManager *pawm = new ProtectedAirspaceWarningManager();
    AllMonitors *all = nullptr;
    bool mgr = false;
    std::istringstream is(line); std::string tok;
    auto &calc = *k9_calculated; auto &basic = *k9_basic;
    while (is >> tok) {
      auto p = split(tok, ':'); const std::string &op = p[0]; std::vector<std::string> a(p.begin() + 1, p.end());
      auto U = [&](size_t i) -> uint64_t { return i < a.size() ? std::strtoull(a[i].c_str(), nullptr, 10) : 0; };
      bool ok = true;
      if (op == "v") {
        ok = !a.empty();
        if (ok) {
          const std::string &k = a[0]; std::vector<std::string> v(a.begin() + 1, a.end());
          auto UV = [&](size_t i) -> uint64_t { return i < v.size() ? std::strtoull(v[i].c_str(), nullptr, 10) : 0; };
          if (k == "wc") setv(calc.wind_available, UV(0));
          else if (k == "mw") setv(k9_settings->wind.manual_wind_available, UV(0));
          else if (k == "al") setv(calc.airspace_warnings.latest, UV(0));
          else if (k == "nta") calc.ordered_task_stats.need_to_arm = UV(0) != 0;
          else if (k == "ai") calc.ordered_task_stats.active_index = (unsigned)UV(0);
          else if (k == "tv") calc.ordered_task_stats.task_valid = UV(0) != 0;
          else if (k == "oz") calc.ordered_task_stats.inside_oz = UV(0) != 0;
          else if (k == "mat") calc.ordered_task_stats.is_mat = UV(0) != 0;
          else if (k == "tf") calc.ordered_task_stats.task_finished = UV(0) != 0;
          else if (k == "hs") calc.ordered_task_stats.start.time = UV(0) ? TimeStamp{FloatDuration{1}} : TimeStamp::Undefined();
          else if (k == "tt") calc.common_stats.task_type = UV(0) == 1 ? TaskType::ORDERED : UV(0) == 2 ? TaskType::ABORT : UV(0) == 3 ? TaskType::GOTO : TaskType::NONE;
          else if (k == "fl") calc.flight.flying = UV(0) != 0;
          else if (k == "gsa") setv(basic.ground_speed_available, UV(0));
          else if (k == "gs") basic.ground_speed = DB(v[0]);
          else if (k == "la") setv(basic.location_available, UV(0));
          else if (k == "loc") basic.location = GeoPoint(Angle::Native(DB(v[0])), Angle::Native(DB(v[1])));
          else if (k == "mgr") { mgr = UV(0) != 0; bc->airspace_warnings = mgr ? pawm : nullptr; }
          else if (k == "ptr") k9_has_pointer = UV(0) != 0;
          else if (k == "dv") k9_dialog_visible = UV(0) != 0;
          else if (k == "ed") k9_ui->enable_airspace_warning_dialog = UV(0) != 0;
          else if (k == "top") {
            k9_top_warning.reset();
            if (!v.empty() && v[0] != "-" && UV(0) < ASP.size()) {
              k9_top_warning.emplace(ConstAirspacePtr(ASP[UV(0)]));
              AirspaceWarning &w = *k9_top_warning;
              w.state = (AirspaceWarning::State)UV(1);
              w.solution = AirspaceInterceptSolution::Invalid();
              w.solution.elapsed_time = FloatDuration{DB(v[3])};
              w.expired = UV(2) != 0;
            }
          } else ok = false;
        }
      } else if (op == "wpt") {
        Waypoint wp(GeoPoint(Angle::Native(DB(a[0])), Angle::Native(DB(a[1]))));
        wp.flags.turn_point = a[2] != "0";
        wp.name = TXT(a[3]);
        ptrs.push_back(wps->Append(std::move(wp)));
      } else if (op == "asp") {
        auto as = std::make_shared<AirspaceCircle>(GeoPoint(Angle::Native(DB(a[0])), Angle::Native(DB(a[1]))), DB(a[2]));
        as->name = TXT(a[3]);
        ASP.push_back(as);
      } else if (op == "new") {
        wps->Optimise();
        tm = new (std::calloc(1, sizeof(TaskManager))) TaskManager(*tb, *wps);
        ptm = new ProtectedTaskManager(*tm);
        bc->protected_task_manager = ptm;
        all = new AllMonitors();
      } else if (op == "tk" && all) {
        OrderedTask task(*tb);
        task.SetFactory(TaskFactoryType::MAT);
        OrderedTaskSettings settings; settings.SetDefaults();
        settings.start_constraints.max_speed = DB(a[0]);
        settings.start_constraints.fai_finish = a[1] != "0";
        task.SetOrderedTaskSettings(settings);
        std::vector<size_t> ids;
        if (a[3] != "-") for (auto &s : split(a[3], ',')) ids.push_back(std::strtoul(s.c_str(), nullptr, 10));
        auto &factory = task.GetFactory();
        for (size_t i = 0; i < ids.size(); ++i) {
          WaypointPtr wp = ptrs[ids[i]];
          if (i == 0) { auto tp = factory.CreateStart(wp); if (tp) factory.Append(*tp, false); }
          else if (i + 1 == ids.size()) { auto tp = factory.CreateFinish(wp); if (tp) factory.Append(*tp, false); }
          else { auto tp = factory.CreateIntermediate(wp); if (tp) factory.Append(*tp, false); }
        }
        task.UpdateGeometry();
        tm->Commit(task);
        const_cast<OrderedTask &>(tm->GetOrderedTask()).SetActiveTaskPoint((unsigned)U(2));
      } else if (op == "cal" && all) {
        k9_live->listener->OnCalculatedUpdate(basic, calc);
      } else if (op == "adv" && all) {
        advance(std::strtoll(a[0].c_str(), nullptr, 10));
      } else if (op == "chk" && all) {
        const unsigned m = (unsigned)U(0);
        if (m & 1) all->wind.Check();
        if (m & 2) all->airspace_warnings.Check();
        if (m & 4) all->task_constraints.Check();
        if (m & 8) all->task_advance.Check();
        if (m & 16) all->mat_task.Check();
        if (m & 32) all->Check();
      } else if (op == "rst" && all) {
        all->Reset();
      } else if (op == "clk" && all) {
        auto *q = static_cast<QuestionWidget *>(k9_bottom.get());
        if (q && U(0) < q->buttons.size()) {
          auto cb = q->buttons[U(0)].second;   /* Kopie: der Rueckruf zerstoert sein Widget */
          cb();
        }
      } else ok = false;
      OUT += ok ? op : "?"; OUT += '[';
      for (size_t i = 0; i < EV.size(); ++i) { if (i) OUT += ','; OUT += EV[i]; }
      OUT += ']'; EV.clear();
      if (all) {
        std::string bottom = "-";
        if (k9_bottom) {
          auto *q = static_cast<QuestionWidget *>(k9_bottom.get());
          char owner = 'T'; int st = 0;
          if (dynamic_cast<MatTaskAddWidget *>(k9_bottom.get())) owner = 'M';
          else if (auto *aw = dynamic_cast<AirspaceWarningWidget *>(k9_bottom.get())) { owner = 'A'; st = (int)aw->state; }
          bottom = std::string(1, owner) + "." + k9_hex(q->message) + "." + std::to_string(st);
        }
        const OrderedTask &ot = tm->GetOrderedTask();
        std::string ids;
        for (unsigned i = 0; i < ot.TaskSize(); ++i) { if (i) ids += "/"; ids += std::to_string(ot.GetTaskPoint(i).GetWaypoint().id); }
        if (ids.empty()) ids = "-";
        char b[4096];
        std::snprintf(b, sizeof b, "S%lld,%u,%u,%u,%d,%u,%lld,%d,%lld,%lld,%s,%u,%u,%d,%s",
                      (long long)k9_fake_now_ns, (unsigned)all->airspace_warnings.last.last.count(),
                      (unsigned)k9_settings->wind.manual_wind_available.last.count(),
                      all->task_advance.last_active_index, (int)all->task_advance.last_need_to_arm, all->mat_task.last_id,
                      (long long)all->task_constraints.max_start_speed_clock.Elapsed().count(),
                      (int)all->timer.IsPending(), (long long)(all->timer.IsPending() ? all->timer.due_ns : 0),
                      (long long)all->clock.Elapsed().count(), bottom.c_str(),
                      ot.TaskSize(), ot.GetActiveTaskPointIndex(), (int)ot.GetTaskAdvance().IsArmed(), ids.c_str());
        OUT += b;
      }
      OUT += ' ';
    }
    std::cout << OUT << "\n";
  }
}
