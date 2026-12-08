// k23-Pruefhilfe: DateTime::now() liefert die Zeit aus der Generator-Eingabe (deterministisch), alles andere ist das Original.
#pragma once
#include <ctime>
extern std::time_t k23_now;
#define now k23_now_unused
#include_next "time/DateTime.hpp"
#undef now
namespace DateTime { static inline std::time_t now() { return k23_now; } }
