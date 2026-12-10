#!/bin/bash
# w26: instrumentierter Bau aller Treiber und Tests (ein einziger Build, gleiche Schalter)
cd /Volumes/Arbeit/bau/opensoar_rs_w26
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_TARGET_DIR=/Volumes/Arbeit/bau/tmp/tgt_w26/cov CARGO_BUILD_JOBS=2
export CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage"
export LLVM_PROFILE_FILE=/Volumes/Arbeit/bau/tmp/tgt_w26/bau_%p.profraw
nice -n 12 timeout 5400 cargo test --release --offline --workspace --no-run --message-format=json-render-diagnostics > /Volumes/Arbeit/bau/tmp/tgt_w26/bau_cov.json
echo "ENDE rc=$?"
