#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

PIDS=()
cleanup() {
    for p in "${PIDS[@]}"; do kill "$p" 2>/dev/null || true; done
    rm -f /tmp/medoid_1.sock /tmp/medoid_2.sock /tmp/medoid_3.sock
}
trap cleanup EXIT

cargo build --release --manifest-path GEHIRN/Cargo.toml -p medoid-gehirn
for i in 1; do
    mkdir -p "GEHIRN/areale/hippocampus/delta_nca_$i"
    MEDOID_SOCKET="/tmp/medoid_${i}.sock" \
    MEDOID_SAVE_DIR="GEHIRN/areale/hippocampus/delta_nca_${i}" \
    MEDOID_LEXICON="GEHIRN/areale/hippocampus/delta_nca_${i}/lexicon.json" \
    ./target/release/medoid-gehirn &
    PIDS+=($!)
done

sleep 1.2
"$ROOT/.venv/bin/python" SYSTEM/welt/nca_mario_welt.py
