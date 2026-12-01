//! Flow-Belohnung & Stillstands-Habituation der Basalganglien.

use std::collections::VecDeque;
use crate::sinne_thalamus::LatestSnapshot;
use super::{BewertungsEvent, VitalTelemetrie};
use super::gemeinsam::klon_kammer::BasalKlonRaum;

pub fn pruefe_gauss_flow_lob(
    klon: &mut BasalKlonRaum,
    rueckblick: &VecDeque<([u64; 16], String)>,
    lauf_flow_akku: &mut i32,
    letzter_flow_lob_x: &mut i32,
    tel: &VitalTelemetrie,
    snap: &LatestSnapshot,
    aktives_aktion_wort: &str,
    eff_lob: i32,
) -> Option<(i32, bool, Option<BewertungsEvent>)> {
    let gauss_gang = if tel.delta_x > 0 && tel.auf_boden && (aktives_aktion_wort == "M01" || aktives_aktion_wort == "right") {
        crate::chemie::gauss_mitte_promille(tel.delta_x, 3, 2)
    } else {
        0
    };
    if gauss_gang >= 500 {
        *lauf_flow_akku = (*lauf_flow_akku + (gauss_gang / 250)).min(120);
    } else {
        *lauf_flow_akku = (*lauf_flow_akku - 2).max(0);
    }
    if *lauf_flow_akku >= 55 && tel.x_pos >= *letzter_flow_lob_x + 89 && tel.auf_boden {
        *lauf_flow_akku = 0;
        *letzter_flow_lob_x = tel.x_pos;
        let anlauf_idx = rueckblick.len().saturating_sub(13);
        let (u_key, _) = rueckblick
            .get(anlauf_idx)
            .cloned()
            .unwrap_or((snap.gegenwart_key_1024, aktives_aktion_wort.to_string()));
        klon.erfolge = klon.erfolge.saturating_add(1);
        return Some((
            (eff_lob * 3) / 4,
            true,
            Some(BewertungsEvent::LernErfolg {
                ursprungs_key: u_key,
                zukunft_key: snap.gegenwart_key_1024,
                merksatz: format!("flow-lauf -> {aktives_aktion_wort}"),
                aktion_wort: aktives_aktion_wort.to_string(),
                treffer_zeile: None,
            }),
        ));
    }
    None
}

pub fn pruefe_lauf_und_stillstand(
    klon: &mut BasalKlonRaum,
    tel: &VitalTelemetrie,
    aktives_aktion_wort: &str,
    sektor_alarm: bool,
    lob_impuls: i32,
    eff_tadel: i32,
    stillstand_limit_takte: u32,
    n_bot: i32,
    s_bot: i32,
) -> Option<(i32, bool, Option<BewertungsEvent>)> {
    let laeuft_ruhig = tel.auf_boden
        && tel.delta_x > 0
        && !sektor_alarm
        && !klon.offen.aktiv
        && (aktives_aktion_wort == "M01" || aktives_aktion_wort == "M11" || aktives_aktion_wort == "right");
    if laeuft_ruhig {
        klon.ruhige_lauf_takte = klon.ruhige_lauf_takte.saturating_add(1);
        if klon.ruhige_lauf_takte >= 8 {
            klon.ruhige_lauf_takte = 0;
            klon.erfolge = klon.erfolge.saturating_add(1);
            let gang_g = crate::chemie::gauss_mitte_promille(tel.delta_x, 3, 2);
            let saettigung_g = crate::chemie::gauss_mitte_promille(klon.erfolge.min(120) as i32, 0, 34);
            let lauf_lob = (((lob_impuls / 2) * gang_g * saettigung_g) / 1_000_000).clamp(1, 14);
            return Some((lauf_lob, false, None));
        }
    } else {
        klon.ruhige_lauf_takte = 0;
    }

    let eff_stillstand_limit = ((stillstand_limit_takte as i32 * s_bot) / n_bot.max(60)).clamp(10, 56) as u32;
    if klon.stillstand_takte >= eff_stillstand_limit.max(4) {
        klon.stillstand_takte = 0;
        let schon_im_frust = klon.warte_auf_befreiungs_aktion;
        klon.warte_auf_befreiungs_aktion = true;
        let tadel_anz = klon.tadel.min(20) as i32;
        let hab_gauss = crate::chemie::gauss_mitte_promille(tadel_anz, 1, 4);
        let sanft_tadel = ((eff_tadel * hab_gauss) / 1000).min(-3);
        if !schon_im_frust {
            return Some((sanft_tadel, true, None));
        } else {
            return Some((crate::chemie::daempfe_phi(sanft_tadel), true, None));
        }
    }
    None
}
