#pragma once
#include "k26_log.hpp"
#include "MapWindow/GlueMapWindow.hpp"
#include "Widget.hpp"
extern GlueMapWindow k26_map_obj;
struct MainWindow {
  GlueMapWindow *ActivateMap() { k26_note("ActivateMap"); return &k26_map_obj; }
  void SetBottomWidget(Widget *w) { k26_note(w == nullptr ? "SetBottomWidget(null)" : (std::string("SetBottomWidget(") + w->Id() + ")").c_str()); }
  void SetFullScreen(bool f) { k26_note(f ? "SetFullScreen(1)" : "SetFullScreen(0)"); }
  void DeferredRestorePage() { k26_note("DeferredRestorePage"); }
};
