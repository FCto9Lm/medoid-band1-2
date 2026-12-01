//! 100% freie 2D-NCA-Oekologie mit 3 kommunizierenden Medoid-Organismen & 32-Bit Vektorenhuelle.

mod organismus;
mod welt_gitter;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use organismus::BioWesen;
use welt_gitter::{Materie, NcaOekologie, WELT_B, WELT_H};

fn finde_freien_start(welt: &NcaOekologie, wunsch_x: usize) -> (usize, usize) {
    let x = wunsch_x % WELT_B;
    for y in 8..(WELT_H - 6) {
        if welt.zellen[y * WELT_B + x].materie == Materie::Aether
            && welt.zellen[(y + 1) * WELT_B + x].materie == Materie::Substrat
        {
            return (x, y);
        }
    }
    (x, WELT_H - 7)
}

fn zeichne_aquarium(welt: &NcaOekologie, wesen: &[BioWesen; 3], start_zeit: Instant) {
    let mut out = String::with_capacity(16_384);
    out.push_str("\x1b[H");
    let hz = welt.takt as f64 / start_zeit.elapsed().as_secs_f64().max(0.01);
    out.push_str(&format!(
        "\x1b[1;36m╔══════════════════════════════════════════════════════════════════════════════════════════════════════╗\x1b[0m\n"
    ));
    out.push_str(&format!(
        "\x1b[1;36m║\x1b[0m  \x1b[1mMEDOID-WELT (100% Freeware NCA-Oekologie)\x1b[0m  │  Takt={:06} ({:5.1} Hz)  │  3 Wesen + 32-Bit Vektorenhuelle  \x1b[1;36m║\x1b[0m\n",
        welt.takt, hz
    ));
    out.push_str(&format!(
        "\x1b[1;36m╚══════════════════════════════════════════════════════════════════════════════════════════════════════╝\x1b[0m\n"
    ));

    // Kamera folgt dem Schwerpunkt der 3 Organismen (Fenster = 104 Spalten x 34 Zeilen)
    let cam_x = ((wesen[0].x + wesen[1].x + wesen[2].x) / 3).saturating_sub(52);
    for wy in 30..64 {
        out.push_str("  \x1b[36m│\x1b[0m");
        for dx in 0..104 {
            let wx = (cam_x + dx) % WELT_B;
            if let Some(w) = wesen.iter().find(|w| w.x == wx && w.y == wy) {
                let (col, sym) = match w.id {
                    1 => ("\x1b[1;96m", "A"),
                    2 => ("\x1b[1;95m", "B"),
                    _ => ("\x1b[1;92m", "G"),
                };
                out.push_str(col);
                out.push_str(sym);
                out.push_str("\x1b[0m");
                continue;
            }
            let z = welt.zellen[wy * WELT_B + wx];
            match z.materie {
                Materie::Substrat => {
                    if z.dichte >= 12 { out.push_str("\x1b[37m█\x1b[0m"); }
                    else { out.push_str("\x1b[90m▓\x1b[0m"); }
                }
                Materie::Spore => out.push_str("\x1b[1;93m✦\x1b[0m"),
                Materie::Glut => out.push_str("\x1b[1;91m▲\x1b[0m"),
                Materie::Aether => {
                    if z.huelle_staerke >= 5 {
                        let c = match z.huelle_sender { 1 => "\x1b[36m·\x1b[0m", 2 => "\x1b[35m·\x1b[0m", _ => "\x1b[32m·\x1b[0m" };
                        out.push_str(c);
                    } else {
                        out.push(' ');
                    }
                }
            }
        }
        out.push_str("\x1b[36m│\x1b[0m\n");
    }

    out.push_str("  \x1b[36m├──────────────────────────────────────────────────────────────────────────────────────────────────────┤\x1b[0m\n");
    for w in wesen {
        let rx = match w.empfangenes_signal_von {
            1 => "\x1b[1;36mRX<-Alpha\x1b[0m",
            2 => "\x1b[1;35mRX<-Beta \x1b[0m",
            3 => "\x1b[1;32mRX<-Gamma\x1b[0m",
            _ => "\x1b[2mRX:--    \x1b[0m",
        };
        out.push_str(&format!(
            "  \x1b[1m{:<5}\x1b[0m (x={:3},y={:2}) │ Sporen={:3} │ Akt={:<4} │ {} │ Huelle=0x{:08X} │ {}\n",
            w.name, w.x, w.y, w.sporen_gesammelt, w.letzte_aktion, rx, w.letzter_anker_u32, w.letzter_gedanke
        ));
    }
    print!("{out}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_takte: u64 = args.windows(2).find(|w| w[0] == "--takte").and_then(|w| w[1].parse().ok()).unwrap_or(0);
    let speicher_dir = PathBuf::from("GEHIRN/areale/hippocampus/delta_nca_welt");
    let _ = std::fs::create_dir_all(&speicher_dir);

    let mut welt = NcaOekologie::neu(42);
    let (ax, ay) = finde_freien_start(&welt, 32);
    let (bx, by) = finde_freien_start(&welt, 48);
    let (gx, gy) = finde_freien_start(&welt, 64);

    let mut wesen = [
        BioWesen::neu(1, "Alpha", ax, ay, &speicher_dir),
        BioWesen::neu(2, "Beta", bx, by, &speicher_dir),
        BioWesen::neu(3, "Gamma", gx, gy, &speicher_dir),
    ];

    print!("\x1b[2J");
    let start_zeit = Instant::now();
    loop {
        welt.takte_physik();
        for w in &mut wesen {
            w.takte_in_welt(&mut welt);
        }
        if welt.takt % 2 == 0 {
            zeichne_aquarium(&welt, &wesen, start_zeit);
            std::thread::sleep(Duration::from_millis(33));
        }
        if max_takte > 0 && welt.takt >= max_takte {
            break;
        }
    }
}
