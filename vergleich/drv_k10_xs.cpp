// k10: Kreuzschnitt (Vertikalschnitt Luftraum/Gelaende). Original-Quellen direkt eingebunden (Look, Settings, Chart-/Gradient-
// Renderer, AirspaceXSRenderer, TerrainXSRenderer, CrossSectionRenderer). Ein Fall je Zeile ("xs ..."), Zeichenbefehle aus ref/rec.
// Feldfolge siehe gen_k10_xs.py. Gleitkommazahlen als Hex der Bits, Namen als Hex der Bytes ("-" = leer).
#include "k3_common.hpp"
#include <memory>
#include <vector>
#include "Look/ChartLook.cpp"
#include "Look/CrossSectionLook.cpp"
#include "Look/AirspaceLook.cpp"
#include "Renderer/AirspaceRendererSettings.cpp"
#include "Renderer/AirspacePreviewRenderer.cpp"
#include "Renderer/GradientRenderer.cpp"
#include "Renderer/ChartRenderer.cpp"
#include "CrossSection/AirspaceXSRenderer.cpp"
#include "CrossSection/TerrainXSRenderer.cpp"
#include "CrossSection/CrossSectionRenderer.cpp"
#include "Terrain/RasterTerrain.hpp"
#include "NMEA/Aircraft.cpp"
#include "Units/Units.hpp"
#include "Engine/Airspace/Airspaces.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspacePolygon.hpp"
#include "Engine/Airspace/AirspaceAltitude.hpp"
#include "Engine/Airspace/AirspaceActivity.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Geo/SpeedVector.hpp"

// ---- Testkarte: Zellen 1/res rad, Hoehe aus Hash(seed, Zelle); 10 % ungueltig, 5 % Wasser (-30001), Rest 0..3499
static uint64_t g_seed = 0;
static double g_res = 400.0;
static uint64_t smix(uint64_t z) {
  z += 0x9E3779B97F4A7C15ULL; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL; z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL; return z ^ (z >> 31);
}
TerrainHeight RasterMap::GetHeight(const GeoPoint &p) const noexcept {
  long long ix = (long long)std::floor(p.longitude.Native() * g_res), iy = (long long)std::floor(p.latitude.Native() * g_res);
  uint64_t h = smix(g_seed ^ ((uint64_t)ix * 0x9E3779B1ULL) ^ ((uint64_t)iy << 32) ^ ((uint64_t)iy * 0x85EBCA6BULL));
  unsigned r = h % 100;
  if (r < 10) return TerrainHeight::Invalid();
  if (r < 15) return TerrainHeight(-30001);
  return TerrainHeight((int16_t)((h >> 20) % 3500));
}

static std::istringstream *g_in;
static double N() { std::string s; *g_in >> s; return h2d(s); }
static long long I() { long long v; *g_in >> v; return v; }
static std::string S() { std::string s; *g_in >> s; return unhex(s); }
static GeoPoint GP() { double lo = N(); double la = N(); return GeoPoint(Angle::Native(lo), Angle::Native(la)); }
static AirspaceAltitude ALT() {
  AirspaceAltitude a;
  a.reference = (AltitudeReference)I();
  a.altitude = N();
  a.flight_level = N();
  a.altitude_above_terrain = N();
  return a;
}
static AirspaceActivity ACT(int code) {
  AirspaceActivity a;
  if (code == 100) a.SetWeekdays();
  else if (code == 101) a.SetWeekend();
  else a = AirspaceActivity((int8_t)code);
  return a;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    g_in = &in;
    std::string cmd; in >> cmd;
    if (cmd == "as") {
      // ToAircraftState: alle Felder als 64-Bit-Muster
      void *m1 = ::operator new(sizeof(MoreData)); std::memset(m1, 0, sizeof(MoreData)); MoreData *info = new (m1) MoreData();
      void *m2 = ::operator new(sizeof(DerivedInfo)); std::memset(m2, 0, sizeof(DerivedInfo)); DerivedInfo *calc = new (m2) DerivedInfo();
      TimeStamp one = TimeStamp(FloatDuration(1.0));
      info->time_available.Clear(); info->location_available.Clear();
      info->baro_altitude_available.Clear(); info->gps_altitude_available.Clear(); calc->wind_available.Clear();
      if (I()) info->time_available.Update(one);
      info->time = TimeStamp(FloatDuration(N()));
      if (I()) info->location_available.Update(one);
      info->location = GP();
      info->acceleration.available = I() != 0; info->acceleration.g_load = N();
      int nm = (int)I(); if (nm & 1) info->baro_altitude_available.Update(one); if (nm & 2) info->gps_altitude_available.Update(one);
      info->nav_altitude = N();
      calc->terrain_valid = I() != 0; calc->altitude_agl = N(); calc->common_stats.height_fraction_working = N();
      info->ground_speed = N(); info->true_airspeed = N(); info->brutto_vario = N(); info->netto_vario = N();
      info->track = Angle::Native(N());
      calc->flight.flying = I() != 0;
      if (I()) calc->wind_available.Update(one);
      { double wb = N(), wn = N(); calc->wind = SpeedVector(Angle::Native(wb), wn); }
      const AircraftState a = ToAircraftState(*info, *calc);
      auto B = [](double d) { uint64_t u; std::memcpy(&u, &d, 8); std::printf("%llx ", (unsigned long long)u); };
      B(a.altitude); B(a.working_band_fraction); B(a.altitude_agl); B(a.ground_speed); B(a.true_airspeed); B(a.vario); B(a.netto_vario);
      std::printf("%d ", (int)a.time.IsDefined()); if (a.time.IsDefined()) B(a.time.ToDuration().count());
      std::printf("%d ", (int)a.location.IsValid()); if (a.location.IsValid()) { B(a.location.longitude.Native()); B(a.location.latitude.Native()); }
      B(a.track.Native()); B(a.g_load); B(a.wind.bearing.Native()); B(a.wind.norm); std::printf("%d\n", (int)a.flying);
      continue;
    }
    if (cmd != "xs") { std::cout << "?\n"; continue; }
    Layout::scale_1024 = (unsigned)I(); Layout::pen_width_scale = (unsigned)I(); Layout::vpt_scale = (unsigned)I();
    Layout::font_scale = (unsigned)I(); Layout::text_padding = (unsigned)I();
    UnitSetting us; us.SetDefaults();
    us.distance_unit = (Unit)I(); us.altitude_unit = (Unit)I();
    Units::SetConfig(us);
    unsigned gh = (unsigned)I(); bool gb = I() != 0; unsigned nh = (unsigned)I(); bool nb = I() != 0;
    PixelRect rc; rc.left = (int)I(); rc.top = (int)I(); rc.right = (int)I(); rc.bottom = (int)I();
    bool inverse = I() != 0;
    double dist = N(), bear = N();
    int sv = (int)I(); GeoPoint start = GP();
    int navmode = (int)I(); double navalt = N();
    bool tvalid = I() != 0; double agl = N(), frac = N(), hmaxw = N(), hminw = N();
    int pinv = (int)I(); double mc = N(), bugs = N(), ballast = N();
    bool predict = I() != 0;
    int wav = (int)I(); double wb = N(), wn = N();
    int tmode = (int)I(); g_seed = (uint64_t)I(); g_res = (double)I();
    int db = (int)I();

    AirspaceRendererSettings *set = mk<AirspaceRendererSettings>();
    set->SetDefaults();
    set->black_outline = I() != 0;
    int nov = (int)I();
    for (int k = 0; k < nov; ++k) {
      unsigned c = (unsigned)I(); AirspaceClassRendererSettings &cs = set->classes[c];
      cs.display = I() != 0;
      unsigned bc = (unsigned)I(), fc = (unsigned)I();
      cs.border_color = RGB8Color(bc >> 16, bc >> 8, bc);
      cs.fill_color = RGB8Color(fc >> 16, fc >> 8, fc);
      cs.border_width = (unsigned)I();
      cs.fill_mode = (AirspaceClassRendererSettings::FillMode)I();
    }
    Airspaces airspaces;
    struct Pend { AirspacePtr p; int gl; double glv; int fl; double flv; };
    std::vector<Pend> pend;
    int nair = (int)I();
    for (int k = 0; k < nair; ++k) {
      int kind = (int)I();
      std::string name = S(); int cls = (int)I(), typ = (int)I();
      AirspaceAltitude b = ALT(), t = ALT(); int days = (int)I();
      Pend pe; pe.gl = (int)I(); pe.glv = N(); pe.fl = (int)I(); pe.flv = N();
      AirspacePtr p;
      if (kind == 0) {
        GeoPoint loc = GP(); double r = N();
        p = std::make_shared<AirspaceCircle>(loc, r);
      } else {
        int convex = (int)I(); int n = (int)I();
        std::vector<GeoPoint> pts;
        for (int j = 0; j < n; ++j) pts.push_back(GP());
        auto q = std::make_shared<AirspacePolygon>(pts);
        if (convex) q->MakeConvex();
        p = q;
      }
      p->SetProperties(std::move(name), (AirspaceClass)cls, (AirspaceClass)typ, b, t);
      p->SetDays(ACT(days));
      airspaces.Add(p);
      pe.p = p; pend.push_back(pe);
    }
    airspaces.Optimise();
    for (auto &pe : pend) {
      if (pe.gl) pe.p->SetGroundLevel(pe.glv);
      if (pe.fl) pe.p->SetFlightLevel(AtmosphericPressure::HectoPascal(pe.flv));
    }

    Font grid_font; grid_font.Set(gh, gb, false);
    Font name_font; name_font.Set(nh, nb, false);
    ChartLook *chart_look = new ChartLook(); chart_look->Initialise();
    CrossSectionLook *look = new CrossSectionLook(); look->Initialise(grid_font);
    AirspaceLook *alook = new AirspaceLook(); alook->Initialise(*set, name_font);

    void *mem = ::operator new(sizeof(CrossSectionRenderer)); std::memset(mem, 0, sizeof(CrossSectionRenderer));
    CrossSectionRenderer *r = new (mem) CrossSectionRenderer(*look, *alook, *chart_look, inverse);
    r->airspace_renderer.SetSettings(*set);
    TimeStamp one = TimeStamp(FloatDuration(1.0));
    r->gps_info.baro_altitude_available.Clear(); r->gps_info.gps_altitude_available.Clear();
    if (navmode & 1) r->gps_info.baro_altitude_available.Update(one);
    if (navmode & 2) r->gps_info.gps_altitude_available.Update(one);
    r->gps_info.nav_altitude = navalt;
    r->calculated_info.terrain_valid = tvalid; r->calculated_info.altitude_agl = agl;
    r->calculated_info.common_stats.height_fraction_working = frac;
    r->calculated_info.common_stats.height_max_working = hmaxw;
    r->calculated_info.common_stats.height_min_working = hminw;
    r->calculated_info.wind_available.Clear();
    if (wav) r->calculated_info.wind_available.Update(one);
    r->calculated_info.wind = SpeedVector(Angle::Native(wb), wn);
    r->glide_settings.predict_wind_drift = predict;
    GlidePolar pol(0, bugs, ballast); pol.SetMC(mc);
    if (pinv) pol = GlidePolar::Invalid();
    r->glide_polar = pol;
    r->vec = GeoVector(dist, Angle::Native(bear));
    r->start = start;
    if (!sv) r->start.SetInvalid();
    RasterTerrain terr;
    if (tmode) r->SetTerrain(&terr);
    if (db) r->SetAirspaces(&airspaces);

    Canvas canvas(PixelSize(rc.GetWidth(), rc.GetHeight()));
    rec::Log().clear();
    r->Paint(canvas, rc);
    emit_log();
  }
  return 0;
}
