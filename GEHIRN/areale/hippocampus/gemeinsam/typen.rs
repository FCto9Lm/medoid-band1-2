//! Gemeinsame Typen & Bit-Entpackung des Hippocampus.

use nca_core::{NcaRaum, ZELLEN};

#[derive(Clone, Copy, Default)]
pub struct OrtsZelle {
    pub besuche: u16,
    pub schmerz: u8,
    pub segen: u8,
    pub wand: u8,
}

#[derive(Clone)]
pub struct HippoBankKlon {
    pub kammern: [NcaRaum; 4],
    pub signatur_256: [u64; 4],
    pub nutzungen: u32,
}

pub fn entpacke_256_bit_zu_reiz(woerter: &[u64], staerke: i32) -> [i32; ZELLEN] {
    let mut reiz = [0_i32; ZELLEN];
    for i in 0..ZELLEN {
        if (woerter[(i % 256) / 64] >> (i % 64)) & 1 == 1 {
            reiz[i] = staerke;
        }
    }
    reiz
}
