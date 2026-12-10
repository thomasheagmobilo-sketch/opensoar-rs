// Ersatz fuer net/State.hpp (k7): Netzzustand vom Pruefer steuerbar.
#pragma once
enum class NetState { UNKNOWN, DISCONNECTED, CONNECTED, ROAMING };
inline NetState k7_netstate = NetState::UNKNOWN;
inline NetState GetNetState() { return k7_netstate; }
