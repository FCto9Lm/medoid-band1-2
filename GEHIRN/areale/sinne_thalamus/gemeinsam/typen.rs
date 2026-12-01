//! Gemeinsame Datenstrukturen des Thalamus-Areals.

use crate::hippocampus::delta_store::EchoTreffer;
use nca_core::{ZELLEN, Zustand2Bit};

#[derive(Debug, Clone)]
pub struct WeltSinnesPaket {
    pub x_pos: i32,
    pub x_screen: i32,
    pub y_fuss: i32,
    pub delta_x: i32,
    pub delta_y: i32,
    pub auf_boden: bool,
    pub status_code: u8,
    pub time_left: i32,
    pub energie: i32,
    pub wut: i32,
    pub neugier: i32,
    pub aktiver_klon: usize,
    pub retina_k1_kanten: [i32; ZELLEN],
    pub retina_k2_bewegung: [i32; ZELLEN],
    pub retina_k3_salienz: [i32; ZELLEN],
    pub retina_k4_fovea: [i32; ZELLEN],
    pub retina_k4_farbton: [i32; ZELLEN],
    pub akustik_16: [i32; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KolumnenZustand {
    pub code: Zustand2Bit,
    pub ist_akut: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoveaSektoren {
    pub fuss_direkt: Zustand2Bit,
    pub fuss_vorne: Zustand2Bit,
    pub fuss_gegner: Zustand2Bit,
    pub vorderraum: Zustand2Bit,
    pub kopf_oben: Zustand2Bit,
    pub sprung_ziel: Zustand2Bit,
    pub ruecken: Zustand2Bit,
}

#[derive(Debug, Clone)]
pub struct LatestSnapshot {
    pub takt_nr: u64,
    pub x_pos: i32,
    pub auf_boden: bool,
    pub kolumnen: [KolumnenZustand; 4],
    pub sektoren: FoveaSektoren,
    pub gegenwart_key_1024: [u64; 16],
    pub echo_treffer: Option<EchoTreffer>,
    pub fovea_subjektiv: [i32; ZELLEN],
    pub status_code: u8,
    pub situations_vertrauen: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct ThalamusWeltKlon {
    pub belegt: bool,
    pub takte: u64,
    pub farb_hist: [u32; 8],
    pub unheil_farbton: [i32; 16],
    pub segen_farbton: [i32; 16],
}

impl ThalamusWeltKlon {
    pub const fn leer() -> Self {
        Self {
            belegt: false,
            takte: 0,
            farb_hist: [0; 8],
            unheil_farbton: [0; 16],
            segen_farbton: [0; 16],
        }
    }
}

impl FoveaSektoren {
    /// Packt alle 7 x 2-Bit-Sektoren in ein einziges 14-Bit-Register (u16).
    pub const fn als_u16(self) -> u16 {
        (self.fuss_direkt as u16)
            | ((self.fuss_vorne as u16) << 2)
            | ((self.fuss_gegner as u16) << 4)
            | ((self.vorderraum as u16) << 6)
            | ((self.kopf_oben as u16) << 8)
            | ((self.sprung_ziel as u16) << 10)
            | ((self.ruecken as u16) << 12)
    }
}
