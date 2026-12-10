// Treiber karte4_compass: ORIGINAL CompassRenderer + MapLook-Stummel (Kompass-Stifte/-Pinsel, ref/karte4_stub) gegen die
// Aufzeichnungs-Canvas. Ausgabe je Fall: aufgezeichnete Befehle, getrennt durch " | " ("EMPTY" bei leerem Log).
// Eingabe: cp SCALE1024 PENSCALE VPTSCALE VDPI | MODE ANGLE(hex) | A B C D
// MODE 0: Draw(angle, PixelRect(A,B,C,D)); 1: Draw(angle, PixelPoint(A,B)); 2: wie 1, vorher die vier Stifte/Pinsel aufzeichnen.
#include "k3_common.hpp"
#include "Look/MapLook.hpp"
#include "Renderer/CompassRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "cp") { std::cout << "\n"; continue; }
    in >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi;
    std::string bar; in >> bar;
    unsigned mode; in >> mode; std::string ang = tk(in); in >> bar;
    int a, b, c, d; in >> a >> b >> c >> d;
    MapLook look; look.Initialise();
    CompassRenderer r(look);
    Canvas canvas;
    Angle screen_angle = Angle::Native(h2d(ang));
    if (mode == 2) {
      canvas.Select(look.compass_pen); canvas.Select(look.compass_triangle_pen);
      canvas.Select(look.compass_brush); canvas.Select(look.compass_triangle_brush);
    }
    if (mode == 0) r.Draw(canvas, screen_angle, PixelRect(a, b, c, d));
    else r.Draw(canvas, screen_angle, PixelPoint(a, b));
    emit_log();
  }
}
