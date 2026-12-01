//! Hebbian-Lexikon in Broca: Verknuepft Zustandsbilder & Handlungsketten.

pub use super::gemeinsam::typen::ZustandsBild;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};

const STOPWOERTER: &[&str] = &["the", "and", "is", "to", "of", "in", "a", "for", "on", "with"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WortEintrag {
    pub kolumne: usize,   // 0=vision, 1=sound, 2=pace, 3=posture
    pub code: u8,         // 0..3 (00, 01, 10, 11)
    pub evidence: i32,    // Konto: -32 .. +32 (ab >= 6 AKTIV)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KettenEintrag {
    pub anker_tag: String,
    pub kolumnen_codes: [u8; 4],
    pub evidence: i32,
    pub erfolge: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct HebbianLexikon {
    pub woerter: HashMap<String, WortEintrag>,
    #[serde(default)]
    pub ketten: HashMap<String, KettenEintrag>,
}

impl HebbianLexikon {
    /// Verschmilzt im Innen-Fokus zwei bewaehrte Ketten (A -> X und X -> B) zu einer Mehrfachkette (A -> X -> B),
    /// wenn ihre Gauss-Evidenz und Zustands-Codes zusammenpassen.
    pub fn verschmelze_ueberlappende_ketten(&mut self) -> usize {
        let mut kandidaten: Vec<(String, String, i32, [u8; 4], u32)> = self
            .ketten
            .iter()
            .filter(|(k, e)| {
                let teile = k.split(" -> ").count();
                teile >= 2 && teile <= 4 && e.evidence >= 10 && crate::chemie::gauss_mitte_promille(e.evidence, 24, 16) >= 400
            })
            .map(|(k, e)| (k.clone(), e.anker_tag.clone(), e.evidence, e.kolumnen_codes, e.erfolge))
            .collect();
        kandidaten.sort_by_key(|(_, _, ev, _, _)| std::cmp::Reverse(*ev));
        kandidaten.truncate(24);
        let mut neu_anzahl = 0_usize;
        for (ka, anker_a, eva, codes_a, erfa) in &kandidaten {
            let teile_a: Vec<&str> = ka.split(" -> ").collect();
            let Some(&ende_a) = teile_a.last() else { continue; };
            for (kb, anker_b, evb, codes_b, erfb) in &kandidaten {
                if ka == kb { continue; }
                let teile_b: Vec<&str> = kb.split(" -> ").collect();
                if teile_b.first().copied() != Some(ende_a) { continue; }
                let gesamt_len = teile_a.len() + teile_b.len() - 1;
                if gesamt_len > 6 { continue; }
                let codes_match = (0..4).filter(|&i| codes_a[i] == codes_b[i]).count() as i32;
                let g_kontext = crate::chemie::gauss_mitte_promille(4 - codes_match, 0, 2);
                if g_kontext < 500 { continue; }
                let mut verschmolzen = teile_a.clone();
                verschmolzen.extend_from_slice(&teile_b[1..]);
                let makro_name = verschmolzen.join(" -> ");
                if !self.ketten.contains_key(&makro_name) && self.ketten.len() < 160 {
                    let start_ev = ((*eva).min(*evb) * g_kontext) / 1000;
                    let kombi_anker = if anker_a == anker_b { anker_a.clone() } else { format!("{}+{}", anker_a, anker_b) };
                    self.ketten.insert(
                        makro_name,
                        KettenEintrag {
                            anker_tag: kombi_anker,
                            kolumnen_codes: *codes_a,
                            evidence: start_ev.max(8),
                            erfolge: (*erfa).min(*erfb).max(1),
                        },
                    );
                    neu_anzahl += 1;
                }
            }
        }
        neu_anzahl
    }

    pub fn laden_oder_neu(pfad: impl AsRef<Path>) -> Self {
        if let Ok(inhalt) = fs::read_to_string(pfad) {
            if let Ok(lex) = serde_json::from_str::<Self>(&inhalt) {
                return lex;
            }
        }
        Self::default()
    }

    pub fn speichern(&self, pfad: impl AsRef<Path>) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(pfad, json)
    }

    /// Prueft Zulassungs-Filter (Kleinschrift >= 3 Zeichen, kein Stoppwort, Cosinus >= 0.35).
    pub fn beobachtung_eintragen(
        &mut self,
        wort: &str,
        kolumne: usize,
        code: u8,
        cosinus_zum_anker: f32,
        erlaubte_woerter: &HashSet<String>,
    ) {
        let sauber = wort.trim().to_lowercase();
        if sauber.len() < 3 || STOPWOERTER.contains(&sauber.as_str()) {
            return;
        }
        if !erlaubte_woerter.contains(&sauber) || cosinus_zum_anker < 0.35 {
            return;
        }

        let eintrag = self.woerter.entry(sauber).or_insert(WortEintrag {
            kolumne,
            code,
            evidence: 0,
        });

        let max_ev = crate::chemie::FIB_TAKT_HORIZONT as i32;
        let plast_gauss = crate::chemie::gauss_mitte_promille(eintrag.evidence, 0, 21).max(300);
        let schritt = ((1 * plast_gauss) / 600).max(1);
        if eintrag.kolumne == kolumne && eintrag.code == code {
            eintrag.evidence = (eintrag.evidence + schritt).clamp(-max_ev, max_ev);
        } else {
            eintrag.evidence = (eintrag.evidence - schritt).clamp(-max_ev, max_ev);
        }
    }

    /// F2-Lob (+3) oder F1-Tadel (-3) auf zuletzt aktive Woerter anwenden.
    pub fn bewerte_woerter(&mut self, woerter: &[String], delta: i32) {
        for w in woerter {
            if let Some(e) = self.woerter.get_mut(w) {
                e.evidence = (e.evidence + delta).clamp(-(crate::chemie::FIB_TAKT_HORIZONT as i32), crate::chemie::FIB_TAKT_HORIZONT as i32);
            }
        }
    }

    /// Gibt alle aktiven Zusatzwoerter (evidence >= 6) fuer diese Kolumne & Code zurueck.
    pub fn aktive_woerter_fuer(&self, kolumne: usize, code: u8) -> Vec<String> {
        let mut treffer: Vec<(&String, i32)> = self
            .woerter
            .iter()
            .filter(|(_, e)| e.kolumne == kolumne && e.code == code && e.evidence >= 6)
            .map(|(w, e)| (w, e.evidence))
            .collect();
        treffer.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        treffer.into_iter().take(2).map(|(w, _)| w.clone()).collect()
    }

    /// Verankert eine bewaehrte Handlungskette aus Motorik/PFC im Broca-Lexikon.
    pub fn kette_verankern(&mut self, kette: &str, anker_tag: &str, codes: [u8; 4], bonus: i32) {
        let sauber = kette.trim().to_string();
        if sauber.is_empty() {
            return;
        }
        let eintrag = self.ketten.entry(sauber).or_insert(KettenEintrag {
            anker_tag: anker_tag.to_string(),
            kolumnen_codes: codes,
            evidence: 0,
            erfolge: 0,
        });
        eintrag.anker_tag = anker_tag.to_string();
        eintrag.kolumnen_codes = codes;
        eintrag.erfolge = eintrag.erfolge.saturating_add(1);
        eintrag.evidence = (eintrag.evidence + bonus.max(2)).clamp(-(crate::chemie::FIB_TAKT_HORIZONT as i32), crate::chemie::FIB_TAKT_HORIZONT as i32);
    }

    /// Liefert die staerkste gelernte Handlungskette fuer den aktuellen Kolumnen-Zustand.
    pub fn beste_kette_fuer_codes(&self, codes: [u8; 4]) -> Option<(String, i32)> {
        self.ketten
            .iter()
            .filter(|(_, e)| e.evidence > 0 && e.kolumnen_codes == codes && crate::chemie::gauss_mitte_promille(e.evidence, 21, 14) >= 350)
            .max_by_key(|(_, e)| {
                let effizienz = (i64::from(e.evidence) * 100) / i64::from(e.erfolge.max(1));
                (crate::chemie::gauss_mitte_promille(e.evidence, 21, 14), effizienz)
            })
            .map(|(k, e)| (k.clone(), e.evidence))
    }
}
