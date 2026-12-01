//! Forth-inspirierter Stack-Serialisierer & 2-Bit-Dirty-Tag fuer alle Gehirn-Areale.

use std::path::Path;

/// 2-Bit-Zustandsregister fuer Persistenz (00=Ruhig, 01=Wach, 10=Akut, 11=Alarm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SpeicherTag2Bit {
    Ruhig = 0b00, // Unveraendert -> kein Disk-Write noetig
    Wach  = 0b01, // Geaendert -> atomar schreiben
    Akut  = 0b10, // Meilenstein -> sofort erzwingen
    Alarm = 0b11, // Defekt -> Rollback/Warnung
}

impl SpeicherTag2Bit {
    pub fn aus_hashes(alt_hash: u64, neu_hash: u64, erzwingen: bool) -> Self {
        if erzwingen {
            SpeicherTag2Bit::Akut
        } else if alt_hash == neu_hash && alt_hash != 0 {
            SpeicherTag2Bit::Ruhig
        } else {
            SpeicherTag2Bit::Wach
        }
    }
}

/// Forth-Stack-Packer: schiebt Schluessel, Zahlen & Hex-Register auf den Ausgabepuffer.
pub struct ForthPacker {
    buf: String,
    need_sep: bool,
    sep_char: char,
}

impl ForthPacker {
    pub fn neu() -> Self {
        Self { buf: String::with_capacity(2048), need_sep: false, sep_char: ',' }
    }

    pub fn key(&mut self, name: &str) -> &mut Self {
        self.buf.push_str(name);
        self.buf.push('=');
        self.need_sep = false;
        self.sep_char = ',';
        self
    }

    pub fn pipe(&mut self) -> &mut Self {
        self.buf.push('|');
        self.need_sep = false;
        self.sep_char = ',';
        self
    }

    pub fn str_val(&mut self, v: &str) -> &mut Self {
        if self.need_sep { self.buf.push(self.sep_char); }
        self.buf.push_str(v);
        self.need_sep = true;
        self
    }

    pub fn i32_val(&mut self, v: i32) -> &mut Self {
        if self.need_sep { self.buf.push(self.sep_char); }
        self.buf.push_str(&v.to_string());
        self.need_sep = true;
        self
    }

    pub fn u32_val(&mut self, v: u32) -> &mut Self {
        if self.need_sep { self.buf.push(self.sep_char); }
        self.buf.push_str(&v.to_string());
        self.need_sep = true;
        self
    }

    pub fn usize_val(&mut self, v: usize) -> &mut Self {
        if self.need_sep { self.buf.push(self.sep_char); }
        self.buf.push_str(&v.to_string());
        self.need_sep = true;
        self
    }

    pub fn i32_slice(&mut self, vals: &[i32]) -> &mut Self {
        self.sep_char = ',';
        for &v in vals { self.i32_val(v); }
        self
    }

    pub fn u32_slice(&mut self, vals: &[u32]) -> &mut Self {
        self.sep_char = ',';
        for &v in vals { self.u32_val(v); }
        self
    }

    pub fn hex64_slice(&mut self, vals: &[u64]) -> &mut Self {
        self.sep_char = ':';
        for &v in vals {
            if self.need_sep { self.buf.push(':'); }
            self.buf.push_str(&format!("{v:016x}"));
            self.need_sep = true;
        }
        self.sep_char = ',';
        self
    }

    pub fn nl(&mut self) -> &mut Self {
        self.buf.push('\n');
        self.need_sep = false;
        self
    }

    /// 64-Bit FNV-1a Pruefsumme fuer den 2-Bit-Dirty-Check.
    pub fn fnv1a_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for &b in self.buf.as_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h.max(1)
    }

    /// Schreibt nur dann atomar auf Disk, wenn der 2-Bit-Tag != Ruhig ist.
    pub fn commit_mit_tag(&self, pfad: &Path, letzter_hash: &mut u64, erzwingen: bool) -> std::io::Result<SpeicherTag2Bit> {
        let neu_hash = self.fnv1a_hash();
        let tag = SpeicherTag2Bit::aus_hashes(*letzter_hash, neu_hash, erzwingen);
        if tag == SpeicherTag2Bit::Ruhig && pfad.exists() {
            return Ok(SpeicherTag2Bit::Ruhig);
        }
        crate::atomar_schreiben(pfad, &self.buf)?;
        *letzter_hash = neu_hash;
        Ok(tag)
    }

    pub fn commit_atomar(&self, pfad: &Path) -> std::io::Result<()> {
        crate::atomar_schreiben(pfad, &self.buf)
    }
}

/// Forth-Stack-Reader: zerlegt eine Zeile Schritt fuer Schritt ueber `|`, `,` und `:`.
pub struct ForthReader<'a> {
    rest: &'a str,
}

impl<'a> ForthReader<'a> {
    pub fn neu(zeile: &'a str) -> Self {
        Self { rest: zeile }
    }

    pub fn next_pipe(&mut self) -> &'a str {
        if let Some((vor, nach)) = self.rest.split_once('|') {
            self.rest = nach;
            vor.trim()
        } else {
            let out = self.rest.trim();
            self.rest = "";
            out
        }
    }

    pub fn next_u32(&mut self, default: u32) -> u32 {
        self.next_pipe().parse().unwrap_or(default)
    }

    pub fn next_usize(&mut self, default: usize) -> usize {
        self.next_pipe().parse().unwrap_or(default)
    }

    pub fn next_i32_vec(&mut self) -> Vec<i32> {
        self.next_pipe().split(',').filter_map(|s| s.trim().parse().ok()).collect()
    }

    pub fn next_u32_vec(&mut self) -> Vec<u32> {
        self.next_pipe().split(',').filter_map(|s| s.trim().parse().ok()).collect()
    }

    pub fn next_hex64_vec(&mut self) -> Vec<u64> {
        self.next_pipe().split(':').filter_map(|h| u64::from_str_radix(h.trim(), 16).ok()).collect()
    }
}
