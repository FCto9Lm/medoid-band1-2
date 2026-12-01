//! Ebene 2: Akustische Reize & Hippocampus-Echo-/Warnungs-Verarbeitung.

use nca_core::{NcaRaum, ZELLEN, Zustand2Bit};
use crate::hippocampus::delta_store::EchoTreffer;
use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::kammer_io::{KANAL_OBEN, KANAL_UNTEN, addiere_kanal_reiz, code_zu_maske};

pub fn verarbeite_akustik_und_echos(
    snap: &LatestSnapshot,
    kammer: &mut NcaRaum,
    reiz: &mut [i32; ZELLEN],
    echos: &[EchoTreffer],
    warnungen: &[EchoTreffer],
    arbeits_sattigung: &[i32; 32],
) -> Option<u8> {
    if snap.gegenwart_key_1024.get(12).copied().unwrap_or(0) != 0 {
        addiere_kanal_reiz(reiz, 4, 2);
    }

    let reine_rohr_blockade = snap.sektoren.vorderraum != Zustand2Bit::Ruhig
        && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig;

    if !warnungen.is_empty() {
        let mut warn_reiz = [0_i32; ZELLEN];
        for (rang, wr) in warnungen.iter().take(4).enumerate() {
            if let Some(w_maske) = code_zu_maske(&wr.aktion_wort) {
                if reine_rohr_blockade && (w_maske & KANAL_OBEN) != 0 {
                    continue;
                }
                let hemm_staerke = -((8 - (rang as i32) * 2).max(3) + (i32::from(wr.fails) / 2).min(4));
                for k in 0..5 {
                    if (w_maske & (1 << k)) != 0 {
                        addiere_kanal_reiz(&mut warn_reiz, k, hemm_staerke);
                    }
                }
            }
        }
        kammer.takt(&warn_reiz, 0);
    }

    let mut multi_echo_maske: Option<u8> = None;
    if !echos.is_empty() {
        let mut echo_reiz = [0_i32; ZELLEN];
        let mut bester_netto = i32::MIN;
        for (rang, tr) in echos.iter().enumerate() {
            if let Some(m) = code_zu_maske(&tr.aktion_wort) {
                if m == KANAL_UNTEN && snap.sektoren.kopf_oben == Zustand2Bit::Ruhig {
                    continue;
                }
                let s_idx = (m & 0x1F) as usize;
                let satt = arbeits_sattigung[s_idx];
                let max_satt = if tr.quelle_typ == "FOVEA-TRANSFER" && (m & KANAL_OBEN) != 0 { 1 } else { 3 };
                if satt >= max_satt {
                    continue;
                }
                let gesamt_versuche = i32::from(tr.hits).saturating_add(i32::from(tr.fails)).max(1);
                let treffer_quote_pct = (i32::from(tr.hits) * 100) / gesamt_versuche;
                let neugier_schub = if gesamt_versuche < 5 { 4 } else { 0 };
                let erfahrungs_schub = ((treffer_quote_pct * 16) / 100) + neugier_schub;
                let basis = (6 + erfahrungs_schub - (rang as i32) * 2).max(3);
                let netto = basis - satt * 2;
                for k in 0..5 {
                    if (m & (1 << k)) != 0 {
                        addiere_kanal_reiz(&mut echo_reiz, k, netto);
                    }
                }
                if netto > bester_netto {
                    bester_netto = netto;
                    multi_echo_maske = Some(m);
                }
            }
        }
        if multi_echo_maske.is_some() {
            kammer.takt(&echo_reiz, 0);
        }
    }
    multi_echo_maske
}
