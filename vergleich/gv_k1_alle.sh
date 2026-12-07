#!/bin/bash
# Sechs Pflicht-Gegenversuche k1: je zuerst N=200, nur gruene mit 2000 nachfahren. Sequentiell (ein Bau zur Zeit).
cd "$(dirname "$0")/.."
G=./vergleich/gegenversuch.sh; C=computer/src
run() { n="$1"; shift; echo "### $n"; r=$($G "$@" 200 2>&1); echo "$r"
  if ! echo "$r" | grep -q "SUMME Abweichungen: [1-9]"; then echo "--- gruen bei 200, fahre 2000"; $G "$@" 2000 2>&1; fi; }
run EKF-Update $C/wind/wind_ekf.rs 'self.x[2] += kk[2] * error;' 'self.x[2] += kk[2] * error * 1.0000001f32;' k1_wind drv_k1_wind
run CirclingWind $C/wind/circling_wind.rs 'if mag > 1.0 {' 'if mag > 1.5 {' k1_wind drv_k1_wind
run MeasurementList $C/wind/measurement_list.rs 'm.quality.min(5) * REL_FACTOR_QUALITY / 5' 'm.quality.min(4) * REL_FACTOR_QUALITY / 5' k1_wind drv_k1_wind
run ThermalLocator $C/thermal_locator.rs 'let s = 1.0 / acc;' 'let s = 1.0 / (acc * (1.0 + f64::EPSILON));' k1_flug drv_k1_flug
run Turnrate-Schwelle $C/circling_computer.rs '.absolute() >= min_turn_rate()' '.absolute() > min_turn_rate()' k1_flug drv_k1_flug
run GlideRatio-Mittel $C/glide_ratio_calculator.rs 'let mut eff = self.totaldistance as f64 / altdiff as f64;' 'let mut eff = self.totaldistance as f64 / (altdiff as f64 + 1.0);' k1_filter drv_k1_filter
echo FERTIG
