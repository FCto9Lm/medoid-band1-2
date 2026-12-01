//! Areal 6: Motorischer Kortex (Schlanker Koordinator fuer die 5 Ebenen & geteilten Pools).

pub mod forth_vm;
pub mod gemeinsam;
pub mod hoeren;
pub mod laufen_sprinten;
pub mod sehen;
pub mod springen;
pub mod stoppen_ducken;

use nca_core::{BREITE, NcaRaum, ZELLEN, Zustand2Bit};
use crate::hippocampus::delta_store::EchoTreffer;
use crate::sinne_thalamus::LatestSnapshot;

pub use gemeinsam::kammer_io::{
    ALLE_KANAELE, KANAL_OBEN, KANAL_SPANNUNG, KANAL_UNTEN, KANAL_VORN, KANAL_ZURUECK,
    MAX_MOTOR_KLONE, MotorEbene, code_zu_maske, maske_zu_code, maske_zu_welt_id,
};
use gemeinsam::kammer_io::{addiere_kanal_reiz, errege_kammer_maske, lese_zonen_kandidat, zone_fuer_kanal};
pub use gemeinsam::klon_pool::MotorRaumKlon;

pub struct MotorischerKortex {
    pub motor_kammer: NcaRaum, pub klone: Vec<MotorRaumKlon>,
    pub aktiver_klon: usize, pub ko_klon: Option<usize>,
    pub pfc_plan_maske: Option<u8>, pub letzte_maske: u8,
    pub letzte_quelle: &'static str, pub letzter_gedanke: String, pub gedanken_alter: u8,
    pub kanal_bilanz: [i32; 5], kanal_ermuedung: [i32; 5], letzte_reize: [bool; 4],
    letzter_frei_x: i32, friedens_takte: u32, war_in_der_luft: bool, war_in_gefahr: bool,
    pub letztes_vertrauen: i32, pub energie: i32, pub neugier: i32,
    pub orts_hinweis: (i32, i32, i32), pub wut: i32, pub wut_verstaerkung: i32,
    pub wut_abbau_schritt: i32, pub gaba_daempfung: i32,
    pub energie_pause_start: i32, pub energie_pause_ende: i32, pub energie_erholung_takt: i32,
    pub energie_lauf_schub: i32, pub energie_sprung_kosten: i32,
    pub energie_lob_schub: i32, pub energie_tadel_abzug: i32, pub neugier_teiler: i32,
    pub max_klone: usize, pub klon_distanz: u32, pub klon_neugier_min: i32,
    pub klon_mutation_takte: u32, pub klon_mutation_streuung: i32,
    pub botenstoff_min: i32, pub botenstoff_max: i32,
    lauf_schritt_zaehler: u8, vorwaerts_fluss: u8,
    pub arbeits_sattigung: [i32; 32], pub refraktaer_verbot: [u8; 32], pub refraktaer_kanal: [u32; 5],
    pub ort_feststeck_takte: u32, pub areal_anders_druck: u8,
    pub halte_maske: u8, pub halte_rest_takte: u8,
    pub rueckzug_rest_takte: u8, pub rueckzug_genutzt: bool,
    pub war_in_luft_kante: bool, pub absprung_x_kante: i32,
    arbeits_anker_x: i32, max_x_im_leben: i32, erholt_sich: bool,
}

impl MotorischerKortex {
    pub const fn neu() -> Self {
        Self {
            motor_kammer: NcaRaum::neu(), klone: Vec::new(), aktiver_klon: 0, ko_klon: None,
            pfc_plan_maske: None, letzte_maske: KANAL_VORN, letzte_quelle: "START",
            letzter_gedanke: String::new(), gedanken_alter: 0, kanal_bilanz: [0; 5],
            kanal_ermuedung: [0; 5], letzte_reize: [false; 4], letzter_frei_x: 0,
            friedens_takte: 0, war_in_der_luft: false, war_in_gefahr: false, letztes_vertrauen: 0,
            energie: 100, neugier: 1, orts_hinweis: (0, 0, 0), wut: 0, wut_verstaerkung: 2,
            wut_abbau_schritt: 2, energie_pause_start: 15, energie_pause_ende: 60,
            energie_erholung_takt: 5, energie_lauf_schub: 6, energie_sprung_kosten: 3,
            energie_lob_schub: 20, energie_tadel_abzug: 25, neugier_teiler: 14, max_klone: 8,
            klon_distanz: 20, klon_neugier_min: 5, klon_mutation_takte: 450,
            klon_mutation_streuung: 14, botenstoff_min: 50, botenstoff_max: 150, gaba_daempfung: 2,
            lauf_schritt_zaehler: 0, vorwaerts_fluss: 0, arbeits_sattigung: [0; 32],
            refraktaer_verbot: [0; 32], refraktaer_kanal: [0; 5], ort_feststeck_takte: 0,
            areal_anders_druck: 0, halte_maske: 0, halte_rest_takte: 0, rueckzug_rest_takte: 0,
            rueckzug_genutzt: false, war_in_luft_kante: false, absprung_x_kante: 0,
            arbeits_anker_x: 0, max_x_im_leben: 0, erholt_sich: false,
        }
    }

    pub fn speichere_motor_gedaechtnis(&self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_motor_datei(pfad, &self.kanal_bilanz, &self.klone)
    }

    pub fn lade_motor_gedaechtnis(&mut self, pfad: &std::path::Path) -> usize {
        let n = crate::speicher_io::lade_motor_datei(pfad, &mut self.kanal_bilanz, &mut self.klone);
        if let Some(erster) = self.klone.first() { self.aktiver_klon = 0; self.kanal_bilanz = erster.kanal_bilanz; }
        n
    }

    pub fn respawn_reset(&mut self) {
        if let Some(akt) = self.klone.get_mut(self.aktiver_klon) { akt.tode_im_klon = akt.tode_im_klon.saturating_add(1); }
        self.war_in_gefahr = false; self.motor_kammer = NcaRaum::neu();
        for klon in &mut self.klone {
            klon.raum = NcaRaum::neu();
            for k in 0..5 {
                if klon.kanal_bilanz[k] < -2 { klon.kanal_bilanz[k] += crate::chemie::homoeostase_schritt(klon.kanal_bilanz[k], 0, 4); }
                else if klon.kanal_bilanz[k] > 8 { klon.kanal_bilanz[k] += crate::chemie::homoeostase_schritt(klon.kanal_bilanz[k], 8, 4); }
            }
        }
        for k in 0..5 { if self.kanal_bilanz[k] < 0 { self.kanal_bilanz[k] += crate::chemie::homoeostase_schritt(self.kanal_bilanz[k], 0, 4); } }
        self.gedanken_alter = 99; self.ko_klon = None; self.letzte_maske = KANAL_VORN;
        self.letzte_quelle = "RESPAWN"; self.war_in_der_luft = false; self.kanal_ermuedung = [0; 5];
        self.letzte_reize = [false; 4]; self.energie = 100; self.neugier = 1; self.wut = 0;
        self.lauf_schritt_zaehler = 0; self.vorwaerts_fluss = 0; self.arbeits_sattigung = [0; 32];
        self.refraktaer_verbot = [0; 32]; self.refraktaer_kanal = [0; 5]; self.ort_feststeck_takte = 0;
        self.halte_maske = 0; self.halte_rest_takte = 0; self.max_x_im_leben = 0; self.erholt_sich = false;
    }

    fn ziel_ebene(&self, snap: &LatestSnapshot, echos: &[EchoTreffer]) -> MotorEbene {
        if let Some(pm) = self.pfc_plan_maske { return MotorEbene::aus_maske(pm); }
        if let Some(em) = echos.first().and_then(|e| code_zu_maske(&e.aktion_wort)) { return MotorEbene::aus_maske(em); }
        if self.erholt_sich || snap.sektoren.kopf_oben != Zustand2Bit::Ruhig { return MotorEbene::StoppenDucken; }
        if !snap.auf_boden || snap.sektoren.vorderraum != Zustand2Bit::Ruhig
            || snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig || snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig {
            return MotorEbene::Springen;
        }
        MotorEbene::LaufenSprinten
    }

    pub fn chemotaxis_impuls(&mut self, impuls: i32) {
        if impuls == 0 { return; }
        let plast = self.klone.get(self.aktiver_klon).map(|k| k.plastizitaet_prozent()).unwrap_or(100);
        let roh = if impuls > 0 { (impuls / 6).max(2) } else { (impuls / 6).min(-2) };
        let delta = if roh > 0 { ((roh * plast) / 100).max(1) } else { ((roh * plast) / 100).min(-1) };
        for k in 0..5 {
            if (self.letzte_maske & (1 << k)) != 0 {
                let eff = if self.kanal_bilanz[k].abs() >= 8 {
                    if delta > 0 { ((delta * 618) / 1000).max(1) } else { ((delta * 618) / 1000).min(-1) }
                } else { delta };
                self.kanal_bilanz[k] = (self.kanal_bilanz[k] + eff).clamp(-8, 16);
            }
        }
        let dopa = self.klone.get(self.aktiver_klon).and_then(|k| k.botenstoffe.first().copied()).unwrap_or(100);
        if let Some(akt) = self.klone.get_mut(self.aktiver_klon) {
            akt.kanal_bilanz = self.kanal_bilanz;
            if impuls > 0 && self.letzte_quelle != "LEVEL-SCHLAF" { akt.erfolge = akt.erfolge.saturating_add(1); akt.takte_ohne_erfolg = 0; }
        }
        if impuls > 0 {
            if let Some(ko) = self.ko_klon.and_then(|i| self.klone.get_mut(i)) { ko.erfolge = ko.erfolge.saturating_add(1); }
            sehen::verstaerke_sicht_nische(&mut self.klone, self.aktiver_klon, &self.letzte_reize, 2);
            self.energie = (self.energie + ((self.energie_lob_schub * dopa) / 100).max(4)).clamp(0, 100);
            self.arbeits_sattigung = [0; 32]; self.kanal_ermuedung = [0; 5]; self.erholt_sich = false; self.wut = 0;
            for k in 0..5 { if self.kanal_bilanz[k] < 0 { self.kanal_bilanz[k] = 0; } }
        } else if !self.erholt_sich {
            self.friedens_takte = 0;
            self.wut = (self.wut + self.wut_verstaerkung.max(0)).clamp(0, 12);
            self.energie = (self.energie - self.energie_tadel_abzug).clamp(0, 100);
        }
    }

    pub fn erwartungs_impuls(&mut self, erfuellt: bool) {
        let idx = usize::from(self.letzte_maske & 0x1F);
        if erfuellt {
            self.energie = (self.energie + 3).clamp(0, 100);
            if let Some(s) = self.arbeits_sattigung.get_mut(idx) { *s = (*s - 1).max(0); }
        } else {
            self.neugier = (self.neugier + 2).clamp(1, 7);
            if let Some(s) = self.arbeits_sattigung.get_mut(idx) { *s = (*s + 2).min(8); }
        }
    }

    fn ueberlagere_kanaele(&mut self, snap: &LatestSnapshot, echo_reiz: &[i32; ZELLEN], verbrannte: &[String]) -> u8 {
        let mut reiz = *echo_reiz;
        if self.rueckzug_rest_takte > 0 { self.rueckzug_rest_takte -= 1; addiere_kanal_reiz(&mut reiz, 1, 16); addiere_kanal_reiz(&mut reiz, 0, -16); }
        for k in 0..5 { addiere_kanal_reiz(&mut reiz, k, 2 + (self.kanal_bilanz[k] / 6).clamp(-3, 5) - self.kanal_ermuedung[k]); }
        let mut eff_neugier = (self.neugier - self.gaba_daempfung).max(1);
        if self.wut > 0 {
            eff_neugier = (eff_neugier + ((self.wut / 2).max(1) - (self.gaba_daempfung / 2)).max(1)).clamp(1, 10);
            let frust = ((1000 - crate::chemie::gauss_mitte_promille(self.wut, 0, 5)) * 6) / crate::chemie::SKALA;
            addiere_kanal_reiz(&mut reiz, 0, -frust); addiere_kanal_reiz(&mut reiz, 4, -(2 + self.wut / 2));
            if snap.sektoren.ruecken == Zustand2Bit::Ruhig { addiere_kanal_reiz(&mut reiz, 1, frust / 2); }
        }
        let boten = self.klone.get(self.aktiver_klon).map(|k| k.botenstoffe).unwrap_or([100; 4]);
        stoppen_ducken::steuere_bremse_und_schutz(snap, &mut reiz, self.gaba_daempfung);
        laufen_sprinten::steuere_horizontal(snap, &mut reiz, boten[0], self.energie, self.wut, self.ort_feststeck_takte, self.orts_hinweis, self.kanal_ermuedung[2], self.letzte_maske);
        springen::steuere_sprung_ebene(snap, &mut reiz, boten[1], self.energie, self.wut, self.pfc_plan_maske, self.letzte_maske);
        if snap.status_code >= 2 && self.energie >= 40 { addiere_kanal_reiz(&mut reiz, 4, 3); }
        if self.orts_hinweis.0 >= 3 || self.orts_hinweis.2 >= 4 { eff_neugier = (eff_neugier + 2).clamp(1, 10); }

        let phase = crate::chemie::klon_phase_milligrad((snap.takt_nr as usize).wrapping_add(snap.x_pos.unsigned_abs() as usize / 8));
        let rausch_k = ((phase / 72_000) as usize).min(4);
        addiere_kanal_reiz(&mut reiz, rausch_k, ((eff_neugier * 144) / boten[2].max(50)).clamp(2, 13));
        springen::pruefe_kanten_absprung(snap, self.letzte_maske, &mut self.war_in_luft_kante, &mut self.absprung_x_kante, &mut self.refraktaer_verbot, &mut self.halte_rest_takte);

        let im_kipp = self.ort_feststeck_takte.saturating_add(u32::from(self.areal_anders_druck) * 21) >= 144;
        if self.areal_anders_druck >= 3 && self.letzte_maske != 0 && self.halte_rest_takte <= 5 {
            self.halte_rest_takte = 0;
            for k in 0..5 { if (self.letzte_maske & (1 << k)) != 0 { addiere_kanal_reiz(&mut reiz, k, -(i32::from(self.areal_anders_druck) * 2)); } }
        }
        for k in 0..5 { if self.refraktaer_kanal[k] >= 55 { addiere_kanal_reiz(&mut reiz, k, -((self.refraktaer_kanal[k] / 21).min(13) as i32)); } }
        for m in 1_u8..32 {
            let satt = self.arbeits_sattigung[m as usize];
            let verb = im_kipp && self.refraktaer_verbot[m as usize] > 0;
            if satt >= 2 || verb {
                let abzug = if verb { 16 } else { satt };
                for k in 0..5 { if (m & (1 << k)) != 0 { addiere_kanal_reiz(&mut reiz, k, -abzug); } }
            }
        }
        let rohr_block = snap.sektoren.vorderraum != Zustand2Bit::Ruhig && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig;
        for vm in verbrannte.iter().filter_map(|s| code_zu_maske(s)) {
            if rohr_block && (vm & KANAL_OBEN) != 0 { continue; }
            for k in 0..5 { if (vm & (1 << k)) != 0 { addiere_kanal_reiz(&mut reiz, k, -5); } }
        }
        let veto = snap.auf_boden && crate::chemie::gauss_mitte_promille(self.energie, 75, 32) < 420 && snap.sektoren.vorderraum == Zustand2Bit::Ruhig && snap.sektoren.fuss_vorne == Zustand2Bit::Ruhig;
        if let Some(pm) = self.pfc_plan_maske.filter(|_| !veto) {
            if rohr_block || !verbrannte.iter().filter_map(|s| code_zu_maske(s)).any(|vm| vm == (pm & 0x1F)) {
                for k in 0..5 {
                    if (pm & (1 << k)) != 0 { self.kanal_ermuedung[k] = 0; addiere_kanal_reiz(&mut reiz, k, 16); }
                    else { addiere_kanal_reiz(&mut reiz, k, -4); }
                }
            }
        }
        if let Some(ko) = self.ko_klon.and_then(|i| self.klone.get(i)) {
            if let Some(zk) = ko.staerkste_muskel_zone() {
                let (y0, y1, x0, x1) = zone_fuer_kanal(zk);
                let schub = (ko.kanal_bilanz[zk] / 6).clamp(1, 3);
                for y in y0..y1 { for x in x0..x1 { let idx = y * BREITE + x; reiz[idx] = (reiz[idx] + (ko.raum.zellen[idx] / 3).clamp(-3, 4) + schub).clamp(-24, 24); } }
            }
        }
        if let Some(akt) = self.klone.get(self.aktiver_klon) {
            let forth_m = forth_vm::fuehre_aus(akt.forth_prog, snap);
            for k in 0..5 {
                if (forth_m & (1 << k)) != 0 { addiere_kanal_reiz(&mut reiz, k, 5); }
            }
        }
        let achtsam = snap.auf_boden && self.vorwaerts_fluss <= 2 && (snap.sektoren.vorderraum != Zustand2Bit::Ruhig || snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig || self.orts_hinweis.0 > 0);
        self.motor_kammer.takt(&reiz, 0);
        if achtsam { self.motor_kammer.takt(&reiz, 0); }
        let mut cand = lese_zonen_kandidat(&self.motor_kammer);
        if (cand & KANAL_OBEN) != 0 && (cand & (KANAL_VORN | KANAL_ZURUECK)) == 0 && snap.sektoren.vorderraum != Zustand2Bit::Ruhig { cand |= KANAL_VORN; }
        let m01_gesperrt = verbrannte.iter().any(|v| v == "M01") || self.kanal_bilanz[0] < -2;
        if cand == 0 || (im_kipp && self.refraktaer_verbot[(cand & 0x1F) as usize] > 0) {
            for step in 0..32_u8 {
                let c = ((rausch_k as u8).wrapping_add(step.wrapping_mul(13))) & 0x1F;
                if c != 0 && self.refraktaer_verbot[c as usize] == 0 && !verbrannte.iter().any(|v| v == &maske_zu_code(c)) { return c; }
            }
            if eff_neugier >= 4 || m01_gesperrt { ALLE_KANAELE[(rausch_k + 1) % ALLE_KANAELE.len()] } else { KANAL_VORN }
        } else { cand }
    }

    pub fn kammer_telemetrie(&self) -> (u32, i32, String) {
        let aktive: u32 = self.motor_kammer.aktiv.iter().map(|&a| u32::from(a)).sum();
        let namen = ["vorn", "zur", "oben", "unt", "span"];
        let bilanz = (0..5).map(|k| format!("{}:{}", namen[k], self.kanal_bilanz[k])).collect::<Vec<_>>().join(",");
        let (fokus, ebene, f_code) = self.klone.get(self.aktiver_klon).map(|k| (k.fokus_kuerzel(), k.ebene().kuerzel(), forth_vm::disassembliere(k.forth_prog))).unwrap_or(("FREI", "LAUF", String::new()));
        let top = if let Some(ko_idx) = self.ko_klon {
            let kf = self.klone.get(ko_idx).map(|k| k.fokus_kuerzel()).unwrap_or("FREI");
            format!("{bilanz},wut:{},klone:{}+{}/{}[{}:{}+{}]", self.wut, self.aktiver_klon + 1, ko_idx + 1, self.max_klone.max(1), ebene, fokus, kf)
        } else {
            format!("{bilanz},wut:{},klone:{}/{}[{}:{} | {f_code}]", self.wut, self.aktiver_klon + 1, self.max_klone.max(1), ebene, fokus)
        };
        (aktive, self.letztes_vertrauen, top)
    }

    pub fn waehle_30hz(
        &mut self, snap: &LatestSnapshot, gedanken_satz: &str, echos: &[EchoTreffer],
        warnungen: &[EchoTreffer], verbrannte_aktionen: &[String], notfall_ausweichen: bool,
    ) -> u8 {
        let ebene = self.ziel_ebene(snap, echos);
        let sig = sehen::kontext_signatur(snap);
        let reize = sehen::erfasse_sicht_reize(snap, self.orts_hinweis);
        self.letzte_reize = reize;
        let sync = gemeinsam::klon_pool::KlonSyncParams {
            konflikt: notfall_ausweichen, ziel_ebene: ebene, sig, reize, kanal_bilanz: self.kanal_bilanz,
            neugier: self.neugier, klon_neugier_min: self.klon_neugier_min, klon_distanz: self.klon_distanz,
            max_klone: self.max_klone, klon_mutation_takte: self.klon_mutation_takte,
            klon_mutation_streuung: self.klon_mutation_streuung, botenstoff_min: self.botenstoff_min,
            botenstoff_max: self.botenstoff_max,
        };
        if gemeinsam::klon_pool::synchronisiere_ebenen_klon(
            &mut self.klone, &mut self.aktiver_klon, &mut self.ko_klon, &mut self.motor_kammer,
            &mut self.kanal_bilanz, &mut self.war_in_gefahr, snap, &sync,
        ) { sehen::verstaerke_sicht_nische(&mut self.klone, self.aktiver_klon, &self.letzte_reize, 2); }

        let mut akustik_reiz = [0_i32; ZELLEN];
        let multi_echo = hoeren::verarbeite_akustik_und_echos(
            snap, &mut self.motor_kammer, &mut akustik_reiz, echos, warnungen, &self.arbeits_sattigung,
        );
        if self.war_in_der_luft && snap.auf_boden {
            self.motor_kammer = NcaRaum::neu(); self.war_in_der_luft = false;
            if snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig {
                let reflex = self.ueberlagere_kanaele(snap, &akustik_reiz, verbrannte_aktionen);
                errege_kammer_maske(&mut self.motor_kammer, reflex, 8);
                self.letzte_quelle = "LANDUNG-REFLEX"; self.letzte_maske = reflex; return reflex;
            }
            if echos.is_empty() && !notfall_ausweichen && self.pfc_plan_maske.is_none() {
                self.letzte_quelle = "LANDUNG"; self.letzte_maske = KANAL_VORN; return KANAL_VORN;
            }
        }
        if !snap.auf_boden && self.pfc_plan_maske.is_some() { self.war_in_der_luft = true; }
        let spiel_n = (crate::chemie::gauss_mitte_promille(self.energie, 78, 22) * 5) / 1000;
        self.neugier = spiel_n.max((100 - self.energie) / self.neugier_teiler.max(1)).clamp(1, 7);
        self.letztes_vertrauen = snap.situations_vertrauen + if !echos.is_empty() { 2 } else { 0 };
        let tragkraft = ((if self.energie >= 15 { 3 } else { 2 }) + self.letztes_vertrauen.max(0)).clamp(3, 5);
        if let Some((luft_m, verbrauch, quelle)) = springen::steuere_luftphase(
            snap, &mut self.motor_kammer, self.pfc_plan_maske, tragkraft, self.energie_sprung_kosten,
        ) { self.energie = (self.energie + verbrauch).clamp(0, 100); self.letzte_quelle = quelle; self.letzte_maske = luft_m; return luft_m; }

        if snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig {
            self.friedens_takte = self.friedens_takte.saturating_add(1);
            if self.friedens_takte % 20 == 0 {
                for k in 0..5 {
                    if self.kanal_bilanz[k] > 4 { self.kanal_bilanz[k] -= 1; } else if self.kanal_bilanz[k] < 0 { self.kanal_bilanz[k] += 1; }
                }
            }
        } else { self.friedens_takte = 0; }
        if (snap.x_pos - self.letzter_frei_x).abs() >= 8 {
            self.letzter_frei_x = snap.x_pos; self.kanal_ermuedung = [0; 5];
            self.wut = (self.wut - self.wut_abbau_schritt.max(1)).max(0);
            for k in 0..5 { if self.kanal_bilanz[k] < 0 { self.kanal_bilanz[k] += 1; } }
        } else if self.letzte_maske != 0 {
            for k in 0..5 { if (self.letzte_maske & (1 << k)) != 0 { self.kanal_ermuedung[k] = (self.kanal_ermuedung[k] + 2).min(18); } }
        }
        if snap.x_pos >= self.max_x_im_leben + 24 {
            self.max_x_im_leben = snap.x_pos; self.arbeits_anker_x = snap.x_pos; self.arbeits_sattigung = [0; 32];
            if let Some(akt) = self.klone.get_mut(self.aktiver_klon) {
                akt.nutzungen = akt.nutzungen.saturating_add(1);
                if akt.erfolge < akt.nutzungen { akt.erfolge = akt.erfolge.saturating_add(1); }
                akt.takte_ohne_erfolg = 0;
            }
            if let Some(ko) = self.ko_klon.and_then(|i| self.klone.get_mut(i)) {
                ko.nutzungen = ko.nutzungen.saturating_add(1);
                if ko.erfolge < ko.nutzungen { ko.erfolge = ko.erfolge.saturating_add(1); }
            }
            sehen::verstaerke_sicht_nische(&mut self.klone, self.aktiver_klon, &self.letzte_reize, 1);
        }
        if notfall_ausweichen {
            if self.ort_feststeck_takte >= 34 { self.wut = (self.wut + 1).clamp(0, 10); }
            for k in 0..5 { if (self.letzte_maske & (1 << k)) != 0 { self.kanal_ermuedung[k] = (self.kanal_ermuedung[k] + 6).min(18); } }
            let wahl = self.ueberlagere_kanaele(snap, &akustik_reiz, verbrannte_aktionen);
            self.letzte_quelle = "ENTHEMMUNG"; self.letzte_maske = wahl; return wahl;
        }
        if self.letzter_gedanke != gedanken_satz { self.letzter_gedanke = gedanken_satz.to_string(); self.gedanken_alter = 0; }
        else { self.gedanken_alter = self.gedanken_alter.saturating_add(1); }
        let rohr_block = snap.sektoren.vorderraum != Zustand2Bit::Ruhig && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig;
        let ist_verbrannt = multi_echo.map_or(false, |em| {
            if rohr_block && (em & KANAL_OBEN) != 0 { return false; }
            verbrannte_aktionen.iter().filter_map(|s| code_zu_maske(s)).any(|vm| vm == em)
        });
        let mut wunsch = match multi_echo {
            Some(em) if !ist_verbrannt && !(self.neugier >= 5 && self.arbeits_sattigung[(em & 0x1F) as usize] >= 2) => {
                self.letzte_quelle = if echos.len() > 1 { "MULTI-ECHO" } else { "ECHO" };
                if em != 0 && em != KANAL_VORN { errege_kammer_maske(&mut self.motor_kammer, em, 6); }
                em
            }
            _ => { self.letzte_quelle = "KAMMER"; self.ueberlagere_kanaele(snap, &akustik_reiz, verbrannte_aktionen) }
        };
        let sero = self.klone.get(self.aktiver_klon).and_then(|k| k.botenstoffe.get(3).copied()).unwrap_or(100);
        if self.energie < ((self.energie_pause_start * sero) / 100).clamp(5, 35) { self.erholt_sich = true; }
        else if self.energie >= ((self.energie_pause_ende * sero) / 100).clamp(30, 85) && self.erholt_sich {
            self.erholt_sich = false; self.kanal_ermuedung = [0; 5];
            for k in 0..5 { if self.kanal_bilanz[k] < -2 { self.kanal_bilanz[k] += 2; } }
        }
        if stoppen_ducken::pruefe_atempause(snap, echos, self.erholt_sich, self.orts_hinweis) { wunsch = 0; self.letzte_quelle = "ATEMPAUSE"; self.wut = self.wut.saturating_sub(1); }
        if let Some(sm) = laufen_sprinten::pruefe_kleinhirn_schwung(snap, wunsch, self.vorwaerts_fluss, self.energie, self.orts_hinweis) { wunsch = sm; self.letzte_quelle = "KLEINHIRN-SCHWUNG"; }
        let delta_e = laufen_sprinten::berechne_energie_und_fluss(
            snap, wunsch, self.energie, &mut self.vorwaerts_fluss, &mut self.lauf_schritt_zaehler,
            &mut self.wut, self.energie_sprung_kosten, self.energie_erholung_takt, self.energie_lauf_schub,
        );
        self.energie = (self.energie + delta_e).clamp(0, 100);
        if (snap.x_pos - self.letzter_frei_x).abs() >= 6 {
            self.arbeits_sattigung = [0; 32]; self.refraktaer_verbot = [0; 32]; self.refraktaer_kanal = [0; 5];
            self.ort_feststeck_takte = 0; self.rueckzug_genutzt = false;
        } else {
            self.ort_feststeck_takte = self.ort_feststeck_takte.saturating_add(1);
            if wunsch != 0 {
                let s_idx = (wunsch & 0x1F) as usize;
                self.arbeits_sattigung[s_idx] = (self.arbeits_sattigung[s_idx] + 1).min(8);
                for k in 0..5 { if (wunsch & (1 << k)) != 0 { self.refraktaer_kanal[k] = self.refraktaer_kanal[k].saturating_add(1); } }
                if self.ort_feststeck_takte <= 144 { self.refraktaer_verbot[s_idx] = self.refraktaer_verbot[s_idx].saturating_add(1); }
            }
        }
        laufen_sprinten::wende_halte_impuls_an(
            snap, &mut wunsch, &mut self.letzte_quelle, &mut self.halte_maske,
            &mut self.halte_rest_takte, self.energie, self.wut, verbrannte_aktionen,
        );
        if self.ort_feststeck_takte >= 89 && !self.rueckzug_genutzt && (wunsch & KANAL_ZURUECK) != 0 && (wunsch & KANAL_VORN) == 0 && self.rueckzug_rest_takte == 0 {
            self.rueckzug_genutzt = true; self.rueckzug_rest_takte = 34;
        }
        self.letzte_maske = wunsch;
        wunsch
    }
}
