// k25-Pruefhilfe: Verkehrs-Widget nur mit den zwei Lesern
#pragma once
class Widget { public: virtual ~Widget() = default; };
class TrafficWidget : public Widget { public: bool auto_zoom = false, north_up = false; bool GetAutoZoom() const noexcept { return auto_zoom; } bool GetNorthUp() const noexcept { return north_up; } };
