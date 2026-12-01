//! Akustische Verarbeitung (16x16 Zeit-Frequenz-Spektrogramm & 4 Akustik-Ereignis-Klone).

use nca_core::{BREITE, HOEHE, NcaRaum, ZELLEN};
use super::sehen_thalamus::normiere_0_255_auf_reiz;

pub fn schiebe_hoer_spektrogramm(spektrogramm: &mut [i32; ZELLEN], zeile_neu: &[i32; 16]) {
    for y in (1..HOEHE).rev() {
        for x in 0..BREITE {
            spektrogramm[y * BREITE + x] = spektrogramm[(y - 1) * BREITE + x];
        }
    }
    spektrogramm[..16].copy_from_slice(zeile_neu);
}

fn filtere_spalten(quelle: &[i32; ZELLEN], x_von: usize, x_bis: usize) -> [i32; ZELLEN] {
    let mut out = [0_i32; ZELLEN];
    for y in 0..HOEHE {
        for x in x_von..x_bis {
            out[y * BREITE + x] = quelle[y * BREITE + x];
        }
    }
    out
}

pub fn verarbeite_akustik_kolumne(
    hoer_spektrogramm: &[i32; ZELLEN],
    akustik_klone: &mut [NcaRaum; 4],
    akustik_zaehler: &mut [u32; 4],
    stimmungs_nachklang: &mut i32,
    impuls: i32,
) -> ([[i32; ZELLEN]; 4], i32) {
    let hoer_gesamt = normiere_0_255_auf_reiz(hoer_spektrogramm, 28);
    let hoer_bass = filtere_spalten(&hoer_gesamt, 0, 4);
    let hoer_mitte_hoch = filtere_spalten(&hoer_gesamt, 4, 12);
    let hoer_rausch_abriss = filtere_spalten(&hoer_gesamt, 12, 16);

    let a_reize = [
        filtere_spalten(&hoer_gesamt, 0, 3),
        filtere_spalten(&hoer_gesamt, 3, 6),
        filtere_spalten(&hoer_gesamt, 9, 15),
        filtere_spalten(&hoer_gesamt, 15, 16),
    ];

    let mut akustik_impuls = impuls;
    for (k_idx, reiz_k) in a_reize.iter().enumerate() {
        let max_pegel = reiz_k.iter().copied().max().unwrap_or(0);
        if let Some(raum) = akustik_klone.get_mut(k_idx) {
            raum.takt(reiz_k, impuls);
        }
        if max_pegel >= 6 {
            if let Some(z) = akustik_zaehler.get_mut(k_idx) {
                *z = z.saturating_add(1);
            }
            match k_idx {
                1 | 2 => {
                    *stimmungs_nachklang = (*stimmungs_nachklang + 10).min(120);
                    akustik_impuls = akustik_impuls.max(12);
                }
                3 => {
                    *stimmungs_nachklang = (*stimmungs_nachklang - 10).max(-120);
                }
                _ => {}
            }
        }
    }
    ([hoer_gesamt, hoer_bass, hoer_mitte_hoch, hoer_rausch_abriss], akustik_impuls)
}
