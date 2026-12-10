#pragma once
#include "k27_rec.hpp"
class GlueMapWindow {
public:
  void CloseCoPilotMainMenu() { k27_rec("CloseCoPilotMainMenu"); }
  bool OpenCoPilotMainMenu() { k27_rec("OpenCoPilotMainMenu"); return k27_open_ok; }
};
