// Referenz-Treiber: liest "befehl a b c" je Zeile, gibt Ergebnis als Hex-Bits aus (doubles) bzw. Dezimal (ints).
#include "Math/Angle.hpp"
#include "Math/FastMath.hpp"
#include "Math/FastTrig.hpp"
#include "Math/FastRotation.hpp"
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <iostream>
#include <string>
#include <sstream>
static void D(double x){ uint64_t u; std::memcpy(&u,&x,8); std::printf("%016llx", (unsigned long long)u); }
static double H(const std::string&s){ uint64_t u=std::stoull(s,nullptr,16); double x; std::memcpy(&x,&u,8); return x; }
int main(){
  std::string line;
  while(std::getline(std::cin,line)){
    std::istringstream is(line); std::string c,a1,a2,a3; is>>c>>a1>>a2>>a3;
    std::printf("%s ",c.c_str());
    if(c=="isqrt4"){ std::printf("%u", isqrt4((unsigned)std::stoul(a1))); }
    else if(c=="ihypot"){ std::printf("%u", ihypot(std::stoi(a1), std::stoi(a2))); }
    else if(c=="fastsine"){ D(Angle::Native(H(a1)).fastsine()); }
    else if(c=="fastcosine"){ D(Angle::Native(H(a1)).fastcosine()); }
    else if(c=="invfastcosine"){ D(Angle::Native(H(a1)).invfastcosine()); }
    else if(c=="ifastsine"){ std::printf("%d", Angle::Native(H(a1)).ifastsine()); }
    else if(c=="ifastcosine"){ std::printf("%d", Angle::Native(H(a1)).ifastcosine()); }
    else if(c=="asbearing"){ D(Angle::Native(H(a1)).AsBearing().Native()); }
    else if(c=="asdelta"){ D(Angle::Native(H(a1)).AsDelta().Native()); }
    else if(c=="reciprocal"){ D(Angle::Native(H(a1)).Reciprocal().Native()); }
    else if(c=="absdeg"){ D(Angle::Native(H(a1)).AbsoluteDegrees()); }
    else if(c=="halfangle"){ D(Angle::Native(H(a1)).HalfAngle(Angle::Native(H(a2))).Native()); }
    else if(c=="fraction"){ D(Angle::Native(H(a1)).Fraction(Angle::Native(H(a2)), H(a3)).Native()); }
    else if(c=="between"){ std::printf("%d", (int)Angle::Native(H(a1)).Between(Angle::Native(H(a2)), Angle::Native(H(a3)))); }
    else if(c=="compareroughly"){ std::printf("%d", (int)Angle::Native(H(a1)).CompareRoughly(Angle::Native(H(a2)), Angle::Native(H(a3)))); }
    else if(c=="todms"){ auto d=Angle::Native(H(a1)).ToDMS(); std::printf("%u %u %u %d", d.degrees, d.minutes, d.seconds, (int)d.negative); }
    else if(c=="todmm"){ auto d=Angle::Native(H(a1)).ToDMM(); std::printf("%u %u %u %d", d.degrees, d.minutes, d.decimal_minutes, (int)d.positive); }
    else if(c=="fromxy"){ D(Angle::FromXY(H(a1),H(a2)).Native()); }
    else if(c=="rotate"){ FastRotation r(Angle::Native(H(a1))); auto p=r.Rotate(FastRotation::Point{H(a2),H(a3)}); D(p.x); std::printf(" "); D(p.y); }
    else if(c=="irotate"){ FastIntegerRotation r(Angle::Native(H(a1))); auto p=r.Rotate(FastIntegerRotation::Point{std::stoi(a2),std::stoi(a3)}); std::printf("%d %d", p.x, p.y); }
    else std::printf("UNBEKANNT");
    std::printf("\n");
  }
}
