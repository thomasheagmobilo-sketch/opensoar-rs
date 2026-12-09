// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k17_wp: ORIGINAL Waypoint/WaypointFilter + WaypointList + WaypointListBuilder auf direkt angelegten Wegpunkten
// (ohne Dateileser, damit Lage/Name/Typ/Flags/Herkunft gezielt gesetzt werden). Gegenstueck: wegpunkte/src/bin/drv_k17_wp.rs.
// Zeile: sortmode uniq tindex ftype namenspraefix dist dir lon lat n {lon lat name typ flags herkunft}*   (Namen "x"+Hex, Zahlen Hex der Bits)
// Ausgabe: f<roh>:<nach Sortieren/Unique> {id[/Abstand]}*
#define main k2b_main_unbenutzt
#include "drv_k2b_wp.cpp"
#undef main

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream in(line);
    unsigned sortmode, uniq, tindex, ftype;
    std::string nx, dist, dir, lon, lat;
    unsigned n;
    in >> sortmode >> uniq >> tindex >> ftype >> nx >> dist >> dir >> lon >> lat >> n;
    Waypoints wps;
    for (unsigned k = 0; k < n; ++k) {
      std::string lo, la, nm; unsigned typ, fl, org;
      in >> lo >> la >> nm >> typ >> fl >> org;
      Waypoint w(geo_native(h2d(lo), h2d(la)));
      w.name = unhex(nm);
      w.type = (Waypoint::Type)typ;
      w.flags.turn_point = fl & 1; w.flags.home = fl & 2; w.flags.start_point = fl & 4;
      w.flags.finish_point = fl & 8; w.flags.watched = fl & 16;
      w.origin = (WaypointOrigin)org;
      wps.Append(std::move(w));
    }
    wps.Optimise();
    WaypointFilter filter;
    filter.Clear();
    filter.name = unhex(nx).c_str();
    filter.distance = h2d(dist);
    filter.direction = Angle::Native(h2d(dir));
    filter.type_index = (TypeFilter)ftype;
    GeoPoint loc = geo_native(h2d(lon), h2d(lat));
    WaypointList list;
    WaypointListBuilder builder(filter, loc, list, nullptr, tindex);
    builder.Visit(wps);
    if (uniq == 2) builder.Visit(wps);   // doppelt besucht: Zeigergleichheit, MakeUnique entfernt nur benachbarte Doppel
    std::ostringstream o;
    o << "f" << list.size();
    if (sortmode == 1) list.SortByDistance(loc);
    else if (sortmode == 2) list.SortByName();
    if (uniq != 0) list.MakeUnique();
    o << ":" << list.size();
    for (auto &i : list) {
      o << " " << i.waypoint->id;
      if (sortmode == 1) o << "/" << d2h(i.GetVector(loc).distance);
    }
    std::cout << o.str() << "\n";
  }
  return 0;
}
