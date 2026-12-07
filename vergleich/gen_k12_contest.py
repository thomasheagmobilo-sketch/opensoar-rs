#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Modul k12_contest: Szenarien mit Wettbewerbslauf (siehe gen_k12_trace.py, MODE contest)
import os, sys
MODE = 'contest'
__file__ = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'gen_k12_trace.py')
exec(open(__file__).read())
