#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
python3 - "$ROOT" "${1:-mario}" << 'PY'
import json, os, struct, sys
from pathlib import Path

USE_COLOR = sys.stdout.isatty() and not os.environ.get("NO_COLOR")
def c(code, txt): return f"\033[{code}m{txt}\033[0m" if USE_COLOR else str(txt)
BOLD, DIM, CYAN, MAG, GRN, YEL, RED, BLU = "1", "2", "36", "35", "32", "33", "31", "34"

def bar(pct, width=12, col=CYAN):
    pct = max(0.0, min(100.0, pct))
    fill = int(round((pct / 100.0) * width))
    return c(col, "█" * fill) + c(DIM, "░" * (width - fill))

def box_header(title, subtitle=""):
    w = 96
    print(f"\n{c(CYAN, '╔' + '═' * (w - 2) + '╗')}")
    left = f"  {c(BOLD, title)}"
    right = f"{c(DIM, subtitle)}  " if subtitle else ""
    raw_len = 2 + len(title) + (len(subtitle) + 2 if subtitle else 0)
    pad = max(1, w - 2 - raw_len)
    print(f"{c(CYAN, '║')}{left}{' ' * pad}{right}{c(CYAN, '║')}")
    print(f"{c(CYAN, '╚' + '═' * (w - 2) + '╝')}")

FORTH_OPS = {
    0x1: "FRONT?", 0x2: "PIT?", 0x3: "ENEMY?", 0x4: "GND?",
    0x5: "DUP", 0x6: ">0", 0x7: "AND", 0x8: "NOT",
    0x9: "?VORN", 0xA: "?SPRG", 0xB: "?SPRT", 0xC: "?DUCK",
    0xD: "?ZUR", 0xE: "CLR", 0xF: "HALT",
}
def disasm_forth(hex_s):
    try:
        val = int(hex_s, 16)
    except Exception:
        return "-"
    ops = []
    for pc in range(16):
        nib = (val >> (pc * 4)) & 0x0F
        if nib == 0: continue
        ops.append(FORTH_OPS.get(nib, "?"))
        if nib == 0xF: break
    return " ".join(ops) if ops else "NOP"

modus = sys.argv.pop()
root_p = Path(sys.argv.pop())
d = root_p / ("GEHIRN/areale/hippocampus/delta_nca_1" if modus == "nca" else "GEHIRN/areale/hippocampus/delta_mario")
print(c(BOLD + CYAN, "\n  🧠  M E D O I D   N C A   —   G E H I R N - T E L E M E T R I E   &   S T A T U S  [{modus.upper()}]"))
print(c(DIM, "  2-Bit Zellautomaten  ·  8-Byte Forth-VM  ·  Medoid-Lisp (SExpr)  ·  Brainfuck-Areal-Bus"))

# --- 1. THALAMUS ---
box_header("1. SINNE & THALAMUS", "4 Kolumnen · 32 NCA-Räume · Welten-Klone")
th_pfad = d / "thalamus_sinn.dat"
if th_pfad.exists():
    th_lines = th_pfad.read_text().splitlines()
    welten = [z for z in th_lines if z.startswith("welt=")]
    if welten:
        tot_w = max(1, sum(int(w.split("|")[1]) for w in welten))
        for w in welten:
            _, rest = w.split("=", 1)
            idx_s, t_s, _, u_s, s_s = rest.split("|")
            t_i = int(t_s); pct = 100.0 * t_i / tot_w
            print(f"  {c(BOLD, f'Welt #{int(idx_s)+1}')}  {bar(pct, 14, CYAN)} {pct:5.1f}% ({t_i:6d} Takte) │ {c(RED, 'Unheil')}=[{u_s}] │ {c(YEL, 'Segen')}=[{s_s}]")
else:
    print(c(DIM, "  (Noch keine thalamus_sinn.dat vorhanden)"))

# --- 2. PRAEFRONTALER KORTEX ---
pfc_pfad = d / "pfc_sinn.dat"
if pfc_pfad.exists():
    pfc_lines = pfc_pfad.read_text().splitlines()
    klon_zeilen = [z for z in pfc_lines if z.startswith("pfc_klon=")]
    orts_wege = [z for z in pfc_lines if z.startswith("orts_weg=")]
    spez = max(0, len(klon_zeilen) - 11)
    box_header("2. PRÄFRONTALER KORTEX (LISP-KOPFKINO)", f"{len(klon_zeilen)}/36 Klone ({spez} Spezialisten) · {len(orts_wege)} Orts-Wege")
    for z in klon_zeilen:
        teile_p = z.split("=", 1).pop().split("|")
        nr_s, kette_s, _, _, nutz_s, erf_s, tad_s, rolle_s = teile_p[:8]
        lisp_s = teile_p.__getitem__(8).strip() if len(teile_p) > 8 else ""
        nutz_i, erf_i, tad_i = int(nutz_s), int(erf_s), int(tad_s)
        q = (erf_i * 100.0 / max(1, erf_i + tad_i)) if (erf_i + tad_i) > 0 else 0.0
        r = rolle_s.strip()
        mark = c(GRN, "▶") if r == "AKTIV" else (c(YEL, "+") if r == "KOMBI" else " ")
        tag = c(MAG, "SPEZ") if int(nr_s) > 11 else c(DIM, "BAS ")
        q_col = GRN if q >= 60 else (YEL if q >= 30 else RED)
        lisp_txt = f" │ {c(CYAN, lisp_s)}" if lisp_s else ""
        print(f"  {mark} #{nr_s:>2} [{tag}] {kette_s:<24} │ {bar(q, 8, q_col)} {q:3.0f}% ({erf_i:>2}/{tad_i:<2}) │ N={nutz_i:>3}{lisp_txt}")

# --- 3. BASALGANGLIEN ---
box_header("3. BASALGANGLIEN", "Chemotaxis · Vitalwächter · 4×256-Bit Echokammer")
basal_pfad = d / "basal_sinn.dat"
if basal_pfad.exists():
    for z in basal_pfad.read_text().splitlines():
        if z.startswith("basal_klon="):
            _, rest = z.split("=", 1)
            nr_s, nutz_s, erf_s, tad_s, akt_s = rest.split("|")[:5]
            nutz_i, erf_i, tad_i = int(nutz_s), int(erf_s), int(tad_s)
            q = (erf_i * 100.0 / max(1, erf_i + tad_i)) if (erf_i + tad_i) > 0 else 0.0
            mark = c(GRN, "▶") if akt_s.strip() == "1" else " "
            q_col = GRN if q >= 75 else (YEL if q >= 50 else RED)
            print(f"  {mark} {c(BOLD, f'Basal-Klon #{nr_s}')} │ Takte={nutz_i:6d} │ {bar(q, 14, q_col)} {q:4.0f}% (Erf={erf_i:3d} / Tad={tad_i:3d})")

# --- 4. MOTORISCHER KORTEX ---
box_header("4. MOTORISCHER KORTEX (8-BYTE FORTH-VM)", "32 Klone · Ebenen: [LAUF] [SPRG] [HALT] · Nibble-Mutation")
klone = list()
motor_pfad = d / "motor_sinn.dat"
if motor_pfad.exists():
    for z in motor_pfad.read_text().splitlines():
        if z.startswith("klon="):
            teile = z.split("=", 1).pop().split("|")
            sig, bil, n = teile.pop(0), teile.pop(0), teile.pop(0)
            boten_s = teile.pop(0) if teile else "100,100,100,100"
            erf = int(teile.pop(0)) if teile else 0
            vis_s = teile.pop(0) if teile else "0,0,0,0"
            forth_hex = teile.pop(0).strip() if teile else "-"
            b_list = [int(x) for x in boten_s.split(",")]
            b_txt = f"D:{b_list.pop(0):3d} A:{b_list.pop(0):3d} N:{b_list.pop(0):3d} S:{b_list.pop(0):3d}"
            v_list = [int(x) for x in vis_s.split(",")]
            while len(v_list) < 4: v_list.append(0)
            v_max = max(v_list)
            if v_max > 0:
                namen = ("LOCH", "ROHR", "GEGN", "HIMM")
                fokus_txt = f"{namen.__getitem__(v_list.index(v_max))}({v_list.__getitem__(0)}/{v_list.__getitem__(1)}/{v_list.__getitem__(2)}/{v_list.__getitem__(3)})"
            else:
                fokus_txt = "FREI(0/0/0/0)"
            bv = [int(x) for x in bil.split(",")]
            horiz = max(bv.__getitem__(0), bv.__getitem__(1))
            ebene = "SPRG" if (bv.__getitem__(2) > horiz + 1 and bv.__getitem__(2) > bv.__getitem__(3)) else ("HALT" if (bv.__getitem__(3) > horiz + 1 and bv.__getitem__(3) >= bv.__getitem__(2)) else "LAUF")
            n_i = int(n); q = (erf * 1000.0 / n_i) if n_i > 0 else 0.0
            klone.append((n_i, erf, q, bil, b_txt, fokus_txt, ebene, forth_hex, len(klone) + 1))

tot = max(1, sum(k.__getitem__(0) for k in klone))
top_nr = max((k for k in klone if k.__getitem__(0) >= 300 and k.__getitem__(1) > 0), key=lambda k: k.__getitem__(2), default=(0,0,0,'','','','','',-1)).__getitem__(8)
for n, erf, q, bil, b_txt, fokus_txt, ebene, forth_hex, nr in sorted(klone, reverse=True):
    stern = c(YEL, "★") if nr == top_nr else " "
    eb_col = GRN if ebene == "LAUF" else (CYAN if ebene == "SPRG" else MAG)
    pct = 100.0 * n / tot
    f_asm = disasm_forth(forth_hex)
    print(f"  {stern} #{nr:<2} [{c(eb_col, ebene)}] {bar(pct, 8, eb_col)} {pct:4.1f}% ({n:4d}t) │ Erf={erf:3d} ({q:5.1f}/1k) │ {fokus_txt:<16} │ {c(CYAN, f_asm)}")

# --- 5. HIPPOCAMPUS-TRESOR ---
texte = (d / "delta.txt").read_text(errors="replace").splitlines()
idx_b = (d / "delta.idx").read_bytes()
key_b = (d / "delta.keys").read_bytes()
anz = min(len(texte), len(idx_b) // 16, len(key_b) // 128)
eintraege = list()
for i in range(anz):
    h, f = struct.unpack_from("BB", idx_b, i * 16 + 11)
    bits = sum(b.bit_count() for b in key_b[i * 128 : (i + 1) * 128])
    eintraege.append((h, f, bits, i, texte.__getitem__(i)))

box_header("5. HIPPOCAMPUS-TRESOR", f"{anz} verankerte 1.024-Bit Episoden · Append-Only")
print(c(GRN + BOLD, "  ── Top 8 Erfolgs-Muster ──────────────────────────────────────────────────────────────────────"))
for h, f, bits, i, t in sorted(eintraege, key=lambda x: (-x.__getitem__(0), x.__getitem__(1)))[:8]:
    print(f"  {c(DIM, f'#{i:04d}')} │ {c(GRN, f'hits={h:2d}')} {c(DIM, f'fails={f:2d}')} │ {bits:3d}/1024b │ {t}")
print(c(RED + BOLD, "  ── Top 6 Gefahren-Warnungen ──────────────────────────────────────────────────────────────────"))
for h, f, bits, i, t in sorted(eintraege, key=lambda x: (-x.__getitem__(1), x.__getitem__(0)))[:6]:
    if f > h:
        print(f"  {c(DIM, f'#{i:04d}')} │ {c(DIM, f'hits={h:2d}')} {c(RED, f'fails={f:2d}')} │ {bits:3d}/1024b │ {t}")

# --- 5b. BROCA-HANDLUNGSKETTEN ---
box_header("6. BROCA-AREAL (SYMBOL-LEXIKON)", "32 Skelett-Anker · Hebbian-Ketten · Welten-Speicher")
lex_pfad = (d / "lexicon.json") if modus == "nca" else (root_p / "GEHIRN/areale/broca/learned_lexicon.json")
if lex_pfad.exists():
    ketten = json.loads(lex_pfad.read_text()).get("ketten", {})
    for k_name, info in sorted(ketten.items(), key=lambda x: (-x.__getitem__(1).get("evidence", 0), -x.__getitem__(1).get("erfolge", 0)))[:6]:
        ev, erf = info.get("evidence", 0), info.get("erfolge", 0)
        print(f"  {c(CYAN, f'{k_name:<34}')} │ Ev={c(GRN, f'{ev:2d}')} │ Erf={c(BOLD, f'{erf:3d}')} │ Anker={c(DIM, info.get('anker_tag', ''))}")

# --- 6. KOGNITIVE LANDKARTE ---
box_header("7. KOGNITIVE LANDKARTE", "Orts-Sektoren (1 Zeichen = 16 px) · X=Schmerz $=Segen #=Wand")
karte_pfad = d / "orts_karte.dat"
if karte_pfad.exists() and karte_pfad.stat().st_size > 0:
    zellen = dict(); max_sx = 0
    for z in karte_pfad.read_text().splitlines():
        if z.startswith("ort="):
            koord, werte = z.split("=", 1).pop().split("|")
            sx, sy = (int(v) for v in koord.split(","))
            b, sch, seg, w = (int(v) for v in werte.split(","))
            max_sx = max(max_sx, sx); zellen[(sx, sy)] = (b, sch, seg, w)
    breite = min(84, max_sx + 1)
    for sy, name in enumerate(("Oben ", "Mitte", "Boden")):
        row = list()
        for sx in range(breite):
            b, sch, seg, w = zellen.get((sx, sy), (0, 0, 0, 0))
            if sch >= 3: row.append(c(RED + BOLD, "X"))
            elif seg >= 2: row.append(c(YEL + BOLD, "$"))
            elif w >= 3: row.append(c(CYAN, "#"))
            elif b > 0: row.append(c(DIM, "·"))
            else: row.append(" ")
        print(f"  {c(BOLD, name)} │ {''.join(row)}")
print()
PY

