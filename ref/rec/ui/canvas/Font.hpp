// karte2: Ersatz fuer ui/canvas/Font.hpp (ohne Schriftdatei). Textmetrik nur mit Ganzzahlen:
//   Zeichenbreite cw = (h*5+4)/8, fett (h*6+4)/8; Breite = Zahl der Nicht-Fortsetzungsbytes * cw;
//   ascent = h*4/5, capital = h*7/10, line_spacing = h. Identisch zu canvas_core/src/font_metric.rs.
#pragma once
#include "ui/dim/Size.hpp"
#include <string_view>

class Font {
  unsigned height = 0, ascent_height = 0, capital_height = 0;
  bool bold = false, italic = false, defined = false;
public:
  Font() noexcept = default;
  Font(const Font &) = delete;
  Font &operator=(const Font &) = delete;

  /** entspricht Font::Load(FontDescription): Hoehe h = -lfHeight, fett, kursiv */
  void Set(unsigned h, bool _bold, bool _italic) noexcept {
    height = h; bold = _bold; italic = _italic; defined = true;
    ascent_height = h * 4 / 5;
    capital_height = h * 7 / 10;
  }
  /** k10: Font::Load(FontDescription) fuer das ORIGINAL ChartLook.cpp (FontDescription der Nicht-GDI-Fassung) */
  template<class D> void Load(const D &d) noexcept { Set(d.GetHeight(), d.IsBold(), d.IsItalic()); }
  bool IsDefined() const noexcept { return defined; }
  bool IsBold() const noexcept { return bold; }
  bool IsItalic() const noexcept { return italic; }

  PixelSize TextSize(std::string_view text) const noexcept {
    const unsigned cw = bold ? (height * 6 + 4) / 8 : (height * 5 + 4) / 8;
    unsigned n = 0;
    for (unsigned char c : text)
      if ((c & 0xC0) != 0x80) ++n;
    return PixelSize(n * cw, height);
  }

  unsigned GetHeight() const noexcept { return height; }
  unsigned GetAscentHeight() const noexcept { return ascent_height; }
  unsigned GetCapitalHeight() const noexcept { return capital_height; }
  unsigned GetLineSpacing() const noexcept { return height; }
};
