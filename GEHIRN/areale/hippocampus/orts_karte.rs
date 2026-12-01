//! Kognitive Landkarte (Orts-Sektoren, Routen-Pfad & Vorausschau).

use super::gemeinsam::typen::OrtsZelle;

pub fn schaerfe_karte(orts_karte: &mut [OrtsZelle]) {
    for zelle in orts_karte.iter_mut() {
        zelle.schmerz = zelle.schmerz.saturating_sub(1);
        zelle.segen = zelle.segen.saturating_sub(1);
        zelle.wand = zelle.wand.saturating_sub(1);
    }
}

pub fn aktualisiere_karte(orts_karte: &mut Vec<OrtsZelle>, x_pos: i32, auf_boden: bool, impuls: i32, stillstand: bool) {
    if orts_karte.len() < 256 * 3 {
        orts_karte.resize(256 * 3, OrtsZelle::default());
    }
    let sx = (x_pos.max(0) as usize / 16).min(255);
    let sy = if auf_boden { 2 } else { 0 };
    if let Some(z) = orts_karte.get_mut(sy * 256 + sx) {
        z.besuche = z.besuche.saturating_add(1);
        if impuls >= 24 {
            z.segen = z.segen.saturating_add(2).min(30);
        }
    }
    if stillstand {
        let tx = (sx + 1).min(255);
        if let Some(z) = orts_karte.get_mut(1 * 256 + tx) {
            z.wand = z.wand.saturating_add(1).min(30);
        }
    }
}

pub fn berechne_routen_pfad(orts_karte: &[OrtsZelle], x_pos: i32) -> [(i32, i32, i32); 8] {
    let sx = (x_pos.max(0) as usize / 16).min(255);
    let mut pfad = [(0_i32, 0_i32, 0_i32); 8];
    for i in 0..8 {
        let tx = (sx + i + 1).min(255);
        let mut g = 0_i32;
        let mut s = 0_i32;
        let mut w = 0_i32;
        if let Some(zb) = orts_karte.get(2 * 256 + tx) {
            g += i32::from(zb.schmerz);
            s += i32::from(zb.segen);
        }
        if let Some(zm) = orts_karte.get(1 * 256 + tx) {
            g += i32::from(zm.schmerz);
            w += i32::from(zm.wand);
        }
        if let Some(zo) = orts_karte.get(tx) {
            s += i32::from(zo.segen);
            w += i32::from(zo.wand);
        }
        pfad[i] = (g, s, w);
    }
    pfad
}

pub fn berechne_orts_vorausschau(orts_karte: &[OrtsZelle], x_pos: i32) -> (i32, i32, i32) {
    let sx = (x_pos.max(0) as usize / 16).min(255);
    let mut gefahr = 0_i32;
    let mut segen = 0_i32;
    let mut wand = 0_i32;
    for dx in 1..=3 {
        let tx = (sx + dx).min(255);
        if let Some(zb) = orts_karte.get(2 * 256 + tx) {
            gefahr += i32::from(zb.schmerz);
            segen += i32::from(zb.segen);
        }
        if let Some(zm) = orts_karte.get(1 * 256 + tx) {
            gefahr += i32::from(zm.schmerz);
            wand += i32::from(zm.wand);
        }
        if let Some(zo) = orts_karte.get(tx) {
            segen += i32::from(zo.segen);
        }
    }
    (gefahr.min(20), segen.min(20), wand.min(20))
}
