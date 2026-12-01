//! Ebene 4: Brems-, Schutz- und Erholungs-Pool (Stoppen, Atempause, Ducken).

use nca_core::{ZELLEN, Zustand2Bit};
use crate::hippocampus::delta_store::EchoTreffer;
use crate::sinne_thalamus::LatestSnapshot;
use super::gemeinsam::kammer_io::addiere_kanal_reiz;

pub fn steuere_bremse_und_schutz(
    snap: &LatestSnapshot,
    reiz: &mut [i32; ZELLEN],
    gaba_daempfung: i32,
) {
    if gaba_daempfung > 0
        && snap.auf_boden
        && snap.sektoren.vorderraum == Zustand2Bit::Ruhig
        && snap.sektoren.fuss_gegner == Zustand2Bit::Ruhig
    {
        let bremse = (gaba_daempfung / 2).max(1);
        addiere_kanal_reiz(reiz, 1, -bremse);
        addiere_kanal_reiz(reiz, 2, -bremse);
        addiere_kanal_reiz(reiz, 4, -bremse);
    }
    if snap.sektoren.kopf_oben != Zustand2Bit::Ruhig {
        addiere_kanal_reiz(reiz, 0, 5);
        addiere_kanal_reiz(reiz, 2, -6);
    }
}

pub fn pruefe_atempause(
    snap: &LatestSnapshot,
    echos: &[EchoTreffer],
    erholt_sich: bool,
    orts_hinweis: (i32, i32, i32),
) -> bool {
    let starkes_echo = echos.iter().any(|e| e.hits >= 2);
    erholt_sich
        && !starkes_echo
        && orts_hinweis.1 < 3
        && snap.auf_boden
        && snap.sektoren.fuss_gegner != Zustand2Bit::Alarm
}
