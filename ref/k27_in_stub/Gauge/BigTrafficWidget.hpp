#pragma once
#include "k27_rec.hpp"
class TrafficWidget {
public:
  void ToggleAutoZoom() { k27_rec("TrafficWidget::ToggleAutoZoom"); }
  void ZoomIn() { k27_rec("TrafficWidget::ZoomIn"); }
  void ZoomOut() { k27_rec("TrafficWidget::ZoomOut"); }
  void ToggleNorthUp() { k27_rec("TrafficWidget::ToggleNorthUp"); }
  void OpenDetails() { k27_rec("TrafficWidget::OpenDetails"); }
  void SwitchData() { k27_rec("TrafficWidget::SwitchData"); }
};
