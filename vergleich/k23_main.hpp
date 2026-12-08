// Hauptschleife der k23-Content-Treiber (siehe k23_common.hpp).
int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line);
    int a[11];
    for (int i = 0; i < 11; i++) is >> a[i];
    std::string fn; is >> fn;
    UnitSetting s; s.distance_unit = (Unit)a[0]; s.altitude_unit = (Unit)a[1]; s.temperature_unit = (Unit)a[2]; s.speed_unit = (Unit)a[3];
    s.vertical_speed_unit = (Unit)a[4]; s.wind_speed_unit = (Unit)a[5]; s.task_speed_unit = (Unit)a[6]; s.pressure_unit = (Unit)a[7];
    s.wing_loading_unit = (Unit)a[8]; s.mass_unit = (Unit)a[9]; s.rotation_unit = (Unit)a[10];
    Units::SetConfig(s);
    k23_basic = k23_zeroed<MoreData>(); k23_calculated = k23_zeroed<DerivedInfo>(); k23_settings = k23_zeroed<ComputerSettings>(); k23_map = k23_zeroed<MapSettings>(); k23_now = 0;
    std::string key, hv;
    while (is >> key >> hv) {
      if (!k23_apply(key, std::strtoull(hv.c_str(), nullptr, 16))) { std::printf("FEHLER Schluessel %s\n", key.c_str()); return 1; }
    }
    InfoBoxData d; std::memset(&d, 0, sizeof d);
    if (!k23_run(fn, d)) { std::printf("FEHLER Funktion %s\n", fn.c_str()); return 1; }
    K23HX(d.title.c_str()); std::printf(" "); K23HX(d.value.c_str()); std::printf(" "); K23HX(d.comment.c_str());
    std::printf(" %d %d %d %d %llu\n", (int)d.value_unit, (int)d.title_color, (int)d.value_color, (int)d.comment_color, (unsigned long long)d.custom);
  }
  return 0;
}
