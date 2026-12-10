// k6: Referenz-Treiber fuer src/Formatter (alle Formatter ausser den UI-Teilen).
// Units, UserUnits, NMEAFormatter kommen aus libref; die uebrigen Formatter-.cpp werden direkt eingebunden.
// Zeile = "befehl arg ...", Doubles als 16-stelliges Hex der Bits, Strings hex-kodiert ("-" = leer), Ganzzahlen dezimal.
#include "Formatter/AirspaceFormatter.cpp"
#include "Formatter/AirspaceUserUnitsFormatter.cpp"
#include "Formatter/AngleFormatter.cpp"
#include "Formatter/ByteSizeFormatter.cpp"
#include "Formatter/GeoPointFormatter.cpp"
#include "Formatter/GlideRatioFormatter.cpp"
#include "Formatter/HexColor.cpp"
#include "Formatter/IGCFilenameFormatter.cpp"
#include "Formatter/LocalTimeFormatter.cpp"
#include "Formatter/TimeFormatter.cpp"
#include "Formatter/UserGeoPointFormatter.cpp"
#include "Formatter/Units.hpp"
#include "Formatter/UserUnits.hpp"
#include "Formatter/NMEAFormatter.hpp"
#include "Units/Units.hpp"
#include "Units/UnitsStore.hpp"
#include "Atmosphere/Pressure.hpp"
#include "NMEA/Info.hpp"
#include "Engine/Airspace/AirspaceCircle.hpp"
#include "Engine/Airspace/AirspaceAltitude.hpp"
#include "ui/canvas/PortableColor.hpp"
#include "time/BrokenDateTime.hpp"
#include "time/RoughTime.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cmath>
#include <string>
#include <iostream>
using namespace std;
static void D(double d){ uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static void HX(const char *s){ if (!s || !*s) { printf("-"); return; } for (const unsigned char *p = (const unsigned char *)s; *p; ++p) printf("%02x", *p); }
static string UH(const string &s){ // hex -> Bytes, "-" = leer
  string r; if (s == "-") return r;
  for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)strtoul(s.substr(i, 2).c_str(), nullptr, 16);
  return r;
}
static char B[2048], B2[2048];
static void clr(){ memset(B, 0, sizeof B); memset(B2, 0, sizeof B2); }
static Unit U_(int u){ return (Unit)u; }
static long long LL(){ long long x; cin >> x; return x; }
static double DD(){ string s; cin >> s; return H(s); }
static string SS(){ string s; cin >> s; return UH(s); }
static AirspaceAltitude ALT(){
  AirspaceAltitude a; a.altitude = DD(); a.flight_level = DD(); a.altitude_above_terrain = DD(); a.reference = (AltitudeReference)LL(); return a;
}
static BrokenDateTime BDT(){ unsigned y = LL(), mo = LL(), d = LL(), h = LL(), mi = LL(), s = LL(); return BrokenDateTime(y, mo, d, h, mi, s); }
static void SET(UnitSetting &s, int *a){
  s.distance_unit = (Unit)a[0]; s.altitude_unit = (Unit)a[1]; s.temperature_unit = (Unit)a[2]; s.speed_unit = (Unit)a[3];
  s.vertical_speed_unit = (Unit)a[4]; s.wind_speed_unit = (Unit)a[5]; s.task_speed_unit = (Unit)a[6]; s.pressure_unit = (Unit)a[7];
  s.wing_loading_unit = (Unit)a[8]; s.mass_unit = (Unit)a[9]; s.rotation_unit = (Unit)a[10];
}
static AirspaceCircle *mk(int c, int t, const AirspaceAltitude &b, const AirspaceAltitude &tp){
  auto *a = new AirspaceCircle(GeoPoint(Angle::Degrees(0), Angle::Degrees(0)), 1000.0);
  a->SetProperties(string(), (AirspaceClass)c, (AirspaceClass)t, b, tp); return a;
}
int main(){
  string c;
  while (cin >> c) {
    clr();
    // ---- Formatter/Units.cpp (Einheit je Aufruf) ----
    if (c == "fa") { int u = LL(); double v = DD(); bool iu = LL(); FormatAltitude(B, v, U_(u), iu); HX(B);
    } else if (c == "fm") { int u = LL(); double v = DD(); bool iu = LL(); FormatMass(B, v, U_(u), iu); HX(B);
    } else if (c == "fw") { int u = LL(); double v = DD(); bool iu = LL(); FormatWingLoading(B, v, U_(u), iu); HX(B);
    } else if (c == "fra") { int u = LL(); double v = DD(); bool iu = LL(); FormatRelativeAltitude(B, v, U_(u), iu); HX(B);
    } else if (c == "fd") { int u = LL(); double v = DD(); bool iu = LL(); int p = LL(); FormatDistance(B, v, U_(u), iu, p); HX(B);
    } else if (c == "fsd") { int u = LL(); double v = DD(); bool iu = LL(); int p = LL(); Unit r = FormatSmallDistance(B, v, U_(u), iu, p); HX(B); printf(" %d", (int)r);
    } else if (c == "fds") { int u = LL(); double v = DD(); bool iu = LL(); double s = DD(); double p = DD(); Unit r = FormatDistanceSmart(B, v, U_(u), iu, s, p); HX(B); printf(" %d", (int)r);
    } else if (c == "fs") { int u = LL(); double v = DD(); bool iu = LL(); bool p = LL(); FormatSpeed(B, v, U_(u), iu, p); HX(B);
    } else if (c == "gvf") { int u = LL(); bool iu = LL(); bool is = LL(); HX(GetVerticalSpeedFormat(U_(u), iu, is));
    } else if (c == "gvs") { int u = LL(); D(GetVerticalSpeedStep(U_(u)));
    } else if (c == "fv") { int u = LL(); double v = DD(); bool iu = LL(); bool is = LL(); FormatVerticalSpeed(B, v, U_(u), iu, is); HX(B);
    } else if (c == "ft") { int u = LL(); double v = DD(); bool iu = LL(); FormatTemperature(B, v, U_(u), iu); HX(B);
    } else if (c == "fp") { int u = LL(); double v = DD(); bool iu = LL(); FormatPressure(B, AtmosphericPressure::HectoPascal(v), U_(u), iu); HX(B);
    } else if (c == "gpf") { int u = LL(); bool iu = LL(); HX(GetPressureFormat(U_(u), iu));
    } else if (c == "gps") { int u = LL(); D(GetPressureStep(U_(u)));
    // ---- Formatter/UserUnits.cpp (Konfiguration per ucfg) ----
    } else if (c == "ucfg") { int a[11]; for (int i = 0; i < 11; i++) a[i] = LL(); UnitSetting s; SET(s, a); Units::SetConfig(s); printf("ok");
    } else if (c == "ufa") { double v = DD(); bool iu = LL(); FormatUserAltitude(v, B, iu); HX(B);
    } else if (c == "ufaa") { double v = DD(); bool iu = LL(); FormatAlternateUserAltitude(v, B, iu); HX(B);
    } else if (c == "ufra") { double v = DD(); bool iu = LL(); FormatRelativeUserAltitude(v, B, iu); HX(B);
    } else if (c == "ufw") { double v = DD(); bool iu = LL(); FormatUserWingLoading(v, B, iu); HX(B);
    } else if (c == "ufm") { double v = DD(); bool iu = LL(); FormatUserMass(v, B, iu); HX(B);
    } else if (c == "ufd") { double v = DD(); bool iu = LL(); int p = LL(); FormatUserDistance(v, B, iu, p); HX(B);
    } else if (c == "ufsd") { double v = DD(); bool iu = LL(); int p = LL(); Unit r = FormatSmallUserDistance(B, v, iu, p); HX(B); printf(" %d", (int)r);
    } else if (c == "ufds") { double v = DD(); bool iu = LL(); double s = DD(); double p = DD(); Unit r = FormatUserDistanceSmart(v, B, iu, s, p); HX(B); printf(" %d", (int)r);
    } else if (c == "ufms") { double v = DD(); bool iu = LL(); Unit r = FormatUserMapScale(v, B, iu); HX(B); printf(" %d", (int)r);
    } else if (c == "ufs") { double v = DD(); bool iu = LL(); bool p = LL(); FormatUserSpeed(v, B, iu, p); HX(B);
    } else if (c == "ufws") { double v = DD(); bool iu = LL(); bool p = LL(); FormatUserWindSpeed(v, B, iu, p); HX(B);
    } else if (c == "ufts") { double v = DD(); bool iu = LL(); bool p = LL(); FormatUserTaskSpeed(v, B, iu, p); HX(B);
    } else if (c == "ugvf") { bool iu = LL(); bool is = LL(); HX(GetUserVerticalSpeedFormat(iu, is));
    } else if (c == "ugvs") { D(GetUserVerticalSpeedStep());
    } else if (c == "ufv") { double v = DD(); bool iu = LL(); bool is = LL(); FormatUserVerticalSpeed(v, B, iu, is); HX(B);
    } else if (c == "uft") { double v = DD(); bool iu = LL(); FormatUserTemperature(v, B, iu); HX(B);
    } else if (c == "ufp") { double v = DD(); bool iu = LL(); FormatUserPressure(AtmosphericPressure::HectoPascal(v), B, iu); HX(B);
    } else if (c == "ugpf") { bool iu = LL(); HX(GetUserPressureFormat(iu));
    } else if (c == "ugps") { D(GetUserPressureStep());
    // ---- AngleFormatter, ByteSize, GlideRatio, HexColor, IGC, LocalTime ----
    } else if (c == "bd") { size_t sz = LL(); unsigned d = LL(); string s = SS(); int nul = LL(); FormatBearing(B, sz, d, nul ? nullptr : s.c_str()); HX(B);
    } else if (c == "bg") { size_t sz = LL(); Angle a = Angle::Degrees(DD()); string s = SS(); int nul = LL(); FormatBearing(B, sz, a, nul ? nullptr : s.c_str()); HX(B);
    } else if (c == "ad") { size_t sz = LL(); Angle a = Angle::Degrees(DD()); FormatAngleDelta(B, sz, a); HX(B);
    } else if (c == "vad") { size_t sz = LL(); Angle a = Angle::Degrees(DD()); FormatVerticalAngleDelta(B, sz, a); HX(B);
    } else if (c == "bs") { size_t sz = LL(); unsigned long long n = strtoull(SS().c_str(), nullptr, 10); bool simple = LL(); FormatByteSize(B, sz, n, simple); HX(B);
    } else if (c == "gr") { size_t sz = LL(); double v = DD(); FormatGlideRatio(B, sz, v); HX(B);
    } else if (c == "hc") { size_t sz = LL(); unsigned r = LL(), g = LL(), b = LL(); FormatHexColor(B, sz, RGB8Color(r, g, b)); HX(B);
    } else if (c == "ph") { string s = SS(); RGB8Color col(0, 0, 0); bool ok = ParseHexColor(s.c_str(), col); printf("%d", (int)ok); if (ok) printf(" %u %u %u", col.Red(), col.Green(), col.Blue());
    } else if (c == "igc") { unsigned y = LL(), m = LL(), d = LL(); char man = (char)LL(); string id = SS(); unsigned f = LL();
      FormatIGCFilename(B, BrokenDate(y, m, d), man, id.c_str(), f); HX(B);
    } else if (c == "igcl") { unsigned y = LL(), m = LL(), d = LL(); string man = SS(); string id = SS(); unsigned f = LL();
      FormatIGCFilenameLong(B, BrokenDate(y, m, d), man.c_str(), id.c_str(), f); HX(B);
    } else if (c == "lt") { double t = DD(); int off = LL(); FormatLocalTimeHHMM(B, TimeStamp{FloatDuration{t}}, RoughTimeDelta::FromMinutes(off)); HX(B);
    // ---- TimeFormatter ----
    } else if (c == "isod") { unsigned y = LL(), m = LL(), d = LL(); FormatISO8601(B, BrokenDate(y, m, d)); HX(B);
    } else if (c == "isodt") { BrokenDateTime t = BDT(); FormatISO8601(B, t); HX(B);
    } else if (c == "isot") { time_t t = (time_t)LL(); FormatISO8601(B, t); HX(B);
    } else if (c == "ftm") { double t = DD(); FormatTime(B, FloatDuration{t}); HX(B);
    } else if (c == "ftl") { double t = DD(); FormatTimeLong(B, FloatDuration{t}); HX(B);
    } else if (c == "fsh") { long long t = LL(); FormatSignedTimeHHMM(B, std::chrono::seconds(t)); HX(B);
    } else if (c == "ft2") { long long t = LL(); FormatTimeTwoLines(B, B2, std::chrono::seconds(t)); HX(B); printf(" "); HX(B2);
    } else if (c == "fts") { long long t = LL(); unsigned mt = LL(); string sep = SS(); FormatTimespanSmart(B, std::chrono::seconds(t), mt, sep.c_str()); HX(B);
    // ---- GeoPointFormatter / UserGeoPointFormatter ----
    } else if (c == "lon") { size_t sz = LL(); int f = LL(); Angle a = Angle::Degrees(DD()); bool ok = FormatLongitude(a, B, sz, (CoordinateFormat)f); printf("%d ", (int)ok); HX(B);
    } else if (c == "lat") { size_t sz = LL(); int f = LL(); Angle a = Angle::Degrees(DD()); bool ok = FormatLatitude(a, B, sz, (CoordinateFormat)f); printf("%d ", (int)ok); HX(B);
    } else if (c == "gp") { size_t sz = LL(); int f = LL(); char sep = (char)LL(); double lo = DD(), la = DD();
      char *r = FormatGeoPoint(GeoPoint(Angle::Degrees(lo), Angle::Degrees(la)), B, sz, (CoordinateFormat)f, sep); printf("%d ", (int)(r != nullptr)); HX(B);
    } else if (c == "ucf") { int f = LL(); SetUserCoordinateFormat((CoordinateFormat)f); printf("ok");
    } else if (c == "ulon") { size_t sz = LL(); Angle a = Angle::Degrees(DD()); bool ok = FormatLongitude(a, B, sz); printf("%d ", (int)ok); HX(B);
    } else if (c == "ulat") { size_t sz = LL(); Angle a = Angle::Degrees(DD()); bool ok = FormatLatitude(a, B, sz); printf("%d ", (int)ok); HX(B);
    } else if (c == "ugp") { size_t sz = LL(); char sep = (char)LL(); double lo = DD(), la = DD();
      char *r = FormatGeoPoint(GeoPoint(Angle::Degrees(lo), Angle::Degrees(la)), B, sz, sep); printf("%d ", (int)(r != nullptr)); HX(B);
    // ---- NMEAFormatter ----
    } else if (c == "nl") { Angle a = Angle::Degrees(DD()); FormatLatitude(B, 20, a); HX(B);
    } else if (c == "nlo") { Angle a = Angle::Degrees(DD()); FormatLongitude(B, 20, a); HX(B);
    } else if (c == "nv") { Angle a = Angle::Degrees(DD()); FormatVariation(B, 20, a); HX(B);
    } else if (c == "nt") { BrokenDateTime t = BDT(); FormatTime(B, 20, t); HX(B);
    } else if (c == "nd") { BrokenDateTime t = BDT(); FormatDate(B, 20, t); HX(B);
    } else if (c == "nmea") {
      NMEAInfo info; std::memset(&info, 0, sizeof info); info.Reset(); info.clock = TimeStamp{FloatDuration{1.25}};
      bool ta = LL(), la = LL(); double lo = DD(), lt = DD(), gs = DD(), tr = DD(), var = DD(); bool va = LL();
      info.date_time_utc = BDT();
      int fq = LL(); int su = LL(); bool sua = LL(); int ids[12]; for (int i = 0; i < 12; i++) ids[i] = LL(); bool ida = LL();
      double hd = DD(), pd = DD(), vd = DD(), ga = DD(); bool gaa = LL(); double ba = DD(); bool baa = LL(); size_t sz = LL();
      if (ta) info.time_available.Update(info.clock);
      if (la) info.location_available.Update(info.clock);
      info.location = GeoPoint(Angle::Degrees(lo), Angle::Degrees(lt));
      info.ground_speed = gs; info.track = Angle::Degrees(tr); info.variation = Angle::Degrees(var);
      if (va) info.variation_available.Update(info.clock);
      info.gps.fix_quality = (FixQuality)fq; info.gps.satellites_used = su;
      if (sua) info.gps.satellites_used_available.Update(info.clock);
      for (int i = 0; i < 12; i++) info.gps.satellite_ids[i] = ids[i];
      if (ida) info.gps.satellite_ids_available.Update(info.clock);
      info.gps.hdop = hd; info.gps.pdop = pd; info.gps.vdop = vd; info.gps_altitude = ga;
      if (gaa) info.gps_altitude_available.Update(info.clock);
      info.baro_altitude = ba;
      if (baa) info.baro_altitude_available.Update(info.clock);
      FormatGPRMC(B, sz, info); HX(B); printf(" "); clr();
      FormatGPGGA(B, sz, info); HX(B); printf(" "); clr();
      FormatGPGSA(B, sz, info); HX(B); printf(" "); clr();
      FormatPGRMZ(B, sz, info); HX(B);
    // ---- AirspaceFormatter / AirspaceUserUnitsFormatter ----
    } else if (c == "ac") { int k = LL(); HX(AirspaceFormatter::GetClass((AirspaceClass)k)); printf(" "); HX(AirspaceFormatter::GetClassShort((AirspaceClass)k));
    } else if (c == "aco") { int cl = LL(), ty = LL(); AirspaceAltitude z; z.altitude = 0; z.flight_level = 0; z.altitude_above_terrain = 0; z.reference = AltitudeReference::MSL;
      AirspaceCircle *a = mk(cl, ty, z, z);
      HX(AirspaceFormatter::GetClass(*a)); printf(" "); HX(AirspaceFormatter::GetClassShort(*a)); printf(" "); HX(AirspaceFormatter::GetType(*a)); printf(" "); HX(AirspaceFormatter::GetClassOrType(*a)); delete a;
    } else if (c == "aal") { AirspaceAltitude a = ALT(); AirspaceFormatter::FormatAltitude(B, a); HX(B);
    } else if (c == "aas") { AirspaceAltitude a = ALT(); bool iu = LL(); AirspaceFormatter::FormatAltitudeShort(B, a, iu); HX(B);
    } else { printf("?"); }
    printf("\n");
  }
}
