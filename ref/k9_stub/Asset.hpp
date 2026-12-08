// k9-Pruefhilfe: HasPointer vom Treiber gesteuert
#pragma once
extern bool k9_has_pointer;
inline bool HasPointer() noexcept { return k9_has_pointer; }
