// k25-Pruefhilfe: Hauptfenster nur mit Vollbild und Flavour-Widget
#pragma once
#include "Gauge/BigTrafficWidget.hpp"
#include <cstring>
class MainWindow { public: bool fullscreen = false; TrafficWidget *traffic = nullptr;
  bool GetFullScreen() const noexcept { return fullscreen; }
  Widget *GetFlavourWidget(const char *flavour) noexcept { return std::strcmp(flavour, "Traffic") == 0 ? traffic : nullptr; } };
