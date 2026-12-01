//! Ebene 1: Visuelle Wahrnehmungs- & Nischen-Praegung im Motorischen Kortex.

use nca_core::Zustand2Bit;
use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::klon_pool::MotorRaumKlon;

pub fn kontext_signatur(snap: &LatestSnapshot) -> [u64; 4] {
    [
        snap.gegenwart_key_1024.get(10).copied().unwrap_or(0),
        snap.gegenwart_key_1024.get(11).copied().unwrap_or(0),
        snap.gegenwart_key_1024.get(14).copied().unwrap_or(0),
        snap.gegenwart_key_1024.get(15).copied().unwrap_or(0),
    ]
}

pub fn erfasse_sicht_reize(snap: &LatestSnapshot, orts_hinweis: (i32, i32, i32)) -> [bool; 4] {
    [
        snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig,
        snap.sektoren.vorderraum != Zustand2Bit::Ruhig || orts_hinweis.2 >= 3,
        snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig || orts_hinweis.0 >= 3,
        snap.sektoren.kopf_oben != Zustand2Bit::Ruhig || orts_hinweis.1 >= 3,
    ]
}

pub fn verstaerke_sicht_nische(klone: &mut [MotorRaumKlon], aktiver_klon: usize, letzte_reize: &[bool; 4], gewicht: u32) {
    let aktive: Vec<usize> = (0..4).filter(|&i| letzte_reize[i]).collect();
    if aktive.is_empty() {
        return;
    }
    let mut schwarm_summe = [0_u32; 4];
    for k in klone.iter() {
        for i in 0..4 {
            schwarm_summe[i] = schwarm_summe[i].saturating_add(k.sicht_affinitaet[i]);
        }
    }
    if let Some(akt) = klone.get_mut(aktiver_klon) {
        let ziel = aktive
            .iter()
            .copied()
            .filter(|&i| akt.sicht_affinitaet[i] > 0)
            .max_by_key(|&i| akt.sicht_affinitaet[i])
            .unwrap_or_else(|| aktive.into_iter().min_by_key(|&i| schwarm_summe[i]).unwrap_or(0));
        akt.sicht_affinitaet[ziel] = akt.sicht_affinitaet[ziel].saturating_add(gewicht);
        let max_aff = akt.sicht_affinitaet.iter().copied().max().unwrap_or(0);
        if max_aff > 144 {
            for v in &mut akt.sicht_affinitaet {
                if *v > 0 {
                    *v = ((*v * 618) / 1000).max(4);
                }
            }
        }
    }
}
