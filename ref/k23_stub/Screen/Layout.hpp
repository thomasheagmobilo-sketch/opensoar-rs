// k23-Pruefhilfe: Skalierung ist fuer die geprueften Update-Teile ohne Belang.
#pragma once
namespace Layout {
constexpr int FastScale(int x) noexcept { return x; }
constexpr unsigned FastScale(unsigned x) noexcept { return x; }
constexpr unsigned Scale(unsigned x) noexcept { return x; }
constexpr int Scale(int x) noexcept { return x; }
}
