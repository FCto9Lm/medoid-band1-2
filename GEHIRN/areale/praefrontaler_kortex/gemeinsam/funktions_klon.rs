use super::super::lisp_plan::SExpr;
/// Gemeinsamer Funktions-Klon (1..=3 Schritte), Bewegungs-Grammatik & Mutation.

pub const GRUNDFUNKTIONEN: [u8; 11] = [
    0x00, // STOP
    0x01, // LAUF
    0x02, // ZURUECK
    0x04, // SPRUNG
    0x05, // LAUF+SPRUNG
    0x06, // ZURUECK+SPRUNG
    0x08, // DUCKEN
    0x10, // SPANNUNG
    0x11, // SPRINT
    0x12, // SPRINT+ZURUECK
    0x15, // SPRINT+SPRUNG
];

pub fn funktion_name(maske: u8) -> &'static str {
    match maske & 0x3F {
        0x00 => "STOP",
        0x01 => "LAUF",
        0x02 => "ZURUECK",
        0x04 => "SPRUNG",
        0x05 => "LAUF+SPRUNG",
        0x06 => "ZURUECK+SPRUNG",
        0x08 => "DUCKEN",
        0x10 => "SPANNUNG",
        0x11 => "SPRINT",
        0x12 => "SPRINT+ZURUECK",
        0x15 => "SPRINT+SPRUNG",
        _ => "MIX",
    }
}

pub fn kombiniere_funktionen(a: u8, b: u8) -> u8 {
    let mut out = (a | b) & 0x1F;
    if (out & 0x03) == 0x03 {
        out = (out & !0x03) | (a & 0x03);
    }
    if (out & 0x0C) == 0x0C {
        out = (out & !0x0C) | (a & 0x0C);
    }
    out
}

#[derive(Debug, Clone)]
pub struct PfcFunktionsKlon {
    pub funktionen: [u8; 3],
    pub dauer_takte: [u16; 3],
    pub anzahl_funktionen: usize,
    pub erfolge: u32,
    pub tadel: u32,
    pub nutzungen: u32,
    pub lisp_baum: SExpr,
}

impl PfcFunktionsKlon {
    pub fn neu(f0: u8, _d0: u16) -> Self {
        Self {
            funktionen: [f0, 0x01, 0x05],
            dauer_takte: [5, 5, 5],
            anzahl_funktionen: 1,
            erfolge: 0,
            tadel: 0,
            nutzungen: 0,
            lisp_baum: SExpr::aus_funktions_array(&[f0, 0x01, 0x05], 1),
        }
    }

    pub fn gesamt_takte(&self) -> u16 {
        let n = self.anzahl_funktionen.clamp(1, 3);
        let mut sum = 0_u16;
        for i in 0..n {
            sum = sum.saturating_add(self.dauer_takte[i].max(1));
        }
        sum.max(1)
    }

    pub fn aktive_funktion(&self, schritt_idx: u16) -> Option<u8> {
        let n = self.anzahl_funktionen.clamp(1, 3);
        let idx = schritt_idx as usize;
        if idx < n {
            Some(self.funktionen[idx])
        } else {
            None
        }
    }

    pub fn erfolgs_quote_1k(&self) -> u64 {
        let bilanz_nenner = u64::from(self.erfolge).saturating_add(u64::from(self.tadel) * 2);
        let nenner = u64::from(self.nutzungen).max(bilanz_nenner).max(5);
        (u64::from(self.erfolge) * 1000) / nenner
    }

    pub fn ist_sinnvolle_folge(&self) -> bool {
        let n = self.anzahl_funktionen.clamp(1, 3);
        if (0..n).any(|i| (self.funktionen[i] & 0x20) != 0) {
            return false;
        }
        for i in 0..n.saturating_sub(1) {
            let a = self.funktionen[i];
            let b = self.funktionen[i + 1];
            let ist_sprung = (a & 0x04) != 0;
            if a == b && !ist_sprung {
                return false;
            }
            let a_vorn = (a & 0x01) != 0;
            let a_zurueck = (a & 0x02) != 0;
            let b_vorn = (b & 0x01) != 0;
            let b_zurueck = (b & 0x02) != 0;
            let b_sprung = (b & 0x04) != 0;
            if a_vorn && ist_sprung && b_zurueck {
                return false;
            }
            if !ist_sprung && !b_sprung && ((a_vorn && b_zurueck) || (a_zurueck && b_vorn)) {
                return false;
            }
        }
        true
    }

    pub fn gleiche_funktionsfolge(&self, andere: &PfcFunktionsKlon) -> bool {
        let n = self.anzahl_funktionen.clamp(1, 3);
        if n != andere.anzahl_funktionen.clamp(1, 3) {
            return false;
        }
        (0..n).all(|i| self.funktionen[i] == andere.funktionen[i])
    }

    pub fn beschreibung(&self) -> String {
        let n = self.anzahl_funktionen.clamp(1, 3);
        (0..n)
            .map(|i| funktion_name(self.funktionen[i]))
            .collect::<Vec<_>>()
            .join("->")
    }

    pub fn mutiere_funktion(&mut self, vorbild: Option<&PfcFunktionsKlon>, seed: u64) {
        if self.erfolge >= 3 {
            if self.anzahl_funktionen < 3 {
                let neu_idx = self.anzahl_funktionen;
                let phi_idx = (crate::chemie::klon_phase_milligrad(seed as usize) / 27_692) as usize;
                self.funktionen[neu_idx] = GRUNDFUNKTIONEN[phi_idx % GRUNDFUNKTIONEN.len()];
                self.dauer_takte = [5, 5, 5];
                self.anzahl_funktionen += 1;
            } else {
                self.dauer_takte = [5, 5, 5];
            }
            self.tadel = 0;
            return;
        }

        let modus = seed % 4;
        if modus == 0 && self.anzahl_funktionen < 3 {
            let neu_idx = self.anzahl_funktionen;
            let phi_idx = (crate::chemie::klon_phase_milligrad(seed as usize) / 27_692) as usize;
            self.funktionen[neu_idx] = GRUNDFUNKTIONEN[phi_idx % GRUNDFUNKTIONEN.len()];
            self.dauer_takte = [5, 5, 5];
            self.anzahl_funktionen += 1;
        } else if modus == 1 && self.anzahl_funktionen > 1 && (seed / 5) % 2 == 0 {
            self.anzahl_funktionen -= 1;
        } else {
            let slot = ((seed / 3) as usize) % self.anzahl_funktionen.clamp(1, 3);
            if let Some(sieger) = vorbild {
                if sieger.erfolge > self.erfolge && (seed % 5 != 0) {
                    let s_slot = slot.min(sieger.anzahl_funktionen.saturating_sub(1));
                    self.funktionen[slot] = sieger.funktionen[s_slot];
                } else {
                    self.funktionen[slot] = GRUNDFUNKTIONEN[((seed / 11) as usize) % GRUNDFUNKTIONEN.len()];
                }
            } else {
                self.funktionen[slot] = GRUNDFUNKTIONEN[((seed / 11) as usize) % GRUNDFUNKTIONEN.len()];
            }
            self.dauer_takte = [5, 5, 5];
        }
        self.tadel = 0;
        self.lisp_baum = self.lisp_baum.mutiere_baum(seed);
    }

    pub fn strecken_fuer_hindernis(&mut self) {
        self.dauer_takte = [5, 5, 5];
    }
}

pub fn baue_basis_klone() -> Vec<PfcFunktionsKlon> {
    let mut liste = Vec::with_capacity(36);
    for (i, &f0) in GRUNDFUNKTIONEN.iter().enumerate() {
        let dauer = if (f0 & 0x04) != 0 { 6 + (i as u16 % 3) } else { 3 + (i as u16 % 3) };
        liste.push(PfcFunktionsKlon::neu(f0, dauer));
    }
    liste
}
