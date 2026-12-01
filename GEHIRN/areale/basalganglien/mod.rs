//! Areal 2: Basalganglien (Schlanker Koordinator fuer Vitalwaechter, Flow & Bewertungs-Klone).

pub mod flow_stillstand;
pub mod gemeinsam;
pub mod vital_waechter;

use std::collections::VecDeque;
use nca_core::Zustand2Bit;
use crate::sinne_thalamus::LatestSnapshot;

pub use gemeinsam::klon_kammer::{BasalKlonRaum, MAX_BASAL_KLONE, OffenerUebergang};

#[derive(Debug, Clone)]
pub struct VitalTelemetrie {
    pub x_pos: i32, pub y_fuss: i32, pub delta_x: i32, pub delta_life: i32,
    pub delta_score: i32, pub delta_coins: i32, pub status_wechsel: i32,
    pub auf_boden: bool, pub flag_get: bool,
}

#[derive(Debug, Clone)]
pub enum BewertungsEvent {
    LernErfolg { ursprungs_key: [u64; 16], zukunft_key: [u64; 16], merksatz: String, aktion_wort: String, treffer_zeile: Option<usize> },
    SchadenTadel { vorher_key: [u64; 16], tod_key: [u64; 16], aktion_wort: String, treffer_zeile: Option<usize> },
    ErinnerungBestaetigt { treffer_zeile: usize },
}

pub struct Basalganglien {
    pub klone: Vec<BasalKlonRaum>, pub aktiver_klon: usize,
    letztes_x: i32, anker_x: i32, lauf_flow_akku: i32, letzter_flow_lob_x: i32,
    rueckblick: VecDeque<([u64; 16], String)>,
    letzter_ausloeser: Option<([u64; 16], String)>, takte_seit_ausloeser: u32,
    pub rueckblick_takte: usize, pub stillstand_limit_takte: u32,
    pub lob_impuls: i32, pub tadel_impuls: i32,
    pub lob_landung: bool, pub lob_punkte: bool, pub lob_muenzen: bool,
    pub lob_powerup: bool, pub lob_ziel: bool, pub lob_kausal_ausloeser: bool,
    pub aktive_botenstoffe: [i32; 5],
}

impl Basalganglien {
    pub fn neu() -> Self {
        Self {
            klone: vec![BasalKlonRaum::neu()], aktiver_klon: 0,
            letztes_x: 0, anker_x: 0, lauf_flow_akku: 0, letzter_flow_lob_x: 40,
            rueckblick: VecDeque::new(), letzter_ausloeser: None, takte_seit_ausloeser: 999,
            rueckblick_takte: crate::chemie::FIB_TAKT_RUECKBLICK,
            stillstand_limit_takte: crate::chemie::FIB_TAKT_STILLSTAND,
            lob_impuls: 24, tadel_impuls: -24,
            lob_landung: true, lob_punkte: true, lob_muenzen: true,
            lob_powerup: true, lob_ziel: true, lob_kausal_ausloeser: true,
            aktive_botenstoffe: [100; 5],
        }
    }

    pub fn speichere_basal_gedaechtnis(&self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_basal_datei(pfad, &self.klone, self.aktiver_klon)
    }

    pub fn lade_basal_gedaechtnis(&mut self, pfad: &std::path::Path) -> usize {
        crate::speicher_io::lade_basal_datei(pfad, &mut self.klone)
    }

    pub fn synchronisiere_klon(&mut self, slot_idx: usize, klon_boten: [i32; 4]) {
        let ziel_basis = slot_idx.min(MAX_BASAL_KLONE.saturating_sub(1));
        while self.klone.len() <= ziel_basis {
            let mut neu = BasalKlonRaum::neu();
            neu.klon_botenstoffe = klon_boten;
            self.klone.push(neu);
        }
        let alle_boten: Vec<[i32; 4]> = self.klone.iter().map(|k| k.klon_botenstoffe).collect();
        let mut ziel = crate::chemie::finde_chemotaxis_partner(slot_idx, &klon_boten, &alle_boten).unwrap_or(ziel_basis);
        let erf = self.klone[ziel].erfolge;
        let tad = self.klone[ziel].tadel;
        let gesamt_bilanz = erf.saturating_add(tad);
        let quote_pct = if gesamt_bilanz >= 4 { ((erf * 100) / gesamt_bilanz) as i32 } else { 75 };
        let dom_gauss = crate::chemie::gauss_mitte_promille(erf.min(120) as i32, 0, 42);
        let gesamt_nutz: u64 = self.klone.iter().map(|k| u64::from(k.nutzungen)).sum();
        let schnitt_nutz = (gesamt_nutz / (self.klone.len().max(1) as u64)) as u32;
        if (quote_pct < 55 || dom_gauss < 450 || self.klone[ziel].nutzungen > schnitt_nutz.saturating_add(34)) && self.klone.len() > 1 {
            if let Some((frisch_idx, _)) = self.klone.iter().enumerate().min_by_key(|&(_, k)| (k.nutzungen, k.tadel)) {
                if self.klone[frisch_idx].nutzungen + 21 < self.klone[ziel].nutzungen { ziel = frisch_idx; }
            }
        }
        self.aktiver_klon = ziel;
        if let Some(k) = self.klone.get_mut(ziel) {
            for b in 0..4 { k.klon_botenstoffe[b] += crate::chemie::homoeostase_schritt(k.klon_botenstoffe[b], klon_boten[b], 21); }
            k.nutzungen = k.nutzungen.saturating_add(1);
        }
    }

    pub fn runden_reset(&mut self, start_x: i32) {
        self.anker_x = start_x; self.letztes_x = start_x;
        self.rueckblick.clear(); self.letzter_ausloeser = None; self.takte_seit_ausloeser = 999;
        for k in &mut self.klone {
            k.offen = OffenerUebergang::leer(); k.stillstand_takte = 0; k.ruhige_lauf_takte = 0;
            k.warte_auf_befreiungs_aktion = false; k.leere_echokammer();
        }
    }

    pub fn kammer_status(&self) -> (bool, u32, bool) {
        let (offen, sum) = self.klone.get(self.aktiver_klon).map(|k| (k.offen.aktiv, k.aktive_zellen())).unwrap_or((false, 0));
        let ausl = self.letzter_ausloeser.is_some() && self.takte_seit_ausloeser <= crate::chemie::FIB_TAKT_RUHE;
        (offen, sum, ausl)
    }

    pub fn klon_telemetrie(&self) -> String {
        let (erf, tad) = self.klone.get(self.aktiver_klon).map(|k| (k.erfolge, k.tadel)).unwrap_or((0, 0));
        format!("klon={}/{},erf={}/{}", self.aktiver_klon + 1, self.klone.len().max(1), erf, tad)
    }

    pub fn bewerte_30hz(
        &mut self, tel: &VitalTelemetrie, snap: &LatestSnapshot,
        aktiver_gedanke: &str, aktives_aktion_wort: &str, letzte_treffer_zeile: Option<usize>,
    ) -> (i32, bool, Option<BewertungsEvent>) {
        if self.klone.is_empty() { self.klone.push(BasalKlonRaum::neu()); self.aktiver_klon = 0; }
        let k_idx = self.aktiver_klon.min(self.klone.len() - 1);
        if self.rueckblick.len() >= 90 { self.rueckblick.pop_front(); }
        self.rueckblick.push_back((snap.gegenwart_key_1024, aktives_aktion_wort.to_string()));
        self.takte_seit_ausloeser = self.takte_seit_ausloeser.saturating_add(1);
        if !tel.auf_boden && snap.sektoren.kopf_oben == Zustand2Bit::Akut {
            let anlauf_idx = self.rueckblick.len().saturating_sub(6);
            let (k, a) = self.rueckblick.get(anlauf_idx).cloned().unwrap_or((snap.gegenwart_key_1024, aktives_aktion_wort.to_string()));
            self.letzter_ausloeser = Some((k, a)); self.takte_seit_ausloeser = 0;
        }
        if self.klone[k_idx].warte_auf_befreiungs_aktion && (tel.delta_x != 0 || !tel.auf_boden) {
            let hindernis_key = self.klone[k_idx].gemerktes_hindernis_key;
            self.klone[k_idx].warte_auf_befreiungs_aktion = false;
            let ged = if aktiver_gedanke.trim().is_empty() { "blocked" } else { aktiver_gedanke.trim() };
            self.klone[k_idx].praege_key(&hindernis_key);
            self.klone[k_idx].offen = OffenerUebergang {
                aktiv: true, ursprungs_key: hindernis_key, merksatz: format!("{ged} -> {aktives_aktion_wort}"),
                aktion_wort: aktives_aktion_wort.to_string(), treffer_zeile: letzte_treffer_zeile,
                war_blockiert: true, war_sektor_alarm: true, hat_abgehoben: !tel.auf_boden,
                hindernis_symbol: vital_waechter::hindernis_symbol_fuer_snap(snap),
            };
        }
        if self.klone[k_idx].stillstand_takte == 0 && tel.delta_x == 0 {
            let anlauf_idx = self.rueckblick.len().saturating_sub(6);
            self.klone[k_idx].gemerktes_hindernis_key = self.rueckblick.get(anlauf_idx).map(|(k, _)| *k).unwrap_or(snap.gegenwart_key_1024);
        }
        if (tel.x_pos - self.anker_x).abs() < 8 { self.klone[k_idx].stillstand_takte = self.klone[k_idx].stillstand_takte.saturating_add(1); }
        else { self.klone[k_idx].stillstand_takte = 0; self.anker_x = tel.x_pos; }
        let vorher_x = self.letztes_x; self.letztes_x = tel.x_pos;
        let sektor_alarm = snap.sektoren.vorderraum == Zustand2Bit::Akut || snap.sektoren.vorderraum == Zustand2Bit::Alarm
            || snap.sektoren.fuss_vorne == Zustand2Bit::Alarm || snap.sektoren.fuss_gegner == Zustand2Bit::Akut;
        let beruhigend = tel.auf_boden && tel.delta_x > 0 && !sektor_alarm;
        let echo_resonanz = if self.klone[k_idx].offen.aktiv {
            if !tel.auf_boden { self.klone[k_idx].offen.hat_abgehoben = true; }
            self.klone[k_idx].takte_echo(&snap.gegenwart_key_1024, beruhigend)
        } else { 0 };
        let k_bot = self.klone[k_idx].klon_botenstoffe;
        let d_bot = (self.aktive_botenstoffe.first().copied().unwrap_or(100) + k_bot[0]) / 2;
        let a_bot = (self.aktive_botenstoffe.get(1).copied().unwrap_or(100) + k_bot[1]) / 2;
        let n_bot = (self.aktive_botenstoffe.get(2).copied().unwrap_or(100) + k_bot[2]) / 2;
        let s_bot = (self.aktive_botenstoffe.get(3).copied().unwrap_or(100) + k_bot[3]) / 2;
        let g_bot = self.aktive_botenstoffe.get(4).copied().unwrap_or(100);
        let eff_lob = ((self.lob_impuls * (700 + crate::chemie::gauss_mitte_promille(d_bot, 115, 35) / 2)) / 1000).clamp(12, 36);
        let eff_tadel = ((self.tadel_impuls * a_bot) / g_bot.max(60)).clamp(-36, -12);
        if let Some(res) = vital_waechter::pruefe_schmerz_oder_tod(
            &mut self.klone[k_idx], &mut self.rueckblick, &mut self.lauf_flow_akku, &mut self.letzter_flow_lob_x,
            tel, snap, aktives_aktion_wort, letzte_treffer_zeile, self.rueckblick_takte, sektor_alarm,
        ) { return res; }
        if let Some(res) = flow_stillstand::pruefe_gauss_flow_lob(
            &mut self.klone[k_idx], &self.rueckblick, &mut self.lauf_flow_akku, &mut self.letzter_flow_lob_x,
            tel, snap, aktives_aktion_wort, eff_lob,
        ) { return res; }
        let raum_uebergang = tel.delta_life == 0 && vorher_x > 0 && (tel.x_pos - vorher_x).abs() > 80
            && (self.klone[k_idx].offen.war_blockiert || self.klone[k_idx].warte_auf_befreiungs_aktion || self.klone[k_idx].stillstand_takte >= 6);
        if raum_uebergang {
            let start_key = if self.klone[k_idx].offen.aktiv { self.klone[k_idx].offen.ursprungs_key } else { self.klone[k_idx].gemerktes_hindernis_key };
            let (ep_key, ep_start, ep_kette) = vital_waechter::fasse_episode_zusammen(&self.rueckblick, 4)
                .unwrap_or((start_key, aktives_aktion_wort.to_string(), aktives_aktion_wort.to_string()));
            let ursprung = if start_key != [0; 16] { start_key } else { ep_key };
            let ziel_akt = if ep_start.is_empty() { aktives_aktion_wort.to_string() } else { ep_start };
            self.klone[k_idx].offen.aktiv = false; self.klone[k_idx].warte_auf_befreiungs_aktion = false;
            self.klone[k_idx].stillstand_takte = 0; self.klone[k_idx].erfolge = self.klone[k_idx].erfolge.saturating_add(1);
            self.anker_x = tel.x_pos; self.klone[k_idx].leere_echokammer();
            return (eff_lob, false, Some(BewertungsEvent::LernErfolg {
                ursprungs_key: ursprung, zukunft_key: snap.gegenwart_key_1024,
                merksatz: format!("ueberwunden[@portal | {ep_kette}] -> {ziel_akt}"),
                aktion_wort: ziel_akt, treffer_zeile: letzte_treffer_zeile,
            }));
        }
        if self.klone[k_idx].offen.aktiv && beruhigend && echo_resonanz == 0 {
            let war_block = self.klone[k_idx].offen.war_blockiert;
            let war_alarm = self.klone[k_idx].offen.war_sektor_alarm;
            let war_sprung = self.klone[k_idx].offen.hat_abgehoben;
            let ursprung = self.klone[k_idx].offen.ursprungs_key;
            let merksatz_alt = self.klone[k_idx].offen.merksatz.clone();
            let aktion_alt = self.klone[k_idx].offen.aktion_wort.clone();
            let treffer_alt = self.klone[k_idx].offen.treffer_zeile;
            let sym_tag = self.klone[k_idx].offen.hindernis_symbol;
            self.klone[k_idx].offen.aktiv = false; self.klone[k_idx].leere_echokammer();
            if (war_block || (self.lob_landung && war_alarm)) && tel.x_pos > self.anker_x + 12 {
                self.anker_x = tel.x_pos; self.klone[k_idx].erfolge = self.klone[k_idx].erfolge.saturating_add(1);
                let (merksatz_final, aktion_final) = if war_block || war_alarm {
                    if let Some((_, ep_start, ep_kette)) = vital_waechter::fasse_episode_zusammen(&self.rueckblick, 4) {
                        (format!("ueberwunden[{sym_tag} | {ep_kette}] -> {ep_start}"), ep_start)
                    } else { (format!("ueberwunden[{sym_tag}] -> {aktion_alt}"), aktion_alt) }
                } else { (merksatz_alt, aktion_alt) };
                return (eff_lob, false, Some(BewertungsEvent::LernErfolg {
                    ursprungs_key: ursprung, zukunft_key: snap.gegenwart_key_1024,
                    merksatz: merksatz_final, aktion_wort: aktion_final, treffer_zeile: treffer_alt,
                }));
            } else if war_sprung && !war_block && !war_alarm {
                if let Some(z) = treffer_alt {
                    return (-4, false, Some(BewertungsEvent::SchadenTadel {
                        vorher_key: snap.gegenwart_key_1024, tod_key: snap.gegenwart_key_1024,
                        aktion_wort: aktives_aktion_wort.to_string(), treffer_zeile: Some(z),
                    }));
                }
                return (0, false, None);
            }
        }
        if let Some(res) = flow_stillstand::pruefe_lauf_und_stillstand(
            &mut self.klone[k_idx], tel, aktives_aktion_wort, sektor_alarm,
            self.lob_impuls, eff_tadel, self.stillstand_limit_takte, n_bot, s_bot,
        ) { return res; }
        let aktives_manoever = aktives_aktion_wort != "right" && aktives_aktion_wort != "stand" && aktives_aktion_wort != "M01" && aktives_aktion_wort != "M00";
        let war_blockiert = self.klone[k_idx].stillstand_takte >= 6;
        if !self.klone[k_idx].offen.aktiv && (sektor_alarm || war_blockiert || (aktives_manoever && !tel.auf_boden)) {
            let ged = if aktiver_gedanke.trim().is_empty() { "scene" } else { aktiver_gedanke.trim() };
            self.klone[k_idx].praege_key(&snap.gegenwart_key_1024);
            self.klone[k_idx].offen = OffenerUebergang {
                aktiv: true, ursprungs_key: snap.gegenwart_key_1024, merksatz: format!("{ged} -> {aktives_aktion_wort}"),
                aktion_wort: aktives_aktion_wort.to_string(), treffer_zeile: letzte_treffer_zeile,
                war_blockiert, war_sektor_alarm: sektor_alarm, hat_abgehoben: !tel.auf_boden,
                hindernis_symbol: vital_waechter::hindernis_symbol_fuer_snap(snap),
            };
        }
        let koerper_gewinn = (self.lob_punkte && tel.delta_score >= 100) || (self.lob_muenzen && tel.delta_coins > 0)
            || (self.lob_powerup && tel.status_wechsel > 0) || (self.lob_ziel && tel.flag_get);
        if koerper_gewinn {
            self.klone[k_idx].erfolge = self.klone[k_idx].erfolge.saturating_add(1);
            let ged = if aktiver_gedanke.trim().is_empty() { "reward" } else { aktiver_gedanke.trim() };
            if self.lob_kausal_ausloeser {
                if let Some((ausl_k, ausl_a)) = self.letzter_ausloeser.take() {
                    if self.takte_seit_ausloeser <= crate::chemie::FIB_TAKT_RUHE {
                        return (eff_lob, false, Some(BewertungsEvent::LernErfolg {
                            ursprungs_key: ausl_k, zukunft_key: snap.gegenwart_key_1024,
                            merksatz: format!("cause -> {ausl_a}"), aktion_wort: ausl_a, treffer_zeile: None,
                        }));
                    }
                }
            }
            let ev = match letzte_treffer_zeile {
                Some(z) => Some(BewertungsEvent::ErinnerungBestaetigt { treffer_zeile: z }),
                None => {
                    let (ak, aa, kette) = if self.klone[k_idx].offen.aktiv {
                        let k = vital_waechter::fasse_episode_zusammen(&self.rueckblick, 3).map(|(_, _, x)| x).unwrap_or_else(|| self.klone[k_idx].offen.aktion_wort.clone());
                        (self.klone[k_idx].offen.ursprungs_key, self.klone[k_idx].offen.aktion_wort.clone(), k)
                    } else if let Some((ek, ea, k)) = vital_waechter::fasse_episode_zusammen(&self.rueckblick, 3) { (ek, ea, k) }
                    else { (snap.gegenwart_key_1024, aktives_aktion_wort.to_string(), aktives_aktion_wort.to_string()) };
                    Some(BewertungsEvent::LernErfolg {
                        ursprungs_key: ak, zukunft_key: snap.gegenwart_key_1024,
                        merksatz: format!("{ged} [{kette}] -> {aa}"), aktion_wort: aa, treffer_zeile: None,
                    })
                }
            };
            let wert_basis = if self.lob_ziel && tel.flag_get { eff_lob * 2 }
                else if self.lob_powerup && tel.status_wechsel > 0 { crate::chemie::verstaerke_phi(eff_lob) }
                else if self.lob_punkte && tel.delta_score >= 100 { eff_lob }
                else { crate::chemie::daempfe_phi(eff_lob) };
            let energie_faktor = 618 + (crate::chemie::gauss_mitte_promille(d_bot, 110, 34) * 382) / crate::chemie::SKALA;
            return (((wert_basis * energie_faktor) / crate::chemie::SKALA).max(8), false, ev);
        }
        (0, false, None)
    }
}
