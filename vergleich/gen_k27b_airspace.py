#!/usr/bin/env python3
# Eingaben fuer drv_k27b_airspace (k27b_gen.py)
import sys
from k27b_gen import lauf
lauf(['AirSpace', 'ClearAirspaceWarnings', 'NearestAirspaceDetails'], int(sys.argv[1]) if len(sys.argv) > 1 else 2000)
