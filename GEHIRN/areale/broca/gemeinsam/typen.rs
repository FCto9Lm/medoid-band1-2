//! Gemeinsame Konstanten & Zustandsbild-Typen des Broca-Areals.

pub const KOLUMNEN_NAMEN: [&str; 4] = ["vision", "sound", "pace", "posture"];

/// Die 32 verifizierten Skelett-Anker: [Kolumne 0..4][Code 0..4][0=Sanft, 1=Akut]
pub const SKELETT_32: [[[&str; 2]; 4]; 4] = [
    [
        ["risk", "danger"],
        ["safe", "clear"],
        ["look", "focus"],
        ["near", "alert"],
    ],
    [
        ["noise", "alarm"],
        ["quiet", "still"],
        ["listen", "notice"],
        ["tone", "signal"],
    ],
    [
        ["block", "stop"],
        ["wait", "slow"],
        ["watch", "check"],
        ["move", "fast"],
    ],
    [
        ["careful", "warning"],
        ["calm", "caution"],
        ["curiosity", "ask"],
        ["act", "drive"],
    ],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZustandsBild {
    pub welt_slot: u8,
    pub tiefe_x: i32,
    pub hoehe_y: i32,
    pub schwung_dx: i32,
    pub koerper_form: u8,
    pub symbol_maske: u16,
}

impl ZustandsBild {
    pub fn gauss_aehnlichkeit_promille(&self, andere: &Self) -> i32 {
        if self.welt_slot != andere.welt_slot {
            return 0;
        }
        let g_tiefe = crate::chemie::gauss_mitte_promille((self.tiefe_x - andere.tiefe_x).abs(), 0, 180);
        let g_hoehe = crate::chemie::gauss_mitte_promille((self.hoehe_y - andere.hoehe_y).abs(), 0, 32);
        let g_schwung = crate::chemie::gauss_mitte_promille((self.schwung_dx - andere.schwung_dx).abs(), 0, 2);
        let sym_diff = (self.symbol_maske ^ andere.symbol_maske).count_ones() as i32;
        let g_sym = crate::chemie::gauss_mitte_promille(sym_diff, 0, 2);
        let form_bonus = if self.koerper_form == andere.koerper_form { 1000 } else { 700 };
        ((g_tiefe * 3 + g_hoehe * 2 + g_schwung * 2 + g_sym * 3 + form_bonus) / 11).clamp(0, 1000)
    }
}

/// Packt 4 Skelett-Anker (je 8 Bit: kol/code/akut) in ein einzelnes u32-Forth-Wort.
pub fn packe_anker_u32(anker: &[&str; 4]) -> u32 {
    let mut out = 0_u32;
    for (kol, &w) in anker.iter().enumerate() {
        for code in 0..4 {
            for akut in 0..2 {
                if SKELETT_32[kol][code][akut] == w {
                    let byte = ((kol as u32) << 4) | ((code as u32) << 1) | (akut as u32);
                    out |= byte << (kol * 8);
                }
            }
        }
    }
    out
}
