//! Die sechs biologisch getrennten Gehirn-Areale von Medoid (Band 2 / Mario)
//! plus die zentrale Chemotaxis-Schicht (`chemie`).

pub mod basalganglien;
pub mod bus_linker;
pub mod forth_io;
pub mod speicher_io;
pub mod broca;
pub mod chemie;
pub mod hippocampus;
pub mod motorischer_kortex;
pub mod praefrontaler_kortex;
pub mod sinne_thalamus;

pub fn atomar_schreiben(pfad: &std::path::Path, inhalt: impl AsRef<[u8]>) -> std::io::Result<()> {
    let mut tmp = pfad.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp_pfad = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp_pfad, inhalt)?;
    std::fs::rename(&tmp_pfad, pfad)
}
