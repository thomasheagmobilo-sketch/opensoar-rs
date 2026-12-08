// Gemeinsame Ausgabe für die k2d-Treiber: Aufgabe, Wegpunkte, Hilfen (Hex-Text, Hex-Doubles, Wegpunkt-DB).
// Rust-Gegenstück: taskdateien/src/bin/common/dump.rs (gleiches Zeilenformat).
#pragma once
#include "Engine/Task/Ordered/OrderedTask.hpp"
#include "Engine/Task/Ordered/Points/OrderedTaskPoint.hpp"
#include "Engine/Task/Factory/AbstractTaskFactory.hpp"
#include "Engine/Task/ObservationZones/ObservationZonePoint.hpp"
#include "Engine/Task/ObservationZones/CylinderZone.hpp"
#include "Engine/Task/ObservationZones/SectorZone.hpp"
#include "Engine/Task/ObservationZones/SymmetricSectorZone.hpp"
#include "Engine/Task/ObservationZones/AnnularSectorZone.hpp"
#include "Engine/Task/ObservationZones/KeyholeZone.hpp"
#include "Engine/Task/ObservationZones/LineSectorZone.hpp"
#include "Engine/Task/TaskBehaviour.hpp"
#include "Engine/Waypoint/Waypoint.hpp"
#include "Engine/Waypoint/Waypoints.hpp"
#include "Task/TaskFile.hpp"
#include "system/Path.hpp"
#include "io/BufferedReader.hxx"
#include "io/FileReader.hxx"
#include "Waypoint/WaypointReaderSeeYou.hpp"
#include "Waypoint/Factory.hpp"
#include <algorithm>
#include <boost/system/system_error.hpp>
#include <stdexcept>
#include <unistd.h>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include <memory>
#include <string>
#include <vector>

static void D(double d) { uint64_t u; memcpy(&u, &d, 8); printf("%016llx", (unsigned long long)u); }
static void HX(const std::string &s) {
  if (s.empty()) { printf("-"); return; }
  for (unsigned char c : s) printf("%02x", c);
}
static std::string Txt(const std::string &s) {
  if (s == "-") return std::string();
  std::string r;
  for (size_t i = 0; i + 1 < s.size(); i += 2) r.push_back((char)strtoul(s.substr(i, 2).c_str(), nullptr, 16));
  return r;
}
static double Dbl(const std::string &s) {
  uint64_t u = strtoull(s.c_str(), nullptr, 16); double d; memcpy(&d, &u, 8); return d;
}
static std::vector<std::string> SplitS(const std::string &s, char c) {
  std::vector<std::string> r; size_t p = 0;
  for (;;) { size_t q = s.find(c, p); if (q == std::string::npos) { r.push_back(s.substr(p)); break; } r.push_back(s.substr(p, q - p)); p = q + 1; }
  return r;
}
static void GP(const GeoPoint &g) { D(g.longitude.Native()); printf(","); D(g.latitude.Native()); }
static void AN(Angle a) { D(a.Native()); }

static void DumpWaypoint(const Waypoint &w) {
  printf("W{id=%u oid=%u n=", w.id, w.original_id); HX(w.name);
  printf(" s="); HX(w.shortname);
  printf(" c="); HX(w.comment);
  printf(" d="); HX(w.details);
  printf(" l="); GP(w.location);
  printf(" e="); D(w.has_elevation ? w.elevation : 0.0); printf("/%d", (int)w.has_elevation);  /* ohne Hoehe ist elevation im Original nicht initialisiert */
  printf(" t=%u o=%u f=%d%d%d%d%d}", (unsigned)w.type, (unsigned)w.origin,
         (int)w.flags.turn_point, (int)w.flags.home, (int)w.flags.start_point, (int)w.flags.finish_point, (int)w.flags.watched);
}

static void DumpFileWaypoint(const Waypoint &w) {
  DumpWaypoint(w);
  printf("{rw=%u/%u fr=%u fe=", w.runway.IsDirectionDefined() ? w.runway.GetDirectionDegrees() : 9999,
         w.runway.IsLengthDefined() ? w.runway.GetLength() : 0u, (unsigned)(w.radio_frequency.IsDefined() ? w.radio_frequency.GetKiloHertz() : 0u));
  for (const auto &x : w.files_embed) { HX(x); printf(","); }
  printf(" fx=");
  for (const auto &x : w.files_external) { HX(x); printf(","); }
  printf("}");
}

static void DumpOZ(const ObservationZonePoint &oz) {
  const auto sh = oz.GetShape();
  printf("Z{%u ", (unsigned)sh);
  GP(oz.GetReference());
  switch (sh) {
  case ObservationZone::Shape::LINE:
    printf(" len="); D(static_cast<const LineSectorZone &>(oz).GetLength()); break;
  case ObservationZone::Shape::CYLINDER:
  case ObservationZone::Shape::MAT_CYLINDER:
    printf(" r="); D(static_cast<const CylinderZone &>(oz).GetRadius()); break;
  case ObservationZone::Shape::SECTOR:
  case ObservationZone::Shape::ANNULAR_SECTOR: {
    const auto &z = static_cast<const SectorZone &>(oz);
    printf(" r="); D(z.GetRadius()); printf(" a="); AN(z.GetStartRadial()); printf(","); AN(z.GetEndRadial());
    if (sh == ObservationZone::Shape::ANNULAR_SECTOR) { printf(" ir="); D(static_cast<const AnnularSectorZone &>(oz).GetInnerRadius()); }
    break; }
  case ObservationZone::Shape::FAI_SECTOR:
  case ObservationZone::Shape::SYMMETRIC_QUADRANT:
  case ObservationZone::Shape::DAEC_KEYHOLE:
  case ObservationZone::Shape::BGAFIXEDCOURSE:
  case ObservationZone::Shape::BGAENHANCEDOPTION:
  case ObservationZone::Shape::CUSTOM_KEYHOLE: {
    const auto &z = static_cast<const SymmetricSectorZone &>(oz);
    printf(" r="); D(z.GetRadius()); printf(" a="); AN(z.GetStartRadial()); printf(","); AN(z.GetEndRadial());
    printf(" sa="); AN(z.GetSectorAngle());
    if (sh != ObservationZone::Shape::FAI_SECTOR && sh != ObservationZone::Shape::SYMMETRIC_QUADRANT) {
      printf(" ir="); D(static_cast<const KeyholeZone &>(oz).GetInnerRadius());
    }
    break; }
  default: break;
  }
  printf("}");
}

static void DumpPoint(const OrderedTaskPoint &tp) {
  printf("(%u ", (unsigned)tp.GetType());
  DumpWaypoint(tp.GetWaypoint());
  printf(" ");
  DumpOZ(tp.GetObservationZone());
  printf(")");
}

static void DumpRT(const RoughTime &t) { if (t.IsValid()) printf("%u", t.GetMinuteOfDay()); else printf("I"); }

static void DumpTask(const OrderedTask &task) {
  const auto &s = task.GetOrderedTaskSettings();
  printf("TASK ft=%u n=%u", (unsigned)task.GetFactoryType(), task.TaskSize());
  printf(" amt=%u", (unsigned)s.aat_min_time.count());
  const auto &sc = s.start_constraints;
  printf(" S{"); DumpRT(sc.open_time_span.GetStart()); printf(","); DumpRT(sc.open_time_span.GetEnd());
  printf(" ms="); D(sc.max_speed);
  printf(" mh=%u mr=%u ra=%d se=%d ff=%d pw=%u pf=%u p=%lld,%lld,%lld}", sc.max_height, (unsigned)sc.max_height_ref,
         (int)sc.require_arm, (int)sc.score_exit, (int)sc.fai_finish, (unsigned)sc.pev_start_wait_time.count(),
         (unsigned)sc.pev_start_window.count(), (long long)sc.pev_start, (long long)sc.pev_open, (long long)sc.pev_closed);
  const auto &fc = s.finish_constraints;
  printf(" F{%u %u %d} T=%u", fc.min_height, (unsigned)fc.min_height_ref, (int)fc.fai_finish, (unsigned)s.fai_triangle.threshold);
  printf(" nm="); HX(std::string(task.GetName().c_str()));
  printf(" P[");
  for (unsigned i = 0; i < task.TaskSize(); ++i) DumpPoint(task.GetTaskPoint(i));
  printf("] O[%u:", (unsigned)task.GetOptionalStartPointCount());
  for (unsigned i = 0; i < task.GetOptionalStartPointCount(); ++i) DumpPoint(task.GetOptionalStartPoint(i));
  printf("]");
}

/** Wegpunkt-DB aus "name,lon,lat;..."; "-" = keine DB (nullptr), "=" = leere DB. */
static std::unique_ptr<Waypoints> MakeDb(const std::string &spec) {
  if (spec == "-") return nullptr;
  auto db = std::make_unique<Waypoints>();
  if (spec != "=") {
    for (const auto &e : SplitS(spec, ';')) {
      auto f = SplitS(e, ',');
      Waypoint w(GeoPoint(Angle::Native(Dbl(f[1])), Angle::Native(Dbl(f[2]))));
      w.name = Txt(f[0]);
      db->Append(std::move(w));
    }
  }
  db->Optimise();
  return db;
}

/** Gemeinsame Zeilenbefehle:
 *  get <pfad-hex> <datei-hex> <index> <db>   -> TaskFile::GetTask(Path, ...)
 *  list <pfad-hex> <datei-hex>               -> TaskFile::Create + GetList
 */
static int K2dMain() {
  std::string line;
  while (std::getline(std::cin, line)) {
    auto f = SplitS(line, ' ');
    const std::string cmd = f[0];
    const std::string pathname = Txt(f[1]);
    const std::string data = Txt(f[2]);
    // Datei mit gleicher Endung schreiben (Original öffnet den Pfad)
    const char *td = getenv("TMPDIR"); if (!td || !*td) td = "/tmp";
    std::string tmp = std::string(td) + "/k2d_ref_" + std::to_string((long)getpid()) + "_x";
    // Endung des Pfadnamens beibehalten (nur die Endung zählt; Rest ist fester Name)
    size_t dot = pathname.rfind('.');
    std::string ext = dot == std::string::npos ? std::string() : pathname.substr(dot);
    if (ext.find('/') != std::string::npos) ext.clear();
    tmp += ext;
    { FILE *fp = fopen(tmp.c_str(), "wb"); if (fp) { fwrite(data.data(), 1, data.size(), fp); fclose(fp); } }
    try {
      if (cmd == "get") {
        TaskBehaviour tb; tb.SetDefaults();
        const unsigned index = (unsigned)strtoul(f[3].c_str(), nullptr, 10);
        auto db = MakeDb(f[4]);
        auto task = TaskFile::GetTask(Path(tmp.c_str()), tb, db.get(), index);
        if (!task) printf("NULL");
        else { DumpTask(*task); }
      } else if (cmd == "wps") {
        Waypoints wps;
        FileReader fr{Path(tmp.c_str())};
        BufferedReader br{fr};
        const bool tasks = ParseSeeYou(WaypointFactory(WaypointOrigin::NONE), wps, br);
        std::vector<const Waypoint *> v;
        for (const auto &w : wps) v.push_back(&*w);
        std::sort(v.begin(), v.end(), [](const Waypoint *a, const Waypoint *b) { return a->id < b->id; });
        printf("WPS %d %zu", (int)tasks, v.size());
        for (auto *w : v) { printf(" "); DumpFileWaypoint(*w); }
      } else if (cmd == "list") {
        auto file = TaskFile::Create(Path(tmp.c_str()));
        if (!file) printf("NOFILE");
        else {
          auto l = file->GetList();
          printf("LIST %zu", l.size());
          for (const auto &s : l) { printf(" "); HX(s); }
        }
      }
    } catch (const boost::system::system_error &e) {
      printf("EXJSON");
    } catch (const std::out_of_range &e) {
      printf("EXOUT");
    } catch (const std::invalid_argument &e) {
      printf("EXARG "); HX(e.what());
    } catch (const std::runtime_error &e) {
      printf("EXRT "); HX(e.what());
    } catch (const std::exception &e) {
      printf("EXSYS");
    } catch (...) {
      printf("EXOTHER");
    }
    printf("\n");
    remove(tmp.c_str());
  }
  return 0;
}
