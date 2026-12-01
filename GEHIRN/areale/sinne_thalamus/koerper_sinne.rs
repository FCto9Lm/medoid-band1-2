//! Koerper- & Bewegungs-Sinne (Kolumne 2: Pace, Kolumne 3: Posture & Stimmung).

use nca_core::{BREITE, ZELLEN};
use super::gemeinsam::typen::WeltSinnesPaket;

pub fn baue_pace_reize(paket: &WeltSinnesPaket) -> [[i32; ZELLEN]; 4] {
    let mut r0 = [0_i32; ZELLEN];
    let mut r1 = [0_i32; ZELLEN];
    let mut r2 = [0_i32; ZELLEN];
    let mut r3 = [0_i32; ZELLEN];

    let dx_reiz = if paket.delta_x > 0 {
        let gang_g = crate::chemie::gauss_mitte_promille(paket.delta_x.min(10), 3, 2);
        (3 + (gang_g * 5) / 1000).clamp(3, 8)
    } else if paket.delta_x < 0 {
        -4
    } else {
        -6
    };
    let schwung_g = if paket.delta_x > 0 {
        crate::chemie::gauss_mitte_promille(paket.delta_x.min(10), 5, 3)
    } else {
        0
    };
    r0.fill(dx_reiz);
    r1.fill((paket.delta_y.abs() * 2).clamp(0, 8));
    r2.fill(((schwung_g * 8) / 1000).clamp(1, 8));
    r3.fill(if paket.delta_x == 0 { -6 } else { 2 });
    [r0, r1, r2, r3]
}

pub fn baue_posture_reize(
    paket: &WeltSinnesPaket,
    stimmungs_nachklang: i32,
    leben_nr: u32,
    lebenszeit_takte: u64,
) -> [[i32; ZELLEN]; 4] {
    let mut r0 = [0_i32; ZELLEN];
    let mut r1 = [0_i32; ZELLEN];
    let mut r2 = [0_i32; ZELLEN];
    let mut r3 = [0_i32; ZELLEN];

    let kraft = match paket.status_code { 0 => 2, 1 => 6, _ => 8 };
    r0.fill(kraft);
    r1.fill(if paket.auf_boden { 5 } else { 2 });
    r2.fill(((paket.energie * 8) / 100).clamp(0, 8));
    let zeit_g = crate::chemie::gauss_mitte_promille(paket.time_left.clamp(0, 250), 0, 90);
    let ruhe_g = crate::chemie::gauss_mitte_promille(paket.wut, 0, 5);
    r3.fill((2 + ((zeit_g.max(1000 - ruhe_g) * 6) / 1000)).clamp(2, 8));

    let mut posture = [r0, r1, r2, r3];
    let stimmung_pegel = (stimmungs_nachklang.abs() / 15).clamp(0, 8);
    if stimmung_pegel > 0 {
        let y_range = if stimmungs_nachklang > 0 { 0..8 } else { 24..32 };
        for k in 0..4 {
            for y in y_range.clone() {
                for x in 0..BREITE {
                    let cell = y * BREITE + x;
                    posture[k][cell] = (posture[k][cell] + stimmung_pegel).clamp(-24, 24);
                }
            }
        }
    }
    if paket.wut > 0 {
        let wut_reiz = paket.wut.clamp(1, 12);
        for k in 0..4 {
            for y in [4_usize, 5, 10, 11] {
                for x in 0..BREITE {
                    let cell = y * BREITE + x;
                    posture[k][cell] = (posture[k][cell] + wut_reiz).clamp(-24, 24);
                }
            }
        }
    }
    let klon_spalte = paket.aktiver_klon % BREITE;
    let neugier_breite = (paket.neugier.max(0) as usize).min(BREITE);
    let leben_spalte = (leben_nr as usize) % BREITE;
    let zeit_spalte = ((lebenszeit_takte / 90) % (BREITE as u64)) as usize;
    for k in 0..4 {
        let ik = 11 * BREITE + klon_spalte;
        posture[k][ik] = (posture[k][ik] + 6).clamp(-24, 24);
        for x in 0..neugier_breite {
            let inx = 12 * BREITE + x;
            posture[k][inx] = (posture[k][inx] + 4).clamp(-24, 24);
        }
        let il = 13 * BREITE + leben_spalte;
        posture[k][il] = (posture[k][il] + 5).clamp(-24, 24);
        for y in 12..20 {
            let iz = y * BREITE + zeit_spalte;
            posture[k][iz] = (posture[k][iz] + 4).clamp(-24, 24);
        }
    }
    posture
}
