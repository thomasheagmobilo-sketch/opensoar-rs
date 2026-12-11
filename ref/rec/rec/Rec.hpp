// karte2: Aufzeichnung der Zeichenbefehle. Ein Fall = eine Zeile, Befehle mit " | " getrennt.
#pragma once
#include <string>
#include <string_view>
#include <cstdio>
#include <cstring>
#include <cstdint>

namespace rec {

/** der gemeinsame Strom: Canvas-Befehle und GL-Aufrufe in Aufrufreihenfolge */
std::string &Log() noexcept;

inline void Emit(const std::string &cmd) {
  std::string &l = Log();
  if (!l.empty()) l += " | ";
  l += cmd;
}

inline std::string D(long long v) { return std::to_string(v); }
inline std::string U(unsigned long long v) { return std::to_string(v); }

inline std::string HexBytes(std::string_view s) {
  static const char *h = "0123456789abcdef";
  std::string o;
  for (unsigned char c : s) { o += h[c >> 4]; o += h[c & 15]; }
  if (o.empty()) o = "-";
  return o;
}

inline std::string HexD(double d) {
  uint64_t u; std::memcpy(&u, &d, 8);
  char b[24]; std::snprintf(b, sizeof b, "%016llx", (unsigned long long)u); return b;
}

inline std::string HexF(float d) {
  uint32_t u; std::memcpy(&u, &d, 4);
  char b[16]; std::snprintf(b, sizeof b, "%08x", u); return b;
}

inline std::string Hex4(unsigned v) {
  char b[16]; std::snprintf(b, sizeof b, "%04X", v); return b;
}

} // namespace rec
