// Treiber k1_wind: ruft das ORIGINAL-C++ (WindComputer: CirclingWind, WindEKFGlue/WindEKF, WindStore,
// WindMeasurementList; Compute, ComputeHeadWind, Select) zustandsbehaftet auf.
// Gebaut mit -fno-access-control (private Member werden mit ausgegeben) und ohne Release-Asserts (wie Android).
// Kopf: TYP circ zig ext polar_kind bugs ballast nsteps ; Schritt-Format siehe k1_common.hpp
//   e: 0 turn_rate_deg/s 1 g_load 2 ext_bearing 3 ext_norm 4 man_bearing 5 man_norm
//   f2: 0 flying 2 circling 3 acc_available 4 acc_real 5 ext_avail 6 man_avail 7 WindComputer::Reset()
#include "k1_common.hpp"
#include "Computer/Wind/Computer.hpp"
#include "Computer/Wind/Settings.hpp"
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Geo/SpeedVector.hpp"
#include "Computer/Wind/MeasurementList.hpp"

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

static void sv(std::string &o, const SpeedVector &v) { k1_ang(o, v.bearing); k1_d(o, v.norm); }


// Fall-Typ "liste": WindMeasurementList direkt gefuettert. Zeile: liste n op...  mit
//   A time bearing_deg norm alt quality (addMeasurement) | G now alt (getWind) | L now (getLeastImportantItem) | R (Reset)
// Ausgabe je Schritt: Anzahl, FNV-Hash ueber alle Eintraege (vector.x/y, quality, time, altitude), bei G/L Ergebnis; am Ende voller Inhalt in Hex.
static void list_case(std::istringstream &in, std::string &o) {
  unsigned n; in >> n;
  auto *wl = mk<WindMeasurementList>();
  auto ts = [](const std::string &t) { return TimeStamp(FloatDuration(k1_h2d(t))); };
  for (unsigned s = 0; s < n; s++) {
    std::string op, a, b, c, d; in >> op;
    o += ";";
    if (op == "A") {
      unsigned q; in >> a >> b >> c >> d >> q;
      wl->addMeasurement(ts(a), SpeedVector(Angle::Degrees(k1_h2d(b)), k1_h2d(c)), k1_h2d(d), q);
    } else if (op == "G") {
      in >> a >> b; bool f = false; Vector v = wl->getWind(ts(a), k1_h2d(b), f);
      k1_d(o, v.x); k1_d(o, v.y); k1_i(o, f);
    } else if (op == "L") {
      in >> a; unsigned i = wl->getLeastImportantItem(ts(a)); k1_i(o, i);
      k1_i(o, wl->measurements[i].Score(ts(a)));
    } else { wl->Reset(); }
    k1_i(o, wl->measurements.size());
    uint64_t hm = 0; for (size_t r = 0; r < wl->measurements.size(); r++) { auto &m = wl->measurements[r];
      hm = k1_mix(hm, m.vector.x); hm = k1_mix(hm, m.vector.y); hm = k1_mix(hm, m.quality);
      hm = k1_mix(hm, m.time.ToDuration().count()); hm = k1_mix(hm, m.altitude); }
    k1_i(o, (long long)(hm >> 1));
  }
  o += " |";
  for (size_t r = 0; r < wl->measurements.size(); r++) { auto &m = wl->measurements[r];
    k1_d(o, m.vector.x); k1_d(o, m.vector.y); k1_i(o, m.quality); k1_ts(o, m.time); k1_d(o, m.altitude); }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    std::string typ; in >> typ;
    if (typ == "liste") { std::string o; list_case(in, o); std::cout << o << "\n"; continue; }
    unsigned circ, zig, ext, pk, n; std::string bugs, ballast;
    in >> circ >> zig >> ext >> pk >> bugs >> ballast >> n;
    GlidePolar gp = pk ? GlidePolar(1.0, k1_h2d(bugs), k1_h2d(ballast)) : GlidePolar::Invalid();
    WindSettings ws; std::memset(&ws, 0, sizeof ws);
    ws.circling_wind = circ; ws.zig_zag_wind = zig; ws.external_wind = ext;
    ws.manual_wind_available.Clear();
    auto *wc = mk<WindComputer>(); wc->Reset();
    auto *basic = mk<MoreData>(); basic->Reset();
    auto *calc = mk<DerivedInfo>(); calc->Reset();

    std::string o;
    for (unsigned s = 0; s < n; s++) {
      K1Step st; if (!k1_read_step(in, st)) { o += " FEHLER"; break; }
      k1_apply(*basic, st);
      calc->flight.flying = st.f2 & 1;
      calc->circling = (st.f2 >> 2) & 1;
      calc->turn_rate = Angle::Degrees(st.e[0]);
      basic->acceleration.available = (st.f2 >> 3) & 1;
      basic->acceleration.real = (st.f2 >> 4) & 1;
      basic->acceleration.g_load = st.e[1];
      basic->external_wind = SpeedVector(Angle::Degrees(st.e[2]), st.e[3]);
      if ((st.f2 >> 5) & 1) basic->external_wind_available.Update(basic->clock); else basic->external_wind_available.Clear();
      ws.manual_wind = SpeedVector(Angle::Degrees(st.e[4]), st.e[5]);
      if ((st.f2 >> 6) & 1) ws.manual_wind_available.Update(basic->clock); else ws.manual_wind_available.Clear();
      if ((st.f2 >> 7) & 1) wc->Reset();

      wc->Compute(ws, gp, *basic, *calc);
      wc->ComputeHeadWind(*basic, *calc);
      wc->Select(ws, *basic, *calc);

      o += ";";
      sv(o, calc->estimated_wind); k1_val(o, calc->estimated_wind_available);
      sv(o, calc->wind); k1_val(o, calc->wind_available); k1_i(o, (long long)calc->wind_source);
      k1_d(o, calc->head_wind); k1_val(o, calc->head_wind_available);
      k1_i(o, wc->ekf_active);
      auto &cw = wc->circling_wind;
      k1_val(o, cw.last_track_available); k1_val(o, cw.last_ground_speed_available);
      k1_i(o, cw.circle_count); k1_i(o, cw.active); k1_ang(o, cw.current_circle); k1_ang(o, cw.last_track);
      k1_i(o, cw.samples.size());
      uint64_t hs = 0; for (size_t r = 0; r < cw.samples.size(); r++) {
        hs = k1_mix(hs, cw.samples[r].time.ToDuration().count()); hs = k1_mix(hs, cw.samples[r].vector.bearing.Native());
        hs = k1_mix(hs, cw.samples[r].vector.norm); }
      k1_i(o, (long long)(hs >> 1));
      auto &eg = wc->wind_ekf;
      k1_d(o, eg.ekf.X[0]); k1_d(o, eg.ekf.X[1]); k1_d(o, eg.ekf.X[2]); k1_d(o, eg.ekf.k);
      k1_i(o, eg.reset_pending); k1_val(o, eg.last_ground_speed_available); k1_val(o, eg.last_airspeed_available);
      k1_i(o, eg.i); k1_ts(o, eg.time_blackout);
      auto &st2 = wc->wind_store;
      k1_d(o, st2._lastAltitude); k1_i(o, st2.updated); k1_ts(o, st2.update_clock);
      k1_i(o, st2.windlist.measurements.size());
      uint64_t hm = 0; for (size_t r = 0; r < st2.windlist.measurements.size(); r++) { auto &m = st2.windlist.measurements[r];
        hm = k1_mix(hm, m.vector.x); hm = k1_mix(hm, m.vector.y); hm = k1_mix(hm, m.quality);
        hm = k1_mix(hm, m.time.ToDuration().count()); hm = k1_mix(hm, m.altitude); }
      k1_i(o, (long long)(hm >> 1));
    }
    std::cout << o << "\n";
  }
}
