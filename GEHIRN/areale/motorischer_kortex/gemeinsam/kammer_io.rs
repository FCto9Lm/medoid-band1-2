//! Gemeinsame Kanal-Masken, Code-Uebersetzung und 16x16-Kammer-Operationen.

use nca_core::{BREITE, NcaRaum, ZELLEN};

pub const KANAL_VORN: u8     = 0x01;
pub const KANAL_ZURUECK: u8  = 0x02;
pub const KANAL_OBEN: u8     = 0x04;
pub const KANAL_UNTEN: u8    = 0x08;
pub const KANAL_SPANNUNG: u8 = 0x10;
pub const MAX_MOTOR_KLONE: usize = 16;

pub const ALLE_KANAELE: [u8; 5] = [
    KANAL_VORN,
    KANAL_ZURUECK,
    KANAL_OBEN,
    KANAL_UNTEN,
    KANAL_SPANNUNG,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorEbene {
    LaufenSprinten,
    StoppenDucken,
    Springen,
}

impl MotorEbene {
    pub fn aus_maske(maske: u8) -> Self {
        if (maske & KANAL_OBEN) != 0 {
            MotorEbene::Springen
        } else if maske == 0 || (maske & KANAL_UNTEN) != 0 {
            MotorEbene::StoppenDucken
        } else {
            MotorEbene::LaufenSprinten
        }
    }

    pub fn kuerzel(self) -> &'static str {
        match self {
            MotorEbene::LaufenSprinten => "LAUF",
            MotorEbene::StoppenDucken => "HALT",
            MotorEbene::Springen => "SPRG",
        }
    }
}

pub fn maske_zu_welt_id(maske: u8) -> u8 {
    let mut vorn = (maske & KANAL_VORN) != 0;
    let mut zurueck = (maske & KANAL_ZURUECK) != 0;
    if vorn && zurueck {
        vorn = false;
        zurueck = false;
    }
    let oben = (maske & KANAL_OBEN) != 0;
    let unten = (maske & KANAL_UNTEN) != 0;
    let spannung = (maske & KANAL_SPANNUNG) != 0;

    if unten && !oben { return 7; }
    if vorn && oben && spannung { return 4; }
    if vorn && oben { return 2; }
    if vorn && spannung { return 3; }
    if vorn { return 1; }
    if zurueck && oben { return 6; }
    if zurueck { return 5; }
    if oben { return 8; }
    if spannung { return 9; }
    0
}

pub fn maske_zu_code(maske: u8) -> String {
    format!("M{:02X}", maske & 0x1F)
}

pub fn code_zu_maske(text: &str) -> Option<u8> {
    let trimmed = text.trim().trim_matches(&['[', ']', ' '][..]);
    if let Some(hex) = trimmed.strip_prefix('M') {
        if hex.len() == 2 {
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                return Some(v & 0x1F);
            }
        }
    }
    if let Some(dec) = trimmed.strip_prefix('m') {
        if let Ok(v) = dec.parse::<u8>() {
            return Some(v & 0x1F);
        }
    }
    let low = trimmed.to_lowercase();
    if low.contains("run-jump") || low.contains("hole") {
        Some(KANAL_VORN | KANAL_OBEN | KANAL_SPANNUNG)
    } else if low.contains("jump-left") {
        Some(KANAL_ZURUECK | KANAL_OBEN)
    } else if low.contains("duck") || low.contains("down") {
        Some(KANAL_UNTEN)
    } else if low.contains("left") || low.contains("back") {
        if low.contains("jump") || low.contains("up") {
            Some(KANAL_ZURUECK | KANAL_OBEN)
        } else {
            Some(KANAL_ZURUECK)
        }
    } else if low.contains("jump") || low.contains("stone") || low.contains("enemy") || low.contains("box") {
        Some(KANAL_VORN | KANAL_OBEN)
    } else if low.contains("up") {
        Some(KANAL_OBEN)
    } else if low.contains("shoot") || low.contains("fire") {
        Some(KANAL_SPANNUNG)
    } else if low.contains("run") || low.contains("fast") {
        Some(KANAL_VORN | KANAL_SPANNUNG)
    } else if low.contains("stand") || low.contains("wait") || low.contains("stop") {
        Some(0)
    } else if low.contains("right") || low.contains("forward") || low.contains("path")
        || low.contains("star") || low.contains("coin")
    {
        Some(KANAL_VORN)
    } else {
        None
    }
}

pub fn zone_fuer_kanal(kanal_idx: usize) -> (usize, usize, usize, usize) {
    match kanal_idx {
        0 => (8, 22, 20, 32),
        1 => (10, 22, 0, 10),
        2 => (0, 12, 12, 26),
        3 => (22, 32, 10, 22),
        _ => (12, 20, 12, 20),
    }
}

pub fn addiere_kanal_reiz(reiz: &mut [i32; ZELLEN], kanal_idx: usize, delta: i32) {
    let (y0, y1, x0, x1) = zone_fuer_kanal(kanal_idx);
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = y * BREITE + x;
            reiz[idx] = (reiz[idx] + delta).clamp(-24, 24);
        }
    }
}

pub fn errege_kammer_maske(kammer: &mut NcaRaum, maske: u8, staerke: i32) {
    let mut reiz = [0_i32; ZELLEN];
    for k in 0..5 {
        if (maske & (1 << k)) != 0 {
            addiere_kanal_reiz(&mut reiz, k, staerke);
        }
    }
    kammer.takt(&reiz, 0);
}

pub fn lese_aktive_kammer_maske(kammer: &NcaRaum, min_aktive_pro_zone: u32) -> u8 {
    let mut counts = [0_u32; 5];
    for k in 0..5 {
        let (y0, y1, x0, x1) = zone_fuer_kanal(k);
        let mut aktive = 0_u32;
        for y in y0..y1 {
            for x in x0..x1 {
                aktive += u32::from(kammer.aktiv[y * BREITE + x]);
            }
        }
        counts[k] = aktive;
    }
    let mut maske = 0_u8;
    if counts[0] >= min_aktive_pro_zone || counts[1] >= min_aktive_pro_zone {
        if counts[0] >= counts[1] { maske |= KANAL_VORN; } else { maske |= KANAL_ZURUECK; }
    }
    if counts[2] >= min_aktive_pro_zone || counts[3] >= min_aktive_pro_zone {
        if counts[2] >= counts[3] { maske |= KANAL_OBEN; } else { maske |= KANAL_UNTEN; }
    }
    if counts[4] >= min_aktive_pro_zone {
        maske |= KANAL_SPANNUNG;
    }
    maske
}

pub fn lese_zonen_kandidat(kammer: &NcaRaum) -> u8 {
    let mut zonen_sum = [0_i32; 5];
    for k in 0..5 {
        let (y0, y1, x0, x1) = zone_fuer_kanal(k);
        let mut sum = 0_i32;
        for y in y0..y1 {
            for x in x0..x1 {
                sum += kammer.zellen[y * BREITE + x];
            }
        }
        zonen_sum[k] = sum;
    }
    let mut maske = 0_u8;
    if zonen_sum[0] > 0 || zonen_sum[1] > 0 {
        if zonen_sum[0] >= zonen_sum[1] { maske |= KANAL_VORN; } else { maske |= KANAL_ZURUECK; }
    }
    if zonen_sum[2] > 0 || zonen_sum[3] > 0 {
        if zonen_sum[2] >= zonen_sum[3] { maske |= KANAL_OBEN; } else { maske |= KANAL_UNTEN; }
    }
    if zonen_sum[4] > 0 {
        maske |= KANAL_SPANNUNG;
    }
    maske
}
