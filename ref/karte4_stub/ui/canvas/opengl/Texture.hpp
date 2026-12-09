// karte4: GLTexture-Stummel (Groesse/Zuweisungsgroesse/Spiegelung aus dem Treiber; Bind wird aufgezeichnet)
#pragma once
#include "ui/dim/Size.hpp"
#include "GLES2/gl2.h"
class GLTexture {
public:
  PixelSize size{0, 0}, alloc{0, 0};
  bool flipped = false;
  const PixelSize &GetSize() const noexcept { return size; }
  const PixelSize &GetAllocatedSize() const noexcept { return alloc; }
  bool IsFlipped() const noexcept { return flipped; }
  void Bind() noexcept { glBindTexture(GL_TEXTURE_2D, 1); }
};
