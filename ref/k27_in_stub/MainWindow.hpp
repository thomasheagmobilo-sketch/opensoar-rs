#pragma once
#include "k27_rec.hpp"
#include "MapWindow/GlueMapWindow.hpp"
#include "Gauge/BigTrafficWidget.hpp"
namespace UI { class SingleWindow {}; }
extern GlueMapWindow k27_map;
extern TrafficWidget k27_tw;
class MainWindow : public UI::SingleWindow {
public:
  GlueMapWindow *GetMapIfActive() { return k27_map_active ? &k27_map : nullptr; }
  void ToggleForceFLARMRadar() { k27_rec("MainWindow::ToggleForceFLARMRadar"); }
  void ToggleSuppressFLARMRadar() { k27_rec("MainWindow::ToggleSuppressFLARMRadar"); }
  void *GetFlavourWidget(const char *name) { k27_rec("GetFlavourWidget", name); return k27_has_traffic ? (void *)&k27_tw : nullptr; }
};
