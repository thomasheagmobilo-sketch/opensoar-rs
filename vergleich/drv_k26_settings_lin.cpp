// Variante: Linux-Zweig (weder Android noch Apple) - __APPLE__ und ANDROID erst nach allen Standardkoepfen abschalten,
// danach sieht Asset.hpp (IsApple) und SystemSettings.cpp den Nicht-Apple-Fall.
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstddef>
#include <iostream>
#include <iterator>
#include <memory>
#include <new>
#include <sstream>
#include <span>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>
#include <cmath>
#include <cassert>
#include <cstdarg>
#include <climits>
#include <cwchar>
#include <limits>
#include <functional>
#include <vector>
#include <atomic>
#include <optional>
#include <variant>
#include <tuple>
#include <charconv>
#include <initializer_list>
#undef __APPLE__
// Android-CI baut mit -DANDROID: sonst waere IsAndroid() wahr und die C++-Referenz nicht der Linux-Zweig (Rust: Platform::LINUX)
#undef ANDROID
#include "drv_k26_settings.cpp"
extern "C" __attribute__((weak)) char *libintl_gettext(const char *s) { return const_cast<char *>(s); }   // Linux-Koepfe leiten gettext auf libintl; ohne Uebersetzung unveraendert
