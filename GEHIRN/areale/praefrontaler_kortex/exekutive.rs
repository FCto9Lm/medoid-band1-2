//! Exekutive Steuerung: Explorations-Klonwahl & Botenstoff-Modulation pro Modus.

use std::collections::VecDeque;
use super::ExekutivModus;
use super::gemeinsam::funktions_klon::{PfcFunktionsKlon, kombiniere_funktionen};

pub fn waehle_explorations_klon(
    klone: &mut [PfcFunktionsKlon],
    gescheiterte: &[(i32, usize)],
    plan_spur: &mut VecDeque<usize>,
    takt_zaehler: u64,
    x_pos: i32,
    takte_ohne_fortschritt: u32,
    basis_boten: [i32; 5],
) -> Option<(usize, Option<usize>)> {
    if klone.is_empty() {
        return None;
    }
    let seed = takt_zaehler.wrapping_mul(41).wrapping_add(x_pos.unsigned_abs() as u64);
    let mut bester_idx = 0_usize;
    let mut bester_score = u64::MIN;
    let sek32_jetzt = x_pos.max(0) / 32;

    for (i, k) in klone.iter().enumerate() {
        if gescheiterte.contains(&(sek32_jetzt, i)) {
            continue;
        }
        let rueckzug_schub = if (k.funktionen[0] & 0x02) != 0 && takte_ohne_fortschritt >= 34 {
            let zeit_gauss = crate::chemie::gauss_mitte_promille(takte_ohne_fortschritt.min(400) as i32, 110, 55);
            let quote = if k.erfolge + k.tadel == 0 { 500 } else { k.erfolgs_quote_1k() as i32 };
            let erfolg_gauss = crate::chemie::gauss_mitte_promille(quote, 750, 420);
            (((zeit_gauss * erfolg_gauss) / 1000) as u64 * 5_500) / 1000
        } else {
            0
        };
        let frisch_gauss = crate::chemie::gauss_mitte_promille(k.nutzungen.min(40) as i32, 0, 8) as u64;
        let erk = if k.nutzungen == 0 && takte_ohne_fortschritt >= 45 {
            45_000
        } else {
            (frisch_gauss * 14_000) / 1000
        };
        let ort_schaerfe = crate::chemie::gauss_mitte_promille(takte_ohne_fortschritt.min(240) as i32, 0, 48) as u64;
        let heisenberg_breite = 450 + ((1000 - ort_schaerfe) * 4_500) / 1000;
        let streu = (seed.wrapping_add((i as u64) * 37)) % heisenberg_breite.max(1);
        let d_boost = (basis_boten.first().copied().unwrap_or(100).max(60) as u64) / 25;
        let basis = k.erfolgs_quote_1k() * d_boost;
        let hab_gauss = crate::chemie::gauss_mitte_promille(k.nutzungen.min(400) as i32, 0, 65).max(80) as u64;
        let score = (basis * hab_gauss) / 1000 + erk + streu + rueckzug_schub;
        if score > bester_score {
            bester_score = score;
            bester_idx = i;
        }
    }

    let haupt_f0 = klone[bester_idx].funktionen[0];
    let ko_idx = klone
        .iter()
        .enumerate()
        .filter(|&(i, k)| {
            i != bester_idx
                && k.erfolge > 0
                && (((haupt_f0 & 0x04) != 0 && (k.funktionen[0] & 0x04) != 0)
                    || kombiniere_funktionen(haupt_f0, k.funktionen[0]) != haupt_f0)
        })
        .max_by_key(|&(_, k)| k.erfolgs_quote_1k())
        .map(|(i, _)| i);

    if let Some(k) = klone.get_mut(bester_idx) {
        k.nutzungen = k.nutzungen.saturating_add(1);
    }
    if plan_spur.len() >= 6 {
        plan_spur.pop_front();
    }
    plan_spur.push_back(bester_idx);
    Some((bester_idx, ko_idx))
}

pub fn moduliere_botenstoffe(modus: ExekutivModus, aktiver_klon: Option<usize>, basis_boten: [i32; 5]) -> ([i32; 5], i32) {
    let mut mod_boten = basis_boten;
    let neugier_schub = match modus {
        ExekutivModus::Fokus | ExekutivModus::Kopfkino => {
            mod_boten[2] = (mod_boten[2] + 4).clamp(50, 150);
            0
        }
        ExekutivModus::Exploration => {
            mod_boten[0] = (mod_boten[0] + 8).clamp(50, 150);
            mod_boten[1] = (mod_boten[1] + 6).clamp(50, 150);
            if aktiver_klon.is_some() { 1 } else { 2 }
        }
        ExekutivModus::Konsolidierung => {
            mod_boten[3] = (mod_boten[3] + 10).clamp(50, 150);
            mod_boten[4] = (mod_boten[4] + 10).clamp(50, 150);
            0
        }
    };
    (mod_boten, neugier_schub)
}
