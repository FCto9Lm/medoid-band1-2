//! Zentrale Forth-Persistenz fuer alle 6 Gehirn-Areale.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use nca_core::NcaRaum;
use crate::forth_io::{ForthPacker, ForthReader};

use crate::basalganglien::gemeinsam::klon_kammer::BasalKlonRaum;
use crate::broca::hebbian::HebbianLexikon;
use crate::hippocampus::gemeinsam::typen::{HippoBankKlon, OrtsZelle};
use crate::motorischer_kortex::gemeinsam::klon_pool::MotorRaumKlon;
use crate::praefrontaler_kortex::gemeinsam::funktions_klon::{GRUNDFUNKTIONEN, PfcFunktionsKlon, baue_basis_klone};
use crate::praefrontaler_kortex::gemeinsam::orts_gedaechtnis::OrtsWegEintrag;
use crate::sinne_thalamus::gemeinsam::typen::ThalamusWeltKlon;

// --- 1. MOTORISCHER KORTEX ---
pub fn speichere_motor_datei(pfad: &Path, basis_bilanz: &[i32; 5], klone: &[MotorRaumKlon]) -> std::io::Result<()> {
    let mut p = ForthPacker::neu();
    p.key("basis").i32_slice(basis_bilanz).nl();
    for k in klone {
        p.key("klon").hex64_slice(&k.signatur_256)
            .pipe().i32_slice(&k.kanal_bilanz)
            .pipe().u32_val(k.nutzungen)
            .pipe().i32_slice(&k.botenstoffe)
            .pipe().u32_val(k.erfolge)
            .pipe().u32_slice(&k.sicht_affinitaet)
            .pipe().hex64_slice(&[k.forth_prog])
            .nl();
    }
    p.commit_atomar(pfad)
}

pub fn lade_motor_datei(pfad: &Path, basis_bilanz: &mut [i32; 5], klone: &mut Vec<MotorRaumKlon>) -> usize {
    let Ok(inhalt) = fs::read_to_string(pfad) else { return 0; };
    klone.clear();
    for z in inhalt.lines() {
        if let Some(rest) = z.strip_prefix("basis=") {
            let v = ForthReader::neu(rest).next_i32_vec();
            if v.len() == 5 {
                for i in 0..5 { basis_bilanz[i] = v[i].clamp(-8, 16); }
            }
        } else if let Some(rest) = z.strip_prefix("klon=") {
            let mut r = ForthReader::neu(rest);
            let sig_w = r.next_hex64_vec();
            let b_vals = r.next_i32_vec();
            let nutz = r.next_u32(1);
            let bot_v = r.next_i32_vec();
            let erf = r.next_u32(0);
            let vis_v = r.next_u32_vec();
            let prog_v = r.next_hex64_vec();
            if sig_w.len() == 4 && b_vals.len() == 5 {
                let sig = [sig_w[0], sig_w[1], sig_w[2], sig_w[3]];
                let bil = [
                    b_vals[0].clamp(-8, 16), b_vals[1].clamp(-8, 16), b_vals[2].clamp(-8, 16),
                    b_vals[3].clamp(-8, 16), b_vals[4].clamp(-8, 16),
                ];
                let boten = if bot_v.len() == 4 {
                    [bot_v[0].clamp(25, 185), bot_v[1].clamp(25, 185), bot_v[2].clamp(25, 185), bot_v[3].clamp(25, 185)]
                } else { [100; 4] };
                let mut klon = MotorRaumKlon::neu(sig, bil, boten);
                klon.nutzungen = nutz.max(1);
                klon.erfolge = erf;
                if vis_v.len() == 4 {
                    klon.sicht_affinitaet = [vis_v[0], vis_v[1], vis_v[2], vis_v[3]];
                }
                if let Some(&fp) = prog_v.first() { klon.forth_prog = fp; }
                klone.push(klon);
            }
        }
    }
    klone.len()
}

// --- 2. PRAEFRONTALER KORTEX ---
pub fn speichere_pfc_datei(
    pfad: &Path, klone: &[PfcFunktionsKlon], aktiver_klon: Option<usize>, ko_klon: Option<usize>,
    orts_wege: &HashMap<(usize, i32), OrtsWegEintrag>,
) -> std::io::Result<()> {
    let mut p = ForthPacker::neu();
    for (i, k) in klone.iter().enumerate() {
        let n = k.anzahl_funktionen.clamp(1, 3);
        let f_s = (0..n).map(|s| format!("0x{:02X}", k.funktionen[s])).collect::<Vec<_>>().join(",");
        let d_s = (0..n).map(|s| k.dauer_takte[s].to_string()).collect::<Vec<_>>().join(",");
        let rolle = if aktiver_klon == Some(i) { "AKTIV" } else if ko_klon == Some(i) { "KOMBI" } else { "BEREIT" };
        p.key("pfc_klon").usize_val(i + 1)
            .pipe().str_val(&k.beschreibung())
            .pipe().str_val(&f_s)
            .pipe().str_val(&d_s)
            .pipe().u32_val(k.nutzungen)
            .pipe().u32_val(k.erfolge)
            .pipe().u32_val(k.tadel)
            .pipe().str_val(rolle)
            .pipe().str_val(&k.lisp_baum.to_lisp())
            .nl();
    }
    for ((lvl, sek), e) in orts_wege {
        let co_s = e.co_klon_idx.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string());
        p.key("orts_weg").usize_val(*lvl).i32_val(*sek)
            .pipe().usize_val(e.klon_idx)
            .pipe().str_val(&co_s)
            .pipe().u32_val(u32::from(e.beste_takte))
            .pipe().i32_val(e.best_dx)
            .pipe().u32_val(e.erfolge)
            .pipe().u32_val(e.tadel)
            .nl();
    }
    p.commit_atomar(pfad)
}

pub fn lade_pfc_datei(pfad: &Path, klone: &mut Vec<PfcFunktionsKlon>, orts_wege: &mut HashMap<(usize, i32), OrtsWegEintrag>) -> usize {
    let Ok(inhalt) = fs::read_to_string(pfad) else { return 0; };
    let mut geladen = Vec::new();
    for z in inhalt.lines() {
        if let Some(rest) = z.strip_prefix("orts_weg=") {
            let mut r = ForthReader::neu(rest);
            let k_v = r.next_i32_vec();
            let k_idx = r.next_usize(usize::MAX);
            let co_s = r.next_pipe();
            let takte = r.next_u32(8).min(u32::from(u16::MAX)) as u16;
            let dx = r.next_i32_vec().first().copied().unwrap_or(32);
            let erf = r.next_u32(1);
            let tad = r.next_u32(0);
            if k_v.len() == 2 && k_idx != usize::MAX {
                orts_wege.insert((k_v[0].max(0) as usize, k_v[1]), OrtsWegEintrag {
                    klon_idx: k_idx, co_klon_idx: co_s.parse().ok(), beste_takte: takte, best_dx: dx, erfolge: erf, tadel: tad,
                });
            }
        } else if let Some(rest) = z.strip_prefix("pfc_klon=") {
            let mut r = ForthReader::neu(rest);
            let _id = r.next_pipe();
            let _desc = r.next_pipe();
            let f_vals: Vec<u8> = r.next_pipe().split(',')
                .filter_map(|x| u8::from_str_radix(x.trim().trim_start_matches("0x"), 16).ok()).collect();
            let _d_str = r.next_pipe();
            let nutz = r.next_u32(0);
            let erf = r.next_u32(0);
            let tad = r.next_u32(0);
            if let Some(&f0) = f_vals.first() {
                let mut k = PfcFunktionsKlon::neu(f0, 5);
                k.anzahl_funktionen = f_vals.len().clamp(1, 3);
                for s in 0..k.anzahl_funktionen { k.funktionen[s] = f_vals.get(s).copied().unwrap_or(f0); }
                k.nutzungen = nutz; k.erfolge = erf; k.tadel = tad;
                k.lisp_baum = crate::praefrontaler_kortex::lisp_plan::SExpr::aus_funktions_array(&k.funktionen, k.anzahl_funktionen);
                geladen.push(k);
            }
        }
    }
    if !geladen.is_empty() {
        let mut belegt: Vec<PfcFunktionsKlon> = Vec::with_capacity(geladen.len());
        for (idx, k) in geladen.iter_mut().enumerate() {
            if !k.ist_sinnvolle_folge() || belegt.iter().any(|b| b.gleiche_funktionsfolge(k)) {
                for step in 0..GRUNDFUNKTIONEN.len() {
                    let probe = PfcFunktionsKlon::neu(GRUNDFUNKTIONEN[(idx + step * 5) % GRUNDFUNKTIONEN.len()], 5);
                    if !belegt.iter().any(|b| b.gleiche_funktionsfolge(&probe)) { *k = probe; break; }
                }
            }
            k.dauer_takte = [5, 5, 5];
            belegt.push(k.clone());
        }
        for cand in baue_basis_klone() {
            if geladen.len() >= 36 { break; }
            if !geladen.iter().any(|b| b.gleiche_funktionsfolge(&cand)) { geladen.push(cand); }
        }
        *klone = geladen;
    }
    klone.len()
}

// --- 3. BASALGANGLIEN ---
pub fn speichere_basal_datei(pfad: &Path, klone: &[BasalKlonRaum], aktiver_klon: usize) -> std::io::Result<()> {
    let mut p = ForthPacker::neu();
    for (i, k) in klone.iter().enumerate() {
        p.key("basal_klon").usize_val(i + 1)
            .pipe().u32_val(k.nutzungen)
            .pipe().u32_val(k.erfolge)
            .pipe().u32_val(k.tadel)
            .pipe().usize_val(usize::from(aktiver_klon == i))
            .pipe().i32_slice(&k.klon_botenstoffe)
            .nl();
    }
    p.commit_atomar(pfad)
}

pub fn lade_basal_datei(pfad: &Path, klone: &mut Vec<BasalKlonRaum>) -> usize {
    let Ok(inhalt) = fs::read_to_string(pfad) else { return 0; };
    let mut geladen = Vec::new();
    for (idx, z) in inhalt.lines().enumerate() {
        if let Some(rest) = z.strip_prefix("basal_klon=") {
            let mut r = ForthReader::neu(rest);
            let _id = r.next_pipe();
            let mut k = BasalKlonRaum::neu();
            k.nutzungen = r.next_u32(0);
            k.erfolge = r.next_u32(0);
            k.tadel = r.next_u32(0);
            let _akt = r.next_pipe();
            let bv = r.next_i32_vec();
            if bv.len() == 4 {
                k.klon_botenstoffe = [bv[0], bv[1], bv[2], bv[3]];
            } else {
                let shift = ((idx as i32) - 3) * 4;
                k.klon_botenstoffe = [100 + shift, 100 - shift, 100 + (shift / 2), 100 - (shift / 2)];
            }
            geladen.push(k);
        }
    }
    if !geladen.is_empty() { *klone = geladen; }
    klone.len()
}

// --- 4. SINNE & THALAMUS ---
pub fn lade_thalamus_datei(
    pfad: &Path, unheil_farbton: &mut [i32; 16], segen_farbton: &mut [i32; 16],
    welt_klone: &mut [ThalamusWeltKlon; 4], aktive_welt: &mut usize,
) {
    let Ok(inhalt) = fs::read_to_string(pfad) else { return; };
    for z in inhalt.lines() {
        if let Some(rest) = z.strip_prefix("unheil=") {
            for (i, v) in ForthReader::neu(rest).next_i32_vec().into_iter().enumerate().take(16) { unheil_farbton[i] = v.clamp(0, 6); }
        } else if let Some(rest) = z.strip_prefix("segen=") {
            for (i, v) in ForthReader::neu(rest).next_i32_vec().into_iter().enumerate().take(16) { segen_farbton[i] = v.clamp(0, 6); }
        } else if let Some(rest) = z.strip_prefix("aktive_welt=") {
            *aktive_welt = ForthReader::neu(rest).next_usize(0).min(3);
        } else if let Some(rest) = z.strip_prefix("welt=") {
            let mut r = ForthReader::neu(rest);
            let idx = r.next_usize(99);
            if idx < 4 {
                let mut wk = ThalamusWeltKlon::leer();
                wk.belegt = true;
                wk.takte = r.next_pipe().parse().unwrap_or(0);
                for (i, v) in r.next_u32_vec().into_iter().enumerate().take(8) { wk.farb_hist[i] = v; }
                for (i, v) in r.next_i32_vec().into_iter().enumerate().take(16) { wk.unheil_farbton[i] = v.clamp(0, 6); }
                for (i, v) in r.next_i32_vec().into_iter().enumerate().take(16) { wk.segen_farbton[i] = v.clamp(0, 6); }
                welt_klone[idx] = wk;
            }
        }
    }
}

pub fn speichere_thalamus_datei(
    pfad: &Path, unheil_farbton: &[i32; 16], segen_farbton: &[i32; 16],
    welt_klone: &[ThalamusWeltKlon; 4], aktive_welt: usize,
) -> std::io::Result<()> {
    let mut p = ForthPacker::neu();
    p.key("unheil").i32_slice(unheil_farbton).nl();
    p.key("segen").i32_slice(segen_farbton).nl();
    p.key("aktive_welt").usize_val(aktive_welt).nl();
    for (idx, wk) in welt_klone.iter().enumerate() {
        if !wk.belegt { continue; }
        let u_w = if idx == aktive_welt { unheil_farbton } else { &wk.unheil_farbton };
        let s_w = if idx == aktive_welt { segen_farbton } else { &wk.segen_farbton };
        p.key("welt").usize_val(idx)
            .pipe().str_val(&wk.takte.to_string())
            .pipe().u32_slice(&wk.farb_hist)
            .pipe().i32_slice(u_w)
            .pipe().i32_slice(s_w)
            .nl();
    }
    p.commit_atomar(pfad)
}

// --- 5. HIPPOCAMPUS ---
pub fn lade_hippo_klone(pfad: &Path, bank_klone: &mut Vec<HippoBankKlon>) -> usize {
    let Ok(inhalt) = fs::read_to_string(pfad) else { return 0; };
    bank_klone.clear();
    for z in inhalt.lines() {
        if let Some(rest) = z.strip_prefix("hippo_klon=") {
            let mut r = ForthReader::neu(rest);
            let w = r.next_hex64_vec();
            let nutz = r.next_u32(1);
            if w.len() == 4 {
                bank_klone.push(HippoBankKlon {
                    kammern: [NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu(), NcaRaum::neu()],
                    signatur_256: [w[0], w[1], w[2], w[3]],
                    nutzungen: nutz,
                });
            }
        }
    }
    bank_klone.len()
}

pub fn speichere_hippo_klone(pfad: &Path, bank_klone: &[HippoBankKlon]) -> std::io::Result<()> {
    let mut p = ForthPacker::neu();
    for bk in bank_klone {
        p.key("hippo_klon").hex64_slice(&bk.signatur_256).pipe().u32_val(bk.nutzungen).nl();
    }
    p.commit_atomar(pfad)
}

pub fn lade_orts_karten_dateien(pfad: &Path, orts_karten_level: &mut Vec<Vec<OrtsZelle>>, aktiver_level_slot: usize) -> (Vec<OrtsZelle>, usize) {
    if orts_karten_level.len() < 32 { orts_karten_level.resize(32, vec![OrtsZelle::default(); 256 * 3]); }
    let mut aktive = 0_usize;
    if let Ok(inhalt) = fs::read_to_string(pfad) {
        for z in inhalt.lines() {
            if let Some(rest) = z.strip_prefix("ort=") {
                let mut r = ForthReader::neu(rest);
                let kp = r.next_i32_vec();
                let wp = r.next_u32_vec();
                if kp.len() == 2 && wp.len() == 4 {
                    let idx = (kp[1].max(0) as usize).min(2) * 256 + (kp[0].max(0) as usize).min(255);
                    if let Some(zelle) = orts_karten_level.first_mut().and_then(|v| v.get_mut(idx)) {
                        zelle.besuche = wp[0].min(u32::from(u16::MAX)) as u16;
                        zelle.schmerz = wp[1].min(255) as u8;
                        zelle.segen = wp[2].min(255) as u8;
                        zelle.wand = wp[3].min(255) as u8;
                        if zelle.schmerz > 0 || zelle.segen > 0 || zelle.wand > 0 { aktive += 1; }
                    }
                }
            }
        }
    }
    let multi_pfad = pfad.with_file_name("orts_karte_multi.dat");
    if let Ok(inhalt) = fs::read_to_string(&multi_pfad) {
        aktive = 0;
        for z in inhalt.lines() {
            if let Some(rest) = z.strip_prefix("lvl_ort=") {
                let mut r = ForthReader::neu(rest);
                let kp = r.next_i32_vec();
                let wp = r.next_u32_vec();
                if kp.len() == 3 && wp.len() == 4 {
                    let lvl = (kp[0].max(0) as usize).min(31);
                    let idx = (kp[2].max(0) as usize).min(2) * 256 + (kp[1].max(0) as usize).min(255);
                    if let Some(zelle) = orts_karten_level[lvl].get_mut(idx) {
                        zelle.besuche = wp[0].min(u32::from(u16::MAX)) as u16;
                        zelle.schmerz = wp[1].min(255) as u8;
                        zelle.segen = wp[2].min(255) as u8;
                        zelle.wand = wp[3].min(255) as u8;
                        if zelle.schmerz > 0 || zelle.segen > 0 || zelle.wand > 0 { aktive += 1; }
                    }
                }
            }
        }
    }
    (orts_karten_level[aktiver_level_slot].clone(), aktive)
}

pub fn speichere_orts_karten_dateien(pfad: &Path, orts_karte: &[OrtsZelle], orts_karten_level: &mut Vec<Vec<OrtsZelle>>, aktiver_level_slot: usize) -> std::io::Result<()> {
    if orts_karten_level.len() >= 32 { orts_karten_level[aktiver_level_slot] = orts_karte.to_vec(); }
    let mut p_akt = ForthPacker::neu();
    for sy in 0..3 {
        for sx in 0..256 {
            if let Some(z) = orts_karte.get(sy * 256 + sx) {
                if z.besuche > 0 || z.schmerz > 0 || z.segen > 0 || z.wand > 0 {
                    p_akt.key("ort").usize_val(sx).usize_val(sy)
                        .pipe().u32_val(u32::from(z.besuche)).u32_val(u32::from(z.schmerz)).u32_val(u32::from(z.segen)).u32_val(u32::from(z.wand)).nl();
                }
            }
        }
    }
    p_akt.commit_atomar(pfad)?;

    let mut p_multi = ForthPacker::neu();
    for (lvl, karte) in orts_karten_level.iter().enumerate() {
        for sy in 0..3 {
            for sx in 0..256 {
                if let Some(z) = karte.get(sy * 256 + sx) {
                    if z.besuche > 0 || z.schmerz > 0 || z.segen > 0 || z.wand > 0 {
                        p_multi.key("lvl_ort").usize_val(lvl).usize_val(sx).usize_val(sy)
                            .pipe().u32_val(u32::from(z.besuche)).u32_val(u32::from(z.schmerz)).u32_val(u32::from(z.segen)).u32_val(u32::from(z.wand)).nl();
                    }
                }
            }
        }
    }
    p_multi.commit_atomar(&pfad.with_file_name("orts_karte_multi.dat"))
}

// --- 6. BROCA ---
pub fn lade_welt_lexika(pfad: &Path, basis: &HebbianLexikon) -> [HebbianLexikon; 4] {
    if let Ok(inhalt) = fs::read_to_string(pfad) {
        if let Ok(arr) = serde_json::from_str::<Vec<HebbianLexikon>>(&inhalt) {
            if let Ok(fixed) = arr.try_into() { return fixed; }
        }
    }
    [
        HebbianLexikon { woerter: basis.woerter.clone(), ketten: basis.ketten.clone() },
        HebbianLexikon::default(),
        HebbianLexikon::default(),
        HebbianLexikon::default(),
    ]
}

pub fn speichere_alle_lexika(basis_pfad: &Path, hebbian: &HebbianLexikon, welt_lexika: &[HebbianLexikon; 4]) -> std::io::Result<()> {
    hebbian.speichern(basis_pfad)?;
    let welten_pfad = basis_pfad.with_file_name("learned_lexicon_welten.json");
    let json = serde_json::to_string_pretty(welt_lexika)?;
    crate::atomar_schreiben(&welten_pfad, json)
}
