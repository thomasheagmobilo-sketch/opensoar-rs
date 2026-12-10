// kal1 03.12.: ORIGINAL SelfTimingKalmanFilter1d::Update() mit eingespeister Uhr.
// Die Originaldatei wird unveraendert in dieses Uebersetzungsstueck eingebunden; nur der Name
// std::chrono::steady_clock wird auf eine Uhr mit festem Zaehler umgebogen (gleiche Dauer-Art
// nanoseconds wie libc++/bionic-steady_clock, also gleiche Rechnung und gleicher Speicheraufbau).
#include <chrono>
#include <cstdint>
namespace std::chrono {
struct vt_steady {
  using rep = int64_t;
  using period = nano;
  using duration = nanoseconds;
  using time_point = std::chrono::time_point<vt_steady>;
  static constexpr bool is_steady = true;
  static inline int64_t jetzt = 0;
  static time_point now() noexcept { return time_point(duration(jetzt)); }
};
}
#define steady_clock vt_steady
#include "Math/KalmanFilter1d.hpp"
#include "Math/SelfTimingKalmanFilter1d.cpp"
#undef steady_clock
#include <cstdio>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>

static void D(double x){ uint64_t u; std::memcpy(&u,&x,8); std::printf("%016llx", (unsigned long long)u); }
static double H(const std::string&s){ uint64_t u=std::stoull(s,nullptr,16); double x; std::memcpy(&x,&u,8); return x; }

int main() {
  std::string line;
  while(std::getline(std::cin, line)) {
    std::istringstream is(line);
    std::string cmd; is >> cmd;
    if(cmd == "kal2") {
      // w16: KalmanFilter1d::Update(z, var, dt) mit beliebigem dt (auch <= 0 und NaN; das Original prueft nur per assert, im Release ohne Wirkung).
      std::string sva; int n; is >> sva >> n;
      KalmanFilter1d kf(H(sva));
      for(int i = 0; i < n; ++i) {
        std::string op; is >> op;
        if(op == "u") { std::string sz, sv, sd; is >> sz >> sv >> sd; kf.Update(H(sz), H(sv), H(sd)); }
        else if(op == "r") { std::string sx, sv; is >> sx >> sv; kf.Reset(H(sx), H(sv)); }
        else if(op == "a") { std::string sv; is >> sv; kf.SetAccelerationVariance(H(sv)); }
        std::printf(" "); D(kf.GetXAbs()); std::printf(" "); D(kf.GetXVel());
        std::printf(" "); D(kf.GetCovAbsAbs()); std::printf(" "); D(kf.GetCovAbsVel()); std::printf(" "); D(kf.GetCovVelVel());
      }
      std::printf("\n");
      continue;
    }
    if(cmd != "kal1") { std::printf("UNBEKANNT\n"); continue; }
    using Duration = SelfTimingKalmanFilter1d::Duration;
    int mode, n; std::string sva; is >> mode >> sva >> n;
    const Duration max_dt = mode == 0 ? Duration::zero()
      : mode == 1 ? std::chrono::duration_cast<Duration>(std::chrono::duration<double>(1.e9))
      : mode == 2 ? std::chrono::duration_cast<Duration>(std::chrono::duration<double>(2.))
      : Duration::max();
    std::chrono::vt_steady::jetzt = 0;
    SelfTimingKalmanFilter1d st(max_dt, H(sva));
    for(int i = 0; i < n; ++i) {
      std::string op; is >> op;
      if(op == "u") {
        std::string sz, sv; long long t; is >> sz >> sv >> t;
        std::chrono::vt_steady::jetzt = t;
        st.Update(H(sz), H(sv));
      } else if(op == "r") {
        std::string sx, sv; is >> sx >> sv; st.Reset(H(sx), H(sv));
      } else if(op == "a") {
        std::string sv; is >> sv; st.SetAccelerationVariance(H(sv));
      }
      std::printf(" "); D(st.GetXAbs()); std::printf(" "); D(st.GetXVel());
      std::printf(" "); D(st.GetCovAbsAbs()); std::printf(" "); D(st.GetCovAbsVel()); std::printf(" "); D(st.GetCovVelVel());
    }
    std::printf("\n");
  }
}
