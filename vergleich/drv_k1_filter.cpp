// Treiber k1_filter: ruft das ORIGINAL-C++ (ClimbAverageCalculator, AverageVarioComputer, GroundSpeedComputer,
// GlideRatioComputer/-Calculator, AutoQNH, CuComputer, EstimateThermalBase) zustandsbehaftet auf.
// Gebaut mit -fno-access-control (private Member werden mit ausgegeben) und ohne Release-Asserts (wie Android).
#include "k1_common.hpp"
#include "Computer/ClimbAverageCalculator.hpp"
#include "Computer/AverageVarioComputer.hpp"
#include "Computer/GroundSpeedComputer.hpp"
#include "Computer/GlideRatioComputer.hpp"
#include "Computer/AutoQNH.hpp"
#include "Computer/CuComputer.hpp"
#include "Computer/ThermalBase.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Geo/SpeedVector.hpp"

template <class T> static T *mk() {  // memset 0, dann Konstruktor (wie die App: statisch genullter Speicher)
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    unsigned aeff, qnh_time, cac_init, grc_init, nwp;
    in >> aeff >> qnh_time >> cac_init >> grc_init >> nwp;
    Waypoints wps;
    for (unsigned k = 0; k < nwp; k++) {
      std::string a, b, c; unsigned he, ty; in >> a >> b >> c >> he >> ty;
      Waypoint w(k1_geo(k1_h2d(a), k1_h2d(b)));
      w.elevation = k1_h2d(c); w.has_elevation = he != 0; w.type = (Waypoint::Type)ty; w.id = 0; w.flat_location = FlatGeoPoint(0, 0);
      wps.Append(std::move(w));
    }
    wps.Optimise();
    unsigned n; in >> n;

    auto *cac = mk<ClimbAverageCalculator>();
    auto *avc = mk<AverageVarioComputer>();
    auto *gsc = mk<GroundSpeedComputer>();
    auto *grc = mk<GlideRatioComputer>();
    AutoQNH qnh(qnh_time);
    auto *cu = mk<CuComputer>();
    auto *basic = mk<MoreData>(); basic->Reset();
    auto *calc = mk<DerivedInfo>(); calc->Reset();
    ComputerSettings settings; std::memset(&settings, 0, sizeof settings);
    settings.average_eff_time = (AverageEffTime)aeff;
    if (cac_init) cac->Reset();
    if (grc_init) grc->Reset();
    cu->Reset(); avc->Reset();

    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      k1_apply(*basic, st);
      calc->flight.flying = st.f2 & 1; calc->flight.on_ground = (st.f2 >> 1) & 1;
      calc->circling = (st.f2 >> 2) & 1; bool last_circling = (st.f2 >> 3) & 1;
      calc->terrain_valid = (st.f2 >> 4) & 1; calc->terrain_altitude = st.e[6]; calc->altitude_agl = st.e[7];
      if ((st.f2 >> 7) & 1) settings.pressure_available.Update(basic->clock); else settings.pressure_available.Clear();
      settings.forecast_temperature = Temperature::FromCelsius(20 + ((st.f2 >> 10) & 15));
      if ((st.f2 >> 5) & 1) cac->Reset();
      if ((st.f2 >> 6) & 1) grc->Reset();
      if ((st.f2 >> 8) & 1) qnh.Reset();

      if (!((st.f2 >> 9) & 1)) gsc->Compute(*basic);
      avc->Compute(*basic, calc->circling, last_circling, *calc);
      grc->Compute(*basic, *calc, *calc, settings);
      qnh.Process(*basic, *calc, settings, wps);
      cu->Compute(*basic, *calc, settings);
      double cav = cac->GetAverage(basic->time, basic->gps_altitude, FloatDuration(st.e[0]));
      bool cex = cac->Expired(TimeStamp(FloatDuration(st.c[1])), FloatDuration(st.e[1]));
      GeoPoint gl; double ga;
      EstimateThermalBase(nullptr, basic->location, st.e[2], st.e[3],
                          SpeedVector(Angle::Degrees(st.e[4]), st.e[5]), gl, ga);

      o += ";";
      k1_d(o, basic->ground_speed); k1_val(o, basic->ground_speed_available);
      k1_d(o, calc->average); k1_d(o, calc->netto_average); k1_d(o, calc->gr); k1_d(o, calc->average_gr);
      k1_i(o, grc->gr_calculator_initialised); k1_loc(o, grc->last_location); k1_d(o, grc->last_altitude);
      k1_val(o, grc->last_location_available);
      auto &gc = grc->gr_calculator;
      k1_i(o, gc.totaldistance); k1_i(o, gc.start); k1_i(o, gc.size); k1_i(o, gc.valid);
      uint64_t h = 0; for (int r = 0; r < 180; r++) { h = k1_mix(h, (double)gc.records[r].distance); h = k1_mix(h, (double)gc.records[r].altitude); }
      k1_i(o, (long long)(h >> 1));
      k1_i(o, qnh.countdown_autoqnh); k1_d(o, calc->pressure.GetPascal()); k1_val(o, calc->pressure_available);
      auto &cs = cu->cu_sonde;
      k1_d(o, cs.thermal_height); k1_d(o, cs.cloud_base); k1_i(o, cs.last_level); k1_d(o, cs.ground_height);
      k1_d(o, cs.max_ground_temperature.ToKelvin());
      uint64_t hc = 0; for (size_t r = 0; r < cs.cslevels.size(); r++) { auto &L = cs.cslevels[r];
        hc = k1_mix(hc, L.dry_temperature.ToKelvin()); hc = k1_mix(hc, L.air_temperature.ToKelvin());
        hc = k1_mix(hc, L.dewpoint.ToKelvin()); hc = k1_mix(hc, L.thermal_index.ToKelvin()); hc = k1_mix(hc, L.has_data); hc = k1_mix(hc, L.has_dewpoint);
        hc = k1_mix(hc, L.thermal_height); hc = k1_mix(hc, L.cloud_base); }
      k1_i(o, (long long)(hc >> 1));
      k1_d(o, cav); k1_i(o, cex); k1_i(o, cac->newestValIndex);
      uint64_t hh = 0; for (int r = 0; r < 40; r++) { hh = k1_mix(hh, cac->history[r].time.ToDuration().count()); hh = k1_mix(hh, cac->history[r].altitude); }
      k1_i(o, (long long)(hh >> 1));
      k1_loc(o, gl); k1_d(o, ga);
    }
    std::cout << o << "\n";
  }
}
