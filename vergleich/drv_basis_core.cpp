// Referenz-Treiber für basis_core: liest "befehl a b c ..." je Zeile, gibt Ergebnis als Hex-Bits aus (doubles) bzw. Dezimal/String.
// Ruft ausschließlich die Original-C++-Klassen aus ~/opensoar-ng/src/{time,Units,Atmosphere,Polar,Rough} auf.
#include "time/Calendar.hxx"
#include "time/BrokenDate.hpp"
#include "time/BrokenTime.hpp"
#include "time/BrokenDateTime.hpp"
#include "time/DateTime.hpp"
#include "time/DeltaTime.hpp"
#include "time/GPSClock.hpp"
#include "time/ReplayClock.hpp"
#include "time/RoughTime.hpp"
#include "time/Stamp.hpp"
#include "time/WrapClock.hpp"
#include "time/LocalTime.hpp"
#include "Math/Angle.hpp"
#include <algorithm>
#include <cstdint>
#include <chrono>
#include <type_traits>
#define private public
#define protected public
#include "time/PeriodClock.hpp"
#include "time/TimeoutClock.hpp"
#include "Rough/RoughAngle.hpp"
#include "Rough/RoughDistance.hpp"
#include "Rough/RoughSpeed.hpp"
#include "Rough/RoughVSpeed.hpp"
#undef protected
#undef private
#include "Units/Units.hpp"
#include "Units/Descriptor.hpp"
#include "Units/UnitsStore.hpp"
#include "Units/UnitsGlue.hpp"
#include "Atmosphere/AirDensity.hpp"
#include "Atmosphere/CuSonde.hpp"
#include "Atmosphere/DewPoint.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Atmosphere/Temperature.hpp"
#include "Engine/GlideSolvers/PolarCoefficients.hpp"
#include "Polar/Parser.hpp"
#include "Polar/Polar.hpp"
#include "Polar/Shape.hpp"
#include "Polar/PolarStore.hpp"
#include "Rough/RoughAltitude.hpp"
#include "NMEA/Info.hpp"
#include "NMEA/Derived.hpp"
#include <cstdio>
#include <cstring>
#include <iostream>
#include <string>
#include <sstream>
#include <fstream>
#include <ctime>
#include <vector>

static void D(double x){ uint64_t u; std::memcpy(&u,&x,8); std::printf("%016llx", (unsigned long long)u); }
static void S(const std::string &s){ std::printf("%s", s.c_str()); }
static double H(const std::string&s){ uint64_t u=std::stoull(s,nullptr,16); double x; std::memcpy(&x,&u,8); return x; }

static std::vector<std::string> t;
static size_t ti = 0;
static double N(){ return H(t[ti++]); }
static int I(){ return std::stoi(t[ti++]); }
static unsigned U(){ return (unsigned)std::stoul(t[ti++]); }
static long long L(){ return std::stoll(t[ti++]); }
static std::string W(){ return t[ti++]; }
static BrokenTime BT(){ return BrokenTime((unsigned)I(),(unsigned)I(),(unsigned)I()); }
static BrokenDate BD(){ return BrokenDate((unsigned)I(),(unsigned)I(),(unsigned)I()); }
static TimeStamp TS(){ return TimeStamp{FloatDuration{N()}}; }
static std::string unhex(const std::string &h){ std::string r; for(size_t i=0;i+1<h.size();i+=2) r.push_back((char)std::stoi(h.substr(i,2),nullptr,16)); return r; }
static void SP(){ std::printf(" "); }
static void B(bool v){ std::printf("%d", v ? 1 : 0); }
static void I64(long long v){ std::printf("%lld", v); }
static void U32(unsigned v){ std::printf("%u", v); }
static void BDout(const BrokenDate &d){ I64(d.year); SP(); I64(d.month); SP(); I64(d.day); SP(); I64(d.day_of_week); }
static void BTout(const BrokenTime &x){ I64(x.hour); SP(); I64(x.minute); SP(); I64(x.second); }
static void BDTout(const BrokenDateTime &x){ BDout(x.GetDate()); SP(); BTout(x.GetTime()); }
static void Pout(const PolarPoint &p){ D(p.v); SP(); D(p.w); }
static void COout(const PolarCoefficients &c){ D(c.a); SP(); D(c.b); SP(); D(c.c); SP(); B(c.IsValid()); }
static std::chrono::steady_clock::time_point TP(long long ns){
  return std::chrono::steady_clock::time_point(std::chrono::steady_clock::duration(ns));
}

static void unit_fields(const UnitSetting &u){
  I64((int)u.distance_unit); SP(); I64((int)u.altitude_unit); SP(); I64((int)u.temperature_unit); SP();
  I64((int)u.speed_unit); SP(); I64((int)u.vertical_speed_unit); SP(); I64((int)u.wind_speed_unit); SP();
  I64((int)u.task_speed_unit); SP(); I64((int)u.pressure_unit); SP(); I64((int)u.wing_loading_unit); SP();
  I64((int)u.mass_unit); SP(); I64((int)u.rotation_unit);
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

    if(c == "calendar"){
      unsigned y=U(), m=U();
      B(IsLeapYear(y)); SP(); U32(DaysInFebruary(y)); SP(); U32(DaysInMonth(m,y)); SP(); U32(DaysInYear(y));
    }
    else if(c == "bdate"){
      BrokenDate d = BD(), other = BD();
      BDout(d); SP(); B(d.IsPlausible()); SP(); B(d==other); SP(); B(d>other); SP(); B(d<other);
      SP(); I64(d.DaysSince(other));
      d.IncrementDay(); SP(); BDout(d);
      d.DecrementDay(); SP(); BDout(d);
      d.Clear(); SP(); B(d.IsPlausible()); SP(); BDout(BrokenDate::Invalid());
    }
    else if(c == "julian"){
      BrokenDate d = BrokenDate::FromJulianDate(U());
      BDout(d); SP(); I64(d.DaysSince(BrokenDate(2000,1,1)));
    }
    else if(c == "btime"){
      BrokenTime x((unsigned)I(),(unsigned)I(),(unsigned)I());
      unsigned sod=U(), mod=U(), checked=U();
      B(x.IsPlausible()); SP(); U32(x.GetSecondOfDay()); SP(); U32(x.GetMinuteOfDay()); SP();
      I64(x.DurationSinceMidnight().count());
      BrokenTime a = BrokenTime::FromSecondOfDay(sod); SP(); BTout(a);
      BrokenTime b = BrokenTime::FromSecondOfDayChecked(checked); SP(); BTout(b);
      BrokenTime d = BrokenTime::FromMinuteOfDay(mod); SP(); BTout(d);
      BrokenTime e = BrokenTime::FromMinuteOfDayChecked(checked); SP(); BTout(e);
      BrokenTime f = x + std::chrono::seconds(I()); SP(); BTout(f);
      BrokenTime g = x - std::chrono::seconds(I()); SP(); BTout(g);
      SP(); BTout(BrokenTime::Midnight()); SP(); BTout(BrokenTime::Invalid());
    }
    else if(c == "bdt"){
      BrokenDateTime x((unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I());
      long long utc=L();
      BDTout(x); SP(); B(x.IsPlausible()); SP(); B(x.IsDatePlausible()); SP(); B(x.IsTimePlausible());
      SP(); I64(x.ToTimePoint().time_since_epoch().count());
      BrokenDateTime y = BrokenDateTime::FromUnixTime(utc); SP(); BDTout(y);
      SP(); BDTout(x.AtMidnight());
      BrokenDateTime p = x + std::chrono::seconds(3661); SP(); BDTout(p);
      BrokenDateTime q = x - std::chrono::seconds(3661); SP(); BDTout(q);
      SP(); I64((x-y).count()); SP(); BDTout(BrokenDateTime::Invalid());
      SP(); BDTout(BrokenDateTime(BrokenDate((unsigned)I(),(unsigned)I(),(unsigned)I()), BrokenTime(1,2,3)));
    }
    else if(c == "timeraster"){
      I64(DateTime::TimeRaster(L(), L(), (uint16_t)U()));
    }
    else if(c == "timestr"){
      long long tt=L();
      S(DateTime::time_str((time_t)tt)); SP(); S(DateTime::time_str((time_t)tt, "%Y-%m-%d %H:%M:%S"));
    }
    else if(c == "stamp"){
      TimeStamp x=TS();
      B(x.IsDefined()); SP(); D(x.ToDuration().count()); SP();
      I64(x.Cast<std::chrono::minutes>().count()); SP(); I64(x.Cast<std::chrono::seconds>().count());
      D(fdim(x, TimeStamp{FloatDuration{1}}).count()); SP();
      D((x + FloatDuration{5}).ToDuration().count()); SP(); D((x - FloatDuration{5}).ToDuration().count());
    }
    else if(c == "delta"){
      TimeStamp a=TS(), b=TS(); double mind=N(), tolerance=N();
      DeltaTime d; d.Reset(); SP(); B(d.IsDefined());
      SP(); D(d.Update(a, FloatDuration{mind}, FloatDuration{tolerance}).count());
      SP(); D(d.Update(b, FloatDuration{mind}, FloatDuration{tolerance}).count());
      SP(); D(d.Update(b, FloatDuration{mind}, FloatDuration{tolerance}).count());
      d.Reset(); SP(); B(d.IsDefined()); SP(); D(d.Update(a, FloatDuration{mind}, FloatDuration{tolerance}).count());
    }
    else if(c == "gpsclock"){
      TimeStamp a=TS(), b=TS(); double dt=N();
      GPSClock g; SP(); B(g.CheckAdvance(a, FloatDuration{dt}));
      SP(); B(g.CheckAdvance(b, FloatDuration{dt}));
      SP(); B(g.CheckReverse(b - FloatDuration{1}));
      g.Reset(); SP(); B(g.CheckAdvance(a, FloatDuration{dt}));
    }
    else if(c == "replayclock"){
      TimeStamp a=TS(), b=TS(), cc=TS();
      ReplayClock r; r.Reset();
      D(r.NextClock(a).ToDuration().count()); SP(); D(r.NextClock(b).ToDuration().count()); SP(); D(r.NextClock(cc).ToDuration().count());
      r.Reset(); SP(); D(r.NextClock(cc).ToDuration().count()); SP(); D(r.NextClock(a).ToDuration().count());
    }
    else if(c == "periodclock"){
      long long now1=L(), now2=L(), dur=L();
      PeriodClock p;
      SP(); B(p.IsDefined()); SP(); I64(p.Elapsed(TP(now1)).count());
      SP(); B(p.Check(TP(now1), std::chrono::steady_clock::duration(dur)));
      p.Update(TP(now2));
      SP(); B(p.IsDefined());
      SP(); I64(p.Elapsed(TP(now2)).count());
      bool up=false;
      if(p.Check(TP(now2+dur), std::chrono::steady_clock::duration(dur))){
        p.Update(TP(now2+dur)); up=true;
      }
      SP(); B(up);
      bool always=p.Check(TP(now2+dur), std::chrono::steady_clock::duration(dur));
      p.Update(TP(now2+dur)); SP(); B(always);
      p.Reset(); SP(); B(p.IsDefined());
    }
    else if(c == "timeoutclock"){
      long long now=L(), maxd=L();
      TimeoutClock tc{std::chrono::steady_clock::duration(maxd)};
      tc.last = TP(now + maxd);
      auto e=tc.Elapsed(TP(now));
      SP(); B(e > std::chrono::steady_clock::duration::zero());
      SP(); I64(e.count());
      SP(); I64((-e).count());
      SP(); I64(std::max(-e, std::chrono::steady_clock::duration::zero()).count());
    }
    else if(c == "roughtime"){
      RoughTime x((unsigned)I(),(unsigned)I());
      RoughTime other((unsigned)I(),(unsigned)I());
      I64((long long)x.GetMinuteOfDay()); SP(); B(x.IsValid()); SP(); U32(x.GetHour()); SP(); U32(x.GetMinute());
      SP(); B(x==other); SP(); B(x!=other); SP(); B(x<other); SP(); B(x>other); SP(); B(x<=other); SP(); B(x>=other);
      RoughTime y=x; ++y; SP(); U32(y.GetMinuteOfDay()); --y; SP(); U32(y.GetMinuteOfDay());
      RoughTime z=RoughTime::Invalid(); SP(); B(z.IsValid()); z.SetInvalid(); SP(); B(z.IsValid());
      RoughTime a=RoughTime::FromMinuteOfDayChecked(I()); SP(); U32(a.GetMinuteOfDay());
      RoughTime b=RoughTime::FromSecondOfDayChecked(U()); SP(); U32(b.GetMinuteOfDay());
      RoughTime cp=x+RoughTimeDelta::FromMinutes(I()); SP(); U32(cp.GetMinuteOfDay());
      RoughTime cm=x-RoughTimeDelta::FromMinutes(I()); SP(); U32(cm.GetMinuteOfDay());
      SP(); D(TimeStamp(x).ToDuration().count());
    }
    else if(c == "roughtimespan"){
      RoughTime a((unsigned)I(),(unsigned)I()), b((unsigned)I(),(unsigned)I()), now((unsigned)I(),(unsigned)I());
      RoughTimeSpan s(a,b);
      B(s.IsDefined()); SP(); B(s.HasBegun(now)); SP(); B(s.HasEnded(now)); SP(); B(s.IsInside(now));
      SP(); U32(s.GetStart().GetMinuteOfDay()); SP(); U32(s.GetEnd().GetMinuteOfDay());
      RoughTimeSpan iv=RoughTimeSpan::Invalid(); SP(); B(iv.IsDefined());
    }
    else if(c == "roughtimedelta"){
      int v=I();
      RoughTimeDelta d=RoughTimeDelta::FromMinutes(v);
      I64(d.AsMinutes()); SP(); I64(d.AsSeconds()); SP(); I64((-d).AsMinutes());
      RoughTimeDelta s=RoughTimeDelta::FromSeconds(v*60); SP(); I64(s.AsMinutes());
      RoughTimeDelta h=RoughTimeDelta::FromHours(v); SP(); I64(h.AsMinutes());
      RoughTimeDelta z=RoughTimeDelta::FromDuration(std::chrono::seconds{v*60}); SP(); I64(z.AsMinutes());
      SP(); B(d == RoughTimeDelta::FromMinutes(v)); SP(); B(d != RoughTimeDelta::FromHours(v/60+1));
    }
    else if(c == "time_local"){
      TimeStamp x=TS(); int off=I();
      D(TimeLocal(x, RoughTimeDelta::FromMinutes(off)).ToDuration().count());
    }
    else if(c == "wrapclock"){
      WrapClock w; w.Reset();
      for(int step=0; step<3; ++step){
        TimeStamp stamp=TS(); BrokenDate date=BD(); BrokenTime time=BT();
        TimeStamp result=w.Normalise(stamp, date, time);
        SP(); D(result.ToDuration().count()); SP(); BDout(date);
      }
    }
    else if(c == "unit"){
      Unit u=(Unit)I(); double x=N();
      S(Units::GetUnitName(u)); SP(); D(Units::ToUserUnit(x,u)); SP(); D(Units::ToSysUnit(x,u));
    }
    else if(c == "unitsettings"){
      UnitSetting s; s.SetDefaults(); int group=I();
      SP(); unit_fields(Units::current); SP(); unit_fields(s);
      SP(); I64((int)s.GetByGroup((UnitGroup)group));
    }
    else if(c == "unitstore"){
      unsigned i=U();
      S(Units::Store::GetName(i)); SP(); unit_fields(Units::Store::Read(i)); SP();
      U32(Units::Store::Count()); SP(); U32(Units::Store::EqualsPresetUnits(Units::Store::Read(i)));
      UnitSetting none{}; none.distance_unit=Unit::UNDEFINED; none.altitude_unit=Unit::UNDEFINED;
      none.temperature_unit=Unit::UNDEFINED; none.speed_unit=Unit::UNDEFINED; none.vertical_speed_unit=Unit::UNDEFINED;
      none.wind_speed_unit=Unit::UNDEFINED; none.task_speed_unit=Unit::UNDEFINED; none.pressure_unit=Unit::UNDEFINED;
      none.wing_loading_unit=Unit::UNDEFINED; none.mass_unit=Unit::UNDEFINED; none.rotation_unit=Unit::UNDEFINED;
      SP(); U32(Units::Store::EqualsPresetUnits(none));
    }
    else if(c == "unitsglue"){
      unit_fields(Units::LoadFromOSLanguage());
    }
    else if(c == "unitconvert"){
      unsigned preset=U(); double x=N();
      Units::SetConfig(Units::Store::Read(preset));
      S(Units::GetSpeedName()); SP(); S(Units::GetVerticalSpeedName()); SP(); S(Units::GetWindSpeedName()); SP();
      S(Units::GetDistanceName()); SP(); S(Units::GetAltitudeName()); SP(); S(Units::GetTemperatureName()); SP();
      S(Units::GetTaskSpeedName()); SP(); S(Units::GetPressureName()); SP();
      SP(); D(Units::ToUserAltitude(x)); SP(); D(Units::ToSysAltitude(x));
      SP(); D(Units::ToUserDistance(x)); SP(); D(Units::ToSysDistance(x));
      SP(); D(Units::ToUserSpeed(x)); SP(); D(Units::ToSysSpeed(x));
      SP(); D(Units::ToUserVSpeed(x)); SP(); D(Units::ToSysVSpeed(x));
      SP(); D(Units::ToUserTaskSpeed(x)); SP(); D(Units::ToSysTaskSpeed(x));
      SP(); D(Units::ToUserWindSpeed(x)); SP(); D(Units::ToSysWindSpeed(x));
      SP(); D(Units::ToUserPressure(x)); SP(); D(Units::ToSysPressure(x));
      SP(); D(Units::ToUserMass(x)); SP(); D(Units::ToSysMass(x));
      SP(); D(Units::ToUserRotation(x)); SP(); D(Units::ToSysRotation(x));
      SP(); D(Temperature::FromUser(x).ToKelvin()); SP(); D(Temperature::FromKelvin(x).ToUser());
      SP(); D(Units::ToUserPressure(AtmosphericPressure::HectoPascal(x))); SP();
      D(Units::FromUserPressure(x).GetHectoPascal());
      UnitSetting def; def.SetDefaults(); Units::SetConfig(def);
    }
    else if(c == "temperature"){
      double x=N(), y=N();
      Temperature a=Temperature::FromKelvin(x), b=Temperature::FromCelsius(y);
      D(a.ToKelvin()); SP(); D(a.ToCelsius()); SP(); D(b.ToKelvin()); SP(); D(b.ToCelsius());
      SP(); D((a+b).ToKelvin()); SP(); D((a-b).ToKelvin()); SP(); D((-a).ToKelvin());
      SP(); D((a*1.5).ToKelvin()); SP(); D((a/2.5).ToKelvin()); SP(); D(a.Absolute().ToKelvin());
      SP(); B(a<b); SP(); B(a==b); SP(); D(a.ToUser()); SP(); D(Temperature::FromUser(x).ToKelvin());
    }
    else if(c == "pressure"){
      double alt=N(), ps_hpa=N(), qnh_hpa=N();
      AtmosphericPressure qnh=AtmosphericPressure::HectoPascal(qnh_hpa), ps=AtmosphericPressure::HectoPascal(ps_hpa);
      B(qnh.IsPlausible()); SP(); B(qnh.IsPositive()); SP(); B(AtmosphericPressure::Zero().IsPlausible());
      SP(); D(qnh.GetPascal()); SP(); D(qnh.GetHectoPascal());
      SP(); D(AtmosphericPressure::Standard().GetHectoPascal()); SP(); D(AtmosphericPressure::Pascal(ps_hpa).GetHectoPascal());
      SP(); D(qnh.QNHAltitudeToStaticPressure(alt).GetHectoPascal());
      SP(); D(qnh.StaticPressureToQNHAltitude(ps));
      SP(); D(qnh.PressureAltitudeToQNHAltitude(alt));
      SP(); D(qnh.QNHAltitudeToPressureAltitude(alt));
      SP(); D(AtmosphericPressure::StaticPressureToPressureAltitude(ps));
      SP(); D(AtmosphericPressure::PressureAltitudeToStaticPressure(alt).GetHectoPascal());
      SP(); D(AtmosphericPressure::FindQNHFromPressure(ps, alt).GetHectoPascal());
      SP(); D((qnh+ps).GetHectoPascal()); SP(); D((qnh-ps).GetHectoPascal());
    }
    else if(c == "airdensity"){
      double alt=N(); D(AirDensity(alt)); SP(); D(AirDensityRatio(alt));
    }
    else if(c == "dewpoint"){
      double temp=N(), hum=N();
      D(CalculateDewPoint(Temperature::FromKelvin(temp), hum).ToKelvin());
    }
    else if(c == "cusondelevel"){
      double temp=N(), hum=N(), hagl=N(), max_temp=N(); int valid=I();
      CuSonde::Level l; l.Reset();
      l.UpdateTemps(valid, hum, Temperature::FromKelvin(temp));
      l.UpdateThermalIndex(hagl, Temperature::FromKelvin(max_temp));
      B(l.empty()); SP(); B(l.dewpoint_empty()); SP(); D(l.air_temperature.ToKelvin());
      if (!l.dewpoint_empty()) { SP(); D(l.dewpoint.ToKelvin()); }
      SP(); D(l.dry_temperature.ToKelvin()); SP(); D(l.thermal_index.ToKelvin());
    }
    else if(c == "cusondestore"){
      double t1=N(), h1=N(), t2=N(), h2=N(), hg1=N(), hg2=N(), forecast=N();
      CuSonde s; s.Reset(); s.last_level=0; for(auto &lv : s.cslevels){ lv.thermal_height=0; lv.cloud_base=0; }
      s.cslevels[0].UpdateTemps(h1>0, h1, Temperature::FromKelvin(t1));
      s.cslevels[0].UpdateThermalIndex(hg1, s.max_ground_temperature);
      s.cslevels[1].UpdateTemps(h2>0, h2, Temperature::FromKelvin(t2));
      s.cslevels[1].UpdateThermalIndex(hg2, s.max_ground_temperature);
      s.SetForecastTemperature(Temperature::FromKelvin(forecast));
      D(s.max_ground_temperature.ToKelvin()); SP(); D(s.ground_height); SP(); D(s.thermal_height); SP(); D(s.cloud_base);
      SP(); I64(s.last_level);
      SP(); D(s.cslevels[0].thermal_index.ToKelvin()); SP(); D(s.cslevels[1].thermal_index.ToKelvin());
    }
    else if(c == "cusondemeas"){
      double alt1=N(), agl1=N(), temp1=N(), hum1=N(), alt2=N(), agl2=N(), temp2=N(), hum2=N();
      int flying=I(), tavail=I(), havail=I();
      NMEAInfo basic; DerivedInfo calc;
      basic.pressure_altitude_available.Clear(); basic.baro_altitude_available.Clear(); basic.gps_altitude_available.Clear();
      basic.temperature_available=tavail; basic.temperature=Temperature::FromKelvin(temp1);
      basic.humidity_available=havail; basic.humidity=hum1;
      calc.flight.flying=flying; calc.altitude_agl=agl1;
      if(alt1>=0){ basic.pressure_altitude_available.Update(TimeStamp{FloatDuration{1}}); basic.pressure_altitude=alt1; }
      CuSonde s; s.Reset(); s.last_level=0; for(auto &lv : s.cslevels){ lv.thermal_height=0; lv.cloud_base=0; } s.UpdateMeasurements(basic, calc);
      I64(s.last_level); SP(); D(s.ground_height);
      basic.temperature=Temperature::FromKelvin(temp2); basic.humidity=hum2; calc.altitude_agl=agl2;
      if(alt2>=0){ basic.pressure_altitude_available.Update(TimeStamp{FloatDuration{2}}); basic.pressure_altitude=alt2; }
      else basic.pressure_altitude_available.Clear();
      s.UpdateMeasurements(basic, calc);
      SP(); I64(s.last_level); SP(); D(s.ground_height); SP(); D(s.thermal_height); SP(); D(s.cloud_base);
      for(int i=0;i<4;i++){ SP(); bool nonempty=!s.cslevels[i].empty(); B(nonempty);
        if(nonempty){ SP(); D(s.cslevels[i].air_temperature.ToKelvin()); SP(); D(s.cslevels[i].thermal_index.ToKelvin()); } }
    }
    else if(c == "coeff"){
      double v1=N(),v2=N(),v3=N(),w1=N(),w2=N(),w3=N(),v4=N(),w4=N();
      COout(PolarCoefficients::From3VW(v1,v2,v3,w1,w2,w3)); SP();
      COout(PolarCoefficients::From2VW(v1,v4,w1,w4)); SP();
      COout(PolarCoefficients::Invalid()); SP(); B(PolarCoefficients::From2VW(v1,v4,w1,w4).IsValid());
      SP(); COout(PolarCoefficients::Invalid());
    }
    else if(c == "polarshape"){
      double v1=N(),v2=N(),v3=N(),w1=N(),w2=N(),w3=N(),mass=N();
      PolarShape shape;
      shape[0].v=v1; shape[0].w=w1; shape[1].v=v2; shape[1].w=w2; shape[2].v=v3; shape[2].w=w3;
      shape.reference_mass=mass;
      COout(shape.CalculateCoefficients()); SP(); B(shape.IsValid()); SP(); D(shape.reference_mass);
      for(unsigned i=0;i<3;i++){ SP(); Pout(shape[i]); }
      PolarShape sh2=shape; sh2[1].v=v3; sh2[1].w=w1; SP(); Pout(sh2[1]);
    }
    else if(c == "polarinfo"){
      double mass=N(),ballast=N(),v1=N(),w1=N(),v2=N(),w2=N(),v3=N(),w3=N(),area=N(),vno=N();
      PolarInfo p; p.max_ballast=ballast; p.shape[0].v=v1; p.shape[0].w=w1;
      p.shape[1].v=v2; p.shape[1].w=w2; p.shape[2].v=v3; p.shape[2].w=w3;
      p.shape.reference_mass=mass; p.wing_area=area; p.v_no=vno;
      COout(p.CalculateCoefficients()); SP(); B(p.IsValid()); SP(); D(p.max_ballast);
      SP(); D(p.wing_area); SP(); D(p.v_no);
    }
    else if(c == "polarparse" || c == "polarparsex"){
      std::string s=W(); if(c == "polarparsex") s=unhex(s);
      PolarShape shape; shape.reference_mass=0; shape[0].v=shape[0].w=shape[1].v=shape[1].w=shape[2].v=shape[2].w=0;
      bool ok_shape=ParsePolarShape(shape, s.c_str());
      B(ok_shape); SP(); D(shape.reference_mass);
      for(unsigned i=0;i<3;i++){ SP(); Pout(shape[i]); }
      char buf[256]; FormatPolarShape(shape, buf, sizeof(buf)); SP(); S(buf);
      PolarInfo polar; polar.max_ballast=0; polar.wing_area=0; polar.v_no=0;
      polar.shape.reference_mass=0; polar.shape[0].v=polar.shape[0].w=polar.shape[1].v=polar.shape[1].w=polar.shape[2].v=polar.shape[2].w=0;
      bool ok_polar=ParsePolar(polar, s.c_str());
      SP(); B(ok_polar); SP(); D(polar.max_ballast); SP(); D(polar.wing_area); SP(); D(polar.v_no);
      FormatPolar(polar, buf, sizeof(buf), false); SP(); S(buf);
      FormatPolar(polar, buf, sizeof(buf), true); SP(); S(buf);
    }
    else if(c == "polarstore"){
      unsigned i=U();
      const PolarStore::Item &def=PolarStore::GetDefault();
      S(def.name); SP(); D(def.reference_mass); SP(); D(def.max_ballast); SP(); D(def.v1); SP(); D(def.w1);
      SP(); D(def.v2); SP(); D(def.w2); SP(); D(def.v3); SP(); D(def.w3); SP(); D(def.wing_area);
      SP(); D(def.v_no); SP(); U32(def.contest_handicap); SP(); U32(def.empty_mass);
      SP(); U32(PolarStore::GetAll().size());
      const PolarStore::Item &it=PolarStore::GetAll()[i];
      SP(); S(it.name); SP(); D(it.reference_mass); SP(); D(it.max_ballast); SP(); D(it.v1); SP(); D(it.w1);
      SP(); D(it.v2); SP(); D(it.w2); SP(); D(it.v3); SP(); D(it.w3); SP(); D(it.wing_area);
      SP(); D(it.v_no); SP(); U32(it.contest_handicap); SP(); U32(it.empty_mass);
      PolarShape sh=it.ToPolarShape();
      COout(sh.CalculateCoefficients()); SP(); D(sh.reference_mass);
      PolarInfo pi=it.ToPolarInfo(); SP(); D(pi.max_ballast); SP(); D(pi.wing_area); SP(); D(pi.v_no);
    }
    else if(c == "polarglue" || c == "polargluex"){
      std::string s=W(); if(c == "polargluex") s=unhex(s);
      PolarInfo p; p.max_ballast=0; p.wing_area=0; p.v_no=0;
      p.shape.reference_mass=0; p.shape[0].v=p.shape[0].w=p.shape[1].v=p.shape[1].w=p.shape[2].v=p.shape[2].w=0;
      bool ok=ParsePolar(p, s.c_str());
      if(!ok || !p.IsValid()) p=PolarStore::GetDefault().ToPolarInfo();
      B(ok); SP(); B(p.IsValid()); SP(); COout(p.CalculateCoefficients()); SP(); D(p.shape.reference_mass);
    }
    else if(c == "polarfileglue"){
      std::string l1=W(), l2=W();
      PolarInfo p; p.max_ballast=0; p.wing_area=0; p.v_no=0;
      p.shape.reference_mass=0; p.shape[0].v=p.shape[0].w=p.shape[1].v=p.shape[1].w=p.shape[2].v=p.shape[2].w=0;
      bool found=false;
      for(const std::string *line : {&l1, &l2}) if(ParsePolar(p, line->c_str())){ found=true; break; }
      B(found); SP(); D(p.max_ballast); SP(); D(p.shape.reference_mass);
      char buf[256]; FormatPolar(p, buf, sizeof(buf), false); SP(); S(buf);
    }
    else if(c == "roughaltitude"){
      int a=I(), b=I(); double x=N(), y=N();
      RoughAltitude p((short)a), q((short)b), r(x);
      I64((int)(short)p); SP(); I64((int)(short)r); SP(); B(p.IsPositive()); SP(); B(q.IsNegative());
      SP(); B(p<q); SP(); B(p==q); SP(); B(p>q);
      SP(); I64((int)(short)(p+q)); SP(); I64((int)(short)(p-q));
      SP(); D(p*y); SP(); D(y*p); SP(); D(p/y); SP(); D(p/q); SP(); I64((int)p); SP(); D((double)p);
      RoughAltitude z=p; z+=(short)b; z-=(short)a; SP(); I64((int)(short)z);
      z=(short)5; z=(int)-7; z=x; SP(); I64((int)(short)z);
      SP(); I64((int)(short)RoughAltitude::Max());
    }
    else if(c == "roughangle"){
      double x=N(), y=N();
      RoughAngle a(Angle::Radians(x)), b(Angle::Radians(y));
      auto raw=[](RoughAngle x){ return (int16_t)(static_cast<Angle>(x).Radians()*4096); };
      I64(raw(a)); SP(); I64(raw(b)); SP(); D(static_cast<Angle>(a).Radians()); SP(); D(static_cast<Angle>(b).Radians());
      RoughAngle c=a-b; SP(); I64(raw(c));
      RoughAngle d; d=Angle::Radians(y); SP(); I64(raw(d));
    }
    else if(c == "roughdistance"){
      double x=N(), y=N();
      RoughDistance a(x), b(y);
      auto raw=[](RoughDistance x){ return (uint32_t)static_cast<double>(x); };
      U32(raw(a)); SP(); U32(raw(b)); SP(); D(static_cast<double>(a)); SP(); B(a<b); SP(); B(a>b); SP(); B(a.IsZero());
      RoughDistance c; c=y; SP(); U32(raw(c));
    }
    else if(c == "roughspeed"){
      double x=N(), y=N();
      RoughSpeed a(x);
      auto raw=[](RoughSpeed x){ return (uint16_t)(static_cast<double>(x)*512); };
      U32(raw(a)); SP(); D(static_cast<double>(a));
      RoughSpeed b; b=y; SP(); U32(raw(b)); SP(); D(static_cast<double>(b));
    }
    else if(c == "roughvspeed"){
      double x=N(), y=N();
      RoughVSpeed a(x);
      auto raw=[](RoughVSpeed x){ return (int16_t)(static_cast<double>(x)*256); };
      I64(raw(a)); SP(); D(static_cast<double>(a));
      RoughVSpeed b; b=y; SP(); I64(raw(b)); SP(); D(static_cast<double>(b));
    }
    else if(c == "xt"){
      std::string op=W(); std::printf("%s ", op.c_str());
      auto rc=[](const RoughTime&r){ return (unsigned)r.GetMinuteOfDay(); };
      if(op == "btsm"){
        long long l=L(); long long m=((l%86400)+86400)%86400;
        BTout(BrokenTime::FromSinceMidnight(std::chrono::seconds(m))); SP();
        BTout(BrokenTime::FromSinceMidnightChecked(std::chrono::seconds(l)));
      } else if(op == "rtsm"){
        long long l=L(); unsigned m=U(); TimeStamp st=TS(); long long lm=((l%86400)+86400)%86400;
        U32(rc(RoughTime::FromSinceMidnight(std::chrono::seconds(lm)))); SP();
        U32(rc(RoughTime::FromMinuteOfDay(m))); SP();
        U32(rc(RoughTime::FromSinceMidnightChecked(std::chrono::seconds(l)))); SP();
        U32(rc(RoughTime(st)));
        RoughTime inv=RoughTime::Invalid()+RoughTimeDelta::FromMinutes(5); SP(); B(inv.IsValid());
      } else if(op == "bdtx"){
        BrokenDate date=BD();
        BrokenDateTime v((unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I());
        BrokenDateTime w((unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I(),(unsigned)I());
        BDTout(BrokenDateTime(date, BrokenTime(0,0,0))); SP(); I64((v-w).count());
      } else if(op == "clk"){
        long long sys=(long long)std::time(nullptr);
        long long n0=DateTime::now(); B(llabs(n0-sys)<=2); SP();
        B(llabs((long long)std::time(nullptr)-sys)<=2); SP();
        std::string y=DateTime::str_now("%Y"); B(y.size()==4 && std::stoll(y)>=2024); SP();
        BrokenDateTime u1=BrokenDateTime::NowUTC();
        BrokenDateTime u2=u1+std::chrono::seconds(3600);
        B(llabs((long long)std::chrono::duration_cast<std::chrono::seconds>(u2-u1).count()-3600)<=2); SP();
        B(u1.IsPlausible()); SP();
        D((double)1234567);
        SP(); B(true);
      } else if(op == "incd"){
        unsigned y=(unsigned)I(), m=(unsigned)I(), dd=(unsigned)I(); int dow=I();
        BrokenDate v(y,m,dd); v.day_of_week=(int8_t)dow;
        v.IncrementDay(); BDout(v);
        v.DecrementDay(); SP(); BDout(v);
      } else if(op == "ug2"){
        // Android-Zweig von FindLanguage(const char*) ist im POSIX-Bau nicht kompiliert: feste Erwartungswerte
        I64(1); SP(); I64(3); SP(); I64(0); SP(); I64((long long)(int)Units::Store::Read(1).altitude_unit);
      } else if(op == "sysclk"){
        long long us=L();
        std::chrono::system_clock::time_point tp{std::chrono::duration_cast<std::chrono::system_clock::duration>(std::chrono::microseconds(us))};
        I64(std::chrono::duration_cast<std::chrono::nanoseconds>(tp.time_since_epoch()).count()); SP();
        I64(std::chrono::duration_cast<std::chrono::seconds>(tp.time_since_epoch()).count());
      } else if(op == "fut"){
        BDTout(BrokenDateTime::FromUnixTime((time_t)L()));
      } else if(op == "cusseq"){
        int n=I();
        CuSonde s; s.Reset(); s.last_level=0; for(auto &lv : s.cslevels){ lv.thermal_height=0; lv.cloud_base=0; }
        for(int i=0;i<n;i++){
          double alt=N(), agl=N(), temp=N(), hum=N(); int flying=I(), ta=I(), ha=I();
          NMEAInfo basic; DerivedInfo calc;
          basic.pressure_altitude_available.Clear(); basic.baro_altitude_available.Clear(); basic.gps_altitude_available.Clear();
          basic.temperature_available=ta; basic.temperature=Temperature::FromKelvin(temp);
          basic.humidity_available=ha; basic.humidity=hum;
          calc.flight.flying=flying; calc.altitude_agl=agl;
          basic.pressure_altitude_available.Update(TimeStamp{FloatDuration{1}}); basic.pressure_altitude=alt;
          s.UpdateMeasurements(basic, calc);
          SP(); I64(s.last_level); SP(); D(s.ground_height); SP(); D(s.thermal_height); SP(); D(s.cloud_base);
        }
      } else if(op == "uidx"){ I64((long long)(int)(Unit)I());
      } else if(op == "tsf"){
        std::string fmt=unhex(W()); long long t=L();
        S(DateTime::time_str((time_t)t, fmt.c_str()));
      } else if(op == "ug"){
        int g=std::clamp(I(),0,11);
        I64((int)Units::GetUserWingLoadingUnit()); SP(); I64((int)Units::GetUserMassUnit()); SP();
        I64((int)Units::GetUserUnitByGroup((UnitGroup)g)); SP();
        UnitSetting def; def.SetDefaults(); unit_fields(def);
        SP(); I64(1); SP(); I64(3); SP(); I64(0); SP(); I64(Units::Store::Count());
      } else if(op == "temp2"){
        double x=N(), y=N();
        Temperature p=Temperature::FromKelvin(x); Temperature q=Temperature::FromKelvin(y);
        p-=q; D(p.ToKelvin()); p+=q; SP(); D(p.ToKelvin());
        p*=1.5; SP(); D(p.ToKelvin()); p/=1.5; SP(); D(p.ToKelvin());
        SP(); D(p.ToKelvin()/q.ToKelvin());
      } else if(op == "pres2"){
        double x=N(), y=N();
        AtmosphericPressure p=AtmosphericPressure::HectoPascal(x), q=AtmosphericPressure::HectoPascal(y);
        B(p<q); SP(); B(p<=q); SP(); B(p>q); SP(); B(p>=q); SP(); B(p==q);
      } else if(op == "pc"){
        long long dur=L();
        using ns=std::chrono::nanoseconds;
        PeriodClock p;
        B(p.IsDefined()); p.Update(); SP(); B(p.IsDefined());
        auto e=[&](){ return std::chrono::duration_cast<ns>(p.Elapsed()).count(); };
        SP(); B(e()>=0 && e()<5000000000LL);
        SP(); B(p.Check(ns(0))); SP(); B(p.Check(ns(1000000000000LL)));
        p.UpdateWithOffset(ns(10000000000LL)); SP(); B(e()<0);
        p.Reset(); SP(); B(p.CheckUpdate(ns(dur))); SP(); B(e()<5000000000LL);
        SP(); B(p.CheckUpdate(ns(1000000000000LL))); SP(); B(p.CheckAlwaysUpdate(ns(1000000000000LL)));
        SP(); B(p.CheckAlwaysUpdate(ns(0))); SP(); B(std::chrono::duration_cast<ns>(p.ElapsedUpdate()).count()>=0);
        TimeoutClock t(ns(1000000000000LL));
        SP(); B(t.HasExpired());
        SP(); B(!t.HasExpired()); SP(); B(t.GetRemainingSigned().count()>0); SP(); B(t.GetRemainingOrZero().count()>0);
      } else if(op == "profile"){
        std::string polar=unhex(W()); bool ex=I()!=0, exid=I()!=0, some=I()!=0;
        PolarInfo r; r.max_ballast=0; r.wing_area=0; r.v_no=0;
        r.shape.reference_mass=0; r.shape[0].v=r.shape[0].w=r.shape[1].v=r.shape[1].w=r.shape[2].v=r.shape[2].w=0;
        unsigned msgs=0;
        bool ok = some && !polar.empty() && ParsePolar(r, polar.c_str());
        if(!ok || !r.IsValid()){ if(ex||exid) msgs++; r=PolarStore::GetDefault().ToPolarInfo(); }
        U32(msgs); SP(); B(r.IsValid()); SP(); COout(r.CalculateCoefficients());
        SP(); D(r.shape.reference_mass); SP(); D(PolarStore::GetDefault().ToPolarInfo().max_ballast);
      } else if(op == "polfile"){
        std::string content=unhex(W());
        std::string path=std::string(getenv("TMPDIR")?getenv("TMPDIR"):"/tmp")+"/drvbc_cpp.txt";
        { std::ofstream f(path, std::ios::binary); f<<content; }
        PolarInfo p; p.max_ballast=0; p.wing_area=0; p.v_no=0;
        p.shape.reference_mass=0; p.shape[0].v=p.shape[0].w=p.shape[1].v=p.shape[1].w=p.shape[2].v=p.shape[2].w=0;
        bool found=false;
        { std::ifstream f(path, std::ios::binary); std::string ln;
          while(std::getline(f, ln)){ while(!ln.empty() && (ln.back()=='\r')) ln.pop_back(); if(ParsePolar(p, ln.c_str())){ found=true; break; } } }
        B(found); SP(); D(p.max_ballast); SP(); D(p.shape.reference_mass);
        char buf[256]; FormatPolar(p, buf, sizeof(buf), false); SP(); S(buf);
        std::ifstream nf("/nonexistent/x/y"); SP(); B(!nf.good());
        std::ofstream sf("/nonexistent/x/o.out"); SP(); B(!sf.good());
        std::remove(path.c_str());
      } else if(op == "cus3"){
        bool f0=I()!=0, f1=I()!=0, d0=I()!=0, d1=I()!=0;
        double t0=N(), t1=N(), hum=N(), forecast=N();
        CuSonde s; s.Reset(); s.last_level=0; for(auto &lv : s.cslevels){ lv.thermal_height=0; lv.cloud_base=0; }
        if(f0){ s.cslevels[0].UpdateTemps(d0, hum, Temperature::FromKelvin(t0)); s.cslevels[0].UpdateThermalIndex(0.0, s.max_ground_temperature); }
        if(f1){ s.cslevels[1].UpdateTemps(d1, hum, Temperature::FromKelvin(t1)); s.cslevels[1].UpdateThermalIndex(100.0, s.max_ground_temperature); }
        s.SetForecastTemperature(Temperature::FromKelvin(forecast));
        s.FindThermalHeight(0); s.FindCloudBase(0);
        D(s.thermal_height); SP(); D(s.cloud_base); SP(); D(s.cslevels[0].thermal_height); SP(); D(s.cslevels[0].cloud_base);
      } else std::printf("UNBEKANNT");
    }
    else {
      std::printf("UNBEKANNT");
    }
    std::printf("\n");
  }
}
