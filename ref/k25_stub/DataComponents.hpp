// k25-Pruefhilfe
#pragma once
#include "Waypoint/Waypoints.hpp"
#include "Engine/Airspace/Airspaces.hpp"
struct DataComponents { Airspaces *airspaces = nullptr; Waypoints *waypoints = nullptr; };
extern DataComponents *data_components;
