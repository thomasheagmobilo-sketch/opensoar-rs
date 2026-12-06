// Treiber karte3_bc: ORIGINAL BestCruiseArrowRenderer + TaskLook (+ MaskedIcon-Stummel aus ref/rec) gegen die
// Aufzeichnungs-Canvas. Ausgabe je Fall: aufgezeichnete Befehle, getrennt durch " | " ("EMPTY" bei leerem Log).
// Eingabe: bc MODE SCALE1024 PENSCALE VPTSCALE VDPI | SCREENANGLE(hex) BCANGLE(hex) POSX POSY
//   | TURNMODE TASKVALID VALIDITY DIST(hex) BEARING(hex) | ICONMODE IDX CENTER PX PY RCL RCT RCR RCB INVERSE
// MODE 0: Draw(angle, angle, pos); 1: Draw(calculated); 2: TaskLook::Initialise + Stifte/Pinsel zeichnen + Icon.
#include "k3_common.hpp"
#include "NMEA/Derived.hpp"
#include "Look/TaskLook.cpp"
#include "Renderer/BestCruiseArrowRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "bc") { std::cout << "\n"; continue; }
    unsigned mode;
    in >> mode >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi;
    std::string bar; in >> bar;
    std::string sa = tk(in), ba = tk(in); int px, py; in >> px >> py; in >> bar;
    unsigned tm, tv, val; std::string dist, bearing; in >> tm >> tv >> val >> dist >> bearing; in >> bar;
    unsigned imode, idx, center; int ipx, ipy, rl, rt, rr, rb; unsigned inverse;
    in >> imode >> idx >> center >> ipx >> ipy >> rl >> rt >> rr >> rb >> inverse;

    TaskLook look; look.Initialise();
    Canvas canvas;
    Angle screen_angle = Angle::Native(h2d(sa)), bc_angle = Angle::Native(h2d(ba));
    PixelPoint pos(px, py);
    if (mode == 0) {
      BestCruiseArrowRenderer::Draw(canvas, look, screen_angle, bc_angle, pos);
    } else if (mode == 1) {
      DerivedInfo *calc = mk<DerivedInfo>();
      calc->turn_mode = CirclingMode(tm);
      calc->task_stats.task_valid = tv != 0;
      GlideResult &g = calc->task_stats.current_leg.solution_remaining;
      g.validity = GlideResult::Validity(val);
      g.vector.distance = h2d(dist);
      g.cruise_track_bearing = Angle::Native(h2d(bearing));
      BestCruiseArrowRenderer::Draw(canvas, look, screen_angle, pos, *calc);
    } else {
      // Stifte und Pinsel der TaskLook (Zeichenzustand ueber Select aufzeichnen) und Icons
      const Pen *pens[] = {&look.oz_current_pen, &look.oz_active_pen, &look.oz_inactive_pen, &look.leg_active_pen,
                           &look.leg_inactive_pen, &look.arrow_active_pen, &look.arrow_inactive_pen, &look.isoline_pen,
                           &look.bearing_pen, &look.best_cruise_track_pen, &look.highlight_pen};
      for (auto *p : pens) canvas.Select(*p);
      const Brush *brushes[] = {&look.best_cruise_track_brush, &look.hbGray, &look.hbGreen, &look.hbOrange,
                                &look.hbLightGray, &look.hbNotReachableTerrain};
      for (auto *b : brushes) canvas.Select(*b);
      MaskedIcon icon;
      unsigned ids[] = {225, 226, 227, 7, 1000};
      ResourceId rid(ids[idx % 5]);
      ResourceId big(idx % 2 ? ids[(idx + 1) % 5] : 0u), ultra(idx % 3 ? ids[(idx + 2) % 5] : 0u);
      icon.LoadResource(rid, big, ultra, center != 0);
      std::string s = "SIZE " + rec::U(icon.GetSize().width) + " " + rec::U(icon.GetSize().height);
      rec::Emit(s);
      if (imode == 0) icon.Draw(canvas, PixelPoint(ipx, ipy));
      else if (imode == 1) icon.Draw(canvas, PixelRect(rl, rt, rr, rb), inverse != 0);
      rec::Emit("TSIZE " + rec::U(look.target_icon.GetSize().width) + " " + rec::U(look.target_icon.GetSize().height));
      look.target_icon.Draw(canvas, PixelPoint(ipx, ipy));
    }
    emit_log();
  }
}
