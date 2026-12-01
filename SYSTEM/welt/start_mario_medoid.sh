#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

PY="$ROOT/.venv/bin/python3"
GEHIRN_BIN="$ROOT/target/release/medoid-gehirn"
WELT_PY="$ROOT/SYSTEM/welt/mario_welt.py"
LOG_DIR="$ROOT/SYSTEM/welt/logs"
mkdir -p "$LOG_DIR"

ZEITSTEMPEL="$(date +%Y%m%d_%H%M%S)"
GESAMT_TXT="$LOG_DIR/mario_${ZEITSTEMPEL}.txt"
MP4_ARGS=()
SEK_ARGS=()

for arg in "$@"; do
  if [[ "$arg" == "--mp4" ]]; then
    MP4_DATEI="$ROOT/SYSTEM/welt/aufnahmen/mario_${ZEITSTEMPEL}.mp4"
    MP4_ARGS=(--mp4 "$MP4_DATEI")
    echo "Videoaufnahme aktiv -> $MP4_DATEI"
  elif [[ "$arg" =~ ^[0-9]+$ ]]; then
    SEK_ARGS=(--sekunden "$arg")
    echo "Laufzeit begrenzt auf ${arg} Sekunden"
  fi
done

echo "Text-Log aktiv -> $GESAMT_TXT"
cargo build --release --offline -p medoid-gehirn

RUST_BACKTRACE=1 stdbuf -oL "$GEHIRN_BIN" 2>&1 | tee "$LOG_DIR/gehirn.log" >> "$GESAMT_TXT" &
GEHIRN_PID=$!

cleanup() {
  echo "--- Diagnose-Zusammenfassung ---" | tee -a "$GESAMT_TXT"
  if kill -0 "$GEHIRN_PID" 2>/dev/null; then
    echo "Gehirn-Prozess lief noch (PID $GEHIRN_PID) -> wird jetzt beendet." | tee -a "$GESAMT_TXT"
    kill "$GEHIRN_PID" 2>/dev/null || true
  else
    wait "$GEHIRN_PID" || echo "WARNUNG: Gehirn-Prozess war bereits beendet (Exit-Code $?)!" | tee -a "$GESAMT_TXT"
  fi
  tail -n 25 "$LOG_DIR/gehirn.log" | tee -a "$GESAMT_TXT" || true
  echo "Vollstaendiges Log gespeichert unter: $GESAMT_TXT"
}
trap cleanup EXIT

sleep 2
"$PY" -u "$WELT_PY" --lauf "${MP4_ARGS[@]}" "${SEK_ARGS[@]}" 2>&1 | tee "$LOG_DIR/welt.log" | tee -a "$GESAMT_TXT"
