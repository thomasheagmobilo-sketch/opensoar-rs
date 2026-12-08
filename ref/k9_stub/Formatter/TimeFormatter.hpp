// k9-Pruefhilfe: FormatTimespanSmart als Hex der Double-Bits
#pragma once
#include "time/FloatDuration.hxx"
#include "Formatter/UserUnits.hpp"
inline K9Text FormatTimespanSmart(FloatDuration d, unsigned max_tokens = 1, const char * = " ") noexcept { double v = d.count(); std::uint64_t u; std::memcpy(&u, &v, 8); char b[24]; std::snprintf(b, sizeof b, "T%016llx", (unsigned long long)u); return K9Text{b}; }
