//! Ebene 3: Horizontal-Antrieb (Laufen, Sprinten, Anlauf & Schwung-Aufbau).

use nca_core::{ZELLEN, Zustand2Bit};
use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::kammer_io::{KANAL_SPANNUNG, KANAL_VORN, KANAL_ZURUECK, addiere_kanal_reiz};

pub fn steuere_horizontal(
    snap: &LatestSnapshot,
    reiz: &mut [i32; ZELLEN],
    dopa: i32,
    energie: i32,
    wut: i32,
    ort_feststeck_takte: u32,
    orts_hinweis: (i32, i32, i32),
    sprung_muede: i32,
    letzte_maske: u8,
) {
    let energie_gauss = crate::chemie::gauss_mitte_promille(energie, 75, 35);
    let ruhe_gauss = crate::chemie::gauss_mitte_promille(wut, 0, 5);
    let lauf_wohlfuehl = ((energie_gauss * ruhe_gauss) / 1000 * 6) / 1000;

    if orts_hinweis.0 > 0 || orts_hinweis.2 > 2 || snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig {
        addiere_kanal_reiz(reiz, 4, -14);
    }
    addiere_kanal_reiz(reiz, 0, 2 + lauf_wohlfuehl);

    if snap.sektoren.vorderraum == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_vorne == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig
    {
        let sprung_muede_bonus = if sprung_muede >= 4 { 6 } else { 0 };
        let vorn_trieb = (((13 + sprung_muede_bonus) * dopa) / 100).max(7);
        addiere_kanal_reiz(reiz, 0, vorn_trieb);
        addiere_kanal_reiz(reiz, 1, -8);
        addiere_kanal_reiz(reiz, 4, -6);
    } else if snap.sektoren.vorderraum == Zustand2Bit::Alarm && ort_feststeck_takte >= 21 && snap.auf_boden {
        let sog = 14 + wut.max(0);
        addiere_kanal_reiz(reiz, 0, -sog);
        if snap.sektoren.ruecken == Zustand2Bit::Ruhig {
            addiere_kanal_reiz(reiz, 1, sog);
        }
    }

    if orts_hinweis.1 >= 3 && orts_hinweis.0 < 3 {
        let zug_kanal = if (letzte_maske & KANAL_ZURUECK) != 0 && snap.sektoren.ruecken == Zustand2Bit::Ruhig { 1 } else { 0 };
        addiere_kanal_reiz(reiz, zug_kanal, 6);
    }
}

pub fn pruefe_kleinhirn_schwung(
    snap: &LatestSnapshot,
    wunsch_maske: u8,
    vorwaerts_fluss: u8,
    energie: i32,
    orts_hinweis: (i32, i32, i32),
) -> Option<u8> {
    if wunsch_maske == KANAL_VORN
        && snap.auf_boden
        && snap.sektoren.vorderraum == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_vorne == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig
        && orts_hinweis.0 == 0
        && orts_hinweis.2 <= 2
    {
        let fluss_gauss = crate::chemie::gauss_mitte_promille(vorwaerts_fluss as i32, 14, 7);
        let kraft_gauss = crate::chemie::gauss_mitte_promille(energie, 80, 30);
        if (fluss_gauss * kraft_gauss) / 1000 >= 480 {
            return Some(wunsch_maske | KANAL_SPANNUNG);
        }
    }
    None
}

use super::gemeinsam::kammer_io::{KANAL_OBEN, maske_zu_code};

pub fn berechne_energie_und_fluss(
    snap: &LatestSnapshot,
    wunsch_maske: u8,
    energie: i32,
    vorwaerts_fluss: &mut u8,
    lauf_schritt_zaehler: &mut u8,
    wut: &mut i32,
    energie_sprung_kosten: i32,
    energie_erholung_takt: i32,
    energie_lauf_schub: i32,
) -> i32 {
    if (wunsch_maske & KANAL_VORN) != 0 && (wunsch_maske & KANAL_ZURUECK) == 0 {
        *vorwaerts_fluss = vorwaerts_fluss.saturating_add(1).min(30);
    } else if wunsch_maske != 0 {
        *vorwaerts_fluss = 0;
    }

    let will_sprung = (wunsch_maske & KANAL_OBEN) != 0;
    let will_sprint = (wunsch_maske & KANAL_SPANNUNG) != 0;
    if snap.auf_boden && will_sprung && (wunsch_maske & KANAL_VORN) != 0 && energie < 25 {
        *lauf_schritt_zaehler = 0;
        *vorwaerts_fluss = 0;
        24
    } else if will_sprung {
        *lauf_schritt_zaehler = 0;
        *vorwaerts_fluss = 0;
        -energie_sprung_kosten
    } else if wunsch_maske == 0 {
        *wut = wut.saturating_sub(1);
        energie_erholung_takt
    } else if snap.auf_boden && (wunsch_maske & KANAL_VORN) != 0 && !will_sprint {
        *lauf_schritt_zaehler = lauf_schritt_zaehler.saturating_add(1);
        if *lauf_schritt_zaehler >= 3 {
            *lauf_schritt_zaehler = 0;
            *wut = wut.saturating_sub(2);
            energie_lauf_schub.max(4)
        } else {
            1
        }
    } else if snap.auf_boden && will_sprint {
        *lauf_schritt_zaehler = lauf_schritt_zaehler.saturating_add(1);
        if *lauf_schritt_zaehler >= 5 {
            *lauf_schritt_zaehler = 0;
            -2
        } else {
            0
        }
    } else {
        0
    }
}

pub fn wende_halte_impuls_an(
    snap: &LatestSnapshot,
    wunsch_maske: &mut u8,
    letzte_quelle: &mut &'static str,
    halte_maske: &mut u8,
    halte_rest_takte: &mut u8,
    energie: i32,
    wut: i32,
    verbrannte_aktionen: &[String],
) {
    if snap.auf_boden && *halte_rest_takte > 0 && *halte_maske != 0 && snap.sektoren.fuss_gegner != Zustand2Bit::Alarm {
        let halte_code = maske_zu_code(*halte_maske);
        if !verbrannte_aktionen.iter().any(|v| v == &halte_code) {
            *halte_rest_takte -= 1;
            *wunsch_maske = *halte_maske;
            *letzte_quelle = "HALTE-IMPULS";
        } else {
            *halte_rest_takte = 0;
        }
    } else if snap.auf_boden && *wunsch_maske != 0 && *wunsch_maske != *halte_maske {
        *halte_maske = *wunsch_maske;
        let e_g = crate::chemie::gauss_mitte_promille(energie, 75, 35);
        let r_g = crate::chemie::gauss_mitte_promille(wut, 0, 5);
        *halte_rest_takte = (5 + ((e_g * r_g) / 100_000)).clamp(5, 15) as u8;
    }
}
