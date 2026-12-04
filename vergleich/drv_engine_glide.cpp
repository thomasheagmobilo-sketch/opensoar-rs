#include <algorithm>
#include <array>
#include <cassert>
#include <chrono>
#include <cmath>
#include <compare>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <functional>
#include <iostream>
#include <iterator>
#include <limits>
#include <map>
#include <memory>
#include <sstream>
#include <span>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <unordered_map>
#include <utility>
#include <vector>
#define private public
#define protected public
#include "Engine/GlideSolvers/GlidePolar.hpp"
#include "Engine/GlideSolvers/GlideResult.hpp"
#include "Engine/GlideSolvers/GlideSettings.hpp"
#include "Engine/GlideSolvers/GlideState.hpp"
#include "Engine/GlideSolvers/MacCready.hpp"
#include "Engine/GlideSolvers/PolarCoefficients.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "Engine/Navigation/TraceHistory.hpp"
#include "Engine/PathSolvers/Dijkstra.hpp"
#include "Engine/PathSolvers/NavDijkstra.hpp"
#include "Engine/PathSolvers/ScanTaskPoint.hpp"
#include "Engine/PathSolvers/SolverResult.hpp"
#include "Engine/Task/Points/TaskPoint.hpp"
#include "Engine/Task/Points/Type.hpp"
#include "Engine/Task/Solvers/TaskSolution.hpp"
#include "Engine/ThermalBand/ThermalBand.hpp"
#include "Engine/ThermalBand/ThermalEncounterBand.hpp"
#include "Engine/ThermalBand/ThermalEncounterCollection.hpp"
#include "Engine/ThermalBand/ThermalSlice.hpp"
#include "Engine/Util/AircraftStateFilter.hpp"
#include "Engine/Util/Gradient.hpp"
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoVector.hpp"
#include "Geo/SpeedVector.hpp"
#include "Math/Angle.hpp"
#include "NMEA/MoreData.hpp"
#include "NMEA/Validity.hpp"
#include "time/FloatDuration.hxx"
#include "time/Stamp.hpp"
#undef protected
#undef private

static void D(double x) {
  uint64_t u;
  std::memcpy(&u, &x, 8);
  std::printf("%016llx", (unsigned long long)u);
}

static double H(const std::string &s) {
  uint64_t u = std::stoull(s, nullptr, 16);
  double x;
  std::memcpy(&x, &u, 8);
  return x;
}

static std::vector<std::string> t;
static size_t ti = 0;

static double N() { return H(t[ti++]); }
static Angle AN() { return Angle::Native(N()); }
static Angle AN(double x) { return Angle::Native(x); }
static int I() { return std::stoi(t[ti++]); }
static unsigned UI() { return (unsigned)std::stoul(t[ti++]); }
static double DEC() { return std::stod(t[ti++]); }
static void B(bool v) { std::printf("%d", v ? 1 : 0); }
static void SP() { std::printf(" "); }

struct FakeTaskPoint final : public TaskPoint {
  GeoVector vec;
  double elev;

  FakeTaskPoint(GeoVector _vec, double _elev)
    : TaskPoint(TaskPointType::AST, GeoPoint::Invalid()), vec(_vec), elev(_elev) {}

  GeoVector GetVectorRemaining(const GeoPoint &) const noexcept override { return vec; }
  double GetElevation() const noexcept override { return elev; }
};

struct TestBand : public ThermalBand {
  using ThermalBand::h_min;
  using ThermalBand::dh;
  using ThermalBand::slices;
  using ThermalBand::Update;
  using ThermalBand::Decimate;
  using ThermalBand::CheckExpand;
};

struct TestEncounterBand : public ThermalEncounterBand {
  using ThermalBand::h_min;
  using ThermalBand::dh;
  using ThermalBand::slices;
};

struct LocalMap {
  struct Hash {
    std::size_t operator()(ScanTaskPoint p) const noexcept { return p.Key(); }
  };

  struct Equal {
    bool operator()(ScanTaskPoint a, ScanTaskPoint b) const noexcept {
      return a.Key() == b.Key();
    }
  };

  template<typename V>
  struct Bind : public std::unordered_map<ScanTaskPoint, V, Hash, Equal> {};
};

class TestNav final : public NavDijkstra<> {
  unsigned stages;
  unsigned mode = 0;

public:
  explicit TestNav(unsigned n, unsigned m = 0) noexcept : NavDijkstra<>(n), stages(n), mode(m) {
    std::fill(solution, solution + MAX_STAGES, 0u);
  }

  void AddEdges(const ScanTaskPoint node) noexcept override {
    const unsigned stage = node.GetStageNumber();
    const unsigned point = node.GetPointIndex();
    if (mode != 1 && stage + 1 < stages) {
      for (unsigned j = 0; j < 2; ++j)
        Link(ScanTaskPoint(stage + 1, j), node,
             10u + stage * 10u + point * 2u + j);
    }
  }

  using NavDijkstra<>::SetStageCount;
  using NavDijkstra<>::LinkStart;
  using NavDijkstra<>::DistanceGeneral;
  using NavDijkstra<>::FindStage;
  using NavDijkstra<>::FindStart;
  using NavDijkstra<>::IsFinal;
  using NavDijkstra<>::solution;
};

static GlideSettings make_settings(bool drift) {
  GlideSettings s;
  s.SetDefaults();
  s.predict_wind_drift = drift;
  return s;
}

static GlidePolar make_polar(double mc, double bugs = 1, double ballast = 0) {
  GlidePolar p(0, bugs, ballast);
  p.SetMC(mc);
  return p;
}

static void set_mc(GlidePolar &p, double mc) {
  p.SetMC(mc);
}

static ThermalSlice read_slice() {
  ThermalSlice s;
  s.w_t = N();
  s.w_n = N();
  s.n = N();
  s.time = FloatDuration{N()};
  s.dt = FloatDuration{N()};
  return s;
}

static void canonical(GlideResult &r) {
  if (!r.IsDefined()) {
    r.head_wind = 0;
    r.v_opt = 0;
    r.min_arrival_altitude = 0;
    r.vector = GeoVector::Invalid();
    r.pure_glide_min_arrival_altitude = 0;
    r.pure_glide_height = 0;
    r.pure_glide_altitude_difference = 0;
    r.cruise_track_bearing = Angle::Zero();
    r.effective_wind_angle = Angle::Zero();
    r.height_climb = 0;
    r.height_glide = 0;
    r.time_elapsed = {};
    r.time_virtual = {};
    r.altitude_difference = 0;
    r.effective_wind_speed = 0;
  } else {
    r.cruise_track_bearing = Angle::Zero();
    r.time_virtual = {};
    if (!r.IsOk()) {
      r.pure_glide_height = 0;
      r.height_climb = 0;
      r.height_glide = 0;
      r.time_elapsed = {};
      r.pure_glide_altitude_difference = 0;
      r.head_wind = 0;
      r.v_opt = 0;
    }
  }
}

static void RS(const GlideResult &r) {
  printf("%u", (unsigned)r.validity); SP();
  D(r.vector.distance); SP();
  D(r.vector.bearing.Native()); SP();
  D(r.head_wind); SP();
  D(r.v_opt); SP();
  D(r.altitude_difference); SP();
  D(r.pure_glide_height); SP();
  D(r.height_climb); SP();
  D(r.height_glide); SP();
  D(r.time_elapsed.count()); SP();
  D(r.time_virtual.count()); SP();
  B(r.IsFinalGlide());
}

static void out_rs(GlideResult r) {
  canonical(r);
  RS(r);
}

static AircraftState make_state(double time, double lat, double lon, double alt,
                                double gs, double track, double vario) {
  AircraftState s{};
  s.time = TimeStamp{FloatDuration{time}};
  s.location = GeoPoint(Angle::Native(lon), Angle::Native(lat));
  s.altitude = alt;
  s.ground_speed = gs;
  s.true_airspeed = gs;
  s.track = Angle::Native(track);
  s.vario = vario;
  s.netto_vario = vario;
  return s;
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string c, a;
    t.clear();
    ti = 0;
    while (is >> a) t.push_back(a);
    if (t.empty()) continue;
    c = t[0];
    ti = 1;
    std::printf("%s ", c.c_str());

    if (c == "glidesettings") {
      GlideSettings s;
      s.SetDefaults();
      B(s.predict_wind_drift);
    }

    else if (c == "polarcoeff") {
      const double v1 = N(), w1 = N(), v2 = N(), w2 = N(), v3 = N(), w3 = N();
      const double v4 = N(), w4 = N(), v5 = N(), w5 = N();
      const auto p1 = PolarCoefficients::From3VW(v1, v2, v3, w1, w2, w3);
      D(p1.a); SP(); D(p1.b); SP(); D(p1.c); SP();
      B(p1.IsValid()); SP();
      const auto p2 = PolarCoefficients::From2VW(v4, v5, w4, w5);
      D(p2.a); SP(); D(p2.b); SP(); D(p2.c); SP();
      const auto p3 = PolarCoefficients::Invalid();
      D(p3.a); SP(); D(p3.b); SP(); D(p3.c);
    }

    else if (c == "glidepolar") {
      const double mc = N(), bugs = N(), ballast = N(), vmax = N(), ce = N();
      const double newmc = N(), v = N(), n = N(), hw = N(), hf = N();
      const double riskg = N(), cwind = N(), nwind = N(), stfsink = N();
      GlidePolar p = make_polar(mc, bugs, ballast);
      p.SetVMax(vmax);
      p.SetCruiseEfficiency(ce);
      set_mc(p, newmc);
      D(p.GetSMin()); SP(); D(p.GetVMin()); SP(); D(p.GetVMax()); SP(); D(p.GetSMax()); SP();
      D(p.GetVBestLD()); SP(); D(p.GetSBestLD()); SP(); D(p.GetBestLD()); SP();
      D(p.GetBestGlideRatioSpeed(hw)); SP(); D(p.GetVTakeoff()); SP();
      D(p.GetCruiseEfficiency()); SP(); D(p.GetBugs()); SP(); D(p.GetBallast()); SP();
      B(p.HasBallast()); SP(); D(p.GetBallastLitres()); SP(); B(p.IsBallastable()); SP();
      D(p.GetMC()); SP(); D(p.GetInvMC()); SP(); D(p.GetTotalMass()); SP();
      D(p.GetWingLoading()); SP(); D(p.SinkRate(v)); SP(); D(p.SinkRate(v, n)); SP();
      D(p.MSinkRate(v)); SP(); D(p.GetRiskMC(hf, riskg)); SP();
      D(p.GetNextLegEqThermal(cwind, nwind)); SP(); D(p.SpeedToFly(stfsink, hw)); SP();
      D(p.GetAverageSpeed());
    }

    else if (c == "glidepolarmass") {
      const double mc = N(), wing = N(), refm = N(), emptym = N(), crewm = N();
      const double ratio = N(), litres = N();
      const double v1 = N(), w1 = N(), v2 = N(), w2 = N(), v3 = N(), w3 = N();
      GlidePolar p = make_polar(mc);
      p.SetWingArea(wing);
      p.SetReferenceMass(refm, true);
      p.SetEmptyMass(emptym, true);
      p.SetCrewMass(crewm, true);
      p.SetBallastRatio(ratio);
      p.SetBallastLitres(litres);
      p.SetCoefficients(PolarCoefficients::From3VW(v1, v2, v3, w1, w2, w3), true);
      D(p.GetTotalMass()); SP(); D(p.GetWingLoading()); SP(); D(p.GetBallastRatio()); SP();
      D(p.GetBallast()); SP(); D(p.GetBallastLitres()); SP(); D(p.SinkRate(20)); SP();
      D(p.GetCoefficients().a); SP(); D(p.GetCoefficients().b); SP(); D(p.GetCoefficients().c); SP();
      D(p.GetRealCoefficients().a); SP(); D(p.GetRealCoefficients().b); SP(); D(p.GetRealCoefficients().c);
    }

    else if (c == "glidepolarinvalid") {
      const double mc = N();
      const auto inv = GlidePolar::Invalid();
      B(inv.IsValid()); SP(); D(0.0); SP(); D(0.0); SP();
      GlidePolar p = make_polar(mc);
      p.SetInvalid();
      B(p.IsValid()); SP(); D(0.0);
    }

    else if (c == "glidepolarmisc") {
      const double mc = N(), bugs = N(), ballast = N(), dist = N(), bearing = N();
      const double htarget = N(), alt = N(), windb = N(), windn = N(), track = N();
      const double sink = N(), headwind = N(), stfsink = N(), alt2 = N();
      const double wind2b = N(), wind2n = N();
      const GlidePolar p = make_polar(mc, bugs, ballast);
      const SpeedVector wind(windb, windn);
      const SpeedVector wind2(wind2b, wind2n);
      const GeoVector vec(dist, AN(bearing));
      const GlideState task(vec, htarget, alt, wind);
      const GlideState task2(vec, htarget, alt2, wind2);
      AircraftState state{};
      state.altitude = alt2;
      state.wind = wind2;
      state.track = AN(track);
      B(p.IsGlidePossible(task)); SP();
      D(p.SpeedToFly(stfsink, headwind)); SP();
      D(p.GetLDOverGround(AN(track), wind)); SP();
      D(p.GetLDOverGround(state)); SP();
      B(p.IsGlidePossible(task2));
    }

    else if (c == "glidestate") {
      const double dist = N(), bearing = N(), htarget = N(), altitude = N();
      const double windb = N(), windn = N(), veff = N(), climbtime = N();
      const double nwindb = N(), nwindn = N();
      GlideState gs(GeoVector(dist, AN(bearing)), htarget, altitude,
                    SpeedVector(windb, windn));
      D(gs.vector.distance); SP(); D(gs.vector.bearing.Native()); SP();
      D(gs.min_arrival_altitude); SP(); D(gs.altitude_difference); SP();
      D(gs.head_wind); SP(); D(gs.effective_wind_angle.Native()); SP();
      D(gs.CalcAverageSpeed(veff)); SP(); D(gs.DriftedDistance(FloatDuration{climbtime})); SP();
      gs.CalcSpeedups(SpeedVector(nwindb, nwindn));
      D(gs.head_wind); SP(); D(gs.effective_wind_angle.Native()); SP();
      D(gs.CalcAverageSpeed(veff)); SP(); D(gs.DriftedDistance(FloatDuration{climbtime}));
    }

    else if (c == "glideresult") {
      const double mc = N(), dist = N(), bearing = N(), htarget = N();
      const double alt = N(), windb = N(), windn = N(), v = N();
      const bool flag = I() != 0;
      const double v2 = N(), dist2 = N(), bearing2 = N(), htarget2 = N();
      const double alt2 = N(), windb2 = N(), windn2 = N();
      const GlideSettings s = make_settings(flag);
      const GlidePolar p = make_polar(mc);
      const MacCready mac(s, p);
      const GlideState task1(GeoVector(dist, AN(bearing)), htarget, alt,
                             SpeedVector(windb, windn));
      const GlideState task2(GeoVector(dist2, AN(bearing2)), htarget2, alt2,
                             SpeedVector(windb2, windn2));
      GlideResult r1 = mac.SolveGlide(task1, v);
      GlideResult r2 = mac.SolveGlide(task2, v2);
      canonical(r1);
      canonical(r2);
      r1.Add(r2);
      canonical(r1);
      RS(r1); SP();
      RS(r2); SP();
      r2.Reset();
      B(r2.IsDefined()); SP(); D(r2.vector.distance);
    }

    else if (c == "instant") {
      const double mc = N(), legdist = N(), legbearing = N(), shw = N();
      const double saltdiff = N(), track = N(), gs = N(), vario = N(), v = N();
      const double windb = N(), windn = N();
      const GlidePolar p = make_polar(v);
      GlideResult self{};
      self.head_wind = shw;
      self.altitude_difference = saltdiff;
      GlideResult leg{};
      leg.vector = GeoVector(legdist, AN(legbearing));
      AircraftState ac{};
      ac.track = AN(track);
      ac.ground_speed = gs;
      ac.vario = vario;
      ac.wind = SpeedVector(windb, windn);
      D(self.InstantSpeed(ac, leg, p));
      (void)mc;
    }

    else if (c == "maccready") {
      const double mc = N(), bugs = N(), ballast = N(), dist = N(), bearing = N();
      const double htarget = N(), alt = N(), windb = N(), windn = N(), v = N();
      const double sink = N();
      const bool flag = I() != 0;
      const GlideSettings s = make_settings(flag);
      const GlidePolar p = make_polar(mc, bugs, ballast);
      const GlideState task(GeoVector(dist, AN(bearing)), htarget, alt,
                            SpeedVector(windb, windn));
      const MacCready mac(s, p);
      out_rs(mac.Solve(task)); SP();
      out_rs(mac.SolveSink(task, sink)); SP();
      out_rs(mac.SolveStraight(task)); SP();
      out_rs(mac.SolveGlide(task, v)); SP();
      out_rs(MacCready::Solve(s, p, task)); SP();
      out_rs(MacCready::SolveSink(s, p, task, sink)); SP();
      if (p.GetMC() <= 0)
        out_rs(mac.OptimiseGlide(task, false));
      else {
        GlideResult skipped{};
        skipped.Reset();
        canonical(skipped);
        out_rs(skipped);
      }
    }

    else if (c == "glidex") {
      // cova: Getter/Setter/Zweige von GlidePolar, GlideResult, GlideState (Treiber rief sie nicht auf)
      const double mc = N(), bugs = N(), ballast = N(), dist = N(), bearing = N();
      const double htarget = N(), alt = N(), windb = N(), windn = N(), gload = N();
      const double netto = N(), v = N(), rh = N(), rg = N(), bwb = N(), bwn = N();
      const double bugs2 = N(), ballast2 = N(), track = N(), litres = N();
      const bool drift = I() != 0, block = I() != 0, inv = I() != 0;
      const GlideSettings s = make_settings(drift);
      GlidePolar p = make_polar(mc, bugs, ballast);
      if (inv) p.SetInvalid();
      const GlideState task(GeoVector(dist, AN(bearing)), htarget, alt, SpeedVector(windb, windn));
      const MacCready mac(s, p);
      GlideResult r = mac.Solve(task);
      out_rs(r); SP(); out_rs(mac.SolveStraight(task)); SP();
      D(task.wind_speed_squared);
      if (!inv) {
      SP();
      GlideResult r2 = mac.SolveGlide(task, v);
      GlideResult rc = r2;
      rc.CalcDeferred();
      D(rc.IsOk() ? rc.cruise_track_bearing.Native() : 0.0); SP(); /* nicht Ok: Feld im Original uninitialisiert (UB) */
      B(r2.IsAchievable());
      if (r2.IsOk()) {   // pure_glide_height ist im Original-Konstruktor nicht initialisiert
      SP();
      D(r2.GetStartAltitude()); SP(); D(r2.GetArrivalAltitude()); SP();
      D(r2.GetArrivalAltitude(alt)); SP(); D(r2.GetArrivalAltitudeWithDrift(alt)); SP();
      D(r2.GetPureGlideAltitudeDifference(alt)); SP(); D(r2.SelectAltitudeDifference(s)); SP();
      D(r2.GlideAngleGround()); SP(); D(r2.DestinationAngleGround());
      }
      SP();
      {
        AircraftState st{};
        st.altitude = alt; st.g_load = gload; st.netto_vario = netto; st.wind = SpeedVector(windb, windn);
        D(p.SpeedToFly(st, r, block)); SP(); D(p.SpeedToFly(st, r2, !block)); SP();
        D(p.GetRiskMC(rh, rg)); SP();
        D(p.SinkRate(v, gload)); SP();
        D(p.GetLDOverGround(AN(track), SpeedVector(bwb, bwn))); SP();
        D(p.GetBestGlideRatioSpeed(bwb)); SP();
        D(p.GetWingArea()); SP(); D(p.GetReferenceMass()); SP(); D(p.GetDryMass()); SP();
        D(p.GetEmptyMass()); SP(); D(p.GetCrewMass()); SP();
        p.SetBugs(bugs2);
        D(p.GetVMin()); SP(); D(p.GetSMin()); SP(); D(p.GetBestLD()); SP(); D(p.GetVBestLD()); SP();
        p.SetBallast(ballast2);
        D(p.GetBallastLitres()); SP(); D(p.GetVMin()); SP(); D(p.GetBestLD()); SP();
        p.SetBallastLitres(litres);
        D(p.GetBallast()); SP(); D(p.GetSMin());
      }
      }
    }

    else if (c == "gluestate") {
      const double vecdist = N(), vecbearing = N(), elev = N(), min_h = N();
      const double time = N(), lat = N(), lon = N(), alt = N();
      const double windb = N(), windn = N(), sink = N();
      const FakeTaskPoint tp(GeoVector(vecdist, AN(vecbearing)), elev);
      AircraftState ac{};
      ac.time = TimeStamp{FloatDuration{time}};
      ac.location = GeoPoint(AN(lon), AN(lat));
      ac.altitude = alt;
      ac.wind = SpeedVector(windb, windn);
      const GlideSettings s = make_settings(true);
      const GlidePolar p(1.5);
      const GlideState gs = GlideState::Remaining(tp, ac, min_h);
      D(gs.vector.distance); SP(); D(gs.vector.bearing.Native()); SP();
      D(gs.min_arrival_altitude); SP(); D(gs.altitude_difference); SP(); D(gs.head_wind); SP();
      out_rs(TaskSolution::GlideSolutionRemaining(tp, ac, s, p, min_h)); SP();
      out_rs(TaskSolution::GlideSolutionSink(tp, ac, s, p, sink));
    }

    else if (c == "tasksolution") {
      const double lon1 = N(), lat1 = N(), lon2 = N(), lat2 = N();
      const double target_elev = N(), altitude = N(), windb = N(), windn = N(), mc = N();
      const bool flag = I() != 0;
      const GlideSettings s = make_settings(flag);
      const GlidePolar p = make_polar(mc);
      const GeoPoint from(AN(lon1), AN(lat1));
      const GeoPoint to(AN(lon2), AN(lat2));
      out_rs(TaskSolution::GlideSolutionRemaining(from, to, target_elev, altitude,
                                                   SpeedVector(windb, windn), s, p));
    }

    else if (c == "gradient") {
      for (unsigned i = 0; i < 3; ++i) {
        const double d = N();
        const double g = AngleToGradient(d);
        D(g); SP(); B(GradientValid(g));
        if (i != 2) SP();
      }
    }

    else if (c == "aircraft") {
      const double time = N(), lat = N(), lon = N(), alt = N(), wbf = N();
      const double agl = N(), gs = N(), tas = N(), vario = N(), netto = N();
      const double track = N(), gload = N(), windb = N(), windn = N(), flying = N();
      const double dt = DEC();
      AircraftState ac{};
      ac.time = TimeStamp{FloatDuration{time}};
      ac.location = GeoPoint(AN(lon), AN(lat));
      ac.altitude = alt;
      ac.working_band_fraction = wbf;
      ac.altitude_agl = agl;
      ac.ground_speed = gs;
      ac.true_airspeed = tas;
      ac.vario = vario;
      ac.netto_vario = netto;
      ac.track = AN(track);
      ac.g_load = gload;
      ac.wind = SpeedVector(windb, windn);
      ac.flying = flying != 0;
      B(ac.HasTime()); SP();
      ac.ResetTime();
      B(ac.HasTime()); SP();
      ac.Reset();
      B(ac.HasTime()); SP();
      ac.time = TimeStamp{FloatDuration{time}};
      ac.location = GeoPoint(AN(lon), AN(lat));
      ac.altitude = alt;
      ac.working_band_fraction = wbf;
      ac.altitude_agl = agl;
      ac.ground_speed = gs;
      ac.true_airspeed = tas;
      ac.vario = vario;
      ac.netto_vario = netto;
      ac.track = AN(track);
      ac.g_load = gload;
      ac.wind = SpeedVector(windb, windn);
      ac.flying = flying != 0;
      const auto pred = ac.GetPredictedState(FloatDuration{dt});
      D(pred.location.longitude.Native()); SP();
      D(pred.location.latitude.Native()); SP();
      D(pred.altitude); SP();
      D(pred.time.ToDuration().count()); SP();
      D(pred.track.Native()); SP();
      D(pred.ground_speed);
    }

    else if (c == "tracehistory") {
      const double clock = N(), brutto = N(), netto = N();
      MoreData basic{};
      basic.clock = TimeStamp{FloatDuration{clock}};
      basic.brutto_vario = brutto;
      basic.netto_vario = netto;
      TraceHistory th{};
      th.append(basic);
      D(th.BruttoVario.last()); SP();
      D(th.NettoVario.last()); SP();
      printf("%u", th.vario_available.ToInteger()); SP();
      B(th.vario_available.IsValid()); SP();
      printf("%u", (unsigned)th.BruttoVario.capacity()); SP();
      B(th.BruttoVario.empty()); SP();
      th.clear();
      B(th.BruttoVario.empty()); SP();
      printf("%u", th.vario_available.ToInteger());
    }

    else if (c == "tracehistory2") {
      // cova: Ringpuffer-Zustandsfolgen (push/shift/pop/peek/last, Überlauf), Validity(TimeStamp)
      const unsigned n = UI();
      TraceVariableHistory h;
      h.clear();
      for (unsigned k = 0; k < n; ++k) {
        const int op = I();
        const double val = N();
        if (op == 0 || h.empty()) h.push(val);
        else if (op == 1) { D(h.shift()); SP(); }
        else if (op == 2) { D(h.pop()); SP(); }
        else { D(h.peek()); SP(); D(h.last()); SP(); }
        unsigned cnt = 0;
        for (auto it = h.begin(); it != h.end(); ++it) ++cnt;
        printf("%u", cnt); SP(); B(h.empty()); SP();
      }
      const Validity v1(TimeStamp{FloatDuration{N()}});
      printf("%u", v1.ToInteger()); SP(); B(v1.IsValid());
    }

    else if (c == "aircraftstatefilter2") {
      // cova: Standardkonstruktor + Design(), GetPredictedState(), Rücksetz-Zweige (dt<0, dt>60, dt==0)
      const double cutoff = N(), dt = N(), t1 = N();
      const auto s1 = make_state(t1, N(), N(), N(), N(), N(), N());
      const auto s2 = make_state(t1 + dt, N(), N(), N(), N(), N(), N());
      const auto s3 = make_state(t1 + 2 * dt, N(), N(), N(), N(), N(), N());
      const double in_time = N();
      AircraftStateFilter f;
      B(f.Design(FloatDuration{cutoff})); SP();
      f.Reset(s1);
      for (const auto *s : {&s1, &s2, &s3}) {
        f.Update(*s);
        D(f.GetSpeed()); SP();
        D(f.GetBearing().Native()); SP();
        D(f.GetClimbRate()); SP();
        const AircraftState pr = f.GetPredictedState(FloatDuration{in_time});
        D(pr.location.longitude.Native()); SP(); D(pr.location.latitude.Native()); SP();
        D(pr.altitude); SP(); D(pr.ground_speed); SP(); D(pr.vario);
        if (s != &s3) SP();
      }
    }

    else if (c == "aircraftstatefilter") {
      const double cutoff = N(), dt = N(), t1 = N();
      const auto s1 = make_state(t1, N(), N(), N(), N(), N(), N());
      const auto s2 = make_state(t1 + dt, N(), N(), N(), N(), N(), N());
      const auto s3 = make_state(t1 + 2 * dt, N(), N(), N(), N(), N(), N());
      AircraftStateFilter f(cutoff);
      f.Reset(s1);
      for (const auto *s : {&s1, &s2, &s3}) {
        f.Update(*s);
        D(f.GetSpeed()); SP();
        D(f.GetBearing().Native()); SP();
        D(f.GetClimbRate()); SP();
        B(s->HasTime());
        if (s != &s3) SP();
      }
    }

    else if (c == "thermalslice") {
      const double wt = N(), wn = N(), n = N(), time = N(), dt = N();
      const double ot = N(), on = N(), on_time = N(), dh = N();
      ThermalSlice s{wt, wn, n, FloatDuration{time}, FloatDuration{dt}};
      ThermalSlice o{ot, on, 1.0, FloatDuration{on_time}, FloatDuration{on_time}};
      auto out = [](const ThermalSlice &x) {
        D(x.w_t); SP(); D(x.w_n); SP(); D(x.n); SP();
        D(x.time.count()); SP(); D(x.dt.count());
      };
      out(s); SP(); B(s.Occupied()); SP();
      s.Merge(o);
      out(s); SP();
      s.Update(o, dh);
      out(s); SP();
      s.Reset();
      out(s); SP(); B(s.Occupied());
    }

    else if (c == "thermalband") {
      const double hmin = N(), dh = N();
      TestBand band;
      band.h_min = hmin;
      band.dh = dh;
      band.slices.clear();
      for (unsigned i = 0; i < 8; ++i) band.slices.append(read_slice());
      const double uw_t = N(), un = N(), uw_n = N(), utime = N(), udt = N();
      const double high = N(), low = N();
      ThermalSlice s2{uw_t, uw_n, un, FloatDuration{utime}, FloatDuration{udt}};
      D(band.GetFloor()); SP(); D(band.GetCeiling()); SP(); D(band.GetSpacing()); SP();
      B(band.Valid()); SP();
      printf("%u", band.size()); SP();
      printf("%u", (unsigned)band.max_size()); SP();
      B(band.empty()); SP();
      D(band.GetMaxN()); SP(); D(band.GetTimeElapsed().count()); SP(); D(band.GetMaxW()); SP();
      D(band.GetSliceCenter(3)); SP(); D(band.GetSliceHeight(3)); SP();
      D(band.GetSlice(3).w_t); SP(); B(band.Occupied(3)); SP();
      band.slices[2].Update(s2, dh);
      D(band.GetSlice(2).w_t); SP(); D(band.GetSlice(2).n); SP();
      band.Decimate(true);
      printf("%u", band.size()); SP(); D(band.GetSlice(1).w_t); SP();
      TestBand other;
      other.h_min = low;
      other.dh = high - low;
      other.slices.clear();
      ThermalSlice os;
      os.Reset();
      other.slices.append(os);
      band.CheckExpand(other, true);
      D(band.h_min); SP(); D(band.dh); SP(); printf("%u", band.size()); SP();
      const unsigned last = band.size() - 1;
      D(band.GetSliceCenter(last)); SP();
      B(band.Occupied(band.size() + 2)); SP();
      band.Update(last);
      D(band.GetSlice(last).w_t); SP();
      TestBand one;
      one.h_min = low;
      one.dh = 1.0;
      one.slices.clear();
      one.slices.append(ThermalSlice{});
      one.Update(0);
      D(one.GetSlice(0).w_t);
    }

    else if (c == "thermalencounterband") {
      double tv[6], hv[6];
      for (unsigned i = 0; i < 6; ++i) {
        tv[i] = N();
        hv[i] = N();
      }
      TestEncounterBand band;
      band.Reset();  // sonst h_min/time_start uninitialisiert (Mac+Android: Müllwert, assert)
      for (unsigned i = 0; i < 6; ++i) {
        band.AddSample(TimeStamp{FloatDuration{tv[i]}}, hv[i]);
        D(band.h_min); SP();
        D(band.GetMaxW()); SP();
        printf("%u", band.size()); SP();
        D(band.GetTimeElapsed().count()); SP();
        B(band.Valid());
        if (i != 5) SP();
      }
      SP();
      band.AddSample(TimeStamp{FloatDuration{tv[5] + 100.0}}, hv[0] + 5000.0);
      D(band.h_min); SP(); D(band.dh); SP(); printf("%u", band.size());
    }

    else if (c == "thermalencountercollection") {
      std::array<ThermalSlice, 8> as;
      std::array<ThermalSlice, 4> bs;
      for (auto &s : as) s = read_slice();
      for (auto &s : bs) s = read_slice();
      const double mergeheight = N(), mergetime = N();
      TestBand a;
      a.h_min = mergeheight;
      a.dh = 100;
      a.slices.clear();
      for (const auto &s : as) a.slices.append(s);
      TestBand b;
      b.h_min = mergeheight;
      b.dh = 100;
      b.slices.clear();
      for (auto s : bs) {
        s.time = s.time + FloatDuration{mergetime};
        s.dt = s.dt + FloatDuration{mergetime};
        b.slices.append(s);
      }
      ThermalEncounterCollection coll;
      static_cast<ThermalBand &>(coll) = a;
      coll.Merge(b);
      printf("%u", coll.size()); SP();
      D(coll.GetMaxW()); SP();
      D(coll.GetTimeElapsed().count()); SP();
      D(coll.GetFloor()); SP();
      D(coll.GetCeiling()); SP();
      D(coll.GetSlice(0).w_t); SP(); D(coll.GetSlice(0).n); SP();
      D(coll.GetSlice(1).w_t); SP(); D(coll.GetSlice(1).n);
    }

    else if (c == "thermalcoll2") {
      // cova: Sammlung mit unterschiedlichen Bodenhoehen/Abstaenden, leere/ungueltige Baender, Reset
      const unsigned na = UI(), nb = UI();
      const double ha = N(), hb = N(), dha = N(), dhb = N();
      TestBand a, b;
      a.h_min = ha; a.dh = dha; a.slices.clear();
      b.h_min = hb; b.dh = dhb; b.slices.clear();
      for (unsigned i = 0; i < na; ++i) a.slices.append(read_slice());
      for (unsigned i = 0; i < nb; ++i) b.slices.append(read_slice());
      ThermalEncounterCollection coll;
      static_cast<ThermalBand &>(coll) = a;
      coll.Merge(b);
      for (int rep = 0; rep < 2; ++rep) {
        printf("%u", coll.size()); SP();
        D(coll.GetFloor()); SP(); D(coll.GetSpacing()); SP();
        for (unsigned i = 0; i < coll.size(); ++i) {
          D(coll.GetSlice(i).w_t); SP(); D(coll.GetSlice(i).n); SP();
          D(coll.GetSlice(i).time.count()); SP();
        }
        if (rep == 0) coll.Merge(b);
      }
      coll.Reset();
      printf("%u", coll.size()); SP(); B(coll.empty());
    }

    else if (c == "dijkstra") {
      const unsigned s0 = UI(), i0 = UI(), s1 = UI(), i1 = UI(), v1 = UI();
      const unsigned s2 = UI(), i2 = UI(), v2 = UI(), s3 = UI(), i3 = UI(), v3 = UI();
      const unsigned s4 = UI(), i4 = UI(), v4 = UI();
      using Solver = ::Dijkstra<ScanTaskPoint, LocalMap, unsigned>;
      Solver d;
      const ScanTaskPoint start(s0, i0), a(s1, i1), b(s2, i2), c(s3, i3), dd(s4, i4);
      d.Link(start, start, 0);
      d.Link(a, start, v1);
      d.Link(b, start, v2);
      d.Link(c, a, v3);
      d.Link(dd, b, v4);
      printf("%zu", d.GetQueueSize()); SP();
      B(d.IsEmpty()); SP();
      printf("%u", d.GetPredecessor(a).Key()); SP();
      const auto p1 = d.Pop();
      printf("%u", p1.Key()); SP();
      const auto p2 = d.Pop();
      printf("%u", p2.Key()); SP();
      B(d.IsEmpty()); SP();
      printf("%u", d.GetPredecessor(c).Key()); SP();
      printf("%u", d.GetPredecessor(dd).Key()); SP();
      d.Clear();
      d.SetCurrentValue(0);
      d.Link(start, start, 0);
      d.Link(a, start, v1);
      d.Link(b, start, v2);
      d.Link(c, a, v3);
      d.Link(dd, b, v4);
      printf("%zu", d.GetQueueSize()); SP();
      printf("%u", d.Pop().Key()); SP();
      printf("%u", d.GetPredecessor(start).Key());
    }

    else if (c == "navdijkstra") {
      const unsigned stages = UI();
      TestNav nav(stages);
      nav.LinkStart(ScanTaskPoint(0, 0), 0);
      const auto result = nav.DistanceGeneral(20);
      printf("%d", (int)result); SP();
      for (unsigned i = 0; i < 4; ++i) {
        printf("%u", nav.solution[i]);
        if (i != 3) SP();
      }
      SP();
      const ScanTaskPoint last(stages - 1, nav.solution[stages - 1]);
      printf("%u", nav.FindStage(last, 1).Key()); SP();
      printf("%u", nav.FindStart(last).Key()); SP();
      B(nav.IsFinal(last));
    }

    else if (c == "dijkstra2") {
      const unsigned k = UI();
      using Solver = ::Dijkstra<ScanTaskPoint, LocalMap, unsigned>;
      Solver d;
      d.Reserve(8);
      for (unsigned q = 0; q < k; ++q) {
        const unsigned kind = UI(), s0 = UI(), i0 = UI(), s1 = UI(), i1 = UI(), v = UI();
        const ScanTaskPoint node(s0, i0), parent(s1, i1);
        if (kind == 0) {
          B(d.Link(node, parent, v));
        } else if (d.IsEmpty()) {
          printf("4294967295");
        } else {
          const auto popped = d.Pop();
          printf("%u", popped.Key()); SP();
          printf("%u", d.GetPredecessor(popped).Key()); SP();
          printf("%zu", d.GetQueueSize());
        }
        SP();
      }
      printf("%u", d.GetPredecessor(ScanTaskPoint(31, 65535)).Key()); SP();
      printf("%zu", d.GetEdgeMap().size()); SP();
      printf("%zu", d.GetEdgeMap().size());
    }

    else if (c == "scanpt") {
      const unsigned s0 = UI(), i0 = UI(), j = UI();
      ScanTaskPoint p(s0, i0);
      B(p.IsFirst()); SP();
      p.SetPointIndex(j);
      printf("%u", p.Key()); SP();
      p.IncrementPointIndex();
      printf("%u", p.Key());
    }

    else if (c == "navdijkstra2") {
      const unsigned stages = UI(), mode = UI(), steps = UI();
      TestNav nav(stages, mode);
      nav.SetStageCount(stages);
      if (mode != 2)
        nav.LinkStart(ScanTaskPoint(0, 0), 0);
      const auto result = nav.DistanceGeneral(steps);
      printf("%d", (int)result); SP();
      for (unsigned i = 0; i < 4; ++i) {
        printf("%u", nav.solution[i]);
        if (i != 3) SP();
      }
    }

    else if (c == "glidemisc2") {
      const double mc = N();
      const unsigned mask = UI();
      const double hw = N(), mc2 = N(), vmax = N(), dist = N(), bearing = N();
      const double htarget = N(), alt = N(), windb = N(), windn = N(), v = N();
      const double vlow = N(), cv1 = N(), cv2 = N(), cv3 = N(), cw1 = N(), cw2 = N(), cw3 = N();
      const bool upd = (mask & 1) != 0;
      GlidePolar p = make_polar(mc);
      p.SetReferenceMass(p.GetReferenceMass() * 1.1, upd);
      p.SetEmptyMass(p.GetEmptyMass() + 5.0, upd);
      p.SetCrewMass(p.GetCrewMass() + 3.0, upd);
      p.SetCoefficients(p.GetCoefficients(), upd);
      p.SetVMax(vmax, upd);
      D(p.GetVMax()); SP(); D(p.GetSMax()); SP(); D(p.GetVMin()); SP(); D(p.GetSMin()); SP();
      D(p.GetTotalMass()); SP();
      p.SetReferenceMass(p.GetReferenceMass(), true);
      D(p.GetVMax()); SP(); D(p.GetVMin()); SP();
      D(p.GetBestGlideRatioSpeed(hw)); SP();
      if (mask & 4) p.SetInvalid();
      p.SetMC(mc2);
      D(p.GetMC()); SP(); D(p.GetInvMC()); SP();
      B(p.IsValid()); SP();
      if (p.IsValid()) { D(p.GetVBestLD()); SP(); D(p.GetBestLD()); SP(); }
      const GlideSettings s = make_settings((mask & 8) != 0);
      const GlidePolar pm = make_polar((mask & 16) ? 0.0 : std::fabs(mc2));
      const MacCready mac(s, pm);
      const GlideState task(GeoVector(dist, AN(bearing)), htarget, alt, SpeedVector(windb, windn));
      out_rs(mac.SolveGlide(task, v, true));
      GlidePolar p2 = make_polar(std::fabs(mc2));
      p2.SetVMax(vlow, true);
      SP(); B(p2.IsValid());
      GlidePolar pw = make_polar(0.0);
      pw.SetCoefficients(PolarCoefficients::From3VW(cv1, cv2, cv3, cw1, cw2, cw3), true);
      SP(); B(pw.IsValid());
      if (pw.IsValid()) {
        SP(); D(pw.GetVMin()); SP(); D(pw.GetVMax()); SP(); D(pw.GetVBestLD()); SP(); D(pw.GetBestLD());
        SP(); D(pw.GetBestGlideRatioSpeed(hw));
        SP(); D(pw.GetBestGlideRatioSpeed(-pw.GetCoefficients().b / (2.0 * pw.GetCoefficients().a)));
      }
      if (pm.GetMC() <= 0) {
        SP();
        out_rs(mac.OptimiseGlide(task, true)); SP();
        out_rs(mac.OptimiseGlide(task, false));
      }
    }

    else if (c == "glideadd") {
      GlideState g0(GeoVector(0, Angle::Zero()), 0, 0, SpeedVector(0, 0));
      GlideResult r1(g0, 1.0), r2(g0, 1.0);
      for (GlideResult *r : {&r1, &r2}) {
        const unsigned vv = UI();
        r->validity = vv == 0 ? GlideResult::Validity::OK
          : vv == 1 ? GlideResult::Validity::WIND_EXCESSIVE
          : vv == 2 ? GlideResult::Validity::MACCREADY_INSUFFICIENT
          : GlideResult::Validity::NO_SOLUTION;
        const double dd = N();
        const double bb = N();
        r->vector = GeoVector(dd, AN(bb));
        r->min_arrival_altitude = N();
        r->altitude_difference = N();
        r->pure_glide_min_arrival_altitude = N();
        r->pure_glide_altitude_difference = N();
        r->pure_glide_height = N();
        r->height_glide = N();
        r->height_climb = N();
        r->time_elapsed = FloatDuration{N()};
        r->time_virtual = FloatDuration{N()};
        r->v_opt = N();
        r->effective_wind_speed = N();
        r->effective_wind_angle = AN();
        r->cruise_track_bearing = Angle::Zero();
      }
      r1.Add(r2);
      D(r1.vector.distance); SP(); D(r1.min_arrival_altitude); SP();
      D(r1.altitude_difference); SP(); D(r1.pure_glide_min_arrival_altitude); SP();
      D(r1.pure_glide_altitude_difference); SP(); D(r1.pure_glide_height); SP();
      D(r1.height_glide); SP(); D(r1.height_climb); SP();
      D(r1.time_elapsed.count()); SP(); D(r1.time_virtual.count()); SP();
      printf("%u", (unsigned)r1.validity); SP();
      r1.CalcDeferred();
      D(r1.cruise_track_bearing.Native());
    }

    else if (c == "tasksolution2") {
      const double dist = N(), bearing = N(), dist2 = N(), bearing2 = N();
      const double elev = N(), min_h = N(), alt = N(), windb = N(), windn = N(), mc = N();
      const GlideSettings s = make_settings(true);
      const GlidePolar p = make_polar(mc);
      /* Rumpf von TaskSolution::GlideSolutionPlanned/Travelled
         (TaskSolution.cpp:52-55 bzw. 66-69); OrderedTaskPoint ist hier nicht
         ohne die ganze Aufgabe baubar, das Original wird im engine_task-Treiber
         mit echten Punkten verglichen. */
      const GlideState gp(GeoVector(dist, AN(bearing)), std::max(min_h, elev), alt, SpeedVector(windb, windn));
      const GlideState gt(GeoVector(dist2, AN(bearing2)), std::max(min_h, elev), alt, SpeedVector(windb, windn));
      out_rs(MacCready::Solve(s, p, gp)); SP();
      out_rs(MacCready::Solve(s, p, gt));
    }

    else {
      std::printf("UNBEKANNT");
    }
    std::printf("\n");
  }
}
