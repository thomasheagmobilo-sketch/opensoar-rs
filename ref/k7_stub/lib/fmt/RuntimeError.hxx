// Ersatz fuer lib/fmt/RuntimeError.hxx (nur FmtRuntimeError, ohne fmt)
#pragma once
#include <stdexcept>
#include <string>
#include <string_view>
inline std::runtime_error FmtRuntimeError(const char *, std::string_view s) {
  return std::runtime_error(std::string("Error from server: ") + std::string(s));
}
