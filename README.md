

# Medoid NCA — 2×(32×32) Zellautomaten-Gehirn & Bio-NCA Symbiose-Welt

Ein zustandsbasiertes, neuromorphes Gehirnmodell in **Rust** 
(`no_std`-kompatibler Kern) mit **Null-JSON-Binär-IPC** 
(`5.208 B -> 208 B` bei 30 Hz) und zwei vollständig getrennten Welten.

## Zell- & Areal-Architektur

```text
  [ SPIELWELT (Mario 32 Stages  OR  Bio-NCA & SNN 32 Welten) ]
         │                                               ▲
         ▼  5.208 Bytes / Takt (30 Hz Binär-IPC)         │  208 Bytes / Takt
  ┌──────────────────────────────────────────────────────┴───────────────────┐
  │ 1. SINNE & THALAMUS (Binokulare Fovea 5×32×32 + 4 Kortikale Kolumnen)    │
  │    • 32 NCA-Räume (32.768 Zellen) · 1.024-Bit Gedanken-Hologramm         │
  └────────────────────────────────────┬─────────────────────────────────────┘
         ┌─────────────────────────────┼─────────────────────────────┐
         ▼                             ▼                             ▼
  ┌─────────────────────┐   ┌─────────────────────┐   ┌─────────────────────┐
  │ 2. PRÄFRONTAL (PFC) │   │ 3. BASALGANGLIEN    │   │ 4. HIPPOCAMPUS      │
  │    • 36 Lisp-Klone  │   │    • 16 Chemotaxis- │   │    • 32 Resonanz-   │
  │    • Zeit-Sequenzen │   │      Klone          │   │      Bänke (Klon)   │
  │                     │   │    • 4×256-Bit Echo │   │    • 1.024-Bit      │
  └──────────┬──────────┘   └──────────┬──────────┘   └──────────┬──────────┘
             └─────────────────────────┼─────────────────────────┘
                                       ▼
  ┌──────────────────────────────────────────────────────────────────────────┐
  │ 5. NERVEN-BUS (6 Spuren) & BROCA-SKELETT (32 Anker)                      │
  └────────────────────────────────────┬─────────────────────────────────────┘
                                       ▼
  ┌──────────────────────────────────────────────────────────────────────────┐
  │ 6. MOTORISCHER KORTEX (2 × 32 × 32 = 2.048 Kern-Zellen + 32 Forth-Klone) │
  └──────────────────────────────────────────────────────────────────────────┘

cat << 'EOF' > ~/Schreibtisch/DAS_PROJEKT/Medoid/README.md
# Medoid NCA — 2×(32×32) Zellautomaten-Gehirn & Bio-NCA Symbiose-Welt

Zustandsbasiertes, neuromorphes Gehirnmodell in **Rust** (`no_std`-kompatibler Kern)
mit **Null-JSON-Binär-IPC** (`5.208 B -> 208 B` bei 30 Hz) und zwei getrennten Welten:
1. **Super Mario Bros. Organismus (`./SYSTEM/welt/start_mario_medoid.sh`)
** — 32 Stages inkl. `--mp4`-Videoaufnahme.
2. **Reine Bio-NCA & SNN Symbiose-Welt (`./SYSTEM/welt/start_nca_mario.sh`)
** — 100 % lizenzfreie 32-Welten-Simulation (`1-1` bis `8-4`)
mit 4-Band-Gedanken-Hologramm (`1.024 Bit`).


## Live-Demo (Medoid in Super Mario Bros. — 32 Random Stages)

https://github.com/FCto9Lm/medoid-band1-2/raw/main/demo.mp4

## Schnellstart
```bash
python3 -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt
./SYSTEM/welt/start_mario_medoid.sh
./SYSTEM/welt/start_nca_mario.sh
