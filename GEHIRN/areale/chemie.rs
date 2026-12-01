//! Zentrale Chemotaxis- & Naturkonstanten-Schicht fuer alle 6 Gehirn-Areale.
//!
//! Ersetzt harte Schwellenwerte im Gehirn durch:
//! - Naturkonstanten: Pi, Goldener Schnitt (Phi), Goldener Winkel (137.508 deg)
//! - Gauss-Glocke der Mitte (Homoeostase & sanfte Reizfilterung im 30-Hz-Takt)
//! - Fibonacci-Zeitskalen (natuerliche Takt- & Gedaechtnis-Verhaeltnisse)
//! - 1-Bit / 1.58-Bit (Ternaer) / 2-Bit-Quantisierung ohne Float-Bremse im Hot-Path

use nca_core::Zustand2Bit;

/// Naturkonstanten in hoher Praezision (nur fuer Konstanten-Ableitung / Setup)
pub const PI: f64 = std::f64::consts::PI;
pub const PHI: f64 = 1.618_033_988_749_895;
pub const INV_PHI: f64 = 0.618_033_988_749_895; // 1 / phi = phi - 1
pub const GOLDENER_WINKEL_GRAD: f64 = 137.507_764_050_037_85; // 360 * (1 - 1/phi)

/// Ganzzahlige Festkomma-Skala (1000 = 1.000) fuer deterministische 30-Hz-Berechnungen
pub const SKALA: i32 = 1000;
pub const PHI_PROMILLE: i32 = 1618;
pub const INV_PHI_PROMILLE: i32 = 618;
pub const INV_PHI2_PROMILLE: i32 = 382; // 1 / phi^2

/// Fibonacci-Takte fuer alle Zeitfenster (statt willkuerlicher Zahlen wie 14, 32, 48, 128)
pub const FIB_TAKT_REFLEX: u32 = 5;     // ~0.16s (unmittelbarer Muskelimpuls)
pub const FIB_TAKT_KURZ: u32 = 13;      // ~0.43s (Anlauf / Sprungbogen)
pub const FIB_TAKT_STILLSTAND: u32 = 21; // ~0.70s (Geduld vor Blockade)
pub const FIB_TAKT_HORIZONT: u8 = 34;   // ~1.13s (Zukunfts-Vorausschau)
pub const FIB_TAKT_RUECKBLICK: usize = 55; // ~1.83s (Kausales Gedaechtnis)
pub const FIB_TAKT_RUHE: u32 = 89;      // ~2.96s (Fear Extinction / Homoeostase)
pub const FIB_TAKT_MUTATION: u32 = 377; // ~12.5s (Klon-Evolution bei Erfolglosigkeit)
pub const FIB_TRESOR_KAPAZITAET: usize = 1597; // Fibonacci-Kapazitaet fuer DeltaStore

/// 1-Bit-Meta-ISA (8 x 1-Bit Instruktions-Register) fuer einheitliche Areal-Modulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MetaIsa1Bit(pub u8);

impl MetaIsa1Bit {
    pub const OP_LOB_SANFT: u8    = 0x01; // Kleiner Fortschritt / Flow (1..=15)
    pub const OP_LOB_STARK: u8    = 0x02; // Durchbruch / Treffer (>= 16)
    pub const OP_TADEL_SANFT: u8  = 0x04; // Leichtes Stocken (-5..=-1)
    pub const OP_TADEL_STARK: u8  = 0x08; // Harter Fehler / Tod (<= -6)
    pub const OP_WEGBEREITER: u8  = 0x10; // Vor-Schritt (z. B. Anlauf) hat Weg geoeffnet
    pub const OP_KETTE_BINDEN: u8 = 0x20; // Mehrstufige Sequenz im Langzeitgedaechtnis festigen
    pub const OP_EXPLORE_FREI: u8 = 0x40; // Stillstand -> Neugier-Streubreite oeffnen
    pub const OP_RUHE_HALTEN: u8  = 0x80; // Hohe Homoeostase -> bewahrte Routinen stabil halten

    #[inline]
    pub const fn hat(self, op: u8) -> bool {
        (self.0 & op) != 0
    }

    #[inline]
    pub const fn aus_impuls(impuls: i32, explore_aktiv: bool, ruhe_hoch: bool) -> Self {
        let mut bits = 0_u8;
        if impuls >= 16 {
            bits |= Self::OP_LOB_STARK | Self::OP_WEGBEREITER | Self::OP_KETTE_BINDEN;
        } else if impuls > 0 {
            bits |= Self::OP_LOB_SANFT;
        } else if impuls <= -6 {
            bits |= Self::OP_TADEL_STARK;
        } else if impuls < 0 {
            bits |= Self::OP_TADEL_SANFT;
        }
        if explore_aktiv {
            bits |= Self::OP_EXPLORE_FREI;
        }
        if ruhe_hoch {
            bits |= Self::OP_RUHE_HALTEN;
        }
        Self(bits)
    }
}

/// 1.58-Bit Ternaerer Chemotaxis-Gradient {-1, 0, +1}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum Trit158 {
    Abstossung = -1, // Repellent / Hemmung / Sperre
    Mitte      = 0,  // Homoeostase / Neutral / Ruhepunkt
    Lockstoff  = 1,  // Attractant / Verstaerkung / Ziel
}

impl Trit158 {
    #[inline]
    pub const fn als_i32(self) -> i32 {
        self as i32
    }

    /// Wandelt einen ganzzahligen Gradienten mit Gauss-Toleranzband `sigma` in 1.58-Bit um.
    #[inline]
    pub fn aus_gradient(wert: i32, mitte: i32, sigma: i32) -> Self {
        let diff = wert - mitte;
        if gauss_mitte_promille(wert, mitte, sigma) >= INV_PHI_PROMILLE {
            Trit158::Mitte
        } else if diff > 0 {
            Trit158::Lockstoff
        } else {
            Trit158::Abstossung
        }
    }
}

/// 1-Bit Gate fuer harte Reflexe & Freigaben
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Gate1Bit {
    Geschlossen = 0,
    Offen       = 1,
}

impl Gate1Bit {
    #[inline]
    pub const fn aus_bool(b: bool) -> Self {
        if b { Gate1Bit::Offen } else { Gate1Bit::Geschlossen }
    }

    #[inline]
    pub const fn ist_offen(self) -> bool {
        matches!(self, Gate1Bit::Offen)
    }
}

/// Gauss-Glocke der Mitte im Bereich 0..=1000 (1000 = exakt auf Sollwert `mu`).
/// Nutzt rationale Pade-/Taylor-Naeherung fuer exp(-z^2 / 2) ohne f64-Overhead im 30-Hz-Loop:
/// exp(-u) ~ 1 / (1 + u + 0.48 * u^2) mit u = (x - mu)^2 / (2 * sigma^2).
#[inline]
pub fn gauss_mitte_promille(x: i32, mu: i32, sigma: i32) -> i32 {
    let s = sigma.max(1) as i64;
    let dx = (x - mu) as i64;
    let dx2 = dx * dx;
    let zwei_s2 = 2 * s * s;
    // u_skaliert = (dx^2 * 1000) / (2 * sigma^2)
    let u = (dx2 * 1000) / zwei_s2;
    if u > 12_000 {
        return 0;
    }
    let u2_term = (480 * u * u) / 1_000_000;
    let nenner = 1000 + u + u2_term;
    ((1_000_000 / nenner) as i32).clamp(0, 1000)
}

/// Homoeostatische Rueckstellkraft zur Mitte `mu`:
/// Je weiter `x` ausserhalb der Gauss-Glocke liegt, desto staerker zieht es zurueck zur Mitte.
#[inline]
pub fn homoeostase_schritt(x: i32, mu: i32, sigma: i32) -> i32 {
    let diff = mu - x;
    if diff == 0 {
        return 0;
    }
    let naehe = gauss_mitte_promille(x, mu, sigma); // 1000 in der Mitte, 0 weit weg
    let abstand_gewicht = 1000 - naehe;
    if abstand_gewicht < INV_PHI2_PROMILLE {
        // Innerhalb der inneren 1-Sigma-Komfortzone: keine erzwungene Korrektur
        return 0;
    }
    let schritt = ((diff.abs() * abstand_gewicht) / 2000).max(1);
    if diff > 0 { schritt } else { -schritt }
}

/// Skaliert einen Wert weich mit dem Goldenen Schnitt (phi^-1 = 0.618)
#[inline]
pub const fn daempfe_phi(wert: i32) -> i32 {
    if wert == 0 {
        0
    } else if wert > 0 {
        let v = (wert * INV_PHI_PROMILLE) / SKALA;
        if v == 0 { 1 } else { v }
    } else {
        let v = (wert * INV_PHI_PROMILLE) / SKALA;
        if v == 0 { -1 } else { v }
    }
}

/// Verstaerkt einen Lockstoff-Wert im Goldenen Schnitt (phi = 1.618)
#[inline]
pub const fn verstaerke_phi(wert: i32) -> i32 {
    (wert * PHI_PROMILLE) / SKALA
}

/// Berechnet die Chemotaxis-Phase (0..360_000 Milligrad) eines Klons `n` ueber den Goldenen Winkel (137.508 deg).
/// Garantiert maximale, ueberlappungsfreie Abdeckung des Merkmalsraums (Phyllotaxis-Prinzip).
#[inline]
pub const fn klon_phase_milligrad(klon_index: usize) -> u32 {
    // 137.507764 Grad * 1000 = 137_508 Milligrad
    (((klon_index as u64) * 137_508) % 360_000) as u32
}

/// Kuerzester Phasen-Abstand (0..=180_000 Milligrad) zwischen zwei Klonen (auch ueber Areal-Grenzen hinweg!).
#[inline]
pub const fn phasen_abstand_milligrad(phase_a: u32, phase_b: u32) -> u32 {
    let diff = if phase_a >= phase_b {
        phase_a - phase_b
    } else {
        phase_b - phase_a
    };
    let mod_diff = diff % 360_000;
    if mod_diff > 180_000 {
        360_000 - mod_diff
    } else {
        mod_diff
    }
}

/// Findet den besten Partner-Klon in einem Ziel-Areal anhand von:
/// 1. Chemotaxis-Phasen-Resonanz (Goldener Winkel 137.5 deg)
/// 2. Botenstoff-Gleichklang (Gauss-Mitte um den Quell-Klon)
pub fn finde_chemotaxis_partner(
    quell_klon_idx: usize,
    quell_boten: &[i32; 4],
    ziel_klone_boten: &[[i32; 4]],
) -> Option<usize> {
    if ziel_klone_boten.is_empty() {
        return None;
    }
    let quell_phase = klon_phase_milligrad(quell_klon_idx);
    let mut bester_idx = 0;
    let mut bester_score = i32::MIN;

    for (idx, z_boten) in ziel_klone_boten.iter().enumerate() {
        let ziel_phase = klon_phase_milligrad(idx);
        let winkel_diff = phasen_abstand_milligrad(quell_phase, ziel_phase) as i32;
        // Phasen-Resonanz: 1000 bei 0 deg, 0 bei 180 deg
        let phasen_resonanz = 1000 - ((winkel_diff * 1000) / 180_000);

        // Chemische Affinitaet ueber Gauss-Glocke (sigma = 25 Botenstoff-Punkte)
        let mut chem_sum = 0;
        for b in 0..4 {
            chem_sum += gauss_mitte_promille(z_boten[b], quell_boten[b], 25);
        }
        let chem_resonanz = chem_sum / 4;

        // Gewichtung im Goldenen Schnitt: 61.8% chemische Botenstoff-Passung + 38.2% Phasen-Resonanz
        let gesamt = (chem_resonanz * INV_PHI_PROMILLE + phasen_resonanz * INV_PHI2_PROMILLE) / SKALA;
        if gesamt > bester_score {
            bester_score = gesamt;
            bester_idx = idx;
        }
    }
    Some(bester_idx)
}

/// Wandelt einen 2-Bit-Sektorzustand in einen 1.58-Bit-Chemotaxis-Gradienten um
#[inline]
pub const fn sektor_zu_trit(z: Zustand2Bit) -> Trit158 {
    match z {
        Zustand2Bit::Alarm => Trit158::Abstossung,
        Zustand2Bit::Ruhig => Trit158::Mitte,
        Zustand2Bit::Wach  => Trit158::Lockstoff,
        Zustand2Bit::Akut  => Trit158::Lockstoff,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauss_mitte_und_homoeostase_arbeiten_symmetrisch() {
        assert_eq!(gauss_mitte_promille(100, 100, 20), 1000);
        let links = gauss_mitte_promille(80, 100, 20);
        let rechts = gauss_mitte_promille(120, 100, 20);
        assert_eq!(links, rechts);
        assert!(links > 550 && links < 660); // ~606 Promille bei 1 Sigma

        // Innerhalb der Komfortzone keine Korrektur, weit aussen sanfter Zug zur Mitte
        assert_eq!(homoeostase_schritt(102, 100, 20), 0);
        assert!(homoeostase_schritt(160, 100, 20) < 0);
        assert!(homoeostase_schritt(40, 100, 20) > 0);
    }

    #[test]
    fn goldener_winkel_verteilt_klone_ueberlappungsfrei() {
        let p0 = klon_phase_milligrad(0);
        let p1 = klon_phase_milligrad(1);
        let p2 = klon_phase_milligrad(2);
        assert_eq!(p0, 0);
        assert_eq!(p1, 137_508);
        assert_eq!(p2, 275_016);
        assert!(phasen_abstand_milligrad(p0, p1) > 130_000);
    }
}
