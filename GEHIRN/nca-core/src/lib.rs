//! Fester 32x32-NCA-Raum (1.024 Zellen) & BinokularRaum (2x 32x32 = 2.048 Zellen) fuer Medoid.

pub const BREITE: usize = 32;
pub const HOEHE: usize = 32;
pub const ZELLEN: usize = BREITE * HOEHE; // 1024
pub const THETA_AKUT: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Zustand2Bit {
    Alarm = 0b00,
    Ruhig = 0b01,
    Wach  = 0b10,
    Akut  = 0b11,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sektor {
    FussBodenDirekt,
    FussBodenVorne,
    FussGegnerVorne,
    VorderraumRechts,
    KopfOben,
    SprungZielObenRechts,
    RueckenLinks,
    GesamtBlatt,
}

impl Sektor {
    /// Exakte 32x32 NES-Boden- und Koerper-Geometrie (Mario = Fixpunkt x=8..11, Fuss y=28).
    pub const fn grenzen(&self) -> (usize, usize, usize, usize) {
        match self {
            Sektor::FussBodenDirekt      => (28, 32, 8, 16),
            Sektor::FussBodenVorne       => (28, 32, 16, 32),
            Sektor::VorderraumRechts     => (18, 28, 16, 32),
            Sektor::KopfOben             => (6, 18, 8, 20),
            Sektor::SprungZielObenRechts => (6, 18, 20, 32),
            Sektor::RueckenLinks         => (16, 28, 0, 8),
            Sektor::FussGegnerVorne      => (20, 28, 12, 28),
            Sektor::GesamtBlatt          => (0, 32, 0, 32),
        }
    }
}

/// Fester 32x32-Raum (1.024 Zellen) mit 3x3-Nachbarschaft.
#[derive(Clone)]
pub struct NcaRaum {
    pub zellen: [i32; ZELLEN],
    pub aktiv: [u8; ZELLEN],
}

impl NcaRaum {
    pub const fn neu() -> Self {
        Self {
            zellen: [0; ZELLEN],
            aktiv: [0; ZELLEN],
        }
    }

    pub fn takt(&mut self, reiz: &[i32; ZELLEN], impuls: i32) {
        let mut naechste_aktiv = [0_u8; ZELLEN];

        for y in 0..HOEHE {
            for x in 0..BREITE {
                let idx = y * BREITE + x;
                let mut nachbarn = 0_i32;
                let y_min = y.saturating_sub(1);
                let y_max = (y + 1).min(HOEHE - 1);
                let x_min = x.saturating_sub(1);
                let x_max = (x + 1).min(BREITE - 1);
                for ny in y_min..=y_max {
                    let row = ny * BREITE;
                    for nx in x_min..=x_max {
                        if ny == y && nx == x { continue; }
                        nachbarn += i32::from(self.aktiv[row + nx]);
                    }
                }
                let wert = (reiz[idx] + (nachbarn / 2) + (impuls / 6)).clamp(-32, 64);
                self.zellen[idx] = wert;
                naechste_aktiv[idx] = u8::from(wert >= THETA_AKUT);
            }
        }
        self.aktiv = naechste_aktiv;
    }

    pub fn sektor(&self, sektor: &Sektor) -> Zustand2Bit {
        let (y0, y1, x0, x1) = sektor.grenzen();
        let mut anzahl = 0_i32;
        let mut treffer = 0_i32;
        let mut summe = 0_i32;

        for y in y0..y1 {
            for x in x0..x1 {
                let idx = y * BREITE + x;
                anzahl += 1;
                treffer += i32::from(self.aktiv[idx]);
                summe += self.zellen[idx];
            }
        }

        if summe < -anzahl {
            Zustand2Bit::Alarm
        } else if treffer * 8 >= anzahl {
            Zustand2Bit::Akut
        } else if treffer > 0 || summe >= anzahl * 2 {
            Zustand2Bit::Wach
        } else {
            Zustand2Bit::Ruhig
        }
    }

    /// Packt die 1.024 aktiven Zellen in 16 x u64 (1.024 Bit).
    pub fn als_1024_bit(&self) -> [u64; 16] {
        let mut bits = [0_u64; 16];
        for (i, &a) in self.aktiv.iter().enumerate() {
            if a != 0 {
                bits[i / 64] |= 1_u64 << (i % 64);
            }
        }
        bits
    }

    /// Abwaertskompatible 256-Bit-Kompression (fasst je 2x2-Bloecke zusammen).
    pub fn als_256_bit(&self) -> [u64; 4] {
        let mut bits = [0_u64; 4];
        for by in 0..16 {
            for bx in 0..16 {
                let y = by * 2;
                let x = bx * 2;
                let aktiv = self.aktiv[y * BREITE + x]
                    | self.aktiv[y * BREITE + x + 1]
                    | self.aktiv[(y + 1) * BREITE + x]
                    | self.aktiv[(y + 1) * BREITE + x + 1];
                if aktiv != 0 {
                    let bit_idx = by * 16 + bx;
                    bits[bit_idx / 64] |= 1_u64 << (bit_idx % 64);
                }
            }
        }
        bits
    }
}

/// Binokulares 2x(32x32)-Kammer-Paar: Nahfeld-Fovea (32x32) + Panorama-Weitwinkel (32x32).
#[derive(Clone)]
pub struct BinokularRaum {
    pub nahfeld: NcaRaum,
    pub panorama: NcaRaum,
}

impl BinokularRaum {
    pub const fn neu() -> Self {
        Self {
            nahfeld: NcaRaum::neu(),
            panorama: NcaRaum::neu(),
        }
    }

    pub fn takt(&mut self, reiz_nah: &[i32; ZELLEN], reiz_pano: &[i32; ZELLEN], impuls: i32) {
        self.nahfeld.takt(reiz_nah, impuls);
        self.panorama.takt(reiz_pano, impuls);
    }

    /// Packt beide 32x32-Kammern zusammen in 32 x u64 (2.048 Bit).
    pub fn als_2048_bit(&self) -> [u64; 32] {
        let mut out = [0_u64; 32];
        out[..16].copy_from_slice(&self.nahfeld.als_1024_bit());
        out[16..].copy_from_slice(&self.panorama.als_1024_bit());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sechs_mario_sektoren_32x32_arbeiten_ortsfest() {
        let mut raum = NcaRaum::neu();
        let mut reiz = [0_i32; ZELLEN];
        for y in 28..32 {
            for x in 16..32 {
                reiz[y * BREITE + x] = 8;
            }
        }
        raum.takt(&reiz, 0);
        assert_eq!(raum.sektor(&Sektor::FussBodenVorne), Zustand2Bit::Akut);
        assert_eq!(raum.sektor(&Sektor::KopfOben), Zustand2Bit::Ruhig);
        assert_eq!(raum.als_1024_bit().len(), 16);
    }
}
