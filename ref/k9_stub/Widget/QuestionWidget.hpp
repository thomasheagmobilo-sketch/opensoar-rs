// k9-Pruefhilfe: QuestionWidget als Attrappe (Text + benannte Schaltflaechen mit Rueckruf).
#pragma once
#include <cstdio>
#include <functional>
#include <string>
#include <utility>
#include <vector>
extern void k9_log(const std::string &s);
inline std::string k9_hex(const std::string &s) { if (s.empty()) return "-"; std::string r; char b[4]; for (unsigned char c : s) { std::snprintf(b, sizeof b, "%02x", c); r += b; } return r; }
class Widget { public: virtual ~Widget() noexcept = default; };
class QuestionWidget : public Widget {
public:
  std::string message;
  std::vector<std::pair<std::string, std::function<void()>>> buttons;
  explicit QuestionWidget(const char *m) : message(m) {}
  void SetMessage(const char *m) { message = m; k9_log("sm:" + k9_hex(message)); }
  void AddButton(const char *caption, std::function<void()> cb) { buttons.emplace_back(caption, std::move(cb)); }
};
