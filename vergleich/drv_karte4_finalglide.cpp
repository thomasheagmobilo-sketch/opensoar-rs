// Treiber karte4_finalglide: ORIGINAL FinalGlideBarRenderer + FinalGlideBarLook + TaskLook (bearing_pen) + TextInBox gegen die
// Aufzeichnungs-Canvas. Ausgabe je Fall: aufgezeichnete Befehle, getrennt durch " | " ("EMPTY" bei leerem Log).
// Eingabe: fg SCALE1024 PENSCALE VPTSCALE VDPI PAD | FONTH BOLD | ALTUNIT | RL RT RR RB
//   | TASKVALID VALIDITY ALTDIFF(hex) PUREDIFF(hex) VALIDITY0 ALTDIFF0(hex) PUREDIFF0(hex) REACHABLE TERRAIN PREDICTDRIFT MC0 | MODE
// MODE 0: Draw; 1: vorher alle Stifte/Pinsel der FinalGlideBarLook zeichnen (Zeichenzustand aufzeichnen).
#include "k3_common.hpp"
#include "Renderer/LabelBlock.cpp"
#include "Renderer/TextInBox.cpp"
#include "NMEA/Derived.hpp"
#include "Units/Units.hpp"
#include "Units/Settings.hpp"
#include "Formatter/UserUnits.hpp"
#include "Look/TaskLook.cpp"
#include "Look/FinalGlideBarLook.cpp"
#include "Renderer/FinalGlideBarRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "fg") { std::cout << "\n"; continue; }
    in >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi >> Layout::text_padding;
    std::string bar; in >> bar;
    unsigned fh, bold; in >> fh >> bold; in >> bar;
    int altunit; in >> altunit; in >> bar;
    int rl, rt, rr, rb; in >> rl >> rt >> rr >> rb; in >> bar;
    unsigned tv, val, val0, reach, terr, pwd, mc0;
    std::string ad, pd, ad0, pd0;
    in >> tv >> val >> ad >> pd >> val0 >> ad0 >> pd0 >> reach >> terr >> pwd >> mc0; in >> bar;
    unsigned mode; in >> mode;

    UnitSetting us; us.SetDefaults();
    us.altitude_unit = (Unit)altunit;
    Units::SetConfig(us);

    Font font; font.Set(fh, bold != 0, false);
    TaskLook task_look; task_look.Initialise();
    FinalGlideBarLook look; look.Initialise(font);
    FinalGlideBarRenderer renderer(look, task_look);

    DerivedInfo *calc = mk<DerivedInfo>();
    calc->task_stats.task_valid = tv != 0;
    GlideResult &g = calc->task_stats.total.solution_remaining;
    g.validity = GlideResult::Validity(val);
    g.altitude_difference = h2d(ad);
    g.pure_glide_altitude_difference = h2d(pd);
    GlideResult &g0 = calc->task_stats.total.solution_mc0;
    g0.validity = GlideResult::Validity(val0);
    g0.altitude_difference = h2d(ad0);
    g0.pure_glide_altitude_difference = h2d(pd0);
    calc->common_stats.landable_reachable = reach != 0;
    calc->terrain_warning_location = terr ? GeoPoint(Angle::Zero(), Angle::Zero()) : GeoPoint::Invalid();
    GlideSettings gs; gs.predict_wind_drift = pwd != 0;

    Canvas canvas;
    if (mode == 1) {
      const Pen *pens[] = {&look.pen_above, &look.pen_below, &look.pen_below_landable, &task_look.bearing_pen};
      for (auto *p : pens) canvas.Select(*p);
      const Brush *brushes[] = {&look.brush_above, &look.brush_above_mc0, &look.brush_below, &look.brush_below_mc0,
                                &look.brush_below_landable, &look.brush_below_landable_mc0};
      for (auto *b : brushes) canvas.Select(*b);
    }
    renderer.Draw(canvas, PixelRect(rl, rt, rr, rb), *calc, gs, mc0 != 0);
    emit_log();
  }
}
