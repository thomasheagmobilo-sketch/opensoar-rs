// karte3: Bitmap-Stummel. Haelt nur Ressourcennummer und eine aus der Nummer abgeleitete Groesse
// (die PNG-Pixel werden nicht verglichen). Groesse: Breite 16 + (id*37)%48, Hoehe 12 + (id*53)%40.
#pragma once
#include "ui/dim/Point.hpp"
#include "ui/dim/Size.hpp"
#include "ResourceId.hpp"
#include "system/Path.hpp"
#include "ui/canvas/opengl/Texture.hpp"
#include <stdexcept>
// karte4: Treibervorgaben fuer LoadFile (Datei vorhanden? Texturgroessen)
inline bool k4_bitmap_available = false;
inline unsigned k4_tw = 0, k4_th = 0, k4_aw = 1, k4_ah = 1;
inline bool k4_flip = false;

class Bitmap final {
  unsigned id = 0;
  PixelSize size{0, 0};
  bool defined = false;
public:
  enum class Type { STANDARD, MONO };
  GLTexture texture;
  Bitmap() noexcept = default;
  bool LoadFile(Path, Type = Type::STANDARD) {
    if (!k4_bitmap_available) throw std::runtime_error("file not found");
    texture.size = PixelSize(k4_tw, k4_th); texture.alloc = PixelSize(k4_aw, k4_ah); texture.flipped = k4_flip;
    defined = true; return true;
  }
  GLTexture *GetNative() const noexcept { return const_cast<GLTexture *>(&texture); }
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
