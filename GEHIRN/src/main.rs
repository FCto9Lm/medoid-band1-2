use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;

use areale::bus_linker::{BUS_MOTORIK, BUS_PFC, BrainfuckBusLinker};
use areale::basalganglien::{Basalganglien, BewertungsEvent, VitalTelemetrie};
use areale::broca::BrocaAreal;
use areale::hippocampus::Hippocampus;
use areale::motorischer_kortex::{MotorischerKortex, maske_zu_code, maske_zu_welt_id};
use areale::praefrontaler_kortex::medoid_config::MedoidConfig;
use areale::praefrontaler_kortex::PraefrontalerKortex;
use areale::sinne_thalamus::{SinneThalamus, WeltSinnesPaket};
use nca_core::ZELLEN;

fn socket_pfad() -> String { std::env::var("MEDOID_SOCKET").unwrap_or_else(|_| "/tmp/medoid_mario.sock".to_string()) }

struct WeltNachricht {
    x_pos: i32,
    x_screen: i32,
    y_fuss: i32,
    delta_x: i32,
    delta_y: i32,
    auf_boden: bool,
    status_code: u8,
    status_wechsel: i32,
    delta_life: i32,
    delta_score: i32,
    delta_coins: i32,
    time: i32,
    flag_get: bool,
    retina_k1_kanten: [i32; ZELLEN],
    retina_k2_bewegung: [i32; ZELLEN],
    retina_k3_salienz: [i32; ZELLEN],
    retina_k4_fovea: [i32; ZELLEN],
    retina_k4_farbton: [i32; ZELLEN],
    akustik_16: [i32; 16],
}

fn lese_binaer_frame(r: &mut impl Read) -> Option<WeltNachricht> {
    let mut buf = [0_u8; 5208];
    r.read_exact(&mut buf).ok()?;
    let i32_at = |idx: usize| -> i32 {
        let o = idx * 4;
        i32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]])
    };
    let mut k1 = [0_i32; ZELLEN];
    let mut k2 = [0_i32; ZELLEN];
    let mut k3 = [0_i32; ZELLEN];
    let mut k4 = [0_i32; ZELLEN];
    let mut ft = [0_i32; ZELLEN];
    let mut ak = [0_i32; 16];
    for i in 0..ZELLEN {
        k1[i] = i32::from(buf[72 + i]);
        k2[i] = i32::from(buf[72 + 1024 + i]);
        k3[i] = i32::from(buf[72 + 2048 + i]);
        k4[i] = i32::from(buf[72 + 3072 + i] as i8);
        ft[i] = i32::from(buf[72 + 4096 + i]);
    }
    for i in 0..16 {
        ak[i] = i32::from(buf[72 + 5120 + i]);
    }
    Some(WeltNachricht {
        x_pos: i32_at(0),
        x_screen: i32_at(1),
        y_fuss: i32_at(2),
        delta_x: i32_at(3),
        delta_y: i32_at(4),
        auf_boden: i32_at(5) != 0,
        status_code: i32_at(6).clamp(0, 3) as u8,
        status_wechsel: i32_at(7),
        delta_life: i32_at(8),
        delta_score: i32_at(9),
        delta_coins: i32_at(10),
        time: i32_at(11),
        flag_get: i32_at(12) != 0,
        retina_k1_kanten: k1,
        retina_k2_bewegung: k2,
        retina_k3_salienz: k3,
        retina_k4_fovea: k4,
        retina_k4_farbton: ft,
        akustik_16: ak,
    })
}

fn lese_erschoepfung_tod_toml() -> bool { std::fs::read_to_string("SYSTEM/welt/training.toml").map_or(false, |s| s.lines().any(|z| { let z = z.trim(); !z.starts_with('#') && z.starts_with("erschoepfung_tod") && z.contains("true") })) }

fn main() -> Result<(), String> {
    let basis = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cfg = MedoidConfig::laden(basis.join("config.toml"));

    println!("=== Medoid-Organismus startet (Reiner 30-Hz-Organismus) ===");

    let lex_pfad = std::env::var("MEDOID_LEXICON").map(PathBuf::from).unwrap_or_else(|_| basis.join("areale/broca/learned_lexicon.json"));
    let delta_dir = std::env::var("MEDOID_SAVE_DIR").map(PathBuf::from).unwrap_or_else(|_| basis.join("areale/hippocampus/delta_mario"));

    let mut broca = BrocaAreal::oeffnen(&lex_pfad)?;
    let mut pfc = PraefrontalerKortex::neu();
    let mut bus_linker = BrainfuckBusLinker::neu();
    let pfc_sinn_pfad = delta_dir.join("pfc_sinn.dat");
    let basal_sinn_pfad = delta_dir.join("basal_sinn.dat");
    let _ = pfc.lade_pfc_gedaechtnis(&pfc_sinn_pfad);
    println!("1) Broca-Skelett bereit (32 verifizierte Anker + Symbol-Lexikon).");

    let mut hippocampus = Hippocampus::oeffnen(&delta_dir, cfg.max_dist_kammer).map_err(|e| e.to_string())?;
    hippocampus.max_dist_verbrannt = cfg.max_dist_verbrannt;
    hippocampus.max_dist_verankert = cfg.max_dist_verankert;
    hippocampus.delta_store.duplikat_radius = cfg.duplikat_radius;
    hippocampus.delta_store.move_schutz_hits = cfg.move_schutz_hits;
    hippocampus.fovea_transfer_dist = cfg.fovea_transfer_dist;
    hippocampus.delta_store.fovea_sperr_fails = cfg.fovea_sperr_fails;
    hippocampus.zukunft_horizont_takte = cfg.zukunft_horizont_takte;
    hippocampus.max_bank_klone = cfg.max_klone;
    hippocampus.klon_distanz = cfg.klon_distanz;
    hippocampus.klon_kopplung = cfg.klon_kopplung;
    hippocampus.klon_echo_bonus = cfg.klon_echo_bonus;
    hippocampus.delta_store.max_muster = cfg.max_muster;
    let hippo_sinn_pfad = delta_dir.join("hippo_sinn.dat");
    let orts_karte_pfad = delta_dir.join("orts_karte.dat");
    let geladene_orte = hippocampus.lade_orts_karte(&orts_karte_pfad);
    if geladene_orte > 0 {
        println!("   -> Kognitive Landkarte aktiv ({} markierte Raum-Sektoren geladen).", geladene_orte);
    }
    let geladene_hippo_klone = hippocampus.lade_hippo_gedaechtnis(&hippo_sinn_pfad);
    if geladene_hippo_klone > 0 {
        println!("   -> Hippocampus-Klonbaenke aktiv ({} Resonanz-Baenke geladen).", geladene_hippo_klone);
    }
    println!("2) Stiller Hippocampus-Tresor offen ({} Erinnerungen | 30-Hz-Echtzeit).", hippocampus.delta_store.anzahl());

    let _ = fs::remove_file(&socket_pfad());
    let listener = UnixListener::bind(&socket_pfad())
        .map_err(|e| format!("Socket {} konnte nicht geoeffnet werden: {e}", socket_pfad()))?;
    println!("3) Warte auf Spielwelt unter {} ...", socket_pfad());

    let (stream, _) = listener.accept().map_err(|e| e.to_string())?;
    println!("4) Spielwelt verbunden! Reiner 30-Hz-Organismus-Loop laeuft.");

    let mut reader = stream.try_clone().map_err(|e| e.to_string())?;
    let mut level_start_schlaf_takte: u8 = 15;
    let mut aktuelles_level_nr: usize = 0;
    let mut war_flag_get = false;
    let mut war_auf_boden = true;
    let mut war_vorderraum_blockiert = false;
    let mut writer = stream;

    let sinn_pfad = delta_dir.join("thalamus_sinn.dat");
    let mut thalamus = SinneThalamus::neu();
    thalamus.unheil_schwelle = cfg.unheil_schwelle;
    thalamus.segen_schwelle = cfg.segen_schwelle;
    thalamus.kontakt_radius = cfg.kontakt_radius;
    thalamus.nur_bewegte_unheil = cfg.nur_bewegte_unheil;
    thalamus.entwarnung_takte = cfg.entwarnung_takte;
    thalamus.erleichterung_faktor = cfg.erleichterung_faktor;
    let (geladene_rot, geladene_gold) = thalamus.lade_sinn_gedaechtnis(&sinn_pfad);
    println!("   -> Thalamus-Farbgedaechtnis aktiv ({geladene_rot} Rot-Klassen, {geladene_gold} Gold-Klassen geladen).");

    let mut basalganglien = Basalganglien::neu();
    let _ = basalganglien.lade_basal_gedaechtnis(&basal_sinn_pfad);
    basalganglien.rueckblick_takte = cfg.rueckblick_takte;
    basalganglien.stillstand_limit_takte = cfg.stillstand_limit_takte;
    basalganglien.lob_impuls = cfg.lob_impuls;
    basalganglien.tadel_impuls = cfg.tadel_impuls;
    basalganglien.lob_landung = cfg.lob_landung;
    basalganglien.lob_punkte = cfg.lob_punkte;
    basalganglien.lob_muenzen = cfg.lob_muenzen;
    basalganglien.lob_powerup = cfg.lob_powerup;
    basalganglien.lob_ziel = cfg.lob_ziel;
    basalganglien.lob_kausal_ausloeser = cfg.lob_kausal_ausloeser;

    let mut lob_anzahl = 0_u64;
    let mut tadel_anzahl = 0_u64;
    let mut motorik = MotorischerKortex::neu();
    motorik.energie_pause_start = cfg.energie_pause_start;
    motorik.energie_pause_ende = cfg.energie_pause_ende;
    motorik.energie_erholung_takt = cfg.energie_erholung_takt;
    motorik.energie_sprung_kosten = cfg.energie_sprung_kosten;
    motorik.energie_lob_schub = cfg.energie_lob_schub;
    motorik.energie_tadel_abzug = cfg.energie_tadel_abzug;
    motorik.neugier_teiler = cfg.neugier_teiler;
    motorik.wut_verstaerkung = cfg.wut_verstaerkung;
    motorik.wut_abbau_schritt = cfg.wut_abbau_schritt;
    motorik.gaba_daempfung = cfg.gaba_daempfung;
    motorik.max_klone = cfg.max_klone;
    motorik.klon_distanz = cfg.klon_distanz;
    motorik.energie_lauf_schub = cfg.energie_lauf_schub;
    motorik.klon_neugier_min = cfg.klon_neugier_min;
    motorik.klon_mutation_takte = cfg.klon_mutation_takte;
    motorik.klon_mutation_streuung = cfg.klon_mutation_streuung;
    motorik.botenstoff_min = cfg.botenstoff_min;
    motorik.botenstoff_max = cfg.botenstoff_max;
    let motor_sinn_pfad = delta_dir.join("motor_sinn.dat");
    let geladene_klone = motorik.lade_motor_gedaechtnis(&motor_sinn_pfad);
    if geladene_klone > 0 {
        println!("   -> Motor-Raumgedaechtnis aktiv ({} geklonte Kontext-Raeume geladen).", geladene_klone);
    }
    let mut letzter_impuls = 0_i32;
    let mut letzter_vorher_key = [0_u64; 16];
    let mut anker_x_main = 0_i32;
    let mut ort_stillstand_takte = 0_u32;

    while let Some(msg) = lese_binaer_frame(&mut reader) {
        {
            let mut paket = baue_sinnespaket(&msg);
            paket.energie = motorik.energie;
            paket.wut = motorik.wut;
            paket.neugier = motorik.neugier;
            paket.aktiver_klon = motorik.aktiver_klon;
            let erschoepft_tod = motorik.energie == 0 && lese_erschoepfung_tod_toml() && ort_stillstand_takte >= 8;
            if msg.delta_life < 0 || erschoepft_tod {
                thalamus.neues_leben();
                pfc.registriere_tod(msg.x_pos);
            }
            let basis_boten = motorik
                .klone
                .get(motorik.aktiver_klon)
                .map(|klon| [
                    klon.botenstoffe.first().copied().unwrap_or(100),
                    klon.botenstoffe.get(1).copied().unwrap_or(100),
                    klon.botenstoffe.get(2).copied().unwrap_or(100),
                    klon.botenstoffe.get(3).copied().unwrap_or(100),
                    klon.botenstoffe.get(4).copied().unwrap_or(100),
                ])
                .unwrap_or([100; 5]);
            let pfc_boten = pfc.verarbeite_30hz(
                msg.x_pos,
                motorik.letzte_maske,
                thalamus.stimmungs_nachklang,
                basis_boten,
            );
            let bus_slot = if !msg.auf_boden || motorik.wut >= 4 { 1 }
                else if pfc.takte_ohne_fortschritt >= 18 { 3 }
                else if pfc.aktiver_klon.is_some() { 2 }
                else { 0 };
            let bus_eingaenge = [
                (motorik.energie / 10).min(15) as u8,
                (thalamus.stimmungs_nachklang.abs() / 8).min(15) as u8,
                (hippocampus.vorhersage_ok % 16) as u8,
                if broca.hebbian.ketten.is_empty() { 1 } else { 4 },
                if pfc.aktiver_klon.is_some() { 4 } else { 1 },
                (motorik.neugier as u8).min(15),
            ];
            let bus_band = bus_linker.takte_bus(&bus_eingaenge, bus_slot);
            if thalamus.stimmungs_nachklang < -20 { bus_linker.mutiere_bus(bus_slot, thalamus.takt_nr); }
            motorik.neugier = (motorik.neugier + pfc.neugier_schub + i32::from(bus_band[BUS_MOTORIK] / 4)).clamp(1, 7);
            if bus_band[BUS_PFC] >= 4 && pfc.innen_fokus_takte == 0 {
                pfc.neugier_schub = (pfc.neugier_schub + 1).min(3);
            }
            if pfc.innen_fokus_takte > 0 && pfc.innen_fokus_takte % 4 == 0 {
                let _ = hippocampus.verknuepfe_zukunfts_ketten();
                broca.konsolidiere_ruhezustand();
            }
            motorik.pfc_plan_maske = pfc.aktiver_plan_maske();
            let vorher_welt = thalamus.aktive_welt;
            let vorher_wut = motorik.wut;
            let vorher_stimmung = thalamus.stimmungs_nachklang;
            let mut snap = thalamus.verarbeite_takt(&paket, letzter_impuls);
            broca.setze_welt_klon(thalamus.aktive_welt);
            let e_ruhe_g = areale::chemie::gauss_mitte_promille(motorik.energie, 80, 35);
            motorik.gaba_daempfung = (cfg.gaba_daempfung + ((1000 - e_ruhe_g) / 350)).clamp(1, 5);
            // 1. Eingang / Ausgang gefunden (Welten-Wechsel, z.B. Geheimraum rein/raus)
            if thalamus.aktive_welt != vorher_welt {
                let entdecker_lob = areale::chemie::verstaerke_phi(21);
                motorik.chemotaxis_impuls(entdecker_lob);
                thalamus.stimmungs_nachklang = (thalamus.stimmungs_nachklang + entdecker_lob).clamp(-89, 89);
                let durchgang_akt = maske_zu_code(if motorik.letzte_maske != 0 { motorik.letzte_maske } else { 1 });
                if letzter_vorher_key.iter().any(|&w| w != 0) {
                    let _ = hippocampus.lerne_erfolg(
                        &letzter_vorher_key,
                        &snap.gegenwart_key_1024,
                        motorik.aktiver_klon,
                        &format!("portal-durchgang -> {durchgang_akt}"),
                        &durchgang_akt,
                    );
                    let z = hippocampus.delta_store.anzahl().saturating_sub(1);
                    let _ = hippocampus.delta_store.erhoehe_hits(z);
                    let _ = hippocampus.delta_store.verfestige_mit_botenstoffen(z, 140, 100);
                }
                lob_anzahl += 1;
            }
            // 2. Catharsis / Erleichterung nach ueberwundener Frust-Passage
            if (vorher_wut >= 6 && motorik.wut < vorher_wut)
                || (vorher_stimmung <= -21 && thalamus.stimmungs_nachklang > vorher_stimmung + 5)
            {
                let erloesung = areale::chemie::verstaerke_phi(13);
                motorik.chemotaxis_impuls(erloesung);
                lob_anzahl += 1;
            }
            if msg.flag_get && !war_flag_get {
                aktuelles_level_nr = (aktuelles_level_nr + 1).min(31);
            }
            war_flag_get = msg.flag_get;
            let basis_lvl = ((aktuelles_level_nr * 4) + thalamus.aktive_welt).min(31);
            let ziel_karten_slot = (snap.status_code as usize) * 32 + basis_lvl;
            hippocampus.setze_level_karte(ziel_karten_slot);
            motorik.orts_hinweis = hippocampus.orts_vorausschau(snap.x_pos);
            let routen_pfad = hippocampus.routen_pfad(snap.x_pos);
            if (snap.x_pos - anker_x_main).abs() >= 6 {
                anker_x_main = snap.x_pos;
                ort_stillstand_takte = 0;
            } else {
                ort_stillstand_takte = ort_stillstand_takte.saturating_add(1);
            }
            pfc.simuliere_route_auf_karte(ziel_karten_slot, snap.x_pos, &routen_pfad);
            // Bei laengerem Stillstand (> 34 Takte) tritt der hektische PFC-Sprungbogen zurueck -> Ruhe bewahren & umgucken
            let ort_stabil_g = areale::chemie::gauss_mitte_promille(ort_stillstand_takte.min(120) as i32, 0, 28);
            motorik.pfc_plan_maske = if ort_stabil_g < 450 {
                None
            } else {
                pfc.aktiver_plan_maske()
            };
            if motorik.pfc_plan_maske.is_some() && !motorik.klone.is_empty() {
                let ziel_boten: Vec<[i32; 4]> = motorik.klone.iter().map(|k| k.botenstoffe).collect();
                let pfc_sig = [pfc_boten[0], pfc_boten[1], pfc_boten[2], pfc_boten[3]];
                if let Some(partner_idx) = areale::chemie::finde_chemotaxis_partner(
                    pfc.aktiver_klon.unwrap_or(0),
                    &pfc_sig,
                    &ziel_boten,
                ) {
                    if partner_idx != motorik.aktiver_klon {
                        motorik.ko_klon = Some(partner_idx);
                    }
                }
            }

            hippocampus.aktive_botenstoffe = pfc_boten;
            let vorher_ok = hippocampus.vorhersage_status().0;
            let (echos, warnungen, verbrannt, ueberraschung) = hippocampus.erinnere_lage(&snap.gegenwart_key_1024, motorik.aktiver_klon);
            let (jetzt_ok, jetzt_ueb, letzte_abw) = hippocampus.vorhersage_status();
            let erwartung_erfuellt = jetzt_ok > vorher_ok;
            let vorderraum_jetzt_blockiert = snap.sektoren.vorderraum != nca_core::Zustand2Bit::Ruhig;
            let hindernis_passiert = war_vorderraum_blockiert && !vorderraum_jetzt_blockiert;
            pfc.melde_ereignis_uebergang(
                !war_auf_boden,
                snap.auf_boden,
                hindernis_passiert,
                erwartung_erfuellt,
                snap.x_pos,
            );
            war_auf_boden = snap.auf_boden;
            war_vorderraum_blockiert = vorderraum_jetzt_blockiert;
            if erwartung_erfuellt {
                println!("[AREAL:HIPPO-30Hz t={}] ERWARTUNG ERFUELLT (ok={}, abw={})", snap.takt_nr, jetzt_ok, letzte_abw);
                motorik.erwartungs_impuls(true);
                thalamus.stimmungs_nachklang += areale::chemie::homoeostase_schritt(thalamus.stimmungs_nachklang, 0, 21);
            } else if ueberraschung {
                println!("[AREAL:HIPPO-30Hz t={}] UEBER-RASCHUNG! (abw={}, ueb={})", snap.takt_nr, letzte_abw, jetzt_ueb);
                motorik.erwartungs_impuls(false);
            }
            let treffer = echos.first().cloned();
            let echo_aktion = treffer.as_ref().map(|t| t.aktion_wort.clone());
            let treffer_zeile = treffer.as_ref().map(|t| t.zeile_nr);
            snap.echo_treffer = treffer.clone();

            if let Some(ref tr) = treffer {
                let alt_liste: Vec<String> = echos
                    .iter()
                    .skip(1)
                    .take(2)
                    .map(|e| format!("{}(h={})", e.aktion_wort, e.hits))
                    .collect();
                let warn_liste: Vec<String> = warnungen
                    .iter()
                    .take(2)
                    .map(|w| format!("{}(f={},d={})", w.aktion_wort, w.fails, w.gewichteter_abstand))
                    .collect();
                println!(
                    "[AREAL:HIPPO-30Hz t={}] ECHO({})='{}' [dist={}, h={}/f={}, kette={} ({})] | parallel={:?} | warn={:?} | verb={:?}",
                    snap.takt_nr,
                    tr.quelle_typ,
                    tr.aktion_wort,
                    tr.gewichteter_abstand,
                    tr.hits,
                    tr.fails,
                    tr.ketten_laenge,
                    tr.ketten_pfad,
                    alt_liste,
                    warn_liste,
                    verbrannt
                );
            } else if !verbrannt.is_empty() || !warnungen.is_empty() {
                let warn_liste: Vec<String> = warnungen
                    .iter()
                    .take(2)
                    .map(|w| format!("{}(f={},d={})", w.aktion_wort, w.fails, w.gewichteter_abstand))
                    .collect();
                println!(
                    "[AREAL:HIPPO-30Hz t={}] SPERRE warn={:?} | verb={:?} | Sek(fuss={:?},geg={:?},vorn={:?})",
                    snap.takt_nr,
                    warn_liste,
                    verbrannt,
                    snap.sektoren.fuss_vorne,
                    snap.sektoren.fuss_gegner,
                    snap.sektoren.vorderraum
                );
            }

            broca.aktive_botenstoffe = pfc_boten;
            let anker = broca.anker_fuer_kolumnen(&snap.kolumnen);
            let symbol = BrocaAreal::erkenne_symbol(&snap.sektoren, motorik.orts_hinweis);
            if snap.auf_boden && motorik.letzte_maske == 1 && thalamus.stimmungs_nachklang < 0 && snap.takt_nr % 8 == 0 {
                thalamus.stimmungs_nachklang += 1;
            }
            let mut zustand_tag = if symbol == "clear" {
                anker.join("-")
            } else {
                format!("{}@{symbol}", anker.join("-"))
            };
            if let Some(broca_kette) = broca.aktive_kette_fuer_kolumnen(&snap.kolumnen) {
                zustand_tag.push_str(&format!("[chain:{broca_kette}]"));
            }
            pfc.merke_plan_kontext(snap.gegenwart_key_1024);
            if erwartung_erfuellt {
                zustand_tag.push_str("-predict-ok");
            } else if ueberraschung {
                zustand_tag.push_str("-surprise");
            }

            let tel = VitalTelemetrie {
                x_pos: msg.x_pos,
                y_fuss: msg.y_fuss,
                delta_x: msg.delta_x,
                delta_life: msg.delta_life,
                delta_score: msg.delta_score,
                delta_coins: msg.delta_coins,
                status_wechsel: msg.status_wechsel,
                auf_boden: msg.auf_boden,
                flag_get: msg.flag_get,
            };
            let fallback_code = areale::motorischer_kortex::maske_zu_code(motorik.letzte_maske);
            let aktions_stichwort = echo_aktion.as_deref().unwrap_or(&fallback_code);

            let klon_boten = motorik
                .klone
                .get(motorik.aktiver_klon)
                .map(|k| k.botenstoffe)
                .unwrap_or([100, 100, 100, 100]);
            let k_slot = (thalamus.aktive_welt * 3 + (snap.status_code as usize) + (snap.sektoren.vorderraum as usize)) % 16;
            basalganglien.synchronisiere_klon(k_slot, klon_boten);
            basalganglien.aktive_botenstoffe = pfc_boten;
            let (impuls, notfall_ausweichen, event_opt) = basalganglien.bewerte_30hz(
                &tel,
                &snap,
                &zustand_tag,
                aktions_stichwort,
                treffer_zeile,
            );
            let meta_isa = areale::chemie::MetaIsa1Bit::aus_impuls(
                impuls,
                pfc.modus == areale::praefrontaler_kortex::ExekutivModus::Exploration,
                thalamus.stimmungs_nachklang >= 24,
            );
            thalamus.verarbeite_wert_impuls(impuls);
            broca.bewerte_meta_isa(meta_isa, &anker, &snap.kolumnen);
            hippocampus.aktualisiere_orts_karte(snap.x_pos, snap.auf_boden, impuls, notfall_ausweichen);
            if snap.takt_nr % 150 == 0 || impuls != 0 {
                let _ = hippocampus.speichere_orts_karte(&orts_karte_pfad);
            }
        if impuls != 0 {
            let _ = thalamus.speichere_sinn_gedaechtnis(&sinn_pfad);
    let _ = motorik.speichere_motor_gedaechtnis(&motor_sinn_pfad);
            let _ = hippocampus.speichere_hippo_gedaechtnis(&hippo_sinn_pfad);
            let _ = broca.speichere_alle_lexika(&lex_pfad);
        }
            letzter_impuls = impuls;
            motorik.chemotaxis_impuls(impuls);
            pfc.bewerte_meta_isa(meta_isa, msg.x_pos);
            if let Some((kette_name, start_key, ziel_m)) = pfc.entnehme_bewaehrte_kette() {
                let ziel_akt = format!("M{:02X}", ziel_m & 0x1F);
                broca.lerne_handlungskette(&kette_name, &anker, &snap.kolumnen);
                let _ = broca.speichere_alle_lexika(&lex_pfad);
                let merksatz = format!("chain [{kette_name}] -> {ziel_akt}");
                let _ = hippocampus.lerne_erfolg(
                    &start_key,
                    &snap.gegenwart_key_1024,
                    motorik.aktiver_klon,
                    &merksatz,
                    &ziel_akt,
                );
                let _ = hippocampus.speichere_hippo_gedaechtnis(&hippo_sinn_pfad);
                println!("[AREAL:PFC->BROCA+HIPPO] Kette verankert: '{merksatz}' (anker={})", anker.join("-"));
            }
            if impuls != 0 || snap.takt_nr % 60 == 0 {
                let _ = pfc.speichere_pfc_gedaechtnis(&pfc_sinn_pfad);
                let _ = basalganglien.speichere_basal_gedaechtnis(&basal_sinn_pfad);
            }
            let (akt_dopa, akt_adre) = motorik
                .klone
                .get(motorik.aktiver_klon)
                .map(|k| (k.botenstoffe[0], k.botenstoffe[1]))
                .unwrap_or((100, 100));

            // Stoffwechsel-Oekonomie: Muenzen, Block-Anklopfen (Punkte) & Pilz/Stern laden Lebensenergie auf
            let beute_energie = (msg.delta_coins.max(0) * 8)
                + (if msg.delta_score > 0 { 12 } else { 0 })
                + (if msg.status_wechsel > 0 { 35 } else { 0 })
                + (if snap.status_code == 3 { 15 } else { 0 });
            if beute_energie > 0 {
                motorik.energie = (motorik.energie + beute_energie).clamp(0, 100);
            }
            if impuls > 0 {
                let wut_abbau = (impuls / 6).max(2);
                motorik.wut = motorik.wut.saturating_sub(wut_abbau);
                let frust_heilung = areale::chemie::verstaerke_phi(impuls);
                thalamus.stimmungs_nachklang = (thalamus.stimmungs_nachklang + frust_heilung).clamp(-89, 89);
                if impuls >= 12 { lob_anzahl += 1; }
            } else if impuls <= -24 {
                tadel_anzahl += 1;
            }
            if let Some(ev) = event_opt {
                match ev {
                    BewertungsEvent::LernErfolg {
                        ursprungs_key,
                        zukunft_key,
                        merksatz,
                        aktion_wort,
                        treffer_zeile,
                    } => {
                        println!("[AREAL:BASALGANGLIEN->HIPPO] LOB! Speichere Erfolg: '{}' (aktion={})", merksatz, aktion_wort);
                        if let Ok(gespeicherte_z) = hippocampus.lerne_erfolg(&ursprungs_key, &zukunft_key, motorik.aktiver_klon, &merksatz, &aktion_wort) {
                            let _ = hippocampus.delta_store.verfestige_mit_botenstoffen(gespeicherte_z, akt_dopa, akt_adre);
                        }
                        if let Some(z) = treffer_zeile {
                            let _ = hippocampus.delta_store.erhoehe_hits(z);
                            let _ = hippocampus.delta_store.verfestige_mit_botenstoffen(z, akt_dopa, akt_adre);
                        }
                    }
                    BewertungsEvent::SchadenTadel {
                        mut vorher_key,
                        tod_key,
                        aktion_wort,
                        treffer_zeile,
                    } => {
                        if erschoepft_tod {
                            for w in 0..8 {
                                vorher_key[w] = 0;
                            }
                        }
                        let geschuetzte_zeile = treffer_zeile.filter(|&z| {
                            hippocampus.delta_store.eintraege.get(z).map_or(false, |e| e.hits < cfg.move_schutz_hits)
                        });
                        println!("[AREAL:BASALGANGLIEN->HIPPO] TADEL! Sperre Fehl-Aktion: '{}' (treffer={:?}, schutz={:?})", aktion_wort, treffer_zeile, geschuetzte_zeile);
                        let _ = hippocampus.lerne_schmerz(&vorher_key, &tod_key, motorik.aktiver_klon, &aktion_wort, geschuetzte_zeile);
                        let ziel_z = geschuetzte_zeile.unwrap_or_else(|| hippocampus.delta_store.anzahl().saturating_sub(1));
                        let _ = hippocampus.delta_store.verfestige_mit_botenstoffen(ziel_z, akt_dopa, akt_adre);
                    }
                    BewertungsEvent::ErinnerungBestaetigt { treffer_zeile } => {
                        let _ = hippocampus.delta_store.erhoehe_hits(treffer_zeile);
                        let _ = hippocampus.delta_store.verfestige_mit_botenstoffen(treffer_zeile, akt_dopa, akt_adre);
                    }
                }
            }
            let erinnerungen_anzahl = hippocampus.delta_store.anzahl();

            if snap.takt_nr % 30 == 0 {
                let (rot, gelb, mag) = thalamus.subjektive_farb_statistik();
                let (v_akt, d_akt) = thalamus.strom_klon_statistik();
                let a_kl = thalamus.akustik_klon_statistik();
                let (b_offen, b_res, b_ausl) = basalganglien.kammer_status();
                let b_klon_txt = basalganglien.klon_telemetrie();
                let (m_akt, m_span, m_top) = motorik.kammer_telemetrie();
                println!(
                    "[TELEMETRIE:KAMMERN t={}] PFC={} | {} | Auge(Rot={},Gelb={},Mag={},Ventral={},Dorsal={}) | Audio(Poch={},Treffer={},Segen={},Schmerz={}) | Basal({},offen={},res={},ausl={}) | Motor(zellen={},energie={}%,neugier={},vertrauen={},top=[{}])",
                    snap.takt_nr, pfc.status_text(), bus_linker.telemetrie(), rot, gelb, mag, v_akt, d_akt, a_kl.first().copied().unwrap_or(0), a_kl.get(1).copied().unwrap_or(0), a_kl.get(2).copied().unwrap_or(0), a_kl.get(3).copied().unwrap_or(0), b_klon_txt, b_offen, b_res, b_ausl, m_akt, motorik.energie, motorik.neugier, m_span, m_top
                );
            }
            if tel.delta_life < 0 || tel.delta_x.abs() > 40 {
                motorik.respawn_reset();
                basalganglien.runden_reset(msg.x_pos);
                let _ = { hippocampus.schaerfe_orts_karte(); let _ = pfc.sortiere_unbewaehrte_aus(); hippocampus.delta_store.schlaf_konsolidierung() };
                level_start_schlaf_takte = 15;
                letzter_impuls = 0;
            }
            let muskel_maske = if level_start_schlaf_takte > 0 {
                if level_start_schlaf_takte == 15 {
                    let _ = hippocampus.delta_store.schlaf_konsolidierung();
                }
                level_start_schlaf_takte -= 1;
                motorik.letzte_quelle = "LEVEL-SCHLAF";
                motorik.letzte_maske = 0;
                0
            } else {
            let mut anders_druck = 0_u8;
            let fluss_schaerfe_g = areale::chemie::gauss_mitte_promille(pfc.takte_ohne_fortschritt.min(120) as i32, 0, 26);
            if pfc.lokale_plan_tadel > 0 || fluss_schaerfe_g < 500 {
                anders_druck = anders_druck.saturating_add(if fluss_schaerfe_g < 250 { 3 } else { 2 });
            }
            if symbol != "clear" && symbol != "coin" && echos.is_empty() {
                anders_druck = anders_druck.saturating_add(1);
            }
            if basalganglien.klone.get(basalganglien.aktiver_klon).map_or(false, |k| k.warte_auf_befreiungs_aktion) {
                anders_druck = anders_druck.saturating_add(2);
            }
            if !verbrannt.is_empty() || motorik.orts_hinweis.0 >= 4 || motorik.orts_hinweis.2 >= 4 {
                anders_druck = anders_druck.saturating_add(1);
            }
            motorik.areal_anders_druck = anders_druck.min(6);
                motorik.waehle_30hz(
                    &snap,
                    "right",
                    &echos,
                    &warnungen,
                    &verbrannt,
                    notfall_ausweichen,
                )
            };

            letzter_vorher_key = snap.gegenwart_key_1024;
            let mut out = [0_u8; 208];
            out[0] = maske_zu_welt_id(muskel_maske);
            out[1] = muskel_maske;
            out[2] = u8::from(echo_aktion.is_some());
            out[3] = u8::from(erschoepft_tod);
            out[4..8].copy_from_slice(&motorik.energie.to_le_bytes());
            out[8..12].copy_from_slice(&motorik.wut.to_le_bytes());
            out[12..16].copy_from_slice(&motorik.neugier.to_le_bytes());
            out[16..20].copy_from_slice(&thalamus.stimmungs_nachklang.to_le_bytes());
            out[20..24].copy_from_slice(&pfc_boten[0].to_le_bytes());
            out[24..28].copy_from_slice(&pfc_boten[1].to_le_bytes());
            out[28..32].copy_from_slice(&pfc_boten[2].to_le_bytes());
            out[32..36].copy_from_slice(&pfc_boten[3].to_le_bytes());
            out[36..44].copy_from_slice(&(erinnerungen_anzahl as u64).to_le_bytes());
            out[44..52].copy_from_slice(&lob_anzahl.to_le_bytes());
            out[52..60].copy_from_slice(&tadel_anzahl.to_le_bytes());
            out[60..64].copy_from_slice(&(snap.takt_nr as u32).to_le_bytes());
            for w_idx in 0..16 {
                let off = 64 + w_idx * 8;
                out[off..off + 8].copy_from_slice(&snap.gegenwart_key_1024[w_idx].to_le_bytes());
            }
            for b_idx in 0..6 { out[192 + b_idx] = bus_band[b_idx]; }
            for k_idx in 0..4 { out[198 + k_idx] = snap.kolumnen[k_idx].code as u8; }
            out[202] = motorik.pfc_plan_maske.unwrap_or(0);
            if writer.write_all(&out).is_err() {
                break;
            }
        }
    }

    let _ = fs::remove_file(&socket_pfad());
    let _ = hippocampus.speichere_orts_karte(&orts_karte_pfad);
    let _ = hippocampus.speichere_hippo_gedaechtnis(&hippo_sinn_pfad);
    let _ = broca.speichere_alle_lexika(&lex_pfad);
    let _ = thalamus.speichere_sinn_gedaechtnis(&sinn_pfad);
    let _ = motorik.speichere_motor_gedaechtnis(&motor_sinn_pfad);
    let _ = pfc.speichere_pfc_gedaechtnis(&pfc_sinn_pfad);
    let _ = basalganglien.speichere_basal_gedaechtnis(&basal_sinn_pfad);
    println!("=== Medoid-Organismus sauber beendet ===");
    Ok(())
}

fn baue_sinnespaket(msg: &WeltNachricht) -> WeltSinnesPaket {
    WeltSinnesPaket {
        x_pos: msg.x_pos,
        x_screen: msg.x_screen,
        y_fuss: msg.y_fuss,
        delta_x: msg.delta_x,
        delta_y: msg.delta_y,
        auf_boden: msg.auf_boden,
        status_code: msg.status_code,
        time_left: msg.time,
        energie: 100,
        wut: 0,
        neugier: 1,
        aktiver_klon: 0,
        retina_k1_kanten: msg.retina_k1_kanten,
        retina_k2_bewegung: msg.retina_k2_bewegung,
        retina_k3_salienz: msg.retina_k3_salienz,
        retina_k4_fovea: msg.retina_k4_fovea,
        retina_k4_farbton: msg.retina_k4_farbton,
        akustik_16: msg.akustik_16,
    }
}
