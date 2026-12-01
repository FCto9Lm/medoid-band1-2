//! Ein vollstaendiger Medoid-Organismus (6 Gehirnareale + 32x32 Auge + 32-Bit Vektorenhuelle).

use std::path::Path;
use nca_core::{BREITE, HOEHE, ZELLEN};
use areale::basalganglien::{Basalganglien, BewertungsEvent, VitalTelemetrie};
use areale::broca::BrocaAreal;
use areale::bus_linker::{BUS_MOTORIK, BUS_PFC, BrainfuckBusLinker};
use areale::hippocampus::Hippocampus;
use areale::motorischer_kortex::{KANAL_OBEN, KANAL_SPANNUNG, KANAL_UNTEN, KANAL_VORN, KANAL_ZURUECK, MotorischerKortex, maske_zu_code};
use areale::praefrontaler_kortex::PraefrontalerKortex;
use areale::sinne_thalamus::{SinneThalamus, WeltSinnesPaket};

use super::welt_gitter::{Materie, NcaOekologie, WELT_B, WELT_H};

pub struct BioWesen {
    pub id: u8,
    pub name: &'static str,
    pub x: usize,
    pub y: usize,
    pub vy: i32,
    pub sporen_gesammelt: u32,
    pub schmerz_treffer: u32,
    pub letzter_anker_u32: u32,
    pub letzter_gedanke: String,
    pub letzte_aktion: String,
    pub empfangenes_signal_von: u8,

    pub thalamus: SinneThalamus,
    pub basalganglien: Basalganglien,
    pub hippocampus: Hippocampus,
    pub broca: BrocaAreal,
    pub pfc: PraefrontalerKortex,
    pub motorik: MotorischerKortex,
    pub bus: BrainfuckBusLinker,
    letzter_impuls: i32,
    letzter_treffer_zeile: Option<usize>,
}

impl BioWesen {
    pub fn neu(id: u8, name: &'static str, start_x: usize, start_y: usize, speicher_basis: &Path) -> Self {
        let dir = speicher_basis.join(format!("wesen_{id}"));
        let _ = std::fs::create_dir_all(&dir);
        let lex_pfad = dir.join("learned_lexicon.json");
        Self {
            id,
            name,
            x: start_x % WELT_B,
            y: start_y.min(WELT_H - 6),
            vy: 0,
            sporen_gesammelt: 0,
            schmerz_treffer: 0,
            letzter_anker_u32: 0,
            letzter_gedanke: String::from("watch"),
            letzte_aktion: String::from("M01"),
            empfangenes_signal_von: 0,
            thalamus: SinneThalamus::neu(),
            basalganglien: Basalganglien::neu(),
            hippocampus: Hippocampus::oeffnen(&dir, 52).expect("Hippocampus-Tresor konnte nicht geoeffnet werden"),
            broca: BrocaAreal::oeffnen(&lex_pfad).expect("Broca konnte nicht geoeffnet werden"),
            pfc: PraefrontalerKortex::neu(),
            motorik: MotorischerKortex::neu(),
            bus: BrainfuckBusLinker::neu(),
            letzter_impuls: 0,
            letzter_treffer_zeile: None,
        }
    }

    pub fn auf_boden(&self, welt: &NcaOekologie) -> bool {
        if self.y + 1 >= WELT_H { return true; }
        welt.zellen[(self.y + 1) * WELT_B + (self.x % WELT_B)].materie == Materie::Substrat
    }

    pub fn takte_in_welt(&mut self, welt: &mut NcaOekologie) {
        let vorher_x = self.x as i32;
        let auf_b_vor = self.auf_boden(welt);

        // 1. 32x32 Retina & Vektorenhuellen-Empfang aus der Weltmatrix lesen
        let mut k1 = [0_i32; ZELLEN];
        let mut k2 = [0_i32; ZELLEN];
        let mut k3 = [0_i32; ZELLEN];
        let mut k4 = [0_i32; ZELLEN];
        let mut ft = [0_i32; ZELLEN];
        let mut fremd_sender = 0_u8;
        let mut fremd_vektor = 0_u32;
        let mut fremd_staerke = 0_u8;

        for fy in 0..HOEHE {
            for fx in 0..BREITE {
                let idx = fy * BREITE + fx;
                // Mario-Fixpunkt: Koerper bei fx=9, Fusssohle bei fy=27, Boden bei fy=28..31
                let wx = (self.x as i32 + (fx as i32 - 9)).rem_euclid(WELT_B as i32) as usize;
                let wy_i = self.y as i32 + (fy as i32 - 27);
                if wy_i < 0 || wy_i >= WELT_H as i32 {
                    k1[idx] = 180;
                    k4[idx] = 5;
                    continue;
                }
                let wy = wy_i as usize;
                let w_idx = wy * WELT_B + wx;
                let z = welt.zellen[w_idx];

                let e_now = z.energie + match z.materie {
                    Materie::Substrat => 4, Materie::Spore => 12, Materie::Glut => 15, Materie::Aether => z.huelle_staerke,
                };
                k2[idx] = ((e_now.abs_diff(welt.vorher_energie[w_idx]) as i32) * 32).min(255);

                match z.materie {
                    Materie::Substrat => {
                        k1[idx] = 180 + i32::from(z.dichte) * 4;
                        k4[idx] = if fy >= 28 { 4 } else { 5 };
                        ft[idx] = 18; // Gruen/Erde-Textur
                    }
                    Materie::Spore => {
                        k3[idx] = 245;
                        k4[idx] = 8;
                        ft[idx] = 14; // Gold-Glanz (+8)
                    }
                    Materie::Glut => {
                        k1[idx] = 240;
                        k2[idx] = 220;
                        k4[idx] = -6;
                        ft[idx] = 12; // Rot + Glanz
                    }
                    Materie::Aether => {
                        if fy >= 28 && auf_b_vor {
                            k4[idx] = -6; // Abgrund-Alarm unter den Fuessen
                        }
                        if z.huelle_staerke > 0 && z.huelle_sender != 0 && z.huelle_sender != self.id {
                            k3[idx] = (i32::from(z.huelle_staerke) * 16).min(240);
                            ft[idx] = 9; // Blau-Cyan Signal-Aether eines Artgenossen
                            if z.huelle_staerke > fremd_staerke {
                                fremd_staerke = z.huelle_staerke;
                                fremd_sender = z.huelle_sender;
                                fremd_vektor = z.huelle_vektor;
                            }
                        }
                    }
                }
            }
        }
        self.empfangenes_signal_von = fremd_sender;

        // 2. 16-Band Akustik / Aether-Spektrum (hoert eigene Schritte, Sporen & Vektorenhuelle der anderen)
        let mut akustik = [20_i32; 16];
        if fremd_staerke > 0 {
            let band = ((fremd_vektor as usize) % 6) + 6;
            akustik[band] = (120 + i32::from(fremd_staerke) * 8).min(250);
        }

        // 3. Wechselwirkung am aktuellen Koerperort (Spore fressen / Glut beruehren)
        let mut delta_score = 0;
        let mut delta_coins = 0;
        let mut delta_life = 0;
        let body_idx = self.y * WELT_B + self.x;
        match welt.zellen[body_idx].materie {
            Materie::Spore => {
                welt.zellen[body_idx].materie = Materie::Aether;
                welt.zellen[body_idx].energie = 0;
                self.sporen_gesammelt += 1;
                delta_score = 100;
                delta_coins = 1;
                akustik[13] = 245;
            }
            Materie::Glut => {
                welt.zellen[body_idx].materie = Materie::Aether;
                welt.zellen[body_idx].energie = 0;
                self.schmerz_treffer += 1;
                delta_life = -1;
                akustik.fill(0);
                akustik[15] = 240;
            }
            _ => {}
        }

        let paket = WeltSinnesPaket {
            x_pos: self.x as i32 * 8,
            x_screen: 80,
            y_fuss: self.y as i32 * 4,
            delta_x: (self.x as i32 - vorher_x) * 8,
            delta_y: self.vy,
            auf_boden: auf_b_vor,
            status_code: 2,
            time_left: 400,
            aktiver_klon: self.motorik.aktiver_klon,
            neugier: self.motorik.neugier,
            wut: self.motorik.wut,
            energie: self.motorik.energie,
            retina_k1_kanten: k1,
            retina_k2_bewegung: k2,
            retina_k3_salienz: k3,
            retina_k4_fovea: k4,
            retina_k4_farbton: ft,
            akustik_16: akustik,
        };

        // 4. Alle 6 Gehirnareale & Brainfuck-Bus takten
        let mut snap = self.thalamus.verarbeite_takt(&paket, self.letzter_impuls);
        let (echos, warnungen, verbrannte, ueberraschung) = self.hippocampus.erinnere_lage(&snap.gegenwart_key_1024, self.motorik.aktiver_klon);
        snap.echo_treffer = echos.first().cloned();
        self.letzter_treffer_zeile = echos.first().map(|e| e.zeile_nr);

        let anker = self.broca.anker_fuer_kolumnen(&snap.kolumnen);
        self.letzter_anker_u32 = areale::broca::gemeinsam::typen::packe_anker_u32(&anker);
        self.letzter_gedanke = anker.join("-");

        let _ = ueberraschung;
        let kb = self.motorik.klone.get(self.motorik.aktiver_klon).map(|k| k.botenstoffe).unwrap_or([100; 4]);
        let gaba = (100 - self.thalamus.stimmungs_nachklang / 3).clamp(50, 150);
        let basis_boten = [kb[0], kb[1], kb[2], kb[3], gaba];
        let mod_boten = self.pfc.verarbeite_30hz(paket.x_pos, self.motorik.letzte_maske, self.thalamus.stimmungs_nachklang, basis_boten);
        self.basalganglien.aktive_botenstoffe = mod_boten;
        self.broca.aktive_botenstoffe = mod_boten;

        let bus_slot = if !auf_b_vor || self.motorik.wut >= 4 { 1 } else if self.pfc.takte_ohne_fortschritt >= 18 { 3 } else { 0 };
        let bus_in = [
            (snap.situations_vertrauen.abs() as u8).min(15),
            (self.thalamus.stimmungs_nachklang.abs() / 8).min(15) as u8,
            (echos.len() as u8).min(15),
            if fremd_staerke > 0 { 5 } else { 1 },
            if self.pfc.aktiver_klon.is_some() { 4 } else { 1 },
            (self.motorik.neugier as u8).min(15),
        ];
        let bus_band = self.bus.takte_bus(&bus_in, bus_slot);
        self.motorik.neugier = (self.motorik.neugier + self.pfc.neugier_schub + i32::from(bus_band[BUS_MOTORIK] / 4)).clamp(1, 7);
        if bus_band[BUS_PFC] >= 4 { self.pfc.neugier_schub = (self.pfc.neugier_schub + 1).min(3); }

        self.motorik.pfc_plan_maske = self.pfc.aktiver_plan_maske();
        let maske = self.motorik.waehle_30hz(&snap, &self.letzter_gedanke, &echos, &warnungen, &verbrannte, false);
        self.letzte_aktion = maske_zu_code(maske);

        // 5. Physik-Bewegung in der Weltmatrix ausfuehren
        let schritt_x: i32 = if (maske & KANAL_VORN) != 0 {
            if (maske & KANAL_SPANNUNG) != 0 { 2 } else { 1 }
        } else if (maske & KANAL_ZURUECK) != 0 {
            -1
        } else {
            0
        };
        if schritt_x != 0 {
            let ziel_x = (self.x as i32 + schritt_x).rem_euclid(WELT_B as i32) as usize;
            if welt.zellen[self.y * WELT_B + ziel_x].materie != Materie::Substrat {
                self.x = ziel_x;
            }
        }
        if (maske & KANAL_OBEN) != 0 && self.auf_boden(welt) {
            self.vy = -3;
        }
        if self.vy < 0 {
            let ziel_y = self.y.saturating_sub(1);
            if ziel_y > 2 && welt.zellen[ziel_y * WELT_B + self.x].materie != Materie::Substrat {
                self.y = ziel_y;
            }
            self.vy += 1;
        } else if !self.auf_boden(welt) {
            let ziel_y = (self.y + 1).min(WELT_H - 2);
            if welt.zellen[ziel_y * WELT_B + self.x].materie != Materie::Substrat {
                self.y = ziel_y;
            }
        }
        if (maske & KANAL_UNTEN) != 0 && self.y + 2 < WELT_H {
            // Sanftes Durchgleiten durch duenne organische Boegen bei Ducken
            let unter_idx = (self.y + 1) * WELT_B + self.x;
            if welt.zellen[unter_idx].materie == Materie::Substrat && welt.zellen[unter_idx].dichte <= 10 && self.y < WELT_H - 7 {
                self.y += 1;
            }
        }

        // 6. Vitalwaechter & Lernen
        let tel = VitalTelemetrie {
            x_pos: self.x as i32 * 8,
            delta_life,
            delta_score,
            delta_coins,
            status_wechsel: 0,
            flag_get: false,
            y_fuss: self.y as i32 * 4,
            delta_x: schritt_x * 8,
            auf_boden: self.auf_boden(welt),
        };
        let (impuls, _tod, event) = self.basalganglien.bewerte_30hz(&tel, &snap, &self.letzter_gedanke, &self.letzte_aktion, self.letzter_treffer_zeile);
        self.letzter_impuls = impuls;
        if impuls != 0 {
            self.thalamus.verarbeite_wert_impuls(impuls);
            self.motorik.chemotaxis_impuls(impuls);
            self.broca.bewerte_gedanken(&anker, impuls);
            self.pfc.bewerte_plan_impuls(impuls, paket.x_pos);
            if impuls < 0 { self.bus.mutiere_bus(bus_slot, welt.takt); }
        }
        if let Some(ev) = event {
            match ev {
                BewertungsEvent::LernErfolg { ursprungs_key, zukunft_key, merksatz, aktion_wort, .. } => {
                    let _ = self.hippocampus.lerne_erfolg(&ursprungs_key, &zukunft_key, self.motorik.aktiver_klon, &merksatz, &aktion_wort);
                }
                BewertungsEvent::SchadenTadel { vorher_key, tod_key, aktion_wort, treffer_zeile } => {
                    let _ = self.hippocampus.lerne_schmerz(&vorher_key, &tod_key, self.motorik.aktiver_klon, &aktion_wort, treffer_zeile);
                }
                BewertungsEvent::ErinnerungBestaetigt { treffer_zeile } => {
                    let _ = self.hippocampus.delta_store.erhoehe_hits(treffer_zeile);
                }
            }
        }

        // 7. Eigene 32-Bit-Vektorenhuelle in die Welt abstrahlen!
        let staerke = if impuls > 0 { 14 } else if impuls < 0 { 15 } else { 9 };
        welt.strahle_vektorenhuelle(self.x, self.y, self.id, self.letzter_anker_u32, staerke, impuls > 0);
    }
}
