// k23-Pruefhilfe: Panel-Lader des Frequenz-Browsers (nur Deklaration, Fenster werden nicht geprueft).
#pragma once
#include <memory>
class Widget;
std::unique_ptr<Widget> LoadFrequencyBrowserPanel(unsigned id) noexcept;
