#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

RICHTUNG="${1:-mario2nca}"
MARIO_DIR="GEHIRN/areale/hippocampus/delta_mario"
MARIO_LEX="GEHIRN/areale/broca/learned_lexicon.json"
NCA_DIR="GEHIRN/areale/hippocampus/delta_nca_1"
NCA_LEX="$NCA_DIR/lexicon.json"

case "$RICHTUNG" in
  mario2nca)
    rm -rf "$NCA_DIR"
    cp -r "$MARIO_DIR" "$NCA_DIR"
    cp "$MARIO_LEX" "$NCA_LEX"
    echo "Transfer abgeschlossen: Mario-Gehirn -> NCA-Welt ($NCA_DIR)"
    ;;
  nca2mario)
    rm -rf "$MARIO_DIR"
    cp -r "$NCA_DIR" "$MARIO_DIR"
    [ -f "$NCA_LEX" ] && cp "$NCA_LEX" "$MARIO_LEX"
    rm -f "$MARIO_DIR/lexicon.json"
    echo "Transfer abgeschlossen: NCA-Welt -> Mario-Gehirn ($MARIO_DIR)"
    ;;
  *)
    echo "Nutzung: $0 [mario2nca|nca2mario]"
    exit 1
    ;;
esac
