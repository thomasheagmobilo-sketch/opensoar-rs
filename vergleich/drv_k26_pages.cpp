// Referenz-Treiber (Welle k26, Modul k26_pages): PageState.cpp und PageActions.cpp direkt aus dem Original;
// Fenster/Aktionen sind Attrappen aus ref/k26_stub, die ihre Aufrufe der Reihe nach aufzeichnen.
// Eingabe: "S p"  -> PagesState::Clear auf mit Bytemuster p gefuelltem Zustand
//          "A op n_pages distinct kartenaktiv cur  sp(6)  seiten(8x6)  seitenzustand(8x3)  kartenmassstab_reise kreis auto  arg(6)"
//          Layout = gueltig,haupt,infobox,auto,panel,unten
#include "PageActions.cpp"
#include "PageState.cpp"
#include <cstdio>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>

UIState k26_ui_state; K26UiSettings k26_ui_settings; MapSettings k26_map_settings; MainWindow k26_main_window_obj;
GlueMapWindow k26_map_obj; bool k26_map_active; DataComponents k26_dc; DataComponents *data_components = &k26_dc;

struct DummyWidget : Widget { const char *Id() const override { return "Custom"; } };

static std::string out;
static void K(const char *k, long long v) { out += ' '; out += k; out += '='; out += std::to_string(v); }
static void KD(const char *k, double v) { char b[64]; std::snprintf(b, sizeof b, "%.17g", v); out += ' '; out += k; out += '='; out += b; }
static void lay(const char *k, const PageLayout &l) {
  out += ' '; out += k; out += '=';
  out += std::to_string((int)l.valid) + "," + std::to_string((int)l.main) + "," + std::to_string((int)l.infobox_config.enabled) + "," + std::to_string((int)l.infobox_config.auto_switch) + ","
       + std::to_string(l.infobox_config.panel) + "," + std::to_string((int)l.bottom);
}
static PageLayout rd(std::istringstream &is) {
  int v, m, e, a, b; unsigned pn; is >> v >> m >> e >> a >> pn >> b;
  PageLayout l; l.valid = v != 0; l.main = (PageLayout::Main)m; l.infobox_config.enabled = e != 0; l.infobox_config.auto_switch = a != 0; l.infobox_config.panel = pn; l.bottom = (PageLayout::Bottom)b;
  return l;
}
static void dump_state() {
  const PagesState &s = k26_ui_state.pages;
  K("current_index", s.current_index); lay("special", s.special_page);
  for (unsigned i = 0; i < PagesState::MAX_PAGES; i++) {
    char b[16]; std::snprintf(b, sizeof b, "ps%u_c", i); KD(b, s.pages[i].cruise_scale);
    std::snprintf(b, sizeof b, "ps%u_k", i); KD(b, s.pages[i].circling_scale);
    std::snprintf(b, sizeof b, "ps%u_a", i); K(b, s.pages[i].auto_zoom_enabled ? 1 : 0);
  }
}

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    std::istringstream is(line); std::string op; is >> op; out.clear(); k26_log().clear();
    if (op == "S") {
      int p; is >> p; std::memset(&k26_ui_state, p, sizeof k26_ui_state);
      k26_ui_state.pages.Clear(); dump_state();
    } else if (op == "A") {
      std::string a; unsigned n; int dz, active; unsigned cur;
      is >> a >> n >> dz >> active >> cur;
      PagesState &st = k26_ui_state.pages; st.current_index = cur; st.special_page = rd(is);
      PageSettings &ps = k26_ui_settings.pages; ps.n_pages = n; ps.distinct_zoom = dz != 0;
      for (unsigned i = 0; i < 8; i++) ps.pages[i] = rd(is);
      for (unsigned i = 0; i < 8; i++) { double c, k; int au; is >> c >> k >> au; st.pages[i].cruise_scale = c; st.pages[i].circling_scale = k; st.pages[i].auto_zoom_enabled = au != 0; }
      double mc, mk; int ma; is >> mc >> mk >> ma;
      k26_map_settings.cruise_scale = mc; k26_map_settings.circling_scale = mk; k26_map_settings.auto_zoom_enabled = ma != 0;
      PageLayout arg = rd(is);
      k26_ui_state.auxiliary_enabled = false; k26_ui_state.auxiliary_index = 0xFFFF; k26_map_active = active != 0;
      static DummyWidget dw;
      if (a == "next") PageActions::Next();
      else if (a == "prev") PageActions::Prev();
      else if (a == "nextindex") K("r", PageActions::NextIndex());
      else if (a == "previndex") K("r", PageActions::PrevIndex());
      else if (a == "configured") lay("r", PageActions::GetConfiguredLayout());
      else if (a == "current") lay("r", PageActions::GetCurrentLayout());
      else if (a == "update") PageActions::Update();
      else if (a == "open") PageActions::OpenLayout(arg);
      else if (a == "restore") PageActions::Restore();
      else if (a == "restorebottom") PageActions::RestoreBottom();
      else if (a == "showmap") K("r", PageActions::ShowMap() != nullptr);
      else if (a == "showonlymap") K("r", PageActions::ShowOnlyMap() != nullptr);
      else if (a == "radar") PageActions::ShowTrafficRadar();
      else if (a == "thermal") PageActions::ShowThermalAssistant();
      else if (a == "custom") PageActions::SetCustomBottom(&dw);
      else if (a == "deferred") PageActions::DeferredRestore();
      else { std::printf("FEHLER Aktion %s\n", a.c_str()); return 1; }
      dump_state(); KD("map_cruise", k26_map_settings.cruise_scale); KD("map_circling", k26_map_settings.circling_scale); K("map_auto", k26_map_settings.auto_zoom_enabled ? 1 : 0);
      K("aux_en", k26_ui_state.auxiliary_enabled ? 1 : 0); K("aux_idx", k26_ui_state.auxiliary_index);
      out += " log=["; out += k26_log(); out += ']';
    } else { std::printf("FEHLER Op %s\n", op.c_str()); return 1; }
    std::printf("%s\n", out.c_str() + ((!out.empty() && out[0] == ' ') ? 1 : 0));
  }
  return 0;
}
