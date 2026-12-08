// k18 (Kopie k6): Referenz-Treiber fuer Units (Descriptor, Settings, System, Temperature, Units, UnitsStore, UnitsGlue ohne UI).
// Alles aus libref (src/Units/*.cpp, UnitsGlue ohne -DANDROID: Metrik-Vorgabe). Zeile = "befehl arg ...", Doubles als 16-stelliges Hex.
#include "Units/Units.hpp"
#include "Units/Descriptor.hpp"
#include "Units/UnitsStore.hpp"
#include "Units/UnitsGlue.hpp"
#include "Atmosphere/Pressure.hpp"
#include "Atmosphere/Temperature.hpp"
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
static void SP(const UnitSetting &s){
  printf("%d %d %d %d %d %d %d %d %d %d %d", (int)s.distance_unit, (int)s.altitude_unit, (int)s.temperature_unit, (int)s.speed_unit,
         (int)s.vertical_speed_unit, (int)s.wind_speed_unit, (int)s.task_speed_unit, (int)s.pressure_unit, (int)s.wing_loading_unit,
         (int)s.mass_unit, (int)s.rotation_unit);
}
int main(){
  string c;
  while (cin >> c) {
    if (c == "desc") { int u; string x; cin >> u; Unit un = (Unit)u;
      HX(u == 0 ? Units::unit_descriptors[0].name : Units::GetUnitName(un)); printf(" ");  // Einheit 0 hat keinen Namen (GetUnitName asserted)
      D(Units::unit_descriptors[u].factor_to_user); printf(" "); D(Units::unit_descriptors[u].offset_to_user);
    } else if (c == "conv") { int u; string x; cin >> u >> x; Unit un = (Unit)u; double v = H(x);
      D(Units::ToUserUnit(v, un)); printf(" "); D(Units::ToSysUnit(v, un));
    } else if (c == "cfg") { int a[11]; string x; for (int i = 0; i < 11; i++) cin >> a[i]; cin >> x; double v = H(x);
      UnitSetting s; s.distance_unit = (Unit)a[0]; s.altitude_unit = (Unit)a[1]; s.temperature_unit = (Unit)a[2]; s.speed_unit = (Unit)a[3];
      s.vertical_speed_unit = (Unit)a[4]; s.wind_speed_unit = (Unit)a[5]; s.task_speed_unit = (Unit)a[6]; s.pressure_unit = (Unit)a[7];
      s.wing_loading_unit = (Unit)a[8]; s.mass_unit = (Unit)a[9]; s.rotation_unit = (Unit)a[10];
      Units::SetConfig(s);
      printf("%d %d %d %d %d %d %d %d %d %d", (int)Units::GetUserWingLoadingUnit(), (int)Units::GetUserMassUnit(), (int)Units::GetUserDistanceUnit(),
             (int)Units::GetUserAltitudeUnit(), (int)Units::GetUserTemperatureUnit(), (int)Units::GetUserSpeedUnit(), (int)Units::GetUserTaskSpeedUnit(),
             (int)Units::GetUserVerticalSpeedUnit(), (int)Units::GetUserWindSpeedUnit(), (int)Units::GetUserPressureUnit());
      for (int g = 0; g <= 11; g++) printf(" %d", (int)Units::GetUserUnitByGroup((UnitGroup)g));
      printf(" ");
      HX(Units::GetSpeedName()); printf(" "); HX(Units::GetVerticalSpeedName()); printf(" "); HX(Units::GetWindSpeedName()); printf(" ");
      HX(Units::GetDistanceName()); printf(" "); HX(Units::GetAltitudeName()); printf(" "); HX(Units::GetTemperatureName()); printf(" ");
      HX(Units::GetTaskSpeedName()); printf(" "); HX(Units::GetPressureName());
      double r[] = { Units::ToUserAltitude(v), Units::ToSysAltitude(v), Units::ToUserDistance(v), Units::ToSysDistance(v), Units::ToUserSpeed(v), Units::ToSysSpeed(v),
        Units::ToUserVSpeed(v), Units::ToSysVSpeed(v), Units::ToUserTaskSpeed(v), Units::ToSysTaskSpeed(v), Units::ToUserWindSpeed(v), Units::ToSysWindSpeed(v),
        Units::ToUserPressure(v), Units::ToSysPressure(v), Units::ToUserMass(v), Units::ToSysMass(v), Units::ToUserRotation(v), Units::ToSysRotation(v),
        Units::ToUserPressure(AtmosphericPressure::HectoPascal(v)), Units::FromUserPressure(v).GetHectoPascal(),
        Temperature::FromUser(v).ToKelvin(), Temperature::FromKelvin(v).ToUser(), Temperature::FromCelsius(v).ToKelvin(), Temperature::FromKelvin(v).ToCelsius() };
      for (double d : r) { printf(" "); D(d); }
      printf(" %u", Units::Store::EqualsPresetUnits(s));
    } else if (c == "store") { unsigned i; cin >> i;
      HX(Units::Store::GetName(i)); printf(" "); SP(Units::Store::Read(i)); printf(" %u %u", Units::Store::Count(), Units::Store::EqualsPresetUnits(Units::Store::Read(i)));
    } else if (c == "tmp") { string x, y, z; cin >> x >> y >> z;
      Temperature a = Temperature::FromKelvin(H(x)), b = Temperature::FromKelvin(H(y)); double k = H(z);
      Temperature r[] = { -a, a - b, a + b, a * k, a / k, a.Absolute(), a, a, a, a };
      r[6] -= b; r[7] += b; r[8] *= k; r[9] /= k;
      for (const Temperature &t : r) { D(t.ToKelvin()); printf(" "); }
      printf("%d%d%d%d%d%d", (int)(a < b), (int)(a <= b), (int)(a > b), (int)(a >= b), (int)(a == b), (int)(a != b));
    } else if (c == "glue") { SP(Units::LoadFromOSLanguage());
    } else if (c == "defaults") { UnitSetting s; s.rotation_unit = Unit::COUNT; s.SetDefaults(); SP(s);
    } else if (c == "eq") { int a[11], b[11]; for (int i = 0; i < 11; i++) cin >> a[i]; for (int i = 0; i < 11; i++) cin >> b[i];
      UnitSetting s, t;
      s.distance_unit = (Unit)a[0]; s.altitude_unit = (Unit)a[1]; s.temperature_unit = (Unit)a[2]; s.speed_unit = (Unit)a[3]; s.vertical_speed_unit = (Unit)a[4]; s.wind_speed_unit = (Unit)a[5]; s.task_speed_unit = (Unit)a[6]; s.pressure_unit = (Unit)a[7]; s.wing_loading_unit = (Unit)a[8]; s.mass_unit = (Unit)a[9]; s.rotation_unit = (Unit)a[10];
      t.distance_unit = (Unit)b[0]; t.altitude_unit = (Unit)b[1]; t.temperature_unit = (Unit)b[2]; t.speed_unit = (Unit)b[3]; t.vertical_speed_unit = (Unit)b[4]; t.wind_speed_unit = (Unit)b[5]; t.task_speed_unit = (Unit)b[6]; t.pressure_unit = (Unit)b[7]; t.wing_loading_unit = (Unit)b[8]; t.mass_unit = (Unit)b[9]; t.rotation_unit = (Unit)b[10];
      printf("%d %d", (int)(s == t), (int)(s != t));
    } else { printf("?"); }
    printf("\n");
  }
  return 0;
}
