// k25-Pruefhilfe
#pragma once
#include "Weather/Rasp/RaspStore.hpp"
extern RaspStore *k25_rasp;
namespace DataGlobals { inline const RaspStore *GetRasp() noexcept { return k25_rasp; } }
