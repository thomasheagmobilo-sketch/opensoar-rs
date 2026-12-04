// Referenz-Treiber für Geo: liest "befehl a b c ..." je Zeile, gibt Ergebnis als Hex-Bits aus (doubles) bzw. Dezimal/Angle.
// Ruft ausschließlich die Original-C++-Klassen aus ~/opensoar-ng/src/Geo auf.
#include "Geo/GeoPoint.hpp"
#include "Geo/GeoVector.hpp"
#include "Geo/GeoBounds.hpp"
#include "Geo/GeoClip.hpp"
#include "Geo/GeoEllipse.hpp"
#include "Geo/Geoid.hpp"
#include "Geo/UTM.hpp"
#include "Geo/Quadrilateral.hpp"
#include "Geo/SpeedVector.hpp"
#include "Geo/SearchPointVector.hpp"
#include "Geo/ConvexHull/GrahamScan.hpp"
#include "Geo/ConvexHull/PolygonInterior.hpp"
#include "Geo/Memento/DistanceMemento.hpp"
#include "Geo/Memento/GeoVectorMemento.hpp"
#include "Geo/Flat/FlatGeoPoint.hpp"
#include "Geo/Flat/FlatPoint.hpp"
#include "Geo/Flat/FlatLine.hpp"
#include "Geo/Flat/FlatRay.hpp"
#include "Geo/Flat/FlatEllipse.hpp"
#include "Geo/Flat/FlatBoundingBox.hpp"
#include "Geo/Flat/FlatProjection.hpp"
#include "Geo/Flat/TaskProjection.hpp"
#include "Geo/Math.hpp"
#include "Geo/SimplifiedMath.hpp"
#include "Geo/FAISphere.hpp"
#include "Math/Vector.hpp"
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <iostream>
#include <string>
#include <sstream>
#include <vector>

static void D(double x){ uint64_t u; std::memcpy(&u,&x,8); std::printf("%016llx", (unsigned long long)u); }
static double H(const std::string&s){ uint64_t u=std::stoull(s,nullptr,16); double x; std::memcpy(&x,&u,8); return x; }

static std::vector<std::string> t;
static size_t ti = 0;
static double N(){ return H(t[ti++]); }
static Angle AN(){ return Angle::Native(N()); }
static int I(){ return std::stoi(t[ti++]); }
static unsigned U(){ return (unsigned)std::stoul(t[ti++]); }
static double DI(){ return (double)std::stoll(t[ti++]); }
static GeoPoint GP(){ return GeoPoint(AN(), AN()); }
static FlatGeoPoint FGP(){ return FlatGeoPoint(I(), I()); }

static void G(const GeoPoint &p){ D(p.longitude.Native()); std::printf(" "); D(p.latitude.Native()); }
static void F(const FlatPoint &p){ D(p.x); std::printf(" "); D(p.y); }
static void FI(const FlatGeoPoint &p){ std::printf("%d %d", p.x, p.y); }
static void B(bool v){ std::printf("%d", v ? 1 : 0); }
static void I64(int v){ std::printf("%d", v); }
static void U32(unsigned v){ std::printf("%u", v); }
static void SP(){ std::printf(" "); }

static void bounds_out(const GeoBounds &bb){
  D(bb.GetWest().Native()); SP(); D(bb.GetEast().Native()); SP();
  D(bb.GetSouth().Native()); SP(); D(bb.GetNorth().Native());
}
static void fbb_out(const FlatBoundingBox &bb){
  FI(bb.GetLowerLeft()); SP(); FI(bb.GetUpperRight());
}

int main(){
  std::string line;
  while(std::getline(std::cin,line)){
    std::istringstream is(line);
    std::string c, a;
    t.clear(); ti = 0;
    while(is >> a) t.push_back(a);
    if (t.empty()) continue;
    c = t[0]; ti = 1;
    std::printf("%s ", c.c_str());

    if(c == "distance"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      D(p1.Distance(p2));
    }
    else if(c == "bearing"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      D(p1.Bearing(p2).Native());
    }
    else if(c == "distancebearing"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      auto gv = p1.DistanceBearing(p2);
      D(gv.distance); SP(); D(gv.bearing.Native());
    }
    else if(c == "distances"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      D(p1.DistanceS(p2));
    }
    else if(c == "bearings"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      D(p1.BearingS(p2).Native());
    }
    else if(c == "intermediatepoint"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      auto p3 = p1.IntermediatePoint(p2, N());
      G(p3);
    }
    else if(c == "middle"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      auto p3 = p1.Middle(p2);
      G(p3);
    }
    else if(c == "findlatlong"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      auto p2 = FindLatitudeLongitude(p1, AN(), N());
      G(p2);
    }
    else if(c == "projecteddistance"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p3(Angle::Native(N()), Angle::Native(N()));
      D(ProjectedDistance(p1, p2, p3));
    }
    else if(c == "doubledistance"){
      GeoPoint p1(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p2(Angle::Native(N()), Angle::Native(N()));
      GeoPoint p3(Angle::Native(N()), Angle::Native(N()));
      D(DoubleDistance(p1, p2, p3));
    }
    else if(c == "faisphere_dist_to_angle"){
      D(FAISphere::EarthDistanceToAngle(N()).Native());
    }
    else if(c == "faisphere_angle_to_dist"){
      D(FAISphere::AngleToEarthDistance(AN()));
    }
    else if(c == "geoid"){
      D(EGM96::LookupSeparation(GP()));
    }
    else if(c == "utmfromgeo"){
      UTM u = UTM::FromGeoPoint(GP());
      I64(u.zone_number); SP(); I64((int)u.zone_letter); SP();
      D(u.easting); SP(); D(u.northing);
    }
    else if(c == "utmto"){
      UTM u((uint_least8_t)I(), (char)I(), N(), N());
      G(u.ToGeoPoint());
    }
    else if(c == "geovector"){
      GeoPoint p1 = GP(), p2 = GP();
      GeoVector v(p1, p2);
      D(v.distance); SP(); D(v.bearing.Native()); SP();
      G(v.EndPoint(p1)); SP(); G(v.MidPoint(p1)); SP(); B(v.IsValid());
    }
    else if(c == "speedvector" || c == "speedvectorbn"){
      double x, y;
      if (c == "speedvector") { x = N(); y = N(); }
      else { Angle b = AN(); double n = N(); x = n * b.sin(); y = n * b.cos(); }
      SpeedVector v(x, y);
      D(v.bearing.Native()); SP(); D(v.norm); SP();
      D(v.Reciprocal().bearing.Native()); SP(); B(v.IsZero()); SP(); B(v.IsNonZero());
    }
    else if(c == "geobounds"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      bounds_out(bb); SP(); D(bb.GetWidth().Native()); SP(); D(bb.GetHeight().Native()); SP();
      B(bb.IsValid()); SP(); B(bb.Check()); SP(); B(bb.IsEmpty()); SP();
      D(bb.GetGeoWidth()); SP(); D(bb.GetGeoHeight()); SP(); G(bb.GetCenter()); SP();
      D(bb.Scale(2).GetWest().Native()); SP(); D(bb.Scale(2).GetEast().Native());
    }
    else if(c == "geoboundsextend"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      GeoPoint p = GP();
      B(bb.Extend(p)); SP(); bounds_out(bb); SP();
      B(bb.IsInside(p.longitude, p.latitude)); SP(); B(bb.IsInside(p)); SP();
      GeoBounds inner(AN(), AN(), AN(), AN());
      B(bb.Overlaps(inner)); SP(); B(bb.IntersectWith(inner)); SP();
      D(bb.GetWest().Native()); SP(); D(bb.GetEast().Native());
    }
    else if(c == "quadbounds"){
      GeoPoint a = GP(), b = GP(), c2 = GP(), d = GP();
      GeoQuadrilateral q{a, b, c2, d};
      bounds_out(q.GetBounds()); SP(); B(q.IsDefined()); SP(); B(q.Check());
    }
    else if(c == "geoclipline"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      GeoPoint a = GP(), b = GP();
      GeoClip clip(bb);
      B(clip.ClipLine(a, b)); SP(); G(a); SP(); G(b);
    }
    else if(c == "geoclippoly"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      unsigned n = U();
      std::vector<GeoPoint> src(n);
      for (unsigned i = 0; i < n; ++i) src[i] = GP();
      GeoClip clip(bb);
      std::vector<GeoPoint> dest(n * 3 + 1);
      unsigned m = clip.ClipPolygon(dest.data(), src.data(), n);
      U32(m);
      for (unsigned i = 0; i < m; ++i) { SP(); G(dest[i]); }
    }
    else if(c == "geoellipse"){
      GeoPoint f1 = GP(), f2 = GP(), p = GP();
      double t = N();
      GeoPoint p2 = GP();
      FlatProjection proj;
      proj.SetCenter(f1);
      GeoEllipse e(f1, f2, p, proj);
      G(e.Parametric(t)); SP();
      auto i = e.IntersectExtended(p2);
      U32(i ? 2 : 0);
      if (i) { SP(); G(i->first); SP(); G(i->second); }
    }
    else if(c == "flatgeopoint"){
      FlatGeoPoint a = FGP(), b = FGP();
      double t = N();
      U32(a.Distance(b)); SP(); U32(a.DistanceSquared(b)); SP();
      I64(a.CrossProduct(b)); SP(); I64(a.DotProduct(b)); SP();
      FI(a * t); SP(); B(a.Sort(b));
    }
    else if(c == "aflatgeopoint"){
      AFlatGeoPoint a(I(), I(), I()), b(I(), I(), I());
      a.RoundLocation();
      b.RoundLocation();
      I64(a.x); SP(); I64(a.y); SP(); I64(a.altitude); SP(); B(a.Sort(b));
    }
    else if(c == "flatpoint"){
      FlatPoint p(DI(), DI()), q(DI(), DI());
      Angle ang = AN();
      FlatPoint r = p; r.Rotate(ang);
      F(r); SP(); D(p.Distance(q)); SP(); D(p.Magnitude()); SP();
      D(p.CrossProduct(q)); SP(); D(p.DotProduct(q)); SP(); F(p.Half()); SP();
      FlatPoint s = p; s.MultiplyY(2.0); D(s.y);
    }
    else if(c == "flatline"){
      FlatLine l(FlatPoint(DI(), DI()), FlatPoint(DI(), DI()));
      double r = N();
      FlatPoint c(DI(), DI());
      Angle ang = AN();
      D(l.GetAngle().Native()); SP(); D(l.GetDistance()); SP(); D(l.CrossProduct()); SP();
      D(l.GetSquaredDistance()); SP(); F(l.GetMiddle()); SP();
      auto i0 = l.IntersectOriginCircle(r);
      U32(i0 ? 2 : 0);
      if (i0) { SP(); F(i0->first); SP(); F(i0->second); }
      SP();
      auto i1 = l.IntersectCircle(r, c);
      U32(i1 ? 2 : 0);
      if (i1) { SP(); F(i1->first); SP(); F(i1->second); }
      FlatLine rot = l; rot.Rotate(ang); SP(); F(rot.a); SP(); F(rot.b);
    }
    else if(c == "flatray"){
      FlatRay ray(FGP(), FGP());
      double t = N();
      FlatRay other(FGP(), FGP());
      U32(ray.Magnitude()); SP(); FI(ray.Parametric(t)); SP();
      D(ray.Intersects(other)); SP(); B(ray.IntersectsDistinct(other)); SP();
      D(ray.DistinctIntersection(other));
    }
    else if(c == "flatellipse"){
      FlatEllipse e(FlatPoint(DI(), DI()), FlatPoint(DI(), DI()), FlatPoint(DI(), DI()));
      double t = N();
      FlatPoint p(DI(), DI());
      F(e.Parametric(t)); SP();
      auto i = e.IntersectExtended(p);
      U32(i ? 2 : 0);
      if (i) { SP(); F(i->first); SP(); F(i->second); }
    }
    else if(c == "flatbbox"){
      FlatBoundingBox bb(FGP(), FGP());
      FlatGeoPoint p = FGP(), off = FGP();
      FlatRay ray(FGP(), FGP());
      FlatBoundingBox other(FGP(), FGP());
      U32(bb.SquareDistanceTo(p)); SP(); U32(bb.Distance(other)); SP();
      B(bb.IsInside(p)); SP(); B(bb.Overlaps(other)); SP(); FI(bb.GetCenter()); SP();
      U32(bb.GetWidth()); SP(); U32(bb.GetHeight()); SP(); B(bb.Intersects(ray));
      bb.Expand(p); SP(); FI(bb.GetLowerLeft()); SP(); FI(bb.GetUpperRight());
      bb.Grow(2); SP(); FI(bb.GetLowerLeft()); SP(); FI(bb.GetUpperRight());
      bb.Merge(other); SP(); FI(bb.GetLowerLeft()); SP(); FI(bb.GetUpperRight());
      bb.Shift(off); SP(); FI(bb.GetLowerLeft()); SP(); FI(bb.GetUpperRight());
    }
    else if(c == "flatprojection"){
      FlatProjection proj;
      proj.SetCenter(GP());
      GeoPoint p = GP();
      double range = N();
      D(proj.GetApproximateScale()); SP();
      FI(proj.ProjectInteger(p)); SP(); F(proj.ProjectFloat(p)); SP();
      G(proj.Unproject(proj.ProjectInteger(p))); SP();
      G(proj.Unproject(proj.ProjectFloat(p))); SP();
      D(proj.ProjectRangeFloat(p, range)); SP(); I64(proj.ProjectRangeInteger(p, range)); SP();
      const Angle delta_lat = AN(), delta_lon = AN();
      GeoBounds bb(proj.GetCenter().latitude + delta_lat, proj.GetCenter().longitude + delta_lon,
                   proj.GetCenter().latitude - delta_lat, proj.GetCenter().longitude - delta_lon);
      FlatBoundingBox fbb = proj.Project(bb);
      fbb_out(fbb); SP(); bounds_out(proj.Unproject(fbb)); SP();
      fbb_out(proj.ProjectSquare(p, range)); SP(); B(proj.IsValid());
    }
    else if(c == "taskprojection"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      GeoPoint ref = GP(), scan = GP();
      TaskProjection tp(bb);
      G(tp.GetCenter()); SP(); bounds_out(tp.GetBounds()); SP(); D(tp.ApproxRadius()); SP();
      B(tp.Scan(scan)); SP(); B(tp.Update()); SP(); G(tp.GetCenter());
      tp.Reset(ref); SP(); B(tp.IsValid()); SP(); bounds_out(tp.GetBounds()); SP();
      B(tp.Scan(scan)); SP(); B(tp.Update()); SP(); G(tp.GetCenter());
    }
    else if(c == "graham"){
      unsigned n = U();
      SearchPointVector v;
      for (unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GP()));
      double tol = N();
      B(PruneInterior(v, tol)); SP(); U32(v.size());
      for (const auto &sp : v) { SP(); G(sp.GetLocation()); }
    }
    else if(c == "polygongeo"){
      unsigned n = U();
      SearchPointVector v;
      for (unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GP()));
      GeoPoint p = GP();
      B(PolygonInterior(p, v.begin(), v.end()));
    }
    else if(c == "polygonflat"){
      unsigned n = U();
      SearchPointVector v;
      for (unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GeoPoint::Invalid(), FGP()));
      FlatGeoPoint p = FGP();
      B(PolygonInterior(p, v.begin(), v.end()));
    }
    else if(c == "searchpoint"){
      FlatProjection proj;
      proj.SetCenter(GP());
      GeoPoint loc = GP();
      FlatGeoPoint floc = FGP();
      SearchPoint sp(loc, proj);
      FI(sp.GetFlatLocation()); SP();
      SearchPoint sf(floc, proj);
      FI(sf.GetFlatLocation()); SP();
      SearchPoint fixed(loc, floc);
      U32(fixed.FlatDistanceTo(sf)); SP(); U32(fixed.FlatSquareDistanceTo(sf)); SP();
      D(fixed.DistanceTo(loc)); SP(); B(fixed.IsValid()); SP(); B(fixed.Equals(sp));
    }
    else if(c == "searchpointvector"){
      FlatProjection proj;
      proj.SetCenter(GP());
      unsigned n = U();
      SearchPointVector v;
      for (unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GP(), proj));
      FlatGeoPoint q = FGP();
      GeoPoint gq = GP();
      FlatRay ray(FGP(), FGP());
      B(v.IsInside(gq)); SP(); B(v.IsInside(q)); SP();
      FI(v.NearestPoint(q)); SP();
      auto ni = v.NearestIndexConvex(q);
      I64(ni == v.end() ? -1 : (int)(ni - v.begin())); SP();
      fbb_out(v.CalculateBoundingbox()); SP(); bounds_out(v.CalculateGeoBounds()); SP();
      B(v.IntersectsWith(ray)); SP();
      auto first = v.begin();
      I64(n ? (int)(v.NextCircular(first) - v.begin()) : 0); SP();
      I64(n ? (int)(v.PreviousCircular(first) - v.begin()) : 0); SP();
      B(v.PruneInterior()); SP(); U32(v.size());
    }
    else if(c == "distancememento"){
      GeoPoint a = GP(), b = GP(), c2 = GP();
      DistanceMemento m;
      D(m.Distance(a, b)); SP(); D(m.Distance(a, b)); SP(); D(m.Distance(a, c2));
    }
    else if(c == "geovectormemento"){
      GeoPoint a = GP(), b = GP(), c2 = GP();
      GeoVectorMemento m;
      auto v1 = m.calc(a, b);
      D(v1.distance); SP(); D(v1.bearing.Native()); SP();
      auto v2 = m.calc(a, b);
      D(v2.distance); SP(); D(v2.bearing.Native()); SP();
      auto v3 = m.calc(a, c2);
      D(v3.distance); SP(); D(v3.bearing.Native());
    }
    else if(c == "covx"){
      std::string sub; sub = t[ti++];
      if(sub == "gp"){
        GeoPoint a = GP(), b2 = GP(); double tt = N();
        G(a.Parametric(b2, tt)); SP(); G(a.Interpolate(b2, tt)); SP();
        G(a * tt); SP(); G(a + b2); SP(); G(a - b2); SP();
        GeoPoint c3 = a; c3 += b2; G(c3);
      } else if(sub == "sm"){
        GeoPoint a = GP(), b2 = GP(), c3 = GP(); Angle br = AN(); double dd = N();
        G(FindLatitudeLongitudeS(a, br, dd)); SP();
        G(FindLatitudeLongitudeS(a, br, 0.0)); SP();
        D(ProjectedDistanceS(a, b2, c3)); SP(); D(ProjectedDistanceS(a, a, c3)); SP();
        D(ProjectedDistanceS(a, b2, a)); SP();
        double vd; Angle vb; DistanceBearingS(a, b2, &vd, &vb); D(vd); SP(); D(vb.Native()); SP();
        double vd0; Angle vb0; DistanceBearingS(a, a, &vd0, &vb0); D(vd0); SP(); D(vb0.Native());
      } else if(sub == "fl"){
        double x1 = N(), y1 = N(), x2 = N(), y2 = N(), x3 = N(), y3 = N(), x4 = N(), y4 = N();
        FlatLine l1(FlatPoint(x1, y1), FlatPoint(x2, y2)), l2(FlatPoint(x3, y3), FlatPoint(x4, y4));
        D(l1.LocatePoint(FlatPoint(x3, y3))); SP(); D(l1.DotProduct(l2)); SP();
        FlatLine l3 = l1 + FlatPoint(x3, y3); D(l3.a.x); SP(); D(l3.b.y); SP();
        FlatPoint p(x1, y1), q(x2, y2);
        F(p * x3); SP(); { auto z = p + q; D(z.x); SP(); D(z.y); SP(); auto z2 = p - q; D(z2.x); SP(); D(z2.y); SP(); auto z3 = -p; D(z3.x); SP(); D(z3.y); SP(); auto z4 = p / (x3 + 100.0); D(z4.x); SP(); D(z4.y); SP(); }
        FlatPoint r = p; r -= q; F(r); SP();
        FlatGeoPoint g1((int)x1, (int)y1);
        { auto z5 = -g1; I64(z5.x); SP(); I64(z5.y); SP(); } I64(g1.DotProduct(g1));
      } else if(sub == "bb"){
        FlatGeoPoint ll = FGP(), ur = FGP(); FlatGeoPoint p0 = FGP(), p1 = FGP();
        FlatBoundingBox bb(FlatGeoPoint(std::min(ll.x, ur.x), std::min(ll.y, ur.y)),
                           FlatGeoPoint(std::max(ll.x, ur.x), std::max(ll.y, ur.y)));
        FlatRay ray(p0, p1);
        B(bb.Intersects(ray));
      } else if(sub == "thin"){
        FlatProjection proj; proj.SetCenter(GP());
        unsigned n = U(); unsigned mx = U(); double tol = N();
        SearchPointVector v, v2;
        for(unsigned i = 0; i < n; ++i){ v.push_back(SearchPoint(GP(), proj)); }
        v2 = v;
        B(v.ThinToSize(mx)); SP(); U32(v.size());
        for(auto &s : v){ SP(); FI(s.GetFlatLocation()); }
        SP(); B(PruneInterior(v2, tol)); SP(); U32(v2.size());
        for(auto &s : v2){ SP(); FI(s.GetFlatLocation()); }
        SearchPointVector v3; v3.push_back(SearchPoint(GeoPoint(Angle::Native(0.1), Angle::Native(0.2)), proj));
        SP(); FI(v3.NearestPoint(FlatGeoPoint(5, 5)));
      } else if(sub == "gb"){
        GeoPoint a = GP(), b2 = GP(), c3 = GP(), d2 = GP();
        GeoBounds g1(a); g1.Extend(b2);
        GeoBounds g2(c3); g2.Extend(d2);
        B(g1.IsInside(g2)); SP(); B(g1.IsInside(a)); SP(); G(g1.GetSouthEast()); SP();
        GeoBounds g3(a); g3.SetInvalid(); B(g3.IsValid()); SP();
        GeoBounds g4 = GeoBounds::Invalid(); B(g4.IsValid());
      } else if(sub == "deg"){
        GeoPoint a = GP(), b2 = GP(); double tt = N(); Angle br = AN(); double eps = N();
        GeoPoint near2(a.longitude + Angle::Native(eps), a.latitude + Angle::Native(eps));
        G(IntermediatePoint(a, a, tt)); SP(); G(IntermediatePoint(a, near2, tt)); SP();
        G(IntermediatePoint(a, b2, tt)); SP();
        G(IntermediatePoint(a, a, -1.0)); SP(); G(IntermediatePoint(a, near2, -1.0)); SP(); D(DoubleDistance(a, a, b2)); SP(); D(DoubleDistance(a, b2, b2)); SP();
        D(ProjectedDistance(a, b2, a)); SP(); D(ProjectedDistance(a, a, b2)); SP();
        G(FindLatitudeLongitude(a, br, 0.0)); SP();
        GeoBounds g1 = GeoBounds::Invalid(); B(g1.Extend(GeoPoint::Invalid())); SP();
        G(g1.GetCenter()); SP(); B(g1.Scale(2.0).IsValid()); SP();
        SearchPointVector ev;
        FlatProjection pj; pj.SetCenter(a);
        I64(0); SP(); FI(ev.NearestPoint(FlatGeoPoint(3, 4))); SP(); fbb_out(ev.CalculateBoundingbox()); SP();
        SearchPointVector dup; SearchPoint sp1(a, pj); dup.push_back(sp1); dup.push_back(sp1); dup.push_back(SearchPoint(b2, pj));
        FI(dup.NearestPoint(FlatGeoPoint(3, 4))); SP();
        SearchPointVector tie;
        tie.push_back(SearchPoint(GeoPoint(a.longitude, a.latitude), pj));
        tie.push_back(SearchPoint(GeoPoint(a.longitude, a.latitude + Angle::Native(0.01)), pj));
        tie.push_back(SearchPoint(GeoPoint(a.longitude, a.latitude - Angle::Native(0.01)), pj));
        tie.push_back(SearchPoint(GeoPoint(a.longitude + Angle::Native(0.01), a.latitude), pj));
        tie.push_back(SearchPoint(GeoPoint(a.longitude - Angle::Native(0.01), a.latitude + Angle::Native(0.003)), pj));
        B(tie.PruneInterior()); SP(); U32(tie.size());
        for(auto &s : tie){ SP(); G(s.GetLocation()); }
      } else if(sub == "circ"){
        FlatProjection pj; pj.SetCenter(GP()); unsigned n = U();
        SearchPointVector v; for(unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GP(), pj));
        for(auto it = v.begin(); it != v.end(); ++it){ I64((int)(v.NextCircular(it) - v.begin())); SP(); I64((int)(v.PreviousCircular(it) - v.begin())); SP(); }
        SearchPointVector e; I64(0);
      } else if(sub == "misc"){
        GeoPoint a = GP(), b2 = GP(), c3 = GP(); double dd = N(); Angle br = AN(); double nn = N();
        int al1 = I(), al2 = I(); FlatGeoPoint fp = FGP();
        GeoPoint inv = a; inv.SetInvalid(); G(inv); SP(); B(inv.IsValid()); SP();
        D(a.ProjectedDistance(b2, c3)); SP();
        GeoVector gv(dd, br); gv.SetInvalid(); D(gv.distance); SP(); B(gv.IsValid()); SP();
        FlatProjection pj; pj.SetCenter(b2); SearchPoint sp(a, pj); SearchPoint sq(c3, pj);
        sp.Project(pj); FI(sp.GetFlatLocation()); SP();
        SearchPointVector sv; sv.push_back(sp); sv.push_back(sq);
        FlatProjection pj2; pj2.SetCenter(a); for(auto &x : sv) x.Project(pj2); FI(sv[0].GetFlatLocation()); SP(); FI(sv[1].GetFlatLocation()); SP();
        sp.SetInvalid(); B(sp.IsValid()); SP();
        Vector vv(SpeedVector(br, nn)); D(vv.x); SP(); D(vv.y); SP();
        AFlatGeoPoint ap(fp.x, fp.y, al1), aq(fp.x, fp.y, al2);
        B(ap.Sort(aq)); SP(); B(aq.Sort(ap));
      } else if(sub == "ovl"){
        FlatGeoPoint a1 = FGP(), a2 = FGP(), b1 = FGP(), b2 = FGP();
        FlatBoundingBox x(FlatGeoPoint(std::min(a1.x, a2.x), std::min(a1.y, a2.y)), FlatGeoPoint(std::max(a1.x, a2.x), std::max(a1.y, a2.y)));
        FlatBoundingBox y(FlatGeoPoint(std::min(b1.x, b2.x), std::min(b1.y, b2.y)), FlatGeoPoint(std::max(b1.x, b2.x), std::max(b1.y, b2.y)));
        B(x.Overlaps(y)); SP(); B(y.Overlaps(x));
      } else std::printf("UNBEKANNT2");
    }
    else if(c == "gxs"){
      GeoPoint p1 = GP(), p2 = GP(); Angle ang = AN(); double dist = N(); GeoPoint p3 = GP();
      double dd = 0; Angle bb = Angle::Zero();
      DistanceBearingS(p1, p2, &dd, &bb);
      D(dd); SP(); D(bb.Native()); SP();
      G(FindLatitudeLongitudeS(p1, ang, dist)); SP();
      D(ProjectedDistanceS(p1, p2, p3));
    }
    else if(c == "gxgp"){
      GeoPoint p = GP(), q = GP(); double t = N(); GeoPoint r = GP(); GeoPoint n = GP();
      G(p.Parametric(q, t)); SP(); G(p.Interpolate(q, t)); SP();
      G(p * t); SP(); G(p + q); SP();
      GeoPoint s = p; s += q; G(s); SP();
      G(p - q); SP();
      GeoPoint iv = p; iv.SetInvalid(); B(iv.IsValid()); SP(); B(p.IsValid()); SP();
      n.Normalize(); G(n); SP();
      GeoVector gv = p.DistanceBearingS(q);
      D(gv.distance); SP(); D(gv.bearing.Native()); SP();
      D(r.ProjectedDistance(p, q)); SP();
      AGeoPoint ap(p, t); G(ap); SP(); D(ap.altitude);
    }
    else if(c == "gxflat"){
      FlatPoint a1(DI(), DI()), a2(DI(), DI()); double z = N();
      F(a1 * z); SP(); F(a1 + a2); SP();
      FlatPoint s = a1; s -= a2; F(s); SP();
      { auto n1 = -a1; auto n2 = a1 / z; D(n1.x); std::printf(" "); D(n1.y); SP(); D(n2.x); std::printf(" "); D(n2.y); SP(); }
      FlatGeoPoint g1 = FGP(), g2 = FGP();
      std::printf("%lld", (long long)g1.MagnitudeSquared()); SP();
      FlatGeoPoint ng(-g1.x, -g1.y); FI(ng); SP();
      FlatLine l1(a1, a2);
      FlatPoint l2a(DI(), DI()); FlatPoint l2b(DI(), DI());
      FlatLine l2(l2a, l2b);
      FlatPoint pp(DI(), DI());
      D(l1.LocatePoint(pp)); SP(); D(l1.DotProduct(l2)); SP();
      FlatLine ls = l1 + pp; F(ls.a); SP(); F(ls.b); SP();
      FlatLine lm = l1 - pp; F(lm.a); SP(); F(lm.b); SP();
      int al1 = I(), al2 = I();
      AFlatGeoPoint ag1(g1, al1), ag2(g2, al2);
      B(ag1.Sort(ag2)); SP(); B(ag2.Sort(ag1)); SP(); B(ag1.Sort(ag1));
    }
    else if(c == "gxbbox"){
      unsigned n = U(); std::vector<FlatGeoPoint> v;
      for (unsigned i = 0; i < n; ++i) v.push_back(FGP());
      FlatBoundingBox bb(v.begin(), v.end());
      fbb_out(bb); SP();
      FlatRay ray(FGP(), FGP());
      B(bb.Intersects(ray));
    }
    else if(c == "gxproj"){
      FlatProjection proj(GP());
      GeoPoint p = GP();
      G(proj.GetCenter()); SP(); D(proj.GetApproximateScale()); SP();
      FI(proj.ProjectInteger(p)); SP(); F(proj.ProjectFloat(p)); SP(); B(proj.IsValid());
    }
    else if(c == "gxtp"){
      TaskProjection tp;
      GeoPoint ref = GP(), sc = GP();
      tp.Reset(ref);
      B(tp.IsValid()); SP(); bounds_out(tp.GetBounds()); SP();
      B(tp.Scan(sc)); SP(); B(tp.Update()); SP(); G(tp.GetCenter());
    }
    else if(c == "gxspv"){
      FlatProjection proj; proj.SetCenter(GP());
      unsigned n = U(); SearchPointVector v;
      for (unsigned i = 0; i < n; ++i) v.push_back(SearchPoint(GP()));
      FlatGeoPoint q = FGP(); GeoPoint gq = GP(); FlatRay ray(FGP(), FGP());
      unsigned m = U(); unsigned idx = U();
      v.Project(proj);
      for (auto &sp : v) { FI(sp.GetFlatLocation()); SP(); }
      FI(v.NearestPoint(q)); SP();
      auto ni = v.NearestIndexConvex(q); I64(ni == v.end() ? -1 : (int)(ni - v.begin())); SP();
      fbb_out(v.CalculateBoundingbox()); SP(); bounds_out(v.CalculateGeoBounds()); SP();
      if (n >= 1) {
        unsigned k = idx % n;
        I64((int)(v.NextCircular(v.begin() + k) - v.begin())); SP();
        I64((int)(v.PreviousCircular(v.begin() + k) - v.begin())); SP();
        B(v.IsInside(gq)); SP(); B(v.IsInside(q)); SP(); B(v.IntersectsWith(ray)); SP();
      }
      B(v.ThinToSize(m)); SP(); U32(v.size());
    }
    else if(c == "gxsp"){
      GeoPoint l = GP(); FlatProjection proj; proj.SetCenter(GP());
      SearchPoint a = SearchPoint::Invalid(); B(a.IsValid()); SP();
      SearchPoint b(l); B(b.IsValid()); SP(); G(b.GetLocation()); SP();
      b.Project(proj); FI(b.GetFlatLocation()); SP();
      b.SetInvalid(); B(b.IsValid()); SP();
      SearchPoint d = SearchPoint(); G(d.GetLocation());
    }
    else if(c == "gxgv"){
      GeoVector z = GeoVector::Zero(); D(z.distance); SP(); D(z.bearing.Native()); SP();
      B(z.IsValid()); SP(); z.SetInvalid(); B(z.IsValid()); SP(); D(z.distance); SP();
      Angle ang = AN(); double nrm = N();
      SpeedVector sv(ang, nrm); D(sv.bearing.Native()); SP(); D(sv.norm); SP(); B(sv.IsZero()); SP();
      SpeedVector sz = SpeedVector::Zero(); D(sz.norm); SP(); D(sz.bearing.Native()); SP(); B(sz.IsNonZero()); SP();
      Vector vv(sv); D((double)(float)vv.x); SP(); D((double)(float)vv.y); SP();
      GeoQuadrilateral u = GeoQuadrilateral::Undefined(); B(u.IsDefined()); SP();
      G(u.top_left); SP(); G(u.top_right); SP(); G(u.bottom_left); SP(); G(u.bottom_right);
    }
    else if(c == "gxmem"){
      GeoPoint a = GP(), b = GP();
      DistanceMemento m; D(m.Distance(a, b)); SP();
      GeoVectorMemento gm; auto v = gm.calc(a, b); D(v.distance); SP(); D(v.bearing.Native());
    }
    else if(c == "gxbounds"){
      GeoBounds b1(AN(), AN(), AN(), AN());
      GeoBounds b2(AN(), AN(), AN(), AN());
      GeoBounds d = GeoBounds(); bounds_out(d); SP();
      G(b1.GetSouthEast()); SP();
      B(b1.IsInside(b2)); SP();
      B(b1.IsValid()); SP(); B(b1.Check()); SP(); G(b1.GetCenter()); SP();
      bounds_out(b1.Scale(0.5)); SP(); bounds_out(b1.Scale(2.0)); SP();
      GeoBounds inv = b1; inv.SetInvalid(); B(inv.IsValid()); SP(); G(inv.GetCenter()); SP();
      bounds_out(inv.Scale(2.0));
    }
    else if(c == "gxdb"){
      GeoPoint p = GP(), q = GP();
      double d = 12345.5; Angle b = Angle::Native(0.5);
      DistanceBearing(p, q, &d, &b); D(d); SP(); D(b.Native()); SP();
      double d2 = 12345.5; DistanceBearing(p, q, &d2, nullptr); D(d2); SP();
      Angle b2 = Angle::Native(0.5); DistanceBearing(p, q, nullptr, &b2); D(b2.Native());
    }
    else if(c == "gxover"){
      unsigned n1 = U(); std::vector<FlatGeoPoint> v1; for (unsigned i = 0; i < n1; ++i) v1.push_back(FGP());
      unsigned n2 = U(); std::vector<FlatGeoPoint> v2; for (unsigned i = 0; i < n2; ++i) v2.push_back(FGP());
      FlatBoundingBox b1(v1.begin(), v1.end()), b2(v2.begin(), v2.end());
      B(b1.Overlaps(b2)); SP(); B(b2.Overlaps(b1));
    }
    else if(c == "gxext"){
      GeoBounds bb(AN(), AN(), AN(), AN());
      GeoPoint p = GP(); GeoBounds iv = GeoBounds::Invalid();
      B(bb.Extend(GeoPoint::Invalid())); SP(); bounds_out(bb); SP();
      B(iv.Extend(p)); SP(); bounds_out(iv); SP();
      B(bb.Extend(p)); SP(); bounds_out(bb);
    }
    else if(c == "gxgraham"){
      unsigned n = U();
      SearchPointVector v1, v2;
      for (unsigned i = 0; i < n; ++i) { SearchPoint sp(GP()); v1.push_back(sp); v2.push_back(sp); }
      double tol = N();
      B(PruneInterior(v1)); SP(); U32(v1.size());
      for (const auto &sp : v1) { SP(); G(sp.GetLocation()); }
      SP(); B(PruneInterior(v2, tol)); SP(); U32(v2.size());
      for (const auto &sp : v2) { SP(); G(sp.GetLocation()); }
    }
    else if(c == "gxsv0"){
      SearchPointVector v; U32(v.size()); SP(); B(v.empty());
    }
    else if(c == "gxsn"){
      GeoPoint p1 = GP(), p2 = GP();
      Angle d = Angle::Native(0.25), b = Angle::Native(0.5);
      DistanceBearingS(p1, p2, (Angle*)nullptr, &b); D(b.Native()); SP();
      DistanceBearingS(p1, p2, &d, nullptr); D(d.Native()); SP();
      Angle d3 = Angle::Native(0.25), b3 = Angle::Native(0.5);
      DistanceBearingS(p1, p2, &d3, &b3); D(d3.Native()); SP(); D(b3.Native());
    }
    else {
      std::printf("UNBEKANNT");
    }
    std::printf("\n");
  }
}
