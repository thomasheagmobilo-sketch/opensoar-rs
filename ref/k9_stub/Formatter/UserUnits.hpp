// k9-Pruefhilfe: FormatUserSpeed als Hex der Double-Bits (Einheitenumrechnung gehoert zu k6)
#pragma once
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
struct K9Text { std::string s; const char *c_str() const noexcept { return s.c_str(); } };
inline K9Text FormatUserSpeed(double v, bool = true) noexcept { std::uint64_t u; std::memcpy(&u, &v, 8); char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return K9Text{b}; }
