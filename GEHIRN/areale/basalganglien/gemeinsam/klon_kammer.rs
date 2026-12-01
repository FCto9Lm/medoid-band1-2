//! Gemeinsame Bewertungs-Echokammer (4x256 Bit) & Klon-Zustand der Basalganglien.

use nca_core::{NcaRaum, ZELLEN};

pub const MAX_BASAL_KLONE: usize = 16;

#[derive(Debug, Clone)]
pub struct OffenerUebergang {
    pub aktiv: bool,
    pub ursprungs_key: [u64; 16],
    pub merksatz: String,
    pub aktion_wort: String,
    pub treffer_zeile: Option<usize>,
    pub war_blockiert: bool,
    pub war_sektor_alarm: bool,
    pub hat_abgehoben: bool,
    pub hindernis_symbol: &'static str,
}

impl OffenerUebergang {
    pub const fn leer() -> Self {
        Self {
            aktiv: false,
            ursprungs_key: [0; 16],
            merksatz: String::new(),
            aktion_wort: String::new(),
            treffer_zeile: None,
            war_blockiert: false,
            war_sektor_alarm: false,
            hat_abgehoben: false,
            hindernis_symbol: "clear",
        }
    }
}

#[derive(Clone)]
pub struct BasalKlonRaum {
    pub echo_kammer: [NcaRaum; 4],
    pub offen: OffenerUebergang,
    pub stillstand_takte: u32,
    pub ruhige_lauf_takte: u32,
    pub gemerktes_hindernis_key: [u64; 16],
    pub warte_auf_befreiungs_aktion: bool,
    pub erfolge: u32,
    pub tadel: u32,
    pub nutzungen: u32,
    pub klon_botenstoffe: [i32; 4],
}

impl BasalKlonRaum {
    pub const fn neu() -> Self {
        Self {
            echo_kammer: [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
            offen: OffenerUebergang::leer(),
            stillstand_takte: 0,
            ruhige_lauf_takte: 0,
            gemerktes_hindernis_key: [0; 16],
            warte_auf_befreiungs_aktion: false,
            erfolge: 0,
            tadel: 0,
            nutzungen: 0,
            klon_botenstoffe: [100, 100, 100, 100],
        }
    }

    pub fn leere_echokammer(&mut self) {
        self.echo_kammer = [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()];
    }

    pub fn aktive_zellen(&self) -> u32 {
        self.echo_kammer.iter().map(|r| r.als_256_bit().iter().map(|w| w.count_ones()).sum::<u32>()).sum()
    }

    pub fn praege_key(&mut self, key: &[u64; 16]) {
        for k in 0..4 {
            let mut reiz = [0_i32; ZELLEN];
            let worte = &key[k * 4..(k + 1) * 4];
            for i in 0..ZELLEN {
                if (worte[(i % 256) / 64] >> (i % 64)) & 1 == 1 {
                    reiz[i] = 6;
                }
            }
            self.echo_kammer[k].takt(&reiz, 0);
        }
    }

    pub fn takte_echo(&mut self, gegenwart_key: &[u64; 16], beruhigend: bool) -> u32 {
        let mut aktive_gesamt = 0_u32;
        for k in 0..4 {
            let mut reiz = [0_i32; ZELLEN];
            let worte = &gegenwart_key[k * 4..(k + 1) * 4];
            for i in 0..ZELLEN {
                let eigen_aktiv = self.echo_kammer[k].aktiv[i] == 1;
                let welt_aktiv = ((worte[(i % 256) / 64] >> (i % 64)) & 1) == 1;
                if eigen_aktiv {
                    reiz[i] = if beruhigend { 0 } else { 2 };
                } else if welt_aktiv && !beruhigend {
                    reiz[i] = 1;
                }
            }
            self.echo_kammer[k].takt(&reiz, 0);
            aktive_gesamt += self.echo_kammer[k].aktiv.iter().map(|&a| u32::from(a)).sum::<u32>();
        }
        aktive_gesamt
    }
}
