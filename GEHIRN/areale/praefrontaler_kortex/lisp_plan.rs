//! Medoid-Lisp (S-Expressions) fuer bedingte Handlungsbaeume im Praefrontalen Kortex.

use nca_core::Zustand2Bit;
use crate::sinne_thalamus::LatestSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atom {
    Front,
    Pit,
    Enemy,
    BoxOben,
    Ground,
    Stop,
    Lauf,
    Zurueck,
    Sprung,
    Ducken,
    Sprint,
}

impl Atom {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Front => "FRONT?", Self::Pit => "PIT?", Self::Enemy => "ENEMY?",
            Self::BoxOben => "BOX?", Self::Ground => "GND?", Self::Stop => "STOP",
            Self::Lauf => "LAUF", Self::Zurueck => "ZURUECK", Self::Sprung => "SPRUNG",
            Self::Ducken => "DUCKEN", Self::Sprint => "SPRINT",
        }
    }

    pub fn aus_symbol(s: &str) -> Option<Self> {
        match s.trim() {
            "FRONT?" => Some(Self::Front), "PIT?" => Some(Self::Pit), "ENEMY?" => Some(Self::Enemy),
            "BOX?" => Some(Self::BoxOben), "GND?" => Some(Self::Ground), "STOP" => Some(Self::Stop),
            "LAUF" => Some(Self::Lauf), "ZURUECK" => Some(Self::Zurueck), "SPRUNG" => Some(Self::Sprung),
            "DUCKEN" => Some(Self::Ducken), "SPRINT" => Some(Self::Sprint),
            _ => None,
        }
    }

    pub fn als_maske(self) -> u8 {
        match self {
            Self::Lauf => 0x01, Self::Zurueck => 0x02, Self::Sprung => 0x04,
            Self::Ducken => 0x08, Self::Sprint => 0x11, _ => 0x00,
        }
    }

    pub fn ist_wahr(self, snap: &LatestSnapshot) -> bool {
        match self {
            Self::Front => snap.sektoren.vorderraum != Zustand2Bit::Ruhig,
            Self::Pit => snap.sektoren.fuss_vorne != Zustand2Bit::Ruhig,
            Self::Enemy => snap.sektoren.fuss_gegner != Zustand2Bit::Ruhig,
            Self::BoxOben => snap.sektoren.kopf_oben != Zustand2Bit::Ruhig,
            Self::Ground => snap.auf_boden,
            _ => self.als_maske() != 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SExpr {
    Sym(Atom),
    If(Box<SExpr>, Box<SExpr>, Box<SExpr>),
    Seq(Vec<SExpr>),
    Par(Box<SExpr>, Box<SExpr>),
    Not(Box<SExpr>),
}

impl SExpr {
    pub fn aus_funktions_array(f: &[u8; 3], n: usize) -> Self {
        let mut liste = Vec::with_capacity(n.clamp(1, 3));
        for &m in f.iter().take(n.clamp(1, 3)) {
            let expr = match m & 0x1F {
                0x00 => SExpr::Sym(Atom::Stop),
                0x01 => SExpr::Sym(Atom::Lauf),
                0x02 => SExpr::Sym(Atom::Zurueck),
                0x04 => SExpr::Sym(Atom::Sprung),
                0x05 => SExpr::Par(Box::new(SExpr::Sym(Atom::Lauf)), Box::new(SExpr::Sym(Atom::Sprung))),
                0x06 => SExpr::Par(Box::new(SExpr::Sym(Atom::Zurueck)), Box::new(SExpr::Sym(Atom::Sprung))),
                0x08 => SExpr::Sym(Atom::Ducken),
                0x11 => SExpr::Sym(Atom::Sprint),
                0x15 => SExpr::Par(Box::new(SExpr::Sym(Atom::Sprint)), Box::new(SExpr::Sym(Atom::Sprung))),
                _ => SExpr::Sym(Atom::Lauf),
            };
            liste.push(expr);
        }
        if liste.len() == 1 { liste.pop().unwrap() } else { SExpr::Seq(liste) }
    }

    pub fn eval_wahr(&self, snap: &LatestSnapshot) -> bool {
        match self {
            Self::Sym(a) => a.ist_wahr(snap),
            Self::Not(x) => !x.eval_wahr(snap),
            Self::If(c, t, e) => if c.eval_wahr(snap) { t.eval_wahr(snap) } else { e.eval_wahr(snap) },
            Self::Seq(xs) => xs.first().map_or(false, |x| x.eval_wahr(snap)),
            Self::Par(a, b) => a.eval_wahr(snap) || b.eval_wahr(snap),
        }
    }

    pub fn eval_maske(&self, snap: &LatestSnapshot, schritt: usize) -> u8 {
        match self {
            Self::Sym(a) => a.als_maske(),
            Self::Not(_) => 0x00,
            Self::If(c, t, e) => if c.eval_wahr(snap) { t.eval_maske(snap, schritt) } else { e.eval_maske(snap, schritt) },
            Self::Seq(xs) => xs.get(schritt.min(xs.len().saturating_sub(1))).map_or(0x00, |x| x.eval_maske(snap, 0)),
            Self::Par(a, b) => {
                let mut m = a.eval_maske(snap, schritt) | b.eval_maske(snap, schritt);
                if (m & 0x03) == 0x03 { m &= !0x02; }
                m
            }
        }
    }

    pub fn to_lisp(&self) -> String {
        match self {
            Self::Sym(a) => a.symbol().to_string(),
            Self::Not(x) => format!("(NOT {})", x.to_lisp()),
            Self::If(c, t, e) => format!("(IF {} {} {})", c.to_lisp(), t.to_lisp(), e.to_lisp()),
            Self::Par(a, b) => format!("(PAR {} {})", a.to_lisp(), b.to_lisp()),
            Self::Seq(xs) => format!("(SEQ {})", xs.iter().map(|x| x.to_lisp()).collect::<Vec<_>>().join(" ")),
        }
    }

    pub fn mutiere_baum(&self, seed: u64) -> Self {
        let sensoren = [Atom::Front, Atom::Pit, Atom::Enemy, Atom::BoxOben];
        let aktionen = [Atom::Lauf, Atom::Sprint, Atom::Sprung, Atom::Ducken, Atom::Zurueck];
        let s = SExpr::Sym(sensoren[(seed as usize) % sensoren.len()]);
        let a = SExpr::Sym(aktionen[((seed / 7) as usize) % aktionen.len()]);
        match seed % 3 {
            0 => SExpr::If(Box::new(s), Box::new(SExpr::Par(Box::new(a), Box::new(SExpr::Sym(Atom::Sprung)))), Box::new(self.clone())),
            1 => SExpr::Seq(vec![self.clone(), a]),
            _ => match self {
                Self::If(_, t, _) => (**t).clone(),
                Self::Seq(xs) if xs.len() > 1 => xs.first().unwrap().clone(),
                _ => SExpr::Par(Box::new(self.clone()), Box::new(a)),
            },
        }
    }
}
