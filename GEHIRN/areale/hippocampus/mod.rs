//! Areal 3: Hippocampus (Schlanker Koordinator fuer 1.024-Bit-Gedaechtnis, Landkarte & Vorwaerts-Verkettung).

pub mod delta_store;
pub mod gemeinsam;
pub mod orts_karte;
pub mod zukunfts_kette;

use std::path::Path;
use delta_store::{DeltaStore, EchoTreffer};
use nca_core::{NcaRaum, ZELLEN};
pub use gemeinsam::typen::{HippoBankKlon, OrtsZelle};
use gemeinsam::typen::entpacke_256_bit_zu_reiz;

pub struct Hippocampus {
    pub halle: [[NcaRaum; 4]; 4],
    pub bank_klone: Vec<HippoBankKlon>,
    pub aktive_bank_klon_idx: usize,
    pub delta_store: DeltaStore,
    pub max_dist: u32,
    pub max_dist_verbrannt: u32,
    pub max_dist_verankert: u32,
    pub fovea_transfer_dist: u32,
    pub zukunft_horizont_takte: u8,
    pub max_bank_klone: usize,
    pub klon_distanz: u32,
    pub klon_kopplung: bool,
    pub klon_echo_bonus: u32,
    pub aktive_botenstoffe: [i32; 5],
    pub orts_karte: Vec<OrtsZelle>,
    pub orts_karten_level: Vec<Vec<OrtsZelle>>,
    pub aktiver_level_slot: usize,
    pub zeitskalen_klone: [NcaRaum; 3],
    pub manoever_spur: std::collections::VecDeque<[u64; 4]>,
    pub letztes_x_hippo: i32,
    erwartete_zukunft: Option<([u64; 16], [u64; 16], u8, usize)>,
    pub vorhersage_ok: u64,
    pub vorhersage_ueberraschung: u64,
    pub letzte_zukunft_abw: u32,
    letzte_zukunft_anchor: Option<([u64; 16], [u64; 16], String, String)>,
}

impl Hippocampus {
    pub fn oeffnen(speicher_dir: impl AsRef<Path>, max_dist: u32) -> std::io::Result<Self> {
        let delta_store = DeltaStore::oeffnen(speicher_dir)?;
        Ok(Self {
            halle: [
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
            ],
            bank_klone: Vec::new(), aktive_bank_klon_idx: 0, delta_store, max_dist,
            max_dist_verankert: 8, max_dist_verbrannt: crate::chemie::FIB_TAKT_HORIZONT as u32,
            fovea_transfer_dist: 16, zukunft_horizont_takte: 25, max_bank_klone: 8,
            klon_distanz: 20, klon_kopplung: true, klon_echo_bonus: 4, aktive_botenstoffe: [100; 5],
            orts_karte: vec![OrtsZelle::default(); 256 * 3],
            orts_karten_level: vec![vec![OrtsZelle::default(); 256 * 3]; 32],
            aktiver_level_slot: 0, zeitskalen_klone: [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
            manoever_spur: std::collections::VecDeque::with_capacity(8), letztes_x_hippo: 0,
            erwartete_zukunft: None, vorhersage_ok: 0, vorhersage_ueberraschung: 0,
            letzte_zukunft_abw: 0, letzte_zukunft_anchor: None,
        })
    }

    pub fn verknuepfe_zukunfts_ketten(&mut self) -> usize {
        zukunfts_kette::verknuepfe_vorwaerts(&mut self.delta_store, self.letzte_zukunft_anchor.take(), self.max_dist, self.fovea_transfer_dist)
    }

    pub fn schaerfe_orts_karte(&mut self) { orts_karte::schaerfe_karte(&mut self.orts_karte); }

    pub fn setze_level_karte(&mut self, slot: usize) {
        let ziel = slot.min(31);
        if self.orts_karten_level.len() < 32 { self.orts_karten_level.resize(32, vec![OrtsZelle::default(); 256 * 3]); }
        if ziel != self.aktiver_level_slot {
            self.orts_karten_level[self.aktiver_level_slot] = self.orts_karte.clone();
            self.aktiver_level_slot = ziel;
            self.orts_karte = self.orts_karten_level[ziel].clone();
        }
    }

    pub fn lade_orts_karte(&mut self, pfad: &std::path::Path) -> usize {
        let (karte, aktive) = crate::speicher_io::lade_orts_karten_dateien(pfad, &mut self.orts_karten_level, self.aktiver_level_slot);
        self.orts_karte = karte;
        aktive
    }

    pub fn speichere_orts_karte(&mut self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_orts_karten_dateien(pfad, &self.orts_karte, &mut self.orts_karten_level, self.aktiver_level_slot)
    }

    pub fn aktualisiere_orts_karte(&mut self, x_pos: i32, auf_boden: bool, impuls: i32, stillstand: bool) {
        orts_karte::aktualisiere_karte(&mut self.orts_karte, x_pos, auf_boden, impuls, stillstand);
    }

    pub fn routen_pfad(&self, x_pos: i32) -> [(i32, i32, i32); 8] { orts_karte::berechne_routen_pfad(&self.orts_karte, x_pos) }
    pub fn orts_vorausschau(&self, x_pos: i32) -> (i32, i32, i32) { orts_karte::berechne_orts_vorausschau(&self.orts_karte, x_pos) }
    pub fn vorhersage_status(&self) -> (u64, u64, u32) { (self.vorhersage_ok, self.vorhersage_ueberraschung, self.letzte_zukunft_abw) }

    pub fn lade_hippo_gedaechtnis(&mut self, pfad: &std::path::Path) -> usize {
        crate::speicher_io::lade_hippo_klone(pfad, &mut self.bank_klone)
    }

    pub fn speichere_hippo_gedaechtnis(&self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_hippo_klone(pfad, &self.bank_klone)
    }

    pub fn erinnere_lage(
        &mut self, gegenwart_key: &[u64; 16], bank_idx: usize,
    ) -> (Vec<EchoTreffer>, Vec<EchoTreffer>, Vec<String>, bool) {
        let mut ueberraschung = false;
        if let Some((ursprung_key, erwartet_key, mut countdown, zeile_nr)) = self.erwartete_zukunft {
            if countdown > 0 {
                countdown -= 1;
                self.erwartete_zukunft = Some((ursprung_key, erwartet_key, countdown, zeile_nr));
            } else {
                let abw = DeltaStore::gewichteter_abstand(gegenwart_key, &erwartet_key);
                let veraenderung = DeltaStore::gewichteter_abstand(gegenwart_key, &ursprung_key);
                self.letzte_zukunft_abw = abw;
                if crate::chemie::gauss_mitte_promille(abw as i32, 0, 140) < 300 {
                    ueberraschung = true;
                    self.vorhersage_ueberraschung = self.vorhersage_ueberraschung.saturating_add(1);
                } else if veraenderung >= 16 {
                    self.vorhersage_ok = self.vorhersage_ok.saturating_add(1);
                }
                self.erwartete_zukunft = None;
            }
        }

        let sig_256 = [gegenwart_key[0], gegenwart_key[1], gegenwart_key[2], gegenwart_key[3]];
        let max_b = self.max_bank_klone.max(1);
        let ziel_slot = if self.klon_kopplung { bank_idx.min(max_b - 1) } else { 0 };
        while self.bank_klone.len() <= ziel_slot {
            self.bank_klone.push(HippoBankKlon {
                kammern: [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                signatur_256: sig_256, nutzungen: 0,
            });
        }
        self.aktive_bank_klon_idx = ziel_slot;
        self.bank_klone[ziel_slot].nutzungen = self.bank_klone[ziel_slot].nutzungen.saturating_add(1);

        let mut echo_key = [0_u64; 16];
        for k in 0..4 {
            let reiz = entpacke_256_bit_zu_reiz(&gegenwart_key[k * 4..(k + 1) * 4], 6);
            let klon_kammern = &mut self.bank_klone[self.aktive_bank_klon_idx].kammern;
            klon_kammern[k].takt(&reiz, 0);
            let teil = klon_kammern[k].als_256_bit();
            self.halle[0][k] = klon_kammern[k].clone();
            echo_key[k * 4..(k + 1) * 4].copy_from_slice(&teil);
        }

        let mut verbrannt = self.delta_store.verbrannte_aktionen_fuer(gegenwart_key, self.max_dist);
        for v in self.delta_store.verbrannte_aktionen_fuer(&echo_key, self.max_dist) {
            if !verbrannt.contains(&v) { verbrannt.push(v); }
        }
        for v in self.delta_store.verbrannte_fovea_aktionen(gegenwart_key, self.fovea_transfer_dist) {
            if !verbrannt.contains(&v) { verbrannt.push(v); }
        }
        verbrannt.retain(|akt| akt != "M00");

        let a_bot = self.aktive_botenstoffe.get(1).copied().unwrap_or(100);
        let n_bot = self.aktive_botenstoffe.get(2).copied().unwrap_or(100);
        let s_bot = self.aktive_botenstoffe.get(3).copied().unwrap_or(100);
        let effektive_dist = (self.max_dist as i32 + ((100 - n_bot) / 8).clamp(-6, 6)).clamp(16, 96) as u32;
        let warn_dist = (effektive_dist as i32 + 8 + ((a_bot - s_bot) / 10).clamp(-4, 6)).clamp(20, 104) as u32;

        let mut alle_warnungen = self.delta_store.abrufen_alle_warnungen(gegenwart_key, warn_dist, self.fovea_transfer_dist);
        alle_warnungen.sort_by_key(|e| (e.gewichteter_abstand, std::cmp::Reverse(e.fails)));

        let im_fokus = gegenwart_key.iter().map(|w| w.count_ones()).sum::<u32>() >= 8;
        let fokus_faktor = if im_fokus { 680 } else { 1000 };
        let erfolgs_dist = (((effektive_dist + 6) * fokus_faktor) / 1000).clamp(14, 104);
        let fovea_dist_eff = ((self.fovea_transfer_dist * fokus_faktor) / 1000).max(8);
        let mut alle_wahrheiten = self.delta_store.abrufen_alle_wahrheiten(gegenwart_key, erfolgs_dist, fovea_dist_eff);

        let mut bloecke = gegenwart_key.chunks_exact(4);
        let ort_slice = bloecke.next().unwrap_or(&[]);
        let _beweg_slice = bloecke.next().unwrap_or(&[]);
        let pace_slice = bloecke.next().unwrap_or(&[]);
        let fovea_slice = bloecke.next().unwrap_or(&[]);

        self.zeitskalen_klone.first_mut().unwrap().takt(&entpacke_256_bit_zu_reiz(fovea_slice, 6), 0);
        let reflex_aktiv = self.zeitskalen_klone.first().unwrap().aktiv.iter().filter(|&&a| a == 1).count();
        let mut pace_aktuell = [0_u64; 4];
        if pace_slice.len() == 4 { pace_aktuell.copy_from_slice(pace_slice); }
        if self.manoever_spur.len() >= 6 { self.manoever_spur.pop_front(); }
        self.manoever_spur.push_back(pace_aktuell);
        let mut manoever_kombi = [0_u64; 4];
        for spur in &self.manoever_spur { for w in 0..4 { manoever_kombi[w] ^= spur[w]; } }
        self.zeitskalen_klone.get_mut(1).unwrap().takt(&entpacke_256_bit_zu_reiz(&manoever_kombi, 5), 0);
        let manoever_schwung = self.zeitskalen_klone.get(1).unwrap().aktiv.iter().filter(|&&a| a == 1).count();
        self.zeitskalen_klone.get_mut(2).unwrap().takt(&entpacke_256_bit_zu_reiz(ort_slice, 4), 0);
        let ort_aktiv = self.zeitskalen_klone.get(2).unwrap().aktiv.iter().filter(|&&a| a == 1).count();
        let hindernis_nah = reflex_aktiv >= 12 || ort_aktiv >= 24;
        alle_wahrheiten.retain(|tr| {
            if verbrannt.iter().any(|v| v == &tr.aktion_wort) { return false; }
            let akt = tr.aktion_wort.trim();
            if hindernis_nah && (akt == "M00" || akt.eq_ignore_ascii_case("STOP") || akt.eq_ignore_ascii_case("stand")) { return false; }
            true
        });

        for tr in &mut alle_wahrheiten {
            let ist_sequenz = tr.ketten_laenge >= 2 || tr.merksatz.starts_with("chain ") || tr.merksatz.starts_with("erleichterung");
            let ist_sprung = tr.aktion_wort.contains("15") || tr.aktion_wort.contains("05") || tr.aktion_wort.contains("04") || tr.aktion_wort.to_lowercase().contains("jump");
            if crate::chemie::gauss_mitte_promille(manoever_schwung.min(36) as i32, 22, 8) >= 600 && ist_sequenz {
                tr.gewichteter_abstand = tr.gewichteter_abstand.saturating_sub(12);
            }
            if hindernis_nah && ist_sprung { tr.gewichteter_abstand = tr.gewichteter_abstand.saturating_sub(8); }
        }
        if self.klon_kopplung && self.klon_echo_bonus > 0 {
            let ziel_k = self.aktive_bank_klon_idx as u8;
            for tr in &mut alle_wahrheiten { if tr.origin == ziel_k { tr.gewichteter_abstand = tr.gewichteter_abstand.saturating_sub(self.klon_echo_bonus); } }
        }
        alle_wahrheiten.sort_by_key(|e| {
            let q = (u32::from(e.hits) * 1000) / (u32::from(e.hits) + u32::from(e.fails) * 2).max(1);
            (e.gewichteter_abstand, std::cmp::Reverse(q), std::cmp::Reverse(e.hits))
        });

        zukunfts_kette::bewerte_und_sortiere_wahrheiten(
            &mut alle_wahrheiten, &self.delta_store, self.max_dist, self.max_dist_verankert,
            self.fovea_transfer_dist, if im_fokus { 9 } else { 4 }, s_bot,
        );

        if let Some(ref tr) = alle_wahrheiten.first().cloned() {
            let mut zukunfts_halle_key = [0_u64; 16];
            for k in 0..4 {
                let mut reiz = entpacke_256_bit_zu_reiz(&tr.zukunft_key[k * 4..(k + 1) * 4], 5);
                let schatten = entpacke_256_bit_zu_reiz(&gegenwart_key[k * 4..(k + 1) * 4], 2);
                for i in 0..ZELLEN { reiz[i] += schatten[i]; }
                self.halle.get_mut(3).unwrap()[k].takt(&reiz, 0);
                zukunfts_halle_key[k * 4..(k + 1) * 4].copy_from_slice(&self.halle.get(3).unwrap()[k].als_256_bit());
            }
            if self.erwartete_zukunft.is_none() {
                self.erwartete_zukunft = Some((*gegenwart_key, zukunfts_halle_key, self.zukunft_horizont_takte.max(4), tr.zeile_nr));
            }
        }
        (alle_wahrheiten, alle_warnungen, verbrannt, ueberraschung)
    }

    pub fn lerne_erfolg(&mut self, ursprungs_key: &[u64; 16], zukunft_key: &[u64; 16], bank_idx: usize, merksatz: &str, aktion_wort: &str) -> std::io::Result<usize> {
        let bank = bank_idx % 3;
        for k in 0..4 { self.halle[bank][k].takt(&entpacke_256_bit_zu_reiz(&ursprungs_key[k * 4..(k + 1) * 4], 6), 24); }
        self.letzte_zukunft_anchor = Some((*ursprungs_key, *zukunft_key, aktion_wort.to_string(), merksatz.to_string()));
        self.delta_store.speichern_teach(ursprungs_key, zukunft_key, merksatz, aktion_wort, 1)
    }

    pub fn lerne_schmerz(&mut self, vorher_key: &[u64; 16], tod_key: &[u64; 16], bank_idx: usize, aktion_wort: &str, letzte_treffer_zeile: Option<usize>) -> std::io::Result<()> {
        let bank = bank_idx % 3;
        for k in 0..4 { self.halle[bank][k].takt(&entpacke_256_bit_zu_reiz(&vorher_key[k * 4..(k + 1) * 4], 4), -24); }
        if let Some(zeile) = letzte_treffer_zeile { self.delta_store.erhoehe_fails(zeile)?; }
        self.delta_store.speichern_schlecht(vorher_key, tod_key, &format!("hurt danger -> {aktion_wort}"), aktion_wort)?;
        Ok(())
    }
}
