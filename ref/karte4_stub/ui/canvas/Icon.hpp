// karte3: MaskedIcon wie ui/canvas/Icon.cpp (OpenGL-Zweig), mit Bitmap-Stummel und aufgezeichnetem Textur-Zeichnen:
//   GL USE texture|invert | GL ENABLE 0BE2 | GL BLENDFUNC 0302 0303 | TEXDRAW id dl dt dr db sl st sr sb | GL DISABLE 0BE2
#pragma once
#include "ui/canvas/Bitmap.hpp"
#include "ui/dim/Point.hpp"
#include "ui/dim/Size.hpp"
#include "ui/dim/Rect.hpp"
#include "ResourceId.hpp"
#include "Screen/Layout.hpp"
#include "ui/canvas/opengl/Scope.hpp"
#include "rec/Rec.hpp"

class Canvas;

class MaskedIcon {
protected:
  Bitmap bitmap;
  PixelSize size;
  PixelPoint origin;

  static unsigned IconStretchFixed10(unsigned source_dpi) noexcept {
    return Layout::VptScale(72 * 1024 * 3 / 2) / source_dpi;
  }

  void DrawTexture(const char *shader, PixelRect dest) const noexcept {
    rec::Emit(std::string("GL USE ") + shader);
    const ScopeAlphaBlend alpha_blend;
    const PixelSize bs = bitmap.GetSize();
    rec::Emit("TEXDRAW " + rec::U(bitmap.GetId()) + " " + rec::D(dest.left) + " " + rec::D(dest.top) + " " + rec::D(dest.right) + " " + rec::D(dest.bottom) + " 0 0 " + rec::U(bs.width) + " " + rec::U(bs.height));
  }

public:
  const PixelSize &GetSize() const noexcept { return size; }
  bool IsDefined() const noexcept { return bitmap.IsDefined(); }

  void LoadResource(ResourceId id, ResourceId big_id = ResourceId::Null(),
                    ResourceId ultra_id = ResourceId::Null(), bool center = true) {
    unsigned stretch = 1024;
    unsigned source_dpi = 96;
    if (Layout::vdpi >= 120) {
      if (Layout::vdpi >= 220 && ultra_id.IsDefined()) {
        id = ultra_id;
        source_dpi = 300;
      } else if (big_id.IsDefined()) {
        id = big_id;
        source_dpi = 192;
      }
      stretch = IconStretchFixed10(source_dpi);
      bitmap.Load(id);
    } else
      bitmap.Load(id);

    size = bitmap.GetSize();
    size.width = size.width * stretch >> 10;
    size.height = size.height * stretch >> 10;
    if (center) {
      origin.x = size.width / 2;
      origin.y = size.height / 2;
    } else {
      origin.x = 0;
      origin.y = 0;
    }
  }

  void Reset() noexcept { bitmap.Reset(); }

  void Draw(Canvas &, PixelPoint p) const noexcept {
    p -= origin;
    DrawTexture("texture", PixelRect(p, size));
  }

  void Draw(Canvas &, const PixelRect &rc, bool inverse) const noexcept {
    const PixelPoint position = rc.CenteredTopLeft(size);
    DrawTexture(inverse ? "invert" : "texture", PixelRect(position, size));
  }
};
