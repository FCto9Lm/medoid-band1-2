//! Konzept-Ankerwahl, Symbol-Erkennung & Botenstoff-Modulation in Broca.

use nca_core::Zustand2Bit;
use crate::sinne_thalamus::{FoveaSektoren, KolumnenZustand};
use super::gemeinsam::typen::SKELETT_32;
use super::hebbian::HebbianLexikon;

pub fn waehle_anker(
    kolumnen: &[KolumnenZustand; 4],
    aktive_botenstoffe: &[i32; 5],
    welt_lexikon: &HebbianLexikon,
    hebbian: &HebbianLexikon,
) -> [&'static str; 4] {
    let d_bot = aktive_botenstoffe.first().copied().unwrap_or(100);
    let a_bot = aktive_botenstoffe.get(1).copied().unwrap_or(100);
    let n_bot = aktive_botenstoffe.get(2).copied().unwrap_or(100);
    let s_bot = aktive_botenstoffe.get(3).copied().unwrap_or(100);
    let g_bot = aktive_botenstoffe.get(4).copied().unwrap_or(100);
    let erregt = a_bot >= 115 || n_bot >= 120;
    let gedaempft = s_bot >= 115 || g_bot >= 115;
    let abruf_scharf = d_bot >= 110 || n_bot >= 110;

    let mut out = [""; 4];
    for i in 0..4 {
        let code_idx = (kolumnen[i].code as usize).min(3);
        let sanft_wort = SKELETT_32[i][code_idx][0];
        let akut_wort = SKELETT_32[i][code_idx][1];
        let ev_sanft = welt_lexikon.woerter.get(sanft_wort).or_else(|| hebbian.woerter.get(sanft_wort)).map(|e| e.evidence).unwrap_or(0);
        let ev_akut = welt_lexikon.woerter.get(akut_wort).or_else(|| hebbian.woerter.get(akut_wort)).map(|e| e.evidence).unwrap_or(0);
        let mut akut = if kolumnen[i].ist_akut { !(gedaempft && !erregt && code_idx != 0) } else { erregt && !gedaempft && code_idx != 1 };
        let g_akut = crate::chemie::gauss_mitte_promille(ev_akut, 21, 14);
        let g_sanft = crate::chemie::gauss_mitte_promille(ev_sanft, 21, 14);
        if abruf_scharf {
            if g_akut >= g_sanft + 180 { akut = true; } else if g_sanft >= g_akut + 180 { akut = false; }
        }
        let verbrannt_akut = crate::chemie::gauss_mitte_promille(ev_akut, -21, 12);
        let verbrannt_sanft = crate::chemie::gauss_mitte_promille(ev_sanft, -21, 12);
        if akut && verbrannt_akut >= 450 && g_sanft > g_akut { akut = false; } else if !akut && verbrannt_sanft >= 450 && g_akut > g_sanft { akut = true; }
        out[i] = SKELETT_32[i][code_idx][usize::from(akut)];
    }
    out
}

pub fn erkenne_symbol(sektoren: &FoveaSektoren, orts_hinweis: (i32, i32, i32)) -> &'static str {
    let (_gefahr, segen, _wand) = orts_hinweis;
    if sektoren.fuss_gegner == Zustand2Bit::Alarm { "enemy" }
    else if sektoren.fuss_vorne == Zustand2Bit::Alarm { "pit" }
    else if sektoren.kopf_oben != Zustand2Bit::Ruhig { if segen >= 2 { "box" } else { "ceiling" } }
    else if sektoren.vorderraum != Zustand2Bit::Ruhig { "pipe" }
    else if sektoren.fuss_gegner != Zustand2Bit::Ruhig { "enemy" }
    else if segen >= 3 { "coin" }
    else { "clear" }
}
