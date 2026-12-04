// Referenz-Treiber 2 für Welle 1b
#include "Math/Point2D.hpp"
#include "Math/Line2D.hpp"
#include "Math/Util.hpp"
#include "Math/Quadratic.hpp"
#include "Math/Shift.hpp"
#include "Math/Classify.hpp"
#include "Math/ARange.hpp"
#include "Math/LeastSquares.hpp"
#include "Math/ZeroFinder.hpp"
#include "Math/KalmanFilter1d.hpp"
#include "Math/SelfTimingKalmanFilter1d.hpp"
#include "Math/Filter.hpp"
#include "Math/DiffFilter.hpp"
#include "Math/LowPassFilter.hpp"
#include "Math/AvFilter.hpp"
#include "Math/WindowFilter.hpp"
#include "Math/DifferentialWindowFilter.hpp"
#include "Math/ConvexFilter.hpp"
#include "Math/Histogram.hpp"
#include "Math/XYDataStore.hpp"
#include "Math/SunEphemeris.hpp"
#include "Math/Quadrilateral.hpp"
#include "Math/Vector.hpp"
#include "Math/FastRotation.hpp"
#include "Math/FastMath.hpp"
#include <cmath>
#include "Math/Screen.hpp"
#include "Math/Trig.hpp"
#include "Math/Constants.hpp"
#include "Math/FastTrig.hpp"
#include "time/Cast.hxx"
#include "ui/dim/Point.hpp"
#include "ui/dim/BulkPoint.hpp"
#include "time/BrokenDateTime.hpp"
#include "time/RoughTime.hpp"
#include "Geo/GeoPoint.hpp"

#include <chrono>
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <iostream>
#include <span>
#include <string>
#include <sstream>
#include <vector>

static void D(double x){ uint64_t u; std::memcpy(&u,&x,8); std::printf("%016llx", (unsigned long long)u); }
static double H(const std::string&s){ uint64_t u=std::stoull(s,nullptr,16); double x; std::memcpy(&x,&u,8); return x; }

class TestZeroFinder : public ZeroFinder {
  int kind;

public:
  TestZeroFinder(int _kind, double xmin, double xmax, double tol)
    : ZeroFinder(xmin, xmax, tol), kind(_kind) {}

  double f(double x) noexcept override {
    switch (kind) {
    case 0:
      return x * x - 2.0;
    case 1:
      return x * x * x - 2.0 * x + 0.5;
    case 2:
      return (x - 1.0) * (x + 3.0) * (x - 0.5);
    case 4:
      return (x - 0.3) * (x - 0.3) * (x - 0.3) * (x - 0.3);
    case 5:
      return x < 0.7 ? 0.7 - x : x - 0.7;
    case 6:
      return x * x * x * x - x;
    case 7:
      return (x - 0.5) * (x - 0.5) * (x - 0.5) * (x - 0.5) + 0.1 * (x - 0.5) * (x - 0.5) * (x - 0.5);
    case 8:
      return (x - 0.3) * (x - 0.3) * (x - 0.3) + 0.05 * x;
    case 9:
      return x * x * x * x - 3.0 * x * x + x;
    case 10:
      return std::fabs(x - 0.7) - 0.2;
    case 11:
      return x * x - 2.0 * x + 1.01;
    default:
      return (x - 2.0) * (x - 2.0) - 1.0;
    }
  }
};

class TestXYDataStore : public XYDataStore {
public:
  using XYDataStore::StoreAdd;
  using XYDataStore::StoreRemove;

  double SumXW() const noexcept { return sum_xw; }
  double SumYW() const noexcept { return sum_yw; }
  double SumWeights() const noexcept { return sum_weights; }
};

static void DXYState(const TestXYDataStore &ds) noexcept {
  std::printf(" %u %d %d", ds.GetCount(), (int)ds.IsEmpty(), (int)ds.HasResult());
  if (ds.IsEmpty()) {
    std::printf(" E");
    return;
  }

  std::printf(" "); D(ds.GetMinX());
  std::printf(" "); D(ds.GetMaxX());
  std::printf(" "); D(ds.GetMiddleX());
  std::printf(" "); D(ds.GetMinY());
  std::printf(" "); D(ds.GetMaxY());
  std::printf(" "); D(ds.SumXW());
  std::printf(" "); D(ds.SumYW());
  std::printf(" "); D(ds.SumWeights());
  for (const auto &slot : ds.GetSlots()) {
    std::printf(" "); D(slot.x);
    std::printf(" "); D(slot.y);
    std::printf(" "); D(slot.weight);
  }
}


// ---- Welle m17: vollstaendige Getter-Ausgabe (LeastSquares / ConvexFilter) ----
template<class L>
static void DLSState(const L &ls) noexcept {
  std::printf(" %u %d %d", ls.GetCount(), (int)ls.IsEmpty(), (int)ls.HasResult());
  if (ls.IsEmpty()) {
    std::printf(" E");
    return;
  }
  std::printf(" "); D(ls.GetMinX());
  std::printf(" "); D(ls.GetMaxX());
  std::printf(" "); D(ls.GetMiddleX());
  std::printf(" "); D(ls.GetMinY());
  std::printf(" "); D(ls.GetMaxY());
  std::printf(" "); D(ls.GetGradient());
  std::printf(" "); D(ls.GetAverageY());
  std::printf(" "); D(ls.GetYAt(1.5));
  std::printf(" "); D(ls.GetYAtMinX());
  std::printf(" "); D(ls.GetYAtMaxX());
  std::printf(" "); D(ls.GetMeanX());
  std::printf(" "); D(ls.GetMeanY());
  std::printf(" "); D(ls.GetVarX());
  std::printf(" "); D(ls.GetVarY());
  std::printf(" "); D(ls.GetCovXY());
  auto el = ls.GetErrorEllipse();
  std::printf(" "); D(el.x);
  std::printf(" "); D(el.y);
  std::printf(" "); D(el.halfmajor);
  std::printf(" "); D(el.halfminor);
  std::printf(" "); D(el.angle.Native());
  const auto sl = ls.GetSlots();
  std::printf(" %zu", sl.size());
  if (!sl.empty()) {
    std::printf(" "); D(sl.front().x); std::printf(" "); D(sl.front().y); std::printf(" "); D(sl.front().weight);
    std::printf(" "); D(sl.back().x); std::printf(" "); D(sl.back().y); std::printf(" "); D(sl.back().weight);
  }
}

template<class P> static void DP(const P &p) { std::printf(" "); D((double)p.x); std::printf(" "); D((double)p.y); }

template<class P, class S> static P ReadPt(std::istringstream &is, bool integer) {
  std::string a, b; is >> a >> b;
  if (integer) return P((S)std::stoll(a), (S)std::stoll(b));
  return P((S)H(a), (S)H(b));
}

template<class P, class S, bool INT, bool HASNEG, bool HASZ> static void PointOps(std::istringstream &is) {
  P a = ReadPt<P, S>(is, INT), b = ReadPt<P, S>(is, INT);
  std::string sz; int zi; is >> sz >> zi;
  double z = H(sz);
  DP(a + b); DP(a - b);
  if constexpr (HASNEG) DP(-a);
  { P c = a; c += b; DP(c); P d = a; d -= b; DP(d); }
  DP(a * z); DP(a / z);
  DP(a * (S)zi); DP(a / (S)zi);
  std::printf(" "); D((double)a.Area());
  std::printf(" "); D((double)a.MagnitudeSquared());
  std::printf(" "); D(a.Magnitude());
  std::printf(" "); D((double)DotProduct(a, b));
  std::printf(" "); D((double)CrossProduct(a, b));
  std::printf(" "); D((double)ManhattanDistance(a, b));
}

static unsigned long long STNow(const std::string &s) { return std::stoull(s); }


int main(){
  std::string line;
  while(std::getline(std::cin,line)){
    if(line.empty()) continue;
    std::istringstream is(line);
    std::string cmd;
    is >> cmd;
    std::printf("%s", cmd.c_str());

    if(cmd == "iround") {
      std::string s; is >> s;
      std::printf(" %d", iround(H(s)));
    } else if(cmd == "uround") {
      std::string s; is >> s;
      std::printf(" %u", uround(H(s)));
    } else if(cmd == "square") {
      std::string s; is >> s;
      std::printf(" "); D(Square(H(s)));
    } else if(cmd == "cubic") {
      std::string s; is >> s;
      std::printf(" "); D(Cubic(H(s)));
    } else if(cmd == "cathetus") {
      std::string s1, s2; is >> s1 >> s2;
      std::printf(" "); D(Cathetus(H(s1), H(s2)));
    } else if(cmd == "spacediag") {
      std::string s1, s2, s3; is >> s1 >> s2 >> s3;
      std::printf(" "); D(SpaceDiagonal(H(s1), H(s2), H(s3)));
    } else if(cmd == "sigmoid") {
      std::string s; is >> s;
      std::printf(" "); D(Sigmoid(H(s)));
    } else if(cmd == "quadratic") {
      std::string sb, sc; is >> sb >> sc;
      Quadratic q(H(sb), H(sc));
      bool chk = q.Check();
      std::printf(" %d", (int)chk);
      if(chk) {
        std::printf(" "); D(q.SolutionMax());
        std::printf(" "); D(q.SolutionMin());
      }
    } else if(cmd == "line2d") {
      std::string sax, say, sbx, sby, spx, spy;
      is >> sax >> say >> sbx >> sby >> spx >> spy;
      Line2D<DoublePoint2D> l({H(sax), H(say)}, {H(sbx), H(sby)});
      DoublePoint2D p{H(spx), H(spy)};
      std::printf(" "); D(l.GetSquaredDistance());
      auto m = l.GetMiddle();
      std::printf(" "); D(m.x); std::printf(" "); D(m.y);
      auto n = l.Normal();
      std::printf(" "); D(n.x); std::printf(" "); D(n.y);
      std::printf(" "); D(l.LocatePoint(p));
      std::printf(" %d", (int)l.Contains(p));
      auto proj = l.Project(p);
      std::printf(" "); D(proj.x); std::printf(" "); D(proj.y);
      std::printf(" "); D(l.SquareDistanceTo(p));
    } else if(cmd == "point2d") {
      std::string sax, say, sbx, sby;
      is >> sax >> say >> sbx >> sby;
      DoublePoint2D a{H(sax), H(say)}, b{H(sbx), H(sby)};
      std::printf(" "); D(DotProduct(a, b));
      std::printf(" "); D(CrossProduct(a, b));
      std::printf(" "); D(ManhattanDistance(a, b));
    } else if(cmd == "shift") {
      int val; unsigned bits; is >> val >> bits;
      std::printf(" %d", RoundingRightShift(val, bits));
    } else if(cmd == "isfinite") {
      std::string s; is >> s;
      std::printf(" %d", (int)IsFinite(H(s)));
    } else if(cmd == "arange") {
      std::string ss1, se1, ss2, se2, sval;
      is >> ss1 >> se1 >> ss2 >> se2 >> sval;
      AngleRange r1(Angle::Native(H(ss1)), Angle::Native(H(se1)));
      AngleRange r2(Angle::Native(H(ss2)), Angle::Native(H(se2)));
      Angle val = Angle::Native(H(sval));
      std::printf(" %d", (int)r1.IsEmpty());
      std::printf(" "); D(r1.GetLength().Native());
      std::printf(" "); D(r1.GetMiddle().Native());
      std::printf(" %d", (int)r1.IsInside(val));
      std::printf(" %d", (int)r1.Overlaps(r2));
    } else if(cmd == "leastsquares") {
      int n; is >> n;
      LeastSquares ls;
      ls.Reset();
      for(int i=0; i<n; ++i){
        std::string sx, sy; is >> sx >> sy;
        ls.Update(H(sx), H(sy));
      }
      if(!ls.IsEmpty()) {
        std::printf(" "); D(ls.GetGradient());
        std::printf(" "); D(ls.GetAverageY());
        std::printf(" "); D(ls.GetMeanX());
        std::printf(" "); D(ls.GetMeanY());
        std::printf(" "); D(ls.GetVarX());
        std::printf(" "); D(ls.GetVarY());
        std::printf(" "); D(ls.GetCovXY());
        auto el = ls.GetErrorEllipse();
        std::printf(" "); D(el.halfmajor);
        std::printf(" "); D(el.halfminor);
        std::printf(" "); D(el.angle.Native());
      } else {
        std::printf(" empty");
      }
    } else if(cmd == "zerofinder") {
      int kind;
      std::string sxmin, sxmax, stol, sxstart;
      is >> kind >> sxmin >> sxmax >> stol >> sxstart;
      TestZeroFinder zf(kind, H(sxmin), H(sxmax), H(stol));
      std::printf(" "); D(zf.find_zero(H(sxstart)));
      std::printf(" "); D(zf.find_min(H(sxstart)));
    } else if(cmd == "kalman") {
      double var_accel; is >> var_accel;
      KalmanFilter1d kf(var_accel);
      double z, varz, dt;
      while(is >> z >> varz >> dt) {
        kf.Update(z, varz, dt);
      }
      std::printf(" "); D(kf.GetXAbs());
      std::printf(" "); D(kf.GetXVel());
      std::printf(" "); D(kf.GetCovAbsAbs());
    } else if(cmd == "selftiming") {
      int mode, n;
      double var_accel;
      is >> mode >> var_accel >> n;
      using Duration = SelfTimingKalmanFilter1d::Duration;
      const auto max_dt = mode == 0
        ? Duration::zero()
        : std::chrono::duration_cast<Duration>(std::chrono::duration<double>(1.e9));
      SelfTimingKalmanFilter1d st(max_dt, var_accel);
      for(int i = 0; i < n; ++i) {
        double z, varz;
        is >> z >> varz;
        st.Update(z, varz);
        std::printf(" "); D(st.GetXAbs());
        std::printf(" "); D(st.GetXVel());
        std::printf(" "); D(st.GetCovAbsAbs());
        std::printf(" "); D(st.GetCovAbsVel());
        std::printf(" "); D(st.GetCovVelVel());
      }
    } else if(cmd == "filter") {
      double cutoff; is >> cutoff;
      Filter f(cutoff, true);
      double val;
      std::vector<double> out;
      while(is >> val) {
        out.push_back(f.Update(val));
      }
      for(double v : out) {
        std::printf(" "); D(v);
      }
    } else if(cmd == "difffilter") {
      DiffFilter df(0.0);
      double val;
      std::vector<double> out;
      while(is >> val) {
        out.push_back(df.Update(val));
      }
      for(double v : out) {
        std::printf(" "); D(v);
      }
    } else if(cmd == "lowpass") {
      std::string yl, xin, fct; is >> yl >> xin >> fct;
      std::printf(" "); D(LowPassFilter(H(yl), H(xin), H(fct)));
    } else if(cmd == "avfilter") {
      unsigned max; is >> max;
      AvFilter<10> av;
      double val;
      while(is >> val) {
        if(av.Update(val)) {
          std::printf(" "); D(av.Average());
        }
      }
    } else if(cmd == "windowfilter") {
      unsigned max; is >> max;
      WindowFilter<10> wf;
      double val;
      while(is >> val) {
        wf.Update(val);
        std::printf(" "); D(wf.Average());
      }
    } else if(cmd == "diffwindowfilter") {
      DifferentialWindowFilter<10> dwf;
      dwf.Clear();
      double x, y;
      while(is >> x >> y) {
        dwf.Push(x, y);
      }
      std::printf(" %d", (int)dwf.IsEmpty());
      if(!dwf.IsEmpty()) {
        std::printf(" "); D(dwf.GetDeltaX());
        std::printf(" "); D(dwf.GetDeltaY());
        if(dwf.HasEnoughData(0.1)) {
          std::printf(" "); D(dwf.DeriveAverage());
        }
      }
    } else if(cmd == "convexfilter") {
      ConvexFilter cf;
      cf.Reset();
      double x, y;
      while(is >> x >> y) {
        cf.UpdateConvexPositive(x, y);
      }
      std::printf(" %d", (int)cf.IsEmpty());
      if(!cf.IsEmpty()) {
        std::printf(" "); D(cf.GetLastY());
      }
    } else if(cmd == "histogram") {
      double smin, smax, p; is >> smin >> smax >> p;
      Histogram hist;
      hist.Reset(smin, smax);
      double val;
      while(is >> val) {
        hist.UpdateHistogram(val);
      }
      std::printf(" "); D(hist.GetPercentile(p));
      std::printf(" %d ", (int)hist.empty()); D(hist.GetMinX());
      std::printf(" "); D(hist.GetMaxX());
      std::printf(" "); D(hist.GetMaxY());
    } else if(cmd == "sunephemeris") {
      unsigned yr, mo, dy, hr, mn;
      double lat, lon;
      int tz;
      is >> yr >> mo >> dy >> hr >> mn >> lat >> lon >> tz;
      GeoPoint gp(Angle::Degrees(lon), Angle::Degrees(lat));
      BrokenDateTime dt(yr, mo, dy, hr, mn, 0);
      RoughTimeDelta tzd = RoughTimeDelta::FromMinutes(tz);
      auto res = SunEphemeris::CalcSunTimes(gp, dt, tzd);
      std::printf(" "); D(res.time_of_sunrise);
      std::printf(" "); D(res.time_of_sunset);
      std::printf(" "); D(res.azimuth.Native());
    } else if(cmd == "xydata") {
      TestXYDataStore ds;
      ds.StoreReset();
      std::string op;
      while(is >> op) {
        if(op == "a") {
          std::string sx, sy, sw;
          is >> sx >> sy >> sw;
          ds.StoreAdd(H(sx), H(sy), H(sw));
        } else if(op == "r") {
          unsigned i;
          is >> i;
          ds.StoreRemove(i);
        } else if(op == "b") {
          // covh: n Punkte (x+i, y-0.5*i, w) in einem Schritt, Zustand erst danach (Speicher voll: slots.full())
          std::string sx, sy, sw;
          unsigned cnt;
          is >> cnt >> sx >> sy >> sw;
          const double bx = H(sx), by = H(sy), bw = H(sw);
          for(unsigned i = 0; i < cnt; ++i)
            ds.StoreAdd(bx + (double)i, by - 0.5 * (double)i, bw);
        } else if(op == "z") {
          ds.StoreReset();
        } else {
          break;
        }
        DXYState(ds);
      }
    } else if(cmd == "screenclose") {
      int p1x, p1y, p2x, p2y, p3x, p3y, off;
      is >> p1x >> p1y >> p2x >> p2y >> p3x >> p3y >> off;
      PixelPoint res = ScreenClosestPoint(PixelPoint{p1x, p1y}, PixelPoint{p2x, p2y},
                                          PixelPoint{p3x, p3y}, off);
      std::printf(" %d %d", res.x, res.y);
    } else if(cmd == "rotshift") {
      int n, sx, sy, scale;
      std::string sangle;
      is >> n >> sx >> sy >> sangle >> scale;
      std::vector<BulkPixelPoint> poly(n);
      for(int i = 0; i < n; ++i) {
        is >> poly[i].x >> poly[i].y;
      }
      PolygonRotateShift(std::span<BulkPixelPoint>{poly.data(), poly.size()},
                         PixelPoint{sx, sy}, Angle::Native(H(sangle)), scale);
      for(const auto &p : poly) {
        std::printf(" %d %d", p.x, p.y);
      }
    } else if(cmd == "quadrilateral") {
      std::string sax, say, sbx, sby, scx, scy, sdx, sdy, spx, spy;
      is >> sax >> say >> sbx >> sby >> scx >> scy >> sdx >> sdy >> spx >> spy;
      DoublePoint2D a{H(sax), H(say)}, b{H(sbx), H(sby)}, c{H(scx), H(scy)}, d{H(sdx), H(sdy)}, p{H(spx), H(spy)};
      auto res = MapInQuadrilateral(a, b, c, d, p);
      std::printf(" "); D(res.x); std::printf(" "); D(res.y);
    } else if(cmd == "vector") {
      std::string sb, sn; is >> sb >> sn;
      Vector v(Angle::Native(H(sb)), H(sn));
      std::printf(" "); D(v.x); std::printf(" "); D(v.y);
    } else if(cmd == "lsfull") {
      // Operationen: u x y w | y y | z (Reset) | s (StoreReset); nach jedem Schritt alle Getter
      LeastSquares ls;
      ls.Reset();
      std::string op;
      while(is >> op) {
        if(op == "u") {
          std::string sx, sy, sw; is >> sx >> sy >> sw;
          ls.Update(H(sx), H(sy), H(sw));
        } else if(op == "y") {
          std::string sy; is >> sy;
          ls.Update(H(sy));
        } else if(op == "z") {
          ls.Reset();
        } else if(op == "s") {
          ls.StoreReset();
        } else break;
        DLSState(ls);
      }
    } else if(cmd == "cvfull") {
      // Operationen: p x y (UpdateConvexPositive) | n x y (UpdateConvexNegative) | z (Reset) | u x y w | y y
      ConvexFilter cf;
      cf.Reset();
      std::string op;
      while(is >> op) {
        if(op == "p" || op == "n") {
          std::string sx, sy; is >> sx >> sy;
          if(op == "p") cf.UpdateConvexPositive(H(sx), H(sy));
          else cf.UpdateConvexNegative(H(sx), H(sy));
        } else if(op == "u") {
          std::string sx, sy, sw; is >> sx >> sy >> sw;
          cf.Update(H(sx), H(sy), H(sw));
        } else if(op == "y") {
          std::string sy; is >> sy;
          cf.Update(H(sy));
        } else if(op == "z") {
          cf.Reset();
        } else if(op == "s") {
          cf.StoreReset();
        } else break;
        DLSState(cf);
        if(!cf.IsEmpty() && cf.GetCount() <= 1000) { std::printf(" "); D(cf.GetLastY()); }
      }
    } else if(cmd == "stat") {
      // SelfTimingKalmanFilter1d mit Zeitstempel. Das Original ruft Clock::now() (nicht
      // deterministisch); hier dieselben Schritte wie SelfTimingKalmanFilter1d::Update() auf dem
      // ORIGINAL KalmanFilter1d mit den Original-Typen (Duration, ToFloatSeconds).
      using Duration = SelfTimingKalmanFilter1d::Duration;
      using TimePoint = SelfTimingKalmanFilter1d::TimePoint;
      int mode, n; std::string sva; is >> mode >> sva >> n; const double var_accel = H(sva);
      const Duration max_dt = mode == 0 ? Duration::zero()
        : mode == 1 ? std::chrono::duration_cast<Duration>(std::chrono::duration<double>(1.e9))
        : std::chrono::duration_cast<Duration>(std::chrono::duration<double>(2.));
      KalmanFilter1d filter_(var_accel);
      TimePoint last_update_time{};
      for(int i = 0; i < n; ++i) {
        std::string sz, sv, sn; is >> sz >> sv >> sn;
        const TimePoint now{Duration{(Duration::rep)std::stoll(sn)}};
        const auto dt = std::max<Duration>(now - last_update_time, std::chrono::microseconds{1});
        last_update_time = now;
        if (dt > max_dt) filter_.Reset();
        filter_.Update(H(sz), H(sv), ToFloatSeconds(dt));
        std::printf(" "); D(filter_.GetXAbs());
        std::printf(" "); D(filter_.GetXVel());
        std::printf(" "); D(filter_.GetCovAbsAbs());
        std::printf(" "); D(filter_.GetCovAbsVel());
        std::printf(" "); D(filter_.GetCovVelVel());
      }
    } else if(cmd == "pointx") {
      std::string kind; is >> kind;
      if(kind == "I") PointOps<IntPoint2D, int, true, true, true>(is);
      else if(kind == "D") PointOps<DoublePoint2D, double, false, true, true>(is);
      else if(kind == "F") PointOps<FloatPoint2D, float, false, true, true>(is);
      else if(kind == "U") PointOps<UnsignedPoint2D, unsigned, true, false, true>(is);
    } else if(cmd == "covx") {
      std::string sub; is >> sub;
      std::printf(" %s", sub.c_str());
      auto DN = [](double v){ if(std::isnan(v)) std::printf("nan"); else D(v); };
      if(sub == "ang") {
        std::string sa, sb, sc; unsigned dd, mm, ss; int neg;
        is >> sa >> sb >> sc >> dd >> mm >> ss >> neg;
        Angle a = Angle::Native(H(sa)), b = Angle::Native(H(sb)); double x = H(sc);
        std::printf(" "); D(Angle::Radians(H(sa)).Native());
        std::printf(" "); D(a.Radians());
        std::printf(" "); D(a.cos());
        std::printf(" %d", (int)a.IsPositive());
        std::printf(" "); D(a.AbsoluteRadians());
        std::printf(" "); D(a.Flipped().Native());
        { Angle f = a; f.Flip(); std::printf(" "); D(f.Native()); }
        { Angle f = a; f -= b; std::printf(" "); D(f.Native()); }
        { Angle f = a; f *= x; std::printf(" "); D(f.Native()); }
        std::printf(" "); D((a / x).Native());
        std::printf(" "); D(Angle::acos(std::fmod(x, 1.0)).Native());
        std::printf(" "); D(Angle::FromDMS(dd, mm, ss, neg != 0).Native());
      } else if(sub == "fdimnan") {
        std::string sa; is >> sa;
        Angle a = Angle::Native(H(sa)), n = Angle::Native(std::nan(""));
        std::printf(" "); DN(a.fdim(n).Native());
        std::printf(" "); DN(n.fdim(a).Native());
      } else if(sub == "rng") {
        std::string s1, e1, s2, e2, sv; is >> s1 >> e1 >> s2 >> e2 >> sv;
        AngleRange r1(Angle::Native(H(s1)), Angle::Native(H(e1)));
        AngleRange r2(Angle::Native(H(s2)), Angle::Native(H(e2)));
        std::printf(" %d", (int)r1.IsInside(r2));
        { AngleRange r = r1; bool ok = r.Extend(Angle::Native(H(sv)));
          std::printf(" %d ", (int)ok); D(r.start.Native()); std::printf(" "); D(r.end.Native()); }
        { AngleRange r = r1; bool ok = r.IntersectWith(r2);
          std::printf(" %d", (int)ok);
          if(ok) { std::printf(" "); D(r.start.Native()); std::printf(" "); D(r.end.Native()); } }
      } else if(sub == "cmp") {
        int a, b, c; is >> a >> b >> c;
        std::printf(" %d", compare_squared(a, b, c));
      } else if(sub == "rot") {
        std::string sa; int x, y; is >> sa >> x >> y;
        FastRotation fr0; (void)fr0;
        FastIntegerRotation fi0 = FastIntegerRotation(Angle::Zero());
        auto p = fi0.Rotate(IntPoint2D{x, y});
        std::printf(" %d %d", p.x, p.y);
        FastIntegerRotation fi(Angle::Native(H(sa)));
        auto q = fi.Rotate(IntPoint2D{x, y});
        std::printf(" %d %d", q.x, q.y);
        FastRowRotation row(fi, y);
        auto r = row.Rotate(x);
        std::printf(" %d %d", r.x, r.y);
        FastRotation fd(Angle::Native(H(sa)));
        auto d = fd.Rotate(DoublePoint2D{(double)x, (double)y});
        std::printf(" "); D(d.x); std::printf(" "); D(d.y);
      } else if(sub == "avz") {
        // AvFilter/WindowFilter mit -0.0 und Ueberlauf (>10 Werte), Capacity, Reset
        AvFilter<10> av; WindowFilter<10> wf;
        std::string t; int n = 0;
        while(is >> t) {
          double v = H(t); ++n;
          bool full = av.Update(v);
          std::printf(" %d ", (int)full); D(av.Average());
          wf.Update(v); std::printf(" "); D(wf.Average());
        }
        std::printf(" %u %u", (unsigned)av.capacity(), (unsigned)wf.capacity());
        av.Reset(); wf.Reset();
        std::printf(" %d", (int)av.Update(1.0));
        wf.Update(2.5); std::printf(" "); D(wf.Average());
      } else if(sub == "dwf") {
        DifferentialWindowFilter<10> dwf;
        std::string t; double x, y;
        std::printf(" "); D(dwf.GetDeltaXChecked());
        while(is >> t) {
          if(t == "c") { dwf.Clear(); }
          else { x = H(t); std::string u; is >> u; y = H(u); dwf.Push(x, y); }
          std::printf(" %d ", (int)dwf.IsEmpty()); D(dwf.GetDeltaXChecked());
        }
      } else if(sub == "hist") {
        std::string a, b; is >> a >> b;
        Histogram h; h.Reset(H(a), H(b));
        std::string t;
        while(is >> t) {
          if(t == "c") { h.Clear(); continue; }
          h.UpdateHistogram(H(t));
        }
        auto sl = h.GetSlots();
        std::printf(" %u", (unsigned)sl.size());
        for(size_t i : {0, 1, 29, 30, 59, 60}) { std::printf(" "); D(sl[i].x); std::printf(" "); D(sl[i].y); }
        std::printf(" "); D(h.GetMinX()); std::printf(" "); D(h.GetMaxX()); std::printf(" "); D(h.GetMaxY());
      } else if(sub == "kf") {
        std::string sv, sx, sw; is >> sv >> sx >> sw;
        KalmanFilter1d kf(1.0);
        kf.SetAccelerationVariance(H(sv));
        kf.Reset(H(sx), H(sw));
        std::printf(" "); D(kf.GetXAbs()); std::printf(" "); D(kf.GetXVel());
        std::printf(" "); D(kf.GetCovAbsAbs()); std::printf(" "); D(kf.GetCovAbsVel()); std::printf(" "); D(kf.GetCovVelVel());
        SelfTimingKalmanFilter1d st(SelfTimingKalmanFilter1d::Duration::zero(), 1.0);
        st.SetAccelerationVariance(H(sv));
        st.Reset(H(sx), H(sw));
        std::printf(" "); D(st.GetXAbs()); std::printf(" "); D(st.GetXVel());
        std::printf(" "); D(st.GetCovAbsAbs()); std::printf(" "); D(st.GetCovAbsVel()); std::printf(" "); D(st.GetCovVelVel());
      } else if(sub == "l2d") {
        std::string v[8]; for(auto &s : v) is >> s;
        Line2D<DoublePoint2D> l1(DoublePoint2D{H(v[0]), H(v[1])}, DoublePoint2D{H(v[2]), H(v[3])});
        Line2D<DoublePoint2D> l2(DoublePoint2D{H(v[4]), H(v[5])}, DoublePoint2D{H(v[6]), H(v[7])});
        std::printf(" "); D(DotProduct(l1.GetVector(), l2.GetVector())); std::printf(" "); D(l1.CrossProduct());
      } else if(sub == "quad") {
        std::string v[10]; for(auto &s : v) is >> s;
        DoublePoint2D a{H(v[0]), H(v[1])}, b{H(v[2]), H(v[3])}, c{H(v[4]), H(v[5])}, d{H(v[6]), H(v[7])}, p{H(v[8]), H(v[9])};
        auto res = MapInQuadrilateral(a, b, c, d, p);
        std::printf(" "); D(res.x); std::printf(" "); D(res.y);
      } else if(sub == "fdes") {
        double cut; int bes; std::string sx0; is >> cut >> bes >> sx0;
        Filter f; bool ok = f.Design(cut, bes != 0);
        std::printf(" %d", (int)ok);
        if(ok) {
          std::printf(" "); D(f.Reset(H(sx0)));
          std::string t;
          while(is >> t) { std::printf(" "); D(f.Update(H(t))); }
        }
      } else if(sub == "sun") {
        unsigned yr, mo, dy, hr, mn; double lat, lon; int tz;
        is >> yr >> mo >> dy >> hr >> mn >> lat >> lon >> tz;
        GeoPoint gp(Angle::Degrees(lon), Angle::Degrees(lat));
        BrokenDateTime dt(yr, mo, dy, hr, mn, 0);
        RoughTimeDelta tzd = RoughTimeDelta::FromMinutes(tz);
        auto res = SunEphemeris::CalcSunTimes(gp, dt, tzd);
        std::printf(" "); DN(res.time_of_sunrise); std::printf(" "); DN(res.time_of_sunset);
        std::printf(" "); DN(res.azimuth.Native());
        std::printf(" "); DN(res.day_length); std::printf(" "); DN(res.morning_twilight);
        std::printf(" "); DN(res.evening_twilight); std::printf(" "); DN(res.time_of_noon);
        std::printf(" "); DN(SunEphemeris::CalcAzimuth(gp, dt, tzd).Native());
      } else if(sub == "zfnan") {
        int kind; std::string a, b, tl; is >> kind >> a >> b >> tl;
        TestZeroFinder zf(kind, H(a), H(b), H(tl));
        double r = zf.find_zero(std::nan(""));
        std::printf(" %d", (int)std::isnan(r));
      }
    } else if(cmd == "miscm") {
      std::string sa, sb, sx, sc, sd, sq; int n1, n2; unsigned dd, mm, ss; int neg;
      is >> sa >> sb >> sx >> sq >> n1 >> n2 >> dd >> mm >> ss >> neg;
      std::printf(" "); D(Angle::Native(H(sa)).fdim(Angle::Native(H(sb))).Native());
      std::printf(" "); D(Angle::Native(H(sb)).fdim(Angle::Native(H(sa))).Native());
      { Quadratic q(H(sa), H(sb), H(sx)); bool chk = q.Check(); std::printf(" %d", (int)chk);
        if(chk) { std::printf(" "); D(q.SolutionMax()); std::printf(" "); D(q.SolutionMin()); } }
      std::printf(" "); D(M_PI); std::printf(" "); D(M_2PI); std::printf(" "); D(M_PI_2);
      std::printf(" "); D(M_SQRT2); std::printf(" "); D(M_SQRT1_2); std::printf(" "); D(DEG_TO_RAD); std::printf(" "); D(RAD_TO_DEG);
      { auto sc2 = sin_cos(H(sq)); std::printf(" "); D((double)(float)sc2.first); std::printf(" "); D((double)(float)sc2.second); }  // Apple __sincos != Android sin+cos (ulp): als float
      std::printf(" %u %u %u", NATIVE_TO_INT(H(sq)), NATIVE_TO_INT_COS(H(sq)), UnsafeRadiansToIntAngle(H(sq)));
      std::printf(" %u %u", NormalizeIntAngle((unsigned)n1), IntAngleForCos((unsigned)n2));
      std::printf(" "); D(IntAngleToRadians((unsigned)n1));
      std::printf(" %u %u %u %u %d", INT_ANGLE_RANGE, INT_ANGLE_MASK, INT_QUARTER_CIRCLE, 0u, 0);
      std::printf(" "); D(INT_ANGLE_MULT);
      { Angle a = Angle(Angle::DMS(dd, mm, ss, neg != 0)); std::printf(" "); D(a.Native()); }
    } else if(cmd == "mxang") {
      // covc: Angle-Reste (Konstruktoren, Operatoren, Vergleiche, Flip, Half, DMS, Winkelfunktionen)
      std::string sa, sb, sk; unsigned dd, mm, ss; int neg;
      is >> sa >> sb >> sk >> dd >> mm >> ss >> neg;
      Angle a = Angle::Native(H(sa)), b = Angle::Native(H(sb)); const double k = H(sk);
      std::printf(" %d %d", (int)a.IsPositive(), (int)a.IsNegative());
      std::printf(" "); D(a.AbsoluteRadians());
      std::printf(" "); D(a.Flipped().Native());
      { Angle c = a; c.Flip(); std::printf(" "); D(c.Native()); }
      std::printf(" "); D(a.accurate_half_sin());
      std::printf(" "); D(a.cos()); std::printf(" "); D(a.sin()); std::printf(" "); D(a.tan());
      std::printf(" "); D(a.Half().Native()); std::printf(" "); D(a.Hours());
      std::printf(" "); D(a.Degrees()); std::printf(" "); D(a.Radians());
      std::printf(" "); D((a / k).Native()); std::printf(" "); D(a / b);
      std::printf(" "); D((a * k).Native()); std::printf(" "); D((a + b).Native());
      std::printf(" "); D((a - b).Native()); std::printf(" "); D((-a).Native());
      { Angle c = a; c *= k; std::printf(" "); D(c.Native()); }
      { Angle c = a; c += b; std::printf(" "); D(c.Native()); }
      { Angle c = a; c -= b; std::printf(" "); D(c.Native()); }
      std::printf(" "); D(Angle::asin(k).Native()); std::printf(" "); D(Angle::acos(k).Native());
      std::printf(" "); D(Angle::FromDMS(dd, mm, ss, neg != 0).Native());
      std::printf(" "); D(Angle::Radians(H(sa)).Native());
      std::printf(" "); D(Angle::Degrees(H(sa)).Native());
      std::printf(" %d%d%d%d%d%d", (int)(a < b), (int)(a <= b), (int)(a > b), (int)(a >= b), (int)(a == b), (int)(a != b));
      { auto sc = a.SinCos(); std::printf(" "); D((double)(float)sc.first); std::printf(" "); D((double)(float)sc.second); }
      std::printf(" "); D(Angle::Zero().Native()); std::printf(" "); D(Angle::FullCircle().Native());
      std::printf(" "); D(Angle::HalfCircle().Native()); std::printf(" "); D(Angle::QuarterCircle().Native());
      std::printf(" "); D(a.AsBearing().Native()); std::printf(" "); D(a.AsDelta().Native());
      std::printf(" "); D(a.Reciprocal().Native());
    } else if(cmd == "mxhist") {
      // covc: Histogram Clear, GetSlots, Randfaelle der Slot-Zuordnung (unter/ueber Bereich)
      double smin, smax; int n; is >> smin >> smax >> n;
      Histogram hist; hist.Reset(smin, smax);
      std::string op;
      auto dump = [&](){
        std::printf(" |%d ", (int)hist.empty()); D(hist.GetMinX()); std::printf(" "); D(hist.GetMaxX());
        std::printf(" "); D(hist.GetMaxY());
        std::printf(" "); D(hist.GetPercentile(0.0)); std::printf(" "); D(hist.GetPercentile(0.5));
        std::printf(" "); D(hist.GetPercentile(1.0));
        auto sl = hist.GetSlots(); std::printf(" %d", (int)sl.size());
        for(size_t i = 0; i < sl.size(); i += 6) { std::printf(" "); D(sl[i].x); std::printf(" "); D(sl[i].y); }
        std::printf(" "); D(sl[sl.size()-1].y);
      };
      while(is >> op) {
        if(op == "u") { std::string sx; is >> sx; hist.UpdateHistogram(H(sx)); }
        else if(op == "c") hist.Clear();
        else if(op == "r") { std::string s1, s2; is >> s1 >> s2; hist.Reset(std::stod(s1), std::stod(s2)); }
        else break;
        dump();
      }
    } else if(cmd == "mxav") {
      // covc: AvFilter/WindowFilter mit Umlauf, Reset, capacity
      AvFilter<10> av; WindowFilter<10> wf; int cav = 0, cwf = 0; std::string op;
      std::printf(" %u %u", av.capacity(), wf.capacity());
      while(is >> op) {
        if(op == "u") {
          std::string sx; is >> sx; double x = H(sx);
          bool r1 = av.Update(x); bool r2 = wf.Update(x);
          if(cav < 10) cav++;
          if(cwf < 10) cwf++;
          std::printf(" %d%d ", (int)r1, (int)r2); D(av.Average()); std::printf(" "); D(wf.Average());
        } else if(op == "r") { av.Reset(); wf.Reset(); cav = cwf = 0; std::printf(" R"); }
        else break;
      }
    } else if(cmd == "mxfilt") {
      // covc: Filter::Design mit/ohne Bessel, Fehlschlag, Reset
      std::string sc, sbes; is >> sc >> sbes;
      Filter f; bool ok = f.Design(H(sc), sbes == "1");
      std::printf(" %d", (int)ok);
      if(ok) {
        std::string sx; is >> sx; std::printf(" "); D(f.Reset(H(sx)));
        while(is >> sx) { std::printf(" "); D(f.Update(H(sx))); }
      }
    } else if(cmd == "mxrot") {
      // covc: FastRotation/FastIntegerRotation/FastRowRotation
      std::string sang, spx, spy; int mul, dv, x, y, ry, rx;
      is >> sang >> spx >> spy >> mul >> dv >> x >> y >> ry >> rx;
      { FastRotation f0; auto p = f0.Rotate(DoublePoint2D(H(spx), H(spy)));
        std::printf(" "); D(p.x); std::printf(" "); D(p.y);
        FastRotation f1; auto q = f1.Rotate(DoublePoint2D(H(spx), H(spy)));
        std::printf(" "); D(q.x); std::printf(" "); D(q.y); }
      { FastIntegerRotation i0; auto p = i0.Rotate(IntPoint2D(x, y)); auto r = i0.RotateRaw(IntPoint2D(x, y));
        FastIntegerRotation i1; auto q = i1.Rotate(IntPoint2D(x, y));
        std::printf(" %d %d %d %d %d %d", p.x, p.y, r.x, r.y, q.x, q.y); }
      { FastIntegerRotation fi(Angle::Native(H(sang))); fi.Scale(mul, dv);
        auto p = fi.Rotate(IntPoint2D(x, y)); auto r = fi.RotateRaw(IntPoint2D(x, y));
        FastRowRotation row(fi, ry); auto w = row.Rotate(rx);
        std::printf(" %d %d %d %d %d %d", p.x, p.y, r.x, r.y, w.x, w.y);
        FastIntegerRotation fj(Angle::Native(H(sang))); fj.Scale(mul);
        auto pj = fj.Rotate(IntPoint2D(x, y)); std::printf(" %d %d", pj.x, pj.y); }
      std::printf(" %d", compare_squared(x, y, mul * 7 + rx));
    } else if(cmd == "mxline") {
      // covc: Line2D DotProduct/CrossProduct/GetVector
      std::string s[8]; for(auto &z : s) is >> z;
      Line2D<DoublePoint2D> l1(DoublePoint2D(H(s[0]), H(s[1])), DoublePoint2D(H(s[2]), H(s[3])));
      Line2D<DoublePoint2D> l2(DoublePoint2D(H(s[4]), H(s[5])), DoublePoint2D(H(s[6]), H(s[7])));
      std::printf(" "); D(l1.CrossProduct());
      std::printf(" "); D(l2.CrossProduct());
    } else if(cmd == "mxvec") {
      // covc: Vector(x,y), Zuweisung der Komponenten
      std::string sx, sy, sk; is >> sx >> sy >> sk;
      Vector v(H(sx), H(sy)); std::printf(" "); D(v.x); std::printf(" "); D(v.y);
      Vector w; w.x = H(sx); w.y = H(sy); w.x += H(sk); std::printf(" "); D(w.x); std::printf(" "); D(w.y);
    } else if(cmd == "mxsun") {
      // covc: SunEphemeris vollstaendig (alle Felder, Polarfaelle, Suedhalbkugel, CalcAzimuth)
      unsigned yr, mo, dy, hr, mn, sc; double lat, lon; int tz;
      is >> yr >> mo >> dy >> hr >> mn >> sc >> lat >> lon >> tz;
      GeoPoint gp(Angle::Degrees(lon), Angle::Degrees(lat));
      BrokenDateTime dt(yr, mo, dy, hr, mn, sc);
      RoughTimeDelta tzd = RoughTimeDelta::FromMinutes(tz);
      auto r = SunEphemeris::CalcSunTimes(gp, dt, tzd);
      for(double v : {r.day_length, r.morning_twilight, r.evening_twilight, r.time_of_noon, r.time_of_sunset, r.time_of_sunrise}) { std::printf(" "); D(v); }
      // Azimut nutzt SinCos: Apple __sincos weicht von Android (sin+cos getrennt) um bis zu einige ulp ab -> als float verglichen
      std::printf(" "); D((double)(float)r.azimuth.Native());
      std::printf(" "); D((double)(float)SunEphemeris::CalcAzimuth(gp, dt, tzd).Native());
    } else if(cmd == "mxar") {
      // covc: AngleRange Extend/IntersectWith/IsInside(Range)
      std::string s[5]; for(auto &z : s) is >> z;
      AngleRange r1(Angle::Native(H(s[0])), Angle::Native(H(s[1])));
      AngleRange r2(Angle::Native(H(s[2])), Angle::Native(H(s[3])));
      Angle v = Angle::Native(H(s[4]));
      std::printf(" %d %d %d", (int)r1.IsInside(r2), (int)r2.IsInside(r1), (int)r1.Overlaps(r2));
      { AngleRange c = r1; bool e = c.Extend(v); std::printf(" %d ", (int)e); D(c.start.Native()); std::printf(" "); D(c.end.Native()); }
      { AngleRange c = r1; bool e = c.IntersectWith(r2); std::printf(" %d ", (int)e); D(c.start.Native()); std::printf(" "); D(c.end.Native()); }
      std::printf(" "); D(r2.GetLength().Native()); std::printf(" "); D(r2.GetMiddle().Native());
    } else if(cmd == "mxdwf") {
      // covc: DifferentialWindowFilter Clear, GetDeltaXChecked, Umlauf
      DifferentialWindowFilter<10> d; d.Clear(); std::string op;
      while(is >> op) {
        if(op == "p") { std::string sx, sy; is >> sx >> sy; d.Push(H(sx), H(sy)); }
        else if(op == "c") d.Clear();
        else break;
        std::printf(" |%d ", (int)d.IsEmpty()); D(d.GetDeltaXChecked());
        if(!d.IsEmpty()) {
          std::printf(" "); D(d.GetFirstX()); std::printf(" "); D(d.GetLastX());
          std::printf(" "); D(d.GetDeltaX()); std::printf(" "); D(d.GetDeltaY());
          std::printf(" %d", (int)d.HasEnoughData(0.5));
          std::printf(" "); D(d.DeriveAverage());
        }
      }
    } else if(cmd == "zfinv") {
      // covc: ZeroFinder mit xmin>xmax (nur find_zero; im Original nur ohne assert (Release) erreichbar)
      int kind; std::string sxmin, sxmax, stol, sxs; is >> kind >> sxmin >> sxmax >> stol >> sxs;
      TestZeroFinder zf(kind, H(sxmin), H(sxmax), H(stol));
      std::printf(" "); D(zf.find_zero(H(sxs)));
    } else if(cmd == "kalmanv") {
      // covc: KalmanFilter1d::SetAccelerationVariance + Reset(x,v) mitten in der Folge
      std::string sva, sv2, sx0, sv0; int n; is >> sva >> sv2 >> sx0 >> sv0 >> n;
      KalmanFilter1d kf(H(sva));
      kf.SetAccelerationVariance(H(sv2));
      kf.Reset(H(sx0), H(sv0));
      for(int i = 0; i < n; ++i) {
        std::string sz, sv, sd; is >> sz >> sv >> sd;
        kf.Update(H(sz), H(sv), H(sd));
        std::printf(" "); D(kf.GetXAbs()); std::printf(" "); D(kf.GetXVel());
        std::printf(" "); D(kf.GetCovAbsAbs()); std::printf(" "); D(kf.GetCovAbsVel()); std::printf(" "); D(kf.GetCovVelVel());
      }
    } else if(cmd == "stre") {
      // covc: SelfTimingKalmanFilter1d::Update() mit ECHTER Uhr. Deterministisch, weil var_accel=0
      // (SetAccelerationVariance(0)+Reset): p_abs_vel=p_vel_vel=0, x_vel=0 -> Ergebnis unabhaengig von dt.
      int mode, n; std::string sva, sx0; is >> mode >> sva >> sx0 >> n;
      using Duration = SelfTimingKalmanFilter1d::Duration;
      const auto max_dt = mode == 0 ? Duration::zero()
        : std::chrono::duration_cast<Duration>(std::chrono::duration<double>(1.e9));
      SelfTimingKalmanFilter1d st(max_dt, H(sva));
      st.SetAccelerationVariance(0.0);
      st.Reset(H(sx0), 0.0);
      for(int i = 0; i < n; ++i) {
        std::string sz, sv; is >> sz >> sv;
        st.Update(H(sz), H(sv));
        std::printf(" "); D(st.GetXAbs()); std::printf(" "); D(st.GetXVel());
        std::printf(" "); D(st.GetCovAbsAbs()); std::printf(" "); D(st.GetCovAbsVel()); std::printf(" "); D(st.GetCovVelVel());
      }
    } else if(cmd == "cmpsq") {
      int a, b, c; is >> a >> b >> c;
      std::printf(" %d", compare_squared(a, b, c));
    } else {
      std::printf(" UNBEKANNT");
    }
    std::printf("\n");
  }
}
