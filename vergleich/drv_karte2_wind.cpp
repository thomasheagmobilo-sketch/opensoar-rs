// Treiber karte2_wind: ruft den ORIGINAL-WindArrowRenderer (Renderer/WindArrowRenderer.cpp, Look/WindArrowLook.cpp,
// Renderer/TextInBox.cpp) gegen die Aufzeichnungs-Canvas (ref/rec). Ausgabe je Fall: die aufgezeichneten Befehle,
// getrennt durch " | " ("EMPTY" bei leerem Log). Gebaut mit OpenGL-Merkmalen (ENABLE_OPENGL, 16-Bit-BulkPixelPoint),
// IEEE-Massstab, ohne Release-Asserts.
// Eingabe (eine Zeile): wind MODE UNIT SCALE1024 PENSCALE VPTSCALE TEXTPAD FONTH BOLD INVERSE
//   | SCREENANGLE(hex) POSX POSY RCL RCT RCR RCB STYLE
//   | WINDAVAIL BEARING(hex) NORM(hex) SRC EXTAVAIL EBEARING(hex) ENORM(hex)
//   | BRUSHIDX WIDTH LENGTH TAIL OFFSET ARRSCALE
// MODE 0: Draw(..., DerivedInfo, MoreData, MapSettings); 1: Draw(..., SpeedVector, Brush); 2: DrawArrow.
#include "k2_common.hpp"
#include "NMEA/Derived.hpp"
#include "NMEA/MoreData.hpp"
#include "MapSettings.hpp"
#include "Units/Units.hpp"
#include "Renderer/WindArrowRenderer.cpp"
#include "Look/WindArrowLook.cpp"

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "wind") { std::cout << "\n"; continue; }
    unsigned mode, unit, fonth, bold, inverse;
    in >> mode >> unit >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::text_padding
       >> fonth >> bold >> inverse;
    std::string bar; in >> bar;
    std::string sa = tk(in); int px, py, rl, rt, rr, rb; unsigned style;
    in >> px >> py >> rl >> rt >> rr >> rb >> style; in >> bar;
    unsigned wa, src, ea; std::string wb, wn, eb, en;
    in >> wa >> wb >> wn >> src >> ea >> eb >> en; in >> bar;
    unsigned bidx, width, length, tail; int offset; unsigned arrscale;
    in >> bidx >> width >> length >> tail >> offset >> arrscale;

    Units::current.wind_speed_unit = Unit(unit);
    Font font; font.Set(fonth, bold != 0, false);
    WindArrowLook look; look.Initialise(font, inverse != 0);
    Canvas canvas;
    WindArrowRenderer renderer(look);
    Angle screen_angle = Angle::Native(h2d(sa));
    PixelPoint pos(px, py);
    PixelRect rc(rl, rt, rr, rb);
    WindArrowStyle st = WindArrowStyle(style);

    Brush custom(Color(0x12, 0x34, 0x56, 0x33)), hollow;
    const Brush *brushes[] = {&look.arrow_brush, &look.arrow_brush_extern, &look.arrow_brush_instantaneous, &custom, &hollow};
    const Brush &brush = *brushes[bidx % 5];

    if (mode == 0) {
      DerivedInfo *calc = mk<DerivedInfo>(); MoreData *basic = mk<MoreData>(); MapSettings *ms = mk<MapSettings>();
      calc->wind_available.Clear();
      if (wa) { calc->wind_available.Update(TimeStamp{FloatDuration{1}}); }
      calc->wind = SpeedVector(Angle::Native(h2d(wb)), h2d(wn));
      calc->wind_source = DerivedInfo::WindSource(src);
      basic->external_instantaneous_wind_available.Clear();
      if (ea) basic->external_instantaneous_wind_available.Update(TimeStamp{FloatDuration{1}});
      basic->external_instantaneous_wind = SpeedVector(Angle::Native(h2d(eb)), h2d(en));
      ms->wind_arrow_style = st;
      renderer.Draw(canvas, screen_angle, pos, rc, *calc, *basic, *ms);
    } else if (mode == 1) {
      renderer.Draw(canvas, screen_angle, SpeedVector(Angle::Native(h2d(wb)), h2d(wn)), pos, rc, st, brush);
    } else {
      renderer.DrawArrow(canvas, pos, screen_angle, width, length, tail, st, offset, arrscale, brush);
    }
    emit_log();
  }
}
