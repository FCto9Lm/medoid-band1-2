//! Zukunfts-Verkettung & Prädiktions-Bewertung im Hippocampus.

use super::delta_store::{DeltaStore, EchoTreffer};

pub fn verknuepfe_vorwaerts(
    delta_store: &mut DeltaStore,
    anchor: Option<([u64; 16], [u64; 16], String, String)>,
    max_dist: u32,
    fovea_transfer_dist: u32,
) -> usize {
    let Some((ursprung_a, zukunft_a, aktion_a, satz_a)) = anchor else {
        return 0;
    };
    if zukunft_a == [0; 16] {
        return 0;
    }
    let folge = delta_store.abrufen_alle_wahrheiten(&zukunft_a, max_dist, fovea_transfer_dist);
    let mut verknuepft = 0_usize;
    for eb in folge.into_iter().take(2) {
        if eb.hits < 2 || eb.fails > 0 || eb.aktion_wort == aktion_a || eb.zukunft_key == [0; 16] {
            continue;
        }
        let g_anschluss = crate::chemie::gauss_mitte_promille(eb.gewichteter_abstand as i32, 0, 48);
        if g_anschluss >= 520 {
            let kombi_akt = format!("{}->{}", aktion_a, eb.aktion_wort);
            let kombi_satz = format!("voraus[g={}] {} -> {}", g_anschluss, satz_a, eb.aktion_wort);
            if delta_store.speichern_teach(&ursprung_a, &eb.zukunft_key, &kombi_satz, &kombi_akt, 1).is_ok() {
                verknuepft += 1;
            }
        }
    }
    verknuepft
}

pub fn bewerte_und_sortiere_wahrheiten(
    alle_wahrheiten: &mut Vec<EchoTreffer>,
    delta_store: &DeltaStore,
    max_dist: u32,
    max_dist_verankert: u32,
    fovea_transfer_dist: u32,
    ueberlagerung_anzahl: usize,
    s_bot: i32,
) {
    for tr in alle_wahrheiten.iter_mut().take(ueberlagerung_anzahl) {
        let (k_len, sackgasse, folge_pfad) =
            delta_store.bewerte_zukunfts_kette(&tr.zukunft_key, max_dist, fovea_transfer_dist, 3);
        tr.ketten_laenge = k_len;
        tr.ketten_pfad = if folge_pfad.is_empty() {
            tr.aktion_wort.clone()
        } else {
            format!("{} -> {}", tr.aktion_wort, folge_pfad)
        };
        if sackgasse {
            tr.gewichteter_abstand = tr.gewichteter_abstand.saturating_add(64);
        } else {
            let ort_schaerfe_g = crate::chemie::gauss_mitte_promille(
                tr.gewichteter_abstand as i32,
                0,
                max_dist_verankert.max(8) as i32,
            );
            let impuls_spielraum = 1000 - ort_schaerfe_g;
            if tr.hits >= 2 && tr.fails == 0 && (ort_schaerfe_g >= 350 || (tr.ketten_laenge >= 2 && impuls_spielraum >= 450)) {
                tr.gewichteter_abstand = 0;
            }
            if k_len >= 2 {
                tr.gewichteter_abstand = tr.gewichteter_abstand.saturating_sub(u32::from(k_len - 1) * 10);
            }
        }
    }

    let muskel_kosten = |wort: &str| -> u32 {
        crate::motorischer_kortex::code_zu_maske(wort).map(|m| m.count_ones()).unwrap_or(1)
    };

    let kosten_gewicht = if s_bot >= 115 { 4 } else if s_bot <= 85 { 2 } else { 3 };
    alle_wahrheiten.sort_by_key(|e| {
        let kosten = muskel_kosten(&e.aktion_wort);
        let q = (u32::from(e.hits) * 1000) / (u32::from(e.hits) + u32::from(e.fails) * 2).max(1);
        (
            e.gewichteter_abstand.saturating_add(kosten * kosten_gewicht),
            std::cmp::Reverse(e.ketten_laenge),
            kosten,
            std::cmp::Reverse(q),
            std::cmp::Reverse(e.hits),
        )
    });
}
