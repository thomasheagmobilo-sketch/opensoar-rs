// karte3: Bitmap-Stummel. Haelt nur Ressourcennummer und eine aus der Nummer abgeleitete Groesse
// (die PNG-Pixel werden nicht verglichen). Groesse: Breite 16 + (id*37)%48, Hoehe 12 + (id*53)%40.
#pragma once
#include "ui/dim/Point.hpp"
#include "ui/dim/Size.hpp"
#include "ResourceId.hpp"

class Bitmap final {
  unsigned id = 0;
  PixelSize size{0, 0};
  bool defined = false;
public:
  enum class Type { STANDARD, MONO };
  Bitmap() noexcept = default;
  Bitmap(const Bitmap &) = delete;
  Bitmap &operator=(const Bitmap &) = delete;

  bool IsDefined() const noexcept { return defined; }
  PixelSize GetSize() const noexcept { return size; }
  unsigned GetWidth() const noexcept { return size.width; }
  unsigned GetHeight() const noexcept { return size.height; }
  unsigned GetId() const noexcept { return id; }

  bool Load(ResourceId rid, Type = Type::STANDARD) {
    id = rid.GetId();
    size = PixelSize(16 + (id * 37) % 48, 12 + (id * 53) % 40);
    defined = true;
    return true;
  }
  void Reset() noexcept { defined = false; id = 0; size = PixelSize(0, 0); }
};
