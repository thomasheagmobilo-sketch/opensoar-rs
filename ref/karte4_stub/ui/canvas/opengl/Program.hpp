// karte4: GLProgram-Stummel, Use() wird aufgezeichnet
#pragma once
#include "rec/Rec.hpp"
class GLProgram {
public:
  void Use() const noexcept { rec::Emit("SHADER ALPHA"); }
};
