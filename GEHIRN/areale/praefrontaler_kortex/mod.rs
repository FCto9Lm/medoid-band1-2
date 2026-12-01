//! Areal 5: Praefrontaler Kortex (Schlanker Koordinator fuer Exekutive, Kopfkino & Funktions-Klone).

pub mod exekutive;
pub mod gemeinsam;
pub mod kopfkino;
pub mod lisp_plan;
pub mod medoid_config;

use std::collections::{HashMap, HashSet, VecDeque};
pub use gemeinsam::funktions_klon::{GRUNDFUNKTIONEN, PfcFunktionsKlon, funktion_name};
use gemeinsam::funktions_klon::{baue_basis_klone, kombiniere_funktionen};
pub use gemeinsam::orts_gedaechtnis::OrtsWegEintrag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExekutivModus { Fokus, Kopfkino, Exploration, Konsolidierung }

impl ExekutivModus {
    pub fn kurzname(self) -> &'static str {
        match self {
            ExekutivModus::Fokus => "FOKUS",
            ExekutivModus::Kopfkino => "KOPFKINO",
            ExekutivModus::Exploration => "EXPLORE",
            ExekutivModus::Konsolidierung => "RUHE",
        }
    }
}

pub struct PraefrontalerKortex {
    pub modus: ExekutivModus,
    arbeits_speicher: VecDeque<(i32, u8)>,
    pub funktions_klone: Vec<PfcFunktionsKlon>,
    pub aktiver_klon: Option<usize>,
    pub ko_klon: Option<usize>,
    pub plan_takt: u16,
    pub plan_slot_idx: u16,
    pub slot_takte: u16,
    pub plan_start_x: i32,
    pub gescheiterte_ort_klone: Vec<(i32, usize)>,
    pub max_x_im_leben: i32,
    pub takte_ohne_fortschritt: u32,
    pub letzter_todes_sektor: i32,
    pub serien_tode_am_ort: u32,
    pub neugier_schub: i32,
    lokaler_plan_sektor: i32,
    pub lokale_plan_tadel: u32,
    aktueller_karten_slot: usize,
    orts_plan_gedaechtnis: HashMap<(usize, i32), OrtsWegEintrag>,
    plan_start_key: [u64; 16],
    export_kette_warteschlange: Option<(String, [u64; 16], u8)>,
    letzte_botenstoffe: [i32; 5],
    takt_zaehler: u64,
    lob_spur: VecDeque<(usize, i32)>,
    plan_spur: VecDeque<usize>,
    pub innen_fokus_takte: u16,
    pub innen_fokus_cooldown: u16,
}

impl PraefrontalerKortex {
    pub fn baue_36_einzigartige_klone() -> Vec<PfcFunktionsKlon> { baue_basis_klone() }

    pub fn neu() -> Self {
        Self {
            modus: ExekutivModus::Fokus, arbeits_speicher: VecDeque::with_capacity(16),
            funktions_klone: baue_basis_klone(), aktiver_klon: None, ko_klon: None,
            plan_takt: 0, plan_slot_idx: 0, slot_takte: 0, plan_start_x: 0,
            gescheiterte_ort_klone: Vec::new(), max_x_im_leben: 0, takte_ohne_fortschritt: 0,
            letzter_todes_sektor: -1, serien_tode_am_ort: 0, neugier_schub: 0,
            lokaler_plan_sektor: -1, lokale_plan_tadel: 0, aktueller_karten_slot: 0,
            orts_plan_gedaechtnis: HashMap::new(), plan_start_key: [0; 16],
            export_kette_warteschlange: None, letzte_botenstoffe: [100; 5], takt_zaehler: 0,
            lob_spur: VecDeque::with_capacity(55), plan_spur: VecDeque::with_capacity(8),
            innen_fokus_takte: 0, innen_fokus_cooldown: 0,
        }
    }

    pub fn speichere_pfc_gedaechtnis(&self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_pfc_datei(
            pfad, &self.funktions_klone, self.aktiver_klon, self.ko_klon, &self.orts_plan_gedaechtnis,
        )
    }

    pub fn lade_pfc_gedaechtnis(&mut self, pfad: &std::path::Path) -> usize {
        crate::speicher_io::lade_pfc_datei(pfad, &mut self.funktions_klone, &mut self.orts_plan_gedaechtnis)
    }

    fn mutiere_klon_einzigartig(&mut self, idx: usize, seed: u64) {
        if let Some(alt_k) = self.funktions_klone.get(idx) {
            if alt_k.erfolge >= 15 && alt_k.erfolgs_quote_1k() >= 500 { return; }
        }
        let vorbild = self.bester_sieger_klon(idx);
        let Some(mut kandidat) = self.funktions_klone.get(idx).cloned() else { return; };
        kandidat.erfolge = 0; kandidat.tadel = 0; kandidat.nutzungen = 0;
        let mut einzigartig = false;
        for versuch in 0..55_u64 {
            kandidat.mutiere_funktion(vorbild.as_ref(), seed.wrapping_add(versuch.wrapping_mul(13)));
            if !kandidat.ist_sinnvolle_folge() { continue; }
            let doppelt = self.funktions_klone.iter().enumerate()
                .any(|(j, andere)| (j != idx || self.funktions_klone.len() < 36) && andere.gleiche_funktionsfolge(&kandidat));
            if !doppelt { einzigartig = true; break; }
        }
        if !einzigartig { return; }
        let ursprung_bewaehrt = self.funktions_klone.get(idx).map_or(false, |u| u.erfolge >= 2 && u.erfolge > u.tadel);
        if self.funktions_klone.len() < 36 && ursprung_bewaehrt {
            self.funktions_klone.push(kandidat);
        } else if idx >= GRUNDFUNKTIONEN.len() && !ursprung_bewaehrt {
            if let Some(ziel) = self.funktions_klone.get_mut(idx) { *ziel = kandidat; }
        }
    }

    pub fn sortiere_unbewaehrte_aus(&mut self) -> usize {
        let vorher = self.funktions_klone.len();
        if vorher <= GRUNDFUNKTIONEN.len() { return 0; }
        let mut gekoppelte = HashSet::new();
        for e in self.orts_plan_gedaechtnis.values() {
            if e.erfolge >= e.tadel { gekoppelte.insert(e.klon_idx); }
        }
        let mut idx = 0_usize;
        self.funktions_klone.retain(|k| {
            let behalten = if idx < GRUNDFUNKTIONEN.len() { true } else {
                let gauss_fit = crate::chemie::gauss_mitte_promille(k.erfolgs_quote_1k() as i32, 850, 380);
                let reife = (k.nutzungen.min(21) as i32 * 1000) / 21;
                let stabilitaet = (gauss_fit * reife) / 1000;
                (gekoppelte.contains(&idx) && stabilitaet >= 350) || stabilitaet >= 520 || k.nutzungen < 34
            };
            idx += 1;
            behalten
        });
        if self.aktiver_klon.map_or(false, |a| a >= self.funktions_klone.len()) { self.aktiver_klon = None; }
        if self.ko_klon.map_or(false, |c| c >= self.funktions_klone.len()) { self.ko_klon = None; }
        vorher.saturating_sub(self.funktions_klone.len())
    }

    pub fn registriere_tod(&mut self, x_pos: i32) {
        if let Some(idx) = self.aktiver_klon.take() {
            let seed = self.takt_zaehler.wrapping_add(x_pos.unsigned_abs() as u64);
            let mut soll_mutieren = false;
            if let Some(k) = self.funktions_klone.get_mut(idx) {
                k.tadel = k.tadel.saturating_add(1);
                if !(k.erfolge >= 5 && k.erfolge > k.tadel) && k.tadel >= k.erfolge + 4 { soll_mutieren = true; }
            }
            if soll_mutieren { self.mutiere_klon_einzigartig(idx, seed); }
        }
        let sek32_tod = x_pos.max(0) / 32;
        if let Some(eintrag) = self.orts_plan_gedaechtnis.get_mut(&(self.aktueller_karten_slot, sek32_tod)) {
            eintrag.tadel = eintrag.tadel.saturating_add(1);
            if eintrag.tadel > eintrag.erfolge { self.orts_plan_gedaechtnis.remove(&(self.aktueller_karten_slot, sek32_tod)); }
        }
        self.ko_klon = None; self.plan_takt = 0; self.plan_slot_idx = 0; self.slot_takte = 0;
        let sek = x_pos.max(0) / 64;
        if sek == self.letzter_todes_sektor { self.serien_tode_am_ort = self.serien_tode_am_ort.saturating_add(1); }
        else { self.letzter_todes_sektor = sek; self.serien_tode_am_ort = 1; }
        self.plan_spur.clear(); self.max_x_im_leben = 0; self.takte_ohne_fortschritt = 0; self.arbeits_speicher.clear();
        let _ = self.sortiere_unbewaehrte_aus();
    }

    fn bester_sieger_klon(&self, ohne_idx: usize) -> Option<PfcFunktionsKlon> {
        self.funktions_klone.iter().enumerate()
            .filter(|&(i, k)| i != ohne_idx && k.erfolge > 0 && k.erfolge >= k.tadel)
            .max_by_key(|&(_, k)| k.erfolgs_quote_1k())
            .map(|(_, k)| k.clone())
    }

    pub fn bewerte_meta_isa(&mut self, isa: crate::chemie::MetaIsa1Bit, x_pos: i32) {
        use crate::chemie::MetaIsa1Bit;
        let impuls = if isa.hat(MetaIsa1Bit::OP_LOB_STARK) { 24 }
            else if isa.hat(MetaIsa1Bit::OP_LOB_SANFT) { 6 }
            else if isa.hat(MetaIsa1Bit::OP_TADEL_STARK) { -24 }
            else if isa.hat(MetaIsa1Bit::OP_TADEL_SANFT) { -3 }
            else { 0 };
        if impuls != 0 { self.bewerte_plan_impuls(impuls, x_pos); }
    }

    pub fn bewerte_plan_impuls(&mut self, impuls: i32, x_pos: i32) {
        let Some(idx) = self.aktiver_klon else { return; };
        let seed = self.takt_zaehler.wrapping_add(x_pos.unsigned_abs() as u64);
        let sek32 = x_pos.max(0) / 32;
        let d_bot = self.letzte_botenstoffe.first().copied().unwrap_or(100);
        let n_bot = self.letzte_botenstoffe.get(2).copied().unwrap_or(100);
        let s_bot = self.letzte_botenstoffe.get(3).copied().unwrap_or(100);
        let g_bot = self.letzte_botenstoffe.get(4).copied().unwrap_or(100);
        let ruhe_faktor = ((d_bot + s_bot + g_bot) / 60).clamp(2, 7) as u32;
        let mut_schwelle_bonus = if n_bot >= 120 { ruhe_faktor.saturating_sub(1) } else { ruhe_faktor };
        let start_sek32 = self.plan_start_x.max(0) / 32;
        let dx_erreicht = (x_pos - self.plan_start_x).max(0);

        if impuls > 0 {
            if self.lob_spur.len() >= 50 { self.lob_spur.pop_front(); }
            self.lob_spur.push_back((idx, impuls));
        }
        if impuls >= 16 {
            let mut kausal_klone: Vec<usize> = Vec::new();
            for &(k_i, _) in &self.lob_spur {
                if kausal_klone.last().copied() != Some(k_i) { kausal_klone.push(k_i); }
            }
            if kausal_klone.len() >= 3 {
                let n = kausal_klone.len();
                let trio = [kausal_klone[n - 3], kausal_klone[n - 2], kausal_klone[n - 1]];
                for &weg_idx in &trio {
                    if let Some(wk) = self.funktions_klone.get_mut(weg_idx) { wk.erfolge = wk.erfolge.saturating_add(1); }
                }
                let f0 = self.funktions_klone.get(trio[0]).map(|k| k.funktionen[0]).unwrap_or(0x01);
                let f1 = self.funktions_klone.get(trio[1]).map(|k| k.funktionen[0]).unwrap_or(0x01);
                let f2 = self.funktions_klone.get(trio[2]).map(|k| k.funktionen[0]).unwrap_or(0x01);
                let mut kombi = PfcFunktionsKlon::neu(f0, 8);
                kombi.anzahl_funktionen = 3; kombi.funktionen = [f0, f1, f2]; kombi.erfolge = 2; kombi.nutzungen = 2;
                if kombi.ist_sinnvolle_folge() && !self.funktions_klone.iter().any(|x| x.gleiche_funktionsfolge(&kombi)) {
                    if let Some((schwach_idx, _)) = self.funktions_klone.iter().enumerate()
                        .filter(|&(i, _)| i >= GRUNDFUNKTIONEN.len())
                        .min_by_key(|&(_, k)| (k.erfolgs_quote_1k(), k.erfolge)) {
                        self.funktions_klone[schwach_idx] = kombi;
                    }
                }
            }
            for &vor_idx in &self.plan_spur {
                if vor_idx != idx {
                    if let Some(vk) = self.funktions_klone.get_mut(vor_idx) {
                        if (vk.funktionen[0] & 0x02) != 0 {
                            vk.erfolge = vk.erfolge.saturating_add(1);
                            vk.tadel = vk.tadel.saturating_sub(3);
                        }
                    }
                }
            }
            self.plan_spur.clear(); self.lob_spur.clear(); self.lokale_plan_tadel = 0;
            let key = (self.aktueller_karten_slot, start_sek32);
            let neu_eintrag = OrtsWegEintrag {
                klon_idx: idx, co_klon_idx: self.ko_klon, beste_takte: self.plan_takt.max(1),
                best_dx: dx_erreicht, erfolge: 1, tadel: 0,
            };
            match self.orts_plan_gedaechtnis.get_mut(&key) {
                Some(alt) if alt.klon_idx == idx => {
                    alt.erfolge = alt.erfolge.saturating_add(1);
                    alt.beste_takte = alt.beste_takte.min(self.plan_takt.max(1));
                    alt.best_dx = alt.best_dx.max(dx_erreicht);
                    if self.ko_klon.is_some() { alt.co_klon_idx = self.ko_klon; }
                }
                Some(alt) => {
                    if neu_eintrag.guete_score() >= alt.guete_score() || alt.tadel >= alt.erfolge { *alt = neu_eintrag; }
                }
                None => { self.orts_plan_gedaechtnis.insert(key, neu_eintrag); }
            }
            if let Some(k) = self.funktions_klone.get_mut(idx) {
                k.erfolge = k.erfolge.saturating_add(1);
                if k.anzahl_funktionen >= 2 || k.erfolge >= 3 {
                    let ziel_m = k.funktionen[k.anzahl_funktionen.saturating_sub(1)];
                    self.export_kette_warteschlange = Some((k.beschreibung(), self.plan_start_key, ziel_m));
                }
            }
            if let Some(ko) = self.ko_klon.and_then(|i| self.funktions_klone.get_mut(i)) { ko.erfolge = ko.erfolge.saturating_add(1); }
            self.aktiver_klon = None; self.ko_klon = None; self.plan_takt = 0; self.plan_slot_idx = 0; self.slot_takte = 0;
        } else if impuls <= -6 {
            let key_tad = (self.aktueller_karten_slot, start_sek32);
            if let Some(alt) = self.orts_plan_gedaechtnis.get_mut(&key_tad) {
                if alt.klon_idx == idx {
                    alt.tadel = alt.tadel.saturating_add(1);
                    if alt.tadel > alt.erfolge { self.orts_plan_gedaechtnis.remove(&key_tad); }
                }
            }
            if sek32 == self.lokaler_plan_sektor { self.lokale_plan_tadel = self.lokale_plan_tadel.saturating_add(1); }
            else { self.lokaler_plan_sektor = sek32; self.lokale_plan_tadel = 1; }
            let mut soll_mutieren = false;
            if let Some(k) = self.funktions_klone.get_mut(idx) {
                k.tadel = k.tadel.saturating_add(1);
                if self.lokale_plan_tadel >= 3 { k.strecken_fuer_hindernis(); self.lokale_plan_tadel = 0; }
                else if !(k.erfolge >= 5 && k.erfolge > k.tadel) && k.tadel >= k.erfolge + mut_schwelle_bonus { soll_mutieren = true; }
            }
            if soll_mutieren { self.mutiere_klon_einzigartig(idx, seed); }
            self.aktiver_klon = None; self.ko_klon = None; self.plan_takt = 0; self.plan_slot_idx = 0; self.slot_takte = 0;
        }
    }

    pub fn aktiver_plan_maske(&self) -> Option<u8> {
        if self.innen_fokus_takte > 0 { return Some(0x00); }
        let idx = self.aktiver_klon?;
        let haupt = self.funktions_klone.get(idx)?.aktive_funktion(self.plan_slot_idx)?;
        if let Some(ko_f) = self.ko_klon.and_then(|i| self.funktions_klone.get(i)).and_then(|k| k.aktive_funktion(self.plan_slot_idx)) {
            return Some(kombiniere_funktionen(haupt, ko_f));
        }
        Some(haupt)
    }

    pub fn status_text(&self) -> String {
        if let Some(idx) = self.aktiver_klon {
            if let Some(k) = self.funktions_klone.get(idx) {
                return format!("{}[#{} {}:{}/{}]", self.modus.kurzname(), idx + 1, k.lisp_baum.to_lisp(), k.erfolge, k.tadel);
            }
        }
        self.modus.kurzname().to_string()
    }

    fn waehle_funktions_klon(&mut self, x_pos: i32) {
        if let Some((idx, ko)) = exekutive::waehle_explorations_klon(
            &mut self.funktions_klone, &self.gescheiterte_ort_klone, &mut self.plan_spur,
            self.takt_zaehler, x_pos, self.takte_ohne_fortschritt, self.letzte_botenstoffe,
        ) {
            self.aktiver_klon = Some(idx); self.ko_klon = ko; self.plan_takt = 0;
            self.plan_slot_idx = 0; self.slot_takte = 0; self.plan_start_x = x_pos;
        }
    }

    pub fn merke_plan_kontext(&mut self, key: [u64; 16]) {
        if self.aktiver_klon.is_some() && self.plan_takt <= 1 { self.plan_start_key = key; }
    }

    pub fn entnehme_bewaehrte_kette(&mut self) -> Option<(String, [u64; 16], u8)> {
        self.export_kette_warteschlange.take()
    }

    pub fn simuliere_route_auf_karte(&mut self, level_slot: usize, x_pos: i32, pfad: &[(i32, i32, i32); 8]) {
        self.aktueller_karten_slot = level_slot;
        if self.aktiver_klon.is_some() || self.modus == ExekutivModus::Konsolidierung { return; }
        if let Some((idx, ko)) = kopfkino::waehle_kopfkino_route(
            &mut self.funktions_klone, &self.orts_plan_gedaechtnis, &self.gescheiterte_ort_klone,
            &mut self.plan_spur, level_slot, x_pos, pfad,
        ) {
            self.aktiver_klon = Some(idx); self.ko_klon = ko; self.plan_takt = 0;
            self.plan_slot_idx = 0; self.slot_takte = 0; self.plan_start_x = x_pos;
            self.modus = ExekutivModus::Kopfkino;
        }
    }

    pub fn melde_ereignis_uebergang(&mut self, war_in_luft: bool, jetzt_auf_boden: bool, hindernis_vorbei: bool, erwartung_erfuellt: bool, x_pos: i32) {
        let Some(idx) = self.aktiver_klon else { return; };
        let n = self.funktions_klone.get(idx).map(|k| k.anzahl_funktionen.clamp(1, 3) as u16).unwrap_or(1);
        let akt_f = self.funktions_klone.get(idx).and_then(|k| k.aktive_funktion(self.plan_slot_idx)).unwrap_or(0);
        let bogen_mitte = if (akt_f & 0x20) != 0 { 26 } else { 18 };
        let bogen_gauss = crate::chemie::gauss_mitte_promille(self.slot_takte as i32, bogen_mitte, 8);
        let schritt_abgeschlossen = if (akt_f & 0x04) != 0 {
            (war_in_luft && jetzt_auf_boden) || (self.slot_takte as i32 > bogen_mitte && bogen_gauss < 450)
        } else {
            hindernis_vorbei || erwartung_erfuellt || self.slot_takte >= 13
        };
        if schritt_abgeschlossen {
            self.plan_slot_idx += 1; self.slot_takte = 0;
            if self.plan_slot_idx >= n {
                let dx = x_pos - self.plan_start_x;
                let ist_rueckzug = self.funktions_klone.get(idx).map_or(false, |k| (k.funktionen[0] & 0x02) != 0);
                if ist_rueckzug && dx < -16 && self.takte_ohne_fortschritt >= 18 {
                    if let Some(k) = self.funktions_klone.get_mut(idx) { k.erfolge = k.erfolge.saturating_add(1); k.tadel = k.tadel.saturating_sub(2); }
                } else if dx > 16 {
                    let sek32 = self.plan_start_x.max(0) / 32;
                    self.gescheiterte_ort_klone.retain(|&(s, _)| s != sek32);
                    if let Some(k) = self.funktions_klone.get_mut(idx) { k.erfolge = k.erfolge.saturating_add(1); }
                    let key = (self.aktueller_karten_slot, sek32);
                    let neu_probe = OrtsWegEintrag { klon_idx: idx, co_klon_idx: self.ko_klon, beste_takte: self.plan_takt.max(1), best_dx: dx, erfolge: 1, tadel: 0 };
                    let abloesen = match self.orts_plan_gedaechtnis.get(&key) {
                        None => true,
                        Some(alt) if alt.klon_idx == idx => true,
                        Some(alt) => neu_probe.guete_score() > alt.guete_score(),
                    };
                    if abloesen { self.orts_plan_gedaechtnis.insert(key, neu_probe); }
                    if dx > 24 && idx < GRUNDFUNKTIONEN.len() && self.funktions_klone.len() < 36 {
                        self.mutiere_klon_einzigartig(idx, self.takt_zaehler.wrapping_add(x_pos.unsigned_abs() as u64));
                    }
                } else if (akt_f & 0x04) != 0 {
                    let s32 = x_pos.max(0) / 32;
                    if !self.gescheiterte_ort_klone.contains(&(s32, idx)) { self.gescheiterte_ort_klone.push((s32, idx)); }
                    self.orts_plan_gedaechtnis.remove(&(self.aktueller_karten_slot, s32));
                    if let Some(k) = self.funktions_klone.get_mut(idx) { k.tadel = k.tadel.saturating_add(1); }
                }
                self.aktiver_klon = None; self.ko_klon = None; self.plan_takt = 0; self.plan_slot_idx = 0;
            }
        }
    }

    pub fn verarbeite_30hz(&mut self, x_pos: i32, letzte_maske: u8, stimmungs_nachklang: i32, basis_boten: [i32; 5]) -> [i32; 5] {
        self.takt_zaehler = self.takt_zaehler.saturating_add(1);
        self.letzte_botenstoffe = basis_boten;
        self.innen_fokus_cooldown = self.innen_fokus_cooldown.saturating_sub(1);
        if self.innen_fokus_takte > 0 {
            self.innen_fokus_takte -= 1; self.modus = ExekutivModus::Konsolidierung;
            let mut innen = basis_boten;
            innen[0] = (innen[0] + 12).clamp(50, 150); innen[3] = (innen[3] + 14).clamp(50, 150); innen[4] = (innen[4] + 14).clamp(50, 150);
            return innen;
        }
        let d_bot = basis_boten.first().copied().unwrap_or(100);
        if self.innen_fokus_cooldown == 0 && self.takte_ohne_fortschritt == 0 && self.aktiver_klon.is_none()
            && stimmungs_nachklang >= 18 && crate::chemie::gauss_mitte_promille(d_bot, 128, 16) >= 650 && self.takt_zaehler % 144 == 0 {
            self.innen_fokus_takte = 16; self.innen_fokus_cooldown = 360; self.modus = ExekutivModus::Konsolidierung;
        }
        if x_pos > self.max_x_im_leben + 8 {
            self.max_x_im_leben = x_pos; self.takte_ohne_fortschritt = 0;
            if x_pos.max(0) / 64 > self.letzter_todes_sektor { self.serien_tode_am_ort = 0; }
        } else { self.takte_ohne_fortschritt = self.takte_ohne_fortschritt.saturating_add(1); }
        let sek32 = x_pos.max(0) / 32;
        if self.arbeits_speicher.len() >= 12 { self.arbeits_speicher.pop_front(); }
        self.arbeits_speicher.push_back((sek32, letzte_maske));
        let wiederholungen = self.arbeits_speicher.iter().filter(|&&(s, m)| s == sek32 && m == letzte_maske && m != 0).count();
        self.modus = if stimmungs_nachklang <= -55 && self.takte_ohne_fortschritt < 55 { ExekutivModus::Konsolidierung }
            else if self.serien_tode_am_ort >= 2 || self.takte_ohne_fortschritt >= 18 || wiederholungen >= 4 { ExekutivModus::Exploration }
            else { ExekutivModus::Fokus };
        if let Some(idx) = self.aktiver_klon {
            self.plan_takt = self.plan_takt.saturating_add(1); self.slot_takte = self.slot_takte.saturating_add(1);
            if self.plan_takt >= 24 && crate::chemie::gauss_mitte_promille((x_pos - self.plan_start_x).abs(), 0, 10) >= 600 {
                let s32 = x_pos.max(0) / 32;
                if !self.gescheiterte_ort_klone.contains(&(s32, idx)) { self.gescheiterte_ort_klone.push((s32, idx)); }
                self.orts_plan_gedaechtnis.remove(&(self.aktueller_karten_slot, s32));
                self.aktiver_klon = None; self.ko_klon = None; self.plan_takt = 0; self.plan_slot_idx = 0; self.slot_takte = 0;
                self.waehle_funktions_klon(x_pos);
            }
        } else if self.modus == ExekutivModus::Exploration && self.takte_ohne_fortschritt >= 18 { self.waehle_funktions_klon(x_pos); }
        let (mod_boten, schub) = exekutive::moduliere_botenstoffe(self.modus, self.aktiver_klon, basis_boten);
        self.neugier_schub = schub;
        mod_boten
    }
}
