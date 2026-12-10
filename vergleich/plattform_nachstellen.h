// EINZIGE Stelle, an der Referenztreiber Plattform-Schalter setzen oder loeschen (__APPLE__, ANDROID, __ANDROID__,
// KOBO, __linux__). vorab.sh meldet rot, wenn ein Treiber oder Bauskript das selbst tut.
// Bewusst ohne Include-Schutz: jedes #include fuehrt genau die vorher per PN_... verlangten Schritte aus.
//
// Ganze Plattform nachstellen (vor dem ersten Original-Kopf):
//   PN_LINUX  Linux-Zweig: weder Apple noch Android noch Kobo (Rust: Platform::LINUX)
//   PN_KOBO   wie PN_LINUX, dazu KOBO
// Einzelschritte, um nur einen Teil des Originals anders zu uebersetzen:
//   PN_APPLE_AUS / PN_APPLE_ZURUECK
//   PN_ANDROID_AUS / PN_ANDROID_ZURUECK   (nur ANDROID, der Schalter des OpenSoar-Baus; __ANDROID__ bleibt)
//   PN_KOBO_AN                            (nur KOBO dazu, die Rechnerschalter bleiben)
//   PN_LINUX_AN                           (__linux__ auch auf dem Mac)
//   PN_LINUX_AUS / PN_LINUX_ZURUECK
#if defined(PN_LINUX) || defined(PN_KOBO)
// erst alle Standardkoepfe mit den echten Schaltern des Rechners, danach umschalten
#include <algorithm>
#include <array>
#include <atomic>
#include <cassert>
#include <charconv>
#include <chrono>
#include <climits>
#include <cmath>
#include <cstdarg>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <functional>
#include <initializer_list>
#include <iostream>
#include <iterator>
#include <limits>
#include <memory>
#include <new>
#include <optional>
#include <span>
#include <sstream>
#include <string>
#include <string_view>
#include <tuple>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>
#undef __APPLE__
#undef ANDROID
#undef __ANDROID__
#undef KOBO
#ifdef PN_KOBO
#define KOBO 1
#undef PN_KOBO
#endif
#ifdef PN_LINUX
#undef PN_LINUX
#endif
#endif

#ifdef PN_KOBO_AN
#define KOBO 1
#undef PN_KOBO_AN
#endif

#ifdef PN_APPLE_AUS
#pragma push_macro("__APPLE__")
#undef __APPLE__
#undef PN_APPLE_AUS
#endif
#ifdef PN_APPLE_ZURUECK
#pragma pop_macro("__APPLE__")
#undef PN_APPLE_ZURUECK
#endif
#ifdef PN_ANDROID_AUS
#pragma push_macro("ANDROID")
#undef ANDROID
#undef PN_ANDROID_AUS
#endif
#ifdef PN_ANDROID_ZURUECK
#pragma pop_macro("ANDROID")
#undef PN_ANDROID_ZURUECK
#endif
#ifdef PN_LINUX_AN
#ifndef __linux__
#define __linux__ 1
#endif
#undef PN_LINUX_AN
#endif
#ifdef PN_LINUX_AUS
#pragma push_macro("__linux__")
#undef __linux__
#undef PN_LINUX_AUS
#endif
#ifdef PN_LINUX_ZURUECK
#pragma pop_macro("__linux__")
#undef PN_LINUX_ZURUECK
#endif
