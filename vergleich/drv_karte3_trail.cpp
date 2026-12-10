// Treiber karte3_trail: ORIGINAL TrailRenderer + TrailLook + Ramp gegen die Aufzeichnungs-Canvas.
// Zeile "tr": tr MODE S1024 PENSCALE VPTSCALE VDPI | TYPE LEN SCALING DRIFTEN | MAPSCALE LON LAT ANGLE W H OX OY
//   | MINTIME POSX POSY LOCAV BLON BLAT BTIME WINDAV WBEAR WNORM | N (LON LAT TIME ALT VARIO DRIFT)*N   (Doubles hex)
// MODE 0: Draw(Vollform mit Settings); 1: Draw(canvas, tc, projection, min_time); 2: LoadTrace(alle)+Draw(canvas, projection);
//       3: DrawTraceVector(ContestTraceVector, bis 10 Punkte); 4: DrawTriangle (genau 5 Punkte); 5: nur TrailLook zeichnen.
// Zeile "rp": rp BITS NRAMP (H R G B)*NRAMP | NH H*NH  -> Farben je H
#include "k3_common.hpp"
#include "NMEA/Derived.hpp"
#include "NMEA/MoreData.hpp"
#include "MapSettings.hpp"
#include "Projection/Projection.cpp"
#include "Projection/WindowProjection.cpp"
#include "ui/canvas/Ramp.cpp"
#include "Look/TrailLook.cpp"
#include "Renderer/TrailRenderer.cpp"

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ == "rp") {
      unsigned bits, n; in >> bits >> n;
      std::vector<ColorRamp> r(n);
      for (auto &c : r) { int h, rr, g, b; in >> h >> rr >> g >> b; c.h = (short)h; c.color = RGB8Color(rr, g, b); }
      std::string bar; in >> bar; unsigned nh; in >> nh;
      for (unsigned i = 0; i < nh; i++) {
        int h; in >> h;
        RGB8Color c = ColorRampLookup(h, r.data(), n, bits);
        char buf[16]; std::snprintf(buf, sizeof buf, "%02x%02x%02x;", c.Red(), c.Green(), c.Blue());
        std::cout << buf;
      }
      std::cout << "\n";
      continue;
    }
    if (typ != "tr") { std::cout << "\n"; continue; }
    unsigned mode;
    in >> mode >> Layout::scale_1024 >> Layout::pen_width_scale >> Layout::vpt_scale >> Layout::vdpi;
    std::string bar; in >> bar;
    unsigned ty, len, sc, dr; in >> ty >> len >> sc >> dr; in >> bar;
    std::string msc = tk(in), glon = tk(in), glat = tk(in), ang = tk(in); unsigned w, h; int ox, oy;
    in >> w >> h >> ox >> oy; in >> bar;
    std::string mint = tk(in); int px, py; unsigned locav; in >> px >> py >> locav;
    std::string blon = tk(in), blat = tk(in), btime = tk(in); unsigned windav; in >> windav;
    std::string wbear = tk(in), wnorm = tk(in); in >> bar;
    unsigned n; in >> n;

    TrailSettings settings;
    std::memset(&settings, 0, sizeof settings);
    settings.type = (TrailSettings::Type)ty;
    settings.length = (TrailSettings::Length)len;
    settings.scaling_enabled = sc != 0;
    settings.wind_drift_enabled = dr != 0;
    TrailLook look; look.Initialise(settings);

    TraceComputer tc;
    for (unsigned i = 0; i < n; i++) {
      std::string lo = tk(in), la = tk(in); unsigned t; in >> t; std::string alt = tk(in), var = tk(in); unsigned drift; in >> drift;
      GeoPoint g(Angle::Native(h2d(lo)), Angle::Native(h2d(la)));
      tc.full.push_back(TracePoint(g, std::chrono::duration<unsigned>(t), h2d(alt), h2d(var), drift));
    }

    WindowProjection W;
    W.SetScale(h2d(msc)); W.SetGeoLocation(GeoPoint(Angle::Native(h2d(glon)), Angle::Native(h2d(glat))));
    W.SetScreenAngle(Angle::Native(h2d(ang))); W.SetScreenSize(PixelSize(w, h)); W.SetScreenOrigin(ox, oy);
    W.UpdateScreenBounds();

    Canvas canvas;
    TrailRenderer rr(look);
    TimeStamp min_time{FloatDuration(h2d(mint))};
    if (mode == 0) {
      MoreData *basic = mk<MoreData>(); DerivedInfo *calc = mk<DerivedInfo>();
      if (locav) basic->location_available.Update(TimeStamp{FloatDuration(1)});
      basic->location = GeoPoint(Angle::Native(h2d(blon)), Angle::Native(h2d(blat)));
      basic->time = TimeStamp{FloatDuration(h2d(btime))};
      if (windav) calc->wind_available.Update(TimeStamp{FloatDuration(1)});
      calc->wind.bearing = Angle::Native(h2d(wbear)); calc->wind.norm = h2d(wnorm);
      rr.Draw(canvas, tc, W, min_time, dr != 0, PixelPoint(px, py), *basic, *calc, settings);
      rec::Emit("TRN " + rec::U((unsigned)rr.trace.size()));
    } else if (mode == 1) {
      rr.Draw(canvas, tc, W, min_time);
      rec::Emit("TRN " + rec::U((unsigned)rr.trace.size()));
    } else if (mode == 2) {
      bool ok = rr.LoadTrace(tc);
      rec::Emit("LOAD " + rec::U(ok ? 1u : 0u) + " " + rec::U((unsigned)rr.trace.size()));
      rr.Draw(canvas, W);
    } else if (mode == 3 || mode == 4) {
      TracePointVector v; tc.full.GetPoints(v);
      ContestTraceVector cv; cv.clear();
      for (unsigned i = 0; i < v.size() && i < (mode == 4 ? 5u : 10u); i++) { ContestTracePoint c; c.time = v[i].GetTime(); c.location = v[i].GetLocation(); cv.push_back(c); }
      canvas.Select(look.trace_pen);
      if (mode == 3) rr.DrawTraceVector(canvas, W, cv); else if (cv.size() == 5) rr.DrawTriangle(canvas, W, cv); else rec::Emit("SKIP");
    } else {
      for (unsigned i = 0; i < 15; i++) { canvas.Select(look.trail_pens[i]); canvas.Select(look.scaled_trail_pens[i]); canvas.Select(look.trail_brushes[i]); rec::Emit("W " + rec::U(look.trail_widths[i])); }
      canvas.Select(look.trace_pen);
    }
    emit_log();
  }
}
