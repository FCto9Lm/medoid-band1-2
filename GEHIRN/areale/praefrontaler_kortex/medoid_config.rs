//! Konfigurationsloader fuer GEHIRN/config.toml.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct MedoidConfig {
    pub max_dist_kammer: u32,
    pub max_dist_global: u32,
    pub max_dist_verbrannt: u32,
    pub max_dist_verankert: u32,
    pub move_schutz_hits: u8,
    pub duplikat_radius: u32,
    pub rueckblick_takte: usize,
    pub stillstand_limit_takte: u32,
    pub erfolg_dx_min: i32,
    pub lob_impuls: i32,
    pub tadel_impuls: i32,
    pub lauf_impuls: i32,
    pub sprung_halte_normal: u8,
    pub sprung_halte_weit: u8,
    pub schau_pause_takte: u8,
    pub respawn_pause_takte: u8,
    pub gedanken_max_alter: u8,
    pub unheil_schwelle: i32,
    pub segen_schwelle: i32,
    pub kontakt_radius: usize,
    pub nur_bewegte_unheil: bool,
    pub fovea_transfer_dist: u32,
    pub fovea_sperr_fails: u8,
    pub zukunft_horizont_takte: u8,
    pub max_muster: usize,
    pub lob_landung: bool,
    pub lob_punkte: bool,
    pub lob_muenzen: bool,
    pub lob_powerup: bool,
    pub lob_ziel: bool,
    pub lob_kausal_ausloeser: bool,
    pub energie_pause_start: i32,
    pub energie_pause_ende: i32,
    pub energie_erholung_takt: i32,
    pub energie_lauf_schub: i32,
    pub energie_sprung_kosten: i32,
    pub energie_lob_schub: i32,
    pub energie_tadel_abzug: i32,
    pub neugier_teiler: i32,
    pub max_klone: usize,
    pub klon_distanz: u32,
    pub klon_neugier_min: i32,
    pub klon_kopplung: bool,
    pub klon_echo_bonus: u32,
    pub aktive_klone_max: usize,
    pub klon_saettigung_teiler: u32,
    pub klon_mutation_takte: u32,
    pub klon_mutation_streuung: i32,
    pub botenstoff_min: i32,
    pub botenstoff_max: i32,
    pub wut_verstaerkung: i32,
    pub wut_abbau_schritt: i32,
    pub gaba_daempfung: i32,
    pub entwarnung_takte: u32,
    pub erleichterung_faktor: i32,
}

impl Default for MedoidConfig {
    fn default() -> Self {
        Self {
            max_dist_kammer: 36,
            max_dist_global: 15,
            max_dist_verbrannt: 24,
            max_dist_verankert: 8,
            move_schutz_hits: 3,
            duplikat_radius: 36,
            rueckblick_takte: 24,
            stillstand_limit_takte: 14,
            erfolg_dx_min: 24,
            lob_impuls: 24,
            tadel_impuls: -24,
            lauf_impuls: 0,
            sprung_halte_normal: 12,
            sprung_halte_weit: 14,
            schau_pause_takte: 4,
            respawn_pause_takte: 12,
            gedanken_max_alter: 8,
            unheil_schwelle: 5,
            segen_schwelle: 5,
            kontakt_radius: 1,
            nur_bewegte_unheil: true,
            fovea_transfer_dist: 16,
            fovea_sperr_fails: 2,
            zukunft_horizont_takte: 25,
            max_muster: 512,
            lob_landung: false,
            lob_punkte: true,
            lob_muenzen: true,
            lob_powerup: true,
            lob_ziel: true,
            lob_kausal_ausloeser: true,
            energie_pause_start: 15,
            energie_pause_ende: 60,
            energie_erholung_takt: 5,
            energie_lauf_schub: 6,
            energie_sprung_kosten: 3,
            energie_lob_schub: 15,
            energie_tadel_abzug: 6,
            neugier_teiler: 14,
            max_klone: 8,
            klon_distanz: 20,
            klon_neugier_min: 5,
            gaba_daempfung: 2,
            klon_kopplung: true,
            klon_echo_bonus: 4,
            aktive_klone_max: 3,
            klon_saettigung_teiler: 60,
            klon_mutation_takte: 450,
            klon_mutation_streuung: 14,
            botenstoff_min: 50,
            botenstoff_max: 150,
            wut_verstaerkung: 2,
            wut_abbau_schritt: 2,
            entwarnung_takte: 60,
            erleichterung_faktor: 2,
        }
    }
}

impl MedoidConfig {
    pub fn laden(pfad: impl AsRef<Path>) -> Self {
        let mut cfg = Self::default();
        let Ok(inhalt) = fs::read_to_string(pfad) else {
            return cfg;
        };
        let mut map = HashMap::new();
        for rohe_zeile in inhalt.lines() {
            let ohne_kommentar = rohe_zeile.split('#').next().unwrap_or("").trim();
            if ohne_kommentar.is_empty() || ohne_kommentar.starts_with('[') {
                continue;
            }
            if let Some((k, v)) = ohne_kommentar.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
            }
        }

        if let Some(v) = map.get("max_dist_kammer").and_then(|s| s.parse().ok()) { cfg.max_dist_kammer = v; }
        if let Some(v) = map.get("max_dist_global").and_then(|s| s.parse().ok()) { cfg.max_dist_global = v; }
        if let Some(v) = map.get("max_dist_verbrannt").and_then(|s| s.parse().ok()) { cfg.max_dist_verbrannt = v; }
        if let Some(v) = map.get("max_dist_verankert").and_then(|s| s.parse().ok()) { cfg.max_dist_verankert = v; }
        if let Some(v) = map.get("move_schutz_hits").and_then(|s| s.parse().ok()) { cfg.move_schutz_hits = v; }
        if let Some(v) = map.get("duplikat_radius").and_then(|s| s.parse().ok()) { cfg.duplikat_radius = v; }
        if let Some(v) = map.get("rueckblick_takte").and_then(|s| s.parse().ok()) { cfg.rueckblick_takte = v; }
        if let Some(v) = map.get("stillstand_limit_takte").and_then(|s| s.parse().ok()) { cfg.stillstand_limit_takte = v; }
        if let Some(v) = map.get("erfolg_dx_min").and_then(|s| s.parse().ok()) { cfg.erfolg_dx_min = v; }
        if let Some(v) = map.get("lob_impuls").and_then(|s| s.parse().ok()) { cfg.lob_impuls = v; }
        if let Some(v) = map.get("tadel_impuls").and_then(|s| s.parse().ok()) { cfg.tadel_impuls = v; }
        if let Some(v) = map.get("lauf_impuls").and_then(|s| s.parse().ok()) { cfg.lauf_impuls = v; }
        if let Some(v) = map.get("sprung_halte_normal").and_then(|s| s.parse().ok()) { cfg.sprung_halte_normal = v; }
        if let Some(v) = map.get("sprung_halte_weit").and_then(|s| s.parse().ok()) { cfg.sprung_halte_weit = v; }
        if let Some(v) = map.get("schau_pause_takte").and_then(|s| s.parse().ok()) { cfg.schau_pause_takte = v; }
        if let Some(v) = map.get("respawn_pause_takte").and_then(|s| s.parse().ok()) { cfg.respawn_pause_takte = v; }
        if let Some(v) = map.get("gedanken_max_alter").and_then(|s| s.parse().ok()) { cfg.gedanken_max_alter = v; }
        if let Some(v) = map.get("unheil_schwelle").and_then(|s| s.parse().ok()) { cfg.unheil_schwelle = v; }
        if let Some(v) = map.get("segen_schwelle").and_then(|s| s.parse().ok()) { cfg.segen_schwelle = v; }
        if let Some(v) = map.get("kontakt_radius").and_then(|s| s.parse().ok()) { cfg.kontakt_radius = v; }
        if let Some(v) = map.get("nur_bewegte_unheil").and_then(|s| s.parse().ok()) { cfg.nur_bewegte_unheil = v; }
        if let Some(v) = map.get("fovea_transfer_dist").and_then(|s| s.parse().ok()) { cfg.fovea_transfer_dist = v; }
        if let Some(v) = map.get("fovea_sperr_fails").and_then(|s| s.parse().ok()) { cfg.fovea_sperr_fails = v; }
        if let Some(v) = map.get("zukunft_horizont_takte").and_then(|s| s.parse().ok()) { cfg.zukunft_horizont_takte = v; }
        if let Some(v) = map.get("max_muster").and_then(|s| s.parse::<usize>().ok()) { cfg.max_muster = v.max(64); }
        if let Some(v) = map.get("lob_landung").and_then(|s| s.parse().ok()) { cfg.lob_landung = v; }
        if let Some(v) = map.get("lob_punkte").and_then(|s| s.parse().ok()) { cfg.lob_punkte = v; }
        if let Some(v) = map.get("lob_muenzen").and_then(|s| s.parse().ok()) { cfg.lob_muenzen = v; }
        if let Some(v) = map.get("lob_powerup").and_then(|s| s.parse().ok()) { cfg.lob_powerup = v; }
        if let Some(v) = map.get("lob_ziel").and_then(|s| s.parse().ok()) { cfg.lob_ziel = v; }
        if let Some(v) = map.get("lob_kausal_ausloeser").and_then(|s| s.parse().ok()) { cfg.lob_kausal_ausloeser = v; }
        if let Some(v) = map.get("energie_pause_start").and_then(|s| s.parse().ok()) { cfg.energie_pause_start = v; }
        if let Some(v) = map.get("energie_pause_ende").and_then(|s| s.parse().ok()) { cfg.energie_pause_ende = v; }
        if let Some(v) = map.get("energie_erholung_takt").and_then(|s| s.parse().ok()) { cfg.energie_erholung_takt = v; }
        if let Some(v) = map.get("energie_lauf_schub").and_then(|s| s.parse().ok()) { cfg.energie_lauf_schub = v; }
        if let Some(v) = map.get("energie_sprung_kosten").and_then(|s| s.parse().ok()) { cfg.energie_sprung_kosten = v; }
        if let Some(v) = map.get("energie_lob_schub").and_then(|s| s.parse().ok()) { cfg.energie_lob_schub = v; }
        if let Some(v) = map.get("energie_tadel_abzug").and_then(|s| s.parse().ok()) { cfg.energie_tadel_abzug = v; }
        if let Some(v) = map.get("neugier_teiler").and_then(|s| s.parse().ok()) { cfg.neugier_teiler = v; }
        if let Some(v) = map.get("max_klone").and_then(|s| s.parse::<usize>().ok()) { cfg.max_klone = v.clamp(1, 32); }
        if let Some(v) = map.get("klon_distanz").and_then(|s| s.parse().ok()) { cfg.klon_distanz = v; }
        if let Some(v) = map.get("klon_neugier_min").and_then(|s| s.parse().ok()) { cfg.klon_neugier_min = v; }
        if let Some(v) = map.get("klon_kopplung").and_then(|s| s.parse().ok()) { cfg.klon_kopplung = v; }
        if let Some(v) = map.get("klon_echo_bonus").and_then(|s| s.parse().ok()) { cfg.klon_echo_bonus = v; }
        if let Some(v) = map.get("aktive_klone_max").and_then(|s| s.parse::<usize>().ok()) { cfg.aktive_klone_max = v.clamp(1, 8); }
        if let Some(v) = map.get("klon_saettigung_teiler").and_then(|s| s.parse::<u32>().ok()) { cfg.klon_saettigung_teiler = v.max(15); }
        if let Some(v) = map.get("klon_mutation_takte").and_then(|s| s.parse::<u32>().ok()) { cfg.klon_mutation_takte = v.max(30); }
        if let Some(v) = map.get("klon_mutation_streuung").and_then(|s| s.parse::<i32>().ok()) { cfg.klon_mutation_streuung = v.clamp(1, 50); }
        if let Some(v) = map.get("botenstoff_min").and_then(|s| s.parse::<i32>().ok()) { cfg.botenstoff_min = v.clamp(10, 100); }
        if let Some(v) = map.get("botenstoff_max").and_then(|s| s.parse::<i32>().ok()) { cfg.botenstoff_max = v.clamp(100, 300); }
        if let Some(v) = map.get("wut_verstaerkung").and_then(|s| s.parse().ok()) { cfg.wut_verstaerkung = v; }
        if let Some(v) = map.get("wut_abbau_schritt").and_then(|s| s.parse().ok()) { cfg.wut_abbau_schritt = v; }
        if let Some(v) = map.get("gaba_daempfung").and_then(|s| s.parse::<i32>().ok()) { cfg.gaba_daempfung = v.clamp(0, 6); }
        if let Some(v) = map.get("entwarnung_takte").and_then(|s| s.parse().ok()) { cfg.entwarnung_takte = v; }
        if let Some(v) = map.get("erleichterung_faktor").and_then(|s| s.parse().ok()) { cfg.erleichterung_faktor = v; }
        cfg
    }
}
