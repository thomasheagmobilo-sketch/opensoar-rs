// Treiber karte4_scale: ORIGINAL MapScaleRenderer + OverlayLook (+ Projektion, Formatter aus libref, Font/MaskedIcon-Stummel
// aus ref/rec) gegen die Aufzeichnungs-Canvas. Ausgabe je Fall: aufgezeichnete Befehle, getrennt durch " | " ("EMPTY" bei leerem Log).
// Eingabe: ms SCALE1024 PENSCALE VPTSCALE VDPI TEXTPAD | FONTH BOLD | W H SCALE(hex) LON(hex) LAT(hex)
//   | 11 Einheiten (UnitSetting) | RL RT RR RB | MODE
// MODE 0: RenderMapScale; 1: OverlayLook::Initialise + Stifte (crosshair) und Icon-Groessen aufzeichnen, dann RenderMapScale.
#include "k3_common.hpp"
#include "Units/Units.hpp"
#include "Units/Settings.hpp"
#include "Geo/GeoPoint.hpp"
#include "Projection/Projection.cpp"
#include "Projection/WindowProjection.cpp"
#include "Look/OverlayLook.cpp"
#include "Renderer/MapScaleRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "ms") { std::cout << "\n"; continue; }
    in >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi >> Layout::text_padding;
    std::string bar; in >> bar;
    unsigned fh, bold; in >> fh >> bold; in >> bar;
    unsigned w, h; std::string sc, lon, lat; in >> w >> h >> sc >> lon >> lat; in >> bar;
    int a[11]; for (int i = 0; i < 11; i++) in >> a[i]; in >> bar;
    int rl, rt, rr, rb; in >> rl >> rt >> rr >> rb; in >> bar;
    unsigned mode; in >> mode;

    UnitSetting us;
    us.distance_unit = (Unit)a[0]; us.altitude_unit = (Unit)a[1]; us.temperature_unit = (Unit)a[2]; us.speed_unit = (Unit)a[3];
    us.vertical_speed_unit = (Unit)a[4]; us.wind_speed_unit = (Unit)a[5]; us.task_speed_unit = (Unit)a[6]; us.pressure_unit = (Unit)a[7];
    us.wing_loading_unit = (Unit)a[8]; us.mass_unit = (Unit)a[9]; us.rotation_unit = (Unit)a[10];
    Units::SetConfig(us);

    Font font, bold_font;
    font.Set(fh, false, false); bold_font.Set(fh, bold != 0, false);
    OverlayLook look; look.Initialise(font, bold_font);
    WindowProjection *proj = mk<WindowProjection>();
    proj->SetScreenSize(PixelSize(w, h));
    proj->SetScale(h2d(sc));
    proj->SetGeoLocation(GeoPoint(Angle::Native(h2d(lon)), Angle::Native(h2d(lat))));
    Canvas canvas;
    if (mode == 1) {
      canvas.Select(look.crosshair_pen); canvas.Select(look.crosshair_pen_alias);
      rec::Emit("SIZES " + rec::U(look.map_scale_left_icon.GetSize().width) + " " + rec::U(look.map_scale_left_icon.GetSize().height) + " "
                + rec::U(look.map_scale_right_icon.GetSize().width) + " " + rec::U(look.map_scale_right_icon.GetSize().height));
    }
    RenderMapScale(canvas, *proj, PixelRect(rl, rt, rr, rb), look);
    emit_log();
  }
}
