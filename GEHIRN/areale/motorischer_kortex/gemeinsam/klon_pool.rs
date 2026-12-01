//! Gemeinsamer Klon-Pool-Mechanismus mit strikter Ebenen-Trennung (Laufen vs. Stoppen/Ducken vs. Springen).

use nca_core::NcaRaum;
use super::kammer_io::MotorEbene;

pub struct MotorRaumKlon {
    pub raum: NcaRaum,
    pub signatur_256: [u64; 4],
    pub kanal_bilanz: [i32; 5],
    pub botenstoffe: [i32; 4],
    pub sicht_affinitaet: [u32; 4],
    pub forth_prog: u64,
    pub erfolge: u32,
    pub gefahr_ueberlebt: u32,
    pub tode_im_klon: u32,
    pub takte_ohne_erfolg: u32,
    pub nutzungen: u32,
    pub ruhe_takte: u32,
}

impl MotorRaumKlon {
    pub fn neu(signatur_256: [u64; 4], basis_bilanz: [i32; 5], botenstoffe: [i32; 4]) -> Self {
        Self {
            raum: NcaRaum::neu(),
            signatur_256,
            kanal_bilanz: basis_bilanz,
            botenstoffe: [
                botenstoffe.first().copied().unwrap_or(100).clamp(25, 185),
                botenstoffe.get(1).copied().unwrap_or(100).clamp(25, 185),
                botenstoffe.get(2).copied().unwrap_or(100).clamp(25, 185),
                botenstoffe.get(3).copied().unwrap_or(100).clamp(25, 185),
            ],
            sicht_affinitaet: [0; 4],
            forth_prog: {
                use super::super::forth_vm::{Op4, packe_programm};
                let horiz = basis_bilanz[0].max(basis_bilanz[1]);
                if basis_bilanz[2] > horiz + 1 && basis_bilanz[2] > basis_bilanz[3] {
                    packe_programm(&[Op4::SenseFront, Op4::GtZero, Op4::Dup, Op4::IfSprung, Op4::IfVorn, Op4::Halt])
                } else if basis_bilanz[3] > horiz + 1 && basis_bilanz[3] >= basis_bilanz[2] {
                    packe_programm(&[Op4::SenseEnemy, Op4::GtZero, Op4::IfDuck, Op4::Halt])
                } else {
                    packe_programm(&[Op4::SenseGround, Op4::IfVorn, Op4::Halt])
                }
            },
            erfolge: 0,
            gefahr_ueberlebt: 0,
            tode_im_klon: 0,
            takte_ohne_erfolg: 0,
            nutzungen: 1,
            ruhe_takte: 0,
        }
    }

    /// Bestimmt anhand der dominanten Muskel-Bilanz, zu welcher Bewegungsebene dieser Klon gehoert.
    pub fn ebene(&self) -> MotorEbene {
        let oben = self.kanal_bilanz.get(2).copied().unwrap_or(0);
        let unten = self.kanal_bilanz.get(3).copied().unwrap_or(0);
        let vorn = self.kanal_bilanz.first().copied().unwrap_or(0);
        let zur = self.kanal_bilanz.get(1).copied().unwrap_or(0);
        let horiz = vorn.max(zur);
        if oben > horiz + 1 && oben > unten {
            MotorEbene::Springen
        } else if unten > horiz + 1 && unten >= oben {
            MotorEbene::StoppenDucken
        } else {
            MotorEbene::LaufenSprinten
        }
    }

    pub fn visueller_abzug(&self, aktive_reize: &[bool; 4]) -> u32 {
        let summe: u32 = self.sicht_affinitaet.iter().sum();
        if summe == 0 {
            return 0;
        }
        let mut treffer = 0_u32;
        for i in 0..4 {
            if aktive_reize[i] {
                treffer = treffer.saturating_add(self.sicht_affinitaet[i]);
            }
        }
        ((treffer * 12) / summe.max(1)).min(12)
    }

    pub fn fokus_kuerzel(&self) -> &'static str {
        let mut max_i = 0;
        let mut max_v = 0;
        for i in 0..4 {
            if self.sicht_affinitaet[i] > max_v {
                max_v = self.sicht_affinitaet[i];
                max_i = i;
            }
        }
        if max_v == 0 {
            return "FREI";
        }
        match max_i {
            0 => "LOCH",
            1 => "ROHR",
            2 => "GEGN",
            _ => "HIMM",
        }
    }

    pub fn erfolgs_quote_1k(&self) -> u64 {
        (u64::from(self.erfolge) * 1000) / u64::from(self.nutzungen).max(250)
    }

    pub fn plastizitaet_prozent(&self) -> i32 {
        let erfahrung = (self.nutzungen / 40).min(45) as i32;
        let meisterschaft = self.erfolgs_quote_1k().min(80) as i32 / 2;
        (100 - erfahrung - meisterschaft).clamp(15, 100)
    }

    pub fn staerkste_muskel_zone(&self) -> Option<usize> {
        self.kanal_bilanz
            .iter()
            .enumerate()
            .filter(|&(_, &b)| b > 0)
            .max_by_key(|&(_, &b)| b)
            .map(|(k, _)| k)
    }

    pub fn selbst_mutieren(&mut self, vorbild: &[i32; 4], seed: u64, streu_max: i32, b_min: i32, b_max: i32) {
        let plast = self.plastizitaet_prozent();
        let quote_gauss = crate::chemie::gauss_mitte_promille(self.erfolgs_quote_1k() as i32, 0, 45);
        let eff_streu = (((streu_max.max(1) * plast) / 100) * quote_gauss / 1000).max(1);
        let span = (eff_streu * 2 + 1) as u64;
        for i in 0..4 {
            let s = seed.wrapping_add((i as u64).wrapping_mul(37));
            let roh_zug = (vorbild.get(i).copied().unwrap_or(100) - self.botenstoffe[i]) / 4;
            let zug = (roh_zug * plast) / 100;
            let streuung = ((s % span) as i32) - eff_streu;
            self.botenstoffe[i] = (self.botenstoffe[i] + zug + streuung).clamp(b_min, b_max);
        }
        self.takte_ohne_erfolg = 0;
        self.forth_prog = super::super::forth_vm::mutiere_nibble(self.forth_prog, seed);
    }

    pub fn mutiere_botenstoffe(eltern: &[i32; 4], seed: u64) -> [i32; 4] {
        let mut out = *eltern;
        for i in 0..4 {
            let s = seed.wrapping_add((i as u64).wrapping_mul(31));
            let delta = ((s % 25) as i32) - 12;
            out[i] = (out[i] + delta).clamp(25, 185);
        }
        out
    }

    pub fn abstand(&self, sig: &[u64; 4]) -> u32 {
        (0..4).map(|w| (self.signatur_256[w] ^ sig[w]).count_ones()).sum()
    }
}

use nca_core::Zustand2Bit;
use crate::sinne_thalamus::LatestSnapshot;
use super::kammer_io::MAX_MOTOR_KLONE;

pub struct KlonSyncParams {
    pub konflikt: bool,
    pub ziel_ebene: MotorEbene,
    pub sig: [u64; 4],
    pub reize: [bool; 4],
    pub kanal_bilanz: [i32; 5],
    pub neugier: i32,
    pub klon_neugier_min: i32,
    pub klon_distanz: u32,
    pub max_klone: usize,
    pub klon_mutation_takte: u32,
    pub klon_mutation_streuung: i32,
    pub botenstoff_min: i32,
    pub botenstoff_max: i32,
}

pub fn synchronisiere_ebenen_klon(
    klone: &mut Vec<MotorRaumKlon>,
    aktiver_klon: &mut usize,
    ko_klon: &mut Option<usize>,
    kammer: &mut NcaRaum,
    kanal_bilanz: &mut [i32; 5],
    war_in_gefahr: &mut bool,
    snap: &LatestSnapshot,
    p: &KlonSyncParams,
) -> bool {
    let mut ebenen_bilanz = p.kanal_bilanz;
    match p.ziel_ebene {
        MotorEbene::LaufenSprinten => { ebenen_bilanz[0] = ebenen_bilanz[0].max(3); }
        MotorEbene::StoppenDucken  => { ebenen_bilanz[3] = ebenen_bilanz[3].max(3); }
        MotorEbene::Springen       => { ebenen_bilanz[2] = ebenen_bilanz[2].max(3); }
    }

    if klone.is_empty() {
        let mut erster = MotorRaumKlon::neu(p.sig, ebenen_bilanz, [105, 105, 100, 95]);
        for i in 0..4 {
            if p.reize[i] {
                erster.sicht_affinitaet[i] = 4;
            }
        }
        klone.push(erster);
        *aktiver_klon = 0;
        return false;
    }

    if let Some(alt) = klone.get_mut(*aktiver_klon) {
        alt.raum.zellen = kammer.zellen;
        alt.raum.aktiv = kammer.aktiv;
        alt.kanal_bilanz = *kanal_bilanz;
    }

    let phi_nutz = |n: u32| -> u64 { ((f64::from(n.max(1))).powf(0.618) * 10.0) as u64 };
    let ebene_hat_klone = klone.iter().any(|k| k.ebene() == p.ziel_ebene);
    let gesamt_nutz: u64 = klone.iter()
        .filter(|k| !ebene_hat_klone || k.ebene() == p.ziel_ebene)
        .map(|k| phi_nutz(k.nutzungen))
        .sum::<u64>()
        .max(1);
    let anzahl_ebene = klone.iter()
        .filter(|k| !ebene_hat_klone || k.ebene() == p.ziel_ebene)
        .count()
        .max(1) as u64;
    let ziel_anteil = (gesamt_nutz / anzahl_ebene).max(1);

    let mut bester_idx = 0_usize;
    let mut beste_dist = u32::MAX;
    let mut bester_score = u32::MAX;
    for (i, k) in klone.iter_mut().enumerate() {
        k.ruhe_takte = k.ruhe_takte.saturating_add(1);
        if ebene_hat_klone && k.ebene() != p.ziel_ebene {
            continue;
        }
        let d = k.abstand(&p.sig);
        let ueberlast = ((phi_nutz(k.nutzungen) / ziel_anteil).saturating_sub(1) * 4).min(16) as u32;
        let vis_bonus = k.visueller_abzug(&p.reize);
        let verhaeltnis_bonus = ((k.erfolgs_quote_1k() / 12).min(10)) as u32;
        let todes_malus = (((u64::from(k.tode_im_klon) * 1000) / u64::from(k.nutzungen).max(60)) / 10).min(10) as u32;
        let neugier_bonus = if k.nutzungen < 40 { 4 } else { 0 };
        let score = d
            .saturating_add(ueberlast)
            .saturating_add(todes_malus)
            .saturating_sub(vis_bonus.saturating_add(verhaeltnis_bonus).saturating_add(neugier_bonus));
        if score < bester_score {
            bester_score = score;
            beste_dist = d;
            bester_idx = i;
        }
    }

    let mut gefahr_ueberlebt_jetzt = false;
    let in_gefahr = snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig || snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig;
    if in_gefahr {
        *war_in_gefahr = true;
    } else if *war_in_gefahr && snap.auf_boden {
        *war_in_gefahr = false;
        if let Some(akt) = klone.get_mut(*aktiver_klon) {
            akt.gefahr_ueberlebt = akt.gefahr_ueberlebt.saturating_add(1);
        }
        gefahr_ueberlebt_jetzt = true;
    }

    let max_k = p.max_klone.max(1);
    let anzahl_in_ziel_ebene = klone.iter().filter(|k| k.ebene() == p.ziel_ebene).count();
    let mindest_plaetze = (max_k / 4).max(2);
    let neue_sicht_nische = p.reize.iter().enumerate().any(|(i, &aktiv)| {
        aktiv && !klone.iter().any(|k| k.ebene() == p.ziel_ebene && k.sicht_affinitaet[i] > 0)
    });

    if anzahl_in_ziel_ebene < mindest_plaetze
        || (p.neugier >= p.klon_neugier_min
            && ((p.konflikt && beste_dist > p.klon_distanz)
                || (neue_sicht_nische && beste_dist > 8)
                || beste_dist > p.klon_distanz + 10))
    {
        let basis_boten = klone.iter()
            .filter(|k| k.ebene() == p.ziel_ebene && k.erfolge >= 1)
            .max_by_key(|k| k.erfolgs_quote_1k())
            .map(|k| k.botenstoffe)
            .unwrap_or([108, 112, 105, 88]);
        let seed = snap.takt_nr.wrapping_add(p.sig[0]).wrapping_add((klone.len() as u64) * 977);
        let mut neuer_klon = MotorRaumKlon::neu(p.sig, ebenen_bilanz, MotorRaumKlon::mutiere_botenstoffe(&basis_boten, seed));
        for i in 0..4 {
            if p.reize[i] {
                neuer_klon.sicht_affinitaet[i] = 4;
            }
        }
        if klone.len() < max_k {
            klone.push(neuer_klon);
            bester_idx = klone.len() - 1;
        } else if let Some(schwach_idx) = klone.iter().enumerate().skip(1)
            .filter(|&(idx, k)| {
                let eigene_ebene = k.ebene();
                let ebene_count = klone.iter().filter(|x| x.ebene() == eigene_ebene).count();
                idx != *aktiver_klon && idx < MAX_MOTOR_KLONE && ebene_count > mindest_plaetze && k.ruhe_takte > 400
            })
            .min_by_key(|&(_, k)| (k.erfolgs_quote_1k(), k.erfolge))
            .map(|(idx, _)| idx)
        {
            klone[schwach_idx] = neuer_klon;
            bester_idx = schwach_idx;
        }
    }

    if bester_idx != *aktiver_klon {
        *aktiver_klon = bester_idx;
        if let Some(neu) = klone.get_mut(*aktiver_klon) {
            kammer.zellen = neu.raum.zellen;
            kammer.aktiv = neu.raum.aktiv;
            *kanal_bilanz = neu.kanal_bilanz;
        }
    }

    let vorbild_boten = klone.iter()
        .filter(|k| k.ebene() == p.ziel_ebene && k.erfolge > 0)
        .max_by_key(|k| k.erfolgs_quote_1k())
        .map(|k| k.botenstoffe)
        .unwrap_or([100, 100, 100, 100]);
    if let Some(akt) = klone.get_mut(*aktiver_klon) {
        akt.nutzungen = akt.nutzungen.saturating_add(1);
        akt.ruhe_takte = 0;
        akt.takte_ohne_erfolg = akt.takte_ohne_erfolg.saturating_add(1);
        let reife_faktor = (100_u32 * 100) / (akt.plastizitaet_prozent().max(15) as u32);
        let schwelle = (p.klon_mutation_takte.max(30) * reife_faktor) / 100;
        if akt.takte_ohne_erfolg >= schwelle {
            let seed = snap.takt_nr.wrapping_add(u64::from(akt.nutzungen));
            akt.selbst_mutieren(&vorbild_boten, seed, p.klon_mutation_streuung, p.botenstoff_min, p.botenstoff_max);
        }
    }

    *ko_klon = klone.iter().enumerate()
        .filter(|&(idx, k)| {
            idx != *aktiver_klon && k.ebene() != p.ziel_ebene && k.nutzungen >= 40
                && k.visueller_abzug(&p.reize) >= 4 && k.staerkste_muskel_zone().is_some()
        })
        .max_by_key(|&(_, k)| u64::from(k.visueller_abzug(&p.reize)) * 100 + k.erfolgs_quote_1k())
        .map(|(idx, _)| idx);

    gefahr_ueberlebt_jetzt
}
