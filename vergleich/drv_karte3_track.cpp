// Treiber karte3_track: ORIGINAL TrackLineRenderer (+ MapLook-Stummel aus ref/rec) gegen die Aufzeichnungs-Canvas.
// Eingabe: tl MODE S1024 PEN VPT | DGT WINDREL | MAPSCALE LON LAT ANG W H OX OY | PX PY
//   | TRKAV HDGAV ASAV TRACK HEADING LON LAT TAS | RATE CIRC WINDAV WBEAR WNORM   (Doubles hex)
// MODE 0: Draw(canvas, screen_angle=ANG, track, pos); MODE 1: Draw(canvas, projection, pos, basic, calc, settings, wind_relative)
#include "k3_common.hpp"
#include "NMEA/Derived.hpp"
#include "NMEA/MoreData.hpp"
#include "MapSettings.hpp"
#include "Projection/Projection.cpp"
#include "Projection/WindowProjection.cpp"
#include "Look/MapLook.hpp"
#include "Renderer/TrackLineRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ != "tl") { std::cout << "\n"; continue; }
    unsigned mode;
    in >> mode >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale;
    std::string bar; in >> bar;
    unsigned dgt, wrel; in >> dgt >> wrel; in >> bar;
    std::string msc = tk(in), glon = tk(in), glat = tk(in), ang = tk(in); unsigned w, h; int ox, oy;
    in >> w >> h >> ox >> oy; in >> bar;
    int px, py; in >> px >> py; in >> bar;
    unsigned trkav, hdgav, asav; in >> trkav >> hdgav >> asav;
    std::string trk = tk(in), hdg = tk(in), blon = tk(in), blat = tk(in), tas = tk(in); in >> bar;
    unsigned circ, windav; std::string rate = tk(in); in >> circ >> windav;
    std::string wbear = tk(in), wnorm = tk(in);

    MapLook look; look.Initialise();
    WindowProjection W;
    W.SetScale(h2d(msc)); W.SetGeoLocation(GeoPoint(Angle::Native(h2d(glon)), Angle::Native(h2d(glat))));
    W.SetScreenAngle(Angle::Native(h2d(ang))); W.SetScreenSize(PixelSize(w, h)); W.SetScreenOrigin(ox, oy);
    W.UpdateScreenBounds();

    Canvas canvas;
    TrackLineRenderer rr(look);
    if (mode == 0) {
      rr.Draw(canvas, Angle::Native(h2d(ang)), Angle::Native(h2d(trk)), PixelPoint(px, py));
    } else {
      MoreData *basic = mk<MoreData>(); DerivedInfo *calc = mk<DerivedInfo>(); MapSettings *ms = mk<MapSettings>();
      const TimeStamp one{FloatDuration(1)};
      if (trkav) basic->track_available.Update(one);
      if (hdgav) basic->attitude.heading_available.Update(one);
      if (asav) basic->airspeed_available.Update(one);
      basic->track = Angle::Native(h2d(trk)); basic->attitude.heading = Angle::Native(h2d(hdg));
      basic->location = GeoPoint(Angle::Native(h2d(blon)), Angle::Native(h2d(blat)));
      basic->true_airspeed = h2d(tas);
      calc->turn_rate_heading_smoothed = Angle::Native(h2d(rate));
      calc->circling = circ != 0;
      if (windav) calc->wind_available.Update(one);
      calc->wind.bearing = Angle::Native(h2d(wbear)); calc->wind.norm = h2d(wnorm);
      ms->display_ground_track = (DisplayGroundTrack)dgt;
      rr.Draw(canvas, W, PixelPoint(px, py), *basic, *calc, *ms, wrel != 0);
    }
    emit_log();
  }
}
