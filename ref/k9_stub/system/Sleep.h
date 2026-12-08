// Testattrappe fuer system/Sleep.h (k9): ::Sleep schlaeft nicht, der Treiber zeichnet die Millisekunden auf.
#pragma once
void k9_sleep_ms(unsigned ms) noexcept;  // im Treiber definiert
inline void Sleep(unsigned ms) noexcept { k9_sleep_ms(ms); }
