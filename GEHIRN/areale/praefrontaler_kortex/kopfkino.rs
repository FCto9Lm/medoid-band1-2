//! Kopfkino: Gedankliche Simulation von Funktionsklonen ueber die naechsten Kartensektoren.

use std::collections::{HashMap, VecDeque};
use super::gemeinsam::funktions_klon::{PfcFunktionsKlon, kombiniere_funktionen};
use super::gemeinsam::orts_gedaechtnis::OrtsWegEintrag;

pub fn bewerte_klon_auf_pfad(klon: &PfcFunktionsKlon, pfad: &[(i32, i32, i32); 8]) -> u64 {
    let mut score = 0_u64;
    let gesamt = klon.gesamt_takte();
    let mut hat_hohen_sprung = false;
    let mut sprung_takte_ges = 0_u16;
    let n = klon.anzahl_funktionen.clamp(1, 3);
    for s in 0..n {
        if (klon.funktionen[s] & 0x04) != 0 {
            sprung_takte_ges = sprung_takte_ges.saturating_add(klon.dauer_takte[s]);
            if klon.dauer_takte[s] >= 7 || (klon.funktionen[s] & 0x30) != 0 {
                hat_hohen_sprung = true;
            }
        }
    }
    for t in 0..gesamt.min(18) {
        let f = klon.aktive_funktion(t).unwrap_or(0);
        let schritt_idx = ((t as usize) / 2).min(7);
        let (gefahr, segen, wand) = pfad[schritt_idx];
        let springt = (f & 0x04) != 0;
        let sprintet = (f & 0x10) != 0;
        let vorwaerts = (f & 0x01) != 0;
        let rueckwaerts = (f & 0x02) != 0;
        let duckt = (f & 0x08) != 0;
        let stoppt = (f & 0x1F) == 0;

        if (wand >= 2 || gefahr >= 3) && springt {
            score += 1_600;
            if sprintet {
                score += 600;
            }
        }
        let senkrecht_sprung = (f & 0x04) != 0 && (f & 0x01) == 0;
        if wand >= 5 && senkrecht_sprung {
            score += 1_900;
        }
        if wand >= 6 && hat_hohen_sprung {
            score += 1_300;
        }
        if wand >= 5 && rueckwaerts {
            score += 1_500;
        }
        if gefahr >= 3 && stoppt {
            score += 1_400;
        }
        if (segen >= 2 || wand >= 2) && duckt {
            score += 1_400;
        }
        if wand < 2 && gefahr < 3 && (vorwaerts || stoppt) {
            score += 900;
        }
        if segen >= 2 && (springt || vorwaerts) {
            score += 850;
        }
    }
    if sprung_takte_ges >= 8 {
        score += 800;
    }
    score / (n as u64).max(1)
}

pub fn waehle_kopfkino_route(
    klone: &mut [PfcFunktionsKlon],
    orts_gedaechtnis: &HashMap<(usize, i32), OrtsWegEintrag>,
    gescheiterte: &[(i32, usize)],
    plan_spur: &mut VecDeque<usize>,
    level_slot: usize,
    x_pos: i32,
    pfad: &[(i32, i32, i32); 8],
) -> Option<(usize, Option<usize>)> {
    if !pfad[1..6].iter().any(|&(g, s, w)| w >= 3 || g >= 4 || s >= 3) {
        return None;
    }
    let sek32 = x_pos.max(0) / 32;
    let orts_eintrag = orts_gedaechtnis.get(&(level_slot, sek32)).copied();
    let mut bester_idx = None;
    let mut bester_score = 2_800_u64;

    for (i, k) in klone.iter().enumerate() {
        if gescheiterte.contains(&(sek32, i)) {
            continue;
        }
        let pfad_fit = bewerte_klon_auf_pfad(k, pfad);
        if pfad_fit == 0 {
            continue;
        }
        let orts_bonus = match orts_eintrag {
            Some(e) if e.klon_idx == i => (12_000 * e.zuverlaessigkeit_1k()) / 1000,
            _ => 0,
        };
        let entdecker_bonus = if k.nutzungen < 13 { ((13 - k.nutzungen) as u64) * 220 } else { 0 };
        let basis_quote = k.erfolgs_quote_1k() * 3;
        let reife_gauss = crate::chemie::gauss_mitte_promille(k.nutzungen.min(500) as i32, 60, 180).max(350) as u64;
        let gesamt = pfad_fit + orts_bonus + (basis_quote * reife_gauss) / 1000 + entdecker_bonus;
        if gesamt > bester_score {
            bester_score = gesamt;
            bester_idx = Some(i);
        }
    }

    let idx = bester_idx?;
    let haupt_f0 = klone[idx].funktionen[0];
    let ko_idx = klone
        .iter()
        .enumerate()
        .filter(|&(i, k)| {
            let kf0 = k.funktionen[0];
            i != idx && kf0 != haupt_f0 && (k.erfolge > 0 || k.nutzungen < 13) && bewerte_klon_auf_pfad(k, pfad) > 0
        })
        .max_by_key(|&(_, k)| bewerte_klon_auf_pfad(k, pfad) + k.erfolgs_quote_1k())
        .map(|(i, _)| i)
        .filter(|&i| {
            let kf0 = klone[i].funktionen[0];
            ((haupt_f0 & 0x04) != 0 && (kf0 & 0x04) != 0) || kombiniere_funktionen(haupt_f0, kf0) != haupt_f0
        });

    if let Some(k) = klone.get_mut(idx) {
        k.nutzungen = k.nutzungen.saturating_add(1);
    }
    if plan_spur.len() >= 6 {
        plan_spur.pop_front();
    }
    plan_spur.push_back(idx);
    Some((idx, ko_idx))
}
