//! Bewertete Weg-Eintraege pro Kartenabschnitt (Level, Sektor).

#[derive(Debug, Clone, Copy)]
pub struct OrtsWegEintrag {
    pub klon_idx: usize,
    pub co_klon_idx: Option<usize>,
    pub beste_takte: u16,
    pub best_dx: i32,
    pub erfolge: u32,
    pub tadel: u32,
}

impl OrtsWegEintrag {
    pub fn zuverlaessigkeit_1k(&self) -> u64 {
        let ges = u64::from(self.erfolge + self.tadel).max(1);
        (u64::from(self.erfolge) * 1000) / ges
    }

    pub fn guete_score(&self) -> i64 {
        let q = self.zuverlaessigkeit_1k() as i64;
        let tempo = 40_i64 - i64::from(self.beste_takte).min(35);
        q * 10 + i64::from(self.best_dx).clamp(0, 160) * 8 + tempo * 12
    }
}
