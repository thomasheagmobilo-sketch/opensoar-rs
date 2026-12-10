// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_klang: ruft das ORIGINAL-C++ aus src/Audio (ToneSynthesiser, VarioSynthesiser, PCMSynthesiser,
// AudioAlgorithms, PCMMixerDataSource, PCMBufferDataSource, PCMMixer, VolumeController, Settings, VarioSettings).
// Eingabe je Zeile: ein Szenario = Operationen durch Leerzeichen getrennt, Argumente durch ':' (alles Hex; double = Hex der
// IEEE-Bits; Samplefelder = je 4 Hexstellen je int16, "-" = leer). Frischer Zustand je Zeile. Ausgabe: Ergebnis je Operation.
// Umgebung: Android-Zweig ohne Player-Klassen -> PCMPlayer.hpp des Hosts (Start(PCMDataSource&)), HAVE_PCM_MIXER fuer VolumeController.
#define PN_ANDROID_AUS
#include "plattform_nachstellen.h"
#ifndef ENABLE_SDL
#define ENABLE_SDL 1
#endif
#include <algorithm>
#include <cstdarg>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <list>
#include <memory>
#include <sstream>
#include <string>
#include <vector>
#include <array>
#include <span>
#include <mutex>
#include <cstdlib>
#include <new>
#include <utility>

/* Heap und Objekte definiert anlegen (kein uninitialisierter Speicher im Original) */
void *operator new(std::size_t n) { void *p = std::calloc(1, n ? n : 1); if (!p) throw std::bad_alloc(); return p; }
void operator delete(void *p) noexcept { std::free(p); }
void operator delete(void *p, std::size_t) noexcept { std::free(p); }

void LogFormat(const char *, ...) noexcept {}

#include "Audio/ToneSynthesiser.cpp"
#include "Audio/VarioSynthesiser.cpp"
#include "Audio/PCMMixerDataSource.cpp"
#include "Audio/PCMBufferDataSource.cpp"
#include "Audio/PCMMixer.cpp"
#include "Audio/VolumeController.cpp"
#include "Audio/Settings.cpp"
#include "Audio/VarioSettings.cpp"

PCMMixer *pcm_mixer = nullptr;

template <typename T, typename... A> static T *mk(A &&...a) { void *p = std::calloc(1, sizeof(T)); return new (p) T(std::forward<A>(a)...); }

static std::string out;
static void P(const char *fmt, ...) {
  char b[512]; va_list a; va_start(a, fmt); std::vsnprintf(b, sizeof b, fmt, a); va_end(a); out += b; }
static double H(const std::string &s) { uint64_t u = std::stoull(s, nullptr, 16); double x; std::memcpy(&x, &u, 8); return x; }
static unsigned long long X(const std::string &s) { return s.empty() ? 0 : std::stoull(s, nullptr, 16); }
static std::vector<int16_t> hexs(const std::string &s) {
  std::vector<int16_t> v; if (s == "-") return v;
  for (size_t i = 0; i + 4 <= s.size(); i += 4) v.push_back((int16_t)std::stoul(s.substr(i, 4), nullptr, 16));
  return v;
}
static void PS(const int16_t *p, size_t n) {
  if (n == 0) { P("-"); return; }
  for (size_t i = 0; i < n; ++i) P("%04x", (unsigned)(uint16_t)p[i]);
}
static void PH(const int16_t *p, size_t n) {   /* Anzahl, FNV-1a ueber die Bytes (klein-endian), die ersten 4 Samples */
  uint64_t h = 1469598103934665603ULL;
  for (size_t i = 0; i < n; ++i) { uint16_t u = (uint16_t)p[i]; h ^= (u & 0xff); h *= 1099511628211ULL; h ^= (u >> 8); h *= 1099511628211ULL; }
  P("%zx %016llx ", n, (unsigned long long)h);
  for (size_t i = 0; i < 4 && i < n; ++i) P("%s%04x", i ? "," : "", (unsigned)(uint16_t)p[i]);
  if (n == 0) P("-");
}

struct ScriptSrc : PCMDataSource {
  bool be; unsigned sr; std::vector<int16_t> d; size_t pos = 0;
  bool IsBigEndian() const override { return be; }
  unsigned GetSampleRate() const override { return sr; }
  size_t GetData(int16_t *buf, size_t n) override {
    size_t c = std::min(n, d.size() - pos);
    std::copy(d.begin() + pos, d.begin() + pos + c, buf); pos += c; return c;
  }
};
struct FakePlayer : PCMPlayer {
  bool res = true; int calls = 0;
  bool Start(PCMDataSource &) override { ++calls; return res; }
  void Stop() override {}
};

static std::list<std::vector<int16_t>> keep;

int main() {
  std::string line;
  while (std::getline(std::cin, line)) {
    out.clear();
    std::istringstream is(line); std::string op;
    ToneSynthesiser *tone = nullptr; VarioSynthesiser *vario = nullptr;
    PCMDataSource *src[4] = {}; ToneSynthesiser *srctone[4] = {}; PCMBufferDataSource *srcbuf[4] = {};
    PCMMixerDataSource *md = nullptr; PCMMixer *mx = nullptr; FakePlayer *fp = nullptr;
    int16_t buf[4096];
    auto bits = [&](PCMMixerDataSource &m) { unsigned b = 0; for (unsigned s = 0; s < 4; ++s) for (unsigned i = 0; i < 2; ++i) if (src[s] && m.sources[i] == src[s]) b |= 1u << s; return b; };
    auto st = [&]() { P("%zx:%zx:%zx:%zx:%x:%x", vario->audible_count, vario->silence_count, vario->audible_remaining, vario->silence_remaining, vario->increment, vario->angle); };
    while (is >> op) {
      std::vector<std::string> a; { std::string t, tmp; std::istringstream ts(op); std::getline(ts, t, ':'); while (std::getline(ts, tmp, ':')) a.push_back(tmp); op = t; }
      auto arg = [&](size_t i) -> std::string { return i < a.size() ? a[i] : std::string(); };
      if (op == "tn") { tone = mk<ToneSynthesiser>((unsigned)X(arg(0))); P("-"); }
      else if (op == "tv") { tone->SetVolume((unsigned)X(arg(0))); P("-"); }
      else if (op == "tt") { tone->SetTone((unsigned)X(arg(0))); P("%x", tone->increment); }
      else if (op == "ts") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); tone->Synthesise(buf, n); PH(buf, n); P(" %x", tone->angle); }
      else if (op == "tz") { P("%x", tone->ToZero()); }
      else if (op == "tr") { tone->Restart(); P("%x", tone->angle); }
      else if (op == "tg") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); size_t c = tone->GetData(buf, n); P("%zx ", c); PH(buf, n); P(" %d", (int)tone->IsBigEndian()); }
      else if (op == "vn") { vario = mk<VarioSynthesiser>((unsigned)X(arg(0))); P("-"); }
      else if (op == "vv") { vario->SetVario(H(arg(0))); st(); }
      else if (op == "vs") { vario->SetSilence(); st(); }
      else if (op == "vd") { vario->SetDeadBand(X(arg(0)) != 0); P("-"); }
      else if (op == "vf") { vario->SetFrequencies((unsigned)X(arg(0)), (unsigned)X(arg(1)), (unsigned)X(arg(2))); P("-"); }
      else if (op == "vp") { vario->SetPeriods((unsigned)X(arg(0)), (unsigned)X(arg(1))); P("-"); }
      else if (op == "vr") { vario->SetDeadBandRange(H(arg(0)), H(arg(1))); P("%d:%d", vario->min_dead, vario->max_dead); }
      else if (op == "vl") { vario->SetVolume((unsigned)X(arg(0))); P("-"); }
      else if (op == "vy") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); vario->Synthesise(buf, n); PH(buf, n); P(" "); st(); }
      else if (op == "vg") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); size_t c = vario->GetData(buf, n); P("%zx ", c); PH(buf, n); P(" %d %u", (int)vario->IsBigEndian(), vario->GetSampleRate()); }
      else if (op == "ac") { P("%04x", (unsigned)(uint16_t)Clip((int32_t)(uint32_t)X(arg(0)))); }
      else if (op == "am" || op == "abm") {
        unsigned vol = (unsigned)X(arg(0)); auto d = hexs(arg(1)); auto s = hexs(arg(2)); size_t n = std::min(d.size(), s.size());
        if (op == "am") MixPCM(d.data(), s.data(), n, vol); else ByteSwapAndMixPCM(d.data(), s.data(), n, vol);
        PS(d.data(), d.size()); }
      else if (op == "al" || op == "abl") {
        unsigned vol = (unsigned)X(arg(0)); auto d = hexs(arg(1));
        if (op == "al") LowerVolume(d.data(), d.size(), vol); else ByteSwapAndLowerVolume(d.data(), d.size(), vol);
        PS(d.data(), d.size()); }
      else if (op == "au") {
        size_t ch = X(arg(0)); auto d = hexs(arg(1)); size_t nm = d.size(); d.resize(nm * ch + 8, 0x7777);
        UpmixMonoPCM(d.data(), nm, ch); PS(d.data(), d.size()); }
      else if (op == "sk") { unsigned id = X(arg(0)); auto *s = mk<ScriptSrc>(); s->be = X(arg(1)) != 0; s->sr = (unsigned)X(arg(2)); s->d = hexs(arg(3)); src[id] = s; P("-"); }
      else if (op == "st") { unsigned id = X(arg(0)); auto *t = mk<ToneSynthesiser>((unsigned)X(arg(1))); t->SetTone((unsigned)X(arg(2))); t->SetVolume((unsigned)X(arg(3))); src[id] = t; srctone[id] = t; P("-"); }
      else if (op == "sb") { unsigned id = X(arg(0)); auto *b = mk<PCMBufferDataSource>(); src[id] = b; srcbuf[id] = b; P("-"); }
      else if (op == "bd") { unsigned id = X(arg(0)); keep.push_back(hexs(arg(1))); auto &v = keep.back(); P("%u", srcbuf[id]->Add(PCMBufferDataSource::PCMData(v.data(), v.size()))); }
      else if (op == "bc") { srcbuf[X(arg(0))]->Clear(); P("-"); }
      else if (op == "gd") { unsigned id = X(arg(0)); size_t n = X(arg(1)); std::memset(buf, 0, sizeof buf); size_t c = src[id]->GetData(buf, n); P("%zx ", c); PH(buf, c); P(" %d %u", (int)src[id]->IsBigEndian(), src[id]->GetSampleRate()); }
      else if (op == "mn") { md = mk<PCMMixerDataSource>((unsigned)X(arg(0))); P("%x %d", md->vol_percent, (int)md->IsBigEndian()); }
      else if (op == "ma") { P("%d", (int)md->AddSource(*src[X(arg(0))])); }
      else if (op == "mr") { md->RemoveSource(*src[X(arg(0))]); P("-"); }
      else if (op == "mv") { md->SetVolume((unsigned)X(arg(0))); P("-"); }
      else if (op == "mg") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); size_t c = md->GetData(buf, n); P("%zx ", c); PH(buf, c); P(" %x %x", md->vol_percent, bits(*md)); }
      else if (op == "xn") { fp = mk<FakePlayer>(); mx = mk<PCMMixer>((unsigned)X(arg(0)), std::unique_ptr<PCMPlayer>(fp)); pcm_mixer = mx; P("%x", mx->mixer_data_source.vol_percent); }
      else if (op == "xp") { fp->res = X(arg(0)) != 0; P("-"); }
      else if (op == "xs") { unsigned id = X(arg(0)); bool r = mx->Start(*src[id]); P("%d %d %x", (int)r, fp->calls, bits(mx->mixer_data_source)); }
      else if (op == "xt") { mx->Stop(*src[X(arg(0))]); P("%x", bits(mx->mixer_data_source)); }
      else if (op == "xv") { mx->SetVolume((unsigned)X(arg(0))); P("%x", mx->mixer_data_source.vol_percent); }
      else if (op == "xl") { VolumeController vc; vc.SetVolume((unsigned)X(arg(0))); P("%x", mx->mixer_data_source.vol_percent); }
      else if (op == "xm") { P("%x %x", PCMMixer::GetMaxSafeVolume(), VolumeController::GetMaxValue()); }
      else if (op == "xg") { size_t n = X(arg(0)); std::memset(buf, 0, sizeof buf); size_t c = mx->mixer_data_source.GetData(buf, n); P("%zx ", c); PH(buf, c); P(" %x", bits(mx->mixer_data_source)); }
      else if (op == "se") {
        SoundSettings *s = mk<SoundSettings>(); std::memset((void *)s, 0, sizeof *s); s->SetDefaults();
        auto d = [](double x) { uint64_t u; std::memcpy(&u, &x, 8); return (unsigned long long)u; };
        P("%d %d %u %u | %d %u %d %u %u %u %u %u %llx %llx", s->sound_task_enabled, s->sound_modes_enabled, s->sound_deadband, s->master_volume,
          s->vario.enabled, s->vario.volume, s->vario.dead_band_enabled, s->vario.min_frequency, s->vario.zero_frequency, s->vario.max_frequency,
          s->vario.min_period_ms, s->vario.max_period_ms, d(s->vario.min_dead), d(s->vario.max_dead));
      }
      else { P("?"); }
      P(" ");
    }
    std::printf("%s\n", out.c_str());
  }
}
