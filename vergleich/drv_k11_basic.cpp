// Treiber k11_basic: ruft das ORIGINAL-C++ BasicComputer (Fill/Compute) zustandsbehaftet auf.
// Kopf: basic navbaro qnh_hpa qnh_avail nsteps ; Schritt-Format siehe k1_common.hpp
//   e: 0 wind_bearing_deg 1 wind_norm 2 turn_rate_heading_deg 3 sink_rate 4 pressure_altitude
//   f2: 0 flying 1 wind_available 2 neuer GPS-Fix (last_gps = basic nach dem Schritt) 3 pressure_altitude_available
//       4 Fill(qnh,features) statt Fill(settings) 5 BasicComputer neu anlegen 6 acceleration.available 7 acceleration.real
//       8 dyn_pressure_available (e5 hPa) 9 pitot_pressure_available (e6 hPa) 10 noncomp_vario_available (e7)
#include "k1_common.hpp"
#include "Computer/BasicComputer.hpp"
#include "Geo/SpeedVector.hpp"

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ, qs; unsigned navbaro, qa, n; in >> typ >> navbaro >> qs >> qa >> n;
    double qnh = k1_h2d(qs);
    auto *cs = mk<ComputerSettings>();
    cs->features.nav_baro_altitude_enabled = navbaro;
    cs->pressure = AtmosphericPressure::HectoPascal(qnh);
    if (qa) cs->pressure_available.Update(TimeStamp(FloatDuration(1.0))); else cs->pressure_available.Clear();
    auto *bc = mk<BasicComputer>();
    auto *basic = mk<MoreData>(); basic->Reset();
    auto *last = mk<MoreData>(); last->Reset();
    auto *last_gps = mk<MoreData>(); last_gps->Reset();
    auto *calc = mk<DerivedInfo>(); calc->Reset();
    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      *last = *basic;
      k1_apply(*basic, st);
      basic->pressure_altitude = st.e[4];
      if ((st.f2 >> 3) & 1) basic->pressure_altitude_available.Update(basic->clock); else basic->pressure_altitude_available.Clear();
      basic->dyn_pressure = AtmosphericPressure::HectoPascal(st.e[5]);
      if ((st.f2 >> 8) & 1) basic->dyn_pressure_available.Update(basic->clock); else basic->dyn_pressure_available.Clear();
      basic->pitot_pressure = AtmosphericPressure::HectoPascal(st.e[6]);
      if ((st.f2 >> 9) & 1) basic->pitot_pressure_available.Update(basic->clock); else basic->pitot_pressure_available.Clear();
      basic->noncomp_vario = st.e[7];
      if ((st.f2 >> 10) & 1) basic->noncomp_vario_available.Update(basic->clock); else basic->noncomp_vario_available.Clear();
      basic->acceleration.available = (st.f2 >> 6) & 1;
      basic->acceleration.real = (st.f2 >> 7) & 1;
      calc->flight.flying = st.f2 & 1;
      calc->wind = SpeedVector(Angle::Degrees(st.e[0]), st.e[1]);
      if ((st.f2 >> 1) & 1) calc->wind_available.Update(basic->clock); else calc->wind_available.Clear();
      calc->turn_rate_heading = Angle::Degrees(st.e[2]);
      calc->sink_rate = st.e[3];
      if ((st.f2 >> 5) & 1) { bc = mk<BasicComputer>(); }
      if ((st.f2 >> 4) & 1) bc->Fill(*basic, cs->pressure_available.IsValid() ? cs->pressure : AtmosphericPressure::Zero(), cs->features);
      else bc->Fill(*basic, *cs);
      bc->Compute(*basic, *last, *last_gps, *calc);
      o += ";";
      k1_d(o, basic->nav_altitude); k1_d(o, basic->energy_height); k1_d(o, basic->TE_altitude);
      k1_d(o, basic->gps_vario); k1_val(o, basic->gps_vario_available);
      k1_d(o, basic->brutto_vario); k1_val(o, basic->brutto_vario_available);
      k1_d(o, basic->netto_vario); k1_val(o, basic->netto_vario_available);
      k1_d(o, basic->static_pressure.GetPascal()); k1_val(o, basic->static_pressure_available);
      k1_d(o, basic->pressure_altitude); k1_val(o, basic->pressure_altitude_available);
      k1_ang(o, basic->track); k1_val(o, basic->track_available);
      k1_d(o, basic->ground_speed); k1_val(o, basic->ground_speed_available);
      k1_d(o, basic->true_airspeed); k1_d(o, basic->indicated_airspeed); k1_val(o, basic->airspeed_available);
      k1_i(o, basic->airspeed_real);
      k1_ang(o, basic->attitude.heading); k1_val(o, basic->attitude.heading_available);
      k1_ang(o, basic->attitude.bank_angle); k1_val(o, basic->attitude.bank_angle_available);
      k1_ang(o, basic->attitude.pitch_angle); k1_val(o, basic->attitude.pitch_angle_available);
      k1_d(o, basic->acceleration.g_load); k1_i(o, basic->acceleration.available); k1_i(o, basic->acceleration.real);
      k1_val(o, basic->baro_altitude_available); k1_d(o, basic->baro_altitude);
      if ((st.f2 >> 2) & 1) *last_gps = *basic;
    }
    std::cout << o << "\n";
  }
}
