#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DELTA_DIR="$ROOT/GEHIRN/areale/hippocampus/delta_mario"
ARCHIV_DIR="$ROOT/GEHIRN/areale/hippocampus/archiv_resets"
TS="$(date +%Y%m%d_%H%M%S)"

if [ ! -d "$DELTA_DIR" ]; then
  echo "Tresor-Ordner nicht gefunden: $DELTA_DIR"
  exit 1
fi

# 1. Laufende Mario-/Gehirn-Prozesse zuerst stoppen, damit beim Beenden nichts aus dem RAM ueberschrieben wird
pkill -f "medoid-gehirn|mario_welt.py" 2>/dev/null || true
sleep 0.3

# 2. Backup anlegen
mkdir -p "$ARCHIV_DIR"
BACKUP_PFAD="$ARCHIV_DIR/delta_mario_$TS"
cp -a "$DELTA_DIR" "$BACKUP_PFAD"
cp -f "$ROOT/GEHIRN/areale/broca/learned_lexicon.json" "$ROOT/GEHIRN/areale/broca/learned_lexicon_welten.json" "$BACKUP_PFAD/" 2>/dev/null || true
echo "1) Aktueller Stand gesichert unter: $BACKUP_PFAD"

# 3. Alle Gedaechtnis-Dateien sauber leeren/entfernen
: > "$DELTA_DIR/delta.idx"
: > "$DELTA_DIR/delta.keys"
: > "$DELTA_DIR/delta.future"
: > "$DELTA_DIR/delta.txt"
rm -f "$DELTA_DIR/delta-chat"/*
printf "{}\n" > "$ROOT/GEHIRN/areale/broca/learned_lexicon.json"
printf "{}\n" > "$ROOT/GEHIRN/areale/broca/learned_lexicon_welten.json"
rm -f "$DELTA_DIR/motor_sinn.dat" "$DELTA_DIR/hippo_sinn.dat" "$DELTA_DIR/basal_sinn.dat" "$DELTA_DIR/pfc_sinn.dat" "$DELTA_DIR/orts_karte.dat" "$DELTA_DIR/orts_karte_multi.dat"
cat << 'DAT' > "$DELTA_DIR/thalamus_sinn.dat"
unheil=0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
segen=0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
DAT

echo "2) Laufende Prozesse gestoppt & komplettes Gedaechtnis (Tresor, Klone, Karte, Thalamus) auf 0 gesetzt."
echo "3) Bereit fuer einen 100% sauberen Neustart: ./SYSTEM/welt/start_mario_medoid.sh"
