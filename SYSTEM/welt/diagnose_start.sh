#!/usr/bin/env bash
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

LOG_DIR="$ROOT/SYSTEM/welt/logs"
mkdir -p "$LOG_DIR"
STAMP="$(date +%Y%m%d_%H%M%S)"
GEHIRN_LOG="$LOG_DIR/diag_gehirn_${STAMP}.log"
WELT_LOG="$LOG_DIR/diag_welt_${STAMP}.log"
GESAMT_LOG="$LOG_DIR/diag_gesamt_${STAMP}.log"

exec > >(tee -a "$GESAMT_LOG") 2>&1

echo "=== DIAGNOSE-START ($STAMP) ==="
echo "Projektpfad: $ROOT"

# Alte Restprozesse & alten Socket bereinigen
pkill -f "medoid-gehirn" 2>/dev/null || true
pkill -f "mario_welt.py" 2>/dev/null || true
rm -f /tmp/medoid_mario.sock
sleep 0.3

# Passendes Python aus aktiver Umgebung oder venv ermitteln
PY_BIN="python3"
for cand in "$ROOT/.venv/bin/python" "$ROOT/venv/bin/python" "$HOME/miniconda3/bin/python" "$HOME/anaconda3/bin/python"; do
    if [ -x "$cand" ]; then
        PY_BIN="$cand"
        break
    fi
done
echo "Verwendetes Python: $PY_BIN ($($PY_BIN --version 2>&1))"

# Gehirn-Binary suchen
GEHIRN_BIN=""
for cand in "$ROOT/target/release/medoid-gehirn" "$ROOT/GEHIRN/target/release/medoid-gehirn"; do
    if [ -x "$cand" ]; then
        GEHIRN_BIN="$cand"
        break
    fi
done

if [ -z "$GEHIRN_BIN" ]; then
    echo "[FEHLER] Keine kompilierte Binary 'medoid-gehirn' gefunden!"
    exit 1
fi

echo "Starte Gehirn: $GEHIRN_BIN -> $GEHIRN_LOG"
RUST_BACKTRACE=1 "$GEHIRN_BIN" > "$GEHIRN_LOG" 2>&1 &
GEHIRN_PID=$!

# Kurz auf Socket warten
for i in $(seq 1 30); do
    [ -S /tmp/medoid_mario.sock ] && break
    if ! kill -0 "$GEHIRN_PID" 2>/dev/null; then
        echo "[CRASH] Gehirn-Prozess ist sofort abgestuerzt!"
        cat "$GEHIRN_LOG"
        exit 1
    fi
    sleep 0.1
done

echo "Starte Mario-Welt: $PY_BIN SYSTEM/welt/mario_welt.py --lauf -> $WELT_LOG"
PYTHONFAULTHANDLER=1 "$PY_BIN" -u SYSTEM/welt/mario_welt.py --lauf > "$WELT_LOG" 2>&1
WELT_EXIT=$?

sleep 0.3
if kill -0 "$GEHIRN_PID" 2>/dev/null; then
    GEHIRN_STATUS="laeuft noch (wird sauber beendet)"
    kill -INT "$GEHIRN_PID" 2>/dev/null || true
    wait "$GEHIRN_PID" 2>/dev/null || true
    GEHIRN_EXIT=$?
else
    wait "$GEHIRN_PID" 2>/dev/null || true
    GEHIRN_EXIT=$?
    GEHIRN_STATUS="bereits beendet!"
fi

echo ""
echo "=== ERGEBNIS ==="
echo "Mario-Welt Exit-Code : $WELT_EXIT"
echo "Gehirn-Status        : $GEHIRN_STATUS (Exit-Code: $GEHIRN_EXIT)"
echo "Logs gespeichert in  : $GESAMT_LOG"
echo ""
echo "--- LETZTE 30 ZEILEN MARIO-WELT ($WELT_LOG) ---"
tail -n 30 "$WELT_LOG"
echo ""
echo "--- LETZTE 30 ZEILEN GEHIRN ($GEHIRN_LOG) ---"
tail -n 30 "$GEHIRN_LOG"
