#pragma once
#include "UIState.hpp"
#include "MapSettings.hpp"
#include "PageSettings.hpp"
struct K26UiSettings { PageSettings pages; };   // nur der Teil, den PageActions liest
struct MainWindow;
extern UIState k26_ui_state; extern K26UiSettings k26_ui_settings; extern MapSettings k26_map_settings; extern MainWindow k26_main_window_obj;
namespace CommonInterface {
inline const UIState &GetUIState() noexcept { return k26_ui_state; }
inline UIState &SetUIState() noexcept { return k26_ui_state; }
inline const K26UiSettings &GetUISettings() noexcept { return k26_ui_settings; }
inline const MapSettings &GetMapSettings() noexcept { return k26_map_settings; }
inline MapSettings &SetMapSettings() noexcept { return k26_map_settings; }
inline MainWindow *const main_window = &k26_main_window_obj;
}
