// SPDX-License-Identifier: GPL-2.0-or-later
// w28: Beleg fuer den AAT-Absturz im ORIGINAL (Lader LoadTask + TaskManager). Absichtlich nicht "drv_*",
// damit bau_ref_mac.sh/CI ihn nicht mitbauen. Bauen und Laufen: vergleich/w28_aat.sh
// Aufruf: w28_aat <fall> <datei1.tsk> [datei2.tsk]
//   weiter : datei1 committen, UpdateIdle, naechster Punkt, UpdateIdle
//   laden  : datei1 committen, naechster Punkt, UpdateIdle, datei2 committen, UpdateIdle
#include "Task/LoadFile.hpp"
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/TaskManager.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Engine/Navigation/Aircraft.hpp"
#include "system/Path.hpp"
#include <cstdio>
#include <cstring>
#include <string>

int main(int argc, char **argv) {
  if (argc < 3) return 2;
  setvbuf(stdout, nullptr, _IONBF, 0);
  TaskBehaviour tb;
  tb.SetDefaults();
  Waypoints wps;
  TaskManager tm(tb, wps);
  AircraftState s;
  s.Reset();
  s.location = GeoPoint(Angle::Degrees(10.), Angle::Degrees(50.));
  s.time = TimeStamp{FloatDuration{100}};
  s.altitude = 1500;
  s.flying = true;

  auto lade = [&](const char *datei) {
    auto t = LoadTask(Path(datei), tb, nullptr);
    tm.Commit(*t);
    const auto fehler = tm.GetOrderedTask().CheckTask();
    std::string liste;
    for (unsigned i = 0; i < (unsigned)TaskValidationErrorType::COUNT; ++i)
      if (fehler.Contains(static_cast<TaskValidationErrorType>(i)))
        liste += " " + std::to_string(i);
    std::printf("geladen: %u Punkte, IsError=%d (Fehlernummern:%s), aktiv=%u\n", t->TaskSize(), (int)IsError(fehler),
                liste.c_str(), tm.GetActiveTaskPointIndex());
  };
  auto leerlauf = [&] {
    std::printf("UpdateIdle bei Punkt %u ... ", tm.GetActiveTaskPointIndex());
    tm.UpdateIdle(s);
    std::printf("ok\n");
  };

  lade(argv[2]);
  if (!std::strcmp(argv[1], "weiter")) {
    leerlauf();
    tm.IncrementActiveTaskPoint(1);
    leerlauf();
  } else if (argc > 3) {
    tm.IncrementActiveTaskPoint(1);
    leerlauf();
    lade(argv[3]);
    leerlauf();
  }
  std::printf("kein Absturz\n");
  return 0;
}
