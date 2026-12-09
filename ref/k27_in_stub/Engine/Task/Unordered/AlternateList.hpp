#pragma once
#include "Engine/Waypoint/Waypoint.hpp"
#include <vector>
struct AlternatePoint { const Waypoint *waypoint; };
using AlternateList = std::vector<AlternatePoint>;
