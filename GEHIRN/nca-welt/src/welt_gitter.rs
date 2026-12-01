//! Lebende 2D-NCA-Oekologie (256 x 64 Zellen) mit 3 Elementar-Kraeften & 32-Bit Vektorenhuelle.

pub const WELT_B: usize = 256;
pub const WELT_H: usize = 64;
pub const WELT_ZELLEN: usize = WELT_B * WELT_H;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Materie {
    Aether = 0,   // Leerer Raum / Signal-Traeger
    Substrat = 1, // Fester Fels / Boden / organische Boegen
    Spore = 2,    // Goldene Energie-Spore (Nahrung)
    Glut = 3,     // Rote wandernde Energie-Entladung (Gefahr)
}

#[derive(Clone, Copy)]
pub struct WeltZelle {
    pub materie: Materie,
    pub dichte: u8,         // 0..15 (Kohaesion & Trampelpfad-Verdichtung)
    pub energie: u8,        // 0..15 (Licht / Naehrstoff)
    pub huelle_vektor: u32, // 32-Bit Vektorenhuelle der Organismen
    pub huelle_staerke: u8, // 0..15 Abklingendes Signal-Feld
    pub huelle_sender: u8,  // 0=keiner, 1=Alpha, 2=Beta, 3=Gamma
}

impl WeltZelle {
    pub const fn leer() -> Self {
        Self {
            materie: Materie::Aether,
            dichte: 0,
            energie: 0,
            huelle_vektor: 0,
            huelle_staerke: 0,
            huelle_sender: 0,
        }
    }
}

pub struct NcaOekologie {
    pub zellen: Vec<WeltZelle>,
    pub vorher_energie: Vec<u8>,
    pub takt: u64,
    seed: u64,
}

impl NcaOekologie {
    pub fn neu(seed: u64) -> Self {
        let mut w = Self {
            zellen: vec![WeltZelle::leer(); WELT_ZELLEN],
            vorher_energie: vec![0; WELT_ZELLEN],
            takt: 0,
            seed: seed.max(1),
        };
        w.urknall_und_entstehung();
        w
    }

    fn next_rand(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    /// 80-Takte-Urknall: Aus Rausch-Keimen wachsen durch Kohaesion & Licht organische Boegen, Inseln & Sporen.
    pub fn urknall_und_entstehung(&mut self) {
        for y in 0..WELT_H {
            for x in 0..WELT_B {
                let idx = y * WELT_B + x;
                let r = self.next_rand() % 100;
                // Unten dichter Grund, in der Mitte schwebende Keime fuer organische Boegen
                let ist_grund = y >= WELT_H - 5 && !(x % 37 >= 16 && x % 37 <= 20);
                let ist_keim = y >= 22 && y <= WELT_H - 12 && r < 34;
                if ist_grund || ist_keim {
                    self.zellen[idx].materie = Materie::Substrat;
                    self.zellen[idx].dichte = if ist_grund { 15 } else { 8 };
                }
            }
        }
        // 60 Takte Kohaesions-Glaettung (bildet schwebende Bruecken-Boegen & Hoehlen)
        for _ in 0..60 {
            let alt = self.zellen.clone();
            for y in 4..(WELT_H - 4) {
                for x in 0..WELT_B {
                    let mut n_sub = 0_u8;
                    let mut h_spanne = 0_u8;
                    for dy in -1_i32..=1 {
                        for dx in -1_i32..=1 {
                            if dy == 0 && dx == 0 { continue; }
                            let nx = (x as i32 + dx).rem_euclid(WELT_B as i32) as usize;
                            let ny = (y as i32 + dy) as usize;
                            if alt[ny * WELT_B + nx].materie == Materie::Substrat {
                                n_sub += 1;
                                if dy == 0 { h_spanne += 1; }
                            }
                        }
                    }
                    let idx = y * WELT_B + x;
                    // Horizontale Bruecken-Kohaesion (h_spanne == 2) haelt schlanke Boegen zusammen
                    let bruecken_zug = h_spanne == 2 && (y % 11 == 0) && y >= 24 && y <= WELT_H - 12;
                    if n_sub >= 5 || bruecken_zug {
                        self.zellen[idx].materie = Materie::Substrat;
                        self.zellen[idx].dichte = 10;
                    } else if n_sub <= 3 {
                        self.zellen[idx].materie = Materie::Aether;
                        self.zellen[idx].dichte = 0;
                    }
                }
            }
        }
        // 20 Takte Stoffwechsel (Sporen & vereinzelte Glut-Keime)
        for _ in 0..20 {
            self.takte_physik();
        }
    }

    /// Ein Takt der 3 Elementar-Kraefte (Stoffwechsel, Glut-Wanderung & Vektorenhuellen-Diffusion).
    pub fn takte_physik(&mut self) {
        self.takt = self.takt.saturating_add(1);
        for i in 0..WELT_ZELLEN {
            self.vorher_energie[i] = self.zellen[i].energie
                + match self.zellen[i].materie {
                    Materie::Substrat => 4,
                    Materie::Spore => 12,
                    Materie::Glut => 15,
                    Materie::Aether => self.zellen[i].huelle_staerke,
                };
        }

        let alt = self.zellen.clone();
        for y in 2..(WELT_H - 1) {
            for x in 0..WELT_B {
                let idx = y * WELT_B + x;
                let z = alt[idx];

                // 1) Vektorenhuelle diffundiert in Nachbarzellen und klingt sanft ab
                let mut max_h = z.huelle_staerke.saturating_sub(1);
                let mut best_vec = z.huelle_vektor;
                let mut best_snd = z.huelle_sender;
                for (dx, dy) in [(-1_i32, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = (x as i32 + dx).rem_euclid(WELT_B as i32) as usize;
                    let ny = (y as i32 + dy) as usize;
                    let nz = alt[ny * WELT_B + nx];
                    if nz.huelle_staerke > max_h + 1 {
                        max_h = nz.huelle_staerke - 1;
                        best_vec = nz.huelle_vektor;
                        best_snd = nz.huelle_sender;
                    }
                }
                self.zellen[idx].huelle_staerke = max_h;
                self.zellen[idx].huelle_vektor = if max_h > 0 { best_vec } else { 0 };
                self.zellen[idx].huelle_sender = if max_h > 0 { best_snd } else { 0 };

                // 2) Stoffwechsel: Auf Substrat keimen goldene Energie-Sporen nach
                let unter = alt[(y + 1) * WELT_B + x];
                if z.materie == Materie::Aether && unter.materie == Materie::Substrat {
                    let r = self.next_rand() % 1000;
                    if r < 3 {
                        self.zellen[idx].materie = Materie::Spore;
                        self.zellen[idx].energie = 14;
                    } else if r == 4 && y >= 12 {
                        self.zellen[idx].materie = Materie::Glut;
                        self.zellen[idx].energie = 15;
                    }
                }
            }
        }

        // 3) Wandernde Glut-Zellen (kriechen auf Substrat entlang)
        if self.takt % 3 == 0 {
            let snap = self.zellen.clone();
            for y in 2..(WELT_H - 2) {
                for x in 0..WELT_B {
                    let idx = y * WELT_B + x;
                    if snap[idx].materie == Materie::Glut {
                        let dir: i32 = if ((x as u64 + self.takt / 32) & 1) == 0 { 1 } else { -1 };
                        let nx = (x as i32 + dir).rem_euclid(WELT_B as i32) as usize;
                        let ziel = y * WELT_B + nx;
                        let boden_neu = (y + 1) * WELT_B + nx;
                        if snap[ziel].materie == Materie::Aether && snap[boden_neu].materie == Materie::Substrat {
                            self.zellen[idx].materie = Materie::Aether;
                            self.zellen[idx].energie = 0;
                            self.zellen[ziel].materie = Materie::Glut;
                            self.zellen[ziel].energie = 15;
                        }
                    }
                }
            }
        }
    }

    /// Ein Organismus strahlt seine 32-Bit-Vektorenhuelle in die Umgebung ab & verdichtet Trampelpfade.
    pub fn strahle_vektorenhuelle(&mut self, cx: usize, cy: usize, sender_id: u8, vektor: u32, staerke: u8, war_erfolg: bool) {
        let rad = 8_i32;
        for dy in -rad..=rad {
            let ny = cy as i32 + dy;
            if ny < 1 || ny >= (WELT_H as i32 - 1) { continue; }
            for dx in -rad..=rad {
                let dist = dx.abs() + dy.abs();
                if dist > rad { continue; }
                let nx = (cx as i32 + dx).rem_euclid(WELT_B as i32) as usize;
                let idx = (ny as usize) * WELT_B + nx;
                let s = staerke.saturating_sub(dist as u8);
                if s >= self.zellen[idx].huelle_staerke {
                    self.zellen[idx].huelle_staerke = s;
                    self.zellen[idx].huelle_vektor = vektor;
                    self.zellen[idx].huelle_sender = sender_id;
                }
            }
        }
        // Trampelpfad-Effekt: Haeufiger Erfolg verdichtet Substrat unter den Fuessen
        if war_erfolg && cy + 1 < WELT_H {
            let fuss_idx = (cy + 1) * WELT_B + (cx % WELT_B);
            if self.zellen[fuss_idx].materie == Materie::Substrat {
                self.zellen[fuss_idx].dichte = self.zellen[fuss_idx].dichte.saturating_add(1).min(15);
            }
        }
    }
}
