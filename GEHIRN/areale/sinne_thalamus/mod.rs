//! Areal 1: Sinne und Thalamus (Schlanker Koordinator fuer 32 Wahrnehmungs-Raeume & 4 Sinnes-Kolumnen).

pub mod gemeinsam;
pub mod hoeren_thalamus;
pub mod koerper_sinne;
pub mod sehen_thalamus;

use nca_core::{BinokularRaum, NcaRaum, Sektor, ZELLEN, Zustand2Bit};
pub use gemeinsam::typen::{
    FoveaSektoren, KolumnenZustand, LatestSnapshot, ThalamusWeltKlon, WeltSinnesPaket,
};

pub struct SinneThalamus {
    pub takt_nr: u64,
    pub raeume: [[NcaRaum; 8]; 4],
    pub hoer_spektrogramm: [i32; ZELLEN],
    pub vortakt_reize: [[[i32; ZELLEN]; 4]; 4],
    pub fovea_spur: [[i32; ZELLEN]; 6],
    pub unheil_karte: [i32; ZELLEN],
    pub segen_karte: [i32; ZELLEN],
    pub unheil_farbton: [i32; 16],
    pub segen_farbton: [i32; 16],
    pub welt_klone: [ThalamusWeltKlon; 4],
    pub aktive_welt: usize,
    pub ventral_raum: NcaRaum,
    pub dorsal_raum: NcaRaum,
    pub binokular_fovea: BinokularRaum,
    pub akustik_klone: [NcaRaum; 4],
    pub akustik_ereignis_zaehler: [u32; 4],
    pub unheil_schwelle: i32,
    pub segen_schwelle: i32,
    pub kontakt_radius: usize,
    pub nur_bewegte_unheil: bool,
    pub farbton_spur: [[i32; ZELLEN]; 6],
    pub stimmungs_nachklang: i32,
    pub lebenszeit_takte: u64,
    pub leben_nr: u32,
    pub friedens_takte: u32,
    pub entwarnung_takte: u32,
    pub erleichterung_faktor: i32,
}

impl SinneThalamus {
    pub const fn neu() -> Self {
        Self {
            takt_nr: 0,
            raeume: [
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
            ],
            hoer_spektrogramm: [0; ZELLEN], vortakt_reize: [[[0; ZELLEN]; 4]; 4],
            fovea_spur: [[0; ZELLEN]; 6], unheil_karte: [0; ZELLEN], segen_karte: [0; ZELLEN],
            unheil_farbton: [0; 16], segen_farbton: [0; 16],
            welt_klone: [ThalamusWeltKlon::leer(), ThalamusWeltKlon::leer(), ThalamusWeltKlon::leer(), ThalamusWeltKlon::leer()],
            aktive_welt: 0, ventral_raum: NcaRaum::neu(), dorsal_raum: NcaRaum::neu(), binokular_fovea: BinokularRaum::neu(),
            akustik_klone: [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
            akustik_ereignis_zaehler: [0; 4], unheil_schwelle: 2, segen_schwelle: 2,
            kontakt_radius: 1, nur_bewegte_unheil: true, farbton_spur: [[0; ZELLEN]; 6],
            stimmungs_nachklang: 0, lebenszeit_takte: 0, leben_nr: 1,
            friedens_takte: 0, entwarnung_takte: 60, erleichterung_faktor: 2,
        }
    }

    pub fn lade_sinn_gedaechtnis(&mut self, pfad: &std::path::Path) -> (usize, usize) {
        crate::speicher_io::lade_thalamus_datei(
            pfad, &mut self.unheil_farbton, &mut self.segen_farbton, &mut self.welt_klone, &mut self.aktive_welt,
        );
        if !self.welt_klone[0].belegt {
            self.welt_klone[0].belegt = true;
            self.welt_klone[0].unheil_farbton = self.unheil_farbton;
            self.welt_klone[0].segen_farbton = self.segen_farbton;
        } else {
            self.unheil_farbton = self.welt_klone[self.aktive_welt].unheil_farbton;
            self.segen_farbton = self.welt_klone[self.aktive_welt].segen_farbton;
        }
        let rot_k = self.unheil_farbton.iter().filter(|&&v| v >= self.unheil_schwelle).count();
        let gold_k = self.segen_farbton.iter().filter(|&&v| v >= self.segen_schwelle).count();
        (rot_k, gold_k)
    }

    pub fn speichere_sinn_gedaechtnis(&self, pfad: &std::path::Path) -> std::io::Result<()> {
        crate::speicher_io::speichere_thalamus_datei(
            pfad, &self.unheil_farbton, &self.segen_farbton, &self.welt_klone, self.aktive_welt,
        )
    }

    fn synchronisiere_welt_klon(&mut self, farbton: &[i32; ZELLEN]) {
        let mut hist = [0_u32; 8];
        for &ft in farbton { hist[((ft.unsigned_abs() >> 1) & 7) as usize] += 1; }
        if !self.welt_klone[0].belegt {
            self.welt_klone[0].belegt = true;
            self.welt_klone[0].farb_hist = hist;
            self.welt_klone[0].unheil_farbton = self.unheil_farbton;
            self.welt_klone[0].segen_farbton = self.segen_farbton;
        }
        if self.takt_nr % 3 == 0 || self.lebenszeit_takte <= 2 {
            let mut bester_idx = 0_usize;
            let mut beste_dist = u32::MAX;
            for (idx, wk) in self.welt_klone.iter().enumerate() {
                if !wk.belegt { continue; }
                let dist: u32 = hist.iter().zip(wk.farb_hist.iter()).map(|(&a, &b)| a.abs_diff(b)).sum();
                if dist < beste_dist { beste_dist = dist; bester_idx = idx; }
            }
            if crate::chemie::gauss_mitte_promille(beste_dist.min(300) as i32, 0, 75) < 350 {
                if let Some(frei_idx) = self.welt_klone.iter().position(|wk| !wk.belegt) {
                    let mut neu = ThalamusWeltKlon::leer();
                    neu.belegt = true;
                    neu.farb_hist = hist;
                    for i in 0..16 {
                        neu.unheil_farbton[i] = crate::chemie::daempfe_phi(self.unheil_farbton[i]).max(0);
                        neu.segen_farbton[i] = self.segen_farbton[i] / 2;
                    }
                    self.welt_klone[frei_idx] = neu;
                    bester_idx = frei_idx;
                }
            }
            if bester_idx != self.aktive_welt {
                self.welt_klone[self.aktive_welt].unheil_farbton = self.unheil_farbton;
                self.welt_klone[self.aktive_welt].segen_farbton = self.segen_farbton;
                self.aktive_welt = bester_idx;
                self.unheil_farbton = self.welt_klone[bester_idx].unheil_farbton;
                self.segen_farbton = self.welt_klone[bester_idx].segen_farbton;
            } else {
                let traegheit = if self.welt_klone[bester_idx].takte >= 900 { 31 } else { 7 };
                for i in 0..8 {
                    self.welt_klone[bester_idx].farb_hist[i] =
                        (self.welt_klone[bester_idx].farb_hist[i] * traegheit + hist[i]) / (traegheit + 1);
                }
            }
        }
        self.welt_klone[self.aktive_welt].takte = self.welt_klone[self.aktive_welt].takte.saturating_add(1);
    }

    pub fn akustik_klon_statistik(&self) -> [u32; 4] { self.akustik_ereignis_zaehler }
    pub fn strom_klon_statistik(&self) -> (usize, usize) {
        (self.ventral_raum.aktiv.iter().filter(|&&a| a == 1).count(), self.dorsal_raum.aktiv.iter().filter(|&&a| a == 1).count())
    }
    pub fn subjektive_farb_statistik(&self) -> (usize, usize, usize) {
        let (mut rot, mut gelb, mut magenta) = (0, 0, 0);
        for idx in 0..ZELLEN {
            let g = self.unheil_karte[idx]; let s = self.segen_karte[idx];
            if g >= self.unheil_schwelle && s >= self.segen_schwelle { magenta += 1; }
            else if g >= 2 { rot += 1; } else if s >= self.segen_schwelle { gelb += 1; }
        }
        (rot, gelb, magenta)
    }
    pub fn verarbeite_wert_impuls(&mut self, impuls: i32) {
        if impuls < 0 { self.friedens_takte = 0; self.stimmungs_nachklang = (self.stimmungs_nachklang + impuls).clamp(-120, 120); }
        else if impuls > 0 {
            self.stimmungs_nachklang = (self.stimmungs_nachklang.max(0) + impuls * self.erleichterung_faktor.clamp(1, 4)).clamp(-120, 120);
            self.friedens_takte = self.friedens_takte.max(60);
        }
        if impuls != 0 {
            sehen_thalamus::verbuche_fovea_impuls(impuls, self.kontakt_radius, self.nur_bewegte_unheil,
                &self.fovea_spur, &self.farbton_spur, &mut self.unheil_farbton, &mut self.segen_farbton);
        }
    }
    pub fn neues_leben(&mut self) {
        self.lebenszeit_takte = 0; self.stimmungs_nachklang = 0; self.friedens_takte = 0;
        self.leben_nr = self.leben_nr.saturating_add(1);
    }

    pub fn verarbeite_takt(&mut self, paket: &WeltSinnesPaket, impuls: i32) -> LatestSnapshot {
        self.takt_nr = self.takt_nr.saturating_add(1);
        self.lebenszeit_takte = self.lebenszeit_takte.saturating_add(1);
        self.synchronisiere_welt_klon(&paket.retina_k4_farbton);

        let mut fovea_subjektiv = paket.retina_k4_fovea;
        self.unheil_karte = [0; ZELLEN];
        self.segen_karte = [0; ZELLEN];
        for idx in 0..ZELLEN {
            if let Some(k) = sehen_thalamus::objekt_klasse_fuer(idx, fovea_subjektiv[idx], paket.retina_k4_farbton[idx], paket.auf_boden) {
                let g = self.unheil_farbton[k];
                let s = self.segen_farbton[k];
                if g >= self.unheil_schwelle && s >= self.segen_schwelle {
                    fovea_subjektiv[idx] = 9; self.unheil_karte[idx] = g; self.segen_karte[idx] = s;
                } else if g >= self.unheil_schwelle && g >= s {
                    fovea_subjektiv[idx] = -g.max(4); self.unheil_karte[idx] = g;
                } else if s >= self.segen_schwelle {
                    fovea_subjektiv[idx] = 8; self.segen_karte[idx] = s;
                }
            }
        }
        for s in (1..6).rev() { self.farbton_spur[s] = self.farbton_spur[s - 1]; self.fovea_spur[s] = self.fovea_spur[s - 1]; }
        self.farbton_spur[0] = paket.retina_k4_farbton;
        self.fovea_spur[0] = paket.retina_k4_fovea;

        let vis_reize = [
            sehen_thalamus::normiere_0_255_auf_reiz(&paket.retina_k1_kanten, 32),
            sehen_thalamus::normiere_0_255_auf_reiz(&paket.retina_k2_bewegung, 32),
            sehen_thalamus::normiere_0_255_auf_reiz(&paket.retina_k3_salienz, 36),
            fovea_subjektiv,
        ];
        self.schritt_kolumne(0, &vis_reize, impuls);

        hoeren_thalamus::schiebe_hoer_spektrogramm(&mut self.hoer_spektrogramm, &paket.akustik_16);
        let (sound_reize, akustik_impuls) = hoeren_thalamus::verarbeite_akustik_kolumne(
            &self.hoer_spektrogramm, &mut self.akustik_klone, &mut self.akustik_ereignis_zaehler,
            &mut self.stimmungs_nachklang, impuls,
        );
        self.schritt_kolumne(1, &sound_reize, akustik_impuls);
        self.schritt_kolumne(2, &koerper_sinne::baue_pace_reize(paket), impuls);

        if impuls >= 0 { self.friedens_takte = self.friedens_takte.saturating_add(1); }
        if self.stimmungs_nachklang > 0 { self.stimmungs_nachklang -= 1; }
        else if self.stimmungs_nachklang < 0 {
            let entwarnung = if self.friedens_takte >= self.entwarnung_takte.max(10) { 2 } else { 1 };
            self.stimmungs_nachklang = (self.stimmungs_nachklang + entwarnung).min(0);
        }
        self.schritt_kolumne(3, &koerper_sinne::baue_posture_reize(paket, self.stimmungs_nachklang, self.leben_nr, self.lebenszeit_takte), impuls);
        let kolumnen = [
            self.fasse_kolumne_zusammen(0), self.fasse_kolumne_zusammen(1),
            self.fasse_kolumne_zusammen(2), self.fasse_kolumne_zusammen(3),
        ];
        self.binokular_fovea.takt(&fovea_subjektiv, &vis_reize[0], impuls);
        let sektoren = sehen_thalamus::verarbeite_ventral_dorsal(
            paket, &fovea_subjektiv, &self.segen_karte, self.segen_schwelle,
            &mut self.ventral_raum, &mut self.dorsal_raum, impuls,
        );

        let mut gegenwart_key_1024 = [0_u64; 16];
        let k1_bits = self.raeume[0][0].als_256_bit();
        let k2_bits = self.raeume[0][1].als_256_bit();
        let pace_bits = self.raeume[2][0].als_256_bit();
        let posture_bits = self.raeume[3][0].als_256_bit();
        let k4_bits = self.raeume[0][3].als_256_bit();
        let sound_bits = self.raeume[1][0].als_256_bit();
        let mut segen_bits = [0_u64; 4];
        for idx in 0..ZELLEN {
            if self.segen_karte[idx] >= self.segen_schwelle && fovea_subjektiv[idx] >= 8 {
                segen_bits[(idx % 256) / 64] |= 1_u64 << (idx % 64);
            }
        }
        for w in 0..4 {
            gegenwart_key_1024[w] = k1_bits[w];
            gegenwart_key_1024[4 + w] = k2_bits[w] | sound_bits[w];
            let k_bit = 1_u64 << (48 + ((paket.status_code & 0x03) * 4) + (w as u8));
            gegenwart_key_1024[8 + w] = pace_bits[w] | posture_bits[w] | segen_bits[w] | k_bit;
            gegenwart_key_1024[12 + w] = k4_bits[w];
        }

        let mut s_sum = 0_i32;
        let mut u_sum = 0_i32;
        for idx in 0..ZELLEN { s_sum += self.segen_karte[idx]; u_sum += self.unheil_karte[idx]; }

        LatestSnapshot {
            takt_nr: self.takt_nr, x_pos: paket.x_pos, auf_boden: paket.auf_boden,
            kolumnen, sektoren, gegenwart_key_1024, echo_treffer: None,
            fovea_subjektiv, status_code: paket.status_code,
            situations_vertrauen: ((s_sum - u_sum) / 16).clamp(-4, 4),
        }
    }

    fn schritt_kolumne(&mut self, kol: usize, reize: &[[i32; ZELLEN]; 4], impuls: i32) {
        for k in 0..4 {
            let mut effektiver_reiz = reize[k];
            if kol == 0 && (k == 0 || k == 2 || k == 3) {
                for idx in 0..ZELLEN {
                    let aktuell = effektiver_reiz[idx];
                    let vorher = self.vortakt_reize[kol][k][idx];
                    let bewegt = reize[1][idx] > 0;
                    if aktuell > 0 && vorher > 0 && !bewegt { effektiver_reiz[idx] = (aktuell - (vorher / 2)).max(1); }
                    else if bewegt && aktuell >= 0 { effektiver_reiz[idx] = (aktuell + 2).min(8); }
                }
            }
            self.raeume[kol][k].takt(&effektiver_reiz, impuls);
            let mut horizont = [0_i32; ZELLEN];
            for idx in 0..ZELLEN { horizont[idx] = (effektiver_reiz[idx] + self.vortakt_reize[kol][k][idx]) / 2; }
            self.raeume[kol][k + 4].takt(&horizont, impuls);
            self.vortakt_reize[kol][k] = reize[k];
        }
    }

    fn fasse_kolumne_zusammen(&self, kol: usize) -> KolumnenZustand {
        let mut zaehler = [0_u8; 4];
        for r in 0..8 { zaehler[self.raeume[kol][r].sektor(&Sektor::GesamtBlatt) as usize] += 1; }
        let mut bester_idx = 1_usize;
        let mut bester_wert = 0_u8;
        for idx in 0..4 { if zaehler[idx] >= bester_wert { bester_wert = zaehler[idx]; bester_idx = idx; } }
        let code = match bester_idx { 0 => Zustand2Bit::Alarm, 1 => Zustand2Bit::Ruhig, 2 => Zustand2Bit::Wach, _ => Zustand2Bit::Akut };
        KolumnenZustand { code, ist_akut: bester_wert >= 6 }
    }
}
