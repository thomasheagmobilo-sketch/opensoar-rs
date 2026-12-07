#pragma once
#include <stdexcept>
inline std::runtime_error MakeSocketError(const char *msg) { return std::runtime_error(msg); }
