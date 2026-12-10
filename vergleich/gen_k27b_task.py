#!/usr/bin/env python3
# Eingaben fuer drv_k27b_task (k27b_gen.py)
import sys
from k27b_gen import lauf
lauf(['ArmAdvance', 'Calculator', 'GotoLookup', 'MacCready', 'AdjustWaypoint', 'AbortTask', 'TaskLoad', 'TaskSave', 'TaskTransition', 'ResetTask'], int(sys.argv[1]) if len(sys.argv) > 1 else 2000)
