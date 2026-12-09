#pragma once
class Widget { public: virtual ~Widget() = default; virtual const char *Id() const { return "Widget"; } };
