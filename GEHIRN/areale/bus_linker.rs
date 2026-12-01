//! Brainfuck-Areal-Linker: 8-Zellen-Turing-Band ueber den 6 Gehirn-Arealen (max_steps = 64).

/// Die 6 Areal-Indizes auf dem 8-Zellen-Brainfuck-Band (Zellen 6 & 7 = Arbeitsregister).
pub const BUS_THALAMUS: usize = 0;
pub const BUS_BASAL: usize = 1;
pub const BUS_HIPPO: usize = 2;
pub const BUS_BROCA: usize = 3;
pub const BUS_PFC: usize = 4;
pub const BUS_MOTORIK: usize = 5;

pub const STANDARD_BUS_PROGRAMME: [&str; 4] = [
    // 0: Normaler Vorwaerts-Fluss (Thalamus -> Hippo -> Broca -> PFC -> Motorik)
    ",[>+>+>>+<<<<-]",
    // 1: Gefahren-Reflex-Bypass (Thalamus direkt in Motorik & Basal-Alarm)
    ",[>+>>>>++<<<<<-]",
    // 2: Kopfkino-Fokus (Hippo & Broca staerken PFC, daempfen Motorik-Hektik)
    ">>,[>+>+>-<<<-]",
    // 3: Explorations-Schleife (PFC & Motorik hochschaukeln bei Stillstand)
    ">>>>+[>+<-]<.",
];

pub struct BrainfuckBusLinker {
    pub band: [u8; 8],
    pub programme: [String; 4],
    pub aktiver_slot: usize,
    pub letzter_ausgang: u8,
    pub genutzte_schritte: usize,
}

impl BrainfuckBusLinker {
    pub fn neu() -> Self {
        Self {
            band: [0; 8],
            programme: [
                STANDARD_BUS_PROGRAMME[0].to_string(),
                STANDARD_BUS_PROGRAMME[1].to_string(),
                STANDARD_BUS_PROGRAMME[2].to_string(),
                STANDARD_BUS_PROGRAMME[3].to_string(),
            ],
            aktiver_slot: 0,
            letzter_ausgang: 0,
            genutzte_schritte: 0,
        }
    }

    /// Fuehrt das aktive Brainfuck-Bus-Programm mit harter Schritt-Obergrenze (64) aus.
    pub fn takte_bus(&mut self, eingaenge: &[u8; 6], slot: usize) -> [u8; 8] {
        self.aktiver_slot = slot.min(3);
        for i in 0..6 {
            self.band[i] = eingaenge[i].min(15);
        }
        self.band[6] = 0;
        self.band[7] = 0;

        let code = self.programme[self.aktiver_slot].as_bytes();
        let mut pc = 0_usize;
        let mut ptr = 0_usize;
        let mut in_idx = 0_usize;
        let mut steps = 0_usize;

        while pc < code.len() && steps < 64 {
            steps += 1;
            match code[pc] {
                b'>' => ptr = (ptr + 1) & 7,
                b'<' => ptr = (ptr + 7) & 7,
                b'+' => self.band[ptr] = self.band[ptr].saturating_add(1).min(15),
                b'-' => self.band[ptr] = self.band[ptr].saturating_sub(1),
                b'.' => self.letzter_ausgang = self.band[ptr],
                b',' => {
                    self.band[ptr] = eingaenge.get(in_idx % 6).copied().unwrap_or(0).min(15);
                    in_idx += 1;
                }
                b'[' => {
                    if self.band[ptr] == 0 {
                        let mut tiefe = 1_usize;
                        while pc + 1 < code.len() && tiefe > 0 {
                            pc += 1;
                            if code[pc] == b'[' { tiefe += 1; }
                            else if code[pc] == b']' { tiefe -= 1; }
                        }
                    }
                }
                b']' => {
                    if self.band[ptr] != 0 {
                        let mut tiefe = 1_usize;
                        while pc > 0 && tiefe > 0 {
                            pc -= 1;
                            if code[pc] == b']' { tiefe += 1; }
                            else if code[pc] == b'[' { tiefe -= 1; }
                        }
                    }
                }
                _ => {}
            }
            pc += 1;
        }
        self.genutzte_schritte = steps;
        self.band
    }

    /// Mutiert ein Brainfuck-Bus-Programm garantiert klammer-balanciert.
    pub fn mutiere_bus(&mut self, slot: usize, seed: u64) {
        let s = slot.min(3);
        let ops = [b'>', b'<', b'+', b'-', b'.'];
        let mut bytes: Vec<u8> = self.programme[s].bytes().collect();
        let pos_kandidaten: Vec<usize> = bytes
            .iter()
            .enumerate()
            .filter(|&(_, &b)| b != b'[' && b != b']')
            .map(|(i, _)| i)
            .collect();
        if let Some(&idx) = pos_kandidaten.get((seed as usize) % pos_kandidaten.len().max(1)) {
            bytes[idx] = ops[((seed / 11) as usize) % ops.len()];
            if let Ok(neu) = String::from_utf8(bytes) {
                self.programme[s] = neu;
            }
        }
    }

    pub fn telemetrie(&self) -> String {
        format!(
            "BUS#{}[{}|s={}|b={},{},{},{},{},{}]",
            self.aktiver_slot + 1,
            self.programme[self.aktiver_slot],
            self.genutzte_schritte,
            self.band[0], self.band[1], self.band[2], self.band[3], self.band[4], self.band[5]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brainfuck_bus_linkt_areale_und_bricht_bei_endlosschleife_ab() {
        let mut bus = BrainfuckBusLinker::neu();
        let out = bus.takte_bus(&[3, 0, 0, 0, 0, 0], 0);
        assert_eq!(out[BUS_BASAL], 3);
        assert_eq!(out[BUS_HIPPO], 3);
        assert_eq!(out[BUS_PFC], 3);

        // Endlosschleifen-Sicherheit pruefen (max_steps = 64)
        bus.programme[0] = "+[]".to_string();
        let _ = bus.takte_bus(&[1, 0, 0, 0, 0, 0], 0);
        assert_eq!(bus.genutzte_schritte, 64);
    }
}
