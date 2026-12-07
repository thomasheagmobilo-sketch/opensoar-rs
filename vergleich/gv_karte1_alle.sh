#!/bin/bash
# Gegenversuche karte1: je Mutant Fehler einbauen, Treiber bauen, Vergleich messen, Patch ablegen, zuruecknehmen.
# Aufruf: gv_karte1_alle.sh [N]   (Ausgabe: Name -> Abweichungen; Patches in vergleich/mutanten/karte1/)
cd "$(dirname "$0")/.."; N=${1:-500}; export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
C=projection_core/src; MD=vergleich/mutanten/karte1; : > $MD/erwartung.txt
m() { name=$1; f=$2; old=$3; new=$4
  python3 - "$f" "$old" "$new" <<'PY' || { echo "$name: MUSTER FEHLT"; return; }
import sys
p,o,n=sys.argv[1:4]; s=open(p).read()
assert s.count(o)==1, f"{s.count(o)}x"
open(p,'w').write(s.replace(o,n))
PY
  git diff -- "$f" > $MD/$name.patch
  nice -n 8 cargo build -q --release --offline --bin drv_karte1_proj 2>&1 | grep -E "^error" -A5
  r=$(./vergleich/vergleich.sh karte1_proj $N 2>&1 | grep "SUMME" | tail -1)
  echo "$name -> $r"
  echo "$name karte1_proj rot" >> $MD/erwartung.txt
  git checkout -q -- "$f"; git apply --check $MD/$name.patch || echo "$name: Patch passt nicht"
}
m pixel_plus1 $C/projection.rs 'self.screen_origin.y.wrapping_add(p.y)' 'self.screen_origin.y.wrapping_add(p.y + 1)'
m achsen_vertauscht $C/projection.rs 'self.screen_origin.x.wrapping_sub(p.x),' 'self.screen_origin.x.wrapping_sub(p.y),'
m drehrichtung $C/projection.rs 'self.screen_rotation = FastIntegerRotation::from_angle(angle);' 'self.screen_rotation = FastIntegerRotation::from_angle(Angle::native(-angle.native_value()));'
m rundung_abschneiden $C/projection.rs 'uround(self.scale * x)' '(self.scale * x) as u32'
m grenze_gleich $C/map_window_projection.rs 'return i - (desired_scale < (' 'return i - (desired_scale <= ('
m div_gleitkomma $C/window_projection.rs '(self.get_min_screen_distance() / 8) as i32' '(self.get_min_screen_distance() as f64 / 8.0).round() as i32'
m breitenklemme $C/projection.rs 'Angle::degrees(80.0)' 'Angle::degrees(79.0)'
m vergleich_kleiner $C/compare_projection.rs '&other.corners.top_right, self.latitude_cos) <= self.max_delta' '&other.corners.top_right, self.latitude_cos) < self.max_delta'
m mitte_schiebung $C/dim.rs $'get_center(&self) -> PixelPoint {\n        PixelPoint {\n            x: self.left.wrapping_add(self.right) / 2,' $'get_center(&self) -> PixelPoint {\n        PixelPoint {\n            x: self.left.wrapping_add(self.right) >> 1,'
m sichtbar_rand $C/window_projection.rs 'self.get_screen_rect().contains_point(*p)' 'self.get_screen_rect().contains_point(PixelPoint::new(p.x, p.y - 1))'
