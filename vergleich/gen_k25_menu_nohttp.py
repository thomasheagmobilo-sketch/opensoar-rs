#!/usr/bin/env python3
# Generator k25_menu_nohttp: wie gen_k25_menu.py (Zweig CheckNet ohne HAVE_HTTP), eigener Standard-Seed.
import os, runpy, sys
if len(sys.argv) < 3: sys.argv.append("26")
runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gen_k25_menu.py"), run_name="__main__")
