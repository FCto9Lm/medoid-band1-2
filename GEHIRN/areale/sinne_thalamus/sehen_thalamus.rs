//! Visuelle Wahrnehmung, Objekt-Bewertung (Segen/Unheil) & Ventral/Dorsal-Trennung.

use nca_core::{BREITE, HOEHE, NcaRaum, Sektor, ZELLEN, Zustand2Bit};
use super::gemeinsam::typen::{FoveaSektoren, WeltSinnesPaket};

pub fn normiere_0_255_auf_reiz(werte: &[i32; ZELLEN], rausch_boden: i32) -> [i32; ZELLEN] {
    let mut out = [0_i32; ZELLEN];
    for i in 0..ZELLEN {
        let w = werte[i];
        out[i] = if w < rausch_boden { 0 } else { ((w - rausch_boden) / 28 + 1).clamp(1, 8) };
    }
    out
}

pub fn objekt_klasse_fuer(idx: usize, roh: i32, ft: i32, boden_abgrund_aktiv: bool) -> Option<usize> {
    let y = idx / BREITE;
    if boden_abgrund_aktiv && roh == 0 && y >= 28 {
        return Some(6);
    }
    let bewegt = usize::from((roh < 0 && y < 28) || roh >= 8);
    if bewegt == 0 && roh < 5 {
        return None;
    }
    let farb_grp = if (ft & 4) != 0 && (ft & 2) == 0 {
        0
    } else if (ft & 2) != 0 && (ft & 4) == 0 {
        1
    } else {
        2
    };
    let glanz = usize::from((ft & 8) != 0);
    let textur = usize::from((ft & 16) != 0);
    if bewegt == 1 {
        if glanz == 1 {
            Some(15)
        } else if y < 20 {
            Some(14)
        } else if farb_grp == 0 {
            Some(12)
        } else {
            Some(13)
        }
    } else {
        Some(farb_grp * 4 + glanz * 2 + textur)
    }
}

pub fn verarbeite_ventral_dorsal(
    paket: &WeltSinnesPaket,
    fovea_subjektiv: &[i32; ZELLEN],
    segen_karte: &[i32; ZELLEN],
    segen_schwelle: i32,
    ventral_raum: &mut NcaRaum,
    dorsal_raum: &mut NcaRaum,
    impuls: i32,
) -> FoveaSektoren {
    let mut ventral_reiz = [0_i32; ZELLEN];
    let mut dorsal_reiz = [0_i32; ZELLEN];
    for idx in 0..ZELLEN {
        let kante = i32::from(paket.retina_k1_kanten[idx]);
        let beweg = i32::from(paket.retina_k2_bewegung[idx]);
        let fov = fovea_subjektiv[idx];
        let roh = paket.retina_k4_fovea[idx];
        let ist_segen = fov >= 8 || segen_karte[idx] >= segen_schwelle;
        let echte_eigenbewegung = if paket.delta_x == 0 { beweg >= 120 } else { beweg >= 175 };
        let ist_echter_gegner = !ist_segen && echte_eigenbewegung && (fov < 0 || roh >= 12);
        if ist_echter_gegner {
            dorsal_reiz[idx] = if fov < 0 { fov.clamp(-24, -6) } else { 10 };
            ventral_reiz[idx] = -2;
        } else {
            dorsal_reiz[idx] = -3;
            if fov != 0 {
                ventral_reiz[idx] = fov.clamp(-24, 24);
            } else if kante >= 64 {
                ventral_reiz[idx] = ((kante - 48) / 16).clamp(1, 12);
            }
        }
    }
    ventral_raum.takt(&ventral_reiz, impuls);
    dorsal_raum.takt(&dorsal_reiz, impuls);

    FoveaSektoren {
        fuss_direkt: ventral_raum.sektor(&Sektor::FussBodenDirekt),
        fuss_vorne: ventral_raum.sektor(&Sektor::FussBodenVorne),
        fuss_gegner: if dorsal_raum.aktiv.iter().any(|&a| a == 1) {
            dorsal_raum.sektor(&Sektor::FussGegnerVorne)
        } else {
            Zustand2Bit::Ruhig
        },
        vorderraum: ventral_raum.sektor(&Sektor::VorderraumRechts),
        kopf_oben: ventral_raum.sektor(&Sektor::KopfOben),
        sprung_ziel: ventral_raum.sektor(&Sektor::SprungZielObenRechts),
        ruecken: ventral_raum.sektor(&Sektor::RueckenLinks),
    }
}

pub fn verbuche_fovea_impuls(
    impuls: i32,
    kontakt_radius: usize,
    nur_bewegte_unheil: bool,
    fovea_spur: &[[i32; ZELLEN]; 6],
    farbton_spur: &[[i32; ZELLEN]; 6],
    unheil_farbton: &mut [i32; 16],
    segen_farbton: &mut [i32; 16],
) {
    if impuls < 0 {
        let mut gesehen = [false; 16];
        let y0 = 18_usize.saturating_sub(kontakt_radius * 2);
        let y1 = (28 + kontakt_radius * 2).min(HOEHE);
        let x0 = 6_usize.saturating_sub(kontakt_radius * 2);
        let x1 = (14 + kontakt_radius * 2).min(BREITE);
        for spur_idx in 1..fovea_spur.len().min(4) {
            for y in y0..y1 {
                for x in x0..x1 {
                    let idx = y * BREITE + x;
                    if let Some(k) = objekt_klasse_fuer(idx, fovea_spur[spur_idx][idx], farbton_spur[spur_idx][idx], true) {
                        if !nur_bewegte_unheil || k >= 12 || k == 6 {
                            gesehen[k] = true;
                        }
                    }
                }
            }
        }
        let schmerz_gewicht = (-impuls / 12).clamp(1, 4);
        for k in 0..16 {
            if gesehen[k] {
                unheil_farbton[k] = (unheil_farbton[k] + schmerz_gewicht).min(6);
            }
        }
    } else if impuls >= 24 {
        let mut gesehen = [false; 16];
        let y0 = 12_usize.saturating_sub(kontakt_radius * 2);
        let y1 = (28 + kontakt_radius * 2).min(HOEHE);
        let x0 = 6_usize.saturating_sub(kontakt_radius * 2);
        let x1 = (16 + kontakt_radius * 2).min(BREITE);
        for spur_idx in 0..fovea_spur.len().min(4) {
            for y in y0..y1 {
                for x in x0..x1 {
                    let idx = y * BREITE + x;
                    if let Some(k) = objekt_klasse_fuer(idx, fovea_spur[spur_idx][idx], farbton_spur[spur_idx][idx], true) {
                        if k != 6 {
                            gesehen[k] = true;
                        }
                    }
                }
            }
        }
        for k in 0..16 {
            if gesehen[k] {
                segen_farbton[k] = (segen_farbton[k] + 2).min(6);
            }
        }
    }
}
