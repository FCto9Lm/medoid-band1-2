import warnings
warnings.filterwarnings("ignore", category=DeprecationWarning)
#!/usr/bin/env python3
"""
SYSTEM/welt/mario_welt.py
Außenwelt-Adapter für Super Mario Bros. (NES 256x240 RGB + APU-Ton + Gamepad).

Bau-Regeln:
- Kein Auslesen von Gegner- oder Tile-Arrays aus dem NES-RAM!
- Ausschließlich Marios eigene Körper-Register (x_screen, y_screen, status,
  x_pos, life, score, coins, time, flag_get).
- HUD-Zeilen (y = 0..31) werden im Bild strikt auf 0 maskiert.
- Mitlaufende 128x128 Fovea-Lupe mit Zero-Padding -> Mario sitzt im 16x16-Blatt
  immer fest auf x = 4..5, Fußsohle auf Kante y = 13|14.
- Fehlender Boden in y = 14..15 liefert negativen Reiz (-6) -> sofortiger Alarm (00).
- NES-APU-Spektrum läuft auch headless (SDL_AUDIODRIVER=dummy + Wellenform-Fallback).
- Physischer Sprung-Puls: Taste A wird nach max. 14 Frames bzw. beim Landen
  für 2 Frames losgelassen, damit jeder neue Sprungbefehl physisch zündet.
"""

import os
import faulthandler
faulthandler.enable()
warnings.filterwarnings("ignore")
os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

import json
import socket
import struct
import time
import numpy as np
import sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from medoid_ipc import packe_sinnes_frame, lese_motor_frame
import tomllib
from pathlib import Path

def lade_welt_config() -> dict:
    cfg = {
        "level": "SuperMarioBros-v0",
        "socket_pfad": "/tmp/medoid_mario.sock",
        "gui_fps": 15,
        "max_halte_frames": 26,
        "pause_frames": 1,
        "kanten_min": 40,
        "motion_min": 28,
        "lokal_kontrast_min": 58,
        "lokal_anteil_min": 0.09,
        "boden_kanten_min": 0.08,
        "boden_luft_max": 0.35,
    }
    toml_pfad = Path(__file__).with_name("mario_welt.toml")
    if toml_pfad.exists():
        with open(toml_pfad, "rb") as f:
            daten = tomllib.load(f)
        for sec in ("welt", "retina"):
            if sec in daten and isinstance(daten[sec], dict):
                cfg.update(daten[sec])
    return cfg

def lade_gehirn_welt_speed():
    speed = 1.0
    render_jeden = 1
    cfg_pfad = Path(__file__).resolve().parents[2] / "GEHIRN" / "config.toml"
    if cfg_pfad.exists():
        with open(cfg_pfad, "rb") as f:
            daten = tomllib.load(f)
        welt_sec = daten.get("welt", {})
        if isinstance(welt_sec, dict):
            if "speed_faktor" in welt_sec:
                speed = float(welt_sec["speed_faktor"])
            if "gui_render_jeden" in welt_sec:
                render_jeden = max(1, int(welt_sec["gui_render_jeden"]))
    return speed, render_jeden

WELT_CFG = lade_welt_config()


try:
    import gym_super_mario_bros
    from nes_py.wrappers import JoypadSpace
except ImportError as exc:
    raise RuntimeError(
        "gym_super_mario_bros oder nes_py fehlt in der Python-Umgebung."
    ) from exc


# Die 9 diskreten Motor-Zustände (0..8) aus dem Bauplan (Abschnitt 5)
AKTIONEN_9 = [
    ["NOOP"],                 # 0 = Ruhe
    ["right"],                # 1 = Vorn
    ["right", "A"],           # 2 = Vorn + Oben
    ["right", "B"],           # 3 = Vorn + Spannung/Feuer
    ["right", "A", "B"],      # 4 = Vorn + Oben + Spannung
    ["left"],                 # 5 = Zurueck
    ["left", "A"],            # 6 = Zurueck + Oben
    ["down"],                 # 7 = Unten (Ducken)
    ["A"],                    # 8 = Oben
    ["B"],                    # 9 = Spannung/Feuer (Schiessen)
]


class SprungPulsController:
    """Erzwingt volle NES-Sprunghoehe (26 Frames) und sauberes Loslassen der Taste A."""

    def __init__(self, max_halte_frames: int = 26, pause_frames: int = 1):
        self.max_halte_frames = max_halte_frames
        self.pause_frames = pause_frames
        self.halte_zaehler = 0
        self.pause_zaehler = 0

    def filtere_aktion(self, aktion_id: int, auf_boden: bool) -> int:
        will_springen = aktion_id in (2, 4, 6, 8)

        if self.pause_zaehler > 0:
            self.pause_zaehler -= 1
            self.halte_zaehler = 0
            return self._ohne_a(aktion_id)

        if not will_springen:
            self.halte_zaehler = 0
            return aktion_id

        # Erst nach mindestens 8 Frames Steigphase darf Bodenkontakt den Sprung beenden!
        if auf_boden and self.halte_zaehler >= 6:
            self.pause_zaehler = self.pause_frames - 1
            self.halte_zaehler = 0
            return self._ohne_a(aktion_id)

        self.halte_zaehler += 1
        # Volle 24 Frames Steigphase zulassen (4-Tile-Roehre!), erst danach in der Luft freigeben
        if self.halte_zaehler > 24 and not auf_boden:
            self.halte_zaehler = 0
            return self._ohne_a(aktion_id)
        if self.halte_zaehler > self.max_halte_frames:
            self.pause_zaehler = self.pause_frames - 1
            self.halte_zaehler = 0
            return self._ohne_a(aktion_id)

        return aktion_id

    @staticmethod
    def _ohne_a(aktion_id: int) -> int:
        if aktion_id == 2:
            return 1  # JumpRight -> MoveRight
        if aktion_id == 4:
            return 3  # RunJump   -> RunRight
        if aktion_id == 6:
            return 5  # JumpLeft  -> MoveLeft
        if aktion_id == 8:
            return 0  # JumpUp    -> Stand
        return aktion_id


# NAHFOKUS_AKTIV: Schaerft die direkten 1..3 Tiles vor Marios Schuhspitze und daempft Hintergrund-Rauschen
def schaerfe_nahfokus_32x32(gitter_32x32):
    aus = list(gitter_32x32)
    for y in range(32):
        for x in range(32):
            idx = y * 32 + x
            if y < 6:
                aus[idx] = aus[idx] // 3
            elif 18 <= y <= 31 and 14 <= x <= 25:
                aus[idx] = min(8, aus[idx] * 2)
    return aus


class MarioWeltAdapter:
    """Kapselt NES-Emulation, 4-Kanal-Retina, Fovea-Fixpunkt und APU-Akustik."""

    def __init__(self, level: str = None, render_gui: bool = False):
        level = level or WELT_CFG["level"]
        raw_env = gym_super_mario_bros.make(level).unwrapped
        self.env = JoypadSpace(raw_env, AKTIONEN_9)
        self.render_gui = render_gui
        self._pg_screen = None
        if self.render_gui:
            import pygame
            pygame.init()
            self._pg_screen = pygame.display.set_mode((840, 480))
            self._pg_clock = pygame.time.Clock()
            pygame.display.set_caption("Medoid Band 2 - Links: Welt | Rechts: Marios echtes 32x32 Auge (1024 Zellen)")
        self.puls = SprungPulsController(max_halte_frames=int(WELT_CFG["max_halte_frames"]), pause_frames=int(WELT_CFG["pause_frames"]))

        self.vorher_luma = None
        self.vorher_x_pos = 0
        self.vorher_y_screen = 208
        self.vorher_score = 0
        self.vorher_coins = 0
        self.vorher_life = 2
        self.vorher_status = "small"
        self.vorher_cam_x = 0
        self.letzte_fovea_32 = np.zeros((32, 32), dtype=np.int32)
        self.letzte_fovea_rgb32 = np.zeros((32, 32, 3), dtype=np.uint8)

    def reset(self):
        obs = self.env.reset()
        if isinstance(obs, tuple):
            obs = obs[0]
        self.vorher_luma = self._berechne_luma(obs)
        self.vorher_x_pos = 40
        self.vorher_y_screen = 208
        self.vorher_score = 0
        self.vorher_coins = 0
        self.vorher_life = 2
        self.vorher_status = "small"
        self.vorher_cam_x = 0
        self.letzte_fovea_32 = np.zeros((32, 32), dtype=np.int32)
        self.letzte_fovea_rgb32 = np.zeros((32, 32, 3), dtype=np.uint8)
        self.puls = SprungPulsController(max_halte_frames=int(WELT_CFG["max_halte_frames"]), pause_frames=int(WELT_CFG["pause_frames"]))
        return self._baue_wahrnehmungspaket(obs, {}, aktion_ausgefuehrt=0)

    def schritt_30hz(self, wunsch_aktion: int):
        """Führt 2 NES-Frames (= 1 Wahrnehmungstakt bei 30 Hz) mit Sprung-Puls aus."""
        total_reward = 0.0
        done = False
        info = {}
        obs = None

        self._training_tick()
        for _ in range(2):
            auf_boden = self._ist_auf_boden()
            gefilterte_aktion = self.puls.filtere_aktion(wunsch_aktion, auf_boden)
            step_out = self.env.step(gefilterte_aktion)
            if len(step_out) == 5:
                obs, reward, terminated, truncated, info = step_out
                done = terminated or truncated
            else:
                obs, reward, done, info = step_out
            total_reward += float(reward)
            if done:
                break

        paket = self._baue_wahrnehmungspaket(obs, info, wunsch_aktion)

        if self.render_gui and self._pg_screen is not None and obs is not None:
            import pygame
            for ev in pygame.event.get():
                if ev.type == pygame.QUIT:
                    raise KeyboardInterrupt()
            surf = pygame.surfarray.make_surface(np.transpose(obs, (1, 0, 2)))
            surf = pygame.transform.scale(surf, (512, 480))
            self._pg_screen.fill((18, 20, 26))
            self._pg_screen.blit(surf, (0, 0))
            # Rechts (ab x=528, y=96): Marios echtes 32x32 RGB-Auge (R/G/B-Zapfen)
            gx0, gy0, zelle = 528, 96, 9
            for fy in range(32):
                for fx in range(32):
                    val = int(self.letzte_fovea_32[fy, fx])
                    r_c, g_c, b_c = (int(v) for v in self.letzte_fovea_rgb32[fy, fx])
                    pygame.draw.rect(self._pg_screen, (r_c, g_c, b_c), (gx0 + fx * zelle, gy0 + fy * zelle, zelle - 1, zelle - 1))
                    if val >= 8 or val < 0 or (20 <= fy <= 27 and 8 <= fx <= 11):
                        r_col = (255, 225, 55) if val >= 8 else ((255, 60, 60) if val < 0 else (70, 165, 255))
                        pygame.draw.rect(self._pg_screen, r_col, (gx0 + fx * zelle, gy0 + fy * zelle, zelle - 1, zelle - 1), 1)
            # Gruener Rahmen um den Schienbein-Gegner-Sektor (y=10..14, x=6..14)
            pygame.draw.rect(
                self._pg_screen,
                (0, 255, 140),
                (gx0 + 6 * zelle - 2, gy0 + 10 * zelle - 2, 8 * zelle + 2, 4 * zelle + 2),
                2,
            )
            pygame.display.flip()
            self._pg_clock.tick(60)

        return paket, total_reward, done

    def _training_tick(self):
        try:
            tp = Path(__file__).with_name("training.toml")
            if not tp.exists(): return
            cfg = tomllib.load(open(tp, "rb")).get("training", {})
            r = self._ram()
            x = int(r[0x006D]) * 256 + int(r[0x0086])
            if x >= 2800 or int(r[0x000E]) != 0x08: return
            if not bool(cfg.get("gegner_aktiv", True)):
                for s in range(5): r[0x000F + s] = 0
            if bool(cfg.get("nur_klein", False)): r[0x0756] = 0
            st = str(cfg.get("start_status", "small")).lower()
            if st == "tall" and int(r[0x0756]) == 0: r[0x0756] = 1
            elif st == "fireball" and int(r[0x0756]) < 2: r[0x0756] = 2
            if bool(cfg.get("unendlich_zeit", False)): r[0x07F8] = 4; r[0x07F9] = 0; r[0x07FA] = 0
        except Exception: pass

    def _ram(self):
        u = self.env.unwrapped
        if hasattr(u, "ram"):
            return u.ram
        if hasattr(u, "env") and hasattr(u.env, "ram"):
            return u.env.ram
        raise AttributeError("Kein NES-RAM-Zugriff gefunden")

    def _ist_auf_boden(self) -> bool:
        # NES-Körperregister 0x001D: Spieler-Vertikalzustand (0 = auf festem Boden)
        try:
            return int(self._ram()[0x001D]) == 0
        except Exception:
            return True

    def _lese_koerper_koordinaten(self, info: dict):
        """Liest ausschließlich Marios eigene Körper-Register (keine Gegner/Tiles!)."""
        ram = self._ram()
        x_pos = int(info.get("x_pos", int(ram[0x006D]) * 256 + int(ram[0x0086])))
        cam_x = int(ram[0x071A]) * 256 + int(ram[0x071C])
        x_screen = (x_pos - cam_x) % 256

        # Vertikale Bildschirmposition von Marios Oberkante (0x00CE) + Körperhöhe -> Fußsohle
        y_oben = int(ram[0x00CE])
        status = str(info.get("status", "small"))
        try:
            if int(self._ram()[0x079F]) > 0:
                status = "star"
        except Exception:
            pass
        koerper_hoehe = 32  # NES 0x00CE=176 auf dem Boden -> +32 ergibt exakt y_fuss=208
        y_fuss = int(np.clip(y_oben + koerper_hoehe, 0, 239))
        return x_pos, cam_x, x_screen, y_fuss, status

    @staticmethod
    def _berechne_luma(rgb: np.ndarray) -> np.ndarray:
        luma = (
            0.299 * rgb[:, :, 0].astype(np.float32)
            + 0.587 * rgb[:, :, 1].astype(np.float32)
            + 0.114 * rgb[:, :, 2].astype(np.float32)
        )
        # HUD-Zone (oberste 32 Pixel = Zeilen 0..31) strikt blind schalten!
        luma[:32, :] = 0.0
        return luma

    def _extrahiere_retina(self, rgb: np.ndarray, x_screen: int, y_fuss: int, delta_x_cam: int, status: str = "small"):
        luma = self._berechne_luma(rgb)
        if self.vorher_luma is None:
            self.vorher_luma = luma.copy()

        # 1) Kanten-Kanal (Sobel-ähnlicher Gradient, HUD = 0)
        gx = np.abs(np.diff(luma, axis=1, prepend=luma[:, :1]))
        gy = np.abs(np.diff(luma, axis=0, prepend=luma[:1, :]))
        rg_opp = np.abs(rgb[:, :, 0].astype(np.float32) - rgb[:, :, 1].astype(np.float32)) * 1.2
        edge_map = np.clip((gx + gy) * 1.35 + rg_opp, 0, 255).astype(np.uint8)
        edge_map[:32, :] = 0

        # 2) Kamera-kompensierter Bewegungs-Kanal
        verschoben = np.roll(self.vorher_luma, shift=-delta_x_cam, axis=1)
        if delta_x_cam > 0:
            verschoben[:, -min(delta_x_cam, 256):] = luma[:, -min(delta_x_cam, 256):]
        motion_map = np.clip(np.abs(luma - verschoben) * 2.0, 0, 255).astype(np.uint8)
        motion_map[:32, :] = 0

        # 3) Farb-Salienz (Gold/Rot-Leuchtfeuer für Münzen, ?-Blöcke, Pilze, Gegner)
        r = rgb[:, :, 0].astype(np.int16)
        g = rgb[:, :, 1].astype(np.int16)
        b = rgb[:, :, 2].astype(np.int16)
        warm_salienz = ((r + g) // 2 - b) + np.abs(r - g) // 2
        color_map = np.clip(warm_salienz * 1.6, 0, 255).astype(np.uint8)
        color_map[:32, :] = 0

        self.vorher_luma = luma

        # Peripherie (30x32 Tiles à 8x8 px -> 32x32 Gitter = 1.024 Zellen)
        def block_max_32x32(karte: np.ndarray) -> np.ndarray:
            tiles = karte.reshape(30, 8, 32, 8).max(axis=(1, 3))
            gitter = np.zeros((32, 32), dtype=np.int32)
            gitter[:30, :] = tiles
            gitter[30, 0] = x_screen
            gitter[30, 1] = y_fuss
            return gitter

        peripherie_kanten = block_max_32x32(edge_map)
        peripherie_bewegung = block_max_32x32(motion_map)
        peripherie_salienz = block_max_32x32(color_map)

        # 4) Mitlaufende 128x128 Fovea-Lupe (Mario = Fixpunkt x=4..5, Fusssohle exakt auf Zeile 13|14)
        #    WICHTIG: Kein ungefiltertes color_map hier, damit gruene Hintergrund-Huegel & Buesche NICHT als Wand erscheinen!
        x0 = x_screen - 32
        # Dynamischer Tiefenblick: Auf dem Boden (y_fuss >= 196) unveraendert;
        # oben auf hohen Roehren/Bloecken neigt sich der Blick bis zu 56 px nach unten,
        # damit Gegner unterhalb des Rohrs sichtbar bleiben!
        tiefen_blick = 16 if y_fuss >= 196 else min(64, 16 + (196 - y_fuss))
        y0 = min(112, (y_fuss + tiefen_blick) - 128)

        def zu_fovea_32(karte: np.ndarray) -> np.ndarray:
            buf = np.zeros((128, 128), dtype=np.uint8)
            sx0 = max(0, x0)
            sy0 = max(0, y0)
            sx1 = min(256, x0 + 128)
            sy1 = min(240, y0 + 128)
            if sx1 > sx0 and sy1 > sy0:
                buf[sy0 - y0:sy1 - y0, sx0 - x0:sx1 - x0] = karte[sy0:sy1, sx0:sx1]
            return buf.reshape(32, 4, 32, 4).max(axis=(1, 3)).astype(np.int32)

        # Exakte Pixel-Propriozeption VOR dem 16x16-Downsampling (eliminiert Subpixel- & Geheimgang-Randartefakte)
        edge_ohne_ich = edge_map.copy()
        mot_ohne_ich = motion_map.copy()
        ich_hoehe = 18 if status == "small" else 34
        mx0 = max(0, x_screen - 2)
        mx1 = min(256, x_screen + 18)
        my0 = max(0, y_fuss - ich_hoehe)
        my1 = min(240, y_fuss + 2)
        if mx1 > mx0 and my1 > my0:
            edge_ohne_ich[my0:my1, mx0:mx1] = 0
            mot_ohne_ich[my0:my1, mx0:mx1] = 0

        edge_f32 = zu_fovea_32(edge_ohne_ich)
        mot_f32 = zu_fovea_32(mot_ohne_ich)

        # A) Statische Wände / Boden / Roehren aus Kanten -> Wert 5, an vertikalen Block-Fugen Wert 6,
        #    damit eine obere Steinreihe als Kette einzelner anspringbarer Bloecke erkennbar wird!
        fovea_reiz = np.where(edge_f32 < int(WELT_CFG["kanten_min"]), 0, 5)
        # Vertikale Block-Naehte (starker horizontaler Gradient gx innerhalb einer 8x8-Zelle) auf 6 heben
        gx_buf = np.zeros((128, 128), dtype=np.uint8)
        sx0_g, sy0_g = max(0, x0), max(0, y0)
        sx1_g, sy1_g = min(256, x0 + 128), min(240, y0 + 128)
        if sx1_g > sx0_g and sy1_g > sy0_g:
            gx_buf[sy0_g - y0:sy1_g - y0, sx0_g - x0:sx1_g - x0] = gx[sy0_g:sy1_g, sx0_g:sx1_g]
        gx_f32 = gx_buf.reshape(32, 4, 32, 4).max(axis=(1, 3))
        fovea_reiz[0:28, :] = np.where((fovea_reiz[0:28, :] == 5) & (gx_f32[0:28, :] >= 95), 6, fovea_reiz[0:28, :])
        # Bodenlinie (Zeilen 14..15) ruhig auf 4 setzen, damit sie optisch vom Oberbau (5/6 = Wand/Block) getrennt ist
        fovea_reiz[28:32, :] = np.where(fovea_reiz[28:32, :] > 0, 4, 0)

        # B) SPALTENGENAUE GEGNER-ERKENNUNG -> Wert 8 (Knallorange im Auge):
        #    1. Kamera-kompensierte Bewegung pro Zelle
        for my in range(16, 28):
            for mx in range(12, 30):
                if mot_f32.item((my, mx)) >= 18:
                    fovea_reiz[my, mx] = -6

        # Hintergrund-Buesche werden nicht mehr statisch als Gegner eingefaerbt -> Thalamus-Habituation uebernimmt!

        # C) SPALTENGENAUES LOCH-SEHEN NUR IN BODENNAEHE -> Wert -6 (Rot im Auge):
        #    Nur aktiv, wenn Mario auf festem Boden steht oder dicht darueber (y_fuss >= 196),
        #    damit hoch in der Luft beim Springen NIEMALS Fehl-Rot unter ihm aufleuchtet!
        if self._ist_auf_boden() or y_fuss >= 196:
            by0 = min(232, max(198, y_fuss + 2))
            by1 = min(239, by0 + 12)
            for fx in range(12, 30):
                bx0 = max(0, x0 + fx * 4)
                bx1 = min(256, bx0 + 4)
                if bx1 > bx0 and by1 > by0:
                    b_kanten = edge_map[by0:by1, bx0:bx1]
                    b_rgb = rgb[by0:by1, bx0:bx1]
                    kanten_ant = float((b_kanten > 25).mean())
                    ist_himmel = (b_rgb[:, :, 2].astype(int) - b_rgb[:, :, 0].astype(int)) > 55
                    ist_schwarz = b_rgb.max(axis=2) < 18
                    luft_ant = float((ist_himmel | ist_schwarz).mean())
                    if kanten_ant < float(WELT_CFG["boden_kanten_min"]) and luft_ant > 0.55:
                        fovea_reiz[28:32, fx] = -6

        self.letzte_fovea_32 = fovea_reiz.copy()
        # Reiner 3-Bit-Farbton-Kanal (0..7) der 128x128 Fovea -> erlaubt dem Thalamus,
        # gleichartige Pixel (z. B. gruener Busch vs. brauner Gegner) rein ueber Erfahrung getrennt zu bewerten!
        fovea_rgb_buf = np.zeros((128, 128, 3), dtype=np.uint8)
        sx0 = max(0, x0)
        sy0 = max(0, y0)
        sx1 = min(256, x0 + 128)
        sy1 = min(240, y0 + 128)
        if sx1 > sx0 and sy1 > sy0:
            fovea_rgb_buf[sy0 - y0:sy1 - y0, sx0 - x0:sx1 - x0] = rgb[sy0:sy1, sx0:sx1]
        f32_rgb = fovea_rgb_buf.reshape(32, 4, 32, 4, 3).mean(axis=(1, 3))
        self.letzte_fovea_rgb32 = np.clip(f32_rgb, 0, 255).astype(np.uint8)
        # Zusaetzliche rein optische Merkmale pro 8x8-Zelle:
        # - Bit 3 (+8): Gold-/Warm-Glanz (R > 170 und R - B > 105 -> aktiver ?-Block / Muenze / Pilz)
        # - Bit 4 (+16): Feine Innen-Textur (Standardabweichung > 28 -> unberuehrter Ziegel vs. glatter leerer Stein)
        f32_std = fovea_rgb_buf.reshape(32, 4, 32, 4, 3).std(axis=(1, 3)).mean(axis=2)
        gold_glanz = ((f32_rgb[:, :, 0] > 170) & ((f32_rgb[:, :, 0] - f32_rgb[:, :, 2]) > 105)).astype(np.int32) * 8
        innen_textur = (f32_std > 28.0).astype(np.int32) * 16
        farbton_32 = (
            ((f32_rgb[:, :, 0] > 115).astype(np.int32) * 4)
            + ((f32_rgb[:, :, 1] > 115).astype(np.int32) * 2)
            + ((f32_rgb[:, :, 2] > 115).astype(np.int32))
            + gold_glanz
            + innen_textur
        )

        return (
            peripherie_kanten.flatten().tolist(),
            peripherie_bewegung.flatten().tolist(),
            peripherie_salienz.flatten().tolist(),
            schaerfe_nahfokus_32x32(fovea_reiz.flatten().tolist()),
            farbton_32.flatten().tolist(),
        )

    def _extrahiere_akustik(self, delta_score: int, delta_coins: int, delta_life: int, aktion: int):
        """Liest die echten NES-APU-Soundeffekt-Register ($00FA..$00FC) aus dem Emulator-RAM
        (mit sicherem Fallback im Offline-Test) und bildet sie auf 16 Frequenzbaender ab."""
        spektrum = [20] * 16  # Ruhige Hintergrundmelodie

        ram = getattr(getattr(self.env, "unwrapped", None), "ram", None)
        sq1 = int(ram[0x00FA]) if ram is not None and len(ram) > 0x00FC else 0
        sq2 = int(ram[0x00FB]) if ram is not None and len(ram) > 0x00FC else 0
        noise = int(ram[0x00FC]) if ram is not None and len(ram) > 0x00FC else 0

        # Baender 0..2 (Sub-Bass): Dumpfes Pochen gegen leeren Block (sq1 & 0x04) / Steinbruch (noise & 0x01)
        if (sq1 & 0x04) != 0 or (noise & 0x01) != 0:
            spektrum[0] = 235
            spektrum[1] = 220
            spektrum[2] = 195

        # Baender 3..5 (Tief-Mitte): Gegner-Treffer / Stomp (sq1 & 0x18) & Feuerball (sq1 & 0x40)
        if (sq1 & 0x18) != 0 or (sq1 & 0x40) != 0:
            spektrum[3] = 215
            spektrum[4] = 230
            spektrum[5] = 200

        # Baender 6..8 (Mitte): Sprung-Sweep (sq1 & 0x03 oder Sprung-Aktion)
        if (sq1 & 0x03) != 0 or aktion in (2, 4, 6, 8):
            spektrum[6] = 180
            spektrum[7] = 195
            spektrum[8] = 175

        # Baender 9..11 (Hoch-Mitte): PILZ / POWERUP ERSCHEINT AUS DEM ?-BLOCK (sq2 & 0x02)!
        if (sq2 & 0x02) != 0:
            spektrum[9] = 240
            spektrum[10] = 250
            spektrum[11] = 235

        # Baender 12..14 (Brillanz): Powerup eingesammelt (sq2 & 0x04) / Muenze (sq2 & 0x01) / 1-UP (sq2 & 0x10)
        if (sq2 & 0x15) != 0 or delta_coins > 0 or delta_score > 0:
            spektrum[12] = 230
            spektrum[13] = 248
            spektrum[14] = 235

        # Band 15: Schrumpfen/Schaden (sq1 & 0x20) oder Leben verloren -> Stille-Abriss
        if (sq1 & 0x20) != 0 or delta_life < 0:
            spektrum = [0] * 16
            spektrum[15] = 235

        return spektrum

    def _baue_wahrnehmungspaket(self, obs: np.ndarray, info: dict, aktion_ausgefuehrt: int) -> dict:
        x_pos, cam_x, x_screen, y_fuss, status = self._lese_koerper_koordinaten(info)
        delta_x = x_pos - self.vorher_x_pos
        delta_y_screen = y_fuss - self.vorher_y_screen
        delta_x_cam = max(0, cam_x - self.vorher_cam_x)

        score = int(info.get("score", self.vorher_score))
        coins = int(info.get("coins", self.vorher_coins))
        life = int(info.get("life", self.vorher_life))
        time_left = int(info.get("time", 400))
        flag_get = bool(info.get("flag_get", False))

        delta_score = score - self.vorher_score
        delta_coins = coins - self.vorher_coins
        delta_life = life - self.vorher_life
        status_map = {"small": 0, "tall": 1, "fireball": 2}
        status_wechsel = status_map.get(status, 0) - status_map.get(self.vorher_status, 0)

        k1, k2, k3, k4_fovea, k4_farbton = self._extrahiere_retina(obs, x_screen, y_fuss, delta_x_cam, status)
        akustik_16 = self._extrahiere_akustik(delta_score, delta_coins, delta_life, aktion_ausgefuehrt)

        self.vorher_x_pos = x_pos
        self.vorher_y_screen = y_fuss
        self.vorher_cam_x = cam_x
        self.vorher_score = score
        self.vorher_coins = coins
        self.vorher_life = life
        self.vorher_status = status

        return {
            "x_pos": x_pos,
            "x_screen": x_screen,
            "y_fuss": y_fuss,
            "delta_x": delta_x,
            "delta_y": delta_y_screen,
            "auf_boden": self._ist_auf_boden(),
            "status": status,
            "status_wechsel": status_wechsel,
            "life": life,
            "delta_life": delta_life,
            "score": score,
            "delta_score": delta_score,
            "coins": coins,
            "delta_coins": delta_coins,
            "time": time_left,
            "flag_get": flag_get,
            "world": int(info.get("world", 1)),
            "stage": int(info.get("stage", 1)),
            "retina_k1_kanten": k1,
            "retina_k2_bewegung": k2,
            "retina_k3_salienz": k3,
            "retina_k4_fovea": k4_fovea,
            "retina_k4_farbton": k4_farbton,
            "akustik_16": akustik_16,
        }


def spiele_mit_gehirn(socket_pfad: str = WELT_CFG["socket_pfad"], render_gui: bool = True, max_sekunden: int = 0, mp4_pfad: str = ""):
    import subprocess
    ffmpeg_proc = None
    if mp4_pfad:
        os.makedirs(os.path.dirname(mp4_pfad), exist_ok=True)
        ffmpeg_proc = subprocess.Popen(
            [
                "ffmpeg", "-y", "-f", "rawvideo", "-vcodec", "rawvideo",
                "-s", "256x240", "-pix_fmt", "rgb24", "-r", "30", "-i", "-",
                "-vf", "scale=512:480:flags=neighbor", "-c:v", "libx264",
                "-pix_fmt", "yuv420p", "-preset", "ultrafast", mp4_pfad
            ],
            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True
        )
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    for _ in range(50):
        try:
            sock.connect(socket_pfad)
            break
        except (FileNotFoundError, ConnectionRefusedError):
            time.sleep(0.1)
    else:
        raise RuntimeError(f"Gehirn-Socket {socket_pfad} nicht erreichbar!")

    welt = MarioWeltAdapter(render_gui=render_gui)
    paket = welt.reset()
    speed_faktor, gui_render_jeden = lade_gehirn_welt_speed()
    print(f"[WELT] Geschwindigkeit: speed_faktor={speed_faktor}x | gui_render_jeden={gui_render_jeden} (aus GEHIRN/config.toml)")
    speed_faktor, gui_render_jeden = lade_gehirn_welt_speed()
    print(f"[WELT] speed_faktor={speed_faktor}x | gui_render_jeden={gui_render_jeden}")
    start_zeit = time.time()
    takt = 0
    sprung_takte = 0

    try:
        while True:
            if max_sekunden > 0 and (time.time() - start_zeit) >= max_sekunden:
                break

            sock.sendall(packe_sinnes_frame(
                paket["x_pos"], paket["x_screen"], paket["y_fuss"], paket["delta_x"], paket["delta_y"],
                paket["auf_boden"], paket["status"], paket["status_wechsel"], paket["delta_life"],
                paket["delta_score"], paket["delta_coins"], paket["time"], paket["flag_get"],
                paket["retina_k1_kanten"], paket["retina_k2_bewegung"], paket["retina_k3_salienz"],
                paket["retina_k4_fovea"], paket["retina_k4_farbton"], paket["akustik_16"]
            ))
            try:
                antwort = lese_motor_frame(sock)
            except ConnectionResetError:
                print("[WARNUNG] Gehirn-Socket kurz unterbrochen, verbinde neu...")
                sock.close(); time.sleep(0.5)
                sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                sock.connect(socket_pfad)
                continue
            wunsch_aktion = int(antwort.get("aktion", 1))

            t_start = time.perf_counter()
            welt.render_gui = render_gui and ((takt % gui_render_jeden) == 0)
            paket, _, done = welt.schritt_30hz(wunsch_aktion)
            if speed_faktor > 0:
                ziel_hz = 30.0 * speed_faktor
                rest = (1.0 / ziel_hz) - (time.perf_counter() - t_start)
                if rest > 0:
                    time.sleep(rest)
            if ffmpeg_proc is not None and ffmpeg_proc.stdin is not None and welt.vorher_luma is not None:
                try:
                    rgb_now = welt.env.unwrapped.screen
                    ffmpeg_proc.stdin.write(np.ascontiguousarray(rgb_now, dtype=np.uint8).tobytes()); ffmpeg_proc.stdin.flush()
                except Exception:
                    pass
            takt += 1
            if wunsch_aktion in (2, 4, 6, 8):
                sprung_takte += 1
            if takt % 30 == 0:
                print(
                    f"[t={takt//30:03d}s] W{paket.get('world',1)}-{paket.get('stage',1)} x={paket['x_pos']:4d} | aktion={f"M{antwort.get('maske',0):02X}":8s} ({f"A{antwort.get('aktion',0):02d}":13s}) | spr={sprung_takte:2d}/30 | mem={antwort.get('erinnerungen',0):2d} | lob={antwort.get('lob',0):2d} | tadel={antwort.get('tadel',0):2d} | echo={'JA' if antwort.get('echo_aktiv') else '--'} "
                    f"| gedanke='{antwort.get('gedanke')}'"
                )
                sprung_takte = 0
            game_over = False
            try:
                game_over = int(welt._ram()[0x0770]) == 3
            except Exception:
                pass
            ziel_level = str(WELT_CFG.get("level", ""))
            level_verlassen = False
            if "-1-1-" in ziel_level and (paket.get("world", 1) != 1 or paket.get("stage", 1) != 1):
                level_verlassen = True
            elif "-1-2-" in ziel_level and (paket.get("world", 1) != 1 or paket.get("stage", 1) != 2):
                level_verlassen = True
            if done or game_over or level_verlassen or bool(antwort.get("erschoepft_tod", False)):
                paket = welt.reset()
    except KeyboardInterrupt:
        print("[STOP] Per Strg+C beendet.")
    except Exception as exc:
        import traceback
        print(f"[FEHLER] Spielschleife abgebrochen: {exc}")
        traceback.print_exc()
    finally:
        print(f"[DIAGNOSE] Schleife verlassen bei takt={takt}, zeit={time.time()-start_zeit:.1f}s")
        if ffmpeg_proc is not None:
            try:
                if ffmpeg_proc.stdin:
                    ffmpeg_proc.stdin.close()
                ffmpeg_proc.wait(timeout=5)
                print(f"MP4 gespeichert: {mp4_pfad}")
            except Exception:
                pass
        sock.close()
        welt.env.close()


if __name__ == "__main__":
    import sys
    if "--lauf" in sys.argv:
        gui = "--headless" not in sys.argv
        mp4 = ""
        sek = 0
        for i, arg in enumerate(sys.argv):
            if arg == "--mp4" and i + 1 < len(sys.argv):
                mp4 = sys.argv[i + 1]
            elif arg == "--sekunden" and i + 1 < len(sys.argv):
                sek = int(sys.argv[i + 1])
        spiele_mit_gehirn(render_gui=gui, max_sekunden=sek, mp4_pfad=mp4)
    else:
        welt = MarioWeltAdapter(render_gui=False)
        paket = welt.reset()
        for takt in range(60):
            aktion = 4 if (takt % 20) < 10 else 3
            paket, _, done = welt.schritt_30hz(aktion)
            if done:
                paket = welt.reset()
        print(f"mario_welt.py ok | x_pos={paket['x_pos']} | x_screen={paket['x_screen']} | y_fuss={paket['y_fuss']} | auf_boden={paket['auf_boden']}")
