//! Ebene 5: Vertikal-Sprung-Pool (Sprung-Ausloesung, Luft-Steuerung & Steigflug-Traegheit).

use nca_core::{NcaRaum, ZELLEN, Zustand2Bit};
use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::kammer_io::{
    KANAL_OBEN, addiere_kanal_reiz, errege_kammer_maske, lese_aktive_kammer_maske,
};

pub fn steuere_sprung_ebene(
    snap: &LatestSnapshot,
    reiz: &mut [i32; ZELLEN],
    adre: i32,
    energie: i32,
    wut: i32,
    pfc_plan_maske: Option<u8>,
    letzte_maske: u8,
) {
    let energie_gauss = crate::chemie::gauss_mitte_promille(energie, 75, 35);
    if energie < 45 && wut < 6 {
        let schonung = ((1000 - energie_gauss) * 8) / 1000;
        addiere_kanal_reiz(reiz, 2, -schonung);
        addiere_kanal_reiz(reiz, 4, -schonung);
    }

    if snap.sektoren.vorderraum == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_vorne == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig
    {
        let echo_sprung_daempfer = if pfc_plan_maske.map_or(true, |m| (m & KANAL_OBEN) == 0) { -16 } else { -10 };
        addiere_kanal_reiz(reiz, 2, echo_sprung_daempfer);
    } else if snap.sektoren.fuss_gegner == Zustand2Bit::Alarm || snap.sektoren.fuss_vorne == Zustand2Bit::Alarm {
        let geg_boost = ((8 * adre) / 100).max(4);
        addiere_kanal_reiz(reiz, 2, geg_boost);
    } else if snap.sektoren.kopf_oben == Zustand2Bit::Ruhig {
        addiere_kanal_reiz(reiz, 2, -2);
    }

    let im_steigflug = !snap.auf_boden
        && (letzte_maske & KANAL_OBEN) != 0
        && snap.sektoren.kopf_oben == Zustand2Bit::Ruhig;
    if im_steigflug {
        addiere_kanal_reiz(reiz, 2, 5);
    }
}

pub fn steuere_luftphase(
    snap: &LatestSnapshot,
    kammer: &mut NcaRaum,
    pfc_plan_maske: Option<u8>,
    tragkraft_luft: i32,
    energie_sprung_kosten: i32,
) -> Option<(u8, i32, &'static str)> {
    if snap.auf_boden {
        return None;
    }
    if let Some(plan_m) = pfc_plan_maske {
        let luft_maske = plan_m & 0x1F;
        errege_kammer_maske(kammer, luft_maske, 8);
        let verbrauch = if (luft_maske & KANAL_OBEN) != 0 { -energie_sprung_kosten } else { -1 };
        return Some((luft_maske, verbrauch, "PFC-BOGEN"));
    }
    if snap.sektoren.kopf_oben == Zustand2Bit::Ruhig {
        let mut reiz = [0_i32; ZELLEN];
        for i in 0..ZELLEN {
            if kammer.aktiv[i] == 1 {
                reiz[i] = tragkraft_luft;
            }
        }
        kammer.takt(&reiz, 0);
        let m = lese_aktive_kammer_maske(kammer, 6);
        if m != 0 {
            let verbrauch = if (m & KANAL_OBEN) != 0 { -energie_sprung_kosten } else { -1 };
            return Some((m, verbrauch, "KAMMER"));
        }
    }
    None
}

use super::gemeinsam::kammer_io::KANAL_VORN;

pub fn pruefe_kanten_absprung(
    snap: &LatestSnapshot,
    letzte_maske: u8,
    war_in_luft_kante: &mut bool,
    absprung_x_kante: &mut i32,
    refraktaer_verbot: &mut [u8; 32],
    halte_rest_takte: &mut u8,
) {
    if snap.auf_boden && *war_in_luft_kante {
        let vorwaerts_sprung = (letzte_maske & KANAL_OBEN) != 0 && (letzte_maske & KANAL_VORN) != 0;
        if vorwaerts_sprung && (snap.x_pos - *absprung_x_kante).abs() < 12 && snap.sektoren.vorderraum != Zustand2Bit::Ruhig {
            refraktaer_verbot[(letzte_maske & 0x1F) as usize] = 55;
            *halte_rest_takte = 0;
        }
        *war_in_luft_kante = false;
    } else if !snap.auf_boden && !*war_in_luft_kante {
        *war_in_luft_kante = true;
        *absprung_x_kante = snap.x_pos;
    }
}
