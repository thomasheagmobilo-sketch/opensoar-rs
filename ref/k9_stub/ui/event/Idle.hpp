// k9-Pruefhilfe
#pragma once
#include <string>
extern void k9_log(const std::string &s);
inline void ResetUserIdle() noexcept { k9_log("ri"); }
