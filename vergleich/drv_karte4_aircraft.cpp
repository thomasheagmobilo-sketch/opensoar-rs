// Treiber karte4_aircraft: ORIGINAL AircraftRenderer + AircraftLook (Stummel: MapSettings, Bitmap/GLTexture/Shader/Path, CanvasRotateShift
// und GL-Aufrufe als Aufzeichnung, ref/karte4_stub) gegen die Aufzeichnungs-Canvas. Ausgabe je Fall: Befehle, getrennt durch " | ".
// Eingabe: ac SCALE1024 PENSCALE VPTSCALE VDPI | SYMBOL TERRAIN | BMP TW TH AW AH FLIP | ANGLE(hex) | X Y
// BMP 0: Bitmap-Datei fehlt (LoadFile wirft), 1: Datei geladen mit Texturgroessen TW TH (zugewiesen AW AH, gespiegelt FLIP).
#include "k3_common.hpp"
#include "MapSettings.hpp"
#include "Look/AircraftLook.cpp"
#include "Renderer/AircraftRenderer.cpp"

// CanvasRotateShift (ui/canvas/opengl/CanvasRotateShift.cpp): die Matrix wird als Aufzeichnung ersetzt.
CanvasRotateShift::CanvasRotateShift(PixelPoint pos, Angle angle, float scale) noexcept {
  rec::Emit("ROTSHIFT " + rec::D(pos.x) + " " + rec::D(pos.y) + " " + rec::HexF(GLfloat(angle.Radians())) + " " + rec::HexF(scale));
}
CanvasRotateShift::~CanvasRotateShift() noexcept { rec::Emit("ROTSHIFT END"); }

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "ac") { std::cout << "\n"; continue; }
    in >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi;
    std::string bar; in >> bar;
    unsigned sym, terr; in >> sym >> terr; in >> bar;
    unsigned bmp, tw, th, aw, ah, fl; in >> bmp >> tw >> th >> aw >> ah >> fl; in >> bar;
    std::string ang = tk(in); in >> bar;
    int x, y; in >> x >> y;
    k4_bitmap_available = bmp != 0; k4_tw = tw; k4_th = th; k4_aw = aw; k4_ah = ah; k4_flip = fl != 0;
    AircraftLook look; look.Initialise();
    MapSettings settings; std::memset(&settings, 0, sizeof settings);
    settings.aircraft_symbol = (AircraftSymbol)sym; settings.terrain.enable = terr != 0;
    Canvas canvas;
    AircraftRenderer::Draw(canvas, settings, look, Angle::Native(h2d(ang)), PixelPoint(x, y));
    emit_log();
  }
}
