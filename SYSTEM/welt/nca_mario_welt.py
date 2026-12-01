#!/usr/bin/env python3
"""
Alle 8x4 = 32 Mario-Welten (1-1 bis 8-4) als 100% freie Bio-NCA & SNN Symbiose-Welten.
Null-JSON Binaer-IPC | Tasten 1-8 = Welt, F1-F4 = Stage | Ziel-Fahne fuehrt in die naechste Stage.
"""
import os, random, socket, sys, time
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from medoid_ipc import packe_sinnes_frame, lese_motor_frame

TILE = 16
WELT_W = 240
WELT_H = 18

LEER, BODEN, KRISTALL, RANKE, SPORE, ROHR, FRAGE, FAHNE = 0, 1, 2, 3, 4, 5, 6, 7

WELT_THEMEN = {
    1: {"name": "Grasland", "sky": (84, 142, 238), "boden": (182, 78, 28), "kruste": (68, 188, 62), "stein": (188, 96, 36)},
    2: {"name": "Untergrund", "sky": (18, 24, 52), "boden": (42, 82, 155), "kruste": (75, 165, 245), "stein": (55, 110, 185)},
    3: {"name": "Himmels-Inseln", "sky": (118, 178, 252), "boden": (215, 155, 85), "kruste": (245, 248, 255), "stein": (225, 180, 110)},
    4: {"name": "SNN-Festung", "sky": (52, 18, 28), "boden": (95, 95, 108), "kruste": (235, 65, 45), "stein": (125, 125, 140)},
}


class NcaMarioWelten:
    def __init__(self, welt_nr=1, stage_nr=1, seed=42):
        self.welt_nr = max(1, min(8, int(welt_nr)))
        self.stage_nr = max(1, min(4, int(stage_nr)))
        self.rng = random.Random(seed + self.welt_nr * 31 + self.stage_nr * 7)
        self.grid = np.zeros((WELT_H, WELT_W), dtype=np.int32)
        self.aether_staerke = np.zeros((WELT_H, WELT_W), dtype=np.float32)
        self.aether_typ = np.zeros((WELT_H, WELT_W), dtype=np.int32)
        self.snn_v = np.zeros((WELT_H, WELT_W), dtype=np.float32)
        self.snn_spike = np.zeros((WELT_H, WELT_W), dtype=bool)
        self.ranke_ttl = np.zeros((WELT_H, WELT_W), dtype=np.int32)
        self.baender = (32, 32, 32, 32)
        self.symbiose = 25.0
        self.takt = 0
        self.gegner = []
        self.pilze = []
        self.baue_welt(self.welt_nr, self.stage_nr)

    def baue_welt(self, welt_nr, stage_nr=1):
        self.welt_nr = max(1, min(8, int(welt_nr)))
        self.stage_nr = max(1, min(4, int(stage_nr)))
        self.rng = random.Random(42 + self.welt_nr * 31 + self.stage_nr * 7)
        self.grid.fill(LEER)
        self.aether_staerke.fill(0.0)
        self.snn_v.fill(0.0)
        self.gegner.clear()
        self.pilze.clear()

        for x in range(WELT_W):
            if x < 14 or x >= WELT_W - 14:
                self.grid[13:WELT_H, x] = BODEN
            elif self.stage_nr == 1:
                if x % 28 not in (18, 19, 20):
                    self.grid[13:WELT_H, x] = BODEN
            elif self.stage_nr == 2:
                self.grid[0:2, x] = BODEN
                if x % 34 not in (22, 23, 24):
                    self.grid[13:WELT_H, x] = BODEN
            elif self.stage_nr == 3:
                if (x // 9) % 2 == 0:
                    h_insel = 10 + ((x // 9) % 3)
                    self.grid[h_insel:h_insel + 2, x] = BODEN
            elif self.stage_nr == 4:
                self.grid[0:2, x] = BODEN
                if x % 22 not in (14, 15, 16, 17):
                    self.grid[13:WELT_H, x] = BODEN

            if 18 <= x <= WELT_W - 22:
                if x % 24 == 0 and self.grid[13, x] == BODEN and self.stage_nr in (1, 2):
                    self.grid[11:13, x] = ROHR
                elif x % 17 == 0:
                    self.grid[9, x:x + 3] = KRISTALL
                    self.grid[9, x + 1] = FRAGE
                    self.grid[7, x + 1] = SPORE

        fx_ziel = WELT_W - 8
        self.grid[13:WELT_H, fx_ziel - 4:fx_ziel + 5] = BODEN
        self.grid[5:13, fx_ziel] = FAHNE

        schritt_g = max(12, 26 - self.welt_nr - self.stage_nr * 2)
        for gx in range(28, WELT_W - 24, schritt_g):
            if self.grid[12, gx] == LEER and self.grid[13, gx] == BODEN:
                self.gegner.append({
                    "x": float(gx * TILE), "y": float(12 * TILE),
                    "vx": -(1.2 + self.welt_nr * 0.08 + self.stage_nr * 0.1), "vy": 0.0,
                    "aktiv": True,
                })

    def empfange_gedanken_bild(self, x_px, y_px, tel):
        cx = int((x_px + 8) // TILE) % WELT_W
        cy = max(1, min(WELT_H - 2, int((y_px + 8) // TILE)))
        kol = tel.get("kolumnen", [0, 0, 0, 0])
        kb = tel.get("key_bits", None)
        b_r = int(kb[0:8, :].sum()) if kb is not None else 32
        b_k = int(kb[8:16, :].sum()) if kb is not None else 32
        b_b = int(kb[16:24, :].sum()) if kb is not None else 32
        b_f = int(kb[24:32, :].sum()) if kb is not None else 32
        self.baender = (b_r, b_k, b_b, b_f)

        typ = 2 if (tel["wut"] >= 3 or kol[0] == 3) else (
              3 if (b_f >= b_k or kol[2] >= 2) else 1)
        kraft = 2.6 + min(3.0, (b_r + b_k + b_b + b_f) * 0.012)
        for dy in range(-3, 4):
            ny = cy + dy
            if ny < 1 or ny >= WELT_H - 1:
                continue
            for dx in range(-3, 6):
                dist = abs(dx) + abs(dy)
                if dist > 6:
                    continue
                nx = (cx + dx) % WELT_W
                bit_boost = 1.4 if (kb is not None and kb[(ny * 2) % 32, (dx + 12) % 32] == 1) else 0.7
                val = max(0.0, (kraft - dist * 0.5) * bit_boost)
                if val >= self.aether_staerke[ny, nx]:
                    self.aether_staerke[ny, nx] = val
                    self.aether_typ[ny, nx] = typ
                self.snn_v[ny, nx] += 0.16 * val

    def takte(self, mx, my):
        self.takt += 1
        self.aether_staerke = np.maximum(0.0, self.aether_staerke - 0.20)
        self.aether_typ[self.aether_staerke <= 0.1] = 0

        substrat = np.isin(self.grid, (BODEN, KRISTALL, RANKE, ROHR, FRAGE)) | (self.aether_staerke > 0.6)
        self.snn_v = np.where(substrat, self.snn_v * 0.84, 0.0)
        p_sp = np.pad(self.snn_spike.astype(np.float32), 1, mode="constant")
        nachbar = p_sp[:-2, 1:-1] + p_sp[2:, 1:-1] + p_sp[1:-1, :-2] + p_sp[1:-1, 2:]
        self.snn_v = np.where(substrat, self.snn_v + nachbar * 0.38, 0.0)
        self.snn_spike = (self.snn_v >= 1.0) & substrat
        self.snn_v[self.snn_spike] = 0.0

        tx_m = int((mx + 8) // TILE) % WELT_W
        if self.takt % 3 == 0:
            neu = self.grid.copy()
            for y in range(4, 14):
                for off in range(-4, 15):
                    x = (tx_m + off) % WELT_W
                    z = self.grid[y, x]
                    st = self.aether_staerke[y, x]
                    tp = self.aether_typ[y, x]
                    sp = self.snn_spike[y, x]
                    if z == LEER and st > 1.3 and (sp or st > 2.3):
                        if y == 13 and (self.grid[13, (x - 1) % WELT_W] in (BODEN, RANKE) or self.grid[13, (x + 1) % WELT_W] in (BODEN, RANKE)):
                            neu[13, x] = RANKE
                            self.ranke_ttl[13, x] = 48
                        elif tp == 1 and 6 <= y <= 11 and self.rng.random() < 0.07:
                            neu[y, x] = RANKE
                            self.ranke_ttl[y, x] = 42
                        elif tp == 3 and off >= 5 and y == 9 and self.rng.random() < 0.03:
                            neu[y, x] = FRAGE if (x % 3 == 0) else KRISTALL
                    elif z == RANKE:
                        self.ranke_ttl[y, x] -= 1
                        if self.ranke_ttl[y, x] <= 0:
                            neu[y, x] = LEER
            self.grid = neu

        for g in self.gegner:
            if not g["aktiv"]: continue
            if abs(mx - g["x"]) < 240:
                sp_g = 1.2 + self.welt_nr * 0.08 + self.stage_nr * 0.1
                g["vx"] = sp_g if mx > g["x"] else -sp_g
            nx = (g["x"] + g["vx"]) % (WELT_W * TILE)
            tx = int((nx + 8) // TILE) % WELT_W
            ty = max(0, min(WELT_H - 1, int((g["y"] + 8) // TILE)))
            fty = min(WELT_H - 1, int((g["y"] + 16) // TILE))
            auf_b = self.grid[fty, int((g["x"] + 8) // TILE) % WELT_W] in (BODEN, KRISTALL, ROHR, FRAGE, RANKE)
            wand = self.grid[ty, tx] in (BODEN, KRISTALL, ROHR, FRAGE)
            loch = self.grid[min(WELT_H - 1, ty + 1), tx] == LEER
            if auf_b and (wand or loch): g["vy"] = -9.4
            if not wand: g["x"] = nx
            g["vy"] = min(8.0, g["vy"] + 0.65)
            ny = max(8.0, g["y"] + g["vy"])
            ftn = min(WELT_H - 1, int((ny + 16) // TILE))
            if g["vy"] >= 0 and self.grid[ftn, int((g["x"] + 8) // TILE) % WELT_W] in (BODEN, KRISTALL, ROHR, FRAGE, RANKE):
                g["vy"] = 0.0; g["y"] = float((ftn - 1) * TILE)
            else:
                g["y"] = ny

        for p in self.pilze:
            if not p["aktiv"]: continue
            if abs(mx - p["x"]) < 300: p["vx"] = 1.9 if mx > p["x"] else -1.9
            nx = (p["x"] + p["vx"]) % (WELT_W * TILE)
            if self.grid[max(0, min(WELT_H - 1, int((p["y"] + 8) // TILE))), int((nx + 8) // TILE) % WELT_W] not in (BODEN, KRISTALL, ROHR, FRAGE):
                p["x"] = nx
            p["vy"] = min(8.0, p["vy"] + 0.65)
            ny = max(8.0, p["y"] + p["vy"])
            ftn = min(WELT_H - 1, int((ny + 16) // TILE))
            if p["vy"] >= 0 and self.grid[ftn, int((p["x"] + 8) // TILE) % WELT_W] in (BODEN, KRISTALL, ROHR, FRAGE, RANKE):
                p["vy"] = 0.0; p["y"] = float((ftn - 1) * TILE)
            else:
                p["y"] = ny


class MedoidOrganismus:
    def __init__(self, sock_pfad="/tmp/medoid_1.sock", start_x=64.0):
        self.start_x = float(start_x)
        self.max_x = float(start_x)
        self.x = float(start_x)
        self.y = float(12 * TILE)
        self.vx = 0.0
        self.vy = 0.0
        self.score = 0
        self.coins = 0
        self.life = 3
        self.schutz = 0
        self.loch_takte = 0
        self.phase = 0.0
        self.fovea_rgb = np.zeros((32, 32, 3), dtype=np.uint8)
        self.tel = {"dopamin": 100, "adrenalin": 100, "serotonin": 100, "acetylcholin": 100, "energie": 100, "wut": 0, "neugier": 1, "stimmung": 0, "aktion": 1, "maske": 1, "echo_aktiv": False, "kolumnen": [0,0,0,0], "bus_band": [0,0,0,0,0,0], "pfc_plan": 0}
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        for _ in range(200):
            try:
                self.sock.connect(sock_pfad)
                break
            except (FileNotFoundError, ConnectionRefusedError):
                time.sleep(0.05)

    def auf_boden(self, w):
        tx = int((self.x + 8) // TILE) % WELT_W
        ty = int((self.y + 16) // TILE)
        return ty < WELT_H and w.grid[ty, tx] in (BODEN, KRISTALL, ROHR, FRAGE, RANKE)

    def schritt(self, w):
        d_score, d_coins, d_life, flag = 0, 0, 0, False
        self.phase += 0.20
        if self.schutz > 0: self.schutz -= 1

        tx = int((self.x + 8) // TILE) % WELT_W
        ty = max(0, min(WELT_H - 1, int((self.y + 8) // TILE)))
        if w.grid[ty, tx] == SPORE:
            w.grid[ty, tx] = LEER
            self.coins += 1; self.score += 100; d_coins = 1; d_score = 100
        elif w.grid[ty, tx] == FAHNE or self.x >= (WELT_W - 8) * TILE:
            flag = True; self.score += 1000; d_score = 1000
            ns = w.stage_nr + 1
            nw = w.welt_nr + (1 if ns > 4 else 0)
            if ns > 4: ns = 1
            if nw > 8: nw = 1
            w.baue_welt(nw, ns)
            self.x = self.start_x; self.max_x = self.start_x; self.y = float(12 * TILE); self.vy = 0.0

        for p in w.pilze:
            if p["aktiv"] and abs(p["x"] - self.x) < 16 and abs(p["y"] - self.y) < 16:
                p["aktiv"] = False; self.score += 400; d_score += 400

        for g in w.gegner:
            if not g["aktiv"]: continue
            if abs(g["x"] - self.x) < 16 and abs(g["y"] - self.y) < 18:
                if self.vy > 1.0 and (self.y + 6) < g["y"]:
                    g["aktiv"] = False; self.vy = -7.5; self.score += 200; d_score += 200
                elif self.schutz == 0:
                    self.schutz = 25; d_life = -1; self.life = max(0, self.life - 1)
                    self.x = max(32.0, self.x - 48.0); self.y = float(11 * TILE); self.vy = 0.0

        if self.y > 14 * TILE:
            self.loch_takte += 1
            if self.y >= 16 * TILE: self.y = float(16 * TILE); self.vy = 0.0
            if self.loch_takte >= 24:
                d_life = -1; self.loch_takte = 0
                self.x = max(32.0, self.x - 64.0); self.y = float(11 * TILE); self.vy = 0.0
        else:
            self.loch_takte = 0

        k1 = np.zeros((32, 32), dtype=np.int32)
        k2 = np.zeros((32, 32), dtype=np.int32)
        k3 = np.zeros((32, 32), dtype=np.int32)
        k4 = np.zeros((32, 32), dtype=np.int32)
        ft = np.zeros((32, 32), dtype=np.int32)
        rgb = np.zeros((32, 32, 3), dtype=np.uint8)
        th = WELT_THEMEN.get(w.stage_nr, WELT_THEMEN[1])
        rgb[:, :] = th["sky"]
        auf_b = self.auf_boden(w)

        for fy in range(32):
            for fx in range(32):
                wx = (self.x + (fx - 9) * 4) % (WELT_W * TILE)
                wy = self.y + (fy - 27) * 4
                tx_r = int(wx // TILE) % WELT_W
                ty_r = int(wy // TILE)
                if ty_r < 0 or ty_r >= WELT_H:
                    if ty_r >= WELT_H: rgb[fy, fx] = th["boden"]; k4[fy, fx] = 4
                    continue
                z = w.grid[ty_r, tx_r]
                if z == BODEN:
                    rgb[fy, fx] = th["boden"] if ty_r >= 14 else th["kruste"]
                    mauer = (fy < 28 and fx >= 11)
                    k1[fy, fx] = 245 if mauer else 190; k4[fy, fx] = 8 if mauer else (4 if fy >= 28 else 5); ft[fy, fx] = 18
                elif z == KRISTALL:
                    rgb[fy, fx] = th["stein"]; k1[fy, fx] = 240; k4[fy, fx] = 8; ft[fy, fx] = 20
                elif z == ROHR:
                    rgb[fy, fx] = (0, 168, 0); k1[fy, fx] = 250; k4[fy, fx] = 8; ft[fy, fx] = 18
                elif z == FRAGE:
                    rgb[fy, fx] = (248, 184, 0); k3[fy, fx] = 240; k4[fy, fx] = 8; ft[fy, fx] = 14
                elif z == RANKE:
                    rgb[fy, fx] = (55, 235, 210); k1[fy, fx] = 210; k3[fy, fx] = 220; k4[fy, fx] = 6; ft[fy, fx] = 10
                elif z == SPORE:
                    rgb[fy, fx] = (255, 224, 35); k3[fy, fx] = 250; k4[fy, fx] = 8; ft[fy, fx] = 14
                elif z == FAHNE:
                    rgb[fy, fx] = (255, 255, 255); k3[fy, fx] = 255; k4[fy, fx] = 8; ft[fy, fx] = 14
                elif fy >= 28 and auf_b:
                    rgb[fy, fx] = (40, 24, 48); k4[fy, fx] = -6

        for g in w.gegner:
            if not g["aktiv"]: continue
            fx = int((g["x"] - self.x) // 4) + 9; fy = int((g["y"] - self.y) // 4) + 27
            if 0 <= fx < 32 and 0 <= fy < 32:
                rgb[fy, fx] = (145, 58, 22); k1[fy, fx] = 240; k2[fy, fx] = 230; k4[fy, fx] = -6; ft[fy, fx] = 12

        rgb[24:28, 8:11] = (235, 55, 45)
        self.fovea_rgb = rgb

        ak = [0] * 16
        if d_coins > 0 or d_score > 0: ak[2] = 240; ak[3] = 250
        if d_life < 0: ak[15] = 240
        frame = packe_sinnes_frame(
            self.x, 80, self.y + 16, self.vx, self.vy, auf_b,
            1, 0, d_life, d_score, d_coins, 400, flag,
            k1, k2, k3, k4, ft, ak
        )
        self.sock.sendall(frame)
        self.tel = lese_motor_frame(self.sock)
        w.empfange_gedanken_bild(self.x, self.y, self.tel)

        akt = self.tel["aktion"]
        speed = 4.5 if akt in (3, 4, 7, 8) else 3.0
        self.vx = speed if akt in (1, 2, 3, 4) else (-speed if akt in (5, 6, 7, 8) else 0.0)
        nx = max(max(16.0, self.max_x - 160.0), min(float((WELT_W - 4) * TILE), self.x + self.vx))
        if w.grid[max(0, min(WELT_H - 1, int((self.y + 8) // TILE))), int((nx + 8) // TILE) % WELT_W] not in (BODEN, KRISTALL, ROHR, FRAGE):
            self.x = nx
            if self.x > self.max_x: self.max_x = self.x

        if akt in (2, 4, 6, 8, 9) and self.auf_boden(w):
            self.vy = -10.6
        self.vy = min(8.0, self.vy + 0.65)
        ny = max(8.0, self.y + self.vy)
        if ny <= 8.0 and self.vy < 0: self.vy = 0.0
        kty = max(0, min(WELT_H - 1, int(ny // TILE)))
        ktx = int((self.x + 8) // TILE) % WELT_W
        if self.vy < 0 and w.grid[kty, ktx] in (KRISTALL, FRAGE, ROHR, BODEN):
            if w.grid[kty, ktx] == FRAGE:
                w.grid[kty, ktx] = KRISTALL
                w.pilze.append({"x": float(ktx * TILE), "y": float(max(1, kty - 1) * TILE), "vx": 1.6, "vy": 0.0, "aktiv": True})
                self.score += 200
            self.vy = 1.0
        else:
            fty = int((ny + 16) // TILE)
            if self.vy >= 0 and fty < WELT_H and w.grid[fty, int((self.x + 8) // TILE) % WELT_W] in (BODEN, KRISTALL, ROHR, FRAGE, RANKE):
                self.vy = 0.0; self.y = float((fty - 1) * TILE)
            else:
                self.y = ny


def starte_nca_welt():
    import pygame
    pygame.init()
    screen = pygame.display.set_mode((1024, 660))
    pygame.display.set_caption("Medoid — Alle 8x4 (32) Bio-NCA & SNN Mario-Welten")
    clock = pygame.time.Clock()
    font = pygame.font.SysFont("monospace", 14, bold=True)

    w = NcaMarioWelten(welt_nr=1, stage_nr=1)
    m = MedoidOrganismus()

    while True:
        for ev in pygame.event.get():
            if ev.type == pygame.QUIT:
                return
            if ev.type == pygame.KEYDOWN:
                if pygame.K_1 <= ev.key <= pygame.K_8:
                    w.baue_welt(ev.key - pygame.K_0, w.stage_nr)
                    m.x = m.start_x; m.y = float(12 * TILE)
                elif ev.key in (pygame.K_F1, pygame.K_F2, pygame.K_F3, pygame.K_F4):
                    w.baue_welt(w.welt_nr, ev.key - pygame.K_F1 + 1)
                    m.x = m.start_x; m.y = float(12 * TILE)

        w.takte(m.x, m.y)
        m.schritt(w)

        cam_x = max(0.0, m.max_x - 220.0)
        cam_y = max(0.0, m.y - 13 * TILE)
        sc = 1.75
        t0 = int(cam_x // TILE)
        th = WELT_THEMEN.get(w.stage_nr, WELT_THEMEN[1])
        screen.fill(th["sky"])

        for ty in range(WELT_H):
            for to in range(38):
                tx = (t0 + to) % WELT_W
                rx = int((to * TILE - (cam_x % TILE)) * sc)
                ry = int((ty * TILE - cam_y) * sc)
                rw = int(TILE * sc) + 1
                z = w.grid[ty, tx]
                if z == BODEN:
                    pygame.draw.rect(screen, th["boden"], (rx - 1, ry - 1, rw + 2, rw + 2), border_radius=8)
                    if ty > 0 and w.grid[ty - 1, tx] == LEER:
                        pygame.draw.rect(screen, th["kruste"], (rx - 1, ry - 2, rw + 2, 9), border_radius=6)
                elif z == KRISTALL:
                    pygame.draw.rect(screen, th["stein"], (rx, ry, rw, rw), border_radius=11)
                elif z == ROHR:
                    pygame.draw.rect(screen, (0, 168, 0), (rx + 1, ry - 1, rw - 2, rw + 2), border_radius=8)
                elif z == FRAGE:
                    pygame.draw.rect(screen, (248, 184, 0), (rx, ry, rw, rw), border_radius=11)
                    pygame.draw.circle(screen, (255, 250, 180), (rx + rw // 2, ry + rw // 2), 4)
                elif z == RANKE:
                    pygame.draw.rect(screen, (55, 235, 210), (rx - 2, ry, rw + 4, 11), border_radius=6)
                elif z == SPORE:
                    pygame.draw.circle(screen, (255, 224, 35), (rx + rw // 2, ry + rw // 2), rw // 3)
                elif z == FAHNE:
                    pygame.draw.rect(screen, (245, 245, 245), (rx + rw // 2 - 2, ry, 5, rw))
                    if ty == 5:
                        pygame.draw.polygon(screen, (60, 235, 95), [(rx + rw // 2 + 3, ry), (rx + rw + 14, ry + 10), (rx + rw // 2 + 3, ry + 20)])

        for g in w.gegner:
            if not g["aktiv"]: continue
            gx = int((g["x"] - cam_x) * sc); gy = int((g["y"] - cam_y) * sc)
            if -32 <= gx <= 1050:
                pygame.draw.ellipse(screen, (145, 58, 22), (gx, gy, int(16 * sc), int(16 * sc)))
        for p in w.pilze:
            if not p["aktiv"]: continue
            px = int((p["x"] - cam_x) * sc); py = int((p["y"] - cam_y) * sc)
            if -32 <= px <= 1050:
                pygame.draw.circle(screen, (255, 55, 220), (px + 12, py + 12), 11)

        fx = int((m.x - cam_x) * sc); fy = int((m.y - cam_y) * sc)
        cx_f, cy_f = fx + 14, fy + 14
        pygame.draw.circle(screen, (235, 55, 45), (cx_f, cy_f), 26, 2)
        for ci in range(6):
            ang = m.phase + ci * 1.047
            pygame.draw.circle(screen, (255, 130, 110), (cx_f + int(np.cos(ang) * 9), cy_f + int(np.sin(ang) * 9)), 7)
        pygame.draw.circle(screen, (235, 55, 45), (cx_f, cy_f), 9)

        pygame.draw.rect(screen, (18, 22, 32), (0, 420, 1024, 240))
        screen.blit(font.render(f"Welt {w.welt_nr}-{w.stage_nr} ({th['name']}) | Pkt:{m.score} | Tasten 1-8=Welt, F1-F4=Stage", True, (240, 245, 255)), (24, 428))
        for ay in range(32):
            for ax in range(32):
                pygame.draw.rect(screen, tuple(int(v) for v in m.fovea_rgb[ay, ax]), (24 + ax * 6, 464 + ay * 6, 5, 5))

        kb_hud = m.tel.get("key_bits", None)
        band_cols = [(70, 225, 255), (255, 215, 70), (80, 245, 145), (245, 95, 235)]
        screen.blit(font.render("4-Band Gedanken-Hologramm (1024-Bit)", True, (90, 255, 220)), (244, 446))
        for sy in range(32):
            b_col = band_cols[sy // 8]
            for sx in range(32):
                col_s = b_col if (kb_hud is not None and kb_hud[sy, sx] == 1) else (24, 32, 48)
                pygame.draw.rect(screen, col_s, (244 + sx * 6, 464 + sy * 6, 5, 5))

        kol_hud = m.tel.get("kolumnen", [0,0,0,0])
        bus_hud = m.tel.get("bus_band", [0,0,0,0,0,0])
        info = [
            f"4 Baender (R/K/B/F): {w.baender}",
            f"Kolumnen-Laute:    {kol_hud}",
            f"Nerven-Bus (6):    {bus_hud}",
            f"PFC-Plan-Maske:    0b{m.tel.get('pfc_plan', 0):05b}",
            f"Muskel-Maske:      0b{m.tel['maske']:05b}",
            f"Hippocampus:       {'ECHO' if m.tel['echo_aktiv'] else 'NEU'}",
        ]
        for idx_i, txt_i in enumerate(info):
            screen.blit(font.render(txt_i, True, (180, 225, 255)), (495, 468 + idx_i * 25))

        pygame.display.flip()
        clock.tick(30)


if __name__ == "__main__":
    starte_nca_welt()
