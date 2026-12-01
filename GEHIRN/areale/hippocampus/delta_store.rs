//! Append-only 1.024-Bit Delta-Store fuer Vergangenheit -> Gegenwart -> Zukunft (delta.future).

use std::fs::{File, OpenOptions, create_dir_all};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EchoTreffer {
    pub zeile_nr: usize,
    pub origin: u8,
    pub merksatz: String,
    pub aktion_wort: String,
    pub gewichteter_abstand: u32,
    pub hits: u8,
    pub fails: u8,
    pub zukunft_key: [u64; 16],
    pub quelle_typ: &'static str,
    pub ketten_laenge: u8,
    pub ketten_pfad: String,
}

#[derive(Debug, Clone)]
pub struct IndexEintrag {
    origin: u8,
    pub hits: u8,
    fails: u8,
    kammer: u8,
    /// Byte 14 in delta.idx: Dopamin-Verfestigung (0..=255)
    dopa_tag: u8,
    /// Byte 15 in delta.idx: Adrenalin-/Gefahren-Salienz (0..=255)
    adre_tag: u8,
    key: [u64; 16],
    zukunft_key: [u64; 16],
}

pub struct DeltaStore {
    verzeichnis: PathBuf,
    pub eintraege: Vec<IndexEintrag>,
    texte: Vec<String>,
    pub duplikat_radius: u32,
    pub move_schutz_hits: u8,
    pub fovea_sperr_fails: u8,
    pub max_muster: usize,
}

impl DeltaStore {
    pub fn oeffnen(verzeichnis: impl AsRef<Path>) -> std::io::Result<Self> {
        let dir = verzeichnis.as_ref().to_path_buf();
        create_dir_all(&dir)?;

        let pfad_txt = dir.join("delta.txt");
        let pfad_keys = dir.join("delta.keys");
        let pfad_future = dir.join("delta.future");
        let pfad_idx = dir.join("delta.idx");

        for p in [&pfad_txt, &pfad_keys, &pfad_future, &pfad_idx] {
            if !p.exists() {
                File::create(p)?;
            }
        }

        let txt_bytes = std::fs::read(&pfad_txt)?;
        let keys_bytes = std::fs::read(&pfad_keys)?;
        let future_bytes = std::fs::read(&pfad_future)?;
        let idx_bytes = std::fs::read(&pfad_idx)?;

        let mut anzahl = (idx_bytes.len() / 16)
            .min(keys_bytes.len() / 128)
            .min(future_bytes.len() / 128);
        let mut eintraege = Vec::with_capacity(anzahl);
        let mut texte = Vec::with_capacity(anzahl);
        let mut gueltige_txt_laenge = 0_usize;

        for i in 0..anzahl {
            let ib = &idx_bytes[i * 16..(i + 1) * 16];
            let offset = u32::from_le_bytes(ib[0..4].try_into().unwrap());
            let laenge = u16::from_le_bytes(ib[4..6].try_into().unwrap());
            let origin = *ib.get(6).unwrap_or(&0);
            let crc32 = u32::from_le_bytes(ib[7..11].try_into().unwrap());
            let hits = *ib.get(11).unwrap_or(&0);
            let fails = *ib.get(12).unwrap_or(&0);
            let kammer = *ib.get(13).unwrap_or(&0);
            let dopa_tag = *ib.get(14).unwrap_or(&0);
            let adre_tag = *ib.get(15).unwrap_or(&0);

            let start = offset as usize;
            let ende = start + laenge as usize;
            if ende > txt_bytes.len() {
                anzahl = i;
                break;
            }

            let kb = &keys_bytes[i * 128..(i + 1) * 128];
            let fb = &future_bytes[i * 128..(i + 1) * 128];
            let key = lese_1024_bit(kb);
            let zukunft_key = lese_1024_bit(fb);

            let text_slice = &txt_bytes[start..ende];
            if berechne_crc32(kb, text_slice) != crc32 {
                anzahl = i;
                break;
            }

            let satz = String::from_utf8_lossy(text_slice).trim_end().to_string();
            gueltige_txt_laenge = (ende + 1).min(txt_bytes.len());
            eintraege.push(IndexEintrag {
                origin,
                hits,
                fails,
                kammer,
                dopa_tag,
                adre_tag,
                key,
                zukunft_key,
            });
            texte.push(satz);
        }

        if idx_bytes.len() != anzahl * 16 {
            OpenOptions::new().write(true).open(&pfad_idx)?.set_len((anzahl * 16) as u64)?;
        }
        if keys_bytes.len() != anzahl * 128 {
            OpenOptions::new().write(true).open(&pfad_keys)?.set_len((anzahl * 128) as u64)?;
        }
        if future_bytes.len() != anzahl * 128 {
            OpenOptions::new().write(true).open(&pfad_future)?.set_len((anzahl * 128) as u64)?;
        }
        if txt_bytes.len() > gueltige_txt_laenge {
            OpenOptions::new().write(true).open(&pfad_txt)?.set_len(gueltige_txt_laenge as u64)?;
        }

        Ok(Self {
            verzeichnis: dir,
            eintraege,
            texte,
            duplikat_radius: crate::chemie::FIB_TAKT_RUECKBLICK as u32,
            move_schutz_hits: 12,
            fovea_sperr_fails: 2,
            max_muster: crate::chemie::FIB_TRESOR_KAPAZITAET,
        })
    }

    pub fn anzahl(&self) -> usize {
        self.eintraege.len()
    }

    /// Verfestigt einen Eintrag emotional ueber Dopamin (Erfolgs-Salienz) und Adrenalin (Gefahren-Salienz).
    pub fn verfestige_mit_botenstoffen(
        &mut self,
        zeile_nr: usize,
        dopamin: i32,
        adrenalin: i32,
    ) -> std::io::Result<()> {
        if let Some(e) = self.eintraege.get_mut(zeile_nr) {
            let dopa_schub = ((dopamin - 80).max(0) / 3).min(48) as u8;
            let adre_schub = ((adrenalin - 80).max(0) / 3).min(48) as u8;
            e.dopa_tag = e.dopa_tag.saturating_add(dopa_schub);
            e.adre_tag = e.adre_tag.saturating_add(adre_schub);
            let d_val = e.dopa_tag;
            let a_val = e.adre_tag;
            self.schreibe_byte_in_idx(zeile_nr, 14, d_val)?;
            self.schreibe_byte_in_idx(zeile_nr, 15, a_val)?;
        }
        Ok(())
    }

    pub fn gewichteter_abstand(a: &[u64; 16], b: &[u64; 16]) -> u32 {
        let mut dist = 0_u32;
        for w in 0..16 {
            let bits = (a[w] ^ b[w]).count_ones();
            let gewicht = if w >= 8 { 2 } else { 1 };
            dist += bits * gewicht;
        }
        dist
    }

    pub fn abrufen(&self, such_key: &[u64; 16], max_dist: u32) -> Option<EchoTreffer> {
        self.abrufen_in_kammer(such_key, max_dist, None)
    }

    pub fn abrufen_in_kammer(&self, such_key: &[u64; 16], max_dist: u32, ziel_kammer: Option<u8>) -> Option<EchoTreffer> {
        let mut bester_abstand = max_dist + 1;
        let mut bester_idx = None;

        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if let Some(k) = ziel_kammer {
                if eintrag.kammer != k {
                    continue;
                }
            }
            if eintrag.fails >= 2 && eintrag.fails > eintrag.hits && eintrag.hits < self.move_schutz_hits {
                continue;
            }
            let roh_dist = Self::gewichteter_abstand(such_key, &eintrag.key);
            let dopa_bonus = if eintrag.dopa_tag == 0 { 0 } else { (crate::chemie::gauss_mitte_promille(i32::from(eintrag.dopa_tag), 180, 95) as u32 * 10) / 1000 };
            let dist = roh_dist.saturating_sub(dopa_bonus);
            if dist <= max_dist && dist <= bester_abstand {
                bester_abstand = dist;
                bester_idx = Some(idx);
            }
        }

        bester_idx.map(|idx| {
            let merksatz = self.texte[idx].clone();
            let aktion_wort = merksatz
                .split("->")
                .nth(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| merksatz.clone());
            EchoTreffer {
                zeile_nr: idx,
                origin: self.eintraege[idx].origin,
                merksatz,
                aktion_wort,
                gewichteter_abstand: bester_abstand,
                hits: self.eintraege[idx].hits,
                fails: self.eintraege[idx].fails,
                zukunft_key: self.eintraege[idx].zukunft_key,
                quelle_typ: "ORT-1024",
                ketten_laenge: 1,
                ketten_pfad: String::new(),
            }
        })
    }

    /// Stufe-2-Transfer: Generalisiert bewaehrte Erfahrungen allein ueber das subjektive
    /// 16x16-Fovea-Feld (Worte 12..16), wenn der restliche Hintergrund (Stufen/Bloecke) neu ist.
    pub fn abrufen_fovea_transfer(&self, such_key: &[u64; 16], max_fovea_dist: u32) -> Option<EchoTreffer> {
        let aktive_bits: u32 = such_key[12..16].iter().map(|w| w.count_ones()).sum();
        if aktive_bits < 4 {
            return None;
        }
        let mut bester_abstand = max_fovea_dist + 1;
        let mut bester_idx = None;

        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if eintrag.hits < 2 || eintrag.fails > 0 {
                continue;
            }
            let mut f_dist = 0_u32;
            for w in 14..16 {
                f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
            }
            let dopa_bonus = u32::from(eintrag.dopa_tag) / (crate::chemie::FIB_TAKT_HORIZONT as u32);
            let eff_dist = f_dist.saturating_sub(dopa_bonus);
            if eff_dist <= max_fovea_dist && eff_dist <= bester_abstand {
                bester_abstand = eff_dist;
                bester_idx = Some(idx);
            }
        }

        bester_idx.map(|idx| {
            let merksatz = self.texte[idx].clone();
            let aktion_wort = merksatz
                .split("->")
                .nth(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| merksatz.clone());
            EchoTreffer {
                zeile_nr: idx,
                origin: self.eintraege[idx].origin,
                merksatz,
                aktion_wort,
                gewichteter_abstand: bester_abstand,
                hits: self.eintraege[idx].hits,
                fails: self.eintraege[idx].fails,
                zukunft_key: self.eintraege[idx].zukunft_key,
                quelle_typ: "FOVEA-TRANSFER",
                ketten_laenge: 1,
                ketten_pfad: String::new(),
            }
        })
    }

    /// Schneller Multi-Echo-Abruf (ohne String-Allokationen in der inneren Schleife -> volle 30 Hz):
    /// Liefert je eine beste Wahrheit pro Handlungs-Typ aus ORT-1024 und FOVEA-TRANSFER.
    pub fn abrufen_alle_wahrheiten(
        &self,
        such_key: &[u64; 16],
        max_dist: u32,
        max_fovea_dist: u32,
    ) -> Vec<EchoTreffer> {
        let mut beste_indices: Vec<(usize, &'static str, u32)> = Vec::with_capacity(9);
        let fovea_aktiv = such_key
            .get(12..16)
            .map_or(0, |s| s.iter().map(|w| w.count_ones()).sum::<u32>())
            >= 4;

        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if eintrag.fails >= 2 && eintrag.fails > eintrag.hits && eintrag.hits < self.move_schutz_hits {
                continue;
            }
            let dopa_bonus = if eintrag.dopa_tag == 0 { 0 } else { (crate::chemie::gauss_mitte_promille(i32::from(eintrag.dopa_tag), 180, 95) as u32 * 10) / 1000 };
            let dist = Self::gewichteter_abstand(such_key, &eintrag.key).saturating_sub(dopa_bonus);
            let treffer_typ = if dist <= max_dist {
                Some(("ORT-1024", dist))
            } else if fovea_aktiv && eintrag.hits >= 2 && eintrag.fails == 0 {
                let mut f_dist = 0_u32;
                for w in 10..12 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                for w in 14..16 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                let eff_f = f_dist.saturating_sub(u32::from(eintrag.dopa_tag) / (crate::chemie::FIB_TAKT_HORIZONT as u32));
                if eff_f <= max_fovea_dist {
                    Some(("FOVEA-TRANSFER", eff_f))
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((q_typ, eff_dist)) = treffer_typ {
                let akt_slice = self.texte[idx]
                    .rsplit("->")
                    .next()
                    .map(|s| s.trim().trim_matches(&['[', ']', ' ']))
                    .unwrap_or(self.texte[idx].as_str());
                if let Some(pos) = beste_indices.iter().position(|&(b_idx, _, _)| {
                    let b_slice = self.texte[b_idx]
                        .rsplit("->")
                        .next()
                        .map(|s| s.trim().trim_matches(&['[', ']', ' ']))
                        .unwrap_or(self.texte[b_idx].as_str());
                    b_slice == akt_slice
                }) {
                    let (alt_idx, _, alt_dist) = beste_indices[pos];
                    let q_neu = (u32::from(eintrag.hits) * 1000) / (u32::from(eintrag.hits) + u32::from(eintrag.fails) * 2).max(1);
                    let alt_e = &self.eintraege[alt_idx];
                    let q_alt = (u32::from(alt_e.hits) * 1000) / (u32::from(alt_e.hits) + u32::from(alt_e.fails) * 2).max(1);
                    if (eff_dist, std::cmp::Reverse(q_neu), std::cmp::Reverse(eintrag.hits))
                        < (alt_dist, std::cmp::Reverse(q_alt), std::cmp::Reverse(alt_e.hits))
                    {
                        beste_indices[pos] = (idx, q_typ, eff_dist);
                    }
                } else {
                    beste_indices.push((idx, q_typ, eff_dist));
                }
            }
        }

        beste_indices.sort_by_key(|&(idx, q_typ, dist)| {
            let e = &self.eintraege[idx];
            let q = (u32::from(e.hits) * 1000) / (u32::from(e.hits) + u32::from(e.fails) * 2).max(1);
            (if q_typ == "ORT-1024" { 0_u8 } else { 1_u8 }, dist, std::cmp::Reverse(q), std::cmp::Reverse(e.hits))
        });
        beste_indices
            .into_iter()
            .map(|(idx, q_typ, eff_dist)| {
                let merksatz = self.texte[idx].clone();
                let aktion_wort = merksatz
                    .rsplit("->")
                    .next()
                    .map(|s| s.trim().trim_matches(&['[', ']', ' ']).to_string())
                    .unwrap_or_else(|| merksatz.clone());
                EchoTreffer {
                    zeile_nr: idx,
                    origin: self.eintraege[idx].origin,
                    merksatz,
                    aktion_wort,
                    gewichteter_abstand: eff_dist,
                    hits: self.eintraege[idx].hits,
                    fails: self.eintraege[idx].fails,
                    zukunft_key: self.eintraege[idx].zukunft_key,
                    quelle_typ: q_typ,
                    ketten_laenge: 1,
                    ketten_pfad: String::new(),
                }
            })
            .collect()
    }

    /// Simuliert vom gespeicherten `zukunft_key` aus bis zu `max_tiefe` weitere Schritte
    /// durch den eigenen Tresor (`Ist -> Zukunft 1 -> Zukunft 2 -> Zukunft 3`).
    /// Liefert `(ketten_laenge, fuehrt_in_sackgasse, ketten_pfad)`.
    pub fn bewerte_zukunfts_kette(
        &self,
        start_zukunft: &[u64; 16],
        max_dist: u32,
        max_fovea_dist: u32,
        max_tiefe: u8,
    ) -> (u8, bool, String) {
        let aktive_bits: u32 = start_zukunft.iter().map(|w| w.count_ones()).sum();
        if aktive_bits < 8 {
            return (1, false, String::new());
        }

        let mut aktuell = *start_zukunft;
        let mut laenge = 1_u8;
        let mut pfad_teile: Vec<String> = Vec::new();

        for _ in 0..max_tiefe {
            let mut bester_folge_idx: Option<usize> = None;
            let mut beste_folge_dist = max_dist + 1;
            let mut beste_folge_hits = 0_u8;
            let fovea_aktiv = aktuell
                .get(12..16)
                .map_or(0, |s| s.iter().map(|w| w.count_ones()).sum::<u32>())
                >= 4;

            for (idx, eintrag) in self.eintraege.iter().enumerate() {
                let d_ort = Self::gewichteter_abstand(&aktuell, &eintrag.key);
                let mut f_dist = u32::MAX;
                if fovea_aktiv {
                    let mut fd = 0_u32;
                    for w in 10..12 {
                        fd += (aktuell[w] ^ eintrag.key[w]).count_ones();
                    }
                    for w in 14..16 {
                        fd += (aktuell[w] ^ eintrag.key[w]).count_ones();
                    }
                    f_dist = fd;
                }

                let eff_dist = if d_ort <= max_dist {
                    Some(d_ort)
                } else if f_dist <= max_fovea_dist {
                    Some((f_dist + 12).min(max_dist))
                } else {
                    None
                };

                let Some(d) = eff_dist else {
                    continue;
                };

                if eintrag.fails >= 2
                    && eintrag.fails > eintrag.hits
                    && (d_ort <= (max_dist / 2).max(16) || f_dist <= (max_fovea_dist / 2).max(8))
                {
                    return (laenge, true, pfad_teile.join(" -> "));
                }

                if eintrag.hits >= 1 && eintrag.fails == 0 {
                    if Self::gewichteter_abstand(&eintrag.zukunft_key, &aktuell) >= 16 {
                        if (d, std::cmp::Reverse(eintrag.hits))
                            < (beste_folge_dist, std::cmp::Reverse(beste_folge_hits))
                        {
                            beste_folge_dist = d;
                            beste_folge_hits = eintrag.hits;
                            bester_folge_idx = Some(idx);
                        }
                    }
                }
            }

            if let Some(f_idx) = bester_folge_idx {
                let akt_wort = self.texte[f_idx]
                    .split("->")
                    .nth(1)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| self.texte[f_idx].clone());
                pfad_teile.push(akt_wort);
                aktuell = self.eintraege[f_idx].zukunft_key;
                laenge = laenge.saturating_add(1);
            } else {
                break;
            }
        }

        (laenge, false, pfad_teile.join(" -> "))
    }

    /// Symmetrisches Gegenstueck zu `abrufen_alle_wahrheiten`:
    /// Liefert ALLE passenden Gefahren-Warnungen (je eine staerkste Warnung pro Handlungs-Typ)
    /// aus ORT-1024 und FOVEA-TRANSFER.
    pub fn abrufen_alle_warnungen(
        &self,
        such_key: &[u64; 16],
        max_dist: u32,
        max_fovea_dist: u32,
    ) -> Vec<EchoTreffer> {
        let mut beste_indices: Vec<(usize, &'static str, u32)> = Vec::with_capacity(9);
        let fovea_aktiv = such_key
            .get(12..16)
            .map_or(0, |s| s.iter().map(|w| w.count_ones()).sum::<u32>())
            >= 4;

        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if eintrag.fails < 2 || eintrag.fails <= eintrag.hits {
                continue;
            }
            let adre_bonus = if eintrag.adre_tag == 0 { 0 } else { (crate::chemie::gauss_mitte_promille(i32::from(eintrag.adre_tag), 180, 95) as u32 * 10) / 1000 };
            let dist = Self::gewichteter_abstand(such_key, &eintrag.key).saturating_sub(adre_bonus);
            let treffer_typ = if dist <= max_dist {
                Some(("ORT-WARN", dist))
            } else if fovea_aktiv && eintrag.fails >= self.fovea_sperr_fails {
                let mut f_dist = 0_u32;
                for w in 10..12 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                for w in 14..16 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                let eff_f = f_dist.saturating_sub(u32::from(eintrag.adre_tag) / (crate::chemie::FIB_TAKT_HORIZONT as u32));
                if eff_f <= max_fovea_dist {
                    Some(("FOVEA-WARN", eff_f))
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((q_typ, eff_dist)) = treffer_typ {
                let akt_slice = self.texte[idx]
                    .split("->")
                    .nth(1)
                    .map(|s| s.trim())
                    .unwrap_or(self.texte[idx].as_str());
                if let Some(pos) = beste_indices.iter().position(|&(b_idx, _, _)| {
                    let b_slice = self.texte[b_idx]
                        .split("->")
                        .nth(1)
                        .map(|s| s.trim())
                        .unwrap_or(self.texte[b_idx].as_str());
                    b_slice == akt_slice
                }) {
                    let (alt_idx, _, alt_dist) = beste_indices[pos];
                    if (eff_dist, std::cmp::Reverse(eintrag.fails))
                        < (alt_dist, std::cmp::Reverse(self.eintraege[alt_idx].fails))
                    {
                        beste_indices[pos] = (idx, q_typ, eff_dist);
                    }
                } else {
                    beste_indices.push((idx, q_typ, eff_dist));
                }
            }
        }

        beste_indices.sort_by_key(|&(idx, _, dist)| (dist, std::cmp::Reverse(self.eintraege[idx].fails)));
        beste_indices
            .into_iter()
            .map(|(idx, q_typ, eff_dist)| {
                let merksatz = self.texte[idx].clone();
                let aktion_wort = merksatz
                    .split("->")
                    .nth(1)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| merksatz.clone());
                EchoTreffer {
                    zeile_nr: idx,
                    origin: self.eintraege[idx].origin,
                    merksatz,
                    aktion_wort,
                    gewichteter_abstand: eff_dist,
                    hits: self.eintraege[idx].hits,
                    fails: self.eintraege[idx].fails,
                    zukunft_key: self.eintraege[idx].zukunft_key,
                    quelle_typ: q_typ,
                    ketten_laenge: 1,
                    ketten_pfad: String::new(),
                }
            })
            .collect()
    }

    pub fn verbrannte_fovea_aktionen(&self, such_key: &[u64; 16], max_fovea_dist: u32) -> Vec<String> {
        let aktive_bits: u32 = such_key[12..16].iter().map(|w| w.count_ones()).sum();
        let mut schlecht = Vec::new();
        if aktive_bits < 4 {
            return schlecht;
        }
        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if eintrag.fails >= self.fovea_sperr_fails && eintrag.fails > eintrag.hits {
                let mut f_dist = 0_u32;
                for w in 10..12 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                for w in 14..16 {
                    f_dist += (such_key[w] ^ eintrag.key[w]).count_ones();
                }
                if f_dist <= max_fovea_dist {
                    if let Some(akt) = self.texte[idx].split("->").nth(1).map(|s| s.trim().to_string()) {
                        if !schlecht.contains(&akt) {
                            schlecht.push(akt);
                        }
                    }
                }
            }
        }
        schlecht
    }

    pub fn verbrannte_aktionen_fuer(&self, such_key: &[u64; 16], max_dist: u32) -> Vec<String> {
        let mut schlecht = Vec::new();
        for (idx, eintrag) in self.eintraege.iter().enumerate() {
            if eintrag.fails >= 2 && eintrag.fails > eintrag.hits {
                let dist = Self::gewichteter_abstand(such_key, &eintrag.key);
                if dist <= max_dist {
                    if let Some(akt) = self.texte[idx].split("->").nth(1).map(|s| s.trim().to_string()) {
                        if !schlecht.contains(&akt) {
                            schlecht.push(akt);
                        }
                    }
                }
            }
        }
        schlecht
    }

    pub fn speichern_teach(
        &mut self,
        key: &[u64; 16],
        zukunft_key: &[u64; 16],
        merksatz: &str,
        aktion_wort: &str,
        origin: u8,
    ) -> std::io::Result<usize> {
        self.speichern_teach_kammer(key, zukunft_key, merksatz, aktion_wort, origin, 0)
    }

    pub fn speichern_teach_kammer(
        &mut self,
        key: &[u64; 16],
        zukunft_key: &[u64; 16],
        merksatz: &str,
        aktion_wort: &str,
        origin: u8,
        kammer: u8,
    ) -> std::io::Result<usize> {
        for idx in (0..self.eintraege.len()).rev() {
            let dist = Self::gewichteter_abstand(key, &self.eintraege[idx].key);
            if dist <= self.duplikat_radius && self.texte[idx].contains(aktion_wort) {
                if self.eintraege[idx].fails == 0 {
                    self.erhoehe_hits(idx)?;
                    return Ok(idx);
                } else if self.eintraege[idx].fails == 1 && self.eintraege[idx].hits >= 2 {
                    // Rekonsolidierung: Ein einzelner frueher Fehlversuch wird durch bestaetigten Erfolg ausgeheilt
                    self.eintraege[idx].fails = 0;
                    self.schreibe_byte_in_idx(idx, 12, 0)?;
                    self.erhoehe_hits(idx)?;
                    return Ok(idx);
                }
            }
        }
        self.anhaengen_eintrag_kammer(key, zukunft_key, merksatz, origin, 1, 0, kammer, 24, 0)
    }

    pub fn speichern_schlecht(
        &mut self,
        key: &[u64; 16],
        zukunft_key: &[u64; 16],
        merksatz: &str,
        aktion_wort: &str,
    ) -> std::io::Result<usize> {
        for idx in (0..self.eintraege.len()).rev() {
            let dist = Self::gewichteter_abstand(key, &self.eintraege[idx].key);
            if dist <= self.duplikat_radius && self.texte[idx].contains(aktion_wort) {
                if self.eintraege[idx].hits >= self.move_schutz_hits {
                    break;
                }
                self.erhoehe_fails(idx)?;
                self.erhoehe_fails(idx)?;
                return Ok(idx);
            }
        }
        self.anhaengen_eintrag_kammer(key, zukunft_key, merksatz, 1, 0, 2, 0, 0, 32)
    }

    /// Synaptic Pruning: Wenn die Kapazitaetsgrenze `max_muster` erreicht ist, werden
    /// unbestaetigte Einmal-Eintraege ausgesiebt und nur mehrfach oder emotional stark verankerte Muster behalten.
    pub fn synaptisches_pruning(&mut self) -> std::io::Result<usize> {
        let cap = self.max_muster.max(64);
        if self.eintraege.len() < cap {
            return Ok(0);
        }
        let ziel_groesse = (cap * 3) / 4;
        let mut bewertet: Vec<(u32, usize)> = self
            .eintraege
            .iter()
            .enumerate()
            .map(|(idx, e)| {
                let schutz = if e.hits >= self.move_schutz_hits { 100 } else { 0 };
                let boten_salienz = (u32::from(e.dopa_tag) + u32::from(e.adre_tag)) / 16;
                let ges = (u32::from(e.hits) + u32::from(e.fails)).max(1);
                let quote_bonus = if e.hits > 0 {
                    (u32::from(e.hits) * 40) / (u32::from(e.hits) + u32::from(e.fails) * 2)
                } else if e.fails >= 2 {
                    24
                } else {
                    0
                };
                let erfahrungs_bonus = (ges.min(12) * quote_bonus) / 12;
                let score = schutz + quote_bonus + erfahrungs_bonus + boten_salienz;
                (score, idx)
            })
            .collect();
        bewertet.sort_by_key(|&(score, idx)| (std::cmp::Reverse(score), std::cmp::Reverse(idx)));
        let mut behalten: Vec<usize> = bewertet.into_iter().take(ziel_groesse).map(|(_, idx)| idx).collect();
        behalten.sort_unstable();

        let vorher = self.eintraege.len();
        let mut neue_eintraege = Vec::with_capacity(behalten.len());
        let mut neue_texte = Vec::with_capacity(behalten.len());
        let mut txt_buf = Vec::new();
        let mut key_buf = Vec::new();
        let mut fut_buf = Vec::new();
        let mut idx_buf = Vec::new();

        for old_idx in behalten {
            let e = self.eintraege[old_idx].clone();
            let t = self.texte[old_idx].clone();
            let offset = txt_buf.len() as u32;
            let text_bytes = t.as_bytes();
            let laenge = text_bytes.len().min(u16::MAX as usize) as u16;
            txt_buf.extend_from_slice(&text_bytes[..laenge as usize]);
            txt_buf.push(b'\n');
            key_buf.extend_from_slice(&schreibe_1024_bit(&e.key));
            fut_buf.extend_from_slice(&schreibe_1024_bit(&e.zukunft_key));

            let crc32 = berechne_crc32(&schreibe_1024_bit(&e.key), &text_bytes[..laenge as usize]);
            let mut idx_zeile = [0_u8; 16];
            idx_zeile[0..4].copy_from_slice(&offset.to_le_bytes());
            idx_zeile[4..6].copy_from_slice(&laenge.to_le_bytes());
            if let Some(b) = idx_zeile.get_mut(6) { *b = e.origin; }
            idx_zeile[7..11].copy_from_slice(&crc32.to_le_bytes());
            if let Some(b) = idx_zeile.get_mut(11) { *b = e.hits; }
            if let Some(b) = idx_zeile.get_mut(12) { *b = e.fails; }
            if let Some(b) = idx_zeile.get_mut(13) { *b = e.kammer; }
            if let Some(b) = idx_zeile.get_mut(14) { *b = e.dopa_tag; }
            if let Some(b) = idx_zeile.get_mut(15) { *b = e.adre_tag; }
            idx_buf.extend_from_slice(&idx_zeile);

            neue_eintraege.push(e);
            neue_texte.push(t);
        }

        for (name, data) in [
            ("delta.txt", txt_buf),
            ("delta.keys", key_buf),
            ("delta.future", fut_buf),
            ("delta.idx", idx_buf),
        ] {
            let ziel = self.verzeichnis.join(name);
            crate::atomar_schreiben(&ziel, data)?;
        }

        self.eintraege = neue_eintraege;
        self.texte = neue_texte;
        let entfernt = vorher.saturating_sub(self.eintraege.len());
        if entfernt > 0 {
            println!(
                "[AREAL:HIPPO-PRUNING] Kapazitaet ({cap}) erreicht -> {entfernt} schwache Zufallsmuster ausgesiebt ({} Kernmuster behalten).",
                self.eintraege.len()
            );
        }
        Ok(entfernt)
    }

    pub fn schlaf_konsolidierung(&mut self) -> std::io::Result<(usize, usize)> {
        let mut verdichtet = 0_usize;
        for e in &mut self.eintraege {
            let reife_g = crate::chemie::gauss_mitte_promille((i32::from(e.hits) - i32::from(e.fails)).clamp(0, 24), 14, 7);
            if e.fails == 0 && reife_g >= 550 {
                e.dopa_tag = e.dopa_tag.saturating_add(8);
                verdichtet += 1;
            }
        }
        if self.eintraege.len() <= (self.max_muster * 3) / 4 {
            return Ok((0, verdichtet));
        }
        let vorher = self.eintraege.len();
        let mut neue_eintraege = Vec::with_capacity(vorher);
        let mut neue_texte = Vec::with_capacity(vorher);
        let mut txt_buf = Vec::new();
        let mut key_buf = Vec::new();
        let mut fut_buf = Vec::new();
        let mut idx_buf = Vec::new();

        for (e, t) in self.eintraege.iter().zip(self.texte.iter()) {
            let ist_meister = e.hits >= self.move_schutz_hits;
            let ist_reine_warnung = e.hits == 0 && e.fails >= 2;
            let ist_einmal_ballast = e.hits <= 1 && e.fails == 0 && e.dopa_tag < 32;
            let ist_widerspruch = e.fails >= 2 && e.hits >= 1 && e.hits <= e.fails && !ist_meister;
            if !ist_meister && !ist_reine_warnung && (ist_einmal_ballast || ist_widerspruch) {
                continue;
            }
            let offset = txt_buf.len() as u32;
            let text_bytes = t.as_bytes();
            let laenge = text_bytes.len().min(u16::MAX as usize) as u16;
            txt_buf.extend_from_slice(&text_bytes[..laenge as usize]);
            txt_buf.push(b'\n');
            let kb = schreibe_1024_bit(&e.key);
            key_buf.extend_from_slice(&kb);
            fut_buf.extend_from_slice(&schreibe_1024_bit(&e.zukunft_key));

            let crc32 = berechne_crc32(&kb, &text_bytes[..laenge as usize]);
            let mut idx_zeile = [0_u8; 16];
            idx_zeile[0..4].copy_from_slice(&offset.to_le_bytes());
            idx_zeile[4..6].copy_from_slice(&laenge.to_le_bytes());
            idx_zeile[6] = e.origin;
            idx_zeile[7..11].copy_from_slice(&crc32.to_le_bytes());
            idx_zeile[11] = e.hits;
            idx_zeile[12] = e.fails;
            idx_zeile[13] = e.kammer;
            idx_zeile[14] = e.dopa_tag;
            idx_zeile[15] = e.adre_tag;
            idx_buf.extend_from_slice(&idx_zeile);

            neue_eintraege.push(e.clone());
            neue_texte.push(t.clone());
        }

        for (name, data) in [
            ("delta.txt", txt_buf),
            ("delta.keys", key_buf),
            ("delta.future", fut_buf),
            ("delta.idx", idx_buf),
        ] {
            let ziel = self.verzeichnis.join(name);
            crate::atomar_schreiben(&ziel, data)?;
        }

        self.eintraege = neue_eintraege;
        self.texte = neue_texte;
        let entfernt = vorher.saturating_sub(self.eintraege.len());
        if entfernt > 0 || verdichtet > 0 {
            println!(
                "[AREAL:HIPPO-SCHLAF] Konsolidierung -> {entfernt} schwache/widerspruechliche Muster bereinigt, {verdichtet} Spitzen-Muster verdichtet ({} aktiv).",
                self.eintraege.len()
            );
        }
        Ok((entfernt, verdichtet))
    }

    #[allow(clippy::too_many_arguments)]
    fn anhaengen_eintrag_kammer(
        &mut self,
        key: &[u64; 16],
        zukunft_key: &[u64; 16],
        merksatz: &str,
        origin: u8,
        hits: u8,
        fails: u8,
        kammer: u8,
        dopa_tag: u8,
        adre_tag: u8,
    ) -> std::io::Result<usize> {
        if self.eintraege.len() >= self.max_muster.max(64) {
            let _ = self.synaptisches_pruning();
        }
        let zeile_text = format!("{merksatz}\n");
        let text_bytes = merksatz.as_bytes();
        let key_bytes = schreibe_1024_bit(key);
        let future_bytes = schreibe_1024_bit(zukunft_key);

        let mut f_txt = OpenOptions::new().append(true).open(self.verzeichnis.join("delta.txt"))?;
        let offset = f_txt.seek(SeekFrom::End(0))? as u32;
        f_txt.write_all(zeile_text.as_bytes())?;

        let mut f_keys = OpenOptions::new().append(true).open(self.verzeichnis.join("delta.keys"))?;
        f_keys.write_all(&key_bytes)?;

        let mut f_future = OpenOptions::new().append(true).open(self.verzeichnis.join("delta.future"))?;
        f_future.write_all(&future_bytes)?;

        let laenge = text_bytes.len().min(u16::MAX as usize) as u16;
        let crc32 = berechne_crc32(&key_bytes, &text_bytes[..laenge as usize]);

        let mut idx_zeile = [0_u8; 16];
        idx_zeile[0..4].copy_from_slice(&offset.to_le_bytes());
        idx_zeile[4..6].copy_from_slice(&laenge.to_le_bytes());
        *idx_zeile.get_mut(6).unwrap() = origin;
        idx_zeile[7..11].copy_from_slice(&crc32.to_le_bytes());
        *idx_zeile.get_mut(11).unwrap() = hits;
        *idx_zeile.get_mut(12).unwrap() = fails;
        *idx_zeile.get_mut(13).unwrap() = kammer;
        *idx_zeile.get_mut(14).unwrap() = dopa_tag;
        *idx_zeile.get_mut(15).unwrap() = adre_tag;

        let mut f_idx = OpenOptions::new().append(true).open(self.verzeichnis.join("delta.idx"))?;
        f_idx.write_all(&idx_zeile)?;

        let neue_nr = self.eintraege.len();
        self.eintraege.push(IndexEintrag {
            origin,
            hits,
            fails,
            kammer,
            dopa_tag,
            adre_tag,
            key: *key,
            zukunft_key: *zukunft_key,
        });
        self.texte.push(merksatz.to_string());
        Ok(neue_nr)
    }

    pub fn erhoehe_hits(&mut self, zeile_nr: usize) -> std::io::Result<()> {
        if let Some(e) = self.eintraege.get_mut(zeile_nr) {
            e.hits = e.hits.saturating_add(1);
            e.dopa_tag = e.dopa_tag.saturating_add(6);
            let neuer_wert = e.hits;
            let neuer_dopa = e.dopa_tag;
            self.schreibe_byte_in_idx(zeile_nr, 11, neuer_wert)?;
            self.schreibe_byte_in_idx(zeile_nr, 14, neuer_dopa)?;
        }
        Ok(())
    }

    pub fn erhoehe_fails(&mut self, zeile_nr: usize) -> std::io::Result<()> {
        if let Some(e) = self.eintraege.get_mut(zeile_nr) {
            e.fails = e.fails.saturating_add(1);
            e.adre_tag = e.adre_tag.saturating_add(8);
            let neuer_wert = e.fails;
            let neuer_adre = e.adre_tag;
            self.schreibe_byte_in_idx(zeile_nr, 12, neuer_wert)?;
            self.schreibe_byte_in_idx(zeile_nr, 15, neuer_adre)?;
        }
        Ok(())
    }

    fn schreibe_byte_in_idx(&self, zeile_nr: usize, byte_offset: u64, wert: u8) -> std::io::Result<()> {
        let mut f_idx = OpenOptions::new().write(true).open(self.verzeichnis.join("delta.idx"))?;
        f_idx.seek(SeekFrom::Start((zeile_nr as u64) * 16 + byte_offset))?;
        f_idx.write_all(&[wert])?;
        Ok(())
    }
}

fn lese_1024_bit(bytes: &[u8]) -> [u64; 16] {
    let mut key = [0_u64; 16];
    for w in 0..16 {
        key[w] = u64::from_le_bytes(bytes[w * 8..(w + 1) * 8].try_into().unwrap());
    }
    key
}

fn schreibe_1024_bit(key: &[u64; 16]) -> [u8; 128] {
    let mut bytes = [0_u8; 128];
    for w in 0..16 {
        bytes[w * 8..(w + 1) * 8].copy_from_slice(&key[w].to_le_bytes());
    }
    bytes
}

fn berechne_crc32(key_bytes: &[u8], text_bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in key_bytes.iter().chain(text_bytes.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
