// k23-Pruefhilfe: Panel-Lader wird nicht geprueft (nur Verweis in atc_infobox_panels).
#pragma once
#include <memory>
class Widget;
inline std::unique_ptr<Widget> LoadATCReferencePanel(unsigned) { return nullptr; }
