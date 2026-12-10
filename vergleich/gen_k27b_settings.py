#!/usr/bin/env python3
# Eingaben fuer drv_k27b_settings (k27b_gen.py)
import sys
from k27b_gen import lauf
lauf(['Sounds', 'SnailTrail', 'TerrainTopology', 'TerrainTopography', 'AudioDeadband', 'Bugs', 'Ballast', 'ProfileLoad', 'ProfileSave', 'AdjustForecastTemperature', 'DeclutterLabels', 'AirspaceDisplayMode', 'OrientationCruise', 'OrientationCircling'], int(sys.argv[1]) if len(sys.argv) > 1 else 2000)
