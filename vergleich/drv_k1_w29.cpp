// Treiber k1_w29: ruft das ORIGINAL-C++ fuer die von keinem Treiber ausgefuehrten Computer-Zweige auf
// (w26.md Abschnitt 3, Punkte 5 und 7). Eine Zeile = ein Fall: TYP n op...; Gleitkommawerte als Hex.
#include "k1_common.hpp"
#include "Computer/WaveComputer.hpp"
#include "Computer/WaveSettings.hpp"
#include "Computer/WaveResult.hpp"
#include "Computer/GroundSpeedComputer.hpp"
#include "Computer/ClimbAverageCalculator.hpp"
#include "Computer/AverageVarioComputer.hpp"
#include "Computer/FlyingComputer.hpp"
#include "Computer/CirclingComputer.hpp"
#include "Computer/Wind/WindEKFGlue.hpp"
#include "Computer/Wind/MeasurementList.hpp"
#include "NMEA/FlyingState.hpp"
#include "Navigation/Aircraft.hpp"
#include "Geo/SpeedVector.hpp"

template <class T> static T *mk() {
  void *p = ::operator new(sizeof(T)); std::memset(p, 0, sizeof(T)); return new (p) T();
}

static std::istream *IN;
static double rd() { std::string t; *IN >> t; return k1_h2d(t); }
static unsigned ru() { unsigned v = 0; *IN >> v; return v; }
static TimeStamp ts(double v) { return TimeStamp(FloatDuration(v)); }
static GeoPoint rg() { double lat = rd(), lon = rd(); return k1_geo(lat, lon); }
static void V(Validity &v, bool on, TimeStamp clock) { if (on) v.Update(clock); else v.Clear(); }

static uint64_t mixw(uint64_t h, const WaveInfo &w) {
  const double a[] = { w.location.longitude.Native(), w.location.latitude.Native(), w.a.longitude.Native(),
                       w.a.latitude.Native(), w.b.longitude.Native(), w.b.latitude.Native(),
                       w.normal.Native(), w.time.ToDuration().count() };
  for (double d : a) h = k1_mix(h, d);
  return h;
}

static void welle(std::string &o, unsigned n) {
  auto *wc = mk<WaveComputer>();
  WaveResult res; std::memset(&res, 0, sizeof res); res.Clear();
  auto *b = mk<NMEAInfo>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "W") {
      WaveInfo w; w.location = rg(); w.a = rg(); w.b = rg(); w.normal = Angle::Degrees(rd()); w.time = ts(rd());
      wc->waves.push_front(w);
      continue;
    }
    const unsigned f = ru();
    const double t = rd();
    const TimeStamp clock = ts(t);
    b->clock = clock; b->time = clock;
    b->location = rg();
    b->netto_vario = rd();
    V(b->netto_vario_available, f & 1, clock);
    V(b->total_energy_vario_available, f & 2, clock);
    V(b->noncomp_vario_available, f & 4, clock);
    V(b->pressure_altitude_available, f & 8, clock);
    V(b->baro_altitude_available, f & 16, clock);
    V(b->gps_altitude_available, f & 32, clock);
    V(b->location_available, f & 64, clock);
    V(b->time_available, f & 128, clock);
    FlyingState fl; std::memset(&fl, 0, sizeof fl); fl.Reset();
    fl.flying = !(f & 256); fl.release_time = ts(1);
    WaveSettings st; std::memset(&st, 0, sizeof st); st.enabled = !(f & 512);
    wc->Compute(*b, fl, res, st);
    uint64_t h = 0, hl = 0;
    for (const auto &w : res.waves) h = mixw(h, w);
    for (const auto &w : wc->waves) hl = mixw(hl, w);
    k1_i(o, res.waves.size()); k1_i(o, wc->waves.size()); k1_i(o, h >> 1); k1_i(o, hl >> 1);
  }
}

static void gsp(std::string &o, unsigned n) {
  auto *gc = mk<GroundSpeedComputer>();
  auto *b = mk<NMEAInfo>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "R") { gc = mk<GroundSpeedComputer>(); continue; }   // Original hat kein Reset(); der Port-reset() muss dem Konstruktor gleichen
    const unsigned f = ru();
    const double t = rd();
    b->clock = ts(t); b->time = ts(t);
    b->location = rg();
    V(b->ground_speed_available, f & 1, b->clock);
    V(b->location_available, f & 64, b->clock);
    V(b->time_available, f & 128, b->clock);
    gc->Compute(*b);
    k1_d(o, b->ground_speed); k1_val(o, b->ground_speed_available);
  }
}

static void cac(std::string &o, unsigned n) {
  auto *c = mk<ClimbAverageCalculator>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "R") c->Reset();
    else if (op == "G") { double t = rd(), alt = rd(), avg = rd(); k1_d(o, c->GetAverage(ts(t), alt, FloatDuration(avg))); }
    else { double now = rd(), age = rd(); k1_i(o, c->Expired(ts(now), FloatDuration(age))); }
  }
}

static void avar(std::string &o, unsigned n) {
  auto *c = mk<AverageVarioComputer>(); c->Reset();
  auto *b = mk<MoreData>();
  auto *v = mk<VarioInfo>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    b->time = ts(rd()); b->brutto_vario = rd(); b->netto_vario = rd();
    const unsigned circ = ru(), last = ru();
    c->Compute(*b, circ, last, *v);
    k1_d(o, v->average); k1_d(o, v->netto_average);
  }
}

static void flug(std::string &o, unsigned n) {
  auto *fc = mk<FlyingComputer>(); fc->Reset();
  FlyingState fl; std::memset(&fl, 0, sizeof fl); fl.Reset();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "F") fc->Finish(fl, ts(rd()));
    else {
      const double tko = rd();
      AircraftState st; st.Reset();
      st.time = ts(rd()); st.ground_speed = rd(); st.altitude = rd(); st.location = rg();
      const double dt = rd();
      fc->Compute(tko, st, FloatDuration(dt), fl);
    }
    k1_i(o, fl.flying); k1_i(o, fl.on_ground); k1_d(o, fl.flight_time.count()); k1_ts(o, fl.takeoff_time);
    k1_ts(o, fl.release_time); k1_ts(o, fl.landing_time); k1_d(o, fl.far_distance);
  }
}

static void pc(std::string &o, unsigned n) {
  auto *cc = mk<CirclingComputer>(); cc->Reset();
  auto *b = mk<MoreData>();
  auto *ci = mk<CirclingInfo>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "P") {
      ci->time_cruise = FloatDuration(rd()); ci->time_circling = FloatDuration(rd());
      ci->time_climb_circling = FloatDuration(rd()); ci->time_climb_noncircling = FloatDuration(rd());
      continue;
    }
    const unsigned f = ru();
    const double t = rd();
    b->clock = ts(t < 1e15 && t > 0 ? t : 1.); b->time = ts(t);
    V(b->time_available, f & 128, b->clock);
    b->gps_vario = rd();
    FlyingState fl; std::memset(&fl, 0, sizeof fl); fl.Reset(); fl.flying = f & 1;
    ci->circling = f & 2; ci->turning = f & 4;
    cc->PercentCircling(*b, fl, *ci);
    k1_d(o, ci->time_cruise.count()); k1_d(o, ci->time_circling.count()); k1_d(o, ci->total_height_gain);
    k1_d(o, ci->circling_percentage); k1_d(o, ci->circling_climb_percentage); k1_d(o, ci->noncircling_climb_percentage);
  }
}

static void ekf(std::string &o, unsigned n) {
  auto *g = mk<WindEKFGlue>(); g->Reset();
  auto *b = mk<NMEAInfo>();
  auto *d = mk<DerivedInfo>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    const unsigned f = ru();
    const double t = rd();
    b->clock = ts(t);
    b->ground_speed = rd(); b->track = Angle::Degrees(rd()); b->true_airspeed = rd();
    V(b->track_available, true, b->clock); V(b->ground_speed_available, true, b->clock);
    V(b->airspeed_available, true, b->clock); b->airspeed_real = true;
    d->flight.flying = f & 1;
    const auto r = g->Update(*b, *d);
    k1_i(o, r.quality);
    if (r.quality > 0) { k1_ang(o, r.wind.bearing); k1_d(o, r.wind.norm); }
    k1_i(o, g->i); k1_i(o, g->reset_pending); k1_ts(o, g->time_blackout);
  }
}

static void ml(std::string &o, unsigned n) {
  auto *wl = mk<WindMeasurementList>();
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    if (op == "A") {
      double t = rd(), bearing = rd(), norm = rd(), alt = rd(); unsigned q = ru();
      wl->addMeasurement(ts(t), SpeedVector(Angle::Degrees(bearing), norm), alt, q);
    } else if (op == "S") {
      WindMeasurement m; m.time = ts(rd()); m.quality = ru(); const double now = rd();
      k1_i(o, m.Score(ts(now)));
    } else {
      uint64_t h = 0;
      for (const auto &m : wl->measurements) { h = k1_mix(h, m.vector.x); h = k1_mix(h, m.quality); h = k1_mix(h, m.time.ToDuration().count()); }
      k1_i(o, wl->measurements.size()); k1_i(o, h >> 1);
    }
  }
}

// NMEAInfo::ExpireWallClock: UpdateClock() nimmt die echte Uhr, deshalb nur Gueltigkeiten ausgeben
// (die Uhr nur ohne alive, dort bleibt sie unveraendert).
static void ewc(std::string &o, unsigned n) {
  for (unsigned s = 0; s < n; s++) {
    std::string op; *IN >> op;
    const unsigned f = ru(); const double clock = rd(), t = rd();
    auto b = mk<NMEAInfo>();
    b->Reset();
    b->clock = ts(clock);
    if (f & 1) b->alive.Update(ts(t));
    if (f & 2) b->time_available.Update(ts(t));
    b->gps.nonexpiring_internal_gps = f & 4;
    b->ExpireWallClock();
    k1_i(o, (bool)b->alive); k1_i(o, (bool)b->time_available); k1_i(o, b->gps.nonexpiring_internal_gps);
    if (!(f & 1)) k1_d(o, b->clock.ToDuration().count());
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    IN = &in;
    std::string typ; unsigned n = 0; in >> typ >> n;
    std::string o = typ;
    if (typ == "welle") welle(o, n);
    else if (typ == "gs") gsp(o, n);
    else if (typ == "cac") cac(o, n);
    else if (typ == "av") avar(o, n);
    else if (typ == "flug") flug(o, n);
    else if (typ == "pc") pc(o, n);
    else if (typ == "ekf") ekf(o, n);
    else if (typ == "ml") ml(o, n);
    else if (typ == "ewc") ewc(o, n);
    puts(o.c_str());
  }
}
