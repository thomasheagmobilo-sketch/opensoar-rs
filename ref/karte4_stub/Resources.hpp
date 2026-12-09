// karte4 (Kopie von ref/rec/Resources.hpp + MAPSCALE): Ersatz fuer Resources.hpp: nur die benutzten IDB_*-Namen mit ihrer Nummer aus output/UNIX/include/MakeResource.hpp
// (ohne eingebettete Bilddaten, ohne Plattformunterschied).
#pragma once
#include "ResourceId.hpp"
static constexpr ResourceId IDB_TARGET(225);
static constexpr ResourceId IDB_TARGET_HD(226);
static constexpr ResourceId IDB_TARGET_UHD(227);
#define IDB_TARGET_ALL IDB_TARGET, IDB_TARGET_HD, IDB_TARGET_UHD
// karte4: Kartenmassstab-Pfeile (Nummern aus output/UNIX/include/MakeResource.hpp)
static constexpr ResourceId IDB_MAPSCALE_LEFT(181);
static constexpr ResourceId IDB_MAPSCALE_LEFT_HD(182);
static constexpr ResourceId IDB_MAPSCALE_LEFT_UHD(183);
#define IDB_MAPSCALE_LEFT_ALL IDB_MAPSCALE_LEFT, IDB_MAPSCALE_LEFT_HD, IDB_MAPSCALE_LEFT_UHD
static constexpr ResourceId IDB_MAPSCALE_RIGHT(184);
static constexpr ResourceId IDB_MAPSCALE_RIGHT_HD(185);
static constexpr ResourceId IDB_MAPSCALE_RIGHT_UHD(186);
#define IDB_MAPSCALE_RIGHT_ALL IDB_MAPSCALE_RIGHT, IDB_MAPSCALE_RIGHT_HD, IDB_MAPSCALE_RIGHT_UHD
