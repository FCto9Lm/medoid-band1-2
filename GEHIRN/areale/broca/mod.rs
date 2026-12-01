//! Areal 4: Broca-Areal (Schlanker Koordinator fuer Anker-Auswahl & Hebbian-Lexikon).

pub mod gemeinsam;
pub mod hebbian;
pub mod konzept_anker;

use std::path::Path;
use crate::sinne_thalamus::{FoveaSektoren, KolumnenZustand};
pub use gemeinsam::typen::{KOLUMNEN_NAMEN, SKELETT_32, ZustandsBild};
use hebbian::HebbianLexikon;

pub struct BrocaAreal {
    pub hebbian: HebbianLexikon,
    pub welt_lexika: [HebbianLexikon; 4],
    pub aktive_welt: usize,
    pub aktive_botenstoffe: [i32; 5],
}

impl BrocaAreal {
    pub fn oeffnen(lexikon_pfad: impl AsRef<Path>) -> Result<Self, String> {
        let welten_pfad = lexikon_pfad.as_ref().with_file_name("learned_lexicon_welten.json");
        let hebbian = HebbianLexikon::laden_oder_neu(lexikon_pfad);
        let welt_lexika = crate::speicher_io::lade_welt_lexika(&welten_pfad, &hebbian);
        Ok(Self { hebbian, welt_lexika, aktive_welt: 0, aktive_botenstoffe: [100; 5] })
    }

    pub fn anker_fuer_kolumnen(&self, kolumnen: &[KolumnenZustand; 4]) -> [&'static str; 4] {
        let w_lex = &self.welt_lexika[self.aktive_welt.min(3)];
        konzept_anker::waehle_anker(kolumnen, &self.aktive_botenstoffe, w_lex, &self.hebbian)
    }

    pub fn bewerte_meta_isa(&mut self, isa: crate::chemie::MetaIsa1Bit, anker: &[&str; 4], kolumnen: &[KolumnenZustand; 4]) {
        use crate::chemie::MetaIsa1Bit;
        let impuls = if isa.hat(MetaIsa1Bit::OP_LOB_STARK) { 24 }
            else if isa.hat(MetaIsa1Bit::OP_LOB_SANFT) { 8 }
            else if isa.hat(MetaIsa1Bit::OP_TADEL_STARK) { -24 }
            else if isa.hat(MetaIsa1Bit::OP_TADEL_SANFT) { -6 }
            else { 0 };
        if impuls != 0 {
            self.bewerte_gedanken(anker, impuls);
            if let Some(kette) = self.aktive_kette_fuer_kolumnen(kolumnen) {
                let k_delta = if isa.hat(MetaIsa1Bit::OP_LOB_STARK) { 2 }
                    else if isa.hat(MetaIsa1Bit::OP_LOB_SANFT) { 1 }
                    else if isa.hat(MetaIsa1Bit::OP_TADEL_STARK) { -3 }
                    else { -1 };
                let max_ev = crate::chemie::FIB_TAKT_HORIZONT as i32;
                let w_idx = self.aktive_welt.min(3);
                if let Some(ke) = self.welt_lexika[w_idx].ketten.get_mut(&kette) { ke.evidence = (ke.evidence + k_delta).clamp(-max_ev, max_ev); }
                if let Some(ke) = self.hebbian.ketten.get_mut(&kette) { ke.evidence = (ke.evidence + k_delta).clamp(-max_ev, max_ev); }
            }
        }
    }

    pub fn bewerte_gedanken(&mut self, anker: &[&str; 4], impuls: i32) {
        if impuls == 0 { return; }
        let d_bot = self.aktive_botenstoffe.first().copied().unwrap_or(100);
        let a_bot = self.aktive_botenstoffe.get(1).copied().unwrap_or(100);
        let delta = if impuls > 0 { ((2 * d_bot) / 100).clamp(1, 4) } else { -((2 * a_bot) / 100).clamp(1, 4) };
        let w_idx = self.aktive_welt.min(3);
        let max_ev = crate::chemie::FIB_TAKT_HORIZONT as i32;
        for (i, w) in anker.iter().enumerate() {
            let key = w.to_lowercase();
            let ew = self.welt_lexika[w_idx].woerter.entry(key.clone()).or_insert(hebbian::WortEintrag { kolumne: i, code: 0, evidence: 0 });
            ew.evidence = (ew.evidence + delta).clamp(-max_ev, max_ev);
            let eg = self.hebbian.woerter.entry(key).or_insert(hebbian::WortEintrag { kolumne: i, code: 0, evidence: 0 });
            eg.evidence = (eg.evidence + crate::chemie::daempfe_phi(delta)).clamp(-max_ev, max_ev);
        }
    }

    pub fn lerne_handlungskette(&mut self, kette_name: &str, anker: &[&str; 4], kolumnen: &[KolumnenZustand; 4]) {
        let d_bot = self.aktive_botenstoffe.first().copied().unwrap_or(100);
        let bonus = ((3 * d_bot) / 100).clamp(2, 5);
        let codes = [kolumnen[0].code as u8, kolumnen[1].code as u8, kolumnen[2].code as u8, kolumnen[3].code as u8];
        let tag = anker.join("-");
        let w_idx = self.aktive_welt.min(3);
        self.welt_lexika[w_idx].kette_verankern(kette_name, &tag, codes, bonus);
        self.hebbian.kette_verankern(kette_name, &tag, codes, (bonus / 2).max(1));
        self.bewerte_gedanken(anker, 24);
    }

    pub fn aktive_kette_fuer_kolumnen(&self, kolumnen: &[KolumnenZustand; 4]) -> Option<String> {
        let codes = [kolumnen[0].code as u8, kolumnen[1].code as u8, kolumnen[2].code as u8, kolumnen[3].code as u8];
        let w_idx = self.aktive_welt.min(3);
        self.welt_lexika[w_idx].beste_kette_fuer_codes(codes).or_else(|| self.hebbian.beste_kette_fuer_codes(codes)).map(|(k, _)| k)
    }

    pub fn erkenne_symbol(sektoren: &FoveaSektoren, orts_hinweis: (i32, i32, i32)) -> &'static str {
        konzept_anker::erkenne_symbol(sektoren, orts_hinweis)
    }

    pub fn konsolidiere_ruhezustand(&mut self) -> usize {
        let mut n = self.hebbian.verschmelze_ueberlappende_ketten();
        for lx in &mut self.welt_lexika { n += lx.verschmelze_ueberlappende_ketten(); }
        n
    }

    pub fn setze_welt_klon(&mut self, welt: usize) { self.aktive_welt = welt.min(3); }

    pub fn speichere_alle_lexika(&self, basis_pfad: &Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_alle_lexika(basis_pfad, &self.hebbian, &self.welt_lexika)
    }
}
