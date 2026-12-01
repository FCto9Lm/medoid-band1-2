//! Vitalwaechter: Schmerz-/Tod-Auswertung, Raum-Durchbruch & Koerpergewinn.

use std::collections::VecDeque;
use nca_core::Zustand2Bit;
use crate::sinne_thalamus::LatestSnapshot;
use super::{BewertungsEvent, VitalTelemetrie};
use super::gemeinsam::klon_kammer::BasalKlonRaum;

pub fn hindernis_symbol_fuer_snap(snap: &LatestSnapshot) -> &'static str {
    if snap.sektoren.fuss_vorne == Zustand2Bit::Alarm {
        "@pit"
    } else if snap.sektoren.vorderraum == Zustand2Bit::Alarm {
        "@pipe:hoch"
    } else if snap.sektoren.vorderraum != Zustand2Bit::Ruhig {
        "@pipe:flach"
    } else if snap.sektoren.kopf_oben != Zustand2Bit::Ruhig {
        "@box"
    } else if snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig {
        "@enemy"
    } else {
        "@hindernis"
    }
}

pub fn fasse_episode_zusammen(
    rueckblick: &VecDeque<([u64; 16], String)>,
    max_schritte: usize,
) -> Option<([u64; 16], String, String)> {
    let mut phasen: Vec<([u64; 16], String)> = Vec::new();
    for (k, akt) in rueckblick.iter().rev() {
        if akt == "M00" || akt == "stand" {
            continue;
        }
        if phasen.last().map_or(true, |(_, last_a)| last_a != akt) {
            phasen.push((*k, akt.clone()));
            if phasen.len() >= max_schritte {
                break;
            }
        }
    }
    if phasen.is_empty() {
        return None;
    }
    phasen.reverse();
    let einstieg_key = phasen.first().unwrap().0;
    let einstieg_akt = phasen.first().unwrap().1.clone();
    let episoden_kette = phasen.into_iter().map(|(_, a)| a).collect::<Vec<_>>().join(" -> ");
    Some((einstieg_key, einstieg_akt, episoden_kette))
}

pub fn pruefe_schmerz_oder_tod(
    klon: &mut BasalKlonRaum,
    rueckblick: &mut VecDeque<([u64; 16], String)>,
    lauf_flow_akku: &mut i32,
    letzter_flow_lob_x: &mut i32,
    tel: &VitalTelemetrie,
    snap: &LatestSnapshot,
    aktives_aktion_wort: &str,
    letzte_treffer_zeile: Option<usize>,
    rueckblick_takte: usize,
    sektor_alarm: bool,
) -> Option<(i32, bool, Option<BewertungsEvent>)> {
    if tel.delta_life >= 0 && tel.status_wechsel >= 0 {
        return None;
    }
    let (vorher_key, schuldige_aktion, treffer_z) = if klon.offen.aktiv {
        klon.offen.aktiv = false;
        (klon.offen.ursprungs_key, klon.offen.aktion_wort.clone(), klon.offen.treffer_zeile)
    } else if let Some((ep_key, _ep_start, ep_kette)) = fasse_episode_zusammen(rueckblick, 3) {
        (ep_key, ep_kette, letzte_treffer_zeile)
    } else {
        let (k, a) = rueckblick
            .get(rueckblick.len().saturating_sub((rueckblick_takte / 2).max(12)))
            .cloned()
            .unwrap_or((snap.gegenwart_key_1024, aktives_aktion_wort.to_string()));
        (k, a, letzte_treffer_zeile)
    };
    let war_im_stillstand = klon.warte_auf_befreiungs_aktion;
    klon.leere_echokammer();
    klon.warte_auf_befreiungs_aktion = false;
    rueckblick.clear();
    *lauf_flow_akku = 0;
    *letzter_flow_lob_x = 40;
    if !sektor_alarm && war_im_stillstand {
        return Some((-8, false, None));
    }
    klon.tadel = klon.tadel.saturating_add(1);
    Some((
        -24,
        false,
        Some(BewertungsEvent::SchadenTadel {
            vorher_key,
            tod_key: snap.gegenwart_key_1024,
            aktion_wort: schuldige_aktion,
            treffer_zeile: treffer_z,
        }),
    ))
}
