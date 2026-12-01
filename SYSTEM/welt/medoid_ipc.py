#!/usr/bin/env python3
"""Null-JSON Binaer-IPC (5208 Bytes hin / 208 Bytes zurueck) fuer Mario & NCA-Welt."""
import struct
import numpy as np

STATUS_MAP = {"small": 0, "tall": 1, "fireball": 2, "star": 3}

def packe_sinnes_frame(
    x_pos, x_screen, y_fuss, delta_x, delta_y, auf_boden,
    status, status_wechsel, delta_life, delta_score, delta_coins,
    time_left, flag_get, k1, k2, k3, k4, ft, akustik_16
) -> bytes:
    st_code = status if isinstance(status, int) else STATUS_MAP.get(str(status), 0)
    hdr = struct.pack(
        "<18i",
        int(x_pos), int(x_screen), int(y_fuss), int(delta_x), int(delta_y),
        1 if auf_boden else 0, int(st_code), int(status_wechsel),
        int(delta_life), int(delta_score), int(delta_coins),
        int(time_left), 1 if flag_get else 0,
        0, 0, 0, 0, 0
    )
    b_k1 = np.clip(np.asarray(k1, dtype=np.int32).reshape(1024), 0, 255).astype(np.uint8).tobytes()
    b_k2 = np.clip(np.asarray(k2, dtype=np.int32).reshape(1024), 0, 255).astype(np.uint8).tobytes()
    b_k3 = np.clip(np.asarray(k3, dtype=np.int32).reshape(1024), 0, 255).astype(np.uint8).tobytes()
    b_k4 = np.clip(np.asarray(k4, dtype=np.int32).reshape(1024), -128, 127).astype(np.int8).tobytes()
    b_ft = np.clip(np.asarray(ft, dtype=np.int32).reshape(1024), 0, 255).astype(np.uint8).tobytes()
    b_ak = np.clip(np.asarray(akustik_16, dtype=np.int32).reshape(16), 0, 255).astype(np.uint8).tobytes()
    return hdr + b_k1 + b_k2 + b_k3 + b_k4 + b_ft + b_ak

def lese_motor_frame(sock) -> dict:
    buf = bytearray()
    while len(buf) < 208:
        chunk = sock.recv(208 - len(buf))
        if not chunk:
            raise ConnectionResetError("Gehirn-Socket geschlossen")
        buf.extend(chunk)
    aktion, maske, echo_aktiv, erschoepft_tod = struct.unpack_from("<4B", buf, 0)
    energie, wut, neugier, stimmung, dopa, adre, sero, ach = struct.unpack_from("<8i", buf, 4)
    erinnerungen, lob, tadel = struct.unpack_from("<3Q", buf, 36)
    (takt_nr,) = struct.unpack_from("<I", buf, 60)
    key_words = np.frombuffer(buf, dtype="<u8", count=16, offset=64)
    key_bits = np.unpackbits(key_words.view(np.uint8), bitorder="little").reshape(32, 32)
    bus_band = list(struct.unpack_from("<6B", buf, 192))
    kolumnen = list(struct.unpack_from("<4B", buf, 198))
    (pfc_plan,) = struct.unpack_from("<B", buf, 202)
    return {
        "aktion": int(aktion),
        "maske": int(maske),
        "echo_aktiv": bool(echo_aktiv),
        "erschoepft_tod": bool(erschoepft_tod),
        "energie": int(energie),
        "wut": int(wut),
        "neugier": int(neugier),
        "stimmung": int(stimmung),
        "dopamin": int(dopa),
        "adrenalin": int(adre),
        "serotonin": int(sero),
        "acetylcholin": int(ach),
        "erinnerungen": int(erinnerungen),
        "lob": int(lob),
        "tadel": int(tadel),
        "takt_nr": int(takt_nr),
        "key_bits": key_bits,
        "bus_band": bus_band,
        "kolumnen": kolumnen,
        "pfc_plan": int(pfc_plan),
    }
