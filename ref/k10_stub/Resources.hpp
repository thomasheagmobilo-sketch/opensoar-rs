// k10: Resources.hpp-Ersatz fuer das ORIGINAL Look/AirspaceLook.cpp: die rec-Fassung (nur karte3-IDB_*) plus die
// Luftraum-Bilder mit ihren Nummern aus output/UNIX/include/MakeResource.hpp (ohne Bilddaten).
#pragma once
#include "../rec/Resources.hpp"
static constexpr ResourceId IDB_AIRSPACEI(119);
static constexpr ResourceId IDB_AIRSPACEI_HD(120);
static constexpr ResourceId IDB_AIRSPACEI_UHD(121);
#define IDB_AIRSPACEI_ALL IDB_AIRSPACEI, IDB_AIRSPACEI_HD, IDB_AIRSPACEI_UHD
