//! Trafic aérien autour du Darkstar : avions de ligne (types et indicatifs réels de compagnies) et
//! trafic militaire (chasseurs en patrouille, ravitailleur et AWACS en hippodrome, transports,
//! reconnaissance haute altitude). Position relative, distance, relèvement, rapprochement, aspect,
//! identification (AMI / NEUTRE / INCONNU) ; verrouillage d'une cible (fiche détaillée), affichage
//! sur le ND et sur l'horizon (mode A/A : losanges, cadre de désignation, repère de direction).

use crate::aircraft::*;
use crate::aircraft::Form;
use crate::geo::*;
use crate::ui::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Iff {
    Ami,
    Neutre,
    /// Interrogé sans réponse (ou piste AWACS non identifiée)
    Inconnu,
    /// Pas encore interrogé : identité inconnue
    #[default]
    NonId,
    /// Hostile : sans réponse IFF et preuve hostile (émetteur ESM, accrochage RWR, NCTR)
    Hostile,
}

impl Iff {
    pub fn label(self) -> &'static str {
        match self {
            Iff::Ami => "AMI",
            Iff::Neutre => "NEUTRE",
            Iff::Inconnu => "INCONNU",
            Iff::NonId => "NON IDENT",
            Iff::Hostile => "HOSTILE",
        }
    }
    pub fn color(self) -> Color {
        match self {
            Iff::Ami => GREEN_S,
            Iff::Neutre => WHITE,
            Iff::Inconnu => AMBER,
            Iff::NonId => Color::new(0.8, 0.78, 0.6, 1.0),
            Iff::Hostile => Color::new(1.0, 0.25, 0.2, 1.0),
        }
    }
}

/// Comportement d'un trafic.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Behave {
    /// Route rectiligne (changements de cap rares)
    #[default]
    Route,
    /// Hippodrome / orbite autour d'un point
    Orbit { lat: f64, lon: f64, radius: f64 },
    /// Patrouille : virages fréquents
    Patrol,
    /// Ailier d'une patrouille (côté : +1 droite, -1 gauche), à 0.5 NM de son leader
    Wing { lead: u32, side: f64 },
}

#[derive(Clone, Debug, Default)]
pub struct Target {
    pub id: u32,
    pub call: String,
    pub icao: &'static str,
    pub name: &'static str,
    pub operator: &'static str,
    pub mission: &'static str,
    pub mil: bool,
    pub iff: Iff,
    pub squawk: u16,
    pub lat: f64,
    pub lon: f64,
    /// Altitude (m), vitesse vraie (m/s), cap (deg), vitesse verticale (m/s)
    pub alt: f64,
    pub tas: f64,
    pub hdg: f64,
    pub vs: f64,
    alt_tgt: f64,
    hdg_tgt: f64,
    behave: Behave,
    turn_t: f64,
    pub org: String,
    pub dest: String,
    /// Surface équivalente radar (m²)
    pub rcs: f64,
    /// Âge de la dernière détection radar (s) ; creux Doppler, dans le volume de balayage
    pub radar_age: f64,
    pub notch: bool,
    pub in_vol: bool,
    /// Vitesse radiale de la cible par rapport au sol, le long de la ligne de visée (kt)
    pub vr_kt: f64,
    /// Sources hors radar : ADS-B (civil à transpondeur) et Link 16 (amis, pistes AWACS)
    pub adsb: bool,
    pub dl: bool,
    /// Hostile (brouilleur, paillettes, manœuvre d'esquive sous STT)
    pub hostile: bool,
    /// Équipements : ADS-B out (civil), terminal Link 16 (militaire ami)
    pub adsb_out: bool,
    pub l16: bool,
    /// Identification connue de l'avion : IFF affiché, indicatif, type, code transpondeur
    pub ident: Iff,
    pub ident_call: bool,
    pub type_known: bool,
    pub squawk_known: bool,
    /// Interrogation IFF en cours (s restantes, <= 0 : aucune)
    pub iff_t: f64,
    /// Piste estimée (position, cap, vitesse, vario) ; vitesse de piste établie
    pub tr_lat: f64,
    pub tr_lon: f64,
    pub tr_alt: f64,
    pub tr_hdg: f64,
    pub tr_tas: f64,
    pub tr_vs: f64,
    pub vel_ok: bool,
    /// Détections successives (TWS / STT), vitesse de rapprochement mesurée (Doppler, kt)
    pub hits: u32,
    pub vc_meas: f64,
    /// SER vue sous l'aspect actuel (m²)
    pub rcs_eff: f64,
    /// Masquage (horizon radar / relief), recalculé toutes les 0.5 s
    pub masked: Option<&'static str>,
    mask_t: f64,
    /// Brouillage actif ; strobe (angle seul, avant burn-through) et son relèvement
    pub jam: bool,
    pub strobe: bool,
    pub strobe_brg: f64,
    /// Poursuite sur brouilleur (STT angle seul), site mesuré du brouilleur (deg)
    pub hoj: bool,
    pub strobe_el: f64,
    /// Télémétrie passive en HOJ (relèvements seuls + manœuvre de l'avion) : mesures
    /// (t, est m, nord m, relèvement rad) dans un repère local, estimation (distance m, écart-type m)
    tma_pts: Vec<(f64, f64, f64, f64)>,
    tma_ref: (f64, f64),
    tma_dt: f64,
    pub tma: Option<(f64, f64)>,
    /// Détections cumulées de la piste (confirmation 2 sur N), fausse alarme (bruit thermique)
    pub det_n: u32,
    false_alarm: bool,
    /// Écho de sol mobile (véhicule, train) passé par le filtre Doppler, durée de vie (s)
    clutter: bool,
    life: f64,
    /// Altitude du sol sous la cible (m) ; multitrajet (réflexion sur le sol / la mer) et
    /// facteur de propagation F (0 = évanouissement, 2 = renforcement)
    pub gnd: f64,
    pub multipath: bool,
    pub mp_f: f64,
    /// Inclinaison (rad, déduite du taux de virage) pour l'affichage 3D
    pub bank: f64,
    /// Menace sur notre avion (radar de bord hostile) : 0 rien, 1 veille, 3 accrochage
    pub threat: u8,
    /// ESM (détection passive de son radar) : détecté, relèvement mesuré, mesures pour la
    /// géolocalisation (t, est, nord, relèvement rad), position estimée (lat, lon, écart-type m)
    pub esm: bool,
    pub esm_brg: f64,
    esm_pts: Vec<(f64, f64, f64, f64)>,
    esm_ref: (f64, f64),
    esm_dt: f64,
    pub esm_fix: Option<(f64, f64, f64)>,
    esm_amp: f64,
    /// DAS (infrarouge 360°) : détecté, relèvement et site
    pub das: bool,
    pub das_brg: f64,
    pub das_el: f64,
    /// NCTR (identification radar non coopérative) : temps d'illumination, résultat
    pub nctr_t: f64,
    pub nctr: Option<&'static str>,
    /// Fusionné dans l'écho d'un voisin (patrouille serrée non résolue)
    pub merged: bool,
    /// Pisté par l'EOTS (optique + laser) ; âge de la dernière mesure EOTS (s)
    pub eots: bool,
    pub eots_age: f64,
    /// Missiles air-air restants (radar, infrarouge) et délai avant un nouveau tir (s)
    pub aam: (u8, u8),
    pub fire_t: f64,
    /// Police du ciel : panne radio (NORDO), non coopératif (renegade), contact radio établi,
    /// nous suit (« suivez-moi »), déroutement vers un terrain (lat, lon, alt sol, OACI), posé
    pub nordo: bool,
    pub rogue: bool,
    pub radio: bool,
    pub follow: bool,
    pub divert: Option<(f64, f64, f64, &'static str)>,
    pub landed: bool,
    /// Identification visuelle faite ; avion intercepté qui suit nos consignes (escorte)
    pub vid: bool,
    pub escorted: bool,
    evade_t: f64,
    chaff_t: f64,
    adsb_t: f64,
    dl_t: f64,
}

/// Modes du radar : RWS (recherche large, détections brutes) et TWS (volume réduit, pistes avec
/// vitesse, cible non alertée).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RadarMode {
    Rws,
    Tws,
}

impl RadarMode {
    /// (demi-volume en azimut (deg), durée du cadre de balayage (s))
    pub fn volume(self) -> (f64, f64) {
        match self {
            RadarMode::Rws => (AZ_LIM, SCAN_S),
            RadarMode::Tws => (30.0, 1.0),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            RadarMode::Rws => "RWS",
            RadarMode::Tws => "TWS",
        }
    }
}

/// Pistes TWS maximales, durée d'une interrogation IFF (s), portée IFF (NM)
pub const TWS_MAX: usize = 10;
pub const IFF_S: f64 = 1.5;
pub const IFF_NM: f64 = 100.0;
/// Rayon terrestre équivalent (réfraction standard 4/3)
const RE_EFF: f64 = 6_371_000.0 * 4.0 / 3.0;
const JAM_WHY: &str = "BROUILLAGE (AVANT BURN-THROUGH)";

/// Facteur de SER selon l'aspect (0 = nez vers le radar) : flanc et arrière plus réfléchissants ;
/// furtifs : faible de face, pics étroits de flanc et arrière (tuyères).
pub fn aspect_factor(icao: &str, aspect_deg: f64) -> f64 {
    let a = aspect_deg.to_radians();
    let (sn, c) = (a.sin().abs(), a.cos());
    let tail = (-c).max(0.0);
    match icao {
        "F22" | "F35" => 1.0 + 30.0 * sn.powi(8) + 10.0 * tail.powi(4),
        _ => 1.0 + 4.0 * sn * sn + tail * tail,
    }
}

/// Portée de burn-through face à un brouilleur d'autoprotection (signal = bruit) : J/S ∝ R²/SER.
pub fn burn_through(rcs: f64) -> f64 {
    25.0 * NM * (rcs / 5.0).sqrt()
}

/// Masquage de la ligne de visée : horizon radar (terre 4/3) puis relief (tuiles d'altitude).
pub fn los_mask(ac: &Aircraft, t: &Target) -> Option<&'static str> {
    let (d, _) = dist_brg(ac.lat, ac.lon, t.lat, t.lon);
    let (h1, h2) = (ac.alt.max(1.0), t.alt.max(1.0));
    if d > (2.0 * RE_EFF * h1).sqrt() + (2.0 * RE_EFF * h2).sqrt() {
        return Some("SOUS L'HORIZON RADAR");
    }
    // Relief : rien à craindre au-dessus de 9000 m de part et d'autre
    if h1.min(h2) > 9_000.0 {
        return None;
    }
    for k in 1..24 {
        let f = k as f64 / 24.0;
        let x = f * d;
        let hl = h1 + (h2 - h1) * f - x * (d - x) / (2.0 * RE_EFF);
        let (la, lo) = (ac.lat + (t.lat - ac.lat) * f, ac.lon + (t.lon - ac.lon) * f);
        if crate::tiles::elevation(la, lo).is_some_and(|z| z > hl) {
            return Some("MASQUE PAR LE RELIEF");
        }
    }
    None
}

/// Plan d'esquive : (cap recommandé, descente) — radar : notch (menace à 3 h / 9 h) en
/// descendant pour la visée basse ; infrarouge proche : virage serré vers le missile ; accroché
/// loin sans tir : fuite dos à la menace.
pub fn evade_plan(ac: &Aircraft, lat: f64, lon: f64, missile: Option<(bool, f64)>) -> (f64, bool) {
    let (d, b) = dist_brg(ac.lat, ac.lon, lat, lon);
    let cur = ac.hdg_deg();
    let (n1, n2) = (wrap360(b + 90.0), wrap360(b - 90.0));
    let notch = if wrap180(n1 - cur).abs() < wrap180(n2 - cur).abs() { n1 } else { n2 };
    let can_dive = ac.d.agl > 1_500.0;
    match missile {
        Some((true, _)) => (b, false),
        Some((false, _)) => (notch, can_dive),
        None if d > 15.0 * NM => (wrap360(b + 180.0), false),
        None => (notch, can_dive),
    }
}

/// Conduite à tenir face à une menace aérienne : `missile` = Some(infrarouge, temps avant
/// impact). Radar : notch (menace à 3 h ou 9 h, descente pour la visée basse, paillettes) ;
/// infrarouge proche : leurres et virage serré vers le missile ; loin : fuite dos à la menace.
pub fn escape_advice(ac: &Aircraft, lat: f64, lon: f64, missile: Option<(bool, f64)>) -> String {
    let (d, b) = dist_brg(ac.lat, ac.lon, lat, lon);
    let cur = ac.hdg_deg();
    let (n1, n2) = (wrap360(b + 90.0), wrap360(b - 90.0));
    let notch = if wrap180(n1 - cur).abs() < wrap180(n2 - cur).abs() { n1 } else { n2 };
    let side = if wrap180(b - notch) > 0.0 { "3H" } else { "9H" };
    let cold = wrap360(b + 180.0);
    match missile {
        Some((true, tti)) => format!("IR {tti:.0}S : LEURRES + VIRAGE SERRE VERS LE MISSILE, REDUIRE LA POUSSEE"),
        Some((false, tti)) if tti < 8.0 => format!("RADAR {tti:.0}S : PAILLETTES + VIRAGE 9G CAP {notch:03.0} (NOTCH)"),
        Some((false, tti)) => format!("RADAR {tti:.0}S : NOTCH CAP {notch:03.0} (MENACE A {side}), DESCENDRE, PAILLETTES"),
        None if d > 15.0 * NM => format!("ACCROCHE {:.0} NM : FUITE CAP {cold:03.0}, ACCELERER (OU NOTCH CAP {notch:03.0})", d / NM),
        None => format!("ACCROCHE {:.0} NM : NOTCH CAP {notch:03.0} (MENACE A {side}), DESCENDRE, ECM / PAILLETTES", d / NM),
    }
}

/// Fusion de capteurs : qualité de piste TQ (0-15) et capteurs contributeurs.
pub fn fusion(t: &Target) -> (u8, Vec<&'static str>) {
    let mut src = Vec::new();
    let mut q: u8 = 0;
    if t.radar_age < FRESH_S {
        src.push("RDR");
        q = q.max(if t.hits >= 3 { 13 } else { 10 });
    } else if t.radar_age < MEM_S {
        src.push("MEM");
        q = q.max(6);
    }
    if t.dl {
        src.push("L16");
        q = q.max(12);
    }
    if t.adsb {
        src.push("ADS");
        q = q.max(11);
    }
    if t.esm {
        src.push("ESM");
        q = q.max(if t.esm_fix.is_some() { 7 } else { 3 });
    }
    if t.das {
        src.push("DAS");
        q = q.max(4);
    }
    if t.eots {
        src.push("EOTS");
        q = q.max(12);
    }
    if t.ident != Iff::NonId {
        src.push("IFF");
    }
    if t.nctr.is_some() {
        src.push("NCTR");
    }
    if t.vid || t.type_known {
        src.push("EO");
    }
    // Chaque capteur indépendant supplémentaire améliore la piste
    let extra = src.iter().filter(|s| matches!(**s, "RDR" | "L16" | "ADS" | "ESM" | "DAS")).count().saturating_sub(1) as u8;
    ((q + extra).min(15), src)
}

/// Route et vitesse sol voulues -> cap et vitesse propre pour l'AP (vent : dérive et composante
/// longitudinale ; le leader se déplace au sol, nous dans la masse d'air) ; jamais sous vmin.
fn wind_correct(trk: f64, gs: f64, wind: (f64, f64), vmin: f64) -> (f64, f64) {
    let t = trk.to_radians();
    let (ax, ay) = (t.sin() * gs - wind.0, t.cos() * gs - wind.1);
    let tas = ax.hypot(ay);
    if tas < 1.0 {
        return (trk, vmin);
    }
    (wrap360(ax.atan2(ay).to_degrees()), tas.max(vmin))
}

/// Indicatif affiché : réel si identifié (ADS-B, Mode S, Link 16), sinon numéro de piste.
pub fn disp_call(t: &Target) -> String {
    if t.ident_call { t.call.clone() } else { format!("TRK {:02}", t.id % 100) }
}

/// Situation radar d'une cible.
pub struct RState {
    pub in_vol: bool,
    pub notch: bool,
    pub vr: f64,
    pub rcs_eff: f64,
    pub why: Option<&'static str>,
}

// ---------- Modèle radar (impulsions Doppler, balayage RWS, poursuite STT) ----------
/// Portée de détection d'une cible de 5 m² (NM) ; portée instrumentée maximale (NM)
pub const R0_NM: f64 = 85.0;
pub const R_MAX_NM: f64 = 160.0;
/// Volume de balayage (deg), cadre de balayage RWS (s)
pub const AZ_LIM: f64 = 60.0;
pub const EL_LIM: f64 = 30.0;
pub const SCAN_S: f64 = 2.0;
/// Creux Doppler (kt de vitesse radiale sol, en visée basse), mémoire de piste (s), rupture STT (s)
pub const NOTCH_KT: f64 = 60.0;
pub const MEM_S: f64 = 8.0;
pub const STT_BREAK_S: f64 = 2.0;
pub const GIMBAL: f64 = 70.0;
/// Piste radar fraîche : détectée au dernier balayage (cadre RWS 2 s + marge)
pub const FRESH_S: f64 = 2.6;

fn rcs_of(icao: &str) -> f64 {
    match icao {
        "A320" | "B738" => 20.0,
        "B77W" => 60.0,
        "A359" => 50.0,
        "B789" => 40.0,
        "E175" => 12.0,
        "B748" => 100.0,
        "C56X" => 5.0,
        "F16" => 1.2,
        "F35" => 0.005,
        "F22" => 0.0008,
        "FA18" => 1.5,
        "K35R" => 100.0,
        "E3TF" => 120.0,
        "C17" => 80.0,
        "U2" => 3.0,
        "Q4" => 2.0,
        _ => 15.0,
    }
}

/// Portée de détection (m) d'une cible : équation radar (R ∝ SER^1/4), bornée.
pub fn det_range(rcs: f64) -> f64 {
    (R0_NM * (rcs / 5.0).powf(0.25)).min(R_MAX_NM) * NM
}

/// Situation radar d'une cible (volume, SER sous l'aspect, creux Doppler, masquage, brouillage).
pub fn radar_state(ac: &Aircraft, t: &Target, stt: bool, az_lim: f64) -> RState {
    let r = Traffic::rel(ac, t);
    let lim = if stt { GIMBAL } else { az_lim };
    let rcs_eff = t.rcs * aspect_factor(t.icao, r.aspect);
    let in_vol = r.az.abs() < lim && r.el.abs() < EL_LIM;
    // Vitesse radiale de la cible (sol) le long de la visée ; visée basse = fouillis de sol derrière
    let b = r.brg.to_radians();
    let th = t.hdg.to_radians();
    let vr = (t.tas * th.sin() * b.sin() + t.tas * th.cos() * b.cos()) / KT;
    let look_down = r.el < -1.0;
    let notch = look_down && vr.abs() < NOTCH_KT;
    let why = if !in_vol {
        Some("HORS LIMITES D'ANTENNE")
    } else if let Some(m) = t.masked {
        Some(m)
    } else if t.jam && r.range > burn_through(rcs_eff) {
        Some(JAM_WHY)
    } else if r.range > det_range(rcs_eff) * if t.multipath { t.mp_f.min(1.6) } else { 1.0 } {
        Some(if t.multipath && t.mp_f < 0.7 { "EVANOUISSEMENT (MULTITRAJET)" } else { "HORS PORTEE (SER)" })
    } else if notch {
        Some("CREUX DOPPLER (NOTCH)")
    } else {
        None
    };
    RState { in_vol, notch, vr, rcs_eff, why }
}

/// Données relatives à l'avion.
#[derive(Clone, Copy, Debug)]
pub struct Rel {
    /// Distance oblique (m), relèvement vrai (deg), altitude relative (ft), rapprochement (kt),
    /// aspect (deg, 0 = nez vers nous, 180 = de dos), azimut relatif au nez (deg), site (deg)
    pub range: f64,
    pub brg: f64,
    pub dalt_ft: f64,
    pub closure_kt: f64,
    pub aspect: f64,
    pub az: f64,
    pub el: f64,
}

/// Types : (OACI, nom, exploitant ou force, mission, militaire, Mach, FL de croisière, IFF)
type Kind = (&'static str, &'static str, &'static str, &'static str, bool, f64, f64, Iff);
const CIVIL: [Kind; 8] = [
    ("A320", "AIRBUS A320neo", "LIGNE", "TRANSPORT PASSAGERS", false, 0.78, 360.0, Iff::Neutre),
    ("B738", "BOEING 737-800", "LIGNE", "TRANSPORT PASSAGERS", false, 0.78, 350.0, Iff::Neutre),
    ("B77W", "BOEING 777-300ER", "LIGNE", "LONG-COURRIER", false, 0.84, 370.0, Iff::Neutre),
    ("A359", "AIRBUS A350-900", "LIGNE", "LONG-COURRIER", false, 0.85, 390.0, Iff::Neutre),
    ("B789", "BOEING 787-9", "LIGNE", "LONG-COURRIER", false, 0.85, 400.0, Iff::Neutre),
    ("E175", "EMBRAER E175", "LIGNE", "REGIONAL", false, 0.74, 330.0, Iff::Neutre),
    ("B748", "BOEING 747-8F", "FRET", "CARGO", false, 0.85, 350.0, Iff::Neutre),
    ("C56X", "CESSNA CITATION XLS", "AFFAIRES", "AVIATION D'AFFAIRES", false, 0.72, 410.0, Iff::Neutre),
];
const MILITARY: [Kind; 10] = [
    ("F16", "F-16C FIGHTING FALCON", "USAF", "PATROUILLE CAP", true, 0.9, 250.0, Iff::Ami),
    ("F35", "F-35A LIGHTNING II", "USAF", "PATROUILLE CAP", true, 0.9, 300.0, Iff::Ami),
    ("F22", "F-22A RAPTOR", "USAF", "SUPERIORITE AERIENNE", true, 1.2, 450.0, Iff::Ami),
    ("FA18", "F/A-18E SUPER HORNET", "US NAVY", "PATROUILLE", true, 0.85, 280.0, Iff::Ami),
    ("K35R", "KC-135R STRATOTANKER", "USAF", "RAVITAILLEMENT EN VOL", true, 0.72, 260.0, Iff::Ami),
    ("E3TF", "E-3G SENTRY (AWACS)", "USAF", "SURVEILLANCE / CONTROLE", true, 0.7, 300.0, Iff::Ami),
    ("C17", "C-17A GLOBEMASTER III", "USAF", "TRANSPORT MILITAIRE", true, 0.76, 320.0, Iff::Ami),
    ("U2", "U-2S DRAGON LADY", "USAF", "RECONNAISSANCE HAUTE ALTITUDE", true, 0.62, 700.0, Iff::Ami),
    ("Q4", "RQ-4B GLOBAL HAWK", "USAF", "DRONE DE RECONNAISSANCE", true, 0.55, 600.0, Iff::Ami),
    ("SU27", "SU-27 FLANKER", "INCONNU", "INCONNUE", true, 0.95, 330.0, Iff::Inconnu),
];
const AIRLINES: [&str; 10] = ["AFR", "DAL", "UAL", "AAL", "SWA", "BAW", "DLH", "KLM", "QFA", "JAL"];
const MIL_CALLS: [&str; 10] = ["VIPER", "RAPTOR", "DOOM", "HAWK", "SHELL", "SENTRY", "REACH", "DRAGON", "BLUE", "BOGEY"];

pub struct Traffic {
    pub list: Vec<Target>,
    pub lock: Option<u32>,
    pub aa: bool,
    rng: u64,
    next_id: u32,
    /// Balayage RWS : temps dans le cadre ; perte de poursuite STT en cours (s)
    scan_t: f64,
    lock_loss_t: f64,
    /// Messages à afficher (rupture de verrouillage…)
    pub events: Vec<String>,
    pub mode: RadarMode,
    /// Renouvellement automatique de la population (désactivé dans les essais)
    pub auto_spawn: bool,
    /// Fausses alarmes radar (franchissements du seuil CFAR par le bruit)
    pub false_alarms: bool,
    /// Notre avion à la dernière mise à jour (géométrie des acquisitions)
    own: Option<Aircraft>,
    /// AESA : émission (sinon radar silencieux, capteurs passifs seuls), forme d'onde LPI
    /// (faible probabilité d'interception), mode RAID (résolution des patrouilles autour du lock)
    pub radar_on: bool,
    pub lpi: bool,
    pub raid: bool,
    /// Brouilleur (attaque électronique) actif : synchronisé avec l'ECM du calculateur de combat
    pub jam: bool,
    /// ESM et DAS en service
    pub esm_on: bool,
    pub das_on: bool,
    /// Patrouilles de deux autorisées à l'apparition (pas pour TRAFIC <TYPE>)
    pair_ok: bool,
    /// Mission de police du ciel en cours
    pub mission: Option<Mission>,
    /// Vitesse vraie donnée à l'avion intercepté (m/s)
    pub escort_v: Option<f64>,
    /// Bandit sélectionné : question en attente (cible, instant), interception en cours,
    /// cibles déjà proposées
    pub prompt: Option<(u32, f64)>,
    pub intercept: Option<u32>,
    prompted: Vec<u32>,
    /// Contact au terme d'une interception : passage automatique en formation demandé
    pub join_req: bool,
    /// AWACS « MAGIC » (Link 16) : en service, délais des annonces (image, menaces), propositions
    /// d'engagement refusées (cible, instant), question posée par l'AWACS, lock assigné par Link 16
    pub awacs_on: bool,
    pic_t: f64,
    pic_sig: Vec<(usize, bool)>,
    threat_last: Vec<(u32, f64)>,
    declined: Vec<(u32, f64)>,
    pub prompt_awacs: bool,
    pub dl_lock: bool,
    /// Bandit désigné par MAGIC (proposé ou engagé) ; commit accepté en hypersonique : cible gardée
    /// en lock Link 16 pendant la descente, interception demandée au retour sous Mach 3
    pub awacs_tgt: Option<u32>,
    pub hold: Option<u32>,
    pub commit_req: bool,
    /// Tirs de missiles air-air hostiles à transmettre au calculateur de combat
    pub launches: Vec<AirLaunch>,
    /// Photos EO/IR prises (la dernière est affichée sur la page LOCK)
    pub photos: Vec<Photo>,
    /// Horloge des capteurs (s)
    clock: f64,
    /// Modes de combat rapproché (acquisition automatique à moins de 10 NM)
    pub acm: Acm,
    /// Vol en formation sur la cible verrouillée (mission de police du ciel)
    pub form: Option<Formation>,
    /// Consignes données à l'avion escorté : cap (deg), altitude (ft)
    pub escort: Option<(f64, f64)>,
    /// Dégagement demandé (cap à prendre, deg) après une séparation insuffisante
    pub breakaway: Option<f64>,
}

/// Postes de formation : POLICE (procédure d'interception OACI : à gauche, légèrement devant le
/// poste de pilotage et au-dessus, visible du commandant de bord), échelon GAUCHE / DROITE, TRAIL
/// (1 NM derrière, sous la trajectoire, hors turbulence de sillage).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FormPos {
    Police,
    Gauche,
    Droite,
    Trail,
}

impl FormPos {
    pub fn label(self) -> &'static str {
        match self {
            FormPos::Police => "POLICE",
            FormPos::Gauche => "GAUCHE",
            FormPos::Droite => "DROITE",
            FormPos::Trail => "TRAIL",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Formation {
    pub lead: u32,
    pub pos: FormPos,
    /// 0 ralliement, 1 jonction, 2 en position
    pub phase: u8,
    /// Écarts au poste (m) : avant, droite, haut
    pub err: (f64, f64, f64),
    pub rock_t: f64,
    /// Cap, vitesse et vario du leader filtrés ; taux de virage du leader (deg/s)
    lead_f: Option<(f64, f64, f64)>,
    lead_w: f64,
    ec_dot: f64,
    /// Intégrales des écarts latéral / longitudinal près du poste (m.s) : pas d'écart statique
    ei: (f64, f64),
    /// Leader plus lent que notre vitesse minimale de manœuvre : poste impossible
    pub slow: bool,
    /// Rejointe en cours : route (deg), vitesse (m/s), temps d'interception (s)
    pub rejoin: Option<(f64, f64, f64)>,
    /// Escorte d'un leader lent : sens du S-turn en cours (+1 vers la droite), mode affiché
    weave: f64,
    pub mode: &'static str,
    floor_warned: bool,
    /// Poste déjà atteint une fois (jonction initiale terminée)
    joined: bool,
}

/// Mission de police du ciel (alerte QRA) : cible, étapes de la procédure OACI, issue.
#[derive(Clone, Debug)]
pub struct Mission {
    pub target: u32,
    pub t0: f64,
    pub steps: [bool; 8],
    pub outcome: Option<String>,
    gci_t: f64,
    /// Signalement de la cible (gardé après son posé)
    pub who: String,
    pub coop: &'static str,
    /// Escalade face à un non coopératif : semonce tirée, renegade confirmé, pistage (s écoulées)
    pub warned: bool,
    pub renegade: bool,
    pub shadow: Option<f64>,
    shadow_rep: f64,
}

/// Étapes de l'interception (procédure OACI, annexe 2) et instruction associée
pub const QRA_STEPS: [(&str, &str); 8] = [
    ("CONTACT CAPTEURS", "A/A, CAP CDC"),
    ("INTERROGATION IFF", "IFF (F4)"),
    ("REJOINTE POSTE POLICE", "LOCK + FORMATION POLICE"),
    ("IDENTIFICATION (TYPE, IMMAT.)", "PHOTO (F6) / VID"),
    ("APPEL 121.5", "APPEL"),
    ("SIGNAL SUIVEZ-MOI", "SIGNAL"),
    ("DEROUTEMENT", "DEROUTER <OACI>"),
    ("POSE / LIBERE / RELEVE + RAPPORT", "RAPPORT / LIBERER"),
];

/// Tir d'un missile air-air par un hostile : site (10 000 + identifiant), nom, autodirecteur
/// infrarouge ou radar, position et vecteur vitesse du tireur.
#[derive(Clone, Debug)]
pub struct AirLaunch {
    pub site: usize,
    pub name: &'static str,
    pub ir: bool,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub tas: f64,
}

/// Photo EO/IR d'une cible : géométrie de prise de vue (pour le rendu), qualité (pixels sur
/// l'envergure) et résultat d'identification.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Photo {
    pub n: u32,
    pub id: u32,
    pub icao: &'static str,
    pub label: String,
    pub range: f64,
    /// Direction de visée dans le repère de la cible (vers la caméra) : est, haut, -nord (œil)
    pub look: (f32, f32, f32),
    pub hdg: f64,
    pub pitch: f64,
    pub bank: f64,
    pub px: f64,
    pub ident: bool,
    pub time: f64,
}

/// Caméra EO/IR : pixels par radian (champ étroit 1° sur 1000 px), seuils de Johnson sur la
/// dimension critique (~35 % de l'envergure) : identification du type à 24 px, lecture de
/// l'immatriculation à 120 px
pub const EO_PX_RAD: f64 = 57_300.0;

/// Dimension critique d'un type pour la caméra (m).
pub fn eo_size(icao: &str) -> f64 {
    let sh = shape_of(icao);
    (sh.span.min(sh.len)) as f64 * 0.35
}
pub const EO_ID_PX: f64 = 24.0;
pub const EO_REG_PX: f64 = 120.0;
pub const EO_MAX_NM: f64 = 40.0;

/// Signature du Darkstar : SER frontale (m², faible observabilité) — portée de détection par un
/// radar de chasse adverse (85 NM sur 5 m²) ~32 NM, accrochage à 80 % ; brouillé : burn-through
pub const OWN_RCS: f64 = 0.1;
pub const HOSTILE_R0_NM: f64 = 85.0;
pub const JAM_BT_NM: f64 = 8.0;
/// LPI : au-delà de 15 NM l'accrochage n'est pas perçu par le RWR adverse
pub const LPI_NM: f64 = 15.0;

/// Portée de détection de notre avion par le radar d'un hostile (NM).
pub fn hostile_det_nm(jam: bool) -> f64 {
    let r = HOSTILE_R0_NM * (OWN_RCS / 5.0).powf(0.25);
    if jam { r.min(JAM_BT_NM) } else { r }
}

/// Émetteur radar de bord d'un type (identification ESM) : (désignation, portée d'interception
/// ESM en NM, demi-angle balayé en degrés). Les avions de ligne : radar météo.
pub fn emitter_of(icao: &str) -> Option<(&'static str, f64, f64)> {
    match icao {
        "SU27" => Some(("N001 MYECH (FLANKER)", 110.0, 60.0)),
        "F16" => Some(("APG-68", 90.0, 60.0)),
        "FA18" => Some(("APG-79 AESA", 90.0, 60.0)),
        "F22" => Some(("APG-77 LPI", 12.0, 60.0)),
        "F35" => Some(("APG-81 LPI", 12.0, 60.0)),
        "E3TF" => Some(("APY-2 (AWACS)", 250.0, 180.0)),
        "K35R" | "C17" => Some(("APN-241 METEO/NAV", 40.0, 60.0)),
        "A320" | "B738" | "B77W" | "A359" | "B789" | "E175" | "B748" | "C56X" => Some(("RADAR METEO (WXR)", 40.0, 60.0)),
        _ => None,
    }
}

/// Portée de détection infrarouge DAS (NM) selon la signature du type (réacteurs, post-combustion).
pub fn das_range_nm(icao: &str, burner: bool) -> f64 {
    let k = match icao {
        "F22" | "F35" => 0.5,
        "Q4" | "U2" => 0.4,
        "C56X" | "E175" => 0.7,
        "B77W" | "B748" | "A359" | "B789" | "C17" | "K35R" | "E3TF" => 1.4,
        _ => 1.0,
    };
    18.0 * k * if burner { 2.0 } else { 1.0 }
}

/// NCTR : signature des aubes de compresseur (modulation par les réacteurs) vue de face.
pub fn nctr_of(icao: &str) -> &'static str {
    match icao {
        "SU27" => "FLANKER (AL-31F)",
        "F16" => "F-16 (F110)",
        "F35" => "F-35 (F135)",
        "F22" => "F-22 (F119)",
        "FA18" => "F/A-18 (F414)",
        "B77W" | "A359" | "B789" | "B748" => "GROS PORTEUR (DOUBLE FLUX)",
        "C17" | "K35R" | "E3TF" => "QUADRIREACTEUR MILITAIRE",
        _ => "BIREACTEUR DE LIGNE",
    }
}

/// Suivi optique (EO/IR + DAS) du leader de formation, toutes directions (NM)
pub const EO_TRACK_NM: f64 = 4.0;

/// Au-delà : interception et formation refusées (virages et descente brutaux = désamorçage)
pub const HYPER_MACH: f64 = 3.0;

/// Demi-envergure du Darkstar (m)
const OWN_HALF_SPAN: f64 = 10.0;

/// Modes ACM : axe (cercle de 3° dans l'axe du nez) et balayage vertical (bande de 4° de large,
/// de -2 à +40° au-dessus du nez) ; verrouillage automatique de la première cible détectée.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Acm {
    Off,
    Bore,
    Vs,
}

pub const ACM_NM: f64 = 10.0;
/// Longueur d'onde du radar (bande X, m), coefficients de réflexion terre / mer
const LAMBDA: f64 = 0.03;
const RHO_LAND: f64 = 0.5;
const RHO_SEA: f64 = 0.9;
/// Largeur du faisceau (rad) : la cible et son image sont dans le même lobe en dessous
const BEAM: f64 = 0.052;

/// Facteur de propagation à deux trajets (direct + réfléchi) : F = |1 + rho e^(i phi)|,
/// phi = 4 pi h1 h2 / (lambda R) + pi. La puissance reçue varie en F^4, la portée en F.
pub fn multipath_f(h1: f64, h2: f64, range: f64, sea: bool) -> f64 {
    let rho = if sea { RHO_SEA } else { RHO_LAND };
    let phi = 4.0 * std::f64::consts::PI * h1.max(1.0) * h2.max(1.0) / (LAMBDA * range.max(1.0)) + std::f64::consts::PI;
    (1.0 + rho * rho + 2.0 * rho * phi.cos()).max(0.0).sqrt()
}

/// Altitude du sol (m) et présence de mer (pas de relief chargé ou altitude nulle).
fn ground_at(lat: f64, lon: f64) -> (f64, bool) {
    match crate::tiles::elevation(lat, lon) {
        Some(z) if z > 1.0 => (z, false),
        _ => (0.0, true),
    }
}

/// Télémétrie passive : fenêtre (s), bruit d'angle HOJ (deg), précision requise (fraction de la
/// distance, 1 sigma) pour valider l'estimation
pub const TMA_WIN: f64 = 90.0;
pub const TMA_SIGMA_DEG: f64 = 0.3;
pub const TMA_OK: f64 = 0.25;

/// Estimation de trajectoire par relèvements seuls (TMA), cible à vitesse constante : pour chaque
/// distance candidate le long du dernier relèvement, vitesse de la cible par moindres carrés,
/// puis coût en écarts angulaires normalisés. Distance retenue = minimum ; incertitude = zone où
/// le coût reste à moins de 1 du minimum (1 sigma). En ligne droite à vitesse constante, le coût
/// est plat : distance inobservable tant que l'avion ne manœuvre pas.
pub struct TmaFix {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub range: f64,
    pub sigma: f64,
}

fn solve3(mut m: [[f64; 3]; 3], mut b: [f64; 3]) -> Option<[f64; 3]> {
    let scale = m.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
    for c in 0..3 {
        let p = (c..3).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[p][c].abs() <= scale * 1e-14 {
            return None;
        }
        m.swap(c, p);
        b.swap(c, p);
        for r in c + 1..3 {
            let f = m[r][c] / m[c][c];
            for k in c..3 {
                m[r][k] -= f * m[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0; 3];
    for c in (0..3).rev() {
        let mut v = b[c];
        for k in c + 1..3 {
            v -= m[c][k] * x[k];
        }
        x[c] = v / m[c][c];
    }
    Some(x)
}

/// Écart-type de l'a priori de vitesse cible (m/s)
const TMA_VPRIOR: f64 = 300.0;

pub fn tma_solve(pts: &[(f64, f64, f64, f64)], now: f64, sigma_deg: f64) -> Option<TmaFix> {
    tma_solve_prior(pts, now, sigma_deg, None)
}

/// TMA avec a priori de distance (distance, écart-type) : ESM, distance tirée de l'amplitude
/// reçue d'un émetteur de puissance connue.
pub fn tma_solve_prior(pts: &[(f64, f64, f64, f64)], now: f64, sigma_deg: f64, prior: Option<(f64, f64)>) -> Option<TmaFix> {
    if pts.len() < 20 || now - pts[0].0 < 15.0 {
        return None;
    }
    let sa = sigma_deg.to_radians();
    let &(_, pxn, pyn, bn) = pts.last()?;
    let u = (bn.sin(), bn.cos());
    let n = 140;
    let (r_lo, r_hi) = (1.0 * NM, 200.0 * NM);
    let mut grid = Vec::with_capacity(n);
    for k in 0..n {
        let r = r_lo * (r_hi / r_lo).powf(k as f64 / (n - 1) as f64);
        let (x0, y0) = (pxn + r * u.0, pyn + r * u.1);
        // Décalage latéral c (le dernier relèvement est bruité) et vitesse : moindres carrés
        // pondérés sur les pseudo-mesures n_i . (X0 + c u_perp + v tau - p_i) = 0
        let up = (u.1, -u.0);
        // Moindres carrés repondérés : la distance à chaque instant (cible qui se rapproche ou
        // s'éloigne) pondère la pseudo-mesure correspondante
        let mut sol: Option<[f64; 3]> = None;
        for _ in 0..1 {
            let mut m = [[0.0; 3]; 3];
            let mut v = [0.0; 3];
            for &(t, px, py, b) in pts {
                let tau = t - now;
                let (cb, sb) = (b.cos(), b.sin());
                let ri = match sol {
                    Some([c0, vx0, vy0]) => (x0 + c0 * up.0 + vx0 * tau - px).hypot(y0 + c0 * up.1 + vy0 * tau - py),
                    None => (x0 - px).hypot(y0 - py),
                }
                .max(100.0);
                let w = 1.0 / (ri * sa).powi(2);
                let g = [cb * up.0 - sb * up.1, cb * tau, -sb * tau];
                let h = -(cb * (x0 - px) - sb * (y0 - py));
                for i in 0..3 {
                    v[i] += w * g[i] * h;
                    for j in 0..3 {
                        m[i][j] += w * g[i] * g[j];
                    }
                }
            }
            // A priori sur la vitesse (cible subsonique à supersonique) : régularise la
            // composante radiale, mal observée par les seuls relèvements
            m[1][1] += 1.0 / (TMA_VPRIOR * TMA_VPRIOR);
            m[2][2] += 1.0 / (TMA_VPRIOR * TMA_VPRIOR);
            match solve3(m, v) {
                Some(x) => sol = Some(x),
                None => break,
            }
        }
        // Affinage en vrais moindres carrés angulaires (Gauss-Newton) + a priori de vitesse
        if let Some(mut x) = sol {
            let pv = 1.0 / (TMA_VPRIOR * TMA_VPRIOR);
            for _ in 0..4 {
                let mut m = [[0.0; 3]; 3];
                let mut g = [0.0; 3];
                for &(t, px, py, b) in pts {
                    let tau = t - now;
                    let (dx, dy) = (x0 + x[0] * up.0 + x[1] * tau - px, y0 + x[0] * up.1 + x[2] * tau - py);
                    let d2 = (dx * dx + dy * dy).max(1e4);
                    let e = wrap180((b - dx.atan2(dy)).to_degrees()).to_radians() / sa;
                    let (bx, by) = (dy / d2 / sa, -dx / d2 / sa);
                    let jr = [bx * up.0 + by * up.1, bx * tau, by * tau];
                    for i in 0..3 {
                        g[i] += jr[i] * e;
                        for j in 0..3 {
                            m[i][j] += jr[i] * jr[j];
                        }
                    }
                }
                m[1][1] += pv;
                m[2][2] += pv;
                g[1] -= pv * x[1];
                g[2] -= pv * x[2];
                match solve3(m, g) {
                    Some(dlt) => {
                        for i in 0..3 {
                            x[i] += dlt[i];
                        }
                    }
                    None => break,
                }
            }
            sol = Some(x);
        }
        let Some([c, vx, vy]) = sol else { continue };
        let (x, y) = (x0 + c * up.0, y0 + c * up.1);
        // Coût : écarts angulaires réels / bruit + a priori de vitesse
        let mut j = (vx * vx + vy * vy) / (TMA_VPRIOR * TMA_VPRIOR) + prior.map_or(0.0, |(pr, ps)| ((r - pr) / ps).powi(2));
        for &(t, px, py, b) in pts {
            let tau = t - now;
            let (dx, dy) = (x + vx * tau - px, y + vy * tau - py);
            let e = wrap180((b - dx.atan2(dy)).to_degrees()).to_radians() / sa;
            j += e * e;
        }
        grid.push((r, j, x, y, vx, vy));
    }
    let best = grid.iter().cloned().min_by(|a, b| a.1.total_cmp(&b.1))?;
    // Seuil 1 sigma, élargi si l'ajustement est mauvais (cible qui manœuvre : khi2 réduit > 1)
    let dof = (pts.len() as f64 - 3.0).max(1.0);
    let thr = (best.1 / dof).max(1.0);
    let inside: Vec<f64> = grid.iter().filter(|g| g.1 <= best.1 + thr).map(|g| g.0).collect();
    let lo = inside.iter().cloned().fold(f64::MAX, f64::min);
    let hi = inside.iter().cloned().fold(0.0, f64::max);
    // Bornes de la grille atteintes : distance non contrainte de ce côté
    let step = (r_hi / r_lo).powf(1.0 / (n - 1) as f64);
    let lo = if lo <= r_lo * 1.001 { 0.0 } else { lo };
    let hi = if hi >= r_hi * 0.999 { 1e9 } else { hi };
    let sigma = ((hi - lo) / 2.0).max(best.0 * (step - 1.0) / 2.0);
    Some(TmaFix { x: best.2, y: best.3, vx: best.4, vy: best.5, range: (best.2 - pxn).hypot(best.3 - pyn), sigma })
}

/// Fausses alarmes par cadre de balayage (Pfa x nombre de cellules distance-Doppler du volume)
pub const FA_RWS: f64 = 0.25;
pub const FA_TWS: f64 = 0.15;

impl Default for Traffic {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    /// Vue figée pour l'affichage (horizon, ND) : (trafic, cible verrouillée, mode A/A)
    static SNAP: std::cell::RefCell<(Vec<Target>, Option<u32>, bool)> = const { std::cell::RefCell::new((Vec::new(), None, false)) };
    /// Clic sur un symbole (horizon) : identifiant à verrouiller
    static CLICK: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

impl Traffic {
    pub fn new() -> Self {
        Traffic { list: Vec::new(), lock: None, aa: false, rng: 0x9E37_79B9_7F4A_7C15, next_id: 1, scan_t: 0.0, lock_loss_t: 0.0, events: Vec::new(), mode: RadarMode::Rws, auto_spawn: true, false_alarms: true, clock: 0.0, acm: Acm::Off, form: None, escort: None, breakaway: None, own: None, launches: Vec::new(), photos: Vec::new(), radar_on: true, lpi: false, raid: false, jam: false, esm_on: true, das_on: true, pair_ok: true, mission: None, escort_v: None, prompt: None, intercept: None, prompted: Vec::new(), join_req: false, awacs_on: false, pic_t: 0.0, pic_sig: Vec::new(), threat_last: Vec::new(), declined: Vec::new(), prompt_awacs: false, dl_lock: false, awacs_tgt: None, hold: None, commit_req: false }
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    fn spawn(&mut self, ac: &Aircraft, mil: bool) {
        let k = if mil { MILITARY[(self.rand() * MILITARY.len() as f64) as usize % MILITARY.len()] } else { CIVIL[(self.rand() * CIVIL.len() as f64) as usize % CIVIL.len()] };
        let (icao, name, operator, mission, is_mil, mach, fl, iff) = k;
        let dist = (15.0 + self.rand() * 60.0) * NM;
        let brg = self.rand() * 360.0;
        let (lat, lon) = destination(ac.lat, ac.lon, brg, dist);
        let alt = if self.rand() < 0.25 && !is_mil { (8_000.0 + self.rand() * 20_000.0) * FT } else { (fl * 100.0 + (self.rand() - 0.5) * 4_000.0) * FT };
        let a = crate::atmosphere::isa(alt).a;
        let hdg = self.rand() * 360.0;
        let behave = match icao {
            "K35R" | "E3TF" => Behave::Orbit { lat, lon, radius: (12.0 + self.rand() * 10.0) * NM },
            "F16" | "F35" | "F22" | "FA18" | "SU27" => Behave::Patrol,
            _ => Behave::Route,
        };
        let id = self.next_id;
        self.next_id += 1;
        let num = (self.rand() * 9000.0) as u32 + 100;
        let call = if is_mil {
            let c = match icao {
                "K35R" => "SHELL",
                "E3TF" => "SENTRY",
                "C17" => "REACH",
                "U2" => "DRAGON",
                "Q4" => "BLUE",
                "SU27" => "BOGEY",
                _ => MIL_CALLS[(self.rand() * 4.0) as usize % 4],
            };
            if icao == "SU27" { format!("{c} {}", id) } else { format!("{c} {}{}", num % 9 + 1, num % 4 + 1) }
        } else {
            format!("{}{}", AIRLINES[(self.rand() * AIRLINES.len() as f64) as usize % AIRLINES.len()], num)
        };
        let squawk = if iff == Iff::Inconnu { 0 } else { (0..4).fold(0u16, |acc, _| acc * 10 + (self.rand() * 8.0) as u16) };
        let apts: Vec<&str> = crate::airports::AIRPORTS.iter().map(|a| a.icao).collect();
        let pick = |r: f64| apts[(r * apts.len() as f64) as usize % apts.len()].to_string();
        let (org, dest) = if is_mil { (String::new(), String::new()) } else { (pick(self.rand()), pick(self.rand())) };
        let tas = mach * a * (0.95 + self.rand() * 0.1);
        let turn_t = 20.0 + self.rand() * 60.0;
        let adsb_r = self.rand();
        self.list.push(Target {
            id,
            call,
            icao,
            name,
            operator,
            mission,
            mil: is_mil,
            iff,
            squawk,
            lat,
            lon,
            alt,
            tas,
            hdg,
            vs: 0.0,
            alt_tgt: alt,
            hdg_tgt: hdg,
            behave,
            turn_t,
            org,
            dest,
            rcs: rcs_of(icao),
            radar_age: 1e9,
            hostile: icao == "SU27",
            aam: if icao == "SU27" { (4, 2) } else { (0, 0) },
            adsb_out: !is_mil && adsb_r < 0.85,
            l16: iff == Iff::Ami && matches!(icao, "F16" | "F35" | "F22" | "FA18" | "E3TF" | "K35R"),
            tr_lat: lat,
            tr_lon: lon,
            tr_alt: alt,
            tr_hdg: hdg,
            tr_tas: tas,
            iff_t: -1.0,
            ..Default::default()
        });
        // Patrouille hostile : souvent en deux appareils (ailier à 0.5 NM à droite)
        if icao == "SU27" && self.pair_ok && self.rand() < 0.6 {
            if let Some(mut w) = self.list.last().cloned() {
                let lead = w.id;
                w.id = self.next_id;
                self.next_id += 1;
                w.call = format!("BOGEY {}", w.id);
                (w.lat, w.lon) = destination(w.lat, w.lon, wrap360(w.hdg + 90.0), 0.5 * NM);
                (w.tr_lat, w.tr_lon) = (w.lat, w.lon);
                w.behave = Behave::Wing { lead, side: 1.0 };
                self.list.push(w);
            }
        }
    }

    /// Fait apparaître un trafic du type donné 3 NM devant l'avion, même cap, 500 ft plus haut
    /// (essais de verrouillage et d'identification visuelle).
    pub fn spawn_near(&mut self, ac: &Aircraft, icao: &str, dist_nm: f64) -> Result<String, String> {
        let kind = CIVIL.iter().chain(MILITARY.iter()).find(|k| k.0 == icao).ok_or_else(|| {
            let all: Vec<&str> = CIVIL.iter().chain(MILITARY.iter()).map(|k| k.0).collect();
            format!("TYPE INCONNU — {}", all.join(" "))
        })?;
        self.pair_ok = false;
        self.spawn(ac, kind.4);
        self.pair_ok = true;
        let t = self.list.last_mut().ok_or("ECHEC")?;
        let (icao_s, name, operator, mission, _, mach, _, iff) = *kind;
        let (lat, lon) = destination(ac.lat, ac.lon, ac.hdg_deg(), dist_nm.clamp(0.2, 40.0) * NM);
        let alt = ac.alt + 500.0 * FT;
        (t.icao, t.name, t.operator, t.mission, t.iff, t.rcs, t.hostile) = (icao_s, name, operator, mission, iff, rcs_of(icao_s), icao_s == "SU27");
        t.aam = if t.hostile { (4, 2) } else { (0, 0) };
        t.l16 = iff == Iff::Ami && matches!(icao_s, "F16" | "F35" | "F22" | "FA18" | "E3TF" | "K35R");
        (t.lat, t.lon, t.alt, t.alt_tgt, t.hdg, t.hdg_tgt) = (lat, lon, alt, alt, ac.hdg_deg(), ac.hdg_deg());
        (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg) = (lat, lon, alt, ac.hdg_deg());
        // Vitesse réaliste : 250 kt sous le FL100 (règle de l'air), sinon Mach de croisière
        // (militaires : 350 kt, hors limitation de vitesse en mission)
        t.tas = if alt < 10_000.0 * FT { (if kind.4 { 350.0 } else { 250.0 }) * KT } else { mach * crate::atmosphere::isa(alt).a };
        t.tr_tas = t.tas;
        t.behave = Behave::Route;
        t.turn_t = 120.0;
        // Hostile : cap sur nous (interception)
        if t.hostile {
            t.hdg = wrap360(ac.hdg_deg() + 180.0);
            (t.hdg_tgt, t.tr_hdg, t.turn_t) = (t.hdg, t.hdg, 1e9);
        }
        Ok(format!("{} {} A {:.1} NM DEVANT, +500 FT", t.call, t.name, dist_nm.clamp(0.2, 40.0)))
    }

    /// Une étape : apparition / disparition autour de l'avion, déplacement, comportement.
    pub fn update(&mut self, ac: &Aircraft, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        self.own = Some(ac.clone());
        // Avions déroutés posés : retirés, issue de la mission
        for t in self.list.iter().filter(|t| t.landed) {
            let apt = t.divert.map_or("?", |d| d.3);
            let seen = self.form.as_ref().is_some_and(|f| f.lead == t.id);
            self.events.push(format!("{} POSE A {apt}{} — INTERCEPTION TERMINEE", disp_call(t), if seen { " (CONFIRME VISUELLEMENT)" } else { "" }));
            if let Some(m) = self.mission.as_mut().filter(|m| m.target == t.id) {
                m.steps[7] = true;
                m.outcome = Some(format!("POSE A {apt}"));
            }
        }
        if let Some(f) = self.form.as_ref() {
            if self.list.iter().any(|t| t.landed && t.id == f.lead) {
                self.form = None;
            }
        }
        self.list.retain(|t| !t.landed);
        self.mission_step(ac, dt);
        // Population : ~10 civils et ~4 militaires dans 80 NM
        let keep: Vec<u32> = [self.lock, self.hold, self.awacs_tgt, self.intercept, self.form.as_ref().map(|f| f.lead)].into_iter().flatten().collect();
        let awacs_on = self.awacs_on;
        self.list.retain(|t| dist_brg(ac.lat, ac.lon, t.lat, t.lon).0 < if awacs_on && keep.contains(&t.id) { 300.0 } else { 95.0 } * NM && !(t.false_alarm && t.radar_age > MEM_S) && !(t.clutter && t.life < 0.0 && Some(t.id) != self.lock));
        let civ = self.list.iter().filter(|t| !t.mil && !t.false_alarm && !t.clutter).count();
        let mil = self.list.iter().filter(|t| t.mil).count();
        if civ < 10 && self.auto_spawn {
            self.spawn(ac, false);
        }
        if mil < 4 && self.auto_spawn {
            self.spawn(ac, true);
        }
        if self.lock.is_some_and(|id| !self.list.iter().any(|t| t.id == id)) {
            self.lock = None;
        }
        let r = self.rand();
        let escort = self.escort;
        let jam_on = self.jam;
        let escort_v = self.escort_v;
        let leads: Vec<(u32, f64, f64, f64, f64, f64, f64)> = self.list.iter().map(|t| (t.id, t.lat, t.lon, t.hdg_tgt, t.alt_tgt, t.tas, t.hdg)).collect();
        for t in self.list.iter_mut() {
            t.turn_t -= dt;
            t.evade_t -= dt;
            // Esquive en cours (hostile sous STT) : cap et altitude imposés par la manœuvre
            if t.evade_t > 0.0 {
            } else {
            match t.behave {
                Behave::Wing { lead, side } => {
                    // Tenue de poste de l'ailier : à 0.5 NM par le travers du leader
                    if let Some(l) = leads.iter().find(|l| l.0 == lead) {
                        let (pla, plo) = destination(l.1, l.2, wrap360(l.6 + 90.0 * side), 0.5 * NM);
                        let (d, b) = dist_brg(t.lat, t.lon, pla, plo);
                        let rel_b = (b - l.6).to_radians();
                        let (along, cross) = (d * rel_b.cos(), d * rel_b.sin());
                        t.hdg_tgt = wrap360(l.3 + (cross / 300.0).clamp(-1.0, 1.0) * 20.0);
                        t.alt_tgt = l.4;
                        t.tas = l.5 + (along * 0.02).clamp(-30.0, 30.0);
                        t.turn_t = 1e9;
                    } else {
                        t.behave = Behave::Patrol;
                    }
                }
                Behave::Route => {
                    if t.turn_t < 0.0 {
                        t.hdg_tgt = wrap360(t.hdg + (r - 0.5) * 60.0);
                        t.turn_t = 60.0 + r * 120.0;
                        if r < 0.2 {
                            t.alt_tgt = (t.alt / FT + if r < 0.1 { 2_000.0 } else { -2_000.0 }) * FT;
                        }
                    }
                }
                Behave::Patrol => {
                    if t.turn_t < 0.0 {
                        t.hdg_tgt = wrap360(t.hdg + 90.0 + r * 180.0);
                        t.turn_t = 25.0 + r * 50.0;
                    }
                }
                Behave::Orbit { lat, lon, radius } => {
                    let (d, b) = dist_brg(t.lat, t.lon, lat, lon);
                    // Tangente à l'orbite, corrigée vers le cercle
                    let corr = ((d - radius) / radius * 60.0).clamp(-60.0, 60.0);
                    t.hdg_tgt = wrap360(b - 90.0 + corr);
                }
            }
            }
            // Avion intercepté : nous suit (notre route, 15 m sous nous) ou se déroute vers le terrain
            // désigné (plan de 3°, 250 kt sous le FL100, 160 kt en finale) puis se pose
            if let (true, None, Some((h, a))) = (t.escorted, t.divert, escort) {
                // Consigne d'escorte donnée (cap, altitude) : prioritaire sur « suivez-moi »
                t.hdg_tgt = h;
                t.alt_tgt = a * FT;
                t.turn_t = 1e9;
                if let Some(v) = escort_v {
                    t.tas += (v - t.tas).clamp(-2.0 * dt, 2.0 * dt);
                }
            } else if t.follow && t.divert.is_none() {
                t.hdg_tgt = ac.track_deg();
                t.alt_tgt = ac.alt - 15.0;
                t.turn_t = 1e9;
            } else if let Some((la, lo, el, _)) = t.divert {
                let (d, b) = dist_brg(t.lat, t.lon, la, lo);
                t.hdg_tgt = b;
                t.turn_t = 1e9;
                let path = el + (d / NM) * 318.0 * FT;
                t.alt_tgt = path.max(el + 300.0 * FT).min(t.alt.max(el + 300.0 * FT));
                let v_max = if d < 12.0 * NM { 82.0 } else if t.alt < 10_000.0 * FT { 128.6 } else { t.tas };
                if t.tas > v_max {
                    t.tas = (t.tas - 2.0 * dt).max(v_max);
                }
                if d < 1.5 * NM && t.alt - el < 900.0 * FT {
                    t.landed = true;
                }
            } else if t.radio && !t.escorted {
                // Contact radio établi : tient cap et niveau (plus de changement de route)
                t.turn_t = 1e9;
                t.hdg_tgt = t.hdg;
                if let Some(v) = escort_v {
                    t.tas += (v - t.tas).clamp(-2.0 * dt, 2.0 * dt);
                }
            } else if t.escorted {
                if let Some((h, a)) = escort {
                    t.hdg_tgt = h;
                    t.alt_tgt = a * FT;
                }
                t.turn_t = 1e9;
            }
            // Hostile qui nous accroche (radar de bord) : poursuite vers nous, à notre altitude
            if t.hostile && (t.threat >= 3 || (jam_on && t.threat >= 1)) && t.evade_t <= 0.0 && !matches!(t.behave, Behave::Wing { .. }) {
                let (_, b) = dist_brg(t.lat, t.lon, ac.lat, ac.lon);
                t.hdg_tgt = b;
                t.alt_tgt = ac.alt.clamp(1_000.0, 16_000.0);
            }
            t.life -= dt;
            let dh = wrap180(t.hdg_tgt - t.hdg);
            let rate = if t.mil && (matches!(t.behave, Behave::Patrol) || t.evade_t > 0.0 || t.threat >= 3) { 6.0 } else { 2.5 };
            let turn = dh.clamp(-rate * dt, rate * dt);
            t.hdg = wrap360(t.hdg + turn);
            // Virage coordonné : inclinaison = atan(V omega / g), lissée
            let bank_tgt = (t.tas * (turn / dt).to_radians() / 9.80665).atan();
            t.bank += (bank_tgt - t.bank) * (2.0 * dt).min(1.0);
            let dz = t.alt_tgt - t.alt;
            // Vario : ~2000 ft/min en croisière (avions de ligne), plus vif en esquive
            t.vs = if t.evade_t > 0.0 { (dz * 0.3).clamp(-60.0, 40.0) } else { (dz * 0.05).clamp(-10.0, 10.0) };
            t.alt += t.vs * dt;
            let (la, lo) = destination(t.lat, t.lon, t.hdg, t.tas * dt);
            t.lat = la;
            t.lon = lo;
        }
        // ---- Capteurs : radar, IFF, ADS-B, Link 16 ; fusion en pistes ----
        let mode = self.mode;
        self.clock += dt;
        let clock = self.clock;
        let (az_lim, frame_s) = mode.volume();
        self.scan_t += dt;
        let frame = self.scan_t >= frame_s;
        if frame {
            self.scan_t -= frame_s;
        }
        let awacs: Vec<(f64, f64)> = self.list.iter().filter(|t| t.icao == "E3TF").map(|t| (t.lat, t.lon)).collect();
        let lock = self.lock;
        let mut lock_why = None;
        let (radar_on, lpi, raid, esm_on, das_on) = (self.radar_on, self.lpi, self.raid, self.esm_on, self.das_on);
        let awacs_on = self.awacs_on;
        let dl_lock = self.dl_lock;
        // Cibles suivies pour nous par MAGIC (gardée, désignée, lock Link 16) : couverture étendue
        let magic_ids: Vec<u32> = [self.hold, self.awacs_tgt, self.lock.filter(|_| dl_lock)].into_iter().flatten().collect();
        // Géométrie de tous les avions (résolution des patrouilles serrées)
        let geo: Vec<(u32, f64, f64)> = self.list.iter().filter(|t| !t.false_alarm && !t.clutter).map(|t| {
            let r = Traffic::rel(ac, t);
            (t.id, r.range, r.brg)
        }).collect();
        let lock_pos = lock.and_then(|id| self.list.iter().find(|t| t.id == id)).map(|t| (t.lat, t.lon));
        // Leader de formation : poursuite optique (EO/IR) à moins de 1 NM, même hors antenne
        let form_lead = self.form.as_ref().map(|f| f.lead);
        let icpt = self.intercept;
        let mut chaff_break = None;
        let mut msgs = Vec::new();
        // Fichiers de piste TWS : les plus proches parmi les pistes vivantes
        let tws: Vec<u32> = if mode == RadarMode::Tws {
            let mut v: Vec<(f64, u32)> = self.list.iter().filter(|t| t.radar_age < MEM_S).map(|t| (dist_brg(ac.lat, ac.lon, t.lat, t.lon).0, t.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().take(TWS_MAX).map(|x| x.1).collect()
        } else {
            Vec::new()
        };
        let rnd: Vec<[f64; 8]> = (0..self.list.len()).map(|_| std::array::from_fn(|_| self.rand())).collect();
        let own_gnd = ground_at(ac.lat, ac.lon).0;
        let mut launches = Vec::new();
        for (k, t) in self.list.iter_mut().enumerate() {
            let rn = rnd[k];
            let gauss = |i: usize| (-2.0 * rn[i].max(1e-9).ln()).sqrt() * (std::f64::consts::TAU * rn[i + 1]).cos();
            // Lock assigné par Link 16 (AWACS) : pas de STT tant que notre radar ne l'a pas accroché
            let stt = Some(t.id) == lock && !dl_lock;
            if !stt {
                t.hoj = false;
            }
            // Fausse alarme : un seul franchissement de seuil, jamais redétectée
            if t.false_alarm || (t.clutter && t.life < 0.0) {
                t.radar_age += dt;
                if stt {
                    lock_why = Some("PAS DE RETOUR RADAR");
                }
                if t.iff_t > 0.0 {
                    t.iff_t -= dt;
                    if t.iff_t <= 0.0 {
                        t.ident = Iff::Inconnu;
                        msgs.push(format!("IFF {} : SANS REPONSE - INCONNU", disp_call(t)));
                    }
                }
                continue;
            }
            t.mask_t -= dt;
            let sea_t;
            if t.mask_t <= 0.0 {
                t.masked = los_mask(ac, t);
                t.mask_t = 0.5;
                let (z, sea) = ground_at(t.lat, t.lon);
                t.gnd = z;
                sea_t = sea;
            } else {
                sea_t = t.gnd <= 0.0;
            }
            let rel = Traffic::rel(ac, t);
            // Identification visuelle à moins de 0.6 NM (type, immatriculation / indicatif peint)
            if !t.vid && !t.clutter && rel.range < 0.6 * NM {
                t.vid = true;
                t.type_known = true;
                if !t.hostile {
                    t.ident_call = true;
                }
                msgs.push(format!("VID : {} — {} ({})", disp_call(t), t.name, t.operator));
            }
            // Multitrajet : cible basse dont l'image (sous la surface) tombe dans le même lobe
            let h_t = (t.alt - t.gnd).max(1.0);
            let h_r = (ac.alt - own_gnd).max(1.0);
            t.multipath = !t.clutter && 2.0 * h_t / rel.range.max(1.0) < BEAM && h_t < 1_500.0;
            t.mp_f = if t.multipath { multipath_f(h_r, h_t, rel.range, sea_t) } else { 1.0 };
            // Radar de bord hostile : veille si nous sommes dans son cône avant (+/-60°) à moins de
            // 45 NM, accrochage à moins de 25 NM
            if t.hostile {
                let (_, b_to_us) = dist_brg(t.lat, t.lon, ac.lat, ac.lon);
                let off = wrap180(b_to_us - t.hdg).abs();
                let prev = t.threat;
                // Il nous détecte selon notre SER (faible observabilité) ; brouillé, il ne nous
                // accroche qu'au burn-through mais le brouillage lui donne notre relèvement
                let det = hostile_det_nm(jam_on) * NM;
                t.threat = if rel.range < det * 0.8 && off < 60.0 {
                    3
                } else if (rel.range < det || (jam_on && rel.range < 80.0 * NM)) && off < 60.0 {
                    1
                } else {
                    0
                };
                // Tir : missile radar (R-77) entre 4 et 20 NM, nous dans son nez (+/-30°) ;
                // infrarouge (R-73) à moins de 4 NM (+/-40°) ; 30 s entre deux tirs
                t.fire_t -= dt;
                let rng_nm = rel.range / NM;
                if t.threat == 3 && t.fire_t <= 0.0 && t.masked.is_none() {
                    let shot = if rng_nm < 4.0 && rng_nm > 0.4 && off < 40.0 && t.aam.1 > 0 {
                        t.aam.1 -= 1;
                        Some(("R-73 (AA-11)", true))
                    } else if (4.0..20.0).contains(&rng_nm) && off < 30.0 && t.aam.0 > 0 {
                        t.aam.0 -= 1;
                        Some(("R-77 (AA-12)", false))
                    } else {
                        None
                    };
                    if let Some((name, ir)) = shot {
                        t.fire_t = 30.0;
                        launches.push(AirLaunch { site: 10_000 + t.id as usize, name, ir, lat: t.lat, lon: t.lon, alt: t.alt, hdg: t.hdg, tas: t.tas });
                    }
                }
                if t.threat == 3 && prev < 3 {
                    let clock_h = ((wrap360(rel.brg - ac.hdg_deg()) / 30.0).round() as i32 + 11) % 12 + 1;
                    msgs.push(format!("RWR : ACCROCHAGE RADAR AIR — FLANKER {clock_h}H {:.0} NM", rel.range / NM));
                }
            }
            // Brouilleur d'autoprotection quand la cible est illuminée par notre radar
            t.jam = t.hostile && radar_on && t.in_vol && t.masked.is_none() && rel.range < 90.0 * NM;
            // Leader de formation / bandit intercepté : piste entretenue en continu (faisceau
            // dédié de l'AESA, limites d'antenne +/-70°), même si le lock est sur un autre avion
            let ftrack = !stt && (form_lead == Some(t.id) || icpt == Some(t.id) || (dl_lock && Some(t.id) == lock));
            let mut st = radar_state(ac, t, stt || ftrack, az_lim);
            if !radar_on {
                st.why = Some("RADAR SILENCIEUX");
            }
            t.in_vol = st.in_vol;
            t.notch = st.notch;
            t.vr_kt = st.vr;
            t.rcs_eff = st.rcs_eff;
            t.strobe = st.why == Some(JAM_WHY);
            // Angle du brouilleur : précis en poursuite HOJ, grossier en balayage
            let sj = if stt && t.hoj { TMA_SIGMA_DEG } else { 1.0 };
            t.strobe_brg = rel.brg + gauss(2) * sj;
            t.strobe_el = rel.el + gauss(4) * sj;
            t.radar_age += dt;
            let mut hit = false;
            let eo = stt && form_lead == Some(t.id) && rel.range < EO_TRACK_NM * NM && t.masked.is_none();
            if eo {
                hit = true;
            } else if stt && t.eots && st.why.is_some() {
                // Radar perdu mais EOTS : le lock est entretenu à l'optique
            } else if stt {
                if t.hoj {
                    // Poursuite sur brouilleur : angle seul tant que le brouillage domine ; au
                    // burn-through, passage en STT normal (distance mesurée)
                    if st.why.is_none() {
                        t.hoj = false;
                        hit = true;
                        msgs.push(format!("BURN-THROUGH {} — HOJ > STT, DISTANCE MESUREE", disp_call(t)));
                    } else if st.why != Some(JAM_WHY) {
                        lock_why = st.why;
                    }
                } else if st.why.is_none() {
                    // Poursuite continue tant que la cible reste détectable
                    hit = true;
                } else {
                    lock_why = st.why;
                }
            } else if ftrack {
                hit = st.why.is_none();
            } else if frame && st.why.is_none() {
                // Probabilité de détection : forte à courte portée, décroissante vers la limite
                let x = rel.range / det_range(st.rcs_eff);
                let pd = if x < 0.7 { 0.95 } else { 0.95 - (x - 0.7) / 0.3 * 0.65 };
                hit = rn[6] < pd;
            }
            // RAID / résolution : deux avions dans la même cellule (distance 150 m, angle d'un
            // demi-faisceau) ne donnent qu'un écho ; le mode RAID affine autour du lock (x4)
            if !stt && !t.false_alarm && !t.clutter {
                let near_lock = raid && lock_pos.is_some_and(|(la, lo)| dist_brg(la, lo, t.lat, t.lon).0 < 5.0 * NM);
                let k = if near_lock { 0.25 } else { 1.0 };
                let was = t.merged;
                t.merged = geo.iter().any(|&(id, r2, b2)| {
                    id < t.id && (r2 - rel.range).abs() < 150.0 * k && rel.range * wrap180(b2 - rel.brg).to_radians().abs() < rel.range * BEAM * 0.5 * k
                });
                if t.merged {
                    hit = false;
                } else if was && near_lock && t.radar_age < 30.0 {
                    msgs.push(format!("RAID : GROUPE RESOLU — 2E CONTACT {}", disp_call(t)));
                }
            }
            // NCTR : cible de face (+/-35°) à moins de 30 NM sous STT pendant 3 s : type identifié
            // par la modulation des aubes de réacteur
            if stt && hit && radar_on && !t.hoj && !t.false_alarm && !t.clutter && rel.aspect.abs() < 35.0 && rel.range < 30.0 * NM && t.nctr.is_none() {
                t.nctr_t += dt;
                if t.nctr_t >= 3.0 {
                    t.nctr = Some(nctr_of(t.icao));
                    if t.mil {
                        t.type_known = true;
                    }
                    msgs.push(format!("NCTR : {} = {}", disp_call(t), nctr_of(t.icao)));
                }
            }
            // ESM (détection passive des radars) : émetteur dans son cône de balayage, relèvement
            // à 1°, géolocalisation par relèvements successifs (manœuvre de l'avion)
            let esm_prev = t.esm;
            t.esm = false;
            if esm_on && !t.false_alarm && !t.clutter {
                if let Some((_, r_nm, half)) = emitter_of(t.icao) {
                    let (_, b_to_us) = dist_brg(t.lat, t.lon, ac.lat, ac.lon);
                    let in_beam = wrap180(b_to_us - t.hdg).abs() < half;
                    if in_beam && rel.range < r_nm * NM && t.masked.is_none() {
                        t.esm = true;
                        t.esm_brg = rel.brg + gauss(0) * 1.0;
                        if t.esm_pts.is_empty() {
                            t.esm_ref = (ac.lat, ac.lon);
                        }
                        t.esm_dt += dt;
                        if t.esm_dt >= 1.0 {
                            t.esm_dt = 0.0;
                            let (px, py) = enu_offset(t.esm_ref.0, t.esm_ref.1, ac.lat, ac.lon);
                            // Relèvement exprimé dans le repère local de l'estimateur (pas de biais
                            // orthodromie / plan à grande distance)
                            let (tx, ty) = enu_offset(t.esm_ref.0, t.esm_ref.1, t.lat, t.lon);
                            let b_loc = (tx - px).atan2(ty - py) + (t.esm_brg - rel.brg).to_radians();
                            t.esm_pts.push((clock, px, py, b_loc));
                            t.esm_pts.retain(|p| clock - p.0 <= 120.0);
                            // Distance par l'amplitude (puissance émise connue, ±3 dB : ±25 %),
                            // moyennée ; la manœuvre affine ensuite par les relèvements
                            let r_amp = rel.range * (1.0 + 0.25 * gauss(4)).max(0.3);
                            t.esm_amp = if t.esm_amp > 0.0 { t.esm_amp + (r_amp - t.esm_amp) * 0.1 } else { r_amp };
                            t.esm_fix = tma_solve_prior(&t.esm_pts, clock, 1.0, Some((t.esm_amp, 0.25 * t.esm_amp))).filter(|f| f.sigma < 0.4 * f.range).map(|f| {
                                let (la, lo) = from_enu(t.esm_ref.0, t.esm_ref.1, f.x, f.y);
                                (la, lo, f.sigma)
                            });
                        }
                    }
                }
            }
            if t.esm && !esm_prev && t.hostile {
                let (name, _, _) = emitter_of(t.icao).unwrap_or(("?", 0.0, 0.0));
                msgs.push(format!("ESM : {name} AU {:03.0} — EMETTEUR HOSTILE", wrap360(t.esm_brg)));
            }
            if !t.esm && t.radar_age > 30.0 {
                t.esm_pts.clear();
                t.esm_amp = 0.0;
            }
            // DAS : détection infrarouge 360° (réacteurs ; post-combustion en combat)
            t.das = false;
            if das_on && !t.false_alarm && !t.clutter {
                let burner = t.threat >= 3 || t.evade_t > 0.0;
                if rel.range < das_range_nm(t.icao, burner) * NM && t.masked.is_none() {
                    t.das = true;
                    t.das_brg = rel.brg + gauss(2) * 0.3;
                    t.das_el = rel.el + gauss(4) * 0.3;
                }
            }
            // EOTS (caméra de visée + télémètre laser) : la cible suivie (lock, formation,
            // interception) vue par le DAS à moins de 20 NM reste pistée même radar perdu (creux
            // Doppler, silence radio)
            t.eots = (stt || ftrack) && t.das && rel.range < 20.0 * NM && t.masked.is_none();
            if t.eots && t.radar_age > 0.5 {
                (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg, t.tr_tas, t.tr_vs) = (t.lat, t.lon, t.alt, t.hdg, t.tas, t.vs);
                t.eots_age = 0.0;
            } else {
                t.eots_age += dt;
            }
            // Preuve hostile (émetteur ESM hostile, accrochage RWR, NCTR) sans réponse IFF ami
            if t.hostile && t.ident != Iff::Ami && (t.esm || t.threat >= 3 || t.nctr.is_some()) {
                if t.ident != Iff::Hostile {
                    msgs.push(format!("ID : {} HOSTILE ({})", disp_call(t), if t.threat >= 3 { "ACCROCHAGE RWR" } else if t.esm { "EMETTEUR ESM" } else { "NCTR" }));
                }
                t.ident = Iff::Hostile;
            }
            // Télémétrie passive en HOJ : relèvements à 2 Hz pendant que l'avion manœuvre
            let mut tma_good = false;
            if stt && t.hoj {
                if t.tma_pts.is_empty() {
                    t.tma_ref = (ac.lat, ac.lon);
                }
                t.tma_dt += dt;
                if t.tma_dt >= 0.5 {
                    t.tma_dt = 0.0;
                    let (px, py) = enu_offset(t.tma_ref.0, t.tma_ref.1, ac.lat, ac.lon);
                    let (tx, ty) = enu_offset(t.tma_ref.0, t.tma_ref.1, t.lat, t.lon);
                    t.tma_pts.push((clock, px, py, (tx - px).atan2(ty - py) + (t.strobe_brg - rel.brg).to_radians()));
                    t.tma_pts.retain(|p| clock - p.0 <= TMA_WIN);
                    let fix = tma_solve(&t.tma_pts, clock, TMA_SIGMA_DEG);
                    t.tma = fix.as_ref().map(|f| (f.range, f.sigma));
                    if let Some(f) = fix.filter(|f| f.sigma < TMA_OK * f.range) {
                        (t.tr_lat, t.tr_lon) = from_enu(t.tma_ref.0, t.tma_ref.1, f.x, f.y);
                        t.tr_alt = ac.alt + f.range * t.strobe_el.to_radians().tan();
                        t.tr_hdg = wrap360(f.vx.atan2(f.vy).to_degrees());
                        t.tr_tas = f.vx.hypot(f.vy);
                    }
                }
                tma_good = t.tma.is_some_and(|(r, sg)| sg < TMA_OK * r);
            } else {
                t.tma_pts.clear();
                t.tma = None;
                t.tma_dt = 0.0;
            }
            // Hostile sous STT (alerte RWR) : mise en travers, descente (visée basse = creux
            // Doppler), paillettes toutes les 2.5 s
            // Leader de formation (police) : pistage discret (TWS, puis EO/DAS au contact), jamais
            // d'accrochage de tir perçu — il ne fuit pas
            let spiked = stt && radar_on && !(lpi && rel.range > LPI_NM * NM) && form_lead != Some(t.id);
            if t.hostile && spiked {
                let to_own = wrap360(rel.brg + 180.0);
                let (b1, b2) = (wrap360(to_own + 90.0), wrap360(to_own - 90.0));
                let beam = if wrap180(b1 - t.hdg).abs() < wrap180(b2 - t.hdg).abs() { b1 } else { b2 };
                // Cap de travers choisi à l'alerte, repris si la menace a bougé de plus de 30°
                if t.evade_t <= 0.0 || wrap180(beam - t.hdg_tgt).abs() > 30.0 {
                    t.hdg_tgt = beam;
                }
                t.evade_t = 15.0;
                if ac.alt > 3_000.0 {
                    t.alt_tgt = t.alt_tgt.min(1_500.0);
                }
                t.chaff_t -= dt;
                if t.chaff_t <= 0.0 {
                    t.chaff_t = 2.5;
                    // Paillettes efficaces quand la cible est proche du travers (même Doppler)
                    if !t.hoj && st.vr.abs() < 150.0 && rn[7] < 0.4 {
                        chaff_break = Some(disp_call(t));
                    }
                }
            }
            // ADS-B (1 Hz, position exacte), Link 16 (amis équipés, pistes AWACS)
            t.adsb = t.adsb_out && t.squawk > 0 && rel.range < 150.0 * NM;
            // (AWACS MAGIC en service : couverture de 150 NM autour de nous, furtifs exclus)
            let stealth = matches!(t.icao, "F22" | "F35");
            let seen_by_awacs = awacs.iter().any(|&(la, lo)| dist_brg(la, lo, t.lat, t.lon).0 < 250.0 * NM) || (awacs_on && !stealth && rel.range < if magic_ids.contains(&t.id) { 300.0 } else { 150.0 } * NM);
            t.dl = t.l16 || seen_by_awacs;
            if t.l16 {
                // Ami équipé Link 16 (PPLI) : identité, indicatif et plateforme
                t.ident = t.iff;
                t.ident_call = true;
                t.type_known = true;
            } else if seen_by_awacs {
                // Piste AWACS : son interrogateur n'identifie que les avions à transpondeur
                // (Mode S : indicatif, jamais le type) ; sans transpondeur, piste inconnue ; MAGIC
                // déclare hostiles les chasseurs adverses (ESM + NCTR de bord)
                if t.hostile {
                    if t.ident != Iff::Hostile {
                        t.ident = if awacs_on { Iff::Hostile } else { Iff::Inconnu };
                    }
                } else if t.squawk > 0 {
                    if t.ident == Iff::NonId {
                        t.ident = if t.mil { t.iff } else { Iff::Neutre };
                    }
                    t.ident_call = true;
                    t.squawk_known = true;
                }
            }
            // ADS-B : indicatif et code diffusés, jamais le type (photo ou identification visuelle)
            if t.adsb {
                t.ident = Iff::Neutre;
                t.ident_call = true;
                t.squawk_known = true;
            }
            // Réponse IFF
            if t.iff_t > 0.0 {
                t.iff_t -= dt;
                if t.iff_t <= 0.0 {
                    let r = if t.hostile || (!t.mil && t.squawk == 0) {
                        if t.ident != Iff::Hostile {
                            t.ident = Iff::Inconnu;
                        }
                        "SANS REPONSE - INCONNU"
                    } else if t.mil {
                        t.ident = Iff::Ami;
                        t.squawk_known = true;
                        "MODE 5 VALIDE - AMI"
                    } else {
                        t.ident = Iff::Neutre;
                        t.squawk_known = true;
                        t.ident_call = true;
                        "MODE 3/C/S - NEUTRE"
                    };
                    msgs.push(format!("IFF {} : {r}", disp_call(t)));
                }
            }
            if t.radar_age > MEM_S {
                t.det_n = 0;
            }
            if hit {
                t.radar_age = 0.0;
                t.det_n += 1;
                t.hits = if stt || tws.contains(&t.id) { t.hits + 1 } else { 0 };
                t.vc_meas = rel.closure_kt;
            }
            // Mise à jour de la piste : ADS-B > radar > Link 16 > extrapolation
            t.adsb_t += dt;
            t.dl_t += dt;
            if t.adsb && t.adsb_t >= 1.0 {
                t.adsb_t = 0.0;
                (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg, t.tr_tas, t.tr_vs) = (t.lat, t.lon, t.alt, t.hdg, t.tas, t.vs);
            } else if hit && !t.adsb {
                let (sr, sa) = if stt { (15.0 + 0.0005 * rel.range, 0.1) } else { (30.0 + 0.002 * rel.range, 0.5) };
                let (d, b) = dist_brg(ac.lat, ac.lon, t.lat, t.lon);
                let (la, lo) = destination(ac.lat, ac.lon, b + gauss(2) * sa, (d + gauss(0) * sr).max(0.0));
                t.tr_lat = la;
                t.tr_lon = lo;
                // Altitude : Mode C si connu (au 100 ft), sinon site radar (erreur ∝ distance)
                // (multitrajet : le site mesuré hésite entre la cible et son image sous la surface)
                t.tr_alt = if t.squawk_known {
                    (t.alt / FT / 100.0).round() * 100.0 * FT
                } else if t.multipath {
                    (t.alt + gauss(4) * (t.alt - t.gnd).max(30.0) + gauss(4) * rel.range * sa.to_radians()).max(t.gnd)
                } else {
                    t.alt + gauss(4) * rel.range * sa.to_radians()
                };
                if t.hits >= 2 {
                    let (sh, sv) = if stt { (1.0, 0.01) } else { (4.0, 0.04) };
                    t.tr_hdg = wrap360(t.hdg + (rn[1] - 0.5) * 2.0 * sh);
                    t.tr_tas = t.tas * (1.0 + (rn[3] - 0.5) * 2.0 * sv);
                    t.tr_vs = t.vs;
                }
            } else if t.dl && !t.adsb && t.dl_t >= 4.0 {
                t.dl_t = 0.0;
                (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg, t.tr_tas, t.tr_vs) = (t.lat, t.lon, t.alt, t.hdg, t.tas, t.vs);
            } else if t.vel_ok && !tma_good {
                let (la, lo) = destination(t.tr_lat, t.tr_lon, t.tr_hdg, t.tr_tas * dt);
                t.tr_lat = la;
                t.tr_lon = lo;
                t.tr_alt += t.tr_vs * dt;
            }
            // Piste ESM seule (pas de piste radar / coopérative) : position de la géolocalisation
            if t.radar_age > MEM_S && !t.adsb && !t.dl {
                if let Some((la, lo, _)) = t.esm_fix {
                    (t.tr_lat, t.tr_lon) = (la, lo);
                }
            }
            t.vel_ok = t.adsb || t.dl || t.hits >= 2 || tma_good || t.eots;
        }
        self.events.extend(msgs);
        self.launches.extend(launches);
        // Lock Link 16 : notre radar accroche la cible dès qu'il la détecte (passage en STT)
        if self.dl_lock {
            match self.lock.and_then(|id| self.list.iter().find(|t| t.id == id)) {
                Some(t) if t.radar_age < 0.2 && radar_on => {
                    let c = disp_call(t);
                    self.dl_lock = false;
                    self.events.push(format!("RADAR : ACQUISITION STT SUR {c} (CIBLE ASSIGNEE PAR MAGIC)"));
                }
                Some(_) => {}
                None => self.dl_lock = false,
            }
        }
        self.awacs_step(ac, dt);
        // Bandit verrouillé (HOSTILE ou sans réponse IFF) : question interception / cap actuel
        if let Some(id) = self.lock {
            // (cible déjà engagée via MAGIC : pas de seconde question)
            if self.prompt.is_none() && self.form.is_none() && self.intercept != Some(id) && self.hold != Some(id) && !self.prompted.contains(&id) {
                if self.list.iter().any(|t| t.id == id && matches!(t.ident, Iff::Hostile | Iff::Inconnu) && !t.false_alarm && !t.clutter) {
                    self.prompt = Some((id, self.clock));
                    self.prompted.push(id);
                }
            }
        }
        if let Some((_, t0)) = self.prompt {
            if self.clock - t0 > 20.0 {
                let m = self.decline_intercept();
                self.events.push(format!("SANS REPONSE : {m}"));
            }
        }
        // Fausses alarmes : position aléatoire dans le volume de balayage
        if frame && self.false_alarms {
            let rate = if mode == RadarMode::Tws { FA_TWS } else { FA_RWS };
            if self.rand() < rate {
                let az = (self.rand() * 2.0 - 1.0) * az_lim;
                let d = (5.0 + self.rand() * (R0_NM - 5.0)) * NM;
                let el = ((self.rand() * 2.0 - 1.0) * 10.0f64).to_radians();
                let (lat, lon) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + az), d);
                let alt = (ac.alt + d * el.tan()).max(300.0);
                let id = self.next_id;
                self.next_id += 1;
                self.list.push(Target {
                    id,
                    call: String::new(),
                    icao: "----",
                    lat,
                    lon,
                    alt,
                    alt_tgt: alt,
                    tr_lat: lat,
                    tr_lon: lon,
                    tr_alt: alt,
                    turn_t: 1e9,
                    radar_age: 0.0,
                    det_n: 1,
                    iff_t: -1.0,
                    false_alarm: true,
                    ..Default::default()
                });
            }
        }
        if let Some(c) = chaff_break {
            if self.lock.is_some() {
                self.lock = None;
                self.lock_loss_t = 0.0;
                self.events.push(format!("LOCK PERDU {c} — PAILLETTES"));
            }
        }
        // Échos de sol mobiles (véhicules rapides, trains) : vitesse radiale au-delà du creux
        // Doppler, dans la zone où le faisceau touche le sol ; terre seulement
        if frame && self.false_alarms && self.rand() < 0.2 {
            let agl = (ac.alt - own_gnd).max(30.0);
            let r_min = agl / EL_LIM.to_radians().sin();
            if r_min < 30.0 * NM {
                let az = (self.rand() * 2.0 - 1.0) * az_lim;
                let d = r_min + self.rand() * (30.0 * NM - r_min);
                let (lat, lon) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + az), d);
                if let Some(z) = crate::tiles::elevation(lat, lon).filter(|z| *z > 1.0) {
                    let id = self.next_id;
                    self.next_id += 1;
                    let hdg = self.rand() * 360.0;
                    let tas = 28.0 + self.rand() * 20.0;
                    let life = 10.0 + self.rand() * 30.0;
                    self.list.push(Target {
                        id,
                        call: String::new(),
                        icao: "----",
                        lat,
                        lon,
                        alt: z + 3.0,
                        alt_tgt: z + 3.0,
                        tas,
                        hdg,
                        hdg_tgt: hdg,
                        tr_lat: lat,
                        tr_lon: lon,
                        tr_alt: z + 3.0,
                        tr_hdg: hdg,
                        tr_tas: tas,
                        turn_t: 1e9,
                        rcs: 10.0,
                        radar_age: 1e9,
                        iff_t: -1.0,
                        gnd: z,
                        clutter: true,
                        life,
                        ..Default::default()
                    });
                }
            }
        }
        // ACM : acquisition automatique de la première cible détectable dans le volume
        if self.acm != Acm::Off && self.lock.is_none() {
            let pitch = ac.pitch_att().to_degrees();
            let mut best: Option<(f64, u32)> = None;
            for t in &self.list {
                if t.radar_age >= FRESH_S || t.false_alarm {
                    continue;
                }
                let r = Traffic::rel(ac, t);
                let el = r.el - pitch;
                let inside = match self.acm {
                    Acm::Bore => r.az.abs() < 3.0 && el.abs() < 3.0,
                    Acm::Vs => r.az.abs() < 2.0 && (-2.0..40.0).contains(&el),
                    Acm::Off => false,
                };
                if inside && r.range < ACM_NM * NM && best.is_none_or(|b| r.range < b.0) {
                    best = Some((r.range, t.id));
                }
            }
            if let Some((_, id)) = best {
                if let Ok(c) = self.try_lock(id) {
                    self.events.push(format!("ACM {} : LOCK {c}", if self.acm == Acm::Bore { "BORE" } else { "VS" }));
                    self.acm = Acm::Off;
                }
            }
        }
        // Rupture de poursuite (STT) après 2 s sans détection
        if self.lock.is_some() {
            match lock_why {
                Some(w) => {
                    self.lock_loss_t += dt;
                    if self.lock_loss_t > STT_BREAK_S {
                        let call = self.locked_call().unwrap_or_default();
                        self.lock_loss_t = 0.0;
                        let l16 = self.awacs_on && self.lock.and_then(|id| self.list.iter().find(|t| t.id == id)).is_some_and(|t| t.dl);
                        if l16 {
                            // Piste toujours tenue par MAGIC : le lock repasse sur le Link 16
                            self.dl_lock = true;
                            self.events.push(format!("LOCK RADAR PERDU {call} ({w}) — PISTE LINK 16 MAGIC CONSERVEE"));
                        } else {
                            self.lock = None;
                            self.events.push(format!("LOCK PERDU {call} — {w}"));
                        }
                    }
                }
                None => self.lock_loss_t = 0.0,
            }
        }
        let views: Vec<Target> = self.list.iter().map(Self::view).collect();
        SNAP.with(|s| *s.borrow_mut() = (views, self.lock, self.aa));
        MODE.with(|m| m.set(self.mode));
        ACM.with(|m| m.set(self.acm));
        SENS.with(|c| c.set((self.radar_on, self.lpi, self.raid, self.esm_on, self.das_on, self.jam)));
        AWACS_TGT.with(|c| c.set(if self.awacs_on { self.awacs_tgt } else { None }));
        let pr = self.prompt.and_then(|(id, t0)| {
            let t = self.list.iter().find(|t| t.id == id)?;
            let r = Traffic::rel(ac, t);
            let (h, alt, msa, bandit, _) = Self::intercept_plan(ac, t);
            Some((
                if self.prompt_awacs { format!("MAGIC : COMMIT ? BANDIT {} — BRA {:03.0}/{:.0} FL{:03.0}", disp_call(t), r.brg, r.range / NM, bandit / 100.0) } else { format!("BANDIT {} {} — {:.0} NM AU {:03.0}, {:.0} FT", disp_call(t), t.ident.label(), r.range / NM, r.brg, bandit) },
                if ac.d.mach > HYPER_MACH { format!("M{:.1} : DESCENTE D'ABORD", ac.d.mach) } else { format!("CAP {h:03.0}  ALT SURETE {alt:.0} FT (MSA {msa:.0})") },
                (20.0 - (self.clock - t0)).max(0.0),
            ))
        });
        PROMPT.with(|p| *p.borrow_mut() = pr);
        let q = self.mission.as_ref().map(|m| (m.steps, m.outcome.clone(), self.mission_target().map(disp_call).unwrap_or_default(), self.clock - m.t0));
        QRA.with(|x| *x.borrow_mut() = q);
        let hint = self.mission.as_ref().filter(|m| m.outcome.is_none()).map(|m| {
            let rogue = self.mission_target().is_some_and(|t| t.rogue);
            if let Some(st) = m.shadow {
                format!("PISTAGE EN COURS {:.0}:{:02.0} / 10:00 — RELEVE A VENIR", (st / 60.0).floor(), st % 60.0)
            } else if m.renegade {
                "RENEGADE : PISTAGE (POSTE TRAIL, RAPPORTS CDC)".to_string()
            } else if rogue && m.steps[5] && !m.warned {
                "NON COOPERATIF : SEMONCE (LEURRES DEVANT LE POSTE) PUIS PISTAGE".to_string()
            } else {
                let k = m.steps.iter().position(|x| !*x).unwrap_or(7);
                format!("{} > {}", QRA_STEPS[k].0, QRA_STEPS[k].1)
            }
        });
        QRA_HINT.with(|x| *x.borrow_mut() = hint);
        let fi = self.form.as_ref().map(|f| {
            let call = self.list.iter().find(|t| t.id == f.lead).map(disp_call).unwrap_or_default();
            let ph = ["RALLIEMENT", "JONCTION", "EN POSITION"][f.phase as usize];
            if f.slow && !f.mode.is_empty() {
                let lead_kt = self.list.iter().find(|t| t.id == f.lead).map_or(0.0, |t| t.tas / KT);
                format!("FORMATION {} {call} - {} - LEADER {lead_kt:.0} KT - SURVEILLANCE VISUELLE", f.pos.label(), f.mode)
            } else if let Some((trk, v, tt)) = f.rejoin {
                let tti = if tt.is_finite() { format!("{:.0}:{:02.0}", (tt / 60.0).floor(), tt % 60.0) } else { "--".into() };
                format!("FORMATION {} {call} - REJOINTE {:.1} NM  CAP {trk:03.0}  {:.0} KT  TTI {tti}", f.pos.label(), f.err.0.hypot(f.err.1) / NM, v / KT)
            } else {
                format!("FORMATION {} {call} - {ph}  AV {:+.0} M  LAT {:+.0} M  VERT {:+.0} M", f.pos.label(), f.err.0, f.err.1, f.err.2)
            }
        });
        FORM_INFO.with(|f| *f.borrow_mut() = fi);
        let fh = self.form.as_ref().map(|f| {
            let call = self.list.iter().find(|t| t.id == f.lead).map(disp_call).unwrap_or_default();
            let lbl = if f.slow && !f.mode.is_empty() {
                format!("{} {call} {}", f.pos.label(), f.mode)
            } else if let Some((trk, v, tt)) = f.rejoin {
                let tti = if tt.is_finite() { format!("{:.0}:{:02.0}", (tt / 60.0).floor(), tt % 60.0) } else { "--".into() };
                format!("REJOINTE {call} {:.1} NM  H{trk:03.0} {:.0}KT TTI {tti}", f.err.0.hypot(f.err.1) / NM, v / KT)
            } else {
                format!("{} {call} {}", f.pos.label(), ["RALLIEMENT", "JONCTION", "EN POSTE"][f.phase as usize])
            };
            (lbl, f.err.0, f.err.1, f.err.2, f.phase == 2)
        });
        FORM_HUD.with(|f| *f.borrow_mut() = fh);
        let task = self.next_action(ac).map(|(tk, a, _)| (tk, a));
        TASK.with(|t| *t.borrow_mut() = task);
        // Avions réels (vus à l'œil) pour le rendu 3D : position vraie, cap, pente, inclinaison
        VIS.with(|v| {
            *v.borrow_mut() = self
                .list
                .iter()
                .filter(|t| !t.false_alarm && !t.clutter)
                .map(|t| (t.icao, t.lat, t.lon, t.alt, t.hdg, (t.vs / t.tas.max(1.0)).atan(), t.bank, t.mil, t.id))
                .collect()
        });
        PHOTO.with(|p| *p.borrow_mut() = self.photos.last().cloned());
    }

    /// Vue affichée d'une cible : piste estimée et identité connue (jamais la vérité).
    pub fn view(t: &Target) -> Target {
        let mut v = t.clone();
        (v.lat, v.lon, v.alt, v.hdg, v.vs) = (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg, t.tr_vs);
        v.tas = if t.vel_ok { t.tr_tas } else { 0.0 };
        v.iff = t.ident;
        v.call = disp_call(t);
        if !t.type_known {
            v.icao = "----";
            v.name = if t.ident == Iff::Ami { "AMI (MODE 5), TYPE INCONNU" } else { "TYPE INCONNU" };
            v.operator = "--";
            v.mission = "--";
        }
        if !t.squawk_known {
            v.squawk = 0;
        }
        if !t.ident_call || !t.type_known {
            v.org.clear();
            v.dest.clear();
        }
        v
    }

    /// Engage la formation sur la cible verrouillée.
    pub fn form_on(&mut self, pos: FormPos) -> Result<String, String> {
        // Mission QRA en cours : la formation se fait sur la cible de la mission
        let qra = self.mission.as_ref().filter(|m| m.outcome.is_none()).map(|m| m.target).filter(|id| self.list.iter().any(|t| t.id == *id));
        if let Some(q) = qra {
            if self.lock != Some(q) {
                self.lock = Some(q);
                self.lock_loss_t = 0.0;
            }
        }
        if let Some(m) = self.own.as_ref().map(|a| a.d.mach).filter(|m| *m > HYPER_MACH) {
            return Err(format!("FORMATION : IMPOSSIBLE A M{m:.1} (STATO / SCRAMJET) — DESCENTE D'ABORD (instruction DESCENTE)"));
        }
        let id = self.lock.ok_or("FORMATION : AUCUNE CIBLE VERROUILLEE (LOCK)")?;
        let t = self.list.iter().find(|t| t.id == id).ok_or("FORMATION : CIBLE PERDUE")?;
        if t.hoj {
            return Err("FORMATION : CIBLE EN HOJ (PAS DE DISTANCE)".into());
        }
        let call = disp_call(t);
        let warn = if t.ident == Iff::Hostile { " — ATTENTION : LEADER HOSTILE" } else if qra.is_some() { " — CIBLE QRA" } else { "" };
        // La formation remplace une interception en cours ; plus de question en attente
        self.intercept = None;
        self.prompt = None;
        self.form = Some(Formation { lead: id, pos, phase: 0, err: (0.0, 0.0, 0.0), rock_t: 0.0, lead_f: None, lead_w: 0.0, ec_dot: 0.0, slow: false, rejoin: None, weave: 1.0, mode: "", floor_warned: false, joined: false, ei: (0.0, 0.0) });
        Ok(format!("FORMATION {} SUR {call} — RALLIEMENT{warn}", pos.label()))
    }

    /// Photo EO/IR de la cible verrouillée : identification si assez de pixels sur l'envergure
    /// (type à 24 px, immatriculation / indicatif à 120 px), sinon rapprochement indiqué.
    pub fn photo(&mut self, ac: &Aircraft) -> Result<String, String> {
        let id = self.lock.ok_or("PHOTO : AUCUNE CIBLE VERROUILLEE")?;
        let n = self.photos.last().map_or(1, |p| p.n + 1);
        let t = self.list.iter_mut().find(|t| t.id == id).ok_or("PHOTO : CIBLE PERDUE")?;
        if t.false_alarm || t.clutter {
            return Err("PHOTO : RIEN DANS LE CHAMP (ECHO PARASITE)".into());
        }
        let r = Traffic::rel(ac, t);
        if r.range > EO_MAX_NM * NM || los_mask(ac, t).is_some() {
            return Err(format!("PHOTO : HORS PORTEE EO ({:.0} NM, MAX {EO_MAX_NM:.0})", r.range / NM));
        }
        let size = eo_size(t.icao);
        let px = size / r.range * EO_PX_RAD;
        let ident = px >= EO_ID_PX;
        let before = disp_call(t);
        if ident {
            t.type_known = true;
            if px >= EO_REG_PX && !t.hostile {
                t.ident_call = true;
            }
        }
        // Direction vers la caméra dans le repère de l'œil (est, haut, -nord)
        let (e, nn) = enu_offset(t.lat, t.lon, ac.lat, ac.lon);
        let up = ac.alt - t.alt;
        let l = (e * e + nn * nn + up * up).sqrt().max(1.0);
        let label = if ident { format!("{} {}", t.icao, t.name) } else { "NON IDENTIFIABLE".into() };
        let msg = if ident {
            format!("PHOTO {n:02} {before} : {} {} — {:.0} PX{}", t.icao, t.name, px, if px >= EO_REG_PX && !t.hostile { format!(" — {}", t.call) } else { String::new() })
        } else {
            format!("PHOTO {n:02} {before} : {:.0} PX — TROP LOIN POUR IDENTIFIER, RAPPROCHER A {:.1} NM", px, size * EO_PX_RAD / EO_ID_PX / NM)
        };
        self.photos.push(Photo {
            n,
            id,
            icao: t.icao,
            label,
            range: r.range,
            look: ((e / l) as f32, (up / l) as f32, (-nn / l) as f32),
            hdg: t.hdg,
            pitch: (t.vs / t.tas.max(1.0)).atan(),
            bank: t.bank,
            px,
            ident,
            time: self.clock,
        });
        if self.photos.len() > 12 {
            self.photos.remove(0);
        }
        Ok(msg)
    }

    /// AWACS MAGIC : image tactique (90 s), annonces de menace (bandit face à nous ou dans nos 6 h à
    /// moins de 25 NM), proposition d'engagement sur le bandit le plus proche (COMMIT ?).
    fn awacs_step(&mut self, ac: &Aircraft, dt: f64) {
        if !self.awacs_on {
            return;
        }
        // Cible gardée pendant la descente : interception dès le retour sous Mach 3 ; perdue si MAGIC
        // ne la voit plus
        if let Some(id) = self.hold {
            match self.list.iter().find(|t| t.id == id && (t.dl || Traffic::known(t))) {
                None => {
                    self.hold = None;
                    self.events.push("MAGIC : CIBLE GARDEE PERDUE — FIN DU COMMIT".into());
                }
                Some(t) if ac.d.mach < HYPER_MACH => {
                    let c = disp_call(t);
                    self.hold = None;
                    self.commit_req = true;
                    self.events.push(format!("MAGIC : DARKSTAR OPERATIONNEL M{:.1} — INTERCEPTION {c}", ac.d.mach));
                }
                Some(_) => {}
            }
        }
        // Désignation MAGIC périmée (cible disparue)
        if self.awacs_tgt.is_some_and(|id| !self.list.iter().any(|t| t.id == id)) {
            self.awacs_tgt = None;
        }
        let now = self.clock;
        let bra = |t: &Target| -> (f64, f64, &'static str, f64) {
            let r = Traffic::rel(ac, t);
            let asp = r.aspect.abs();
            let a = if asp < 45.0 { "HOT" } else if asp < 135.0 { "FLANC" } else { "COLD" };
            (r.brg, r.range / NM, a, r.az)
        };
        let mut hostiles: Vec<(&Target, f64)> = self.list.iter().filter(|t| t.hostile && t.dl && !t.false_alarm).map(|t| (t, Traffic::rel(ac, t).range)).collect();
        hostiles.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut ev = Vec::new();
        // Menaces
        for (t, _) in &hostiles {
            let (b, nm, a, az) = bra(t);
            let behind = az.abs() > 120.0;
            if nm < 25.0 && (a == "HOT" || behind) {
                let last = self.threat_last.iter().find(|x| x.0 == t.id).map_or(-1e9, |x| x.1);
                // Ailier du même groupe annoncé à l'instant : une seule annonce par groupe
                let mate = hostiles.iter().any(|(o, _)| o.id != t.id && dist_brg(o.lat, o.lon, t.lat, t.lon).0 < 3.0 * NM && self.threat_last.iter().any(|x| x.0 == o.id && now - x.1 < 30.0));
                if mate {
                    self.threat_last.retain(|x| x.0 != t.id);
                    self.threat_last.push((t.id, now));
                } else if now - last > 30.0 {
                    let clock_h = ((wrap360(b - ac.hdg_deg()) / 30.0).round() as i32 + 11) % 12 + 1;
                    ev.push(format!("MAGIC : DARKSTAR, THREAT ! BANDIT BRA {b:03.0}/{nm:.0}, FL{:03.0}, {a}{}", t.alt / FT / 100.0, if behind { format!(" — DANS VOS {clock_h}H !") } else { String::new() }));
                    self.threat_last.retain(|x| x.0 != t.id);
                    self.threat_last.push((t.id, now));
                }
            }
        }
        // Image tactique : contacts à moins de 3 NM l'un de l'autre = un groupe ; annoncée quand
        // elle change (nombre de groupes, groupe qui passe HOT), sinon rappel toutes les 5 min
        self.pic_t -= dt;
        let near: Vec<&Target> = hostiles.iter().filter(|h| h.1 < 80.0 * NM).map(|h| h.0).collect();
        let mut groups: Vec<Vec<&Target>> = Vec::new();
        for t in &near {
            match groups.iter_mut().find(|g| dist_brg(g[0].lat, g[0].lon, t.lat, t.lon).0 < 3.0 * NM) {
                Some(g) => g.push(t),
                None => groups.push(vec![t]),
            }
        }
        let sig: Vec<(usize, bool)> = groups.iter().map(|g| (g.len(), bra(g[0]).2 == "HOT")).collect();
        let changed = sig != self.pic_sig;
        if !groups.is_empty() && (self.pic_t <= 0.0 || (changed && self.pic_t < 270.0)) {
            self.pic_t = 300.0;
            self.pic_sig = sig;
            let txt: Vec<String> = groups.iter().take(3).map(|g| {
                let (b, nm, a, _) = bra(g[0]);
                let n = if g.len() > 1 { format!(", {} CONTACTS", g.len()) } else { String::new() };
                format!("BRA {b:03.0}/{nm:.0} FL{:03.0} {a}{n}", g[0].alt / FT / 100.0)
            }).collect();
            let n = groups.len();
            ev.push(format!("MAGIC : PICTURE, {n} GROUPE{} HOSTILE{} — {}", if n > 1 { "S" } else { "" }, if n > 1 { "S" } else { "" }, txt.join(" ; ")));
        } else if groups.is_empty() {
            self.pic_sig.clear();
        }
        // Proposition d'engagement sur le bandit le plus proche (< 60 NM)
        let busy = self.prompt.is_some() || self.intercept.is_some() || self.form.is_some() || self.mission.as_ref().is_some_and(|m| m.outcome.is_none());
        let busy = busy || self.hold.is_some();
        if !busy {
            self.declined.retain(|x| now - x.1 < 180.0);
            if let Some((t, _)) = hostiles.iter().find(|(t, r)| *r < 60.0 * NM && !self.declined.iter().any(|x| x.0 == t.id) && Some(t.id) != self.lock) {
                let (b, nm, a, _) = bra(t);
                ev.push(format!("MAGIC : DARKSTAR, COMMIT SUR BANDIT BRA {b:03.0}/{nm:.0}, FL{:03.0}, {a} ? (F10 OUI / F12 NON)", t.alt / FT / 100.0));
                self.prompt = Some((t.id, now));
                self.prompt_awacs = true;
                self.awacs_tgt = Some(t.id);
            }
        }
        self.events.extend(ev);
    }

    /// Demande d'image tactique à MAGIC.
    pub fn picture(&mut self) -> Result<String, String> {
        if !self.awacs_on {
            return Err("AWACS HORS SERVICE (AWACS ON)".into());
        }
        self.pic_t = 0.0;
        Ok("MAGIC : DEMANDE D'IMAGE".into())
    }

    /// Verrouille la cible de la mission QRA.
    pub fn lock_mission(&mut self) -> Result<String, String> {
        let id = self.mission.as_ref().filter(|m| m.outcome.is_none()).map(|m| m.target).ok_or("LOCK QRA : PAS DE MISSION")?;
        self.try_lock(id)
    }

    /// Tâche en cours et action suivante (exécutée par F10) : (tâche, libellé, instruction).
    pub fn next_action(&self, ac: &Aircraft) -> Option<(String, Option<String>, String)> {
        let act = |l: &str, c: &str| (Some(l.to_string()), c.to_string());
        if let Some(id) = self.hold {
            let call = self.list.iter().find(|t| t.id == id).map(disp_call).unwrap_or_default();
            return Some((format!("MAGIC GARDE {call} — DESCENTE M{:.1} > M{HYPER_MACH:.0}", ac.d.mach), None, String::new()));
        }
        if ac.d.mach > HYPER_MACH && self.prompt.is_some() && self.prompt_awacs {
            let (l, c) = act("COMMIT (CIBLE GARDEE)", "COMMIT");
            return Some(("MAGIC : COMMIT EN HYPERSONIQUE".to_string(), l, c));
        }
        // Hypersonique : d'abord la descente / décélération (interception impossible)
        if ac.d.mach > HYPER_MACH && (self.prompt.is_some() || self.mission.as_ref().is_some_and(|m| m.outcome.is_none())) {
            let (l, c) = act("DESCENTE HYPERSONIQUE", "DESCENTE");
            return Some((format!("M{:.1} : INTERCEPTION IMPOSSIBLE", ac.d.mach), l, c));
        }
        if let Some((id, _)) = self.prompt {
            let call = self.list.iter().find(|t| t.id == id).map(disp_call).unwrap_or_default();
            let (l, c) = if self.prompt_awacs { act("COMMIT (MAGIC)", "COMMIT") } else { act("INTERCEPTER", "INTERCEPTER") };
            return Some((format!("BANDIT {call}"), l, c));
        }
        if let Some(m) = self.mission.as_ref().filter(|m| m.outcome.is_none()) {
            let t = self.list.iter().find(|t| t.id == m.target)?;
            let call = disp_call(t);
            let done = m.steps.iter().filter(|x| **x).count();
            let r = Traffic::rel(ac, t).range / NM;
            let in_form = self.form.as_ref().is_some_and(|f| f.lead == t.id);
            let in_pos = self.form.as_ref().is_some_and(|f| f.lead == t.id && f.phase == 2);
            let (step, (l, c)) = if let Some(st) = m.shadow {
                (format!("PISTAGE {:.0}:{:02.0}/10:00", (st / 60.0).floor(), st % 60.0), act("RAPPORT", "RAPPORT"))
            } else if m.renegade {
                ("RENEGADE".to_string(), act("PISTAGE", "PISTAGE"))
            } else if self.lock != Some(t.id) && !in_form {
                (format!("CIBLE {r:.0} NM"), act("VERROUILLER LA CIBLE", "LOCK QRA"))
            } else if !m.steps[1] {
                ("IDENTIFICATION".to_string(), act("IFF", "IFF"))
            } else if !in_form && self.intercept != Some(t.id) && r > 3.0 {
                (format!("CIBLE {r:.0} NM"), act("INTERCEPTER", "INTERCEPTER"))
            } else if !in_form && r > 3.0 {
                (format!("INTERCEPTION {r:.1} NM"), act("FORMATION POLICE", "FORMATION POLICE"))
            } else if !in_form {
                ("CONTACT".to_string(), act("FORMATION POLICE", "FORMATION POLICE"))
            } else if !in_pos && !m.steps[2] {
                (format!("REJOINTE {r:.1} NM"), (None, String::new()))
            } else if !m.steps[3] {
                ("EN POSTE".to_string(), act("PHOTO", "PHOTO"))
            } else if !m.steps[4] {
                ("IDENTIFIE".to_string(), act("APPEL 121.5", "APPEL"))
            } else if !m.steps[5] {
                ("APPEL FAIT".to_string(), act("SIGNAL SUIVEZ-MOI", "SIGNAL"))
            } else if t.rogue && !m.warned {
                ("NON COOPERATIF".to_string(), act("SEMONCE", "SEMONCE"))
            } else if t.rogue {
                ("NON COOPERATIF".to_string(), act("PISTAGE", "PISTAGE"))
            } else if !m.steps[6] {
                ("NOUS SUIT".to_string(), act("DEROUTER", "DEROUTER"))
            } else {
                ("DEROUTEMENT".to_string(), act("RAPPORT", "RAPPORT"))
            };
            return Some((format!("QRA {call}  {done}/8  {step}"), l, c));
        }
        let t = self.lock.and_then(|id| self.list.iter().find(|t| t.id == id))?;
        let call = disp_call(t);
        let r = Traffic::rel(ac, t).range / NM;
        let in_form = self.form.as_ref().is_some_and(|f| f.lead == t.id);
        let (l, c) = if t.ident == Iff::NonId {
            act("IFF", "IFF")
        } else if !in_form && self.intercept != Some(t.id) && r > 3.0 && matches!(t.ident, Iff::Hostile | Iff::Inconnu) {
            act("INTERCEPTER", "INTERCEPTER")
        } else if !in_form && r < 3.0 {
            act("FORMATION POLICE", "FORMATION POLICE")
        } else if in_form && !t.type_known {
            act("PHOTO", "PHOTO")
        } else {
            (None, String::new())
        };
        let tk = if in_form { format!("FORMATION {call}") } else if self.intercept == Some(t.id) { format!("INTERCEPTION {call} {r:.1} NM") } else { format!("LOCK {call} {r:.1} NM") };
        Some((tk, l, c))
    }

    /// Fin de formation, de pistage et d'interception.
    pub fn form_off(&mut self) -> String {
        let call = self.form.as_ref().and_then(|f| self.list.iter().find(|t| t.id == f.lead)).map(disp_call);
        self.form = None;
        self.intercept = None;
        if let Some(m) = self.mission.as_mut() {
            m.shadow = None;
        }
        match call {
            Some(c) => format!("FORMATION OFF ({c}) — PISTAGE ET INTERCEPTION ARRETES"),
            None => "FORMATION / PISTAGE / INTERCEPTION OFF".into(),
        }
    }

    /// Signal d'interception (balancement des ailes) : l'avion civil répond et suit nos consignes.
    pub fn signal(&mut self) -> Result<String, String> {
        let f = self.form.as_mut().ok_or("SIGNAL : PAS EN FORMATION")?;
        if f.phase < 2 {
            let d = f.err.0.hypot(f.err.1).hypot(f.err.2);
            return Err(format!("SIGNAL : HORS POSTE ({d:.0} M) — ATTENDRE EN POSITION"));
        }
        f.rock_t = 6.0;
        Ok("SIGNAL D'INTERCEPTION : BALANCEMENT DES AILES — SUIVEZ-MOI".into())
    }

    /// Une étape du calculateur de formation : consignes pour l'AP (pente, route, vitesse).
    pub fn formation_step(&mut self, ac: &Aircraft, dt: f64) -> Option<Form> {
        let f = self.form.as_mut()?;
        let Some(lt) = self.list.iter().find(|t| t.id == f.lead) else {
            self.form = None;
            self.events.push("FORMATION : LEADER PERDU — AP CAP / ALT".into());
            return None;
        };
        let (d_true, _) = dist_brg(ac.lat, ac.lon, lt.lat, lt.lon);
        // Leader : suivi optique (EO/IR, DAS) à moins de 4 NM, sinon piste (radar, ADS-B, Link 16)
        let visual = d_true < EO_TRACK_NM * NM;
        let (la, lo, al, lh, ltas, lvs) = if visual {
            (lt.lat, lt.lon, lt.alt, lt.hdg, lt.tas, lt.vs)
        } else if (Traffic::known(lt) || (lt.vel_ok && lt.radar_age < 30.0)) && !lt.hoj {
            (lt.tr_lat, lt.tr_lon, lt.tr_alt, lt.tr_hdg, lt.tr_tas, lt.tr_vs)
        } else {
            self.form = None;
            self.events.push("FORMATION : PISTE DU LEADER PERDUE — AP CAP / ALT".into());
            return None;
        };
        let k = (dt / 2.0).min(1.0);
        let (fh, ft, fv) = f.lead_f.unwrap_or((lh, ltas, lvs));
        let lf = (wrap360(fh + wrap180(lh - fh) * k), ft + (ltas - ft) * k, fv + (lvs - fv) * k);
        // Taux de virage du leader (deg/s), filtré : anticipation du virage
        let w_raw = if dt > 0.0 { wrap180(lf.0 - fh) / dt } else { 0.0 };
        f.lead_w += (w_raw - f.lead_w) * (dt / 0.7).min(1.0);
        f.lead_f = Some(lf);
        let (lh, ltas, lvs) = lf;
        let lw = f.lead_w;
        // Leader plus lent que notre vitesse minimale de manœuvre : escorte en S-turns derrière
        // et au-dessus de lui (cap décalé de acos(V leader / V propre), alternance à +/-1.5 NM de
        // sa route) ; en finale, orbite au-dessus du terrain jusqu'au posé
        let vmin = ac.v_min_maneuver();
        // Vitesse propre nécessaire pour suivre le leader au sol (vent arrière : plus faible)
        let v_req = {
            let h = lh.to_radians();
            (h.sin() * ltas - ac.wind.0).hypot(h.cos() * ltas - ac.wind.1)
        };
        f.slow = if f.slow { v_req < vmin + 5.0 } else { v_req < vmin - 2.0 };
        if f.slow && f.pos != FormPos::Trail {
            let v = (vmin + 15.0).max(ac.tas.min(vmin + 40.0));
            let (lx, ly) = enu_offset(ac.lat, ac.lon, la, lo);
            let sep = lx.hypot(ly).hypot(al - ac.alt);
            let h = lh.to_radians();
            let (fw, rt) = ((h.sin(), h.cos()), (h.cos(), -h.sin()));
            let final_apt = lt.divert.filter(|d| dist_brg(la, lo, d.0, d.1).0 < 12.0 * NM);
            let (trk, pz) = if let Some((ala, alo, el, _)) = final_apt {
                f.mode = "ORBITE AU-DESSUS DU TERRAIN";
                let (d, b) = dist_brg(ac.lat, ac.lon, ala, alo);
                let radius = 3.0 * NM;
                let corr = ((d - radius) / radius * 60.0).clamp(-60.0, 60.0);
                (wrap360(b - 90.0 + corr), el + 3_000.0 * FT - ac.alt)
            } else {
                f.mode = "S-TURNS (LEADER LENT)";
                let (px, py) = (lx - fw.0 * 1_500.0, ly - fw.1 * 1_500.0);
                let ea = px * fw.0 + py * fw.1;
                let ec = px * rt.0 + py * rt.1;
                f.err = (ea, ec, al + 300.0 - ac.alt);
                // Notre écart latéral à la route du leader : -ec
                let a_lat = 1.5 * NM;
                if -ec > a_lat {
                    f.weave = -1.0;
                } else if -ec < -a_lat {
                    f.weave = 1.0;
                }
                let ratio = ((ltas + (ea * 0.02).clamp(-30.0, 30.0)) / v).clamp(0.2, 1.0);
                let dpsi = ratio.acos().to_degrees().min(60.0);
                (wrap360(lh + f.weave * dpsi), al + 300.0 - ac.alt)
            };
            let new_phase = if sep < 3.0 * NM { 2 } else { 1 };
            if new_phase != f.phase {
                f.phase = new_phase;
            }
            let vs = (pz * 0.05).clamp(-40.0, 40.0);
            let gamma = (vs / v).clamp(-0.3, 0.3).asin();
            f.rejoin = None;
            let (trk, v) = wind_correct(trk, v, ac.wind, vmin);
            return Some(Form { gamma, trk, tas: v, bank: None });
        }
        f.mode = "";
        let sh = shape_of(lt.icao);
        let half = sh.span as f64 * 0.5;
        let len = sh.len as f64;
        let (x, y, z) = match f.pos {
            FormPos::Police => (0.40 * len, -(half + OWN_HALF_SPAN + 45.0), 15.0),
            FormPos::Gauche => (-0.30 * len, -(half + OWN_HALF_SPAN + 25.0), 0.0),
            FormPos::Droite => (-0.30 * len, half + OWN_HALF_SPAN + 25.0, 0.0),
            FormPos::Trail => (-1.0 * NM, 0.0, -60.0),
        };
        let h = lh.to_radians();
        let (fw, rt) = ((h.sin(), h.cos()), (h.cos(), -h.sin()));
        let (lx, ly) = enu_offset(ac.lat, ac.lon, la, lo);
        let (px, py) = (lx + fw.0 * x + rt.0 * y, ly + fw.1 * x + rt.1 * y);
        // Plancher : jamais sous 1500 ft sol (leader qui descend en esquive ou se pose)
        let floor = ground_at(ac.lat, ac.lon).0 + 1_500.0 * FT;
        if al + z < floor && !f.floor_warned {
            f.floor_warned = true;
            self.events.push("FORMATION : PLANCHER 1500 FT SOL — LEADER PLUS BAS, POSTE AU-DESSUS".into());
        } else if al + z > floor + 300.0 {
            f.floor_warned = false;
        }
        let pz = (al + z).max(floor) - ac.alt;
        let ea = px * fw.0 + py * fw.1;
        let ec = px * rt.0 + py * rt.1;
        // Vitesse de rapprochement latéral (filtrée) : amortissement de la tenue de poste
        if dt > 0.0 {
            let r = (ec - f.err.1) / dt;
            f.ec_dot += (r.clamp(-80.0, 80.0) - f.ec_dot) * (dt / 0.5).min(1.0);
        }
        f.err = (ea, ec, pz);
        let dist = px.hypot(py);
        // (anti-emballement : intégration seulement au voisinage du poste, écart borné)
        if dist < 120.0 {
            f.ei.0 = (f.ei.0 + ec.clamp(-30.0, 30.0) * dt).clamp(-1_500.0, 1_500.0);
            f.ei.1 = (f.ei.1 + ea.clamp(-30.0, 30.0) * dt).clamp(-1_500.0, 1_500.0);
        } else if dist > 600.0 {
            f.ei = (0.0, 0.0);
        }
        // Séparation minimale avec le leader (hors trail) : dégagement
        let sep = (lx.hypot(ly)).hypot(al - ac.alt);

        if f.pos != FormPos::Trail && sep < half + OWN_HALF_SPAN + 12.0 {
            let away = wrap360(lh + if ec > 0.0 { -60.0 } else { 60.0 } * if f.pos == FormPos::Droite { -1.0 } else { 1.0 });
            self.form = None;
            self.breakaway = Some(away);
            self.events.push(format!("FORMATION : SEPARATION {:.0} M — DEGAGEMENT CAP {:03.0}", sep, away));
            return None;
        }
        // Phases avec hystérésis (pas d'alternance des annonces aux limites)
        let d3 = dist.hypot(pz);
        let phase = match f.phase {
            0 => if d3 < 2_000.0 { 1 } else { 0 },
            1 => if d3 > 3_000.0 { 0 } else if d3 < 40.0 { 2 } else { 1 },
            _ => if d3 > 3_000.0 { 0 } else if d3 > 150.0 { 1 } else { 2 },
        };
        if phase == 2 {
            f.joined = true;
        }
        if phase != f.phase {
            let call = disp_call(lt);
            let lbl = ["RALLIEMENT", "JONCTION", "EN POSITION"][phase as usize];
            self.events.push(format!("FORMATION {} {call} : {lbl}", f.pos.label()));
            f.phase = phase;
        }
        // Vitesse : leader + vitesse en virage selon le côté (extérieur plus rapide : V + omega x
        // décalage) + rattrapage à décélération maîtrisée (1.2 m/s²)
        let v_turn = ltas - lw.to_radians() * y;
        let sgn = ea.signum();
        // (décélération réellement disponible ~1.2 m/s², aérofreins compris : pas de dépassement)
        let (acc, kp) = (1.2, 0.08);
        let corr = (2.0 * acc * ea.abs()).sqrt().min(kp * ea.abs()).min(if sgn > 0.0 { 160.0 } else { 80.0 });
        // (vitesse sol ; la vitesse minimale s'applique à la vitesse propre, après correction du vent)
        let mut tas = (v_turn + sgn * corr + 0.003 * f.ei.1).clamp(ltas * 0.75, (ltas + 150.0).max(vmin + 20.0));
        let mut t_rej = None;
        // Route : loin, rejointe (cap d'interception à vitesse constante vers un point de retard
        // derrière le poste : pas de dépassement ni de passage devant le leader) ; près, cap du
        // leader + correction latérale
        let trk = if dist > 4_000.0 {
            let lag = (0.15 * dist).min(1_500.0);
            let (qx, qy) = (px - fw.0 * lag, py - fw.1 * lag);
            let ahead = qx * fw.0 + qy * fw.1 > 0.0;
            // Surcroît de vitesse : jusqu'à +390 kt au-delà de 20 km, réduit à l'approche ;
            // poste derrière nous : on ralentit et le leader nous rattrape
            // Rejointe lointaine supersonique (QRA) : jusqu'à Mach 2 au-delà de 20 NM
            let a_snd = crate::atmosphere::isa(ac.alt).a;
            let over_max = if dist > 10.0 * NM { 400.0 } else if dist > 4.0 * NM { 250.0 } else { 160.0 };
            let over = (2.0 * 2.5 * dist).sqrt().min(0.08 * dist).min(over_max);
            let v_rej = if ahead { (ltas + over).min((2.0 * a_snd).max(ltas + 50.0)).max(vmin) } else { (ltas * 0.8).max(vmin) };
            tas = v_rej;
            let (vx, vy) = (fw.0 * ltas, fw.1 * ltas);
            let a = vx * vx + vy * vy - v_rej * v_rej;
            let b = 2.0 * (qx * vx + qy * vy);
            let c = qx * qx + qy * qy;
            let disc = b * b - 4.0 * a * c;
            let tt = if a.abs() < 1e-6 {
                (b < 0.0).then(|| -c / b)
            } else if disc >= 0.0 {
                [(-b - disc.sqrt()) / (2.0 * a), (-b + disc.sqrt()) / (2.0 * a)].into_iter().filter(|x| *x > 0.0).reduce(f64::min)
            } else {
                None
            };
            t_rej = tt;
            match tt {
                Some(t) if t < 3_600.0 => wrap360((qx + vx * t).atan2(qy + vy * t).to_degrees()),
                // Pas de solution (leader trop rapide) : poursuite pure du point de retard
                _ => wrap360(qx.atan2(qy).to_degrees()),
            }
        } else {
            // Près du leader, angle de rapprochement latéral limité (pas de coupe vers lui)
            let lim = if sep < 300.0 { 10.0 } else { 35.0 };
            let ec_p = ec + 4.0 * f.ec_dot + 0.05 * f.ei.0;
            wrap360(lh + lw * 3.0 + ec_p.atan2((ac.tas * 4.0).max(150.0)).to_degrees().clamp(-lim, lim))
        };
        // Vertical : en rejointe, niveau rejoint pour le temps d'interception
        let vs = lvs + if dist > 4_000.0 { (pz / t_rej.unwrap_or(60.0).clamp(30.0, 300.0) * 1.5).clamp(-60.0, 60.0) } else { (pz * 0.12).clamp(-40.0, 40.0) };
        f.rejoin = (dist > 4_000.0).then(|| (trk, tas, t_rej.unwrap_or(f64::NAN)));
        let gamma = (vs / ac.tas.max(50.0)).clamp(-0.35, 0.35).asin();
        // Balancement des ailes (signal) ; l'avion civil répond et suit nos consignes
        let bank = if f.rock_t > 0.0 {
            f.rock_t -= dt;
            if f.rock_t <= 0.0 {
                let lead = f.lead;
                if let Some(t) = self.list.iter_mut().find(|t| t.id == lead) {
                    let call = disp_call(t);
                    if t.hostile {
                        self.events.push(format!("{call} : AUCUNE REPONSE AU SIGNAL"));
                    } else if t.rogue {
                        self.events.push(format!("{call} : AUCUNE REACTION AU SIGNAL — TRAFIC NON COOPERATIF"));
                        self.events.push("CDC : RENEGADE PRESUME — GARDEZ LE CONTACT, RENDEZ COMPTE".into());
                        if let Some(m) = self.mission.as_mut().filter(|m| m.target == lead) {
                            m.steps[5] = true;
                        }
                    } else {
                        t.escorted = true;
                        t.follow = true;
                        self.events.push(format!("{call} : BALANCEMENT DES AILES — COMPRIS, NOUS VOUS SUIVONS"));
                    }
                }
                None
            } else {
                Some((15f64.to_radians()) * (std::f64::consts::TAU * f.rock_t / 2.5).sin())
            }
        } else {
            None
        };
        let (trk, tas) = wind_correct(trk, tas, ac.wind, vmin);
        Some(Form { gamma, trk, tas, bank })
    }

    /// Alerte QRA : trafic suspect (transpondeur coupé ou 7600, sans contact radio) à 60-90 NM ;
    /// le CDC donne le décollage sur alerte et le guidage initial.
    pub fn qra(&mut self, ac: &Aircraft) -> Result<String, String> {
        if self.mission.as_ref().is_some_and(|m| m.outcome.is_none()) {
            return Err("QRA : MISSION EN COURS (RAPPORT POUR CLORE)".into());
        }
        const TYPES: [&str; 5] = ["A320", "B738", "E175", "C56X", "B789"];
        let icao = TYPES[(self.rand() * TYPES.len() as f64) as usize % TYPES.len()];
        let kind = *CIVIL.iter().find(|k| k.0 == icao).ok_or("TYPE")?;
        self.pair_ok = false;
        self.spawn(ac, false);
        self.pair_ok = true;
        let (r1, r2, r3, r4, r5) = (self.rand(), self.rand(), self.rand(), self.rand(), self.rand());
        let t = self.list.last_mut().ok_or("ECHEC")?;
        let brg = wrap360(ac.hdg_deg() + (r1 - 0.5) * 100.0);
        let dist = (60.0 + r2 * 30.0) * NM;
        let (lat, lon) = destination(ac.lat, ac.lon, brg, dist);
        let alt = (28_000.0 + r3 * 10_000.0) * FT;
        let hdg = wrap360(brg + 180.0 + (r4 - 0.5) * 120.0);
        (t.icao, t.name, t.operator, t.mission, t.rcs) = (kind.0, kind.1, kind.2, kind.3, rcs_of(kind.0));
        (t.lat, t.lon, t.alt, t.alt_tgt, t.hdg, t.hdg_tgt) = (lat, lon, alt, alt, hdg, hdg);
        (t.tr_lat, t.tr_lon, t.tr_alt, t.tr_hdg) = (lat, lon, alt, hdg);
        t.tas = kind.5 * crate::atmosphere::isa(alt).a;
        t.tr_tas = t.tas;
        t.behave = Behave::Route;
        t.turn_t = 1e9;
        t.adsb_out = false;
        // Transpondeur : coupé (60 %) ou 7600 (panne radio) ; radio : NORDO, ou non coopératif
        t.squawk = if r5 < 0.6 { 0 } else { 7600 };
        t.nordo = r5 >= 0.6 || r5 < 0.35;
        t.rogue = (0.35..0.45).contains(&r5);
        let id = t.id;
        let (fl, nm, hd) = (alt / FT / 100.0, dist / NM, hdg);
        self.mission = Some(Mission { target: id, t0: self.clock, steps: [false; 8], outcome: None, gci_t: 0.0, who: String::new(), coop: "", warned: false, renegade: false, shadow: None, shadow_rep: 0.0 });
        self.aa = true;
        Ok(format!("CDC : DARKSTAR, SCRAMBLE ! TRAFIC NON IDENTIFIE AU {brg:03.0}, {nm:.0} NM, FL{fl:03.0}, CAP {hd:03.0}, SANS CONTACT RADIO — INTERCEPTER, IDENTIFIER, RENDRE COMPTE"))
    }

    fn mission_target(&self) -> Option<&Target> {
        let m = self.mission.as_ref()?;
        self.list.iter().find(|t| t.id == m.target)
    }

    /// Avancement de la mission : étapes franchies, guidage CDC toutes les 30 s avant contact.
    fn mission_step(&mut self, ac: &Aircraft, dt: f64) {
        let Some(m) = self.mission.as_ref() else { return };
        if m.outcome.is_some() {
            return;
        }
        let id = m.target;
        let Some(t) = self.list.iter().find(|t| t.id == id) else {
            if let Some(m) = self.mission.as_mut() {
                m.outcome = Some("CIBLE PERDUE".into());
            }
            self.events.push("CDC : CIBLE PERDUE — RENDRE COMPTE".into());
            return;
        };
        let r = Traffic::rel(ac, t);
        let s = [
            Traffic::known(t) && (t.radar_age < MEM_S || t.esm_fix.is_some() || t.das),
            t.ident != Iff::NonId,
            self.form.as_ref().is_some_and(|f| f.lead == id && f.phase == 2),
            t.type_known && t.ident_call,
            t.radio || m.steps[4],
            t.follow || m.steps[5],
            t.divert.is_some(),
            false,
        ];
        let call = disp_call(t);
        let (brg, nm, fl, hd) = (r.brg, r.range / NM, t.alt / FT / 100.0, t.hdg);
        let mut ev = Vec::new();
        let who = format!("{} {} {}", if t.type_known { t.icao } else { "TYPE ?" }, if t.type_known { t.name } else { "" }, if t.ident_call { t.call.as_str() } else { "IMMAT ?" });
        let coop = if m.renegade { "RENEGADE CONFIRME (SEMONCE SANS EFFET)" } else if m.warned && !t.rogue { "OBTEMPERE APRES SEMONCE" } else if t.rogue && (t.follow || m.steps[5]) { "NON COOPERATIF (RENEGADE)" } else if t.rogue { "COOPERATION NON ETABLIE" } else if t.nordo && t.follow { "NORDO, A SUIVI LES SIGNAUX" } else if t.nordo && t.divert.is_some() { "NORDO, A SUIVI LES SIGNAUX" } else if t.radio { "CONTACT RADIO 121.5, COOPERATIF" } else { "COOPERATION NON ETABLIE" };
        let m = self.mission.as_mut().unwrap();
        m.who = who;
        m.coop = coop;
        for k in 0..7 {
            if s[k] && !m.steps[k] {
                m.steps[k] = true;
                ev.push(match k {
                    0 => format!("CDC : CONTACT CONFIRME {call} AU {brg:03.0}, {nm:.0} NM"),
                    1 => format!("QRA : IFF {call} — {}", t.ident.label()),
                    2 => format!("QRA : EN POSTE POLICE SUR {call}"),
                    3 => format!("QRA : IDENTIFIE — {} {} {}", t.icao, t.name, t.call),
                    _ => continue,
                });
            }
        }
        // Pistage d'un renegade : position au CDC toutes les 60 s, relève au bout de 10 min
        if let Some(st) = m.shadow.as_mut() {
            *st += dt;
            m.shadow_rep -= dt;
            if m.shadow_rep <= 0.0 {
                m.shadow_rep = 60.0;
                let (la, lo) = (t.lat, t.lon);
                let ns = if la >= 0.0 { 'N' } else { 'S' };
                let ew = if lo >= 0.0 { 'E' } else { 'W' };
                ev.push(format!("CDC < PISTAGE {call} : {ns}{:.2} {ew}{:.2} FL{fl:03.0} CAP {hd:03.0} {:.0} KT", la.abs(), lo.abs(), t.tas / KT));
            }
            if *st >= 600.0 {
                m.outcome = Some("RENEGADE — PISTE TRANSMISE, RELEVE PAR LA PATROUILLE D'ALERTE".into());
                m.steps[7] = true;
                ev.push(format!("CDC : RELEVE PAR LA PATROUILLE D'ALERTE SUR {call} — DARKSTAR, DEGAGEZ, RENTREZ"));
            }
        }
        // Guidage CDC tant que pas de contact capteurs
        m.gci_t -= dt;
        if !m.steps[0] && m.gci_t <= 0.0 {
            m.gci_t = 30.0;
            ev.push(format!("CDC : CIBLE AU {brg:03.0}, {nm:.0} NM, FL{fl:03.0}, CAP {hd:03.0}"));
        }
        let relieved = m.outcome.as_deref().is_some_and(|o| o.starts_with("RENEGADE"));
        self.events.extend(ev);
        if relieved && self.form.as_ref().is_some_and(|f| f.lead == id) {
            self.form = None;
        }
    }

    /// Plan d'interception d'un bandit : (cap de collision, altitude de sûreté ft, MSA ft, altitude
    /// du bandit ft, temps d'interception s). Altitude de sûreté = max(relief le long de la route
    /// et autour de nous + 2000 ft, bandit + 1000 ft), arrondie aux 500 ft.
    pub fn intercept_plan(ac: &Aircraft, t: &Target) -> (f64, f64, f64, f64, Option<f64>) {
        let v = Traffic::view(t);
        let (_, brg) = dist_brg(ac.lat, ac.lon, v.lat, v.lon);
        let ic = intercept_v(ac, &v, Self::intercept_speed(ac, &v));
        let hdg = ic.map_or(brg, |(la, lo, _, _)| dist_brg(ac.lat, ac.lon, la, lo).1);
        let (ela, elo) = ic.map_or((v.lat, v.lon), |i| (i.0, i.1));
        let (d, b) = dist_brg(ac.lat, ac.lon, ela, elo);
        let mut gmax = ground_at(ac.lat, ac.lon).0;
        let n = ((d / (5.0 * NM)).ceil() as usize).clamp(1, 24);
        for k in 1..=n {
            let (la, lo) = destination(ac.lat, ac.lon, b, d * k as f64 / n as f64);
            gmax = gmax.max(ground_at(la, lo).0);
        }
        for a in [0.0, 90.0, 180.0, 270.0] {
            let (la, lo) = destination(ac.lat, ac.lon, a, 10.0 * NM);
            gmax = gmax.max(ground_at(la, lo).0);
        }
        let msa = ((gmax / FT + 2_000.0) / 500.0).ceil() * 500.0;
        let bandit = v.alt / FT;
        let alt = ((msa.max(bandit + 1_000.0)) / 500.0).ceil() * 500.0;
        (hdg, alt.min(50_000.0), msa, bandit, ic.map(|i| i.3))
    }

    /// Vitesse d'interception (m/s) : au moins Mach 1.6 et 2 fois la vitesse du bandit, au plus
    /// Mach 2.
    pub fn intercept_speed(ac: &Aircraft, t: &Target) -> f64 {
        let a = crate::atmosphere::isa(ac.alt).a;
        // Profil d'approche : surcroît de vitesse limité par la distance restante (décélération
        // 1.2 m/s² jusqu'au contact à 1 NM) — on arrive au contact sans gros excès de vitesse
        let d = dist_brg(ac.lat, ac.lon, t.lat, t.lon).0.hypot(t.alt - ac.alt);
        let over = (2.0 * 1.2 * (d - 1.0 * NM).max(0.0)).sqrt();
        (1.6 * a).max(2.0 * t.tas).min(2.0 * a).min(t.tas + over).max(ac.v_min_maneuver() + 15.0)
    }

    /// Mach d'interception pour l'AP.
    pub fn intercept_mach(&self, ac: &Aircraft) -> Option<f64> {
        let t = self.list.iter().find(|t| Some(t.id) == self.intercept)?;
        Some(Self::intercept_speed(ac, &Traffic::view(t)) / crate::atmosphere::isa(ac.alt).a)
    }

    /// Réponse à la question : interception (cap de collision + altitude de sûreté).
    pub fn accept_intercept(&mut self, ac: &Aircraft) -> Result<String, String> {
        if ac.d.mach > HYPER_MACH {
            // Commit en hypersonique : MAGIC garde la cible en lock Link 16 pendant la descente
            let id = self.prompt.map(|p| p.0).or(self.awacs_tgt).or(self.lock);
            if let Some(t) = id.and_then(|id| self.list.iter().find(|t| t.id == id && t.dl && !matches!(t.ident, Iff::Ami | Iff::Neutre))) {
                let (id, c) = (t.id, disp_call(t));
                self.prompt = None;
                self.prompt_awacs = false;
                self.lock = Some(id);
                self.dl_lock = true;
                self.lock_loss_t = 0.0;
                self.awacs_tgt = Some(id);
                self.hold = Some(id);
                return Ok(format!("MAGIC : COMMIT ACCEPTE — {c} GARDE EN LOCK LINK 16 ; DESCENTE HYPERSONIQUE, INTERCEPTION AUTOMATIQUE SOUS M{HYPER_MACH:.0}"));
            }
            self.prompt = None;
            return Err(format!("INTERCEPTER : IMPOSSIBLE A M{:.1} (STATO / SCRAMJET) — DESCENTE D'ABORD (instruction DESCENTE)", ac.d.mach));
        }
        let id = self.prompt.map(|p| p.0).or(self.lock).ok_or("INTERCEPTER : AUCUN BANDIT SELECTIONNE")?;
        // Cible désignée : lock radar si possible, sinon assignée par Link 16 (piste AWACS)
        if self.lock != Some(id) {
            if self.try_lock(id).is_err() {
                let ok = self.list.iter().any(|t| t.id == id && t.dl);
                if !ok {
                    self.prompt = None;
                    return Err("INTERCEPTER : CIBLE NON VERROUILLABLE (NI RADAR NI LINK 16)".into());
                }
                self.lock = Some(id);
                self.dl_lock = true;
                self.lock_loss_t = 0.0;
            } else {
                self.dl_lock = false;
            }
        }
        let t = self.list.iter().find(|t| t.id == id).ok_or("INTERCEPTER : CIBLE PERDUE")?;
        if matches!(t.ident, Iff::Ami | Iff::Neutre) {
            self.prompt = None;
            return Err(format!("INTERCEPTER : {} EST {} — PAS UN BANDIT", disp_call(t), t.ident.label()));
        }
        let (h, alt, msa, bandit, tti) = Self::intercept_plan(ac, t);
        let call = disp_call(t);
        let d = Traffic::rel(ac, t).range / NM;
        self.prompt = None;
        self.intercept = Some(id);
        if self.dl_lock || self.prompt_awacs {
            self.awacs_tgt = Some(id);
        }
        let tti_s = tti.map_or("--".to_string(), |x| format!("{:.0}:{:02.0}", (x / 60.0).floor(), x % 60.0));
        let via = if std::mem::take(&mut self.prompt_awacs) || self.dl_lock { if self.dl_lock { "MAGIC : CIBLE ASSIGNEE VIA LINK 16 — " } else { "MAGIC : COMMIT — " } } else { "" };
        Ok(format!("{via}INTERCEPTION {call} ({d:.0} NM) : CAP {h:03.0}, ALTITUDE DE SURETE {alt:.0} FT (BANDIT {bandit:.0} FT, MSA {msa:.0} FT), TTI {tti_s}"))
    }

    /// Réponse à la question : on garde le cap actuel.
    pub fn decline_intercept(&mut self) -> String {
        let id = self.prompt.map(|p| p.0);
        let call = id.and_then(|id| self.list.iter().find(|t| t.id == id)).map(disp_call).unwrap_or_default();
        self.prompt = None;
        if std::mem::take(&mut self.prompt_awacs) {
            if let Some(id) = id {
                // Tout le groupe (ailier à moins de 3 NM) : pas de nouvelle proposition
                if let Some(t) = self.list.iter().find(|t| t.id == id) {
                    let (la, lo) = (t.lat, t.lon);
                    let mates: Vec<u32> = self.list.iter().filter(|o| o.hostile && dist_brg(la, lo, o.lat, o.lon).0 < 3.0 * NM).map(|o| o.id).collect();
                    for m in mates {
                        self.declined.push((m, self.clock));
                    }
                }
                self.declined.push((id, self.clock));
                if self.awacs_tgt == Some(id) {
                    self.awacs_tgt = None;
                }
            }
            return format!("MAGIC : COPIE, PAS DE COMMIT SUR {call} — SURVEILLANCE");
        }
        format!("{call} : CAP ACTUEL CONSERVE — PISTE SUIVIE")
    }

    /// Interception en cours : consigne AP (cap, altitude ft) recalculée ; fin à 3 NM ou piste
    /// perdue (message).
    pub fn intercept_step(&mut self, ac: &Aircraft) -> Option<(f64, f64)> {
        let id = self.intercept?;
        let Some(t) = self.list.iter().find(|t| t.id == id).filter(|t| Traffic::known(t) || (t.vel_ok && t.radar_age < 30.0)) else {
            self.intercept = None;
            self.events.push("INTERCEPTION : PISTE PERDUE — CAP ACTUEL".into());
            return None;
        };
        let call = disp_call(t);
        if Traffic::rel(ac, t).range < 3.0 * NM {
            self.intercept = None;
            self.join_req = true;
            self.events.push(format!("INTERCEPTION {call} : CONTACT 3 NM — PASSAGE EN FORMATION POLICE"));
            return None;
        }
        let (h, alt, _, _, _) = Self::intercept_plan(ac, t);
        Some((h, alt))
    }

    /// Prêt pour la semonce : au poste police (ou à moins de 0.6 NM) de la cible de la mission.
    pub fn semonce_ready(&self, ac: &Aircraft) -> Result<(), String> {
        let t = self.mission_target().ok_or("SEMONCE : PAS DE MISSION QRA")?;
        let d = Traffic::rel(ac, t).range;
        if d > 0.6 * NM {
            return Err(format!("SEMONCE : SE PLACER AU POSTE POLICE ({:.1} NM)", d / NM));
        }
        Ok(())
    }

    /// Semonce (leurres tirés devant le poste de pilotage) : le non coopératif obtempère une fois
    /// sur deux, sinon renegade confirmé.
    pub fn semonce(&mut self) -> Result<String, String> {
        let r = self.rand();
        let m = self.mission.as_mut().ok_or("SEMONCE : PAS DE MISSION QRA")?;
        m.warned = true;
        let id = m.target;
        let t = self.list.iter_mut().find(|t| t.id == id).ok_or("SEMONCE : CIBLE PERDUE")?;
        let call = disp_call(t);
        if !t.rogue {
            return Ok(format!("SEMONCE : LEURRES DEVANT {call} — DEJA COOPERATIF"));
        }
        if r < 0.5 {
            (t.rogue, t.nordo, t.escorted, t.follow) = (false, true, true, true);
            if let Some(m) = self.mission.as_mut() {
                m.steps[5] = true;
            }
            Ok(format!("SEMONCE : LEURRES DEVANT {call} — {call} BALANCE DES AILES : NOUS VOUS SUIVONS"))
        } else {
            if let Some(m) = self.mission.as_mut() {
                m.renegade = true;
            }
            Ok(format!("SEMONCE : LEURRES DEVANT {call} — AUCUNE REACTION : RENEGADE CONFIRME, PISTAGE (PISTAGE)"))
        }
    }

    /// Pistage d'un renegade : poste TRAIL à 1 NM, positions transmises au CDC.
    pub fn shadow(&mut self) -> Result<String, String> {
        let m = self.mission.as_ref().ok_or("PISTAGE : PAS DE MISSION QRA")?;
        let id = m.target;
        if !self.list.iter().any(|t| t.id == id) {
            return Err("PISTAGE : CIBLE PERDUE".into());
        }
        self.lock = Some(id);
        let r = self.form_on(FormPos::Trail)?;
        if let Some(m) = self.mission.as_mut() {
            m.shadow.get_or_insert(0.0);
            m.shadow_rep = 0.0;
        }
        Ok(format!("{r} — PISTAGE : POSITIONS TRANSMISES AU CDC TOUTES LES 60 S"))
    }

    /// Appel sur la fréquence de détresse 121.5 (procédure d'interception).
    pub fn radio_call(&mut self, ac: &Aircraft) -> Result<String, String> {
        let m = self.mission.as_ref().ok_or("APPEL : PAS DE MISSION QRA")?;
        let id = m.target;
        let t = self.list.iter_mut().find(|t| t.id == id).ok_or("APPEL : CIBLE PERDUE")?;
        let d = dist_brg(ac.lat, ac.lon, t.lat, t.lon).0;
        if d > 40.0 * NM {
            return Err(format!("APPEL 121.5 : HORS PORTEE RADIO ({:.0} NM)", d / NM));
        }
        let who = if t.ident_call { t.call.clone() } else { format!("AVION {} AU FL{:03.0}", t.icao, t.alt / FT / 100.0) };
        let reply = if t.rogue || t.nordo {
            "AUCUNE REPONSE SUR 121.5".to_string()
        } else {
            t.radio = true;
            t.ident_call = true;
            format!("{} : ICI {}, NOUS VOUS RECEVONS — PANNE DE TRANSPONDEUR, A VOS ORDRES", t.call, t.call)
        };
        if let Some(m) = self.mission.as_mut() {
            m.steps[4] = true;
        }
        Ok(format!("121.5 : {who}, ICI DARKSTAR, VOUS ETES INTERCEPTE, REPONDEZ — {reply}{}", if reply.starts_with("AUCUNE") { " (SIGNAUX VISUELS)" } else { "" }))
    }

    /// Déroutement de l'avion intercepté (après signal ou contact radio) vers un terrain.
    pub fn divert(&mut self, icao: Option<&str>) -> Result<String, String> {
        let m = self.mission.as_ref().ok_or("DEROUTER : PAS DE MISSION QRA")?;
        let id = m.target;
        let t = self.list.iter_mut().find(|t| t.id == id).ok_or("DEROUTER : CIBLE PERDUE")?;
        if t.rogue {
            return Err("DEROUTER : TRAFIC NON COOPERATIF — RENDRE COMPTE AU CDC".into());
        }
        if !t.follow && !t.radio {
            return Err("DEROUTER : PAS ENCORE EN CONTACT (APPEL 121.5 OU SIGNAL D'ABORD)".into());
        }
        let apt = match icao {
            Some(c) => crate::airports::AIRPORTS.iter().find(|a| a.icao == c).ok_or_else(|| format!("TERRAIN {c} INCONNU"))?,
            None => crate::airports::AIRPORTS.iter().filter(|a| a.len > 2_400.0).min_by(|a, b| dist_brg(t.lat, t.lon, a.lat, a.lon).0.total_cmp(&dist_brg(t.lat, t.lon, b.lat, b.lon).0)).ok_or("AUCUN TERRAIN")?,
        };
        t.follow = false;
        t.escorted = true;
        t.divert = Some((apt.lat, apt.lon, apt.elev, apt.icao));
        let d = dist_brg(t.lat, t.lon, apt.lat, apt.lon).0 / NM;
        let call = disp_call(t);
        if let Some(m) = self.mission.as_mut() {
            m.steps[6] = true;
        }
        Ok(format!("{call} : WILCO, DEROUTEMENT VERS {} {} ({d:.0} NM), DESCENTE", apt.icao, apt.name))
    }

    /// Libération (signal de dégagement OACI : virage montant sans couper sa route).
    pub fn release(&mut self) -> Result<String, String> {
        let m = self.mission.as_ref().ok_or("LIBERER : PAS DE MISSION QRA")?;
        let id = m.target;
        let t = self.list.iter_mut().find(|t| t.id == id).ok_or("LIBERER : CIBLE PERDUE")?;
        (t.follow, t.escorted, t.divert) = (false, false, None);
        t.turn_t = 60.0;
        let call = disp_call(t);
        if let Some(m) = self.mission.as_mut() {
            m.steps[7] = true;
            m.outcome = Some("LIBERE".into());
        }
        if self.form.as_ref().is_some_and(|f| f.lead == id) {
            self.form = None;
        }
        Ok(format!("DEGAGEMENT : {call} LIBERE — VOUS POUVEZ CONTINUER"))
    }

    /// Compte rendu au CDC (identité, coopération, issue).
    pub fn report(&mut self) -> Result<String, String> {
        let m = self.mission.clone().ok_or("RAPPORT : PAS DE MISSION QRA")?;
        let dur = self.clock - m.t0;
        let (who, coop) = (m.who.clone(), m.coop);
        let done = m.steps.iter().filter(|x| **x).count();
        let out = m.outcome.clone().unwrap_or_else(|| "EN COURS".into());
        if let Some(mm) = self.mission.as_mut() {
            if mm.outcome.is_none() && self.list.iter().any(|t| t.id == mm.target && t.rogue && t.vid) {
                mm.outcome = Some("RENEGADE — SUIVI PAR LE CDC".into());
            }
        }
        Ok(format!("RAPPORT CDC : {who} — {coop} — {out} — {done}/8 ETAPES EN {:.0} MIN {:02.0} S", (dur / 60.0).floor(), dur % 60.0))
    }

    /// Menaces aériennes pour le RWR (radars de bord hostiles qui nous éclairent).
    pub fn threat_cues(&self, ac: &Aircraft) -> Vec<crate::pfd_plus::ThreatCue> {
        self.list
            .iter()
            .filter(|t| t.hostile && t.threat > 0)
            .map(|t| crate::pfd_plus::ThreatCue {
                site: 10_000 + t.id as usize,
                lat: t.lat,
                lon: t.lon,
                name: "FLANKER",
                sam: false,
                state: t.threat,
                dist: dist_brg(ac.lat, ac.lon, t.lat, t.lon).0,
                missile: None,
                escape: if t.threat >= 3 { escape_advice(ac, t.lat, t.lon, None) } else { String::new() },
                steer: (t.threat >= 3).then(|| evade_plan(ac, t.lat, t.lon, None).0),
                dive: t.threat >= 3 && evade_plan(ac, t.lat, t.lon, None).1,
            })
            .collect()
    }

    /// Interrogation IFF des pistes radar fraîches dans le volume IFF (+/-60°, 100 NM).
    pub fn interrogate(&mut self, ac: &Aircraft) -> Result<String, String> {
        let mut n = 0;
        for t in self.list.iter_mut() {
            let r = Traffic::rel(ac, t);
            if t.radar_age < FRESH_S && r.az.abs() < AZ_LIM && r.range < IFF_NM * NM && t.iff_t <= 0.0 {
                t.iff_t = IFF_S;
                n += 1;
            }
        }
        if n == 0 { Err("IFF : AUCUNE PISTE RADAR A INTERROGER".into()) } else { Ok(format!("IFF : {n} PISTE(S) INTERROGEE(S) — REPONSE {IFF_S:.1} S")) }
    }


    /// Piste classée « mobile au sol » (GMT) : altitude estimée au ras du sol et vitesse de
    /// véhicule ; rejetée de l'acquisition automatique (écho parasite probable).
    pub fn gmt(t: &Target) -> bool {
        !t.adsb && !t.dl && t.tr_alt - t.gnd < 150.0 && t.vel_ok && t.tr_tas < 60.0
    }

    /// Piste confirmée : 2 détections au moins (ou source coopérative ADS-B / Link 16) ; une
    /// détection isolée reste un plot non confirmé (peut être une fausse alarme).
    pub fn confirmed(t: &Target) -> bool {
        t.det_n >= 2 || t.adsb || t.dl
    }

    /// Contact connu (piste radar, mémoire, ADS-B ou Link 16).
    pub fn known(t: &Target) -> bool {
        t.radar_age < MEM_S || t.adsb || t.dl || t.esm_fix.is_some() || (t.eots && t.eots_age < MEM_S)
    }

    /// Source de la piste affichée.
    #[allow(dead_code)]
    pub fn source(t: &Target) -> &'static str {
        if t.radar_age < FRESH_S {
            "RADAR"
        } else if t.eots {
            "EOTS"
        } else if t.radar_age < MEM_S {
            "MEMOIRE"
        } else if t.dl {
            "LINK 16"
        } else if t.adsb {
            "ADS-B"
        } else if t.esm_fix.is_some() {
            "ESM"
        } else {
            "--"
        }
    }

    /// Données relatives d'une cible.
    pub fn rel(ac: &Aircraft, t: &Target) -> Rel {
        let (d, brg) = dist_brg(ac.lat, ac.lon, t.lat, t.lon);
        let dz = t.alt - ac.alt;
        let range = d.hypot(dz);
        let gs = ac.ground_speed();
        let trk = ac.track_deg().to_radians();
        let own = (gs * trk.sin(), gs * trk.cos(), ac.d.vs);
        let th = t.hdg.to_radians();
        let tv = (t.tas * th.sin(), t.tas * th.cos(), t.vs);
        let b = brg.to_radians();
        let los = (b.sin() * d / range.max(1.0), b.cos() * d / range.max(1.0), dz / range.max(1.0));
        let rv = (tv.0 - own.0, tv.1 - own.1, tv.2 - own.2);
        let closure = -(rv.0 * los.0 + rv.1 * los.1 + rv.2 * los.2) / KT;
        let aspect = wrap180(wrap360(brg + 180.0) - t.hdg);
        let az = wrap180(brg - ac.hdg_deg());
        let el = dz.atan2(d).to_degrees();
        Rel { range, brg, dalt_ft: dz / FT, closure_kt: closure, aspect, az, el }
    }

    /// Verrouille la cible suivante : devant l'avion (cône de 60°) par distance croissante, sinon
    /// la plus proche.
    /// Verrouille le contact suivant (devant l'avion d'abord, par distance) : chaque contact
    /// connu est essayé (accrochage direct si pas de piste radar) jusqu'au premier qui accroche.
    pub fn lock_next_r(&mut self, ac: &Aircraft) -> Result<String, String> {

        let mut c: Vec<(f64, u32)> = self.list.iter().filter(|t| Self::known(t) && Self::confirmed(t) && !Self::gmt(t)).map(|t| {
            let r = Self::rel(ac, t);
            let front = r.az.abs() < 60.0;
            ((if front { 0.0 } else { 1e9 }) + r.range, t.id)
        }).collect();
        c.sort_by(|a, b| a.0.total_cmp(&b.0));
        if c.is_empty() {
            return Err("AUCUN CONTACT".into());
        }
        let start = match self.lock.and_then(|id| c.iter().position(|x| x.1 == id)) {
            Some(i) => i + 1,
            None => 0,
        };
        let mut last_err = String::new();
        for k in 0..c.len() {
            let id = c[(start + k) % c.len()].1;
            match self.try_lock(id) {
                Ok(call) => return Ok(call),
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }


    pub fn lock_call(&mut self, call: &str) -> Result<String, String> {
        let t = self.list.iter().find(|t| disp_call(t).replace(' ', "") == call.replace(' ', "")).ok_or("CIBLE INCONNUE")?;
        self.try_lock(t.id)
    }

    /// Verrouillage (STT) : piste radar fraîche obligatoire.
    pub fn try_lock(&mut self, id: u32) -> Result<String, String> {
        let t = self.list.iter().find(|t| t.id == id).ok_or("CIBLE INCONNUE")?;
        let hoj = t.radar_age >= FRESH_S && t.strobe && t.in_vol;
        // Pas de piste radar fraîche (contact ADS-B, Link 16, mémoire, plot) : l'antenne est
        // pointée sur la position connue et tente l'accrochage (poursuite directe)
        // (vérification de la détectabilité au moment du lock, même sur une piste fraîche : une
        // cible en notch ne se reverrouille pas)
        let spot = !hoj;
        if spot {
            if t.false_alarm || (t.clutter && t.life < 0.0) {
                return Err(format!("{} : ACQUISITION ECHOUEE — PAS DE RETOUR RADAR", disp_call(t)));
            }
            if let Some(own) = self.own.as_ref() {
                if let Some(w) = radar_state(own, t, true, GIMBAL).why {
                    return Err(format!("{} : ACQUISITION ECHOUEE — {w}", disp_call(t)));
                }
            }
        }
        let call = if hoj { format!("{} HOJ (ANGLE SEUL)", disp_call(t)) } else { disp_call(t) };
        self.dl_lock = false;
        if let Some(t) = self.list.iter_mut().find(|t| t.id == id) {
            t.hoj = hoj;
            if spot {
                t.radar_age = 0.0;
                t.det_n = t.det_n.max(2);
            }
        }
        self.lock = Some(id);
        self.lock_loss_t = 0.0;
        // Interrogation IFF automatique de la cible désignée
        if let Some(t) = self.list.iter_mut().find(|t| t.id == id) {
            if t.ident == Iff::NonId && t.iff_t <= 0.0 {
                t.iff_t = IFF_S;
            }
        }
        Ok(call)
    }

    pub fn locked(&self) -> Option<&Target> {
        self.lock.and_then(|id| self.list.iter().find(|t| t.id == id))
    }

    /// Indicatif de la cible verrouillée.
    pub fn locked_call(&self) -> Option<String> {
        self.locked().map(disp_call)
    }

    /// Réponse cliquée à la question bandit (vrai : intercepter).
    pub fn take_prompt_ans() -> Option<bool> {
        let a = PROMPT_ANS.with(|p| p.take());
        // Réponse valable seulement si la question est affichée
        a.filter(|_| PROMPT.with(|p| p.borrow().is_some()))
    }

    /// Instructions des boutons capteurs (à exécuter par le jeu).
    pub fn take_tsd_cmds() -> Vec<&'static str> {
        TSD_CMD.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    /// Missiles en vol pour l'affichage tactique (DAS : détection des départs et suivi).
    pub fn set_missiles(m: Vec<(f64, f64, f64, f64, bool)>) {
        MISSILES.with(|x| *x.borrow_mut() = m);
    }

    /// Bouton PHOTO de la page LOCK (demande à traiter).
    pub fn take_photo_req() -> bool {
        PHOTO_REQ.with(|p| p.replace(false))
    }

    /// Clic sur un symbole de l'horizon (demande à traiter).
    pub fn take_click(&mut self) -> Option<Result<String, String>> {
        let id = CLICK.with(|c| c.take())?;
        Some(self.try_lock(id))
    }



    /// Trafic pour le ND : (lat, lon, alt m, indicatif, militaire, verrouillé, IFF, vs m/s)
    pub fn nd_items(&self) -> Vec<(f64, f64, f64, String, bool, bool, Iff, f64)> {
        self.list.iter().filter(|t| Self::known(t) && Self::confirmed(t)).map(Self::view).map(|t| (t.lat, t.lon, t.alt, t.call.clone(), t.mil && t.type_known, Some(t.id) == self.lock, t.iff, t.vs)).collect()
    }
}

/// Point d'interception à cap constant (cible à vitesse constante) : (lat, lon, alt, temps s).
fn intercept(ac: &Aircraft, t: &Target) -> Option<(f64, f64, f64, f64)> {
    intercept_v(ac, t, ac.tas.max(50.0))
}

/// Point d'interception à vitesse propre donnée (m/s).
fn intercept_v(ac: &Aircraft, t: &Target, v_own: f64) -> Option<(f64, f64, f64, f64)> {
    if !t.vel_ok {
        return None;
    }
    let (px, py) = enu_offset(ac.lat, ac.lon, t.lat, t.lon);
    let pz = t.alt - ac.alt;
    let th = t.hdg.to_radians();
    let (vx, vy, vz) = (t.tas * th.sin(), t.tas * th.cos(), t.vs);
    let v0 = v_own.max(50.0);
    let a = vx * vx + vy * vy + vz * vz - v0 * v0;
    let b = 2.0 * (px * vx + py * vy + pz * vz);
    let c = px * px + py * py + pz * pz;
    let tt = if a.abs() < 1e-6 {
        if b < 0.0 { -c / b } else { return None }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }
        let (t1, t2) = ((-b - disc.sqrt()) / (2.0 * a), (-b + disc.sqrt()) / (2.0 * a));
        [t1, t2].into_iter().filter(|x| *x > 0.0).fold(f64::NAN, f64::min)
    };
    if !tt.is_finite() || tt > 1_800.0 {
        return None;
    }
    let (la, lo) = from_enu(ac.lat, ac.lon, px + vx * tt, py + vy * tt);
    Some((la, lo, t.alt + vz * tt, tt))
}

/// Direction (repère local de l'œil) à cap / site donnés par rapport au nez.
fn nose_dir(ac: &Aircraft, d_az: f64, d_el: f64) -> Vec3 {
    let h = (ac.hdg_deg() + d_az).to_radians();
    let p = (ac.pitch_att().to_degrees() + d_el).to_radians();
    vec3((h.sin() * p.cos()) as f32, p.sin() as f32, (-h.cos() * p.cos()) as f32)
}

/// Couleurs du calque A/A (HUD monochrome : vert ; rouge hostile ; jaune inconnu ; ambre caution).
const HG: Color = Color::new(0.42, 1.0, 0.52, 0.95);
const HG_DIM: Color = Color::new(0.42, 1.0, 0.52, 0.5);
const HY: Color = Color::new(1.0, 0.86, 0.3, 0.95);

fn class_col(i: Iff) -> Color {
    match i {
        Iff::Hostile => Iff::Hostile.color(),
        Iff::Inconnu | Iff::NonId => HY,
        _ => HG,
    }
}

/// Symbole de contact selon la classe (ami : cercle, neutre : carré, inconnu : carré jaune,
/// hostile : losange rouge).
fn class_symbol(p: Vec2, i: Iff, r: f32, c: Color) {
    match i {
        Iff::Ami => draw_circle_lines(p.x, p.y, r, 1.5, c),
        Iff::Hostile => draw_poly_lines(p.x, p.y, 4, r + 1.5, 0.0, 1.8, c),
        _ => draw_rectangle_lines(p.x - r, p.y - r, r * 2.0, r * 2.0, 1.5, c),
    }
}

thread_local! {
    /// Messages A/A (une ligne sur l'horizon) : texte, couleur, échéance, répétitions
    static AA_MSG: std::cell::RefCell<Vec<(String, Color, f64, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Tâche en cours et action suivante (F10) : (tâche, libellé de l'action)
    static TASK: std::cell::RefCell<Option<(String, Option<String>)>> = const { std::cell::RefCell::new(None) };
    /// Formation : (libellé, écart avant, latéral, vertical m, en poste)
    static FORM_HUD: std::cell::RefCell<Option<(String, f64, f64, f64, bool)>> = const { std::cell::RefCell::new(None) };
}

/// Message A/A pour la ligne de l'horizon (remplace les bandeaux empilés) ; les répétitions
/// identiques sont regroupées.
pub fn aa_msg(s: &str, c: Color, now: f64) {
    AA_MSG.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(last) = m.last_mut().filter(|l| l.0 == s) {
            last.2 = now + 5.0;
            last.3 += 1;
            return;
        }
        m.push((s.to_string(), c, now + 5.0, 1));
        if m.len() > 2 {
            m.remove(0);
        }
    });
}

/// Horizon, calque air-air (présentation de production, places fixes) : bloc mode, symboles de
/// contacts par classe, cadre de désignation (identité / distance + Vc), bloc de données de la
/// cible, échelle de distance et TTI, repère de formation, question bandit, bandeau de tâche avec
/// l'action F10, ligne de messages A/A, alerte collision.
pub fn draw_hud(ac: &Aircraft, v: &crate::svs::View, s: Rect, time: f64) {
    let (list, lock, aa) = SNAP.with(|x| x.borrow().clone());
    let mode = MODE.with(|m| m.get());
    let acm = ACM.with(|m| m.get());
    let eye = crate::terrain::EyeFrame::new(ac);
    let c = vec2(s.x + s.w / 2.0, s.y + s.h / 2.0);
    let now = get_time();
    let has_msg = AA_MSG.with(|m| m.borrow().iter().any(|x| x.2 > now));
    let task = TASK.with(|t| t.borrow().clone());
    if !aa && lock.is_none() && acm == Acm::Off && task.is_none() && !has_msg && PROMPT.with(|p| p.borrow().is_none()) && AWACS_TGT.with(|c| c.get()).is_none() {
        return;
    }
    let locked_t = lock.and_then(|id| list.iter().find(|t| t.id == id));
    // --- Bloc mode (haut gauche, à droite du RWR)
    {
        let (on, lpi, raid, esm, das, jam) = SENS.with(|c| c.get());
        let sub = match (acm, locked_t) {
            _ if !on => "SILENCE".to_string(),
            (_, Some(t)) if t.hoj => "HOJ".to_string(),
            (_, Some(_)) => format!("{} STT", mode.label()),
            (Acm::Bore, None) => "ACM BORE".to_string(),
            (Acm::Vs, None) => "ACM VS".to_string(),
            _ => mode.label().to_string(),
        };
        let (x, y) = (s.x + 112.0, s.y + 40.0);
        txt("A/A", x, y, 16.0, HG);
        txt(&sub, x + 38.0, y, 13.0, if on { HG } else { AMBER });
        let flags: Vec<&str> = [(lpi, "LPI"), (raid, "RAID"), (esm, "ESM"), (das, "DAS"), (jam, "JAM")].iter().filter(|f| f.0).map(|f| f.1).collect();
        txt(&flags.join(" "), x, y + 16.0, 11.0, if jam { AMBER } else { HG_DIM });
    }
    // --- Question bandit
    draw_prompt(s);
    // --- Volumes ACM
    if acm != Acm::Off && lock.is_none() {
        match acm {
            Acm::Bore => {
                if let (Some(p0), Some(p1)) = (v.project_dir(nose_dir(ac, 0.0, 0.0)), v.project_dir(nose_dir(ac, 0.0, 3.0))) {
                    draw_circle_lines(p0.x, p0.y, p0.distance(p1), 1.6, HG);
                    txt_c("BORE", p0.x, p0.y + p0.distance(p1) + 13.0, 11.0, HG);
                }
            }
            _ => {
                for az in [-2.0, 2.0] {
                    if let (Some(a), Some(b)) = (v.project_dir(nose_dir(ac, az, -2.0)), v.project_dir(nose_dir(ac, az, 40.0))) {
                        draw_line(a.x, a.y, b.x, b.y, 1.6, HG);
                    }
                }
                if let Some(p0) = v.project_dir(nose_dir(ac, 0.0, -2.0)) {
                    txt_c("VS", p0.x, p0.y + 15.0, 11.0, HG);
                }
            }
        }
    }
    // --- Contacts et cadre de désignation
    let td = |p: Vec2, t: &Target, r: &Rel, sz: f32| {
        let col = class_col(t.iff);
        let blink = r.closure_kt > 600.0 && (time * 4.0).fract() < 0.5;
        if !blink {
            draw_rectangle_lines(p.x - sz, p.y - sz, sz * 2.0, sz * 2.0, 2.0, col);
        }
        let id = if t.icao != "----" { format!("{} {}", t.call, t.icao) } else { format!("{} {}", t.call, t.iff.label()) };
        txt_c(&id, p.x, p.y - sz - 6.0, 11.0, col);
        let vc = if t.radar_age < MEM_S { t.vc_meas } else { r.closure_kt };
        txt_c(&format!("{:.1}  {vc:+.0}", r.range / NM), p.x, p.y + sz + 13.0, 11.0, col);
    };
    for t in &list {
        let locked = Some(t.id) == lock;
        if locked && t.hoj {
            let (la, lo) = destination(ac.lat, ac.lon, wrap360(t.strobe_brg), 50.0 * NM);
            let alt = ac.alt + 50.0 * NM * t.strobe_el.to_radians().tan();
            if let Some(p) = v.project(eye.local(la, lo, alt)).filter(|p| s.contains(*p)) {
                draw_rectangle_lines(p.x - 16.0, p.y - 16.0, 32.0, 32.0, 2.0, AMBER);
                draw_line(p.x - 16.0, p.y - 16.0, p.x + 16.0, p.y + 16.0, 1.2, AMBER);
                draw_line(p.x + 16.0, p.y - 16.0, p.x - 16.0, p.y + 16.0, 1.2, AMBER);
                txt_c(&format!("HOJ {}", t.call), p.x, p.y - 22.0, 11.0, AMBER);
            }
            continue;
        }
        if (!aa && !locked) || !Traffic::known(t) || (!locked && (!Traffic::confirmed(t) || Traffic::gmt(t))) {
            continue;
        }
        let r = Traffic::rel(ac, t);
        if r.range > 80.0 * NM {
            continue;
        }
        let p = v.project(eye.local(t.lat, t.lon, t.alt));
        let fresh = t.radar_age < FRESH_S;
        let base = class_col(t.iff);
        let col = if fresh || t.adsb || t.dl { base } else { Color::new(base.r, base.g, base.b, 0.45) };
        match p {
            Some(p) if s.contains(p) => {
                if locked {
                    td(p, t, &r, 15.0);
                } else {
                    class_symbol(p, t.iff, 5.0, col);
                    txt(&format!("{:.0}", r.range / NM), p.x + 9.0, p.y + 4.0, 10.0, col);
                    if clicked(Rect::new(p.x - 11.0, p.y - 11.0, 22.0, 22.0)) {
                        CLICK.with(|x| x.set(Some(t.id)));
                    }
                }
            }
            _ => {
                if locked {
                    // Hors champ : repère de direction depuis le centre, angle hors nez
                    let a = (r.az.to_radians() as f32, -(r.el.to_radians() as f32));
                    let d = vec2(a.0.sin(), a.1.sin()).normalize_or_zero();
                    let q = c + d * (s.h * 0.3);
                    let col = class_col(t.iff);
                    draw_line(c.x + d.x * 40.0, c.y + d.y * 40.0, q.x, q.y, 2.0, col);
                    draw_circle(q.x, q.y, 4.0, col);
                    let ata = (r.az.to_radians().cos() * r.el.to_radians().cos()).clamp(-1.0, 1.0).acos().to_degrees();
                    txt_c(&format!("{}  ATA {ata:.0}", t.call), q.x, q.y - 9.0, 11.0, col);
                    txt_c(&format!("{:.1} NM", r.range / NM), q.x, q.y + 16.0, 11.0, col);
                }
            }
        }
    }
    // --- Désignation MAGIC (téléaffichage) : losange pointillé et BRA, même sans notre lock
    if let Some(t) = AWACS_TGT.with(|c| c.get()).and_then(|id| list.iter().find(|t| t.id == id)) {
        let r = Traffic::rel(ac, t);
        let mag = Color::new(1.0, 0.45, 1.0, 1.0);
        let asp = r.aspect.abs();
        let a = if asp < 45.0 { "HOT" } else if asp < 135.0 { "FLANC" } else { "COLD" };
        let bra = format!("MAGIC  BRA {:03.0}/{:.0}  FL{:03.0}  {a}", r.brg, r.range / NM, t.alt / FT / 100.0);
        match v.project(eye.local(t.lat, t.lon, t.alt)).filter(|p| s.contains(*p)) {
            Some(p) => {
                let k = 20.0;
                let pts = [p + vec2(0.0, -k), p + vec2(k, 0.0), p + vec2(0.0, k), p + vec2(-k, 0.0), p + vec2(0.0, -k)];
                for w in pts.windows(2) {
                    for f in [0.0f32, 0.5] {
                        let (a0, a1) = (w[0] + (w[1] - w[0]) * f, w[0] + (w[1] - w[0]) * (f + 0.3));
                        draw_line(a0.x, a0.y, a1.x, a1.y, 1.6, mag);
                    }
                }
                txt_c(&bra, p.x, p.y + k + 26.0, 11.0, mag);
            }
            None => {
                let a2 = (r.az.to_radians() as f32, -(r.el.to_radians() as f32));
                let d = vec2(a2.0.sin(), a2.1.sin()).normalize_or_zero();
                let q = c + d * (s.h * 0.36);
                draw_poly_lines(q.x, q.y, 4, 7.0, 0.0, 1.6, mag);
                draw_line(c.x + d.x * (s.h * 0.30), c.y + d.y * (s.h * 0.30), q.x - d.x * 9.0, q.y - d.y * 9.0, 1.4, mag);
                txt_c(&bra, q.x, q.y + 20.0, 11.0, mag);
            }
        }
    }
    // --- Cible désignée : échelle de distance, TTI, bloc de données fixe (repris par le TSD quand il
    // est incrusté)
    if let Some(t) = locked_t.filter(|t| !t.hoj) {
        let r = Traffic::rel(ac, t);
        let rn = r.range / NM;
        let scale = [5.0, 10.0, 20.0, 40.0, 80.0].into_iter().find(|k| rn * 1.1 < *k).unwrap_or(160.0);
        let (x, y0, y1) = (s.x + s.w * 0.74, c.y - 80.0, c.y + 80.0);
        draw_line(x, y0, x, y1, 1.4, HG);
        for k in 0..=4 {
            let y = y1 - (y1 - y0) * k as f32 / 4.0;
            draw_line(x, y, x + if k % 2 == 0 { 8.0 } else { 5.0 }, y, 1.2, HG);
        }
        txt(&format!("{scale:.0}"), x + 10.0, y0 + 4.0, 11.0, HG);
        let yc = y1 - (y1 - y0) * (rn / scale).min(1.0) as f32;
        draw_triangle(vec2(x - 2.0, yc), vec2(x - 11.0, yc - 6.0), vec2(x - 11.0, yc + 6.0), HG);
        let vc = if t.radar_age < MEM_S { t.vc_meas } else { r.closure_kt };
        txt(&format!("{vc:+.0}"), x + 12.0, yc + 4.0, 12.0, HG);
        let tti = intercept(ac, t).map(|(la, lo, al, tt)| {
            if let Some(p) = v.project(eye.local(la, lo, al)).filter(|p| s.contains(*p)) {
                draw_circle_lines(p.x, p.y, 6.0, 1.8, HG);
                draw_circle(p.x, p.y, 2.0, HG);
            }
            tt
        });
        // Bloc de données (sous l'échelle)
        let col = class_col(t.iff);
        let mach = t.tas / crate::atmosphere::isa(t.alt).a;
        let asp = r.aspect.abs();
        let asp_l = if asp < 45.0 { "HOT" } else if asp < 120.0 { "FLANC" } else { "COLD" };
        let (tq, src) = fusion(t);
        let mut lines: Vec<(String, Color)> = vec![
            (format!("{}  {}", t.call, t.iff.label()), col),
            (if t.icao != "----" { t.name.to_string() } else { t.nctr.map_or("TYPE ----".to_string(), |n| format!("NCTR {n}")) }, if t.icao != "----" { HG } else { HG_DIM }),
            (format!("R {rn:.1}  VC {vc:+.0}"), HG),
            (format!("FL{:03.0}  {:+.0}", t.alt / FT / 100.0, r.dalt_ft / 100.0), HG),
        ];
        if t.vel_ok {
            lines.push((format!("M{mach:.2}  {:.0}KT  H{:03.0}", t.tas / KT, t.hdg), HG));
            lines.push((format!("ASP {asp:.0}{} {asp_l}", if r.aspect >= 0.0 { "R" } else { "L" }), HG));
        }
        lines.push((format!("TQ{tq:02} {}", src.join(" ")), HG_DIM));
        if let Some(tt) = tti {
            lines.push((format!("TTI {:.0}:{:02.0}", (tt / 60.0).floor(), tt % 60.0), HG));
        }
        if t.iff == Iff::Hostile && r.range < 20.0 * NM && asp < 30.0 {
            lines.push(("DANS SA WEZ".to_string(), Iff::Hostile.color()));
        }
        // Portail EOTS (image optique de la cible, au-dessus du bloc) à portée optique
        let vis = VIS.with(|v| v.borrow().clone());
        if let Some((icao, la, lo, al, hd, pi, bk, _, _)) = vis.iter().find(|v| v.8 == t.id).cloned() {
            let (e, nn) = enu_offset(la, lo, ac.lat, ac.lon);
            let up = ac.alt - al;
            let dd = (e * e + nn * nn + up * up).sqrt().max(1.0);
            if dd < EO_MAX_NM * NM {
                let px = eo_size(icao) / dd * EO_PX_RAD;
                let er = Rect::new(x - 16.0 - 170.0, y0 - 116.0, 170.0, 104.0);
                draw_eo(er, icao, ((e / dd) as f32, (up / dd) as f32, (-nn / dd) as f32), hd, pi, bk, px, "EOTS", &format!("{px:.0} PX{}", if px >= EO_ID_PX { "  ID" } else { "" }));
            }
        }
        // (à gauche de l'échelle, aligné à droite, depuis le haut)
        for (k, (l, cc)) in lines.iter().enumerate() {
            txt_r(l, x - 16.0, y0 + 8.0 + k as f32 * 14.0, 11.0, *cc);
        }
        if rn < 1.5 && r.dalt_ft.abs() < 1_000.0 && vc > 100.0 && (time * 3.0).fract() < 0.6 {
            let m = "COLLISION - BREAK";
            let w = txt_w(m, 18.0) + 16.0;
            draw_rectangle(c.x - w / 2.0, c.y + 40.0, w, 26.0, Color::new(0.5, 0.0, 0.0, 0.8));
            txt_c(m, c.x, c.y + 59.0, 18.0, WHITE);
        }
    }
    // --- Repère de formation (gauche) : réticule latéral / vertical, barre avant
    if let Some((lbl, ea, ec, ez, inpos)) = FORM_HUD.with(|f| f.borrow().clone()) {
        let (fx, fy, rr) = (s.x + s.w * 0.24, c.y - 30.0, 28.0f32);
        let col = if inpos { HG } else { HY };
        draw_circle_lines(fx, fy, rr, 1.2, HG_DIM);
        draw_line(fx - rr - 6.0, fy, fx + rr + 6.0, fy, 1.0, HG_DIM);
        draw_line(fx, fy - rr - 6.0, fx, fy + rr + 6.0, 1.0, HG_DIM);
        // Point : poste par rapport à nous (à droite / en haut = aller à droite / monter)
        let k = rr / 60.0;
        let d = vec2((ec as f32 * k).clamp(-rr, rr), (-ez as f32 * k).clamp(-rr, rr));
        draw_circle(fx + d.x, fy + d.y, 3.5, col);
        // Barre avant / arrière
        let bx = fx + rr + 16.0;
        draw_line(bx, fy - rr, bx, fy + rr, 1.0, HG_DIM);
        let ya = fy - (ea as f32 * rr / 150.0).clamp(-rr, rr);
        draw_triangle(vec2(bx + 2.0, ya), vec2(bx + 9.0, ya - 5.0), vec2(bx + 9.0, ya + 5.0), col);
        txt_c(&lbl, fx, fy + rr + 18.0, 11.0, col);
        txt_c(&format!("AV {ea:+.0}  LAT {ec:+.0}  VERT {ez:+.0}"), fx, fy + rr + 32.0, 10.0, HG_DIM);
    }
    // --- Bandeau de tâche (bas) et action F10
    // (zone A/A en bas à gauche : libre même en approche)
    let (bx, by) = (s.x + 12.0, s.y + s.h - 16.0);
    if let Some((tk, act)) = task {
        txt(&tk, bx, by - 16.0, 12.0, HG);
        if let Some(a) = &act {
            let m = format!("F10  {a}");
            let w = txt_w(&m, 13.0) + 14.0;
            draw_rectangle(bx - 4.0, by - 12.0, w, 18.0, Color::new(0.0, 0.0, 0.0, 0.45));
            draw_rectangle_lines(bx - 4.0, by - 12.0, w, 18.0, 1.0, HG);
            txt(&m, bx + 3.0, by + 2.0, 13.0, HG);
        }
    }
    // --- Ligne de messages A/A
    AA_MSG.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|x| x.2 > now);
        for (k, (txt_s, col, until, n)) in m.iter().rev().take(2).enumerate() {
            let a = ((until - now) as f32).min(1.0);
            let l = if *n > 1 { format!("{txt_s}  (x{n})") } else { txt_s.clone() };
            txt(&l, bx, by - 34.0 - k as f32 * 15.0, 12.0, Color::new(col.r, col.g, col.b, a));
        }
    });
}

/// Lignes de la fiche d'une cible : (libellé, valeur, couleur).
#[allow(dead_code)]
pub fn target_lines(ac: &Aircraft, t: &Target) -> Vec<(String, String, Color)> {
        let r = Traffic::rel(ac, t);
    let mach = t.tas / crate::atmosphere::isa(t.alt).a;
    let asp = r.aspect.abs();
    let asp_l = if asp < 45.0 { "HOT" } else if asp < 120.0 { "FLANC" } else { "COLD" };
    let side = if r.aspect >= 0.0 { "R" } else { "L" };
    let mut lines: Vec<(String, String, Color)> = vec![
        ("CIBLE".into(), t.call.clone(), AMBER),
        ("TYPE".into(), format!("{}  {}", t.icao, t.name), WHITE),
        ("IFF".into(), format!("{}  {}", t.iff.label(), if t.iff_t > 0.0 { "INTERROGATION...".into() } else if t.squawk > 0 { format!("XPDR {:04}", t.squawk) } else { match t.iff { Iff::NonId => "NON INTERROGE".to_string(), Iff::Inconnu => "SANS REPONSE".into(), _ => "MODE 5".into() } }), t.iff.color()),
        ("EXPL.".into(), format!("{} - {}", t.operator, t.mission), WHITE),
        ("ALT".into(), if t.squawk_known { format!("FL{:03.0}  MODE C  {:+.0} FPM", t.alt / FT / 100.0, t.vs / FT * 60.0) } else { format!("FL{:03.0}  SITE RADAR +/-{:.0} FT", t.alt / FT / 100.0, r.range * 0.5f64.to_radians() / FT) }, WHITE),
        ("VITESSE".into(), if t.vel_ok { format!("{:.0} KT  M{mach:.2}  CAP {:03.0}", t.tas / KT, t.hdg) } else { "-- (PISTE SANS VITESSE)".into() }, if t.vel_ok { WHITE } else { DIM }),
        if t.hoj {
            match t.tma {
                Some((r, sg)) if sg < TMA_OK * r => ("DIST".into(), format!("{:.0} NM +/-{:.0} TMA  REL {:03.0}", r / NM, sg / NM, wrap360(t.strobe_brg)), GREEN_S),
                Some((r, sg)) if sg < r => ("DIST".into(), format!("~{:.0} +/-{:.0} NM - MANOEUVRER", r / NM, sg / NM), AMBER),
                _ => ("DIST".into(), format!("-- HOJ : ZIGZAG +/-45 POUR TMA  REL {:03.0}", wrap360(t.strobe_brg)), AMBER),
            }
        } else {
            ("DIST".into(), format!("{:.1} NM  REL {:03.0}  {:+.0} FT", r.range / NM, r.brg, r.dalt_ft), WHITE)
        },
    ];
    // Rapprochement : Doppler mesuré (radar) ou dérivé de la piste ; aspect si la piste a un cap
    let vc = if t.radar_age < MEM_S { Some(t.vc_meas) } else if t.vel_ok { Some(r.closure_kt) } else { None };
    let vc_s = vc.map_or("--".to_string(), |v| format!("{v:+.0} KT"));
    let asp_s = if t.vel_ok { format!("ASPECT {asp:.0}{side} {asp_l}") } else { "ASPECT --".into() };
    lines.push(("RAPPR.".into(), format!("{vc_s}  {asp_s}"), if vc.is_some_and(|v| v > 0.0) { AMBER } else { WHITE }));
    if !t.org.is_empty() {
        lines.push(("ROUTE".into(), format!("{} > {}", t.org, t.dest), WHITE));
    }
    let age = if t.radar_age < 1e8 { format!(" ({:.0} s)", t.radar_age) } else { String::new() };
    let ser = if t.radar_age < MEM_S { if t.rcs_eff < 0.1 { format!("  SER EST {:.3} m2", t.rcs_eff) } else { format!("  SER EST {:.0} m2", t.rcs_eff) } } else { String::new() };
    lines.push(("PISTE".into(), format!("{}{age}{ser}", Traffic::source(t)), if t.radar_age < FRESH_S { GREEN_S } else { DIM }));
    let etat = if !Traffic::confirmed(t) && t.radar_age < MEM_S { "PLOT NON CONFIRME (1 DETECTION)".to_string() } else if Traffic::gmt(t) { "MOBILE AU SOL ? (GMT)".to_string() } else if t.multipath { format!("MULTITRAJET  F {:.2}{}", t.mp_f, if t.mp_f < 0.7 { " EVANOUIS." } else { "" }) } else if let Some(m) = t.masked { m.to_string() } else if t.strobe { "BROUILLAGE - ANGLE SEUL".into() } else if t.jam { "BROUILLEUR ACTIF (BURN-THROUGH)".into() } else if t.radar_age < FRESH_S { format!("VR {:+.0} KT{}", t.vr_kt, if t.notch { "  NOTCH" } else { "" }) } else { "--".into() };
    lines.push(("RADAR".into(), etat, if t.masked.is_some() || t.strobe || t.jam || t.notch { AMBER } else { WHITE }));
    // Fusion, identification non coopérative, émetteur, menace
    let (tq, src) = fusion(t);
    lines.insert(0, ("FUSION".into(), format!("TQ {tq:02}  {}", src.join(" ")), if tq >= 10 { GREEN_S } else if tq >= 6 { WHITE } else { AMBER }));
    if let Some(n) = t.nctr {
        lines.push(("NCTR".into(), n.to_string(), if t.ident == Iff::Hostile { Iff::Hostile.color() } else { WHITE }));
    }
    if t.esm {
        let e = emitter_of(t.icao).map_or("?", |e| e.0);
        lines.push(("ESM".into(), format!("{e}{}", t.esm_fix.map_or(String::new(), |f| format!("  +/-{:.1} NM", f.2 / NM))), Color::new(0.85, 0.45, 1.0, 1.0)));
    }
    if t.ident == Iff::Hostile {
        let in_wez = r.range < 20.0 * NM && r.aspect.abs() < 30.0;
        let sees = hostile_det_nm(false);
        lines.push(("MENACE".into(), if in_wez { "DANS SA ZONE DE TIR R-77 !".to_string() } else { format!("WEZ R-77 20 NM  NOUS VOIT A {sees:.0} NM") }, if in_wez { Iff::Hostile.color() } else { AMBER }));
    }
    lines
}

thread_local! {
    /// Bandeau de formation (poste, phase, écarts)
    static FORM_INFO: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Mode ACM courant, avions vus (type, lat, lon, alt, cap, pente, inclinaison, militaire)
    static ACM: std::cell::Cell<Acm> = const { std::cell::Cell::new(Acm::Off) };
    static VIS: std::cell::RefCell<Vec<(&'static str, f64, f64, f64, f64, f64, f64, bool, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Bandit désigné par MAGIC (affichage sur l'horizon)
    static AWACS_TGT: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    /// Mission QRA pour l'affichage : (étapes, issue, cible, temps écoulé)
    static QRA: std::cell::RefCell<Option<([bool; 8], Option<String>, String, f64)>> = const { std::cell::RefCell::new(None) };
    /// Consigne de la mission QRA (étape suivante adaptée : semonce, pistage)
    static QRA_HINT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Question bandit : (titre, plan d'interception, secondes restantes) ; réponse cliquée
    static PROMPT: std::cell::RefCell<Option<(String, String, f64)>> = const { std::cell::RefCell::new(None) };
    static PROMPT_ANS: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// Instructions demandées par les boutons capteurs de la page LOCK
    static TSD_CMD: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    /// État des capteurs (AESA émet, LPI, RAID, ESM, DAS, JAM) pour l'affichage
    static SENS: std::cell::Cell<(bool, bool, bool, bool, bool, bool)> = const { std::cell::Cell::new((true, false, false, true, true, false)) };
    /// Missiles en vol (lat, lon, alt, temps avant impact, infrarouge)
    static MISSILES: std::cell::RefCell<Vec<(f64, f64, f64, f64, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Demande de photo depuis la page LOCK
    static PHOTO_REQ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Dernière photo (affichée sur la page LOCK)
    static PHOTO: std::cell::RefCell<Option<Photo>> = const { std::cell::RefCell::new(None) };
    /// Mode radar courant (affichage)
    static MODE: std::cell::Cell<RadarMode> = const { std::cell::Cell::new(RadarMode::Rws) };
}

thread_local! {
    /// Portée de l'écran radar A/A (index) ; action F10 cliquée sur l'écran
    static FCR_RANGE: std::cell::Cell<usize> = const { std::cell::Cell::new(2) };
    static FCR_F10: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
const FCR_RANGES: [f64; 5] = [10.0, 20.0, 40.0, 80.0, 160.0];



/// Action F10 demandée par un clic sur l'écran radar A/A.
pub fn take_fcr_f10() -> bool {
    FCR_F10.with(|c| c.replace(false))
}

/// Écran radar A/A (élément de la page écran, CONFIG) — présentation moderne Darkstar : vue en
/// plan du secteur avant (+/-60°, avion à la pointe, arcs de distance, balayage animé, pistes par
/// classe avec vecteur vitesse et altitude), vue de profil (altitude / distance, couverture du
/// radar), carte de la cible verrouillée (grands chiffres, identité, capteurs), pastilles de
/// commande (RWS/TWS, LPI, RAID, AESA, JAM, portée) et bouton d'action F10. Clic sur une piste :
/// verrouillage.
pub fn draw_radar_aa(ac: &Aircraft, r: Rect, time: f64) {
    let (list, lock, _) = SNAP.with(|x| x.borrow().clone());
    let (on, lpi, raid, _, _, jam) = SENS.with(|c| c.get());
    let mode = MODE.with(|m| m.get());
    let ri = FCR_RANGE.with(|c| c.get());
    let rng = FCR_RANGES[ri];
    let red = Iff::Hostile.color();
    let line = Color::new(0.35, 0.62, 0.95, 0.22);
    let col_of = |i: Iff| match i {
        Iff::Hostile => red,
        Iff::Ami => GREEN_S,
        Iff::Neutre => WHITE,
        _ => HY,
    };
    let ba = 1.0;
    rrect(r, 8.0, Color::new(PANEL_BG.r, PANEL_BG.g, PANEL_BG.b, ba));
    rrect_lines(r, 8.0, 1.0, PANEL_BORDER);
    // --- En-tête : titre, pastilles de commande, portée
    let narrow = r.w < 600.0;
    txt(if narrow { "RADAR" } else { "RADAR A/A" }, r.x + 12.0, r.y + 19.0, 12.0, WHITE);
    if !narrow {
        txt(if on { "AESA" } else { "SILENCE" }, r.x + 92.0, r.y + 19.0, 10.0, if on { CYAN_S } else { AMBER });
    }
    let chips: [(&str, bool, &str); 6] = [("RWS", mode == RadarMode::Rws, "RWS"), ("TWS", mode == RadarMode::Tws, "TWS"), ("LPI", lpi, "LPI"), ("RAID", raid, "RAID"), (if on { "EMET" } else { "SIL" }, on, "AESA"), ("JAM", jam, "JAM")];
    let mut cx = r.x + if narrow { 64.0 } else { 160.0 };
    for (l, act, c) in chips {
        let w = txt_w(l, 10.0) + if narrow { 10.0 } else { 16.0 };
        let b = Rect::new(cx, r.y + 7.0, w, 18.0);
        let fill = if act { Color::new(0.35, 0.62, 0.95, 0.28) } else if hovered(b) { Color::new(1.0, 1.0, 1.0, 0.06) } else { Color::new(1.0, 1.0, 1.0, 0.02) };
        rrect(b, 9.0, fill);
        rrect_lines(b, 9.0, 1.0, if act { ACCENT } else { PANEL_BORDER });
        txt_c(l, b.x + w / 2.0, b.y + 13.0, 10.0, if act { WHITE } else { DIM });
        if clicked(b) {
            TSD_CMD.with(|x| x.borrow_mut().push(c));
        }
        cx += w + if narrow { 3.0 } else { 5.0 };
    }
    // Portée - / +
    let rb = if narrow { Rect::new(r.x + r.w - 86.0, r.y + 7.0, 78.0, 18.0) } else { Rect::new(r.x + r.w - 112.0, r.y + 7.0, 100.0, 18.0) };
    rrect(rb, 9.0, Color::new(1.0, 1.0, 1.0, 0.03));
    rrect_lines(rb, 9.0, 1.0, PANEL_BORDER);
    txt_c(&format!("{rng:.0} NM"), rb.x + rb.w / 2.0, rb.y + 13.0, 10.0, WHITE);
    for (k, up) in [(0, false), (1, true)] {
        let b = Rect::new(if up { rb.x + rb.w - 22.0 } else { rb.x }, rb.y, 22.0, 18.0);
        txt_c(if up { "+" } else { "-" }, b.x + 11.0, b.y + 13.0, 12.0, if hovered(b) { WHITE } else { ACCENT });
        if clicked(b) {
            FCR_RANGE.with(|c| c.set(if up { (c.get() + 1).min(FCR_RANGES.len() - 1) } else { c.get().saturating_sub(1) }));
        }
        let _ = k;
    }
    // --- Zones : vue en plan (gauche), profil + carte cible (droite), barre d'action (bas)
    let body = Rect::new(r.x + 8.0, r.y + 32.0, r.w - 16.0, r.h - 64.0);
    let pw = (body.w * 0.6).max(body.w - 300.0);
    let plan = Rect::new(body.x, body.y, pw, body.h);
    let side = Rect::new(body.x + pw + 8.0, body.y, body.w - pw - 8.0, body.h * 0.42);
    let card = Rect::new(side.x, side.y + side.h + 6.0, side.w, body.h - side.h - 6.0);
    rrect(plan, 6.0, Color::new(0.02, 0.03, 0.045, ba));
    scissor(Some(plan));
    let apex = vec2(plan.x + plan.w / 2.0, plan.y + plan.h - 12.0);
    let rad = (plan.h - 26.0).min(plan.w / (2.0 * 60f32.to_radians().sin()) - 10.0);
    let ppn = rad / rng as f32;
    let dirv = |az: f32| vec2(az.to_radians().sin(), -az.to_radians().cos());
    // Arcs de distance (quarts) et rayons à 0 / +/-30 / +/-60
    for q in 1..=4 {
        let rr = rad * q as f32 / 4.0;
        let n = 36;
        for k in 0..n {
            let (a0, a1) = (-60.0 + 120.0 * k as f32 / n as f32, -60.0 + 120.0 * (k + 1) as f32 / n as f32);
            let (p0, p1) = (apex + dirv(a0) * rr, apex + dirv(a1) * rr);
            draw_line(p0.x, p0.y, p1.x, p1.y, if q == 4 { 1.4 } else { 1.0 }, if q == 4 { Color::new(0.35, 0.62, 0.95, 0.45) } else { line });
        }
        let lp = apex + dirv(62.0) * rr;
        txt(&format!("{:.0}", rng * q as f64 / 4.0), lp.x + 2.0, lp.y + 4.0, 9.0, DIM);
    }
    for az in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
        let q = apex + dirv(az) * rad;
        draw_line(apex.x, apex.y, q.x, q.y, 1.0, line);
    }
    // Balayage : secteur lumineux qui suit le faisceau
    let (azl, fs) = mode.volume();
    if on && lock.is_none() {
        let ph = ((time / fs) % 2.0) as f32;
        let w = azl as f32;
        let az = if ph < 1.0 { -w + 2.0 * w * ph } else { w - 2.0 * w * (ph - 1.0) };
        for k in 0..6 {
            let a = az - (if ph < 1.0 { 1.0 } else { -1.0 }) * k as f32 * 1.5;
            let q = apex + dirv(a) * rad;
            draw_line(apex.x, apex.y, q.x, q.y, 2.0, Color::new(0.2, 0.9, 1.0, 0.22 - k as f32 * 0.035));
        }
    }
    for az in [-azl as f32, azl as f32] {
        let q = apex + dirv(az) * rad;
        draw_line(apex.x, apex.y, q.x, q.y, 1.4, Color::new(0.2, 0.9, 1.0, 0.35));
    }
    // Strobes de brouillage
    for t in list.iter().filter(|t| t.strobe) {
        let az = wrap180(t.strobe_brg - ac.hdg_deg()) as f32;
        if az.abs() <= 60.0 {
            let q = apex + dirv(az) * rad;
            draw_line(apex.x, apex.y, q.x, q.y, if Some(t.id) == lock { 2.5 } else { 1.2 }, AMBER);
            txt("J", q.x + 3.0, q.y + 10.0, 10.0, AMBER);
        }
    }
    // Pistes
    let mut clicked_id = None;
    for t in list.iter().filter(|t| Traffic::known(t) && !t.hoj) {
        let rel = Traffic::rel(ac, t);
        if rel.az.abs() > 62.0 || rel.range / NM > rng {
            continue;
        }
        let p = apex + dirv(rel.az as f32) * ((rel.range / NM) as f32 * ppn);
        let locked = Some(t.id) == lock;
        let c0 = col_of(t.iff);
        let fresh = t.radar_age < FRESH_S || t.adsb || t.dl || t.eots;
        let c = if fresh || locked { c0 } else { Color::new(c0.r, c0.g, c0.b, 0.4) };
        if t.vel_ok {
            let a = (t.hdg - ac.hdg_deg()) as f32;
            let q = p + dirv(a) * ((t.tas * 60.0 / NM) as f32 * ppn).clamp(6.0, 34.0);
            draw_line(p.x, p.y, q.x, q.y, 1.4, c);
        }
        match t.iff {
            Iff::Hostile => {
                draw_poly(p.x, p.y, 4, 6.5, 0.0, Color::new(c.r, c.g, c.b, 0.3));
                draw_poly_lines(p.x, p.y, 4, 6.5, 0.0, 1.8, c);
            }
            Iff::Ami => {
                draw_circle(p.x, p.y, 5.5, Color::new(c.r, c.g, c.b, 0.25));
                draw_circle_lines(p.x, p.y, 5.5, 1.6, c);
            }
            _ => {
                draw_rectangle(p.x - 4.5, p.y - 4.5, 9.0, 9.0, Color::new(c.r, c.g, c.b, 0.2));
                draw_rectangle_lines(p.x - 4.5, p.y - 4.5, 9.0, 9.0, 1.5, c);
            }
        }
        txt(&format!("{:02.0}", t.alt / FT / 1000.0), p.x + 9.0, p.y + 4.0, 9.0, c);
        if locked {
            let pulse = 12.0 + ((time * 3.0).sin() as f32) * 1.5;
            draw_circle_lines(p.x, p.y, pulse, 1.6, c);
            let tagw = txt_w(&t.call, 10.0) + 12.0;
            let tb = Rect::new(p.x - tagw / 2.0, p.y - 32.0, tagw, 16.0);
            rrect(tb, 4.0, Color::new(0.0, 0.0, 0.0, 0.7));
            rrect_lines(tb, 4.0, 1.0, c);
            txt_c(&t.call, tb.x + tagw / 2.0, tb.y + 12.0, 10.0, c);
        }
        if clicked(Rect::new(p.x - 11.0, p.y - 11.0, 22.0, 22.0)) {
            clicked_id = Some(t.id);
        }
    }
    // Notre avion à la pointe
    draw_triangle(apex + vec2(0.0, -9.0), apex + vec2(-6.0, 5.0), apex + vec2(6.0, 5.0), WHITE);
    scissor(None);
    // --- Vue de profil : altitude (0-60 000 ft) en fonction de la distance, couverture radar
    rrect(side, 6.0, Color::new(0.02, 0.03, 0.045, ba));
    txt("PROFIL", side.x + 8.0, side.y + 14.0, 9.0, DIM);
    let alt_max = 60_000.0;
    let sx = |rm: f64| side.x + 10.0 + (rm / NM / rng) as f32 * (side.w - 20.0);
    let sy = |alt: f64| side.y + side.h - 8.0 - ((alt / FT / alt_max).clamp(0.0, 1.0)) as f32 * (side.h - 24.0);
    for k in 1..=3 {
        let y = sy(k as f64 * 20_000.0 * FT);
        draw_line(side.x + 10.0, y, side.x + side.w - 10.0, y, 1.0, line);
        txt(&format!("{}", k * 20), side.x + side.w - 22.0, y - 2.0, 8.0, DIM);
    }
    let el = EL_LIM.to_radians();
    let (h0, rmax) = (ac.alt, rng * NM);
    let p0 = vec2(sx(0.0), sy(h0));
    draw_line(p0.x, p0.y, sx(rmax), sy(h0 + rmax * el.tan()), 1.0, Color::new(0.2, 0.9, 1.0, 0.3));
    draw_line(p0.x, p0.y, sx(rmax), sy((h0 - rmax * el.tan()).max(0.0)), 1.0, Color::new(0.2, 0.9, 1.0, 0.3));
    draw_line(p0.x, p0.y, sx(rmax), p0.y, 1.0, Color::new(1.0, 1.0, 1.0, 0.2));
    draw_triangle(p0 + vec2(6.0, 0.0), p0 + vec2(-4.0, -4.0), p0 + vec2(-4.0, 4.0), WHITE);
    for t in list.iter().filter(|t| Traffic::known(t) && !t.hoj) {
        let rel = Traffic::rel(ac, t);
        if rel.az.abs() > 62.0 || rel.range > rmax {
            continue;
        }
        let p = vec2(sx(rel.range), sy(t.alt));
        let c = col_of(t.iff);
        if Some(t.id) == lock {
            draw_circle_lines(p.x, p.y, 6.0, 1.4, c);
        }
        draw_circle(p.x, p.y, 2.5, c);
    }
    // --- Carte de la cible verrouillée
    rrect(card, 6.0, Color::new(0.02, 0.03, 0.045, ba));
    if let Some(t) = lock.and_then(|id| list.iter().find(|t| t.id == id)) {
        let rel = Traffic::rel(ac, t);
        let c = col_of(t.iff);
        let mach = t.tas / crate::atmosphere::isa(t.alt).a;
        let vc = if t.radar_age < MEM_S { t.vc_meas } else { rel.closure_kt };
        let asp = rel.aspect.abs();
        rrect(Rect::new(card.x, card.y, 4.0, card.h), 2.0, c);
        txt(&t.call, card.x + 12.0, card.y + 18.0, 13.0, WHITE);
        txt_r(t.iff.label(), card.x + card.w - 10.0, card.y + 18.0, 10.0, c);
        let ty = if t.icao != "----" { t.name.to_string() } else { t.nctr.map_or("TYPE NON IDENTIFIE".to_string(), |n| format!("NCTR {n}")) };
        txt(&ty.chars().take(28).collect::<String>(), card.x + 12.0, card.y + 33.0, 9.0, DIM);
        let cells = [("RANGE", format!("{:.1}", rel.range / NM)), ("VC", format!("{vc:+.0}")), ("FL", format!("{:03.0}", t.alt / FT / 100.0)), ("MACH", if t.vel_ok { format!("{mach:.2}") } else { "--".into() }), ("ASPECT", if t.vel_ok { format!("{asp:.0}{}", if rel.aspect >= 0.0 { "R" } else { "L" }) } else { "--".into() }), ("CAP", if t.vel_ok { format!("{:03.0}", t.hdg) } else { "--".into() })];
        // Capteurs contributeurs en pastilles (sous le type), puis les valeurs sur une ligne
        let (tq, src) = fusion(t);
        let mut xx = card.x + 12.0;
        let yy = card.y + 40.0;
        for sname in src.iter().take(6) {
            let w = txt_w(sname, 9.0) + 10.0;
            rrect(Rect::new(xx, yy, w, 15.0), 7.0, Color::new(0.35, 0.62, 0.95, 0.18));
            txt_c(sname, xx + w / 2.0, yy + 11.0, 9.0, CYAN_S);
            xx += w + 4.0;
        }
        txt_r(&format!("TQ {tq}"), card.x + card.w - 10.0, yy + 11.0, 9.0, if tq >= 10 { GREEN_S } else { AMBER });
        let per_row = if card.w > 300.0 { 6 } else { 3 };
        let cw = (card.w - 24.0) / per_row as f32;
        for (k, (l, v)) in cells.iter().enumerate() {
            let (xx, yy) = (card.x + 12.0 + (k % per_row) as f32 * cw, card.y + 64.0 + (k / per_row) as f32 * 26.0);
            txt(l, xx, yy, 8.0, DIM);
            txt(v, xx, yy + 14.0, 13.0, if *l == "VC" && vc > 0.0 { AMBER } else { WHITE });
        }
    } else {
        txt_c("AUCUNE CIBLE", card.x + card.w / 2.0, card.y + card.h / 2.0 - 4.0, 11.0, DIM);
        txt_c("CLIC SUR UNE PISTE POUR VERROUILLER", card.x + card.w / 2.0, card.y + card.h / 2.0 + 12.0, 8.0, DIM);
    }
    // --- Barre d'action : tâche en cours, bouton F10
    let fy = r.y + r.h - 28.0;
    txt(&format!("FL{:03.0}  M{:.2}  H{:03.0}", ac.alt / FT / 100.0, ac.d.mach, ac.hdg_deg()), r.x + 12.0, fy + 14.0, 10.0, DIM);
    if let Some((tk, act)) = TASK.with(|t| t.borrow().clone()) {
        let w_act = act.as_ref().map_or(0.0, |a| txt_w(&format!("F10  {a}"), 10.0) + 22.0);
        txt_r(&tk, r.x + r.w - 18.0 - w_act, fy + 14.0, 10.0, WHITE);
        if let Some(a) = act {
            let l = format!("F10  {a}");
            let b = Rect::new(r.x + r.w - 10.0 - w_act, fy, w_act, 20.0);
            rrect(b, 10.0, if hovered(b) { Color::new(0.35, 0.62, 0.95, 0.55) } else { Color::new(0.35, 0.62, 0.95, 0.35) });
            txt_c(&l, b.x + b.w / 2.0, b.y + 14.0, 10.0, WHITE);
            if clicked(b) {
                FCR_F10.with(|c| c.set(true));
            }
        }
    }
    if let Some(id) = clicked_id {
        CLICK.with(|x| x.set(Some(id)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own() -> Aircraft {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.alt = 30_000.0 * FT;
        ac.tas = 250.0;
        ac
    }

    fn tgt(ac: &Aircraft, icao: &'static str, dist_nm: f64, rel_brg: f64, alt_ft: f64, hdg: f64) -> Target {
        let (lat, lon) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + rel_brg), dist_nm * NM);
        Target {
            id: 1, call: "TEST1".into(), icao, mil: true, iff: Iff::Inconnu, lat, lon, alt: alt_ft * FT, tas: 230.0, hdg,
            alt_tgt: alt_ft * FT, hdg_tgt: hdg, turn_t: 1e9, rcs: rcs_of(icao), radar_age: 1e9, iff_t: -1.0,
            tr_lat: lat, tr_lon: lon, tr_alt: alt_ft * FT, tr_hdg: hdg, tr_tas: 230.0,
            ..Default::default()
        }
    }

    /// Fait tourner le trafic sans apparition de nouveaux avions.
    fn run(tr: &mut Traffic, ac: &Aircraft, secs: f64, mut stop: impl FnMut(&Traffic) -> bool) -> f64 {
        let mut tt = 0.0;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        while tt < secs && !stop(tr) {
            tr.update(ac, 0.1);
            tt += 0.1;
        }
        tt
    }

    /// Équation radar : un furtif n'est vu qu'à courte portée, un gros porteur de très loin.
    #[test]
    fn detection_range_by_rcs() {
        let ac = own();
        println!("portees : F-22 {:.1} NM, F-35 {:.1} NM, F-16 {:.0} NM, 777 {:.0} NM", det_range(rcs_of("F22")) / NM, det_range(rcs_of("F35")) / NM, det_range(rcs_of("F16")) / NM, det_range(rcs_of("B77W")) / NM);
        let far_stealth = tgt(&ac, "F22", 20.0, 0.0, 30_000.0, ac.hdg_deg() + 180.0);
        assert!(radar_state(&ac, &far_stealth, false, AZ_LIM).why.is_some(), "F-22 a 20 NM ne doit pas etre vu");
        let near_stealth = tgt(&ac, "F22", 6.0, 0.0, 30_000.0, ac.hdg_deg() + 180.0);
        assert!(radar_state(&ac, &near_stealth, false, AZ_LIM).why.is_none(), "F-22 a 6 NM vu");
        let liner = tgt(&ac, "B77W", 120.0, 10.0, 35_000.0, ac.hdg_deg() + 180.0);
        assert!(radar_state(&ac, &liner, false, AZ_LIM).why.is_none(), "777 a 120 NM vu");
        let behind = tgt(&ac, "B77W", 20.0, 150.0, 30_000.0, 0.0);
        assert_eq!(radar_state(&ac, &behind, false, AZ_LIM).why, Some("HORS LIMITES D'ANTENNE"));
    }

    /// Creux Doppler : cible en dessous, en travers (vitesse radiale sol ~ 0) -> perdue dans le
    /// fouillis ; la même cible de face est vue.
    #[test]
    fn doppler_notch() {
        let ac = own();
        let brg = ac.hdg_deg();
        let beam = tgt(&ac, "F16", 20.0, 0.0, 5_000.0, wrap360(brg + 90.0));
        let st = radar_state(&ac, &beam, false, AZ_LIM);
        let (notch, vr, why) = (st.notch, st.vr, st.why);
        println!("travers vue basse : VR {vr:+.0} kt, notch {notch}, {why:?}");
        assert!(notch && why == Some("CREUX DOPPLER (NOTCH)"));
        let hot = tgt(&ac, "F16", 20.0, 0.0, 5_000.0, wrap360(brg + 180.0));
        assert!(!radar_state(&ac, &hot, false, AZ_LIM).notch);
        // Visée haute : pas de fouillis, pas de creux
        let above = tgt(&ac, "F16", 20.0, 0.0, 45_000.0, wrap360(brg + 90.0));
        assert!(!radar_state(&ac, &above, false, AZ_LIM).notch);
    }

    /// Verrouillage : piste radar requise ; la cible qui se met en travers casse le STT en ~2 s.
    #[test]
    fn stt_breaks_in_notch() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100; // identifiants des trafics créés distincts de la cible d'essai
        let mut t = tgt(&ac, "F16", 18.0, 0.0, 8_000.0, wrap360(ac.hdg_deg() + 180.0));
        t.radar_age = 0.0;
        tr.list.push(t);
        assert!(tr.try_lock(1).is_ok());

        // La cible vire en travers
        tr.list[0].hdg = wrap360(ac.hdg_deg() + 90.0);
        tr.list[0].hdg_tgt = tr.list[0].hdg;
        let tt = run(&mut tr, &ac, 5.0, |t| t.lock.is_none());
        println!("STT rompu apres {tt:.1} s : {:?}", tr.events);
        assert!(tr.lock.is_none() && tt > 1.9 && tr.events.iter().any(|e| e.contains("NOTCH")));
        // Piste perdue en mémoire puis plus verrouillable
        assert!(tr.try_lock(1).is_err());
    }

    /// SER selon l'aspect : un chasseur vu de flanc renvoie bien plus que de face ; un furtif a
    /// des pics de flanc et d'arrière.
    #[test]
    fn rcs_by_aspect() {
        for k in ["F16", "F22"] {
            let (n, b, t) = (aspect_factor(k, 0.0), aspect_factor(k, 90.0), aspect_factor(k, 180.0));
            println!("{k} : face x{n:.1}, flanc x{b:.1}, arriere x{t:.1} -> portee flanc {:.0} NM", det_range(rcs_of(k) * b) / NM);
            assert!(b > 4.0 * n && t > n);
        }
    }

    /// Horizon radar : deux avions à 500 ft se perdent sous l'horizon vers 55 NM ; à haute
    /// altitude, pas de masquage.
    #[test]
    fn radar_horizon() {
        let mut ac = own();
        ac.alt = 500.0 * FT;
        let far = tgt(&ac, "B77W", 70.0, 0.0, 500.0, 0.0);
        let near = tgt(&ac, "B77W", 40.0, 0.0, 500.0, 0.0);
        assert_eq!(los_mask(&ac, &far), Some("SOUS L'HORIZON RADAR"));
        assert_eq!(los_mask(&ac, &near), None);
        ac.alt = 30_000.0 * FT;
        assert_eq!(los_mask(&ac, &tgt(&ac, "B77W", 150.0, 0.0, 35_000.0, 0.0)), None);
    }

    /// IFF : identité inconnue tant que non interrogé ; réponse après 1.5 s ; hostile sans réponse.
    #[test]
    fn iff_interrogation() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        let mut civ = tgt(&ac, "A320", 30.0, 5.0, 33_000.0, wrap360(ac.hdg_deg() + 180.0));
        (civ.mil, civ.iff, civ.squawk, civ.radar_age, civ.call) = (false, Iff::Neutre, 4521, 0.0, "AFR123".into());
        let mut bog = tgt(&ac, "SU27", 30.0, -5.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (bog.id, bog.hostile, bog.radar_age) = (2, true, 0.0);
        tr.list.push(civ);
        tr.list.push(bog);
        assert_eq!(Traffic::view(&tr.list[0]).call, "TRK 01");
        assert_eq!(Traffic::view(&tr.list[0]).iff, Iff::NonId);
        assert!(tr.interrogate(&ac).is_ok());
        run(&mut tr, &ac, 1.0, |_| false);
        assert_eq!(tr.list[0].ident, Iff::NonId, "pas de reponse avant 1.5 s");
        run(&mut tr, &ac, 1.0, |_| false);
        println!("{:?}", tr.events);
        let v = Traffic::view(&tr.list[0]);
        assert!(v.iff == Iff::Neutre && v.call == "AFR123" && v.squawk == 4521);
        assert!(matches!(tr.list[1].ident, Iff::Inconnu | Iff::Hostile));
        assert!(Traffic::view(&tr.list[1]).call.starts_with("TRK"));
    }

    /// Pistes : en RWS pas de vitesse (détections brutes), en TWS la piste a cap et vitesse après
    /// 2 détections ; l'erreur de position reste dans le bruit de mesure.
    #[test]
    fn tws_builds_tracks() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        let mut t = tgt(&ac, "F16", 30.0, 10.0, 28_000.0, wrap360(ac.hdg_deg() + 170.0));
        (t.tr_lat, t.tr_lon) = (0.0, 0.0);
        tr.list.push(t);
        run(&mut tr, &ac, 8.0, |_| false);
        assert!(!tr.list[0].vel_ok, "RWS : pas de vitesse de piste");
        tr.mode = RadarMode::Tws;
        run(&mut tr, &ac, 6.0, |_| false);
        let t = &tr.list[0];
        let err = dist_brg(t.lat, t.lon, t.tr_lat, t.tr_lon).0;
        println!("TWS : {} detections, erreur position {err:.0} m, cap estime {:.0} (vrai {:.0})", t.hits, t.tr_hdg, t.hdg);
        assert!(t.vel_ok && t.hits >= 2 && err < 1_500.0);
    }

    /// Hostile verrouillé en STT : se met en travers et descend, puis le lock casse (creux Doppler
    /// ou paillettes) ; brouilleur : angle seul au-delà du burn-through.
    #[test]
    fn hostile_evades_and_jams() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        let mut t = tgt(&ac, "SU27", 25.0, 0.0, 25_000.0, wrap360(ac.hdg_deg() + 180.0));
        (t.hostile, t.radar_age) = (true, 0.0);
        tr.list.push(t);
        assert!(tr.try_lock(1).is_ok());
        let tt = run(&mut tr, &ac, 60.0, |t| t.lock.is_none());
        println!("hostile : lock perdu apres {tt:.1} s : {:?}", tr.events);
        assert!(tr.lock.is_none() && tr.events.iter().any(|e| e.contains("PAILLETTES") || e.contains("NOTCH")));
        // Brouilleur à 60 NM, de face : SER 15 m2 -> burn-through ~43 NM, angle seul
        let mut far = tgt(&ac, "SU27", 60.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (far.hostile, far.jam) = (true, true);
        let st = radar_state(&ac, &far, false, AZ_LIM);
        println!("burn-through {:.0} NM : {:?}", burn_through(st.rcs_eff) / NM, st.why);
        assert_eq!(st.why, Some(JAM_WHY));
    }

    /// Multitrajet : facteur de propagation entre 1 - rho et 1 + rho, lobes plus espacés à
    /// basse altitude ; cible basse vue de loin : altitude radar entachée, portée modulée.
    #[test]
    fn multipath_lobing() {
        let (mut fmin, mut fmax) = (9.0f64, 0.0f64);
        for k in 0..2000 {
            let f = multipath_f(150.0, 60.0, 20_000.0 + k as f64 * 2.0, true);
            fmin = fmin.min(f);
            fmax = fmax.max(f);
        }
        println!("mer : F de {fmin:.2} a {fmax:.2}");
        assert!(fmin < 0.15 && fmax > 1.85);
        let mut ac = own();
        ac.alt = 500.0;
        let mut tr = Traffic::new();
        tr.next_id = 100;
        let mut t = tgt(&ac, "F16", 12.0, 0.0, 200.0, wrap360(ac.hdg_deg() + 180.0));
        t.radar_age = 0.0;
        tr.list.push(t);
        let mut fades = 0;
        let mut n = 0;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        for _ in 0..300 {
            tr.update(&ac, 0.1);
            if tr.list[0].multipath {
                n += 1;
                if tr.list[0].mp_f < 0.7 {
                    fades += 1;
                }
            }
        }
        println!("cible a 200 ft : multitrajet {n}/300, evanouissements {fades}");
        assert!(n > 250 && fades > 10);
    }

    /// Échos de sol : une piste au ras du sol à vitesse de véhicule est classée GMT et LOCK auto
    /// l'ignore.
    #[test]
    fn ground_mover_rejected() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        let mut t = tgt(&ac, "----", 15.0, 0.0, 100.0, wrap360(ac.hdg_deg() + 180.0));
        (t.mil, t.iff, t.clutter, t.life, t.tas, t.gnd, t.radar_age, t.det_n) = (false, Iff::NonId, true, 100.0, 35.0, 0.0, 0.0, 3);
        (t.tr_alt, t.tr_tas, t.vel_ok) = (30.0, 35.0, true);
        t.alt = 30.0;
        tr.list.push(t);
        assert!(Traffic::gmt(&tr.list[0]));
        assert!(tr.lock_next_r(&ac).is_err());
    }

    /// ACM BORE : cible dans le cercle de 3° à moins de 10 NM verrouillée automatiquement.
    #[test]
    fn acm_bore_autolock() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let pitch = ac.pitch_att().to_degrees();
        let d = 6.0 * NM;
        let alt = ac.alt + d * pitch.to_radians().tan();
        let mut t = tgt(&ac, "F16", 6.0, 0.5, alt / FT, wrap360(ac.hdg_deg() + 180.0));
        t.radar_age = 0.0;
        tr.list.push(t);
        tr.acm = Acm::Bore;
        tr.update(&ac, 0.1);
        println!("{:?}", tr.events);
        assert!(tr.lock == Some(1) && tr.acm == Acm::Off);
    }

    /// RWR : un hostile qui nous a dans son cône avant à 20 NM nous accroche et vient vers nous.
    #[test]
    fn hostile_radar_spikes_rwr() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let mut t = tgt(&ac, "SU27", 20.0, 30.0, 28_000.0, wrap360(ac.hdg_deg() + 30.0 + 180.0 + 20.0));
        t.hostile = true;
        tr.list.push(t);
        tr.update(&ac, 0.1);
        let cues = tr.threat_cues(&ac);
        println!("{:?}", tr.events);
        assert!(cues.len() == 1 && cues[0].state == 3);
        for _ in 0..100 {
            tr.update(&ac, 0.1);
        }
        let (_, b) = dist_brg(tr.list[0].lat, tr.list[0].lon, ac.lat, ac.lon);
        assert!(wrap180(b - tr.list[0].hdg).abs() < 10.0, "poursuite vers nous");
    }

    /// Interception : point de collision et temps cohérents ; infos défilantes non vides.
    #[test]
    fn intercept_and_ticker() {
        let ac = own();
        let mut t = tgt(&ac, "B77W", 30.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        t.vel_ok = true;
        let (la, lo, _, tt) = intercept(&ac, &t).expect("interception");
        let closing = ac.tas + t.tas;
        println!("TTI {tt:.0} s (attendu {:.0})", 30.0 * NM / closing);
        assert!((tt - 30.0 * NM / closing).abs() < 10.0);
        assert!(dist_brg(ac.lat, ac.lon, la, lo).0 > 0.0);
        assert!(fusion(&t).0 <= 15);
    }

    /// Formation POLICE : jonction depuis 5 NM derrière un A320 au FL300, poste tenu à quelques
    /// mètres, y compris pendant un virage du leader ; identification visuelle faite.
    #[test]
    fn formation_police_join_and_hold() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 30_000.0 * FT;
        ac.tas = 240.0;
        ac.set_turbines(TurbState::Running, 0.7);
        ac.throttle = 0.7;
        ac.gcas_on = false;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.ap.alt_tgt_ft = 30_000.0;
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let mut t = tgt(&ac, "A320", 5.0, 0.0, 30_500.0, ac.hdg_deg());
        (t.mil, t.iff, t.squawk, t.tas, t.tr_tas, t.radar_age, t.call, t.adsb_out) = (false, Iff::Neutre, 4521, 230.0, 230.0, 0.0, "AFR123".into(), true);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok());
        assert!(tr.form_on(FormPos::Police).is_ok());
        let dt = 1.0 / 60.0;
        let mut t_pos = None;
        let mut worst_turn: f64 = 0.0;
        let mut tt = 0.0;
        while tt < 420.0 {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            if ac.crashed.is_some() || tr.form.is_none() {
                break;
            }
            let f = tr.form.as_ref().unwrap();
            if t_pos.is_none() && f.phase == 2 {
                t_pos = Some(tt);
            }
            // Virage du leader de 60° après la jonction
            if t_pos.is_some_and(|p| tt > p + 30.0) && tr.list[0].hdg_tgt == tr.list[0].hdg && tt < 400.0 && worst_turn == 0.0 {
                tr.list[0].hdg_tgt = wrap360(tr.list[0].hdg + 60.0);
                tr.list[0].turn_t = 1e9;
                worst_turn = 1e-9;
            }
            if worst_turn > 0.0 {
                let e = f.err;
                worst_turn = worst_turn.max(e.0.hypot(e.1).hypot(e.2));
            }
        }
        let f = tr.form.as_ref().expect("formation tenue");
        let e = f.err;
        println!("jonction en {:?} s ; pire ecart en virage {worst_turn:.0} m ; final AV {:+.0} LAT {:+.0} VERT {:+.0} m ; {:?}", t_pos.map(|x| x.round()), e.0, e.1, e.2, tr.events);
        assert!(ac.crashed.is_none());
        assert!(t_pos.is_some_and(|x| x < 300.0), "jonction trop lente");
        assert!(e.0.hypot(e.1).hypot(e.2) < 40.0, "poste non tenu");
        assert!(worst_turn < 250.0);
        assert!(tr.list[0].vid);
    }

    /// Formation POLICE à basse vitesse (270 kt, proche de notre vitesse minimale) en turbulence modérée : poste tenu sans
    /// dégagement intempestif.
    #[test]
    fn formation_low_speed_turbulence() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 6_000.0 * FT;
        ac.tas = 150.0;
        ac.set_turbines(TurbState::Running, 0.5);
        ac.throttle = 0.5;
        ac.gcas_on = false;
        ac.turb = 0.45;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.ap.alt_tgt_ft = 6_000.0;
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let mut t = tgt(&ac, "A320", 1.0, 0.0, 6_500.0, ac.hdg_deg());
        (t.mil, t.iff, t.squawk, t.tas, t.tr_tas, t.radar_age, t.adsb_out) = (false, Iff::Neutre, 4521, 140.0, 140.0, 0.0, true);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok());
        assert!(tr.form_on(FormPos::Police).is_ok());
        let dt = 1.0 / 60.0;
        let (mut tt, mut worst, mut in_pos) = (0.0, 0.0f64, false);
        let mut min_sep = f64::MAX;
        while tt < 240.0 {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            let Some(f) = tr.form.as_ref() else { break };
            in_pos |= f.phase == 2;
            if in_pos {
                worst = worst.max(f.err.0.hypot(f.err.1).hypot(f.err.2));
            }
            let l = &tr.list[0];
            let (d, _) = dist_brg(ac.lat, ac.lon, l.lat, l.lon);
            min_sep = min_sep.min(d.hypot(l.alt - ac.alt));
        }
        println!("basse vitesse + turbulence : formation {} ; en poste {in_pos} ; pire ecart {worst:.0} m ; separation min {min_sep:.0} m ; {:?}", tr.form.is_some(), tr.events);
        assert!(tr.form.is_some() && in_pos && ac.crashed.is_none());
        assert!(worst < 60.0 && min_sep > 45.0);
        // Leader trop lent pour nous (160 kt) : signalé
        tr.list[0].tas = 82.0;
        for _ in 0..120 {
            tr.update(&ac, 0.1);
            ac.ap.form = tr.formation_step(&ac, 0.1);
        }
        assert!(tr.form.as_ref().is_some_and(|f| f.slow));
    }

    /// Lock sur un contact sans piste radar (ADS-B seul) : l'antenne pointée accroche s'il est
    /// détectable ; hors antenne, échec motivé. Le lock ne donne pas le type (IFF seulement).
    #[test]
    fn lock_any_contact_iff_only() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let mut a = tgt(&ac, "A320", 25.0, 10.0, 31_000.0, wrap360(ac.hdg_deg() + 180.0));
        (a.mil, a.iff, a.squawk, a.adsb_out, a.call) = (false, Iff::Neutre, 2211, true, "AFR77".into());
        let mut b = tgt(&ac, "B738", 25.0, 120.0, 31_000.0, 0.0);
        (b.id, b.mil, b.iff, b.squawk, b.adsb_out) = (2, false, Iff::Neutre, 3311, true);
        tr.list.push(a);
        tr.list.push(b);
        tr.update(&ac, 0.1);
        tr.list[0].radar_age = 1e9;
        let r = tr.try_lock(1);
        println!("contact ADS-B devant : {r:?}");
        assert!(r.is_ok());
        let r2 = tr.try_lock(2);
        println!("contact ADS-B a 120 deg : {r2:?}");
        assert!(r2.is_err_and(|e| e.contains("ANTENNE")));
        tr.lock = Some(1);
        for _ in 0..30 {
            tr.update(&ac, 0.1);
        }
        let v = Traffic::view(&tr.list[0]);
        println!("apres IFF : {} {} {}", v.call, v.iff.label(), v.icao);
        assert!(v.iff == Iff::Neutre && v.icao == "----" && !tr.list[0].type_known);
    }

    /// Photo EO/IR : A320 non identifiable à 30 NM, identifié à 5 NM, immatriculation à 1 NM.
    #[test]
    fn eo_photo_thresholds() {
        let ac = own();
        for (nm, ident, reg) in [(30.0, false, false), (5.0, true, false), (1.0, true, true)] {
            let mut tr = Traffic::new();
            tr.next_id = 100;
            tr.auto_spawn = false;
            tr.false_alarms = false;
            let mut t = tgt(&ac, "A320", nm, 0.0, 30_000.0, ac.hdg_deg());
            (t.mil, t.iff, t.radar_age) = (false, Iff::Neutre, 0.0);
            tr.list.push(t);
            tr.lock = Some(1);
            let r = tr.photo(&ac);
            println!("{nm} NM : {r:?}");
            assert!(r.is_ok());
            assert_eq!(tr.list[0].type_known, ident);
            assert_eq!(tr.list[0].ident_call, reg);
        }
    }

    /// Hostile qui nous accroche à 15 NM, nous dans son nez : tir d'un R-77.
    #[test]
    fn hostile_fires_radar_missile() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let mut t = tgt(&ac, "SU27", 15.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (t.hostile, t.aam) = (true, (4, 2));
        tr.list.push(t);
        for _ in 0..20 {
            tr.update(&ac, 0.1);
        }
        println!("{:?}", tr.launches);
        assert!(tr.launches.iter().any(|l| !l.ir && l.name.starts_with("R-77")));
        assert_eq!(tr.list[0].aam.0, 3);
        let adv = escape_advice(&ac, tr.list[0].lat, tr.list[0].lon, Some((false, 20.0)));
        println!("{adv}");
        assert!(adv.contains("NOTCH"));
    }

    /// Rejointe depuis 12 NM devant le leader et décalé : le poste est rejoint sans passage
    /// dangereux.
    #[test]
    fn rejoin_from_ahead() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 25_000.0 * FT;
        ac.tas = 250.0;
        ac.set_turbines(TurbState::Running, 0.7);
        ac.throttle = 0.7;
        ac.gcas_on = false;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        // Leader 12 NM derrière nous et 3 NM à droite, même cap, 4000 ft plus haut
        let (la, lo) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + 166.0), 12.4 * NM);
        let mut t = tgt(&ac, "B738", 1.0, 0.0, 29_000.0, ac.hdg_deg());
        (t.lat, t.lon, t.tr_lat, t.tr_lon) = (la, lo, la, lo);
        (t.mil, t.iff, t.tas, t.tr_tas, t.radar_age, t.adsb_out, t.squawk) = (false, Iff::Neutre, 230.0, 230.0, 0.0, true, 1200);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        tr.lock = Some(1);
        assert!(tr.form_on(FormPos::Police).is_ok());
        let dt = 1.0 / 60.0;
        let (mut tt, mut join, mut min_sep) = (0.0, None, f64::MAX);
        while tt < 900.0 && join.is_none() {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            let l = &tr.list[0];
            min_sep = min_sep.min(dist_brg(ac.lat, ac.lon, l.lat, l.lon).0.hypot(l.alt - ac.alt));
            if tr.form.as_ref().is_some_and(|f| f.phase == 2) {
                join = Some(tt);
            }
            if tr.form.is_none() || ac.crashed.is_some() {
                break;
            }
        }
        println!("rejointe depuis l'avant : en poste apres {join:?} s, separation min {min_sep:.0} m, {:?}", tr.events);
        assert!(join.is_some_and(|t| t < 600.0) && min_sep > 45.0);
    }

    fn quiet() -> Traffic {
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        tr
    }

    /// NCTR : Flanker de face à 20 NM sous STT, identifié en 3 s ; il devient HOSTILE.
    #[test]
    fn nctr_identifies_flanker() {
        let ac = own();
        let mut tr = quiet();
        let mut t = tgt(&ac, "SU27", 20.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (t.hostile, t.radar_age, t.aam) = (true, 0.0, (0, 0));
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok());
        for _ in 0..40 {
            tr.update(&ac, 0.1);
        }
        println!("{:?}", tr.events);
        assert_eq!(tr.list[0].nctr, Some("FLANKER (AL-31F)"));
        assert_eq!(tr.list[0].ident, Iff::Hostile);
        assert!(Traffic::view(&tr.list[0]).icao == "SU27");
    }

    /// ESM, radar silencieux : le radar du Flanker est entendu à 70 NM (au-delà de toute
    /// détection) ; géolocalisé après un zigzag ; piste ESM affichée sans émettre.
    #[test]
    fn esm_passive_geolocation() {
        let mut ac = own();
        let mut tr = quiet();
        tr.radar_on = false;
        let mut t = tgt(&ac, "SU27", 70.0, 10.0, 30_000.0, wrap360(ac.hdg_deg() + 190.0));
        (t.hostile, t.tas, t.aam) = (true, 200.0, (0, 0));
        tr.list.push(t);
        let step = |ac: &mut Aircraft, tr: &mut Traffic, secs: f64, rate: f64| {
            let mut tt = 0.0;
            while tt < secs {
                ac.psi = (ac.hdg_deg() + rate * 0.1).to_radians();
                (ac.lat, ac.lon) = destination(ac.lat, ac.lon, ac.hdg_deg(), 250.0 * 0.1);
                tr.update(ac, 0.1);
                tt += 0.1;
            }
        };
        step(&mut ac, &mut tr, 5.0, 0.0);
        assert!(tr.list[0].esm && tr.list[0].radar_age > 1e8, "entendu sans radar");
        assert_eq!(tr.list[0].ident, Iff::Hostile);
        step(&mut ac, &mut tr, 30.0, 0.0);
        step(&mut ac, &mut tr, 15.0, 3.0);
        step(&mut ac, &mut tr, 25.0, 0.0);
        step(&mut ac, &mut tr, 15.0, -3.0);
        step(&mut ac, &mut tr, 20.0, 0.0);
        let t = &tr.list[0];
        let fix = t.esm_fix.expect("geolocalisation ESM");
        let err = dist_brg(fix.0, fix.1, t.lat, t.lon).0;
        println!("ESM : fix a {:.1} NM de la verite (sigma {:.1} NM), piste connue {}", err / NM, fix.2 / NM, Traffic::known(t));
        assert!(err < 15.0 * NM && Traffic::known(t));
    }

    /// Brouillage : le Flanker à 15 NM qui nous accroche ne nous accroche plus brouillé
    /// (burn-through 8 NM) ; LPI : notre STT à 22 NM ne le fait pas manœuvrer.
    #[test]
    fn jamming_and_lpi() {
        let ac = own();
        for (jam, want) in [(false, 3), (true, 1)] {
            let mut tr = quiet();
            tr.jam = jam;
            let mut t = tgt(&ac, "SU27", 15.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
            (t.hostile, t.aam) = (true, (0, 0));
            tr.list.push(t);
            tr.update(&ac, 0.1);
            println!("brouillage {jam} : menace {}", tr.list[0].threat);
            assert_eq!(tr.list[0].threat, want);
        }
        for (lpi, evades) in [(false, true), (true, false)] {
            let mut tr = quiet();
            tr.lpi = lpi;
            let mut t = tgt(&ac, "SU27", 22.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
            (t.hostile, t.aam, t.radar_age) = (true, (0, 0), 0.0);
            tr.list.push(t);
            tr.update(&ac, 0.1);
            assert!(tr.try_lock(1).is_ok());
            tr.update(&ac, 0.1);
            println!("LPI {lpi} : esquive {}", tr.list[0].evade_t > 0.0);
            assert_eq!(tr.list[0].evade_t > 0.0, evades);
        }
    }

    /// RAID : deux Flanker à 250 m l'un de l'autre à 30 NM ne font qu'un écho ; RAID sur le
    /// lock les sépare. DAS : un avion derrière nous à 10 NM est vu en infrarouge.
    #[test]
    fn raid_and_das() {
        let ac = own();
        let mut tr = quiet();
        let a = tgt(&ac, "SU27", 30.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        let mut b = tgt(&ac, "SU27", 30.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        b.id = 2;
        (b.lat, b.lon) = destination(a.lat, a.lon, wrap360(ac.hdg_deg() + 90.0), 250.0);
        let mut c = tgt(&ac, "F16", 10.0, 170.0, 30_000.0, ac.hdg_deg());
        c.id = 3;
        for t in [a, b, c] {
            let mut t = t;
            (t.hostile, t.aam) = (t.icao == "SU27", (0, 0));
            tr.list.push(t);
        }
        for _ in 0..60 {
            tr.update(&ac, 0.1);
        }
        println!("sans RAID : 2e contact fusionne {} age {:.0}", tr.list[1].merged, tr.list[1].radar_age);
        assert!(tr.list[1].merged && tr.list[1].radar_age > 5.0);
        assert!(tr.try_lock(1).is_ok());
        tr.raid = true;
        for _ in 0..60 {
            tr.update(&ac, 0.1);
        }
        println!("RAID : fusionne {} age {:.1} ; {:?}", tr.list[1].merged, tr.list[1].radar_age, tr.events);
        assert!(!tr.list[1].merged && tr.list[1].radar_age < FRESH_S);
        assert!(tr.list[2].das && tr.list[2].radar_age > 1e8, "DAS voit derriere");
    }

    /// Police du ciel : QRA, contact, IFF sans réponse (transpondeur coupé), formation, photo,
    /// appel 121.5, signal, déroutement, posé et rapport ; un renegade refuse.
    #[test]
    fn qra_full_procedure() {
        let ac0 = own();
        for rogue in [false, true] {
            let mut ac = ac0.clone();
            let mut tr = quiet();
            let msg = tr.qra(&ac).unwrap();
            println!("{msg}");
            let id = tr.mission.as_ref().unwrap().target;
            {
                let t = tr.list.iter_mut().find(|t| t.id == id).unwrap();
                (t.nordo, t.rogue, t.squawk) = (true, rogue, 0);
                // Placement : nous à 0.4 NM derrière lui, même cap (après la rejointe)
                let (la, lo) = destination(t.lat, t.lon, wrap360(t.hdg + 180.0), 0.4 * NM);
                (ac.lat, ac.lon, ac.alt, ac.psi) = (la, lo, t.alt, t.hdg.to_radians());
            }
            for _ in 0..30 {
                tr.update(&ac, 0.1);
            }
            assert!(tr.try_lock(id).is_ok());
            for _ in 0..30 {
                tr.update(&ac, 0.1);
            }
            let t = tr.list.iter().find(|t| t.id == id).unwrap();
            println!("IFF {} ; VID {}", t.ident.label(), t.vid);
            assert_eq!(t.ident, Iff::Inconnu, "transpondeur coupe : pas de reponse");
            assert!(tr.photo(&ac).is_ok());
            let call = tr.radio_call(&ac).unwrap();
            println!("{call}");
            assert!(call.contains("AUCUNE REPONSE"));
            tr.form = Some(Formation { lead: id, pos: FormPos::Police, phase: 2, err: (0.0, 0.0, 0.0), rock_t: 0.0, lead_f: None, lead_w: 0.0, ec_dot: 0.0, slow: false, rejoin: None, weave: 1.0, mode: "", floor_warned: false, joined: false, ei: (0.0, 0.0) });
            tr.signal().unwrap();
            for _ in 0..70 {
                tr.formation_step(&ac, 0.1);
                tr.update(&ac, 0.1);
            }
            let r = tr.divert(None);
            println!("deroutement : {r:?}");
            if rogue {
                assert!(r.is_err());
                assert!(tr.events.iter().any(|e| e.contains("NON COOPERATIF")));
                continue;
            }
            assert!(r.is_ok());
            tr.form = None;
            let mut tt = 0.0;
            while tt < 4.0 * 3600.0 && tr.mission.as_ref().unwrap().outcome.is_none() {
                tr.update(&ac, 1.0);
                tt += 1.0;
            }
            let rep = tr.report().unwrap();
            println!("pose apres {:.0} min ; {rep}", tt / 60.0);
            assert!(tr.mission.as_ref().unwrap().outcome.as_deref().is_some_and(|o| o.starts_with("POSE A")));
            assert!(tr.mission.as_ref().unwrap().steps.iter().filter(|x| **x).count() >= 6);
        }
    }

    /// Vol 12-10 : poste police sur un Citation à FL335 / 390 kt (proche de notre vitesse mini à
    /// cette altitude) : le poste doit être tenu (EN POSITION) et le SIGNAL accepté.
    #[test]
    fn police_station_citation_high() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 33_500.0 * FT;
        ac.tas = 205.0;
        ac.set_turbines(TurbState::Running, 0.6);
        ac.throttle = 0.6;
        ac.gcas_on = false;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        let ac0 = ac.clone();
        for (dv, wx) in [(8.0, 0.0), (8.0, 25.0), (30.0, 40.0), (8.0, -40.0)] {
        let mut ac = ac0.clone();
        ac.wind = (wx, 10.0);
        let vl = ac.v_min_maneuver() + dv * KT;
        let mut tr = quiet();
        let mut t = tgt(&ac, "C56X", 1.0, 0.0, 33_500.0, ac.hdg_deg());
        (t.mil, t.iff, t.tas, t.tr_tas, t.radar_age, t.squawk) = (false, Iff::Neutre, vl, vl, 0.0, 1200);
        println!("=== leader vmin + {dv} kt, vent {wx} m/s");
        tr.list.push(t);
        tr.update(&ac, 0.1);
        tr.lock = Some(1);
        tr.form_on(FormPos::Police).unwrap();
        let dt = 1.0 / 30.0;
        let mut tt = 0.0;
        let mut in_pos = 0.0;
        while tt < 600.0 {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            let f = tr.form.as_ref().expect("formation perdue");
            if tt > 300.0 && f.phase == 2 {
                in_pos += dt;
            }
            if (tt % 100.0) < dt {
                println!("t {tt:.0} phase {} err {:.0}/{:.0}/{:.0} mode {} tas {:.0} vmin {:.0} alpha {:.1}", f.phase, f.err.0, f.err.1, f.err.2, f.mode, ac.tas / KT, ac.v_min_maneuver() / KT, ac.d.alpha);
            }
        }
        println!("{:?}", tr.events);
        assert!(in_pos > 250.0, "en position {in_pos:.0} s / 300");
        assert!(tr.signal().is_ok());
        }
    }

    /// Escorte d'un leader lent (A320 à 160 kt, sous notre vitesse minimale) : S-turns derrière
    /// lui sans jamais le perdre (< 3 NM), puis orbite au-dessus du terrain en finale.
    #[test]
    fn slow_leader_sturns_and_orbit() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 8_000.0 * FT;
        ac.tas = 150.0;
        ac.set_turbines(TurbState::Running, 0.6);
        ac.throttle = 0.6;
        ac.gcas_on = false;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        let mut tr = quiet();
        let mut t = tgt(&ac, "A320", 1.0, 0.0, 8_000.0, ac.hdg_deg());
        (t.mil, t.iff, t.tas, t.tr_tas, t.radar_age, t.squawk) = (false, Iff::Neutre, 82.0, 82.0, 0.0, 1200);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        tr.lock = Some(1);
        tr.form_on(FormPos::Police).unwrap();
        let dt = 1.0 / 30.0;
        let (mut tt, mut max_sep, mut min_v, mut turns) = (0.0, 0.0f64, f64::MAX, 0);
        let mut last_side = 0.0;
        while tt < 300.0 {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            let l = &tr.list[0];
            if tt > 60.0 {
                max_sep = max_sep.max(dist_brg(ac.lat, ac.lon, l.lat, l.lon).0 / NM);
                min_v = min_v.min(ac.tas);
            }
            let Some(f) = tr.form.as_ref() else {
                panic!("formation perdue a {tt:.0} s : {:?}", tr.events);
            };
            if f.weave != last_side {
                turns += 1;
                last_side = f.weave;
            }
        }
        let f = tr.form.as_ref().unwrap();
        println!("S-turns : mode {} ; {turns} inversions ; separation max {max_sep:.1} NM ; V min {:.0} kt (vmin {:.0})", f.mode, min_v / KT, ac.v_min_maneuver() / KT);
        assert!(f.mode.starts_with("S-TURNS") && turns >= 2 && max_sep < 3.0 && ac.crashed.is_none());
        assert!(min_v > ac.v_min_maneuver() - 5.0);
        // Finale : terrain à 8 NM devant le leader -> orbite
        let l = &tr.list[0];
        let (ala, alo) = destination(l.lat, l.lon, l.hdg, 8.0 * NM);
        tr.list[0].divert = Some((ala, alo, 0.0, "TEST"));
        for _ in 0..(120 * 30) {
            tr.update(&ac, dt);
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            if tr.form.is_none() {
                break;
            }
        }
        let d = dist_brg(ac.lat, ac.lon, ala, alo).0 / NM;
        println!("finale : mode {:?}, a {d:.1} NM du terrain ; {:?}", tr.form.as_ref().map(|f| f.mode), tr.events.last());
        assert!(tr.form.as_ref().map_or(true, |f| f.mode.starts_with("ORBITE")) && d < 6.0);
    }

    /// Non coopératif : la semonce le fait obtempérer ou confirme le renegade ; pistage puis
    /// relève au bout de 10 min.
    #[test]
    fn renegade_semonce_and_shadow() {
        let ac = own();
        let (mut complied, mut renegade) = (false, false);
        for seed in 0..30u64 {
            let mut tr = quiet();
            tr.rng ^= seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            tr.qra(&ac).unwrap();
            let id = tr.mission.as_ref().unwrap().target;
            let t = tr.list.iter_mut().find(|t| t.id == id).unwrap();
            (t.rogue, t.nordo) = (true, true);
            let r = tr.semonce().unwrap();
            if tr.list.iter().find(|t| t.id == id).unwrap().follow {
                complied = true;
                assert!(r.contains("NOUS VOUS SUIVONS"));
            } else {
                assert!(tr.mission.as_ref().unwrap().renegade);
                if !renegade {
                    renegade = true;
                    // Pistage : rapports CDC puis relève à 10 min
                    tr.shadow().unwrap();
                    let mut tt = 0.0;
                    while tt < 700.0 && tr.mission.as_ref().unwrap().outcome.is_none() {
                        tr.update(&ac, 1.0);
                        tt += 1.0;
                    }
                    let reps = tr.events.iter().filter(|e| e.contains("PISTAGE")).count();
                    let rep = tr.report().unwrap();
                    println!("pistage : {reps} rapports, issue {:?} ; {rep}", tr.mission.as_ref().unwrap().outcome);
                    assert!(reps >= 9 && tr.mission.as_ref().unwrap().outcome.as_deref().is_some_and(|o| o.starts_with("RENEGADE")));
                }
            }
            if complied && renegade {
                break;
            }
        }
        assert!(complied && renegade);
    }

    /// Police sur un Flanker : en formation, pistage discret (pas d'accrochage perçu) — il ne
    /// fuit pas ; un avion transpondeur coupé n'est pas identifié par l'AWACS.
    #[test]
    fn police_no_flee_and_awacs_id() {
        let ac = own();
        let mut tr = quiet();
        let mut t = tgt(&ac, "SU27", 6.0, 0.0, 30_000.0, ac.hdg_deg());
        (t.hostile, t.aam, t.radar_age) = (true, (0, 0), 0.0);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok());
        tr.form_on(FormPos::Police).unwrap();
        for _ in 0..100 {
            tr.update(&ac, 0.1);
            tr.formation_step(&ac, 0.1);
        }
        println!("Flanker en formation : esquive {} ; {:?}", tr.list[0].evade_t > 0.0, tr.events);
        assert!(tr.list[0].evade_t <= 0.0 && !tr.events.iter().any(|e| e.contains("PAILLETTES")));
        // AWACS + avion sans transpondeur
        let mut tr = quiet();
        let mut aw = tgt(&ac, "E3TF", 60.0, 90.0, 30_000.0, 0.0);
        (aw.id, aw.mil, aw.iff, aw.l16) = (2, true, Iff::Ami, true);
        let mut c = tgt(&ac, "B789", 70.0, 0.0, 33_000.0, 0.0);
        (c.mil, c.iff, c.squawk, c.adsb_out) = (false, Iff::Neutre, 0, false);
        tr.list.push(c);
        tr.list.push(aw);
        for _ in 0..30 {
            tr.update(&ac, 0.1);
        }
        let v = Traffic::view(&tr.list[0]);
        println!("piste AWACS sans transpondeur : {} {} {}", v.call, v.icao, v.iff.label());
        assert!(tr.list[0].dl && !tr.list[0].type_known && !tr.list[0].ident_call);
    }

    /// Bandit verrouillé : question ; INTERCEPTER donne un cap de collision et une altitude de
    /// sûreté (bandit + 1000 ft au-dessus de la MSA) ; fin de l'interception à 3 NM ; sans
    /// réponse en 20 s, cap conservé.
    #[test]
    fn bandit_prompt_intercept() {
        let ac = own();
        let mut tr = quiet();
        let mut t = tgt(&ac, "SU27", 30.0, 40.0, 26_000.0, wrap360(ac.hdg_deg() + 90.0));
        (t.hostile, t.aam, t.radar_age) = (true, (0, 0), 0.0);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok());
        for _ in 0..30 {
            tr.update(&ac, 0.1);
        }
        assert!(tr.prompt.is_some_and(|p| p.0 == 1), "question posee");
        let m = tr.accept_intercept(&ac).unwrap();
        println!("{m}");
        let (h, alt) = tr.intercept_step(&ac).unwrap();
        let brg = Traffic::rel(&ac, &tr.list[0]).brg;
        println!("cap {h:.0} (relevement {brg:.0}), altitude {alt:.0} ft");
        assert!(alt >= 27_000.0 && wrap180(h - brg).abs() < 60.0);
        // Contact : à moins de 3 NM l'interception se termine
        let (la, lo) = destination(ac.lat, ac.lon, brg, 28.0 * NM);
        let mut ac2 = ac.clone();
        (ac2.lat, ac2.lon) = (la, lo);
        assert!(tr.intercept_step(&ac2).is_none() && tr.intercept.is_none());
        assert!(tr.events.iter().any(|e| e.contains("CONTACT 3 NM")));
        // Pas de nouvelle question pour le même bandit ; un autre sans réponse -> cap gardé à 20 s
        tr.update(&ac, 0.1);
        assert!(tr.prompt.is_none());
        let mut u = tgt(&ac, "SU27", 25.0, -20.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (u.id, u.hostile, u.aam, u.radar_age) = (2, true, (0, 0), 0.0);
        tr.list.push(u);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(2).is_ok());
        for _ in 0..240 {
            tr.update(&ac, 0.1);
        }
        assert!(tr.prompt.is_none() && tr.events.iter().any(|e| e.contains("SANS REPONSE") && e.contains("CAP ACTUEL")));
    }

    /// En formation, le lock peut aller sur un autre avion (bandit qui tire) : le leader reste
    /// pisté par un faisceau dédié, même hors du volume de balayage.
    #[test]
    fn formation_keeps_leader_despite_clicks() {
        let ac = own();
        let mut tr = quiet();
        let mut lead = tgt(&ac, "B789", 40.0, 55.0, 32_000.0, wrap360(ac.hdg_deg() + 150.0));
        (lead.mil, lead.iff, lead.radar_age, lead.squawk) = (false, Iff::Neutre, 0.0, 0);
        let mut other = tgt(&ac, "SU27", 30.0, -10.0, 30_000.0, ac.hdg_deg());
        (other.id, other.hostile, other.aam, other.radar_age) = (2, true, (0, 0), 0.0);
        tr.list.push(lead);
        tr.list.push(other);
        tr.update(&ac, 0.1);
        tr.lock = Some(1);
        tr.form_on(FormPos::Police).unwrap();
        // Clic sur le Flanker : le lock change, la formation garde son leader (faisceau dédié)
        CLICK.with(|c| c.set(Some(2)));
        let r = tr.take_click().unwrap();
        println!("clic : {r:?}");
        assert!(r.is_ok() && tr.lock == Some(2));
        for _ in 0..200 {
            tr.update(&ac, 0.1);
            tr.formation_step(&ac, 0.1);
        }
        println!("leader : age radar {:.1} s, formation {}", tr.list[0].radar_age, tr.form.is_some());
        assert!(tr.form.is_some() && tr.list[0].radar_age < FRESH_S);
    }

    /// QRA de bout en bout : cible à 60 NM croisant à 480 kt au FL330 ; interception (cap de
    /// collision, vitesse d'interception, altitude de sûreté) puis formation police automatique
    /// au contact : en poste en moins de 12 min.
    #[test]
    fn long_range_intercept_to_police() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 25_000.0 * FT;
        ac.tas = 250.0;
        ac.set_turbines(TurbState::Running, 0.8);
        ac.throttle = 0.8;
        ac.gcas_on = false;
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.max_perf = true;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.ap.alt_tgt_ft = 25_000.0;
        let mut tr = quiet();
        let mut t = tgt(&ac, "B789", 60.0, 30.0, 33_000.0, wrap360(ac.hdg_deg() + 120.0));
        (t.mil, t.iff, t.squawk, t.tas, t.tr_tas, t.radar_age) = (false, Iff::Inconnu, 0, 247.0, 247.0, 0.0);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        tr.try_lock(1).unwrap();
        tr.accept_intercept(&ac).unwrap();
        ac.ap.mach_tgt = tr.intercept_mach(&ac).unwrap().min(2.2);
        let dt = 1.0 / 30.0;
        let (mut tt, mut joined_at, mut contact_at) = (0.0, None, None);
        while tt < 900.0 && joined_at.is_none() {
            tr.update(&ac, dt);
            if tr.intercept.is_some() {
                if let Some((h, alt)) = tr.intercept_step(&ac) {
                    ac.ap.hdg_tgt = h;
                    ac.ap.alt_tgt_ft = alt;
                    ac.ap.mach_tgt = tr.intercept_mach(&ac).unwrap_or(1.2).min(2.2);
                }
            }
            if std::mem::take(&mut tr.join_req) {
                contact_at = Some(tt);
                tr.form_on(FormPos::Police).unwrap();
            }
            ac.ap.form = tr.formation_step(&ac, dt);
            ac.step(dt, 0.0, 0.0);
            tt += dt;
            if tr.form.as_ref().is_some_and(|f| f.phase == 2) {
                joined_at = Some(tt);
            }
            if ac.crashed.is_some() {
                break;
            }
        }
        println!("contact 3 NM a {:?} s, en poste a {:?} s ; Mach max visé {:.2} ; {:?}", contact_at.map(|x| x.round()), joined_at.map(|x| x.round()), ac.ap.mach_tgt, tr.events.iter().filter(|e| e.contains("INTERCEPTION") || e.contains("FORMATION")).collect::<Vec<_>>());
        assert!(ac.crashed.is_none() && joined_at.is_some_and(|t| t < 720.0));
    }

    /// Interception et formation refusées en hypersonique (désamorçage du scramjet évité).
    #[test]
    fn no_intercept_hypersonic() {
        let mut ac = own();
        ac.tas = 5.0 * crate::atmosphere::isa(ac.alt).a;
        ac.d.mach = 5.0;
        let mut tr = quiet();
        let mut t = tgt(&ac, "SU27", 30.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (t.hostile, t.aam, t.radar_age) = (true, (0, 0), 0.0);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        tr.lock = Some(1);
        let r = tr.accept_intercept(&ac);
        println!("{r:?}");
        assert!(r.is_err_and(|e| e.contains("DESCENTE")));
        assert!(tr.form_on(FormPos::Police).is_err());
    }

    /// AWACS MAGIC : menace dans nos 6 h annoncée ; commit proposé sur un bandit hors de portée
    /// radar (derrière) ; accepté : cible assignée par Link 16 et interception ; refusé : pas de
    /// nouvelle proposition.
    #[test]
    fn awacs_threat_commit_and_l16_lock() {
        let ac = own();
        let mut tr = quiet();
        tr.awacs_on = true;
        let mut a = tgt(&ac, "SU27", 15.0, 175.0, 30_000.0, ac.hdg_deg());
        (a.hostile, a.aam) = (true, (0, 0));
        let mut b = tgt(&ac, "SU27", 45.0, 120.0, 28_000.0, 0.0);
        (b.id, b.hostile, b.aam) = (2, true, (0, 0));
        tr.list.push(a);
        tr.list.push(b);
        for _ in 0..20 {
            tr.update(&ac, 0.1);
        }
        println!("{:?}", tr.events);
        assert!(tr.events.iter().any(|e| e.contains("THREAT") && e.contains("6H")));
        assert!(tr.events.iter().any(|e| e.contains("PICTURE")));
        assert!(tr.prompt.is_some() && tr.prompt_awacs);
        let pid = tr.prompt.unwrap().0;
        let r = tr.accept_intercept(&ac).unwrap();
        println!("{r}");
        assert!(r.contains("LINK 16") && tr.dl_lock && tr.lock == Some(pid) && tr.intercept == Some(pid));
        // Refus d'une proposition : pas reproposée
        let mut tr2 = quiet();
        tr2.awacs_on = true;
        let mut c = tgt(&ac, "SU27", 40.0, 0.0, 30_000.0, ac.hdg_deg());
        (c.hostile, c.aam) = (true, (0, 0));
        tr2.list.push(c);
        tr2.update(&ac, 0.1);
        assert!(tr2.prompt.is_some());
        let m = tr2.decline_intercept();
        assert!(m.contains("PAS DE COMMIT"));
        for _ in 0..50 {
            tr2.update(&ac, 0.1);
        }
        assert!(tr2.prompt.is_none());
    }

    /// Vol 12-21 : lock STT sur une cible MAGIC qui sort de l'antenne -> repli sur la piste Link 16
    /// (pas de perte) ; cible gardée à 150 NM toujours suivie.
    #[test]
    fn magic_lock_survives_gimbal_and_range() {
        let ac = own();
        let mut tr = quiet();
        tr.awacs_on = true;
        let mut a = tgt(&ac, "SU27", 20.0, 0.0, 30_000.0, ac.hdg_deg());
        (a.hostile, a.aam) = (true, (0, 0));
        tr.list.push(a);
        for _ in 0..10 {
            tr.update(&ac, 0.1);
        }
        tr.prompt = None;
        tr.try_lock(1).unwrap();
        assert!(!tr.dl_lock);
        // La cible passe dans nos 6 h (hors portée EOTS)
        let (la, lo) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + 180.0), 30.0 * NM);
        (tr.list[0].lat, tr.list[0].lon) = (la, lo);
        for _ in 0..60 {
            tr.update(&ac, 0.1);
        }
        println!("{:?}", tr.events);
        assert!(tr.lock == Some(1) && tr.dl_lock, "lock {:?}", tr.lock);
        assert!(tr.events.iter().any(|e| e.contains("PISTE LINK 16 MAGIC CONSERVEE")));
        // Très loin (150 NM) : toujours dans la liste et suivie par MAGIC
        tr.awacs_tgt = Some(1);
        let (la, lo) = destination(ac.lat, ac.lon, wrap360(ac.hdg_deg() + 180.0), 150.0 * NM);
        (tr.list[0].lat, tr.list[0].lon) = (la, lo);
        for _ in 0..100 {
            tr.update(&ac, 0.1);
        }
        assert!(tr.list.iter().any(|t| t.id == 1 && t.dl) && tr.lock == Some(1), "{:?}", tr.events);
    }

    /// Commit MAGIC en hypersonique : cible gardée en lock Link 16 pendant la descente, puis
    /// interception demandée sous Mach 3.
    #[test]
    fn awacs_hold_during_hypersonic_descent() {
        let mut ac = own();
        ac.d.mach = 6.0;
        let mut tr = quiet();
        tr.awacs_on = true;
        let mut a = tgt(&ac, "SU27", 50.0, 0.0, 30_000.0, 180.0);
        (a.hostile, a.aam) = (true, (0, 0));
        tr.list.push(a);
        tr.update(&ac, 0.1);
        assert!(tr.prompt.is_some() && tr.prompt_awacs, "{:?}", tr.events);
        let r = tr.accept_intercept(&ac).unwrap();
        println!("{r}");
        assert!(tr.hold.is_some() && tr.dl_lock && tr.awacs_tgt.is_some() && tr.intercept.is_none());
        for _ in 0..20 {
            tr.update(&ac, 0.1);
        }
        assert!(tr.lock == tr.hold && !tr.commit_req);
        ac.d.mach = 2.5;
        tr.update(&ac, 0.1);
        println!("{:?}", tr.events.last());
        assert!(tr.commit_req && tr.hold.is_none());
    }

    /// Signal d'interception : après le balancement des ailes, l'avion civil suit nos consignes
    /// (cap donné) ; un hostile ne répond pas.
    #[test]
    fn intercept_signal_escort() {
        let mut ac = own();
        ac.tas = 230.0;
        for hostile in [false, true] {
            let mut tr = Traffic::new();
            tr.next_id = 100;
            tr.auto_spawn = false;
            tr.false_alarms = false;
            let mut t = tgt(&ac, if hostile { "SU27" } else { "A320" }, 0.05, -90.0, 30_000.0, ac.hdg_deg());
            (t.hostile, t.radar_age, t.vel_ok) = (hostile, 0.0, true);
            tr.list.push(t);
            tr.lock = Some(1);
            tr.form = Some(Formation { lead: 1, pos: FormPos::Police, phase: 2, err: (0.0, 0.0, 0.0), rock_t: 0.0, lead_f: None, lead_w: 0.0, ec_dot: 0.0, slow: false, rejoin: None, weave: 1.0, mode: "", floor_warned: false, joined: false, ei: (0.0, 0.0) });
            assert!(tr.signal().is_ok());
            let mut rocked = false;
            for _ in 0..70 {
                let f = tr.formation_step(&ac, 0.1);
                rocked |= f.and_then(|f| f.bank).is_some_and(|b| b.abs() > 0.1);
                tr.update(&ac, 0.1);
            }
            println!("hostile {hostile} : {:?}", tr.events);
            assert!(rocked);
            assert_eq!(tr.list[0].escorted, !hostile);
            if !hostile {
                tr.escort = Some((wrap360(ac.hdg_deg() + 90.0), 25_000.0));
                for _ in 0..600 {
                    tr.update(&ac, 0.1);
                }
                assert!(wrap180(tr.list[0].hdg - wrap360(ac.hdg_deg() + 90.0)).abs() < 2.0);
                assert!(tr.list[0].alt < 29_000.0 * FT);
            }
        }
    }

    /// Poursuite sur brouilleur : verrouillage angle seul au-delà du burn-through, puis STT normal
    /// quand la cible se rapproche.
    #[test]
    fn home_on_jam_then_burn_through() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        // Brouilleur à 60 NM qui fonce vers nous (Mach 0.95 + nous)
        let mut t = tgt(&ac, "SU27", 60.0, 0.0, 30_000.0, wrap360(ac.hdg_deg() + 180.0));
        (t.hostile, t.in_vol, t.tas) = (true, true, 290.0);
        tr.list.push(t);
        run(&mut tr, &ac, 1.0, |_| false);
        assert!(tr.list[0].strobe && tr.list[0].radar_age > 1.0, "strobe, pas de distance");
        let r = tr.try_lock(1);
        println!("HOJ : {r:?}");
        assert!(r.is_ok() && tr.list[0].hoj);
        // La cible esquive (travers) mais reste dans le volume : on la suit en angle
        let tt = run(&mut tr, &ac, 120.0, |t| t.lock.is_none() || !t.list[0].hoj);
        let d = Traffic::rel(&ac, &tr.list[0]).range / NM;
        println!("apres {tt:.0} s : lock {:?}, hoj {}, {d:.0} NM, {:?}", tr.lock, tr.list[0].hoj, tr.events);
        assert!(tr.events.iter().any(|e| e.contains("BURN-THROUGH")) || tr.events.iter().any(|e| e.contains("LOCK PERDU")));
    }

    /// Fausses alarmes : plots isolés, jamais confirmés, disparaissent ; un verrouillage dessus
    /// casse faute de retour ; LOCK auto ne les choisit pas.
    #[test]
    fn false_alarms_never_confirm() {
        let ac = own();
        let mut tr = Traffic::new();
        tr.auto_spawn = false;
        let mut seen = 0;
        let mut tt = 0.0;
        while tt < 120.0 {
            tr.update(&ac, 0.1);
            tt += 0.1;
            seen = seen.max(tr.list.iter().filter(|t| t.false_alarm).count());
            assert!(tr.list.iter().filter(|t| t.false_alarm).all(|t| !Traffic::confirmed(t)));
        }
        println!("fausses alarmes simultanees max {seen}, en cours {}", tr.list.len());
        assert!(seen >= 1);
        assert!(tr.lock_next_r(&ac).is_err(), "pas de LOCK auto sur un plot");
        // Verrouillage forcé sur une fausse alarme fraîche
        let fa = loop {
            tr.update(&ac, 0.1);
            if let Some(t) = tr.list.iter().find(|t| t.false_alarm && t.radar_age < 0.5) {
                break t.id;
            }
        };
        // Le radar pointé ne trouve rien : acquisition refusée tout de suite
        let r = tr.try_lock(fa);
        println!("{r:?}");
        assert!(r.is_err_and(|e| e.contains("PAS DE RETOUR")) && tr.lock.is_none());
    }

    /// Télémétrie passive : en ligne droite, distance du brouilleur inobservable ; après un
    /// zigzag de +/-45°, estimation à mieux que 25 % (1 sigma) et erreur réelle < 20 %.
    #[test]
    fn hoj_passive_ranging_needs_maneuver() {
        let mut ac = own();
        let mut tr = Traffic::new();
        tr.next_id = 100;
        tr.auto_spawn = false;
        tr.false_alarms = false;
        let hdg0 = ac.hdg_deg();
        let mut t = tgt(&ac, "SU27", 80.0, 20.0, 30_000.0, wrap360(hdg0 + 20.0 + 180.0 + 90.0));
        // SER réduite (petit brouilleur) : burn-through au-delà de la zone d'essai
        (t.hostile, t.in_vol, t.rcs) = (true, true, 3.0);
        tr.list.push(t);
        tr.update(&ac, 0.1);
        assert!(tr.try_lock(1).is_ok() && tr.list[0].hoj);
        let gs = 250.0;
        let step = |ac: &mut Aircraft, tr: &mut Traffic, secs: f64, rate_deg: f64| {
            let mut tt = 0.0;
            while tt < secs {
                ac.psi = (ac.hdg_deg() + rate_deg * 0.1).to_radians();
                let (la, lo) = destination(ac.lat, ac.lon, ac.hdg_deg(), gs * 0.1);
                (ac.lat, ac.lon) = (la, lo);
                tr.update(ac, 0.1);
                tt += 0.1;
            }
        };
        step(&mut ac, &mut tr, 30.0, 0.0);
        let st = tr.list[0].tma;
        println!("ligne droite 30 s : {:?}", st.map(|(r, s)| (r / NM, s / NM)));
        assert!(tr.list[0].hoj, "toujours en HOJ");
        assert!(st.is_none_or(|(r, s)| s > TMA_OK * r), "pas de telemetrie sans manoeuvre");
        // Virage de 45° à 3°/s (la cible reste dans les +/-70° de l'antenne) puis ligne droite
        step(&mut ac, &mut tr, 15.0, 3.0);
        step(&mut ac, &mut tr, 25.0, 0.0);
        // Deuxième branche du zigzag
        step(&mut ac, &mut tr, 15.0, -3.0);
        step(&mut ac, &mut tr, 15.0, 0.0);
        println!("lock {:?} hoj {} az {:.0}", tr.lock, tr.list[0].hoj, Traffic::rel(&ac, &tr.list[0]).az);
        let t = &tr.list[0];
        let truth = Traffic::rel(&ac, t).range;
        let (r, sg) = t.tma.expect("estimation");
        println!("apres manoeuvre : estime {:.1} NM +/-{:.1}, vrai {:.1} NM, cap estime {:.0} vrai {:.0}", r / NM, sg / NM, truth / NM, t.tr_hdg, t.hdg);
        assert!(t.hoj && sg < TMA_OK * r && (r - truth).abs() < 0.2 * truth);
    }
}

// ---------- Modèles 3D du trafic (dimensions réelles) ----------

#[derive(Clone, Copy)]
enum Tail {
    /// Dérive unique et empennage horizontal bas
    Conv,
    /// Empennage en T
    T,
    /// Deux dérives (inclinaison en degrés)
    Twin(f32),
    /// Empennage en V
    V,
}

/// Silhouette paramétrique : longueur, rayon de fuselage, envergure, cordes emplanture /
/// saumon, flèche du bord d'attaque, position de l'aile (fraction depuis le nez), hauteur d'aile
/// (fraction du rayon), dièdre, empennage (hauteur de dérive, envergure de profondeur), moteurs
/// (x depuis le nez en fraction, y, z, longueur, rayon), bosse (747), radôme (AWACS).
struct Shape {
    len: f32,
    r: f32,
    span: f32,
    c_root: f32,
    c_tip: f32,
    sweep: f32,
    wing_x: f32,
    wing_z: f32,
    dihedral: f32,
    tail: Tail,
    fin_h: f32,
    ht_span: f32,
    engines: &'static [(f32, f32, f32, f32, f32)],
    hump: bool,
    dome: bool,
    paint: [[u8; 4]; 3],
}

const AIRLINER: [[u8; 4]; 3] = [[236, 238, 240, 255], [200, 204, 210, 255], [150, 156, 164, 255]];
const MIL_GREY: [[u8; 4]; 3] = [[150, 156, 164, 255], [128, 134, 142, 255], [104, 110, 118, 255]];
const DARK: [[u8; 4]; 3] = [[96, 100, 108, 255], [80, 84, 92, 255], [64, 68, 74, 255]];

fn shape_of(icao: &str) -> Shape {
    let s = |len, r, span, c_root, c_tip, sweep, wing_x, wing_z, dihedral, tail, fin_h, ht_span, engines, paint| Shape {
        len, r, span, c_root, c_tip, sweep, wing_x, wing_z, dihedral, tail, fin_h, ht_span, engines, hump: false, dome: false, paint,
    };
    const TWIN_SMALL: [(f32, f32, f32, f32, f32); 2] = [(0.36, -5.8, -1.6, 4.4, 1.0), (0.36, 5.8, -1.6, 4.4, 1.0)];
    const TWIN_BIG: [(f32, f32, f32, f32, f32); 2] = [(0.33, -9.7, -2.4, 7.3, 1.75), (0.33, 9.7, -2.4, 7.3, 1.75)];
    const QUAD: [(f32, f32, f32, f32, f32); 4] = [(0.36, -11.8, -2.4, 5.5, 1.3), (0.36, 11.8, -2.4, 5.5, 1.3), (0.30, -21.0, -1.4, 5.5, 1.3), (0.30, 21.0, -1.4, 5.5, 1.3)];
    const QUAD_MIL: [(f32, f32, f32, f32, f32); 4] = [(0.37, -8.3, -2.0, 4.6, 0.95), (0.37, 8.3, -2.0, 4.6, 0.95), (0.31, -13.8, -1.2, 4.6, 0.95), (0.31, 13.8, -1.2, 4.6, 0.95)];
    const C17_ENG: [(f32, f32, f32, f32, f32); 4] = [(0.40, -7.6, 0.4, 5.0, 1.15), (0.40, 7.6, 0.4, 5.0, 1.15), (0.36, -13.6, 0.8, 5.0, 1.15), (0.36, 13.6, 0.8, 5.0, 1.15)];
    const BIZ_ENG: [(f32, f32, f32, f32, f32); 2] = [(0.72, -1.6, 0.6, 2.8, 0.5), (0.72, 1.6, 0.6, 2.8, 0.5)];
    const TOP_ENG: [(f32, f32, f32, f32, f32); 1] = [(0.62, 0.0, 1.0, 3.2, 0.6)];
    const NONE: [(f32, f32, f32, f32, f32); 0] = [];
    match icao {
        "A320" => s(37.6, 1.98, 35.8, 6.1, 1.5, 27.0, 0.36, -0.6, 5.0, Tail::Conv, 6.0, 12.5, &TWIN_SMALL, AIRLINER),
        "B738" => s(39.5, 1.88, 35.8, 6.0, 1.4, 27.0, 0.37, -0.6, 6.0, Tail::Conv, 6.2, 14.4, &TWIN_SMALL, AIRLINER),
        "E175" => s(31.7, 1.5, 26.0, 4.8, 1.2, 25.0, 0.36, -0.6, 5.0, Tail::Conv, 5.0, 10.0, &[(0.36, -4.6, -1.2, 3.6, 0.8), (0.36, 4.6, -1.2, 3.6, 0.8)], AIRLINER),
        "B77W" => s(73.9, 3.1, 64.8, 13.0, 2.6, 33.0, 0.34, -0.6, 6.0, Tail::Conv, 10.0, 21.5, &TWIN_BIG, AIRLINER),
        "A359" => s(66.8, 2.98, 64.75, 12.5, 2.4, 33.0, 0.34, -0.6, 5.0, Tail::Conv, 9.5, 19.0, &TWIN_BIG, AIRLINER),
        "B789" => s(62.8, 2.88, 60.1, 11.5, 2.2, 32.0, 0.35, -0.6, 6.0, Tail::Conv, 9.0, 19.5, &TWIN_BIG, AIRLINER),
        "B748" => Shape { hump: true, ..s(76.3, 3.25, 68.4, 14.0, 3.0, 40.0, 0.33, -0.6, 7.0, Tail::Conv, 11.0, 22.0, &QUAD, AIRLINER) },
        "C56X" => s(15.8, 0.85, 17.2, 2.6, 1.0, 15.0, 0.42, -0.7, 4.0, Tail::T, 3.2, 6.5, &BIZ_ENG, AIRLINER),
        "K35R" => s(41.5, 1.85, 39.9, 7.5, 2.0, 35.0, 0.36, -0.6, 7.0, Tail::Conv, 8.0, 13.6, &QUAD_MIL, MIL_GREY),
        "E3TF" => Shape { dome: true, ..s(46.6, 1.88, 44.4, 8.5, 2.2, 35.0, 0.36, -0.6, 7.0, Tail::Conv, 8.0, 14.0, &QUAD_MIL, MIL_GREY) },
        "C17" => s(53.0, 3.4, 51.8, 9.0, 3.0, 25.0, 0.38, 0.95, -3.0, Tail::T, 9.0, 19.8, &C17_ENG, MIL_GREY),
        "U2" => s(19.2, 0.75, 31.4, 3.2, 1.2, 5.0, 0.42, 0.0, 0.0, Tail::Conv, 3.4, 9.0, &NONE, DARK),
        "Q4" => s(14.5, 0.75, 39.9, 2.0, 0.7, 5.0, 0.44, 0.5, 2.0, Tail::V, 2.8, 6.0, &TOP_ENG, MIL_GREY),
        "F16" => s(15.0, 0.75, 9.45, 5.0, 1.0, 40.0, 0.42, -0.2, 0.0, Tail::Conv, 3.4, 5.6, &NONE, MIL_GREY),
        "F35" => s(15.7, 0.95, 10.7, 6.5, 1.6, 34.0, 0.44, 0.0, 0.0, Tail::Twin(25.0), 2.6, 6.6, &NONE, DARK),
        "F22" => s(18.9, 1.0, 13.6, 8.5, 1.4, 42.0, 0.42, 0.0, 0.0, Tail::Twin(28.0), 3.0, 8.8, &NONE, DARK),
        "FA18" => s(18.3, 0.95, 13.6, 5.6, 1.6, 26.0, 0.44, 0.0, 0.0, Tail::Twin(20.0), 3.0, 6.6, &NONE, MIL_GREY),
        _ => s(21.9, 1.0, 14.7, 7.0, 1.4, 42.0, 0.43, 0.0, 0.0, Tail::Twin(0.0), 3.6, 9.9, &NONE, [[130, 142, 150, 255], [112, 124, 132, 255], [92, 102, 110, 255]]),
    }
}

/// Rendu 3D du trafic à portée visuelle (< 25 km) : modèles aux dimensions réelles orientés
/// au cap, à la pente et à l'inclinaison.
pub fn draw_3d(ac: &Aircraft, mb: &mut crate::svs::MeshBuilder) {
    let vis = VIS.with(|v| v.borrow().clone());
    if vis.is_empty() {
        return;
    }
    let eye = crate::terrain::EyeFrame::new(ac);
    for (icao, lat, lon, alt, hdg, pitch, bank, _mil, _id) in vis {
        let (d, _) = dist_brg(ac.lat, ac.lon, lat, lon);
        if d > 25_000.0 || (alt - ac.alt).abs() > 25_000.0 {
            continue;
        }
        let sh = shape_of(icao);
        let h = hdg.to_radians();
        let (sp, cp) = (pitch.sin() as f32, pitch.cos() as f32);
        let (shh, chh) = (h.sin() as f32, h.cos() as f32);
        let fwd = vec3(shh * cp, sp, -chh * cp);
        let right0 = vec3(chh, 0.0, shh);
        let up0 = vec3(-shh * sp, cp, chh * sp);
        let (sb, cb) = (bank.sin() as f32, bank.cos() as f32);
        let right = right0 * cb - up0 * sb;
        let up = up0 * cb + right0 * sb;
        let base = eye.local(lat, lon, alt);
        // x : depuis le nez vers l'arrière (m) ; y : à droite ; z : vers le haut
        let l = sh.len;
        let p = |x: f32, y: f32, z: f32| base + fwd * (l * 0.5 - x) + right * y + up * z;
        build(&sh, &p, mb);
    }
}

/// Destination des faces d'un modèle : maillage 3D de la vue, ou liste pour le rendu logiciel
/// de la caméra EO/IR.
pub trait QuadSink {
    fn quad(&mut self, p: [Vec3; 4], c: [u8; 4]);
}

impl QuadSink for crate::svs::MeshBuilder {
    fn quad(&mut self, p: [Vec3; 4], c: [u8; 4]) {
        crate::svs::MeshBuilder::quad(self, p, c);
    }
}

impl QuadSink for Vec<([Vec3; 4], [u8; 4])> {
    fn quad(&mut self, p: [Vec3; 4], c: [u8; 4]) {
        self.push((p, c));
    }
}

fn build(sh: &Shape, p: &dyn Fn(f32, f32, f32) -> Vec3, mb: &mut dyn QuadSink) {
    let [top, side, under] = sh.paint;
    let (l, r) = (sh.len, sh.r);
    // Fuselage : octogone, nez effilé (12 % de la longueur), cône arrière relevé (22 %)
    let ring = |x: f32, rr: f32, zc: f32| -> [Vec3; 8] {
        std::array::from_fn(|k| {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            p(x, a.cos() * rr, zc + a.sin() * rr)
        })
    };
    let st = [(0.0, 0.05, -0.1), (0.04, 0.55, -0.05), (0.12, 1.0, 0.0), (0.78, 1.0, 0.0), (0.94, 0.45, 0.35), (1.0, 0.12, 0.6)];
    let rings: Vec<[Vec3; 8]> = st.iter().map(|&(f, k, zc)| ring(f * l, k * r, zc * r)).collect();
    for w in rings.windows(2) {
        for k in 0..8 {
            let k1 = (k + 1) % 8;
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let c = if a.sin() > 0.3 { top } else if a.sin() < -0.3 { under } else { side };
            mb.quad([w[0][k], w[1][k], w[1][k1], w[0][k1]], c);
        }
    }
    // Bosse du pont supérieur (747) : demi-fuselage sur le premier tiers
    if sh.hump {
        let hr = r * 0.6;
        let hz = r * 0.75;
        let h = [ring(0.08 * l, hr * 0.4, hz), ring(0.14 * l, hr, hz), ring(0.30 * l, hr, hz), ring(0.36 * l, hr * 0.3, hz)];
        for w in h.windows(2) {
            for k in 0..4 {
                mb.quad([w[0][k], w[1][k], w[1][k + 1], w[0][k + 1]], top);
            }
        }
    }
    // Verrière / pare-brise
    let glass = [40, 46, 58, 255];
    mb.quad([p(0.06 * l, -r * 0.45, r * 0.55), p(0.10 * l, -r * 0.6, r * 0.75), p(0.10 * l, r * 0.6, r * 0.75), p(0.06 * l, r * 0.45, r * 0.55)], glass);
    // Ailes (deux faces), flèche du bord d'attaque, dièdre
    let half = sh.span * 0.5;
    let xr = sh.wing_x * l;
    let zw = sh.wing_z * r;
    let tan_sw = sh.sweep.to_radians().tan();
    let dz = half * sh.dihedral.to_radians().tan();
    for sg in [-1.0f32, 1.0] {
        let le_tip = xr + (half - r) * tan_sw;
        // Épaisseur de profil (12 % de la corde à l'emplanture) : faces séparées, pas de scintillement
        let th = sh.c_root * 0.06;
        let q = [p(xr, sg * r, zw + th), p(le_tip, sg * half, zw + dz + th * 0.3), p(le_tip + sh.c_tip, sg * half, zw + dz + th * 0.3), p(xr + sh.c_root, sg * r, zw + th)];
        mb.quad(q, top);
        let u = [p(xr, sg * r, zw - th), p(le_tip, sg * half, zw + dz - th * 0.3), p(le_tip + sh.c_tip, sg * half, zw + dz - th * 0.3), p(xr + sh.c_root, sg * r, zw - th)];
        mb.quad([u[3], u[2], u[1], u[0]], under);
        // Bord d'attaque
        mb.quad([q[0], q[1], u[1], u[0]], side);
    }
    // Empennages
    let x_t = l * 0.80;
    let c_fin = (l * 0.13).max(1.5);
    let fin = |y: f32, z0: f32, h: f32, cant: f32, mb: &mut dyn QuadSink| {
        let (cy, cz) = (cant.to_radians().sin(), cant.to_radians().cos());
        let tip_x = x_t + h * 0.9;
        let e = c_fin * 0.04;
        for o in [-e, e] {
            let oy = o * cz;
            let oz = -o * cy;
            let q = [p(x_t, y + oy, z0 + oz), p(tip_x, y + cy * h + oy, z0 + cz * h + oz), p(tip_x + c_fin * 0.5, y + cy * h + oy, z0 + cz * h + oz), p(x_t + c_fin, y + oy, z0 + oz)];
            if o < 0.0 { mb.quad(q, side) } else { mb.quad([q[3], q[2], q[1], q[0]], side) }
        }
    };
    let ht = |z: f32, mb: &mut dyn QuadSink| {
        for sg in [-1.0f32, 1.0] {
            let hs = sh.ht_span * 0.5;
            let e = c_fin * 0.03;
            let q = [p(x_t + c_fin * 0.2, sg * r * 0.4, z + e), p(x_t + c_fin * 0.2 + hs * 0.6, sg * hs, z + e), p(x_t + c_fin * 0.2 + hs * 0.6 + c_fin * 0.35, sg * hs, z + e), p(l * 0.99, sg * r * 0.3, z + e)];
            mb.quad(q, top);
            let u = [p(x_t + c_fin * 0.2, sg * r * 0.4, z - e), p(x_t + c_fin * 0.2 + hs * 0.6, sg * hs, z - e), p(x_t + c_fin * 0.2 + hs * 0.6 + c_fin * 0.35, sg * hs, z - e), p(l * 0.99, sg * r * 0.3, z - e)];
            mb.quad([u[3], u[2], u[1], u[0]], under);
        }
    };
    match sh.tail {
        Tail::Conv => {
            fin(0.0, r * 0.5, sh.fin_h, 0.0, mb);
            ht(r * 0.2, mb);
        }
        Tail::T => {
            fin(0.0, r * 0.5, sh.fin_h, 0.0, mb);
            ht(r * 0.5 + sh.fin_h, mb);
        }
        Tail::Twin(cant) => {
            fin(-r * 0.9, r * 0.3, sh.fin_h, -cant, mb);
            fin(r * 0.9, r * 0.3, sh.fin_h, cant, mb);
            ht(0.0, mb);
        }
        Tail::V => {
            fin(-r * 0.3, r * 0.5, sh.fin_h, -50.0, mb);
            fin(r * 0.3, r * 0.5, sh.fin_h, 50.0, mb);
        }
    }
    // Moteurs : nacelles octogonales
    let nac = [70, 74, 80, 255];
    for &(fx, y, z, el, er) in sh.engines {
        let x0 = fx * l;
        let a: [Vec3; 8] = std::array::from_fn(|k| {
            let t = k as f32 * std::f32::consts::TAU / 8.0;
            p(x0, y + t.cos() * er, z + t.sin() * er)
        });
        let b: [Vec3; 8] = std::array::from_fn(|k| {
            let t = k as f32 * std::f32::consts::TAU / 8.0;
            p(x0 + el, y + t.cos() * er * 0.8, z + t.sin() * er * 0.8)
        });
        for k in 0..8 {
            let k1 = (k + 1) % 8;
            mb.quad([a[k], b[k], b[k1], a[k1]], if k < 4 { side } else { nac });
        }
        mb.quad([a[0], a[2], a[4], a[6]], [24, 24, 28, 255]);
        // Mât vers l'aile (ou le fuselage pour les moteurs arrière / dorsaux)
        let zw = sh.wing_z * r;
        let (zt, zb) = if z < zw { (zw, z + er * 0.8) } else { (z - er * 0.8, zw.max(r * 0.6)) };
        let px0 = x0 + el * 0.25;
        mb.quad([p(px0, y, zb), p(px0 + el * 0.6, y, zb), p(px0 + el * 0.7, y, zt), p(px0 - el * 0.1, y, zt)], side);
    }
    // Radôme de l'AWACS (diamètre 9.1 m) sur mâts
    if sh.dome {
        let (xc, zc, rd) = (l * 0.62, r + 3.0, 4.55);
        let pts: Vec<Vec3> = (0..16).map(|k| {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            p(xc + t.cos() * rd, t.sin() * rd, zc)
        }).collect();
        let cen = p(xc, 0.0, zc + 0.6);
        for k in 0..16 {
            let k1 = (k + 1) % 16;
            mb.quad([cen, pts[k], pts[k1], cen], if k % 2 == 0 { [60, 62, 68, 255] } else { [210, 212, 214, 255] });
        }
        mb.quad([p(xc - 1.0, -0.3, r * 0.9), p(xc - 1.0, -0.3, zc), p(xc + 1.0, -0.3, zc), p(xc + 1.0, -0.3, r * 0.9)], side);
    }
}


/// Rendu logiciel d'un modèle vu depuis la caméra EO/IR (orthographique, faces triées) dans un
/// rectangle : niveaux de gris, flou si peu de pixels sur la cible.
pub fn draw_eo(r: Rect, icao: &str, look: (f32, f32, f32), hdg: f64, pitch: f64, bank: f64, px: f64, title: &str, sub: &str) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.10, 0.11, 0.12, 1.0));
    // Ciel dégradé façon capteur TV
    for k in 0..8 {
        let y = r.y + r.h * k as f32 / 8.0;
        let g = 0.22 + 0.03 * k as f32;
        draw_rectangle(r.x, y, r.w, r.h / 8.0 + 1.0, Color::new(g, g, g * 1.04, 1.0));
    }
    let sh = shape_of(icao);
    let h = hdg.to_radians();
    let (sp, cp) = (pitch.sin() as f32, pitch.cos() as f32);
    let (shh, chh) = (h.sin() as f32, h.cos() as f32);
    let fwd = vec3(shh * cp, sp, -chh * cp);
    let right0 = vec3(chh, 0.0, shh);
    let up0 = vec3(-shh * sp, cp, chh * sp);
    let (sb, cb) = (bank.sin() as f32, bank.cos() as f32);
    let right = right0 * cb - up0 * sb;
    let up = up0 * cb + right0 * sb;
    let l = sh.len;
    let p = |x: f32, y: f32, z: f32| fwd * (l * 0.5 - x) + right * y + up * z;
    let mut quads: Vec<([Vec3; 4], [u8; 4])> = Vec::new();
    build(&sh, &p, &mut quads);
    // Caméra : regarde la cible depuis `look`
    let f = -vec3(look.0, look.1, look.2).normalize_or_zero();
    let wup = if f.y.abs() > 0.95 { vec3(0.0, 0.0, -1.0) } else { vec3(0.0, 1.0, 0.0) };
    let cr = f.cross(wup).normalize_or_zero();
    let cu = cr.cross(f).normalize_or_zero();
    let size = sh.span.max(sh.len);
    let k = r.w.min(r.h) * 0.8 / size;
    let c = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let proj = |q: Vec3| c + vec2(q.dot(cr), -q.dot(cu)) * k;
    quads.sort_by(|a, b| {
        let da: f32 = a.0.iter().map(|q| q.dot(f)).sum();
        let db: f32 = b.0.iter().map(|q| q.dot(f)).sum();
        db.total_cmp(&da)
    });
    let light = vec3(0.3, 0.9, 0.2).normalize();
    // Flou : en dessous du seuil d'identification la silhouette se dilue
    let sharp = (px / EO_ID_PX).clamp(0.15, 1.0) as f32;
    for (q, col) in &quads {
        let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
        let lum = (0.299 * col[0] as f32 + 0.587 * col[1] as f32 + 0.114 * col[2] as f32) / 255.0;
        let g = (lum * (0.45 + 0.55 * n.dot(light).abs())).clamp(0.05, 1.0);
        let g = g * sharp + 0.3 * (1.0 - sharp);
        let cc = Color::new(g, g, g * 1.02, 0.35 + 0.65 * sharp);
        let s2: Vec<Vec2> = q.iter().map(|v| proj(*v)).collect();
        draw_triangle(s2[0], s2[1], s2[2], cc);
        draw_triangle(s2[0], s2[2], s2[3], cc);
    }
    // Réticule et annotations
    let rc = Color::new(0.9, 0.95, 0.9, 0.8);
    for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        draw_line(c.x + dx * r.w * 0.38, c.y + dy * r.h * 0.38, c.x + dx * r.w * 0.46, c.y + dy * r.h * 0.46, 1.2, rc);
    }
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.2, Color::new(0.5, 0.55, 0.5, 1.0));
    txt(title, r.x + 6.0, r.y + 13.0, 10.0, rc);
    txt(sub, r.x + 6.0, r.y + r.h - 6.0, 10.0, rc);
}


/// Question bandit (horizon et page LOCK) : intercepter ou garder le cap — bandeau compact.
pub fn draw_prompt(r: Rect) {
    let Some((title, plan, left)) = PROMPT.with(|p| p.borrow().clone()) else { return };
    let red = Iff::Hostile.color();
    let w = (txt_w(&title, 13.0).max(txt_w(&plan, 11.0)) + 40.0).max(460.0).min(r.w - 20.0);
    let b = Rect::new(r.x + (r.w - w) / 2.0, r.y + r.h * 0.2, w, 70.0);
    draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle_lines(b.x, b.y, b.w, b.h, 1.5, red);
    txt_c(&title, b.x + b.w / 2.0, b.y + 16.0, 13.0, red);
    txt_c(&format!("PRENDRE CAP SUR LUI ?  {plan}  ({left:.0} S)"), b.x + b.w / 2.0, b.y + 32.0, 11.0, HG);
    let bw = (b.w - 30.0) / 2.0;
    let b1 = Rect::new(b.x + 10.0, b.y + 40.0, bw, 22.0);
    let b2 = Rect::new(b.x + 20.0 + bw, b.y + 40.0, bw, 22.0);
    for (bb, l, hot) in [(b1, "F10  INTERCEPTER", true), (b2, "F12  GARDER LE CAP", false)] {
        let fill = if hovered(bb) { Color::new(0.1, 0.25, 0.12, 0.9) } else { Color::new(0.0, 0.0, 0.0, 0.5) };
        draw_rectangle(bb.x, bb.y, bb.w, bb.h, fill);
        draw_rectangle_lines(bb.x, bb.y, bb.w, bb.h, 1.2, if hot { red } else { HG_DIM });
        txt_c(l, bb.x + bb.w / 2.0, bb.y + 15.0, 12.0, if hot { WHITE } else { HG });
    }
    if clicked(b1) {
        PROMPT_ANS.with(|p| p.set(Some(true)));
    }
    if clicked(b2) {
        PROMPT_ANS.with(|p| p.set(Some(false)));
    }
}
