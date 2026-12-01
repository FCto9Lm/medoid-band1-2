//! 8-Byte Forth-Stack-VM (u64 = 16x 4-Bit-Opcodes) fuer schnelle Motorik- & Reflex-Klone.

use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::kammer_io::{KANAL_OBEN, KANAL_SPANNUNG, KANAL_UNTEN, KANAL_VORN, KANAL_ZURUECK};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Op4 {
    Nop = 0x0,
    SenseFront = 0x1,
    SensePit = 0x2,
    SenseEnemy = 0x3,
    SenseGround = 0x4,
    Dup = 0x5,
    GtZero = 0x6,
    And = 0x7,
    Not = 0x8,
    IfVorn = 0x9,
    IfSprung = 0xA,
    IfSprint = 0xB,
    IfDuck = 0xC,
    IfZurueck = 0xD,
    ClearMask = 0xE,
    Halt = 0xF,
}

impl Op4 {
    pub fn aus_nibble(n: u8) -> Self {
        match n & 0x0F {
            0x1 => Self::SenseFront, 0x2 => Self::SensePit, 0x3 => Self::SenseEnemy,
            0x4 => Self::SenseGround, 0x5 => Self::Dup, 0x6 => Self::GtZero,
            0x7 => Self::And, 0x8 => Self::Not, 0x9 => Self::IfVorn,
            0xA => Self::IfSprung, 0xB => Self::IfSprint, 0xC => Self::IfDuck,
            0xD => Self::IfZurueck, 0xE => Self::ClearMask, 0xF => Self::Halt,
            _ => Self::Nop,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Nop => "NOP", Self::SenseFront => "FRONT?", Self::SensePit => "PIT?",
            Self::SenseEnemy => "ENEMY?", Self::SenseGround => "GND?", Self::Dup => "DUP",
            Self::GtZero => ">0", Self::And => "AND", Self::Not => "NOT",
            Self::IfVorn => "?VORN", Self::IfSprung => "?SPRG", Self::IfSprint => "?SPRT",
            Self::IfDuck => "?DUCK", Self::IfZurueck => "?ZUR", Self::ClearMask => "CLR",
            Self::Halt => "HALT",
        }
    }
}

/// Packt bis zu 16 Forth-Woerter in ein einzelnes 8-Byte u64.
pub const fn packe_programm(ops: &[Op4]) -> u64 {
    let mut code = 0_u64;
    let mut i = 0;
    while i < ops.len() && i < 16 {
        code |= (ops[i] as u64) << (i * 4);
        i += 1;
    }
    code
}

/// Fuehrt ein 8-Byte Forth-Programm auf einem 8-Elemente Register-Stack aus.
pub fn fuehre_aus(programm: u64, snap: &LatestSnapshot) -> u8 {
    let mut stack = [0_i32; 8];
    let mut sp = 0_usize;
    let mut maske = 0_u8;

    let push = |st: &mut [i32; 8], ptr: &mut usize, v: i32| {
        if *ptr < 8 { st[*ptr] = v; *ptr += 1; }
    };
    let pop = |st: &mut [i32; 8], ptr: &mut usize| -> i32 {
        if *ptr > 0 { *ptr -= 1; st[*ptr] } else { 0 }
    };

    for pc in 0..16 {
        let op = Op4::aus_nibble(((programm >> (pc * 4)) & 0x0F) as u8);
        match op {
            Op4::Nop => {}
            Op4::SenseFront => push(&mut stack, &mut sp, snap.sektoren.vorderraum as i32),
            Op4::SensePit => push(&mut stack, &mut sp, snap.sektoren.fuss_vorne as i32),
            Op4::SenseEnemy => push(&mut stack, &mut sp, snap.sektoren.fuss_gegner as i32),
            Op4::SenseGround => push(&mut stack, &mut sp, i32::from(snap.auf_boden)),
            Op4::Dup => {
                let v = if sp > 0 { stack[sp - 1] } else { 0 };
                push(&mut stack, &mut sp, v);
            }
            Op4::GtZero => { let a = pop(&mut stack, &mut sp); push(&mut stack, &mut sp, i32::from(a > 0)); }
            Op4::And => {
                let b = pop(&mut stack, &mut sp);
                let a = pop(&mut stack, &mut sp);
                push(&mut stack, &mut sp, i32::from(a != 0 && b != 0));
            }
            Op4::Not => { let a = pop(&mut stack, &mut sp); push(&mut stack, &mut sp, i32::from(a == 0)); }
            Op4::IfVorn => if pop(&mut stack, &mut sp) != 0 { maske |= KANAL_VORN; },
            Op4::IfSprung => if pop(&mut stack, &mut sp) != 0 { maske |= KANAL_OBEN; },
            Op4::IfSprint => if pop(&mut stack, &mut sp) != 0 { maske |= KANAL_SPANNUNG; },
            Op4::IfDuck => if pop(&mut stack, &mut sp) != 0 { maske |= KANAL_UNTEN; },
            Op4::IfZurueck => if pop(&mut stack, &mut sp) != 0 { maske |= KANAL_ZURUECK; },
            Op4::ClearMask => maske = 0,
            Op4::Halt => break,
        }
    }
    maske
}

/// Mutiert genau ein 4-Bit-Nibble des 8-Byte-Programms deterministisch.
pub fn mutiere_nibble(programm: u64, seed: u64) -> u64 {
    let slot = (seed % 15) as u64; // Slot 15 bleibt frei fuer HALT
    let neu_op = ((seed / 17) & 0x0F) as u64;
    (programm & !(0x0F_u64 << (slot * 4))) | (neu_op << (slot * 4))
}

pub fn disassembliere(programm: u64) -> String {
    let mut w = Vec::new();
    for pc in 0..16 {
        let op = Op4::aus_nibble(((programm >> (pc * 4)) & 0x0F) as u8);
        if op == Op4::Nop { continue; }
        w.push(op.name());
        if op == Op4::Halt { break; }
    }
    if w.is_empty() { "NOP".to_string() } else { w.join(" ") }
}
