// k9-Pruefhilfe: Message::AddMessage als Ereignis. "static", weil ref/mac_stubs.cpp (stubs.o) dasselbe Symbol stark definiert
// (eine inline-Fassung wuerde vom Binder durch die stubs.o-Fassung ersetzt).
#pragma once
#include <string>
#include "Widget/QuestionWidget.hpp"
namespace Message {
static inline void AddMessage(const char *text, const char *data = nullptr) noexcept { k9_log("ms:" + k9_hex(text)); }
}
