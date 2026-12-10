// Referenz-Treiber (Welle k23b, Modul k23_radio): InfoBoxes/Content/Radio.cpp direkt aus dem Original (Panel-Lader als Stub).
#include "k23_common.hpp"
#include "Widget/Widget.hpp"
#include "InfoBoxes/Content/Factory.hpp"
#include "InfoBoxes/Panel/Panel.hpp"
#include "InfoBoxes/Content/Radio.cpp"
#include "RadioFrequency.cpp"
#include "TransponderCode.cpp"
#include "TransponderMode.cpp"
const InfoBoxPanel infobox_panel[] = {{nullptr, nullptr}};
#include "InfoBoxes/Content/Base.cpp"
const char *InfoBoxFactory::GetCaption(InfoBoxFactory::Type) noexcept { return ""; }
// Panel-Lader: nur Verweise, werden nicht aufgerufen
std::unique_ptr<Widget> LoadActiveRadioFrequencyEditPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadStandbyRadioFrequencyEditPanel(unsigned) { return nullptr; }
std::unique_ptr<Widget> LoadFrequencyBrowserPanel(unsigned) noexcept { return nullptr; }

static const char *const NAMEN[] = {
  "", "Delta", "Muenchen Info", "ABCDEFGHIJKLMNOPQRSTUVWXYZ01234", "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
  "\xC3\x84\xC3\x96\xC3\x9C\xC3\x84\xC3\x96\xC3\x9C\xC3\x84\xC3\x96\xC3\x9C\xC3\x84\xC3\x96\xC3\x9C\xC3\x84\xC3\x96\xC3\x9C\xC3\x84\xC3\x96\xC3\x9C",
  "A\xC3\xA4" "B", "Segelflug 123.5",
};

static void set_name(StaticString<32> &dst, uint64_t i) {
  const char *s = NAMEN[i % (sizeof(NAMEN) / sizeof(NAMEN[0]))];
  size_t n = strlen(s) > 31 ? 31 : strlen(s);
  char buf[32] = {0};
  memcpy(buf, s, n);
  dst = buf;
}

bool k23_apply(const std::string &k, uint64_t v) {
  auto &r = k23_settings->radio; auto &t = k23_settings->transponder;
  if (k == "af") r.active_frequency.SetKiloHertz((unsigned)v);
  else if (k == "sf") r.standby_frequency.SetKiloHertz((unsigned)v);
  else if (k == "an") set_name(r.active_name, v);
  else if (k == "sn") set_name(r.standby_name, v);
  else if (k == "tc") t.transponder_code = TransponderCode((uint_least16_t)v);
  else if (k == "tm") t.transponder_mode = TransponderMode((TransponderMode::Mode)v);
  else return false;
  return true;
}

bool k23_run(const std::string &f, InfoBoxData &d) {
  if (f == "active") InfoBoxContentActiveRadioFrequency().Update(d);
  else if (f == "standby") InfoBoxContentStandbyRadioFrequency().Update(d);
  else if (f == "transponder") InfoBoxContentTransponderCode().Update(d);
  else return false;
  return true;
}
#include "k23_main.hpp"
