// Referenz-Treiber (Welle k23, Modul k23_data): InfoBoxes/Data.cpp, Format.cpp, Units.cpp direkt aus dem Original.
// Zeile = 11 Einheiten, Vorbelegung (Titel/Wert/Kommentar als Hex der Bytes, "-" = leer, 3 Farben, Einheit, custom), Befehl, Argumente.
// Doubles als 16-stelliges Hex der Bits. Ausgabe: Titel Wert Kommentar (Hex) Einheit Farben custom.
#include "InfoBoxes/Data.cpp"
#include "InfoBoxes/Format.cpp"
#include "InfoBoxes/Units.cpp"
#include "Formatter/AngleFormatter.cpp"
#include "Formatter/GlideRatioFormatter.cpp"
#include "Formatter/TimeFormatter.cpp"
#include "Units/Units.hpp"
#include "Units/UnitsStore.hpp"
#include "Math/Angle.hpp"
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <string>
using namespace std;
static double H(const string &s){ uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d; }
static string B(const string &s){ string r; if (s == "-") return r; for (size_t i = 0; i + 1 < s.size(); i += 2) r += (char)strtol(s.substr(i, 2).c_str(), nullptr, 16); return r; }
static void HX(const char *s){ if (!*s) { printf("-"); return; } for (const unsigned char *p = (const unsigned char *)s; *p; ++p) printf("%02x", *p); }
int main(){
  string t[64];
  while (true) {
    int a[11]; bool ok = true;
    for (int i = 0; i < 11; i++) if (!(cin >> a[i])) { ok = false; break; }
    if (!ok) break;
    string pt, pv, pc, op; int tc, vc, cc, un; unsigned long long cu;
    cin >> pt >> pv >> pc >> tc >> vc >> cc >> un >> cu >> op;
    UnitSetting s; s.distance_unit = (Unit)a[0]; s.altitude_unit = (Unit)a[1]; s.temperature_unit = (Unit)a[2]; s.speed_unit = (Unit)a[3];
    s.vertical_speed_unit = (Unit)a[4]; s.wind_speed_unit = (Unit)a[5]; s.task_speed_unit = (Unit)a[6]; s.pressure_unit = (Unit)a[7];
    s.wing_loading_unit = (Unit)a[8]; s.mass_unit = (Unit)a[9]; s.rotation_unit = (Unit)a[10];
    Units::SetConfig(s);
    InfoBoxData d; memset(&d, 0, sizeof d);
    d.title = B(pt); d.value = B(pv); d.comment = B(pc);
    d.title_color = tc; d.value_color = vc; d.comment_color = cc; d.value_unit = (Unit)un; d.custom = cu; d.content_serial = 0;
    string x, y, z;
    if (op == "clear") d.Clear();
    else if (op == "invalid") d.SetInvalid();
    else if (op == "valueinvalid") d.SetValueInvalid();
    else if (op == "commentinvalid") d.SetCommentInvalid();
    else if (op == "custom") { unsigned long long c; cin >> c; d.SetCustom(c); }
    else if (op == "title") { cin >> x; string b = B(x); d.SetTitle(b.c_str()); }
    else if (op == "value") { cin >> x; string b = B(x); d.SetValue(b.c_str()); }
    else if (op == "comment") { cin >> x; string b = B(x); d.SetComment(b.c_str()); }
    else if (op == "colors") { unsigned c; cin >> c; d.SetAllColors(c); }
    else if (op == "unit") { unsigned c; cin >> c; d.SetValueUnit((Unit)c); }
    else if (op == "fv_f21") { cin >> x; d.FmtValue("{:2.1f}", H(x)); }
    else if (op == "fv_f20") { cin >> x; d.FmtValue("{:2.0f}", H(x)); }
    else if (op == "fv_f30") { cin >> x; d.FmtValue("{:3.0f}", H(x)); }
    else if (op == "fv_f22") { cin >> x; d.FmtValue("{:2.2f}", H(x)); }
    else if (op == "fv_int") { long long i; cin >> i; d.FmtValue("{}", (int)i); }
    else if (op == "fv_0202") { long long i, j; cin >> i >> j; d.FmtValue("{:02}:{:02}", (int)i, (int)j); }
    else if (op == "fv_03") { long long i; cin >> i; d.FmtValue("{:03}", (int)i); }
    else if (op == "fv_slash") { unsigned i, j; cin >> i >> j; d.FmtValue("{} / {}", i, j); }
    else if (op == "fc_02") { long long i; cin >> i; d.FmtComment("{:02}", (int)i); }
    else if (op == "fc_ft") { long long i; cin >> i; d.FmtComment("{}ft", (int)i); }
    else if (op == "fc_pts") { cin >> x; d.FmtComment("{:.1f} pts", H(x)); }
    else if (op == "ft_altn") { unsigned i; cin >> i; d.FmtTitle("Altn {}", i + 1); }
    else if (op == "angle") { cin >> x >> y; string b = B(y); d.SetValue(Angle::Degrees(H(x)), b.c_str()); }
    else if (op == "beardiff") { cin >> x; d.SetValueFromBearingDifference(Angle::Degrees(H(x))); }
    else if (op == "gr") { cin >> x; d.SetValueFromGlideRatio(H(x)); }
    else if (op == "cangle") { cin >> x >> y; string b = B(y); d.SetComment(Angle::Degrees(H(x)), b.c_str()); }
    else if (op == "cbeardiff") { cin >> x; d.SetCommentFromBearingDifference(Angle::Degrees(H(x))); }
    else if (op == "two") { long long sec; cin >> sec; d.SetValueFromTimeTwoLines(std::chrono::seconds(sec)); }
    else if (op == "percent") { cin >> x; d.SetValueFromPercent(H(x)); }
    else if (op == "cpercent") { cin >> x; d.SetCommentFromPercent(H(x)); }
    else if (op == "voltage") { cin >> x; d.SetValueFromVoltage(H(x)); }
    else if (op == "dist") { cin >> x; d.SetValueFromDistance(H(x)); }
    else if (op == "alt") { cin >> x; d.SetValueFromAltitude(H(x)); }
    else if (op == "arr") { cin >> x; d.SetValueFromArrival(H(x)); }
    else if (op == "speed") { int p; cin >> x >> p; d.SetValueFromSpeed(H(x), p); }
    else if (op == "tspeed") { int p; cin >> x >> p; d.SetValueFromTaskSpeed(H(x), p); }
    else if (op == "cdist") { cin >> x; d.SetCommentFromDistance(H(x)); }
    else if (op == "caltalt") { cin >> x; d.SetCommentFromAlternateAltitude(H(x)); }
    else if (op == "cspeed") { int p; cin >> x >> p; d.SetCommentFromSpeed(H(x), p); }
    else if (op == "ctspeed") { int p; cin >> x >> p; d.SetCommentFromTaskSpeed(H(x), p); }
    else if (op == "cvspeed") { int p; cin >> x >> p; d.SetCommentFromVerticalSpeed(H(x), p); }
    HX(d.title.c_str()); printf(" "); HX(d.value.c_str()); printf(" "); HX(d.comment.c_str());
    printf(" %d %d %d %d %llu\n", (int)d.value_unit, d.title_color, d.value_color, d.comment_color, (unsigned long long)d.custom);
  }
  return 0;
}
