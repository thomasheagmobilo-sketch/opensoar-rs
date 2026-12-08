#!/usr/bin/env python3
# Generator k23_othernb: Batterie-Zeilen fuer Other.cpp ohne HAVE_BATTERY. Aufruf: gen_k23_othernb.py <n> [seed]
import os, sys
sys.argv = [sys.argv[0], sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "239", "nb"]
exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gen_k23_other.py")).read(), "gen_k23_other.py", "exec"))
