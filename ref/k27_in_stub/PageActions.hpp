#pragma once
#include "k27_rec.hpp"
namespace PageActions {
inline void Restore() { k27_rec("PageActions::Restore"); }
inline void ShowTrafficRadar() { k27_rec("PageActions::ShowTrafficRadar"); }
inline void ShowThermalAssistant() { k27_rec("PageActions::ShowThermalAssistant"); }
}
