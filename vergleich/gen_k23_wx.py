#!/usr/bin/env python3
# Generator k23_wx: InfoBoxes/Content/Weather.cpp. Aufruf: gen_k23_wx.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["hum", "temp", "fctemp", "wspd", "wbrg", "iwspd", "iwbrg", "hwind", "hwinds", "warrow"]

def make(r):
    fn = r.choice(FNS)
    def av(): return r.choice([0, 1, 1, 1])
    def norm():                      # Windbetrag m/s (Puffer im Original 16 Zeichen: Betrag klein genug halten)
        return r.choice([0.0, -0.0, 0.1, 0.5, 1.0, 5.0, 10.0, 13.8889, 27.7, 55.5, 0.1388, 0.2777, 1e-9, abs(num(r, 100.0, neg=False)), r.uniform(0, 100), 1e5])
    def brg():
        return r.choice([0.0, 90.0, 180.0, 270.0, 359.0, 359.5, 359.9, 360.0, -0.4, -0.5, -45.0, 0.49, 0.5, 0.51, 1e3, -1e3, r.uniform(-400, 400)])
    def sp():
        return r.choice([-10.0, 0.0, 0.5, 5.0, 27.7, 40.0, abs(num(r, 100.0)), r.uniform(0, 80)])
    def kelvin():
        return r.choice([0.0, 273.15, 273.65, 274.15, 288.15, 300.0, 233.15, 1e3, 0.05, 0.5, 0.95, num(r, 400.0), r.uniform(200, 330)])
    p = []
    if fn == "hum":
        p = [("hum_av", ("b", av())), ("hum", ("d", r.choice([0.0, -0.0, 0.5, 0.99, 1.0, 49.5, 50.0, 99.9, 100.0, 100.5, -5.5, 1e3, 2e9, -2e9, num(r, 120.0), r.uniform(0, 100)])))]
    elif fn == "temp":
        p = [("temp_av", ("b", av())), ("temp", ("d", kelvin()))]
    elif fn == "fctemp":
        p = [("fc_temp", ("d", kelvin()))]
    elif fn in ("wspd", "wbrg", "warrow"):
        p = [("wind_av", ("b", av())), ("wind_n", ("d", norm())), ("wind_b", ("d", brg())), ("hd_av", ("b", av()))]
    elif fn in ("iwspd", "iwbrg"):
        p = [("iw_av", ("b", av())), ("iw_n", ("d", norm())), ("iw_b", ("d", brg()))]
    elif fn == "hwind":
        p = [("hw_av", ("b", av())), ("hw", ("d", r.choice([0.0, -0.0, 0.1, -0.1, 0.5, -0.5, 1.0, -1.0, 13.8889, -13.8889, num(r, 60.0), r.uniform(-60, 60)])))]
    elif fn == "hwinds":
        p = [("gs_av", ("b", av())), ("as_av", ("b", av())), ("gs", ("d", sp())), ("tas", ("d", sp()))]
    return fn, p

main_loop(int(sys.argv[1]), 231, make)
