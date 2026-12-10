// karte3: Ersatz fuer Resources.hpp: nur die benutzten IDB_*-Namen mit ihrer Nummer aus output/UNIX/include/MakeResource.hpp
// (ohne eingebettete Bilddaten, ohne Plattformunterschied).
#pragma once
#include "ResourceId.hpp"
static constexpr ResourceId IDB_TARGET(225);
static constexpr ResourceId IDB_TARGET_HD(226);
static constexpr ResourceId IDB_TARGET_UHD(227);
#define IDB_TARGET_ALL IDB_TARGET, IDB_TARGET_HD, IDB_TARGET_UHD
