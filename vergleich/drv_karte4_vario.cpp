// Treiber karte4_vario: ORIGINAL VarioBarRenderer + VarioBarLook + TextInBox gegen die Aufzeichnungs-Canvas.
// Ausgabe je Fall: aufgezeichnete Befehle, getrennt durch " | " ("EMPTY" bei leerem Log).
// Eingabe: vb SCALE1024 PENSCALE VPTSCALE VDPI PAD | FONTH BOLD | VSPEEDUNIT | RL RT RR RB
//   | BRUTTO(hex) AVERAGE(hex) MC(hex) AVGENABLED | MODE
// MODE 0: Draw; 1: vorher alle Stifte/Pinsel der VarioBarLook zeichnen (Zeichenzustand aufzeichnen).
#include "k3_common.hpp"
#include "Renderer/LabelBlock.cpp"
#include "Renderer/TextInBox.cpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Derived.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Units/Units.hpp"
#include "Units/Settings.hpp"
#include "Formatter/UserUnits.hpp"
#include "Look/VarioBarLook.cpp"
#include "Renderer/VarioBarRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "vb") { std::cout << "\n"; continue; }
    in >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi >> Layout::text_padding;
    std::string bar; in >> bar;
    unsigned fh, bold; in >> fh >> bold; in >> bar;
    int vsunit; in >> vsunit; in >> bar;
    int rl, rt, rr, rb; in >> rl >> rt >> rr >> rb; in >> bar;
    std::string br, av, mc; unsigned avg_enabled;
    in >> br >> av >> mc >> avg_enabled; in >> bar;
    unsigned mode; in >> mode;

    UnitSetting us; us.SetDefaults();
    us.vertical_speed_unit = (Unit)vsunit;
    Units::SetConfig(us);

    Font font; font.Set(fh, bold != 0, false);
    VarioBarLook look; look.Initialise(font);
    VarioBarRenderer renderer(look);

    MoreData *basic = mk<MoreData>();
    basic->brutto_vario = h2d(br);
    DerivedInfo *calc = mk<DerivedInfo>();
    calc->average = h2d(av);
    GlidePolar *polar = mk<GlidePolar>();   // Zustand direkt setzen: der Konstruktor prueft mc >= 0 (assert), der Renderer liest nur GetMC()
    polar->mc = h2d(mc);

    Canvas canvas;
    if (mode == 1) {
      const Pen *pens[] = {&look.pen_climb, &look.pen_sink, &look.pen_mc};
      for (auto *p : pens) canvas.Select(*p);
      const Brush *brushes[] = {&look.brush_climb, &look.brush_climb_avg, &look.brush_sink, &look.brush_sink_avg, &look.brush_mc};
      for (auto *b : brushes) canvas.Select(*b);
    }
    renderer.Draw(canvas, PixelRect(rl, rt, rr, rb), *basic, *calc, *polar, avg_enabled != 0);
    emit_log();
  }
}
