#pragma once
#include "k27_rec.hpp"
namespace UI { class SingleWindow; }
inline void dlgQuickMenuShowModal(UI::SingleWindow &, void *) { k27_rec("dlgQuickMenuShowModal"); }
