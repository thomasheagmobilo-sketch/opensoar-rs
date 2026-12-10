#!/usr/bin/env python3
# Generator k26_settings_kobo: gleiche Eingabe wie k26_settings (Plattform wird durch den Treiber gewaehlt)
import os, runpy, sys
sys.argv[0] = os.path.join(os.path.dirname(os.path.abspath(__file__)), "gen_k26_settings.py")
runpy.run_path(sys.argv[0], run_name="__main__")
