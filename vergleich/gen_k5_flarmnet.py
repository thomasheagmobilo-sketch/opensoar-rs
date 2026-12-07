#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Modul k5_flarmnet: FlarmNet-Datei laden + Nachschlagen (gleicher Treiber wie k5_flarm, anderer Szenarienmix).
import sys, os
sys.argv = [sys.argv[0], sys.argv[1] if len(sys.argv) > 1 else "2000", "flarmnet"]
exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gen_k5_flarm.py")).read(), "gen_k5_flarm.py", "exec"))
