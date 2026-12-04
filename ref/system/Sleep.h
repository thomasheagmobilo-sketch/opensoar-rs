// Prüfstütze w8c: Sleep() kehrt sofort zurück und zählt die Millisekunden (nie echte Zeit).
#pragma once
extern "C++" { inline unsigned long &w8c_sleep_total_ref() { static unsigned long t = 0; return t; } }
static inline void Sleep(unsigned ms) noexcept { w8c_sleep_total_ref() += ms; }
