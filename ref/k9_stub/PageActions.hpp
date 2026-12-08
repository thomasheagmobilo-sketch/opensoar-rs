// k9-Pruefhilfe: PageActions mit genau einem unteren Widget (wie MainWindow::SetBottomWidget: ein neues ersetzt und zerstoert das alte).
#pragma once
#include <memory>
#include <string>
#include "Widget/QuestionWidget.hpp"
extern std::unique_ptr<Widget> k9_bottom;
namespace PageActions {
inline void SetCustomBottom(Widget *w) {
  auto *q = static_cast<QuestionWidget *>(w);
  std::string m = "cb:" + k9_hex(q->message) + ":";
  for (size_t i = 0; i < q->buttons.size(); ++i) { std::string n = q->buttons[i].first; for (auto &c : n) if (c == ' ') c = '_'; m += (i ? "," : "") + n; }
  k9_log(m);
  k9_bottom.reset(w);
}
inline void RestoreBottom() {
  k9_log("rb");
  k9_bottom.reset();
}
}
