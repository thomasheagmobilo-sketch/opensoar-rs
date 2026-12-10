#pragma once
#include "Widget.hpp"
#include "Components.hpp"
class CrossSectionWidget : public Widget { public: explicit CrossSectionWidget(DataComponents &) {} const char *Id() const override { return "CrossSection"; } };
