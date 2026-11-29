//! Modèle de vol et propulsion TBCC (turbine / statoréacteur / superstatoréacteur).

use crate::airports::*;
use crate::atmosphere::*;
use crate::geo::*;
use crate::systems::{self, Fail};

pub const S_WING: f64 = 200.0;
pub const M_EMPTY: f64 = 28_000.0;
/// Masse maximale.
pub const M_MAX: f64 = M_EMPTY + FUEL_MAX + H2_MAX;
/// Masse de dimensionnement : la structure supporte 8 g jusqu'à cette masse (au-delà, charge
/// admissible inversement proportionnelle à la masse).
pub const M_DESIGN: f64 = 60_000.0;
/// Part de la rupture visée par les récupérations automatiques.
pub const RECOVERY_MARGIN: f64 = 0.90;

/// Facteur de charge de rupture (positif, négatif) pour une masse (kg) et une température de
/// structure (°C) : courbes de l'enveloppe structurale (voir `Aircraft::n_break`).
pub fn n_break_at(mass: f64, skin_c: f64) -> (f64, f64) {
    let k_mass = (M_DESIGN / mass.max(1.0)).min(1.0);
    let k_temp = 1.0 - 0.4 * ((skin_c - 500.0) / 900.0).clamp(0.0, 1.0);
    let pos = 8.0 * k_mass * k_temp;
    (pos, -0.45 * pos)
}
pub const FUEL_MAX: f64 = 38_000.0; // JP-7 (turbines, statoréacteur)
pub const H2_MAX: f64 = 16_000.0; // hydrogène liquide (scramjet)
pub const EYE_H: f64 = 4.0;
const G0: f64 = 9.80665;

pub const SKIN_LIMIT_C: f64 = 1250.0;
pub const Q_LIMIT: f64 = 100_000.0;
/// Pression dynamique de rupture structurale (Pa).
pub const Q_RUPTURE: f64 = 130_000.0;
pub const GEAR_VLE: f64 = 270.0; // KEAS

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TurbState {
    Off,
    Starting,
    Running,
    Failed,
}
/// Position des interrupteurs moteur du panneau ENGINE/APU.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EngSw {
    On,
    Off,
    Motor,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RamState {
    Off,
    Armed,
    Lit,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ScramState {
    Off,
    Armed,
    Lit,
    Unstart,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Info,
    Caution,
    Warning,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LatMode {
    Hdg,
    Nav,
    Loc,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VertMode {
    Alt,
    Gs,
    Flare,
    /// Tenue d'assiette (instruction ASSIETTE).
    Pitch,
    /// Descente hypersonique à pression dynamique constante (instruction DESCENTE).
    QHold,
}

#[derive(Clone)]
pub struct Autopilot {
    pub on: bool,
    pub lat: LatMode,
    pub vert: VertMode,
    pub alt_tgt_ft: f64,
    pub hdg_tgt: f64,
    pub at_on: bool,
    pub mach_tgt: f64,
    /// Consigne de vitesse en KEAS (sinon Mach).
    pub spd_keas: Option<f64>,
    /// Consigne d'assiette en degrés (mode Pitch).
    pub pitch_tgt: f64,
    /// Consigne de pression dynamique (Pa) du mode QHold.
    pub q_tgt: f64,
    /// Vitesse gérée (consigne calculée selon la phase de vol) plutôt que sélectionnée.
    pub spd_managed: bool,
    /// Aérofreins sortis par l'auto-manette (décélération en approche).
    pub at_speedbrake: bool,
    /// ILS armé : capture LOC dans l'axe, capture G/S par en dessous (le mode courant est conservé d'ici là).
    pub loc_armed: bool,
    pub gs_armed: bool,
    /// Mode performances maximales : l'AP utilise tout le domaine de la loi FBW normale
    /// (facteur de charge, inclinaison, vitesses angulaires) — les protections restent actives.
    pub max_perf: bool,
    /// Vitesse verticale commandée (m/s), lissée : varie linéairement (pas de cabré à chaque
    /// changement de consigne d'altitude)
    pub vs_f: f64,
    /// Vol en formation : consignes calculées à chaque image par le calculateur de formation
    pub form: Option<Form>,
}

/// Consignes du mode FORMATION : pente (rad), route sol (deg), vitesse vraie (m/s), inclinaison
/// imposée (balancement des ailes, signal d'interception).
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub gamma: f64,
    pub trk: f64,
    pub tas: f64,
    pub bank: Option<f64>,
}

#[derive(Clone)]
pub struct Engines {
    pub turb: TurbState,
    pub n2: f64,
    pub egt: f64,
    pub inlet_open: bool,
    pub overtemp_t: f64,
    pub ram: RamState,
    pub ram_temp: f64,
    pub scram: ScramState,
    pub unstart_t: f64,
    pub scram_margin: f64,
    pub t_turb: f64,
    pub t_ram: f64,
    pub t_scram: f64,
    pub fuel_flow: f64,
    pub ab_frac: f64,
    pub h2_flow: f64,
    /// Portes d'entrée d'air turbine : 0 = ouvertes, 1 = fermées.
    pub doors: f64,
    /// Manette effective après saturation physique du moteur (1 = 100 %).
    pub th_eff: f64,
    /// Turbines gauche / droite : interrupteur, état, N2, défaut FADEC.
    pub sw: [EngSw; 2],
    pub side: [TurbState; 2],
    pub n2s: [f64; 2],
    pub fadec_fault: [bool; 2],
    pub alert_start: bool,
    pub t_side: [f64; 2],
    /// Santé des chambres de combustion (1 = neuf, 0 = rupture).
    pub health: f64,
    pub combustor_failed: bool,
    /// Temps passé au-delà de la limite de rupture des parois (s) et rupture à appliquer.
    pub burst_t: f64,
    pub burst_now: bool,
    /// Températures de paroi des chambres stato / scram (°C).
    pub ram_wall: f64,
    pub scram_wall: f64,
}

/// État des commandes de vol (FCS) exposé pour la page FCS.
#[derive(Clone, Copy, Default)]
pub struct Fcs {
    pub alpha_max: f64, // deg
    pub alpha_min: f64,
    pub nz_max: f64,
    pub gamma_min: f64, // deg
    pub q_pred: f64,    // Pa
    pub hs_active: bool,
    pub dive_active: bool,
    pub alpha_limit_active: bool,
    pub inlet_protect: bool,
    pub defl_cmd: f64,
    pub defl_limit: f64,
    pub defl_limited: bool,
    pub pitch_in: f64,
    pub roll_in: f64,
    pub pitch_rate: f64, // deg/s ordonné par la loi
    pub roll_rate: f64,
    pub elevon_l: f64, // deg
    pub elevon_r: f64,
    pub rudder: f64,
}

/// Grandeurs dérivées, recalculées à chaque pas, pour l'affichage.
#[derive(Clone, Copy, Default)]
pub struct Derived {
    pub mach: f64,
    pub q: f64,
    pub keas: f64,
    pub alpha: f64,
    pub nz: f64,
    pub vs: f64,
    pub agl: f64,
    pub elev: f64,
    pub thrust: f64,
    pub drag: f64,
    pub oat: f64,
    pub accel: f64,
    pub gamma_dot: f64,
}

/// Récupération automatique (Auto-GCAS / survitesse) : type (1 GCAS, 2 survitesse), durée (s),
/// altitude d'entrée et minimale (m), hauteur sol minimale (m), g max, q max (Pa), temps écoulé
/// depuis la fin (s).
#[derive(Clone, Copy, Debug, Default)]
pub struct RecStats {
    pub active: bool,
    pub kind: u8,
    pub t: f64,
    pub alt0: f64,
    pub alt_min: f64,
    pub min_agl: f64,
    pub g_max: f64,
    pub q_max: f64,
    pub done_age: f64,
}

#[derive(Clone)]
pub struct Aircraft {
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub tas: f64,
    pub gamma: f64,
    pub psi: f64,
    pub theta: f64,
    pub phi: f64,
    pub fuel: f64,
    pub h2: f64,
    pub h2_dump: bool,
    pub fuel_dump: bool,
    /// Override moteur : manette jusqu'à 120 %, limiteur FADEC (peau / q) désactivé.
    pub ovr_engine: bool,
    /// Override FBW : protections d'incidence et de facteur de charge désactivées.
    pub ovr_fbw: bool,
    /// Facteur de limitation FADEC appliqué à la manette (1 = aucune limitation).
    pub fadec_limit: f64,
    /// Données air (pitot) remplacées par les données inertielles/GPS.
    pub air_data_ovrd: bool,
    /// Auto-GCAS (récupération automatique avant impact sol), désactivable à la console
    pub gcas_on: bool,
    /// Récupération en cours ; `gcas_ovr` : protections FCS dépassées pour sauver l'avion
    pub gcas_active: bool,
    /// Aérofreins sortis par l'Auto-GCAS (rentrés à la fin de la récupération)
    pub gcas_sb: bool,
    /// Auto-GCAS en basse énergie : pleine poussée commandée (annonce faite) ; alpha floor
    pub gcas_power: bool,
    pub alpha_floor: bool,
    /// FADEC : délai avant une nouvelle tentative, perte de poussée constatée (stato éteint)
    fadec_t: f64,
    fadec_armed: bool,
    /// Rupture structurale / des gouvernes : commandes de vol perdues (cause). La liaison et la
    /// télémesure restent ; l'avion part en vrille jusqu'à l'impact (éjection possible).
    pub fcs_lost: Option<String>,
    /// Pente tenue par la loi normale manche au neutre
    gamma_hold: Option<f64>,
    /// Protection de dernière limite (vol d'essai LOW SPEED) : seuil en part de la rupture
    /// (> 1 : désactivée), prise du manche en cours, temps de stabilisation, g précédent
    pub guard_pct: f64,
    pub guard_active: bool,
    guard_clear_t: f64,
    guard_prev_nz: f64,
    lost_rates: (f64, f64),
    pub gcas_ovr: bool,
    /// Temps (s) avant déclenchement de la récupération (alerte chevrons sur l'horizon)
    pub gcas_t: f64,
    pub gcas_clear_t: f64,
    pub gcas_g_max: f64,
    /// Marge (m) prévue au-dessus du relief en fin de ressource (négative : récupération requise)
    pub gcas_m: f64,
    /// Données de la récupération automatique en cours / de la dernière (bilan sur l'horizon)
    pub rec: RecStats,
    /// Auto recovery survitesse (q) : récupération active, prédiction de q (kPa) de 0 à 10 s,
    /// braquage commandé et braquage de rupture des gouvernes (deg) pour le graphe de l'horizon
    pub osr_active: bool,
    pub osr_curve: [f32; 11],
    pub osr_defl: (f64, f64),
    pub osr_clear_t: f64,
    /// Refroidissement carburant (FTMS) : 0 AUTO (échangeur H2 + air dynamique), 1 RAM AIR, 2 OFF
    pub fuel_cool: u8,
    /// Limiteur de g : false NORM (3 g / 2 g au-delà de Mach 4), true HIGH (4 g / 2,5 g)
    pub g_lim_high: bool,
    /// Vol d'essai actif (plan ESSAI) et sélecteur FCS LOW SPEED : loi de manœuvre jusqu'à 90 % de
    /// la rupture calculée (sinon HIGH SPEED : loi normale)
    pub test_mode: bool,
    pub test_low_speed: bool,
    /// Instant (horloge locale) du dernier passage HIGH / LOW SPEED : warning sur le HUD
    pub test_switch_t: f64,
    /// Réchauffage des sondes ; givrage accumulé (s) quand il est coupé par air froid
    pub pitot_heat: bool,
    pitot_ice: f64,
    /// Orientation de la roulette avant : gain HI (manœuvres lentes) ou LO (course au décollage)
    pub nws_hi: bool,
    /// Piste d'arrivée demandée par le plan de vol (« 28L »), vide sinon
    pub rwy_pref: String,
    /// Manette reprise à la main (R/F) : le FMS ne réengage pas l'A/THR
    pub thr_manual: bool,
    /// Autoland : train et aérofreins actionnés par l'avion (essais automatiques, plané d'urgence) ;
    /// sinon l'horizon les demande à l'opérateur (`cue_gear`, `cue_sb` : sortir / rentrer)
    pub auto_config: bool,
    pub cue_gear: bool,
    pub cue_sb: Option<bool>,
    /// Compensateur de lacet (-1 gauche .. +1 droite).
    pub yaw_trim: f64,
    /// Compensation automatique de la dissymétrie de poussée par le trim de lacet
    pub auto_trim: bool,
    pub throttle: f64,
    pub gear_down: bool,
    pub gear_pos: f64,
    pub brakes: bool,
    pub speedbrake: bool,
    pub on_ground: bool,
    pub eng: Engines,
    pub skin_temp: f64,
    /// Vitres (fenêtres capteurs, carénage avant) : température (°C), temps de surchauffe (s),
    /// état 0 intactes, 1 fissurées, 2 rompues ; surchauffe moteur annoncée
    /// Dernier toucher : (vario ft/min, g, KEAS, distance au seuil m, écart à l'axe m, âge s)
    pub last_landing: Option<(f64, f64, f64, f64, f64, f64)>,
    pub win_temp: f64,
    pub win_hot_t: f64,
    pub win_state: u8,
    eng_hot_warned: bool,
    pub ap: Autopilot,
    pub d: Derived,
    pub crashed: Option<String>,
    pub landed: bool,
    pub max_mach: f64,
    pub max_alt: f64,
    /// Accéléromètre à mémoire : facteurs de charge max/min atteints en vol.
    pub g_max: f64,
    pub g_min: f64,
    pub fcs: Fcs,
    pub fails: systems::Failures,
    /// Dégâts réels d'un incident (distincts des pannes injectées pour l'essai)
    pub damage: systems::Failures,
    /// Détection / extinction d'incendie
    pub fire: crate::fire::Fire,
    pub elec: systems::Elec,
    /// Groupe auxiliaire de puissance
    pub apu: crate::apu::Apu,
    /// Palonnier pilote (-1..+1), séparé du roulis
    pub rudder_in: f64,
    /// Calage altimétrique automatique : STD (1013) ou QNH affiché (hPa, entier)
    pub baro_std: bool,
    pub qnh: f64,
    /// Durée pendant laquelle le QNH de référence diffère du calage (s) — stabilisation
    pub qnh_pending: f64,
    /// Correction du limiteur de facteur de charge (g mesuré / g visé)
    nz_trim: f64,
    /// Centrale inertielle (attitude, cap, position)
    pub ins: crate::ins::Ins,
    /// Démarrage réaliste (cold & dark) : turbines au sol avec l'air de l'APU, APU coupé ensuite
    pub cold_start: bool,
    apu_off_t: f64,
    /// Sortie de secours du train (gravité) engagée.
    pub gear_alt: bool,
    fcs_overload_t: f64,
    pub events: Vec<(Level, String)>,
    pub jolt: f64,
    /// Vent (vers l'est, vers le nord) en m/s, fourni par la météo.
    pub wind: (f64, f64),
    /// Intensité de turbulence 0..1.
    pub turb: f64,
    /// Vitesses angulaires réelles (tangage, roulis, rad/s) et leurs dérivées : inertie de la cellule
    rates: [f64; 4],
    /// Turbulence (bruit filtré façon Dryden) : rafale verticale (m/s), roulis, tangage (rad/s)
    gust: [f64; 3],
    rng: u64,
    /// Annonces de décollage déjà faites (bits : 100 KT, V1, ROTATE, POSITIVE RATE, TAIL STRIKE)
    to_calls: u8,
    pub approach: Option<(usize, f64, f64, f64, f64)>, // (aéroport, lat seuil, lon seuil, cap, élévation)
    pub autoland: Option<crate::autoflight::Autoland>,
    pub autotakeoff: Option<crate::autoflight::Takeoff>,
}

/// Braquage de compensation (deg) proportionnel à l'incidence, pour l'affichage des gouvernes.
fn alpha_trim_hint(ac: &Aircraft) -> f64 {
    -(ac.theta - ac.gamma).to_degrees()
}

/// Distance (m) restant avant le seuil, le long de l'axe d'approche (négative après le seuil).
pub fn along_before(tla: f64, tlo: f64, hdg: f64, lat: f64, lon: f64) -> f64 {
    let (e, n) = enu_offset(tla, tlo, lat, lon);
    let h = hdg.to_radians();
    -(e * h.sin() + n * h.cos())
}

/// Écart latéral (m) à droite de l'axe.
pub fn cross_track(tla: f64, tlo: f64, hdg: f64, lat: f64, lon: f64) -> f64 {
    let (e, n) = enu_offset(tla, tlo, lat, lon);
    let h = hdg.to_radians();
    e * h.cos() - n * h.sin()
}

pub fn cl_alpha(m: f64) -> f64 {
    if m < 0.8 {
        2.8
    } else if m < 1.1 {
        2.8 + (m - 0.8) / 0.3 * 0.4
    } else {
        (4.0 / (m * m - 1.0).sqrt()).clamp(0.8, 3.2)
    }
}

fn cd0(m: f64) -> f64 {
    if m < 0.85 {
        0.012
    } else if m < 1.05 {
        0.012 + (m - 0.85) / 0.2 * 0.016
    } else if m < 1.2 {
        0.028
    } else {
        (0.028 * (1.2 / m).powf(0.6)).max(0.0075)
    }
}

/// Coefficient de poussée du statoréacteur (m² équivalents par unité de q).
pub fn ram_k(m: f64) -> f64 {
    // Le statoréacteur devient efficace dès M2.5 (compression dynamique suffisante)
    if m < 1.8 {
        0.0
    } else if m < 2.5 {
        6.5 * (m - 1.8) / 0.7
    } else if m < 3.5 {
        6.5 + 2.0 * (m - 2.5)
    } else if m < 4.6 {
        8.5
    } else if m < 6.8 {
        8.5 * (6.8 - m) / 2.2
    } else {
        0.0
    }
}

pub fn scram_k(m: f64) -> f64 {
    if m < 4.5 {
        0.0
    } else if m < 7.0 {
        5.0 + 1.5 * (m - 4.5) / 2.5
    } else if m < 10.0 {
        6.5 - 2.0 * (m - 7.0) / 3.0
    } else if m < 12.5 {
        4.5 * (12.5 - m) / 2.5
    } else {
        0.0
    }
}

/// Température d'équilibre de peau (bord d'attaque), K.
pub fn skin_equilibrium(alt: f64, v: f64) -> f64 {
    let air = isa(alt);
    let m = v / air.a;
    let stag = air.t * (1.0 + 0.18 * m * m);
    let rad = 5.6 * (air.rho.sqrt() * v * v * v).max(1.0).powf(0.25);
    stag.min(rad.max(air.t))
}

impl Aircraft {
    pub fn new_on_runway(apt_idx: usize) -> Aircraft {
        let a = &AIRPORTS[apt_idx];
        // Départ face au cap opposé (ex. piste 25 à Palmdale), aligné au seuil.
        let (lat, lon) = a.point(a.len / 2.0 - 120.0, 0.0);
        let psi = wrap360(a.hdg + 180.0).to_radians();
        Aircraft {
            lat,
            lon,
            alt: a.elev,
            tas: 0.0,
            gamma: 0.0,
            psi,
            theta: 0.0,
            phi: 0.0,
            fuel: FUEL_MAX,
            h2: H2_MAX,
            h2_dump: false,
            fuel_dump: false,
            ovr_engine: false,
            ovr_fbw: false,
            fadec_limit: 1.0,
            air_data_ovrd: false,
            gcas_on: true,
            gcas_active: false,
            gcas_sb: false,
            gcas_power: false,
            alpha_floor: false,
            fadec_t: 0.0,
            fadec_armed: false,
            fcs_lost: None,
            gamma_hold: None,
            guard_pct: 0.95,
            guard_active: false,
            guard_clear_t: 0.0,
            guard_prev_nz: 1.0,
            lost_rates: (0.0, 0.0),
            gcas_ovr: false,
            gcas_t: f64::INFINITY,
            gcas_clear_t: 0.0,
            gcas_g_max: 0.0,
            gcas_m: f64::INFINITY,
            rec: RecStats { done_age: f64::INFINITY, ..Default::default() },
            osr_active: false,
            osr_curve: [0.0; 11],
            osr_defl: (0.0, 0.0),
            osr_clear_t: 0.0,
            fuel_cool: 0,
            g_lim_high: false,
            test_mode: false,
            test_low_speed: false,
            test_switch_t: -100.0,
            pitot_heat: true,
            pitot_ice: 0.0,
            nws_hi: false,
            rwy_pref: String::new(),
            thr_manual: false,
            auto_config: cfg!(test),
            cue_gear: false,
            cue_sb: None,
            yaw_trim: 0.0,
            auto_trim: true,
            throttle: 0.0,
            gear_down: true,
            gear_pos: 1.0,
            brakes: true,
            speedbrake: false,
            on_ground: true,
            eng: Engines {
                turb: TurbState::Off,
                n2: 0.0,
                egt: 20.0,
                inlet_open: true,
                overtemp_t: 0.0,
                ram: RamState::Off,
                ram_temp: 20.0,
                scram: ScramState::Off,
                unstart_t: 0.0,
                scram_margin: 0.0,
                t_turb: 0.0,
                t_ram: 0.0,
                t_scram: 0.0,
                fuel_flow: 0.0,
                ab_frac: 0.0,
                h2_flow: 0.0,
                doors: 0.0,
                th_eff: 0.0,
                sw: [EngSw::Off; 2],
                side: [TurbState::Off; 2],
                n2s: [0.0; 2],
                fadec_fault: [false; 2],
                alert_start: false,
                t_side: [0.0; 2],
                health: 1.0,
                combustor_failed: false,
                burst_t: 0.0,
                burst_now: false,
                ram_wall: 15.0,
                scram_wall: 15.0,
            },
            skin_temp: 293.0,
            last_landing: None,
            apu: crate::apu::Apu::new(),
            ins: crate::ins::Ins::ready(),
            rudder_in: 0.0,
            baro_std: false,
            qnh: 1013.0,
            qnh_pending: 0.0,
            nz_trim: 1.0,
            cold_start: false,
            apu_off_t: 0.0,
            win_temp: 20.0,
            win_hot_t: 0.0,
            win_state: 0,
            eng_hot_warned: false,
            ap: Autopilot {
                on: false,
                lat: LatMode::Hdg,
                vert: VertMode::Alt,
                alt_tgt_ft: 10_000.0,
                hdg_tgt: psi.to_degrees(),
                at_on: false,
                mach_tgt: 0.9,
                spd_keas: None,
                pitch_tgt: 0.0,
                q_tgt: 50_000.0,
                spd_managed: false,
                at_speedbrake: false,
                loc_armed: false,
                gs_armed: false,
                max_perf: false,
                vs_f: 0.0,
                form: None,
            },
            d: Derived { elev: a.elev, oat: 15.0, ..Default::default() },
            crashed: None,
            landed: false,
            max_mach: 0.0,
            max_alt: 0.0,
            g_max: 1.0,
            g_min: 1.0,
            fcs: Fcs::default(),
            fails: systems::Failures::default(),
            damage: systems::Failures::default(),
            fire: crate::fire::Fire::default(),
            elec: systems::Elec::new(),
            gear_alt: false,
            fcs_overload_t: 0.0,
            events: Vec::new(),
            jolt: 0.0,
            wind: (0.0, 0.0),
            turb: 0.0,
            rates: [0.0; 4],
            gust: [0.0; 3],
            rng: 0x9e37_79b9_7f4a_7c15,
            to_calls: 0,
            approach: None,
            autoland: None,
            autotakeoff: None,
        }
    }

    /// Tirage pseudo-aléatoire ~ N(0, 1) (somme de 4 uniformes).
    fn gauss(&mut self) -> f64 {
        let mut sum = 0.0;
        for _ in 0..4 {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 7;
            self.rng ^= self.rng << 17;
            sum += (self.rng >> 11) as f64 / (1u64 << 53) as f64;
        }
        (sum - 2.0) * 1.732
    }

    /// Vitesse de rotation (KEAS) selon la masse : 92 % de la vitesse d'envol à 10° d'assiette
    /// (effet de sol compris), arrondie à 5 kt.
    pub fn vr_keas(&self) -> f64 {
        let v_lof = ((2.0 * self.mass() * G0) / (RHO0 * S_WING * cl_alpha(0.3) * 10f64.to_radians() * 1.15)).sqrt() / KT;
        (v_lof * 0.92 / 5.0).round() * 5.0
    }

    /// Annule les vitesses angulaires et la turbulence en cours (reprise après reconnexion).
    pub fn calm_rates(&mut self) {
        self.rates = [0.0; 4];
        self.gust = [0.0; 3];
    }

    /// Vitesse vraie minimale de manœuvre (m/s) : incidence 11° à 1.15 g (marge sur la
    /// protection d'incidence de l'AP à 13°).
    pub fn v_min_maneuver(&self) -> f64 {
        let rho = crate::atmosphere::isa(self.alt).rho;
        let cla = cl_alpha(self.d.mach.max(0.2));
        (2.0 * 1.15 * self.mass() * G0 / (rho * S_WING * cla * 11f64.to_radians())).sqrt()
    }

    pub fn mass(&self) -> f64 {
        M_EMPTY + self.fuel + self.h2
    }

    /// Centrage en % de corde moyenne (le JP-7 arrière est consommé en premier).
    pub fn cg(&self) -> f64 {
        25.0 - 3.5 * (1.0 - self.fuel / FUEL_MAX) + 1.5 * (1.0 - self.h2 / H2_MAX)
    }

    /// Pression du réservoir d'hydrogène (psi).
    pub fn h2_psi(&self) -> f64 {
        if self.h2 <= 0.0 {
            0.0
        } else {
            (30.0 + 170.0 * (self.h2 / H2_MAX).sqrt() - self.eng.h2_flow * 4.0).max(5.0)
        }
    }

    /// Pression d'alimentation JP-7 (psi).
    pub fn fuel_psi(&self) -> f64 {
        let pumps = matches!(self.eng.turb, TurbState::Running | TurbState::Starting) || self.eng.ram == RamState::Lit;
        if self.fuel <= 0.0 {
            0.0
        } else if pumps && self.fails.has(Fail::FuelPump) {
            35.0
        } else if pumps {
            100.0 - (1.0 - (self.fuel / FUEL_MAX / 0.05).min(1.0)) * 70.0
        } else {
            12.0
        }
    }

    /// Consigne de vitesse gérée (KEAS) selon la phase de vol.
    pub fn managed_keas(&self, air: &Air) -> f64 {
        // Approche ILS armée (reste vraie après la déconnexion AP aux minimums)
        let on_approach = self.approach.is_some() && (self.ap.lat == LatMode::Loc || matches!(self.ap.vert, VertMode::Gs | VertMode::Flare));
        if on_approach {
            if let Some((_, tla, tlo, h, _)) = self.approach {
                let along = along_before(tla, tlo, h, self.lat, self.lon);
                let va = crate::autoflight::vapp(self);
                return if along > 12.0 * NM {
                    250.0f64.max(va + 30.0)
                } else if along > 7.0 * NM {
                    210.0f64.max(va + 15.0)
                } else {
                    va
                };
            }
        }
        if (self.alt - self.d.elev) / FT < 10_000.0 {
            250.0
        } else {
            // 350 KEAS, plafonnée à Mach 0.9 en altitude
            let keas_m09 = 0.9 * air.a * (air.rho / RHO0).sqrt() / KT;
            350.0f64.min(keas_m09)
        }
    }

    /// Course de manette : 100 % en normal ; sous override, pas de butée logicielle (course mécanique 200 %).
    pub fn thr_max(&self) -> f64 {
        if self.ovr_engine {
            2.0
        } else {
            1.0
        }
    }

    /// Train : position de chaque jambe (nez, gauche, droite), la jambe de nez précède les principales.
    pub fn gear_legs(&self) -> [f64; 3] {
        let g = self.gear_pos;
        [(g * 1.12).clamp(0.0, 1.0), ((g - 0.06) * 1.1).clamp(0.0, 1.0), ((g - 0.10) * 1.12).clamp(0.0, 1.0)]
    }

    pub fn cmd_override_engine(&mut self, on: bool) {
        self.ovr_engine = on;
        if on {
            self.msg(Level::Warning, "ENGINE OVERRIDE : FADEC INHIBÉ, MANETTE SANS BUTÉE — LIMITE = MOTEUR (SATURATION ~137 %), USURE DES CHAMBRES");
        } else {
            self.throttle = self.throttle.min(1.0);
            self.msg(Level::Info, "ENGINE OVERRIDE OFF : LIMITEUR FADEC RÉARMÉ");
        }
    }

    pub fn cmd_override_fbw(&mut self, on: bool) {
        self.ovr_fbw = on;
        if on {
            self.msg(Level::Warning, "FBW OVERRIDE : PROTECTIONS D'INCIDENCE ET DE FACTEUR DE CHARGE INHIBÉES");
        } else {
            self.msg(Level::Info, "FBW OVERRIDE OFF : LOI NORMALE");
        }
    }

    pub fn cmd_fuel_dump(&mut self, on: bool) {
        self.fuel_dump = on;
        if on {
            self.msg(Level::Caution, "FUEL DUMP : VIDANGE JP-7 EN COURS");
        } else {
            self.msg(Level::Info, "FUEL DUMP : ARRÊT");
        }
    }

    pub fn cmd_h2_dump(&mut self, on: bool) {
        self.h2_dump = on;
        if on {
            self.msg(Level::Warning, "EMER H2 DUMP : VIDANGE HYDROGÈNE EN COURS");
        } else {
            self.msg(Level::Info, "EMER H2 DUMP : ARRÊT");
        }
    }

    pub fn msg(&mut self, l: Level, s: impl Into<String>) {
        self.events.push((l, s.into()));
    }

    pub fn crash(&mut self, why: &str) {
        if self.crashed.is_none() {
            self.crashed = Some(why.to_string());
            self.msg(Level::Warning, format!("PERTE DU VÉHICULE : {why}"));
            self.tas = 0.0;
        }
    }

    pub fn hdg_deg(&self) -> f64 {
        wrap360(self.psi.to_degrees())
    }

    /// Vitesse sol (est, nord) en m/s, vent compris.
    pub fn ground_vel(&self) -> (f64, f64) {
        let gs = self.tas * self.gamma.cos();
        let (we, wn) = if self.on_ground { (0.0, 0.0) } else { self.wind };
        (gs * self.psi.sin() + we, gs * self.psi.cos() + wn)
    }

    pub fn ground_speed(&self) -> f64 {
        let (e, n) = self.ground_vel();
        e.hypot(n)
    }

    /// Route sol (degrés).
    pub fn track_deg(&self) -> f64 {
        let (e, n) = self.ground_vel();
        if e.hypot(n) < 1.0 { self.hdg_deg() } else { wrap360(e.atan2(n).to_degrees()) }
    }

    // ---------- Commandes du pilote (procédures) ----------

    /// Met les deux turbines dans un état donné (scénarios, tests).
    pub fn set_turbines(&mut self, st: TurbState, n2: f64) {
        let e = &mut self.eng;
        e.side = [st; 2];
        e.n2s = [n2; 2];
        e.sw = [if st == TurbState::Off { EngSw::Off } else { EngSw::On }; 2];
        e.turb = st;
        e.n2 = n2;
    }

    fn start_refusal(&self, i: usize) -> Option<String> {
        let e = &self.eng;
        let n = ["L", "R"][i];
        if e.side[i] == TurbState::Failed {
            Some(format!("ENG {n} HS"))
        } else if e.fadec_fault[i] {
            Some(format!("ENG {n} : DÉFAUT FADEC (FADEC RESET)"))
        } else if !e.inlet_open {
            Some("ENTRÉES D'AIR FERMÉES (I)".into())
        } else if self.d.mach > 2.5 {
            Some("MACH > 2.5".into())
        } else if self.fuel <= 0.0 {
            Some("CARBURANT".into())
        } else if self.cold_start && !self.elec.bus_ok {
            Some("PAS D'ALIMENTATION : BATTERIE SUR ON".into())
        } else if self.cold_start && self.on_ground && !self.apu.bleed_air() {
            Some("PAS D'AIR DE DEMARRAGE : DEMARRER L'APU (APU AVAIL, BLEED ON)".into())
        } else {
            None
        }
    }

    /// Bouton START : démarre les turbines dont l'interrupteur est sur ON.
    pub fn cmd_start(&mut self) {
        let mut started = Vec::new();
        let mut refused = Vec::new();
        for i in 0..2 {
            if self.eng.sw[i] != EngSw::On || self.eng.side[i] != TurbState::Off {
                continue;
            }
            match self.start_refusal(i) {
                None => {
                    self.eng.side[i] = TurbState::Starting;
                    started.push(["L", "R"][i]);
                }
                Some(r) => refused.push(r),
            }
        }
        if !started.is_empty() {
            let mode = if self.eng.alert_start { "ALERT START" } else { "STARTER / IGN" };
            self.msg(Level::Info, format!("ENG {} : SÉQUENCE DE DÉMARRAGE ({mode})", started.join("+")));
        } else if let Some(r) = refused.first() {
            self.msg(Level::Caution, format!("DÉMARRAGE REFUSÉ : {r}"));
        } else {
            self.msg(Level::Caution, "START : AUCUN MOTEUR SUR ON (interrupteurs L/R ENG)");
        }
    }

    /// Avion « cold & dark » : batterie coupée, APU et moteurs arrêtés, freins serrés. Séquence
    /// réaliste : BATTERIE -> APU -> moteurs (air de l'APU) -> arrêt automatique de l'APU.
    pub fn cold_and_dark(&mut self) {
        self.cold_start = true;
        self.elec.batt_sw = false;
        self.elec.bus_ok = false;
        self.set_turbines(TurbState::Off, 0.0);
        self.apu = crate::apu::Apu::new();
        self.ins = crate::ins::Ins::off();
        self.throttle = 0.0;
        self.brakes = true;
    }

    /// Bouton STOP : coupure carburant des deux turbines.
    pub fn cmd_stop(&mut self) {
        let mut any = false;
        for i in 0..2 {
            if matches!(self.eng.side[i], TurbState::Running | TurbState::Starting) {
                self.eng.side[i] = TurbState::Off;
                any = true;
            }
        }
        if any {
            self.msg(Level::Info, "TURBINES : COUPURE (FUEL CUTOFF)");
        }
    }

    pub fn cmd_eng_switch(&mut self, i: usize, sw: EngSw) {
        self.eng.sw[i] = sw;
        let n = ["L", "R"][i];
        let label = match sw {
            EngSw::On => "ON",
            EngSw::Off => "OFF",
            EngSw::Motor => "MOTOR (VENTILATION SANS ALLUMAGE)",
        };
        self.msg(Level::Info, format!("ENG {n} : {label}"));
    }

    pub fn cmd_fadec_reset(&mut self, i: usize) {
        let n = ["L", "R"][i];
        if self.eng.fadec_fault[i] {
            self.eng.fadec_fault[i] = false;
            self.msg(Level::Info, format!("FADEC {n} RÉARMÉ"));
        } else {
            self.msg(Level::Info, format!("FADEC {n} : AUCUN DÉFAUT"));
        }
    }

    /// Touche T / TURB START|STOP : arme les deux moteurs et démarre, ou coupe tout.
    pub fn cmd_turbine(&mut self) {
        if self.eng.side.iter().any(|s| matches!(s, TurbState::Running | TurbState::Starting)) {
            self.cmd_stop();
        } else if self.eng.side.iter().all(|s| *s == TurbState::Failed) {
            self.msg(Level::Warning, "TURBINES HS — RALLUMAGE IMPOSSIBLE");
        } else {
            for i in 0..2 {
                if self.eng.sw[i] != EngSw::On {
                    self.eng.sw[i] = EngSw::On;
                }
            }
            self.cmd_start();
        }
    }

    /// Données anémométriques dégradées (échauffement des sondes au-delà de Mach 5.5).
    pub fn adc_degraded(&self) -> bool {
        (self.d.mach > 5.5 || self.fails.has(Fail::Adc) || self.pitot_iced() || self.win_state >= 2) && !self.air_data_ovrd
    }

    /// Sondes givrées (réchauffage coupé plus de 45 s par air froid).
    pub fn pitot_iced(&self) -> bool {
        self.pitot_ice > 45.0
    }

    /// Facteur de charge de rupture (positif, négatif) calculé d'après l'enveloppe structurale :
    /// - masse : 8 g jusqu'à la masse de dimensionnement (60 t), puis M_DESIGN / m au-delà
    ///   (≈ 5,9 g à la masse maximale de 82 t) ;
    /// - température de structure : résistance du titane / composites pleine jusqu'à 500 °C, puis
    ///   réduite linéairement jusqu'à 60 % à 1400 °C ;
    /// - négatif : 45 % du positif.
    pub fn n_break(&self) -> (f64, f64) {
        n_break_at(self.mass(), self.skin_temp - 273.15)
    }

    /// Rupture : commandes de vol perdues, voilure endommagée ; l'avion reste en liaison.
    pub fn lose_fcs(&mut self, why: String) {
        self.ap.on = false;
        self.autoland = None;
        self.gcas_active = false;
        self.osr_active = false;
        // Mouvement divergent : roulis dans le sens de l'inclinaison, nez qui tombe
        let sgn = if self.phi >= 0.0 { 1.0 } else { -1.0 };
        self.lost_rates = (-4f64.to_radians(), sgn * 38f64.to_radians());
        self.msg(Level::Warning, format!("{why} — FCS PERDUS : AVION INCONTROLABLE, LIAISON MAINTENUE — EJECTION"));
        self.fcs_lost = Some(why);
    }

    /// Assiette réelle (tangage du fuselage par rapport à l'horizon, rad) : l'incidence s'applique
    /// dans le plan de portance incliné (sur le dos, le nez est sous la trajectoire).
    pub fn pitch_att(&self) -> f64 {
        let a = self.theta - self.gamma;
        (self.gamma.sin() * a.cos() + self.gamma.cos() * a.sin() * self.phi.cos()).clamp(-1.0, 1.0).asin()
    }

    /// Facteur de charge visé par les récupérations automatiques : 90 % de la rupture calculée.
    pub fn n_recovery(&self) -> f64 {
        (self.n_break().0 * RECOVERY_MARGIN).max(2.0)
    }

    /// Facteur de charge maximal de la loi normale selon le limiteur et le Mach.
    pub fn nz_law_max(&self) -> f64 {
        if self.test_mode && self.test_low_speed && self.d.mach < 1.5 {
            return self.n_recovery();
        }
        match (self.g_lim_high, self.d.mach > 4.0) {
            (false, false) => 3.0,
            (false, true) => 2.0,
            (true, false) => 4.0,
            (true, true) => 2.5,
        }
    }

    /// Configuration d'atterrissage : train sorti en vol, en approche (ILS / autoland) ou à moins
    /// de 12 NM d'un aérodrome. Les alarmes de rapprochement du sol (PULL UP) y sont inhibées.
    /// Fiche du dernier toucher (affichée quelques secondes sur l'horizon).
    pub fn landing_rating(fpm: f64) -> (&'static str, Level) {
        let s = -fpm;
        if s <= 60.0 {
            ("BUTTER", Level::Info)
        } else if s <= 120.0 {
            ("TRES DOUX", Level::Info)
        } else if s <= 240.0 {
            ("BON", Level::Info)
        } else if s <= 400.0 {
            ("FERME", Level::Info)
        } else if s <= 600.0 {
            ("DUR", Level::Caution)
        } else {
            ("TRES DUR — INSPECTION TRAIN", Level::Warning)
        }
    }

    pub fn landing_config(&self) -> bool {
        self.gear_down
            && !self.on_ground
            && (self.approach.is_some() || self.autoland.is_some() || crate::airports::near(self.lat, self.lon).iter().any(|a| dist_brg(self.lat, self.lon, a.lat, a.lon).0 < 12.0 * NM))
    }

    /// Auto-GCAS : marge (m) entre la hauteur disponible et la hauteur nécessaire pour une
    /// récupération (remise à plat puis ressource à `n` g), relief devant compris, et temps avant
    /// déclenchement. Négatif : il faut récupérer maintenant.
    pub fn gcas_margin(&self, n: f64) -> (f64, f64) {
        let v = self.tas.max(30.0);
        let g = G0;
        let gam = self.gamma;
        let mach = self.d.mach;
        let pmax = (35.0f64).to_radians() / (1.0 + mach / 6.0);
        let t_roll = 0.6 + self.phi.abs() / pmax.max(0.05) + if self.phi.abs() > std::f64::consts::FRAC_PI_2 { 0.8 } else { 0.0 };
        let sink = (-v * gam.sin()).max(0.0);
        // Pendant la remise à plat la pente continue de se creuser (portance hors de la verticale)
        let dgam = ((1.0 - self.phi.cos()) * g / v * t_roll * 0.5).min(1.2);
        // Piqué en train de se creuser (ressource sur le dos, split-S) : il continue pendant le temps
        // de réaction et une partie du roulis
        let dgam = (dgam + (-self.d.gamma_dot).max(0.0) * 0.5).min(1.5);
        let gam_end = (gam - dgam).clamp(-1.5, 0.0);
        let h_roll = (-v * ((gam + gam_end) / 2.0).sin()).max(0.0) * t_roll;
        let r = v * v / (g * (n - 1.0).max(0.3));
        let h_pull = r * (1.0 - gam_end.cos());
        // Relief sous la trajectoire de récupération (jusqu'à ~12 s devant)
        let mut terr = ground_elev(self.lat, self.lon);
        let gs = (v * gam.cos()).max(30.0);
        for k in 1..=6 {
            let d = gs * (t_roll + 2.0 * k as f64);
            let (la, lo) = destination(self.lat, self.lon, self.track_deg(), d);
            terr = terr.max(ground_elev(la, lo));
        }
        // Marge de garde minimale au sol en fin de ressource (dernier instant, ~150-300 ft)
        let buffer = 45.0 + v * 0.2;
        let m = self.alt - terr - (h_roll + h_pull + buffer);
        let closing = sink.max(1.0);
        (m, if sink > 0.5 { m / closing } else { f64::INFINITY })
    }


    pub fn cmd_inlet(&mut self) {
        if self.fails.has(Fail::InletJam) {
            self.msg(Level::Warning, "PORTES D'ENTRÉE D'AIR BLOQUÉES — MANŒUVRE IMPOSSIBLE");
            return;
        }
        if self.eng.inlet_open {
            if self.eng.side.iter().any(|s| matches!(s, TurbState::Running | TurbState::Starting)) {
                for st in self.eng.side.iter_mut() {
                    if matches!(st, TurbState::Running | TurbState::Starting) {
                        *st = TurbState::Off;
                    }
                }
                self.eng.turb = TurbState::Off;
                self.msg(Level::Caution, "FERMETURE ENTRÉES TURBINE : TURBINES COUPÉES AUTOMATIQUEMENT");
            }
            self.eng.inlet_open = false;
            self.msg(Level::Info, "ENTRÉES D'AIR TURBINE : FERMÉES — FLUX VERS STATO");
        } else if self.d.mach > 2.5 {
            self.msg(Level::Caution, "OUVERTURE ENTRÉES REFUSÉE : MACH > 2.5 (RISQUE DÉSAMORÇAGE)");
        } else {
            self.eng.inlet_open = true;
            self.msg(Level::Info, "ENTRÉES D'AIR TURBINE : OUVERTES");
        }
    }

    /// FADEC : relance automatique de la propulsion quand plus aucun moteur ne pousse (désamorçage du
    /// scramjet, extinction du stato) — scramjet si ses conditions sont réunies, sinon stato, sinon
    /// ouverture des entrées et démarrage des turbines sous Mach 2.5. Toutes les 4 s au plus.
    fn fadec_relight(&mut self, dt: f64) {
        self.fadec_t -= dt;
        let e = &self.eng;
        let thrusting = e.scram == ScramState::Lit || e.ram == RamState::Lit || e.side.iter().any(|s| matches!(s, TurbState::Running | TurbState::Starting));
        if thrusting || self.on_ground || self.fadec_t > 0.0 || self.fcs_lost.is_some() || self.crashed.is_some() {
            return;
        }
        // Seulement après une perte de poussée en vol propulsé (pas d'allumage spontané)
        let lost = e.scram == ScramState::Unstart || self.fadec_armed;
        if !lost {
            return;
        }
        self.fadec_t = 4.0;
        let (m, q, a) = (self.d.mach, self.d.q, self.d.alpha.to_degrees());
        if self.eng.scram == ScramState::Unstart && self.h2 > 0.0 && m >= 4.8 && (25_000.0..=90_000.0).contains(&q) && (0.0..=7.0).contains(&a) && self.eng.unstart_t > 3.0 && !self.eng.combustor_failed {
            self.eng.scram = ScramState::Lit;
            self.msg(Level::Info, "FADEC : REDEMARRAGE SCRAMJET (ENTREE D'AIR REAMORCEE)");
        } else if self.fuel > 0.0 && (2.5..7.0).contains(&m) && self.ram_ignition_check().is_ok() && !self.eng.combustor_failed {
            if self.eng.scram == ScramState::Unstart {
                self.eng.scram = ScramState::Off;
            }
            self.eng.ram = RamState::Lit;
            self.msg(Level::Info, format!("FADEC : RALLUMAGE STATO AUTOMATIQUE (M{m:.1})"));
        } else if m < 2.5 && self.fuel > 0.0 {
            if self.eng.scram == ScramState::Unstart {
                self.eng.scram = ScramState::Off;
            }
            if !self.eng.inlet_open {
                self.eng.inlet_open = true;
                self.msg(Level::Info, "FADEC : ENTREES D'AIR TURBINE OUVERTES");
            }
            for i in 0..2 {
                self.eng.sw[i] = EngSw::On;
            }
            self.msg(Level::Warning, "FADEC : PERTE DE POUSSEE — RELANCE AUTOMATIQUE DES TURBINES");
            self.cmd_start();
        } else {
            self.msg(Level::Caution, format!("FADEC : PLUS DE POUSSEE — RALLUMAGE IMPOSSIBLE A M{m:.1} (DESCENDRE / RALENTIR)"));
            self.fadec_t = 20.0;
        }
    }

    pub fn ram_ignition_check(&self) -> Result<(), String> {
        let (m, q, alt_ft) = (self.d.mach, self.d.q, self.alt / FT);
        if m < 2.5 {
            return Err(format!("MACH {m:.2} < 2.50"));
        }
        if alt_ft < 40_000.0 {
            return Err(format!("ALT {alt_ft:.0} FT < FL400"));
        }
        if !(15_000.0..=95_000.0).contains(&q) {
            return Err(format!("q {:.0} kPa HORS 15-95", q / 1000.0));
        }
        Ok(())
    }

    pub fn cmd_ram(&mut self) {
        if self.eng.combustor_failed {
            self.msg(Level::Warning, "STATO INOPÉRANT : CHAMBRE DE COMBUSTION DÉTRUITE");
            return;
        }
        match self.eng.ram {
            RamState::Off => {
                if self.d.mach < 2.0 {
                    self.msg(Level::Caution, "ARMEMENT STATO REFUSÉ : MACH < 2.0");
                } else {
                    self.eng.ram = RamState::Armed;
                    self.msg(Level::Info, "STATORÉACTEUR ARMÉ — CONDITIONS D'ALLUMAGE : M>=2.5, >=FL400, q 15-95 kPa");
                }
            }
            RamState::Armed => match self.ram_ignition_check() {
                Ok(()) => {
                    self.eng.ram = RamState::Lit;
                    self.msg(Level::Info, "STATORÉACTEUR ALLUMÉ — RAMJET LIGHT-OFF");
                }
                Err(e) => self.msg(Level::Caution, format!("ALLUMAGE STATO REFUSÉ : {e}")),
            },
            RamState::Lit => {
                self.eng.ram = RamState::Off;
                self.msg(Level::Info, "STATORÉACTEUR COUPÉ");
            }
        }
    }

    pub fn scram_ignition_check(&self) -> Result<(), String> {
        let (m, q, a) = (self.d.mach, self.d.q, self.d.alpha.to_degrees());
        if self.eng.ram != RamState::Lit {
            return Err("TRANSITION DEPUIS STATO ALLUMÉ REQUISE".into());
        }
        if m < 4.8 {
            return Err(format!("MACH {m:.2} < 4.80"));
        }
        if !(25_000.0..=90_000.0).contains(&q) {
            return Err(format!("q {:.0} kPa HORS 25-90", q / 1000.0));
        }
        if !(0.0..=7.0).contains(&a) {
            return Err(format!("AoA {a:.1}° HORS 0-7°"));
        }
        Ok(())
    }

    pub fn cmd_scram(&mut self) {
        if self.eng.combustor_failed {
            self.msg(Level::Warning, "SCRAM INOPÉRANT : CHAMBRE DE COMBUSTION DÉTRUITE");
            return;
        }
        match self.eng.scram {
            ScramState::Off => {
                if self.d.mach < 4.0 {
                    self.msg(Level::Caution, "ARMEMENT SCRAM REFUSÉ : MACH < 4.0");
                } else {
                    if self.h2 <= 0.0 {
                        self.msg(Level::Caution, "SCRAM ENABLE REFUSÉ : RÉSERVOIR H2 VIDE");
                        return;
                    }
                    self.eng.scram = ScramState::Armed;
                    self.msg(Level::Info, "SCRAM ENABLE — CIRCUIT H2 PRESSURISÉ, REFROIDISSEMENT RÉGÉNÉRATIF ACTIF, ALLUMEUR SILANE PRÊT");
                }
            }
            ScramState::Armed | ScramState::Unstart => {
                let relight = self.eng.scram == ScramState::Unstart;
                let check = if relight && self.eng.ram != RamState::Lit {
                    // Rallumage direct autorisé après désamorçage si les conditions sont tenues.
                    let mut c = self.scram_ignition_check();
                    if let Err(e) = &c {
                        if e.starts_with("TRANSITION") {
                            c = Ok(());
                        }
                    }
                    c
                } else {
                    self.scram_ignition_check()
                };
                match check {
                    Ok(()) => {
                        self.eng.scram = ScramState::Lit;
                        if self.eng.ram == RamState::Lit {
                            self.eng.ram = RamState::Off;
                        }
                        self.msg(Level::Info, "SCRAMJET ALLUMÉ — MODE SUPERSONIQUE DE COMBUSTION");
                    }
                    Err(e) => self.msg(Level::Caution, format!("ALLUMAGE SCRAM REFUSÉ : {e}")),
                }
            }
            ScramState::Lit => {
                self.eng.scram = ScramState::Off;
                self.msg(Level::Info, "SCRAMJET COUPÉ");
            }
        }
    }

    pub fn cmd_gear(&mut self) {
        if self.on_ground {
            self.msg(Level::Caution, "TRAIN : VERROUILLAGE SOL ACTIF");
            return;
        }
        self.gear_down = !self.gear_down;
        if self.fails.has(Fail::GearJam) && !self.gear_alt {
            self.msg(Level::Warning, "TRAIN BLOQUÉ — SORTIE DE SECOURS : INSTRUCTION TRAIN SECOURS");
        } else {
            self.msg(Level::Info, if self.gear_down { "TRAIN : SORTIE" } else { "TRAIN : RENTRÉE" });
        }
    }

    /// Sortie de secours du train par gravité (fonctionne même train bloqué, irréversible en vol).
    pub fn cmd_gear_alt(&mut self) {
        self.gear_alt = true;
        self.gear_down = true;
        self.msg(Level::Caution, "SORTIE DE SECOURS DU TRAIN (GRAVITÉ) — ~20 s");
    }

    /// Injection / réparation d'une panne par l'ingénieur d'essai.
    pub fn set_failure(&mut self, f: Fail, on: bool) {
        self.fails.set(f, on);
        let label = systems::FAILS.iter().find(|(x, _, _)| *x == f).map(|(_, _, l)| *l).unwrap_or("");
        match f {
            Fail::EngL | Fail::EngR => {
                let i = if f == Fail::EngL { 0 } else { 1 };
                if on {
                    self.eng.side[i] = TurbState::Failed;
                } else if self.eng.side[i] == TurbState::Failed {
                    self.eng.side[i] = TurbState::Off;
                    self.eng.fadec_fault[i] = false;
                }
            }
            Fail::GearJam if !on => self.gear_alt = false,
            _ => {}
        }
        if on {
            self.msg(Level::Warning, format!("PANNE INJECTÉE : {label}"));
        } else {
            self.msg(Level::Info, format!("PANNE RÉPARÉE : {label}"));
        }
    }

    pub fn mode_name(&self) -> &'static str {
        let t = self.eng.turb == TurbState::Running;
        let r = self.eng.ram == RamState::Lit;
        let s = self.eng.scram == ScramState::Lit;
        match (t, r, s) {
            (_, _, true) => "SCRAMJET",
            (true, true, _) => "DUAL TURB+RAM",
            (false, true, _) => "RAMJET",
            (true, false, _) => "TURBINE",
            _ => "PLANÉ / NO THRUST",
        }
    }

    // ---------- Pas de simulation ----------

    pub fn step(&mut self, dt: f64, pitch_in: f64, roll_in: f64) {
        if self.crashed.is_some() {
            return;
        }
        if let Some(l) = self.last_landing.as_mut() {
            l.5 += dt;
        }
        let elev = ground_elev(self.lat, self.lon);
        let air = isa(self.alt);
        let v = self.tas.max(0.1);
        let mach = v / air.a;
        let q = 0.5 * air.rho * v * v;
        let mass = self.mass();
        let r = R_EARTH + self.alt;
        let g = G0 * (R_EARTH / r).powi(2);
        let agl = self.alt - elev;
        let cla = cl_alpha(mach);
        let alpha = self.theta - self.gamma;

        // --- Pilote automatique ---
        let mut pitch_rate;
        let mut roll_rate;
        let hyd = if self.fails.has(Fail::Hyd) { 0.5 } else { 1.0 };
        let qmax = (6.0f64).to_radians() / (1.0 + mach / 3.0) * hyd;
        let pmax = (35.0f64).to_radians() / (1.0 + mach / 6.0) * hyd;
        // Protections inhibées : FBW OVERRIDE ou panne FCS (loi directe)
        let prot_off = self.ovr_fbw || self.fails.has(Fail::FcsDirect);
        // Vol d'essai LOW SPEED : protections de rupture désactivées (facteur de charge et charge
        // des gouvernes libres jusqu'à la casse réelle) ; incidence et récupérations conservées
        let test_free = self.test_mode && self.test_low_speed && mach < 1.5;
        // Limites de la loi FBW normale (facteur de charge) et part utilisée par l'AP
        let nz_law = self.nz_law_max();
        let perf = self.ap.max_perf && !matches!(self.ap.vert, VertMode::Gs | VertMode::Flare) && self.autoland.is_none();
        let ap_rate = if perf { 1.0 } else { 0.6 };
        // Hors tenue d'altitude AP : la vitesse verticale commandée suit l'avion (reprise sans à-coup)
        if !(self.ap.on && !self.on_ground && self.ap.vert == VertMode::Alt) {
            self.ap.vs_f = self.d.vs;
        }
        if !self.ap.on || self.on_ground {
            self.ap.form = None;
        }
        let form = self.ap.form;
        if self.ap.on && !self.on_ground {
            let gamma_cmd = if let Some(f) = form { f.gamma } else { match self.ap.vert {
                VertMode::Alt => {
                    let vs_max = if perf { (0.35 * v).clamp(5.0, 300.0) } else { (0.2 * v).clamp(5.0, 120.0) };
                    // Profil de capture à décélération constante : la vitesse verticale reste au palier
                    // de montée jusqu'à la distance de mise en palier, puis décroît linéairement dans le
                    // temps ; proportionnel à l'écart tout près de l'altitude (pas d'oscillation)
                    let err = self.ap.alt_tgt_ft * FT - self.alt;
                    let a_cap = if perf { 3.0 } else { 1.5 };
                    let want = err.signum() * (2.0 * a_cap * err.abs()).sqrt().min(err.abs() / 12.0).min(vs_max);
                    // Rampe : la vitesse verticale commandée change au plus de a_cap m/s chaque seconde
                    // (une nouvelle consigne d'altitude ne provoque pas de cabré brutal)
                    self.ap.vs_f += (want - self.ap.vs_f).clamp(-a_cap * dt, a_cap * dt);
                    // Pas d'emballement quand l'avion est retenu (protections) : consigne près du réel
                    self.ap.vs_f = self.ap.vs_f.clamp(self.d.vs - 12.0, self.d.vs + 12.0);
                    (self.ap.vs_f / v).clamp(-0.5, 0.5).asin()
                }
                VertMode::Gs => {
                    if let Some((_, tla, tlo, th, tel)) = self.approach {
                        // Plan de descente 3° vers le point d'aboutissement (300 m après le seuil)
                        let path_alt = tel + (along_before(tla, tlo, th, self.lat, self.lon) + 300.0) * 3f64.to_radians().tan();
                        -3f64.to_radians() + ((path_alt - self.alt) / (v * 6.0)).clamp(-0.05, 0.05)
                    } else {
                        0.0
                    }
                }
                VertMode::Flare => {
                    let vs_cmd = -(agl * 0.18).clamp(0.45, 4.0);
                    (vs_cmd / v).asin()
                }
                VertMode::Pitch => self.gamma,
                VertMode::QHold => {
                    // q trop faible : on descend ; q trop forte : on remonte (couloir de pression dynamique)
                    (-(self.ap.q_tgt - q) / self.ap.q_tgt * 0.35).clamp(-0.10, 0.06)
                }
            } };
            // Protection basse vitesse : on rend de l'altitude si l'incidence approche la butée
            let a_deg = alpha.to_degrees();
            let gamma_cmd = if a_deg > 13.0 { gamma_cmd.min(-0.04 - (a_deg - 13.0).to_radians() * 2.0) } else { gamma_cmd };
            // Protection haute vitesse : pas de descente quand q approche la limite structurale (remontée au-delà)
            let gamma_cmd = if matches!(self.ap.vert, VertMode::Gs | VertMode::Flare) {
                gamma_cmd
            } else {
                let margin = (0.82 * Q_LIMIT - q) / (0.22 * Q_LIMIT);
                gamma_cmd.max(-0.08 * margin.clamp(-1.0, 1.0))
            };
            let c = (q * S_WING * cla / (mass * v)).max(0.01);
            let (wn, zeta) = (0.6, 0.8);
            let k = (wn * wn / c).min(5.0);
            let kd = ((2.0 * zeta * wn) / c - 1.0).clamp(0.0, 20.0);
            let mut pr = if self.ap.vert == VertMode::Pitch {
                // Tenue d'assiette : les protections d'incidence de la loi FBW restent actives
                (0.8 * (self.ap.pitch_tgt.to_radians() - self.theta)).clamp(-qmax * ap_rate, qmax * ap_rate)
            } else {
                (k * (gamma_cmd - self.gamma) - kd * self.d.gamma_dot).clamp(-qmax * ap_rate, qmax * ap_rate)
            };
            // Confort : facteur de charge limité à [0.4, 1.7] g sous AP ; en AP MAX, domaine de la loi normale
            let (nz_lo, nz_hi) = if perf { (0.0, nz_law * 0.95) } else { (0.4, 1.7) };
            if (self.d.nz > nz_hi && pr > 0.0) || (self.d.nz < nz_lo && pr < 0.0) {
                pr = 0.0;
            }
            pitch_rate = pr;
            self.gamma_hold = None;

            let hdg_cmd = if let Some(f) = form { f.trk } else { match self.ap.lat {
                LatMode::Hdg | LatMode::Nav => self.ap.hdg_tgt,
                LatMode::Loc => {
                    if let Some((_, tla, tlo, h, _)) = self.approach {
                        let (e, n) = enu_offset(tla, tlo, self.lat, self.lon);
                        let hr = h.to_radians();
                        let cross = e * hr.cos() - n * hr.sin(); // à droite de l'axe
                        wrap360(h + (-cross / 40.0).clamp(-30.0, 30.0))
                    } else {
                        self.ap.hdg_tgt
                    }
                }
            } };
            // HDG tient le cap ; NAV, LOC et FORMATION tiennent la route sol (compensation du vent)
            let cur = if self.ap.lat == LatMode::Hdg && form.is_none() { self.hdg_deg() } else { self.track_deg() };
            let err = wrap180(hdg_cmd - cur);
            // AP MAX : inclinaison du virage en palier au facteur de charge maximal de la loi
            // Plané sans moteur : virages à 45° (spirale serrée de gestion d'énergie)
            let dead_stick = self.autoland.as_ref().is_some_and(|a| a.dead_stick);
            let bank_lim = if perf { (1.0 / (nz_law * 0.95)).acos().to_degrees().min(67.0) } else if dead_stick { 45.0 } else if mach > 3.0 { 35.0 } else { 30.0 };
            // Formation : boucle de route plus raide (tenue de poste latérale)
            let gain = if form.is_some() { 7.0 } else if perf { 3.0 } else { 2.0 };
            let bank_lim = if form.is_some() { bank_lim.max(45.0) } else { bank_lim };
            let phi_cmd = match form.and_then(|f| f.bank) {
                Some(b) => b,
                None => (err * gain).clamp(-bank_lim, bank_lim).to_radians(),
            };
            let rr = if perf || form.is_some() { 1.0 } else { 0.5 };
            roll_rate = (1.5 * wrap_pi(phi_cmd - self.phi)).clamp(-pmax * rr, pmax * rr);

            if self.ap.vert == VertMode::QHold && mach < 0.95 && self.alt < 35_000.0 * FT {
                self.ap.vert = VertMode::Alt;
                self.ap.alt_tgt_ft = (self.alt / FT / 1000.0).round() * 1000.0;
                self.msg(Level::Info, format!("DESCENTE TERMINÉE — PALIER {:.0} FT, SUBSONIQUE", self.ap.alt_tgt_ft));
            }
            if self.ap.vert == VertMode::Gs && agl < 60.0 && self.autoland.is_none() {
                self.ap.on = false;
                self.msg(Level::Caution, "AP OFF — MINIMUMS : ARRONDI MANUEL");
            }
        } else {
            // Manuel : autorité d'un avion d'arme lourd (≈10°/s en tangage, 55°/s en roulis en
            // subsonique), décroissante avec le Mach ; elle passe ensuite par l'inertie de la cellule
            // Vol d'essai LOW SPEED : loi de manœuvre, autorité de tangage accrue (16 °/s)
            let q_auth = if self.test_mode && self.test_low_speed && mach < 1.5 { 16.0f64 } else { 10.0 };
            let qmax_m = q_auth.to_radians() / (1.0 + mach / 3.0) * hyd;
            let pmax_m = (55.0f64).to_radians() / (1.0 + mach / 4.0) * hyd;
            pitch_rate = pitch_in * qmax_m;
            // Loi normale, manche au neutre : tenue de la pente de trajectoire (compense la gravité
            // et la charge en virage) ; pente mémorisée au relâché du manche
            // (pente mémorisée seulement quand le pilote a la main : jamais pendant une récupération
            // automatique, sinon la loi ramènerait l'avion vers la pente du piqué)
            if self.gcas_active || self.on_ground {
                self.gamma_hold = None;
            }
            let neutral = pitch_in.abs() < 0.02 && !prot_off && self.fcs_lost.is_none() && !self.gcas_active && !self.on_ground && self.phi.abs() < 75f64.to_radians() && self.gamma.abs() < 60f64.to_radians();
            let hold_ok = !prot_off && self.fcs_lost.is_none() && !self.gcas_active && !self.on_ground && self.phi.abs() < 75f64.to_radians() && self.gamma.abs() < 60f64.to_radians();
            if neutral {
                let gref = *self.gamma_hold.get_or_insert(self.gamma);
                pitch_rate = (1.2 * (gref - self.gamma) - 0.9 * self.d.gamma_dot).clamp(-qmax_m, qmax_m);
            } else if hold_ok {
                // Manche actionné (commande de vitesse de tangage, tenue de trajectoire) : la consigne
                // de pente intègre l'ordre du manche ; au relâché l'avion rejoint la pente demandée
                // au lieu de revenir à la précédente (impulsions clavier efficaces). Consigne
                // gardée à moins de 10° de la pente réelle.
                let g0 = self.gamma_hold.unwrap_or(self.gamma) + pitch_in * qmax_m * dt;
                let w = 10f64.to_radians();
                self.gamma_hold = Some(g0.clamp(self.gamma - w, self.gamma + w).clamp(-60f64.to_radians(), 60f64.to_radians()));
            } else {
                self.gamma_hold = None;
            }
            // Protection de dernière limite (LOW SPEED, protections de rupture coupées) : au dernier
            // moment — le pilote va librement jusqu'au seuil ; dès qu'il le dépasse en tirant, le FCS
            // reprend le manche, tient l'avion au seuil et rend la main dès que c'est stable.
            // Seule sécurité anticipée : g qui atteindrait la rupture dans les 0,08 s
            let free = self.test_mode && self.test_low_speed && mach < 1.5 && self.guard_pct <= 1.0;
            let nz = self.d.nz;
            let rate = ((nz - self.guard_prev_nz) / dt.max(1e-4)).clamp(-20.0, 20.0);
            self.guard_prev_nz = nz;
            let lim = self.n_break().0 * self.guard_pct;
            if free && self.fcs_lost.is_none() {
                let nb = self.n_break().0;
                let over = nz > lim || nz + rate.max(0.0) * 0.08 > nb * 0.99;
                if !self.guard_active && over && pitch_in > 0.05 {
                    self.guard_active = true;
                    self.guard_clear_t = 0.0;
                    self.msg(Level::Warning, format!("PROTECTION DERNIERE LIMITE : MANCHE PRIS PAR LE FCS ({:.1} G, RUPTURE {:.1} G)", nz, self.n_break().0));
                }
                if self.guard_active {
                    // Tenue au seuil, sans à-coup
                    let tgt = lim * 0.995;
                    pitch_rate = (((tgt - nz) / tgt) * 4.0 * qmax_m).clamp(-2.0 * qmax_m, qmax_m.min(pitch_rate.max(0.0)));
                    if nz <= lim && rate <= 0.3 {
                        self.guard_clear_t += dt;
                    } else {
                        self.guard_clear_t = 0.0;
                    }
                    if self.guard_clear_t > 0.3 || pitch_in < 0.05 {
                        self.guard_active = false;
                        self.msg(Level::Info, "PROTECTION DERNIERE LIMITE : FCS STABLE, PILOTE A VOUS");
                    }
                }
            } else {
                self.guard_active = false;
            }
            roll_rate = roll_in * pmax_m;
        }
        // --- Auto-GCAS : récupération automatique avant impact (prioritaire sur le manche et l'AP) ---
        if !self.on_ground {
            let inhibit = !self.gcas_on || self.gear_down || self.autoland.is_some() || self.fcs_lost.is_some();
            // Dernier instant : marge calculée avec la ressource que la récupération peut réellement
            // tirer (limite structurale calculée, montée en g comprise). Tant qu'une récupération
            // reste possible, le pilote garde la main.
            // g réellement atteignable par la ressource : limite structurale calculée, autorité en
            // tangage de la récupération (vitesse de rotation) et portance maximale (incidence 20°)
            let n_struct = 1.0 + 0.85 * (self.n_recovery() - 1.0);
            let q_rate = (12.0f64).to_radians() / (1.0 + mach / 3.0) * hyd;
            let n_rate = 1.0 + 0.85 * q_rate * v / G0;
            let n_aero = q * S_WING * cla * 20f64.to_radians() / (mass * G0);
            let n_pred = n_struct.min(n_rate).min(n_aero).max(1.5);
            let (m, t) = if inhibit { (f64::INFINITY, f64::INFINITY) } else { self.gcas_margin(n_pred) };
            // Le pilote se dégage déjà (ailes à peu près à plat, ressource en cours) et sa propre
            // trajectoire passe : pas de déclenchement
            let pilot_ok = !self.gcas_active && self.phi.abs() < 45f64.to_radians() && self.d.nz > 1.3 && self.d.gamma_dot > 0.0 && self.gcas_margin(self.d.nz).0 > 0.0;
            let (m, t) = if pilot_ok { (m.max(1.0), t.max(1.0)) } else { (m, t) };
            self.gcas_t = t;
            self.gcas_m = m;
            if self.gcas_active && !self.gcas_on {
                self.gcas_active = false;
                self.gcas_ovr = false;
                if self.gcas_sb {
                    self.speedbrake = false;
                    self.gcas_sb = false;
                }
                self.msg(Level::Caution, "AUTO-GCAS OFF — RECUPERATION INTERROMPUE, PILOTE A VOUS");
            }
            if !self.gcas_active && !inhibit && m < 0.0 && self.gamma < -2f64.to_radians() {
                self.gcas_active = true;
                self.gcas_clear_t = 0.0;
                self.gcas_g_max = self.d.nz;
                self.ap.on = false;
                // Dernier instant : la récupération va au-delà de la loi normale (limite calculée)
                self.gcas_ovr = true;
                let n = self.n_recovery();
                self.msg(Level::Warning, format!("AUTO-GCAS : FLY UP — RECUPERATION IMPOSSIBLE AU-DELA : AILES A PLAT, RESSOURCE {n:.1} G (LIMITE CALCULEE)"));
            }
            if self.gcas_active {
                // En retard sur la loi normale : on dépasse les protections (jusqu'à 5 g) pour sauver l'avion
                let pmax_r = (35.0f64).to_radians() / (1.0 + mach / 6.0) * hyd;
                let qmax_r = (12.0f64).to_radians() / (1.0 + mach / 3.0) * hyd;
                roll_rate = (3.0 * wrap_pi(-self.phi)).clamp(-pmax_r, pmax_r);
                // Remise à plat DÉCHARGÉE (comme l'Auto-GCAS réel) : tirer sur le dos creuse le piqué ;
                // incidence ramenée vers ~0,3 g pendant le roulis, ressource seulement ailes presque à plat
                pitch_rate = if self.phi.abs() < 45f64.to_radians() {
                    qmax_r
                } else {
                    let a1g = mass * g / (q.max(1.0) * S_WING * cla);
                    ((0.3 * a1g - alpha) * 3.0 + self.d.gamma_dot).clamp(-qmax_r * 2.0, qmax_r)
                };
                self.gcas_g_max = self.gcas_g_max.max(self.d.nz);
                // Aérofreins et manette réduite en piqué rapide : le rayon de ressource diminue avec
                // le carré de la vitesse (gain de hauteur) ; rentrés dès que la vitesse redevient
                // utile (pente qui remonte ou vitesse modérée)
                let fast = self.d.keas > 380.0 && self.gamma < -8f64.to_radians();
                if fast && !self.speedbrake {
                    self.speedbrake = true;
                    self.gcas_sb = true;
                    self.throttle = self.throttle.min(0.3);
                    self.msg(Level::Info, "AUTO-GCAS : AEROFREINS SORTIS, MANETTE REDUITE (RAYON DE RESSOURCE)");
                } else if self.gcas_sb && (self.gamma > 0.0 || self.d.keas < 300.0) {
                    self.speedbrake = false;
                    self.gcas_sb = false;
                }
                // Basse énergie : la ressource a besoin de vitesse — pleine poussée, aérofreins rentrés
                if !fast && self.d.keas < 320.0 {
                    if self.throttle < self.thr_max() - 0.01 || self.speedbrake {
                        if !self.gcas_power {
                            self.msg(Level::Warning, "AUTO-GCAS : BASSE ENERGIE — PLEINE POUSSEE, AEROFREINS RENTRES");
                            self.gcas_power = true;
                        }
                        self.throttle = self.thr_max();
                        self.speedbrake = false;
                        self.gcas_sb = false;
                        self.ap.at_speedbrake = false;
                    }
                }
                let (m_ok, _) = self.gcas_margin(self.nz_law_max() * 0.95);
                if self.gamma > 3f64.to_radians() && m_ok > 150.0 {
                    self.gcas_clear_t += dt;
                } else {
                    self.gcas_clear_t = 0.0;
                }
                if self.gcas_clear_t > 1.5 {
                    self.gcas_active = false;
                    if self.gcas_sb {
                        self.speedbrake = false;
                        self.gcas_sb = false;
                    }
                    self.msg(Level::Info, format!("AUTO-GCAS : RECUPERATION TERMINEE ({:.1} G MAX) — PILOTE A VOUS", self.gcas_g_max));
                    // Pas de panne automatique : les pannes ne sont injectées que par l'opérateur
                    self.gcas_ovr = false;
                }
            }
        } else {
            self.gcas_active = false;
            self.gcas_ovr = false;
            if self.gcas_sb {
                self.speedbrake = false;
                self.gcas_sb = false;
            }
            self.gcas_t = f64::INFINITY;
        }
        // --- Auto recovery survitesse : prédiction de q sur 10 s (accélération et descente dans un
        // air plus dense) ; si la courbe atteint la rupture, ressource maximale sans dépasser la
        // droite de rupture des gouvernes (braquage < 95 % de la limite de charnière)
        {
            let vs = v * self.gamma.sin();
            let k = (2.0 * self.d.accel / v.max(30.0) - vs / 7_000.0).clamp(-0.5, 0.5);
            let q_rupt = Q_RUPTURE;
            let mut peak = 0.0f64;
            for (i, c) in self.osr_curve.iter_mut().enumerate() {
                let qi = (q * (k * i as f64).exp()).min(q_rupt * 1.6);
                *c = (qi / 1000.0) as f32;
                peak = peak.max(qi);
            }
            let enabled = self.gcas_on && !self.on_ground && self.autoland.is_none() && self.fcs_lost.is_none();
            if enabled && !self.osr_active && peak > 0.97 * q_rupt && k > 0.0 {
                self.osr_active = true;
                self.osr_clear_t = 0.0;
                self.ap.on = false;
                let n = self.n_recovery();
                self.msg(Level::Warning, format!("AUTO RECOVERY SURVITESSE : RESSOURCE {n:.1} G MAX SANS RUPTURE (STRUCTURE / GOUVERNES)"));
            }
            if self.osr_active {
                if !enabled {
                    self.osr_active = false;
                } else {
                    // Ailes à plat puis tirer au maximum ; le limiteur ci-dessous plafonne le braquage
                    let pmax_r = (35.0f64).to_radians() / (1.0 + mach / 6.0) * hyd;
                    roll_rate = (3.0 * wrap_pi(-self.phi)).clamp(-pmax_r, pmax_r);
                    pitch_rate = if self.phi.abs() < 70f64.to_radians() { qmax * 4.0 } else { 0.0 };
                    self.throttle = 0.0;
                    self.speedbrake = true;
                    if peak < 0.85 * q_rupt && k <= 0.0 {
                        self.osr_clear_t += dt;
                    } else {
                        self.osr_clear_t = 0.0;
                    }
                    if self.osr_clear_t > 2.0 {
                        self.osr_active = false;
                        self.speedbrake = false;
                        self.msg(Level::Info, format!("AUTO RECOVERY SURVITESSE TERMINEE — q {:.0} kPa, PILOTE A VOUS", q / 1000.0));
                    }
                }
            }
        }
        // Statistiques de la récupération automatique (panneau de l'horizon, bilan)
        {
            let kind = if self.gcas_active { 1 } else if self.osr_active { 2 } else { 0 };
            let r = &mut self.rec;
            if kind != 0 {
                if !r.active {
                    *r = RecStats { active: true, kind, alt0: self.alt, alt_min: self.alt, min_agl: self.d.agl, g_max: self.d.nz, q_max: q, done_age: f64::INFINITY, ..Default::default() };
                }
                r.kind = kind;
                r.t += dt;
                r.alt_min = r.alt_min.min(self.alt);
                r.min_agl = r.min_agl.min(self.d.agl);
                r.g_max = r.g_max.max(self.d.nz);
                r.q_max = r.q_max.max(q);
            } else if r.active {
                r.active = false;
                r.done_age = 0.0;
                let m = format!(
                    "BILAN {} : {:.1} S, PERTE {:.0} FT, SOL MINI {:.0} FT, {:.1} G MAX, q MAX {:.0} kPa",
                    if r.kind == 1 { "AUTO-GCAS" } else { "AUTO RECOVERY" },
                    r.t,
                    (r.alt0 - r.alt_min) / FT,
                    r.min_agl / FT,
                    r.g_max,
                    r.q_max / 1000.0
                );
                self.msg(Level::Info, m);
            } else {
                r.done_age += dt;
            }
        }
        // Réchauffage sondes coupé par air froid : givrage progressif
        if !self.pitot_heat && !self.on_ground && self.d.oat < -5.0 {
            let was = self.pitot_iced();
            self.pitot_ice += dt;
            if !was && self.pitot_iced() {
                self.msg(Level::Caution, "SONDES ANEMOMETRIQUES GIVREES — PITOT HEAT OFF (AIR DATA OVRD OU PITOT HEAT ON)");
            }
        } else {
            self.pitot_ice = (self.pitot_ice - dt * if self.pitot_heat { 3.0 } else { 0.5 }).max(0.0);
        }
        // Loi FBW : protection haute vitesse anticipatrice (q prévue à 8 s), cabré automatique
        // prioritaire sur le manche, sauf FBW OVERRIDE
        let mut fcs = Fcs { pitch_in, roll_in, q_pred: q, ..Default::default() };
        if !prot_off && !self.on_ground {
            let q_rate = (q - self.d.q) / dt.max(1e-3);
            let q_pred = q + q_rate.max(0.0) * 8.0;
            fcs.q_pred = q_pred;
            let over = (q_pred.max(q) - 0.80 * Q_LIMIT) / (0.12 * Q_LIMIT);
            if over > 0.0 {
                pitch_rate = pitch_rate.max(over.min(1.0) * 4f64.to_radians());
                fcs.hs_active = true;
            }
            // Pente de descente maximale, calculée : la ressource depuis la pente gamma à n_pull
            // (rayon V²/(g(n-1))) fait perdre R(1-cos gamma) ; la densité croît en descendant
            // (hauteur d'échelle 7 km) et q doit rester sous 90 % de la limite. Large en
            // subsonique / bas supersonique (ressource rapide), étroite en hypersonique.
            let q_now = q_pred.max(q);
            let n_pull = (1.0 + 0.6 * (self.n_recovery() - 1.0)).min(q * S_WING * cla * 15f64.to_radians() / (mass * g)).max(1.3);
            let dh_max = 7_000.0 * (0.90 * Q_LIMIT / q_now.max(1.0)).ln().max(0.0);
            let radius = v * v / (g * (n_pull - 1.0));
            let gamma_min = -(1.0 - (dh_max / radius).min(1.0)).acos().min(60f64.to_radians());
            fcs.gamma_min = gamma_min.to_degrees();
            if self.gamma < gamma_min + 0.5f64.to_radians() {
                let push_up = ((gamma_min + 0.5f64.to_radians() - self.gamma) * 1.5).min(4f64.to_radians());
                pitch_rate = pitch_rate.max(push_up);
                fcs.dive_active = true;
            }
        } else {
            fcs.gamma_min = -90.0;
        }
        // Gouvernes : limiteur de braquage en loi normale, rupture si les protections sont inhibées
        {
            let q_kpa = q / 1000.0;
            // Braquage d'élevons nécessaire : il dépend de l'incidence demandée (facteur de charge
            // visé / pression dynamique) — faible à forte q, important à basse vitesse —
            // plus la part de roulis
            let n_dem = 1.0 + v * pitch_rate.abs() / g;
            let alpha_dem = n_dem * mass * g / (q.max(1.0) * S_WING * cla);
            let d_pitch = (alpha_dem / 22f64.to_radians()) * 26.0;
            let d_cmd = d_pitch + (roll_rate / pmax.max(1e-6)).abs() * 14.0;
            fcs.defl_limit = if self.osr_active { (0.95 * systems::defl_destroy(q_kpa)).min(systems::DEFL_MAX) } else { systems::defl_limit_normal(q_kpa) };
            fcs.defl_cmd = d_cmd.min(systems::DEFL_MAX);
            if !self.on_ground {
                if (!prot_off && !test_free) || self.osr_active {
                    if d_cmd > fcs.defl_limit {
                        let k = fcs.defl_limit / d_cmd;
                        pitch_rate *= k;
                        roll_rate *= k;
                        fcs.defl_limited = true;
                        fcs.defl_cmd = fcs.defl_limit;
                    }
                    self.fcs_overload_t = 0.0;
                    self.osr_defl = (fcs.defl_cmd, systems::defl_destroy(q_kpa).min(90.0));
                } else if q_kpa * d_cmd.min(systems::DEFL_MAX) > systems::HINGE_LIMIT {
                    self.fcs_overload_t += dt;
                } else {
                    self.fcs_overload_t = (self.fcs_overload_t - dt).max(0.0);
                }
            }
        }
        // Vitesse gérée : la consigne suit la phase de vol (approche, basse altitude, croisière)
        // Approche ILS armée (reste vraie après la déconnexion AP aux minimums)
        let on_approach = self.approach.is_some() && (self.ap.lat == LatMode::Loc || matches!(self.ap.vert, VertMode::Gs | VertMode::Flare));
        if self.ap.at_on && self.ap.spd_managed && self.autoland.is_none() {
            let k = self.managed_keas(&air);
            self.ap.spd_keas = Some(k);
            if on_approach && !self.on_ground {
                if self.d.keas > k + 20.0 && self.throttle < 0.02 && !self.speedbrake {
                    self.speedbrake = true;
                    self.ap.at_speedbrake = true;
                } else if self.ap.at_speedbrake && self.d.keas < k + 5.0 {
                    self.speedbrake = false;
                    self.ap.at_speedbrake = false;
                }
                if agl < 9.0 {
                    self.ap.at_on = false;
                    self.throttle = 0.0;
                    if self.ap.at_speedbrake {
                        self.speedbrake = false;
                        self.ap.at_speedbrake = false;
                    }
                    self.msg(Level::Info, "RETARD, RETARD — A/THR OFF");
                }
            }
        }
        if self.ap.at_on {
            let tas_tgt = match (form, self.ap.spd_keas) {
                (Some(f), _) => f.tas,
                (None, Some(k)) => k * KT / (air.rho / RHO0).sqrt(),
                (None, None) => self.ap.mach_tgt * air.a,
            };
            let err_kt = (tas_tgt - v) / KT;
            // Formation : auto-manette vive et aérofreins automatiques (tenue de poste)
            let rate = if form.is_some() { (0.03 * err_kt - 0.25 * self.d.accel).clamp(-0.8, 0.8) } else { (0.006 * err_kt - 0.08 * self.d.accel).clamp(-0.3, 0.3) };
            self.throttle = (self.throttle + rate * dt).clamp(0.0, self.thr_max());
            if form.is_some() && !self.on_ground {
                if err_kt < -12.0 && self.throttle < 0.05 && !self.speedbrake {
                    self.speedbrake = true;
                    self.ap.at_speedbrake = true;
                } else if self.ap.at_speedbrake && err_kt > -3.0 {
                    self.speedbrake = false;
                    self.ap.at_speedbrake = false;
                }
            }
        }

        if !self.gcas_active {
            self.gcas_power = false;
        }
        // Aérofreins sortis par l'auto-manette : rentrés si l'A/THR est coupé (vitesse non gérée)
        if !self.ap.at_on && self.ap.at_speedbrake {
            self.speedbrake = false;
            self.ap.at_speedbrake = false;
        }
        // Alpha floor (loi normale, en vol, train rentré) : incidence > 15° — poussée maximale,
        // aérofreins rentrés, même A/THR coupé ; réarmé sous 10°
        if !prot_off && !self.on_ground && !self.gear_down && !test_free && self.autoland.is_none() && self.fcs_lost.is_none() {
            let a_deg = (self.theta - self.gamma).to_degrees();
            if a_deg > 15.0 {
                if !self.alpha_floor {
                    self.alpha_floor = true;
                    self.msg(Level::Warning, "ALPHA FLOOR — POUSSEE MAX, AEROFREINS RENTRES");
                }
                self.throttle = self.thr_max();
                self.speedbrake = false;
                self.ap.at_speedbrake = false;
            } else if a_deg < 10.0 && self.alpha_floor {
                self.alpha_floor = false;
                // Sortie : l'A/THR reprend la vitesse (300 KEAS au moins) sous AP ; sinon le pilote
                // doit réduire (poussée maximale verrouillée)
                if self.ap.on {
                    self.ap.at_on = true;
                    self.ap.spd_managed = false;
                    self.ap.spd_keas = Some(self.d.keas.max(300.0).round());
                    self.msg(Level::Info, format!("ALPHA FLOOR TERMINE — A/THR ON {:.0} KT", self.d.keas.max(300.0)));
                } else {
                    self.msg(Level::Caution, "ALPHA FLOOR TERMINE — POUSSEE MAX VERROUILLEE : REDUIRE");
                }
            }
        }
        // FCS perdus : plus aucune commande (manche, AP, récupérations) — vrille divergente
        if self.fcs_lost.is_some() {
            pitch_rate = self.lost_rates.0;
            roll_rate = self.lost_rates.1;
        }
        // --- Inertie de la cellule : les vitesses angulaires réelles suivent l'ordre de la loi
        // (2e ordre, amortissement 0,7). Pulsation selon la pression dynamique : réponse molle
        // à basse vitesse, vive à forte q (gouvernes efficaces), plus lente en hypersonique.
        let q_auth = (q / 12_000.0).clamp(0.0, 1.0);
        let wn = (1.6 + 4.4 * q_auth) / (1.0 + mach / 5.0);
        let z = 0.7;
        let (cmd_q, cmd_p) = (pitch_rate, roll_rate);
        if self.on_ground {
            self.rates = [0.0; 4];
        } else {
            let acc_q = wn * wn * (cmd_q - self.rates[0]) - 2.0 * z * wn * self.rates[2];
            let acc_p = wn * wn * (cmd_p - self.rates[1]) - 2.0 * z * wn * self.rates[3];
            self.rates[2] += acc_q * dt;
            self.rates[3] += acc_p * dt;
            self.rates[0] += self.rates[2] * dt;
            self.rates[1] += self.rates[3] * dt;
            pitch_rate = self.rates[0];
            roll_rate = self.rates[1];
        }
        // --- Turbulence : bruit filtré (rafale verticale, roulis, tangage), amplitude selon la
        // masse d'air traversée ; la rafale verticale change l'incidence (bosses de facteur de charge)
        let tb = if self.on_ground { 0.0 } else { self.turb };
        for (i, (sig, tau)) in [(4.5 * tb, 1.4), (0.22 * tb, 0.6), (0.05 * tb, 0.7)].iter().enumerate() {
            let w = self.gauss();
            let n = &mut self.gust[i];
            *n += (-*n / tau) * dt + sig * (2.0 * dt / tau).sqrt() * w;
            if tb <= 0.0 {
                *n *= (1.0 - dt * 2.0).max(0.0);
            }
        }
        let k_rot = 1.0 / (1.0 + mach * 0.7);
        let alpha_gust = (self.gust[0] / v.max(30.0)).clamp(-0.12, 0.12);
        pitch_rate += self.gust[2] * k_rot;
        roll_rate += self.gust[1] * k_rot;

        // --- Assiette (loi de vol FBW : commande en vitesse de tangage, protections) ---
        if self.on_ground {
            // Rotation : efficacité des élevons selon la vitesse (rien sous ~120 KEAS)
            let keas_g = v * (air.rho / RHO0).sqrt() / KT;
            let auth = ((keas_g - 120.0) / 45.0).clamp(0.0, 1.0);
            if auth > 0.0 {
                self.theta += (pitch_rate * auth).max(-qmax) * dt;
            } else {
                self.theta -= 3f64.to_radians() * dt;
            }
            if pitch_rate <= 0.0 && v < 65.0 {
                self.theta -= 1.5f64.to_radians() * dt;
            }
            self.theta = self.theta.clamp(0.0, 13f64.to_radians());
            self.phi = 0.0;
            let steer = if self.nws_hi { 30f64 } else { 12f64 }.to_radians() * (1.0 - (v / 80.0)).max(0.08);
            self.psi += roll_in * steer * dt;
        } else {
            self.theta += pitch_rate * dt;
            // Récupérations automatiques : 90 % de la rupture calculée (masse, température), même FBW OVRD ;
            // loi normale : jamais au-delà de cette même marge
            let recov = self.gcas_active || self.gcas_ovr || self.osr_active;
            let n_rec = self.n_recovery();
            let nmax = if recov {
                n_rec
            } else if test_free && self.guard_active {
                self.n_break().0 * self.guard_pct
            } else if test_free {
                self.n_break().0 * 1.4
            } else {
                self.nz_law_max().min(n_rec)
            };
            // Incidence donnant nmax (portance linéaire), corrigée par le g mesuré : le modèle linéaire
            // sous-estime la portance réelle (effet de sol, rafales, composante de poussée) ; la
            // correction intégrale garantit que la récupération ne dépasse pas sa cible
            let ge_l = (1.0 - agl.max(0.0) / 22.0).clamp(0.0, 1.0);
            let alpha_g = nmax * mass * g / (q.max(1.0) * S_WING * cla * (1.0 + 0.22 * ge_l * ge_l + 0.06 * ge_l));
            if self.d.nz > nmax {
                // Dépassement : on réduit l'incidence autorisée (correction rapide)
                self.nz_trim = (self.nz_trim - (self.d.nz - nmax) / nmax * 6.0 * dt).max(0.4);
            } else {
                // Sinon retour lent vers le modèle (jamais au-delà : pas d'emballement)
                self.nz_trim += (1.0 - self.nz_trim) * (0.5 * dt).min(1.0);
            }
            let alpha_g = alpha_g * self.nz_trim;
            let mut amax = alpha_g.min(20f64.to_radians());
            if recov {
                // incidence bornée par le facteur de charge de la récupération
            } else if prot_off {
                amax = 25f64.to_radians();
            } else if self.eng.scram == ScramState::Lit {
                // Loi FBW : protection d'incidence de l'entrée d'air (plus stricte sous AP)
                // (sous le seuil de désamorçage de 8°, même en performances maximales)
                let lim: f64 = if self.ap.on { 6.5 } else { 7.5 };
                amax = amax.min(lim.to_radians());
            }
            // Incidence négative : facteur de charge limite -2 g (au plus -12°) ; entrée d'air du
            // statoréacteur allumé : -4° (désamorçage)
            let a_neg = (2.0 * mass * g / (q.max(1.0) * S_WING * cla)).min(12f64.to_radians());
            let amin = if prot_off {
                -15f64.to_radians()
            } else if self.eng.scram == ScramState::Lit {
                -(4f64.to_radians()).min(a_neg)
            } else {
                -a_neg
            };
            let unclamped = self.theta;
            self.theta = self.theta.clamp(self.gamma + amin, self.gamma + amax);
            fcs.alpha_limit_active = (unclamped - self.theta).abs() > 1e-6 && !prot_off;
            fcs.alpha_max = amax.to_degrees();
            fcs.alpha_min = amin.to_degrees();
            fcs.nz_max = if prot_off || (test_free && !recov) { self.n_break().0 } else { nmax };
            fcs.inlet_protect = self.eng.scram == ScramState::Lit && !prot_off;
            // Roulis libre sur 360° (tonneau) : angle ramené dans ]-180°, 180°]
            self.phi = wrap_pi(self.phi + roll_rate * dt);
        }
        // Gouvernes : élevons (tangage + roulis différentiel) et dérives (lacet), en degrés
        fcs.pitch_rate = pitch_rate.to_degrees();
        fcs.roll_rate = roll_rate.to_degrees();
        let pitch_def = (pitch_rate / qmax.max(1e-6)).clamp(-1.0, 1.0) * 18.0 + (alpha_trim_hint(self) * 0.3);
        let roll_def = (roll_rate / pmax.max(1e-6)).clamp(-1.0, 1.0) * 14.0;
        fcs.elevon_l = (-pitch_def + roll_def).clamp(-30.0, 30.0);
        fcs.elevon_r = (-pitch_def - roll_def).clamp(-30.0, 30.0);
        let asym_y = (self.eng.t_side[0] - self.eng.t_side[1]) / 240_000.0;
        fcs.rudder = (self.yaw_trim * 15.0 - asym_y * 10.0 + self.rudder_in * 25.0).clamp(-25.0, 25.0);
        self.fcs = fcs;
        // Lacet : poussée dissymétrique des turbines et compensateur YAW TRIM
        let asym = (self.eng.t_side[0] - self.eng.t_side[1]) / 240_000.0;
        if self.auto_trim && !self.on_ground {
            let want = (-asym * 2.5).clamp(-1.0, 1.0);
            self.yaw_trim += (want - self.yaw_trim).clamp(-0.2 * dt, 0.2 * dt);
        }
        // Palonnier en vol : lacet seul (pas de roulis induit), efficacité réduite avec le Mach
        let pedal = if self.on_ground { 0.0 } else { self.rudder_in * 4.0 };
        let yaw_rate = (asym * 2.5 + self.yaw_trim * 1.0 + pedal).to_radians() / (1.0 + mach);
        if self.tas > 5.0 {
            self.psi += yaw_rate * dt;
        }
        if self.jolt > 0.0 {
            self.jolt -= dt;
            self.phi += (self.jolt * 37.0).sin() * 0.02;
        }
        let alpha_now = if self.on_ground { self.theta } else { self.theta - self.gamma };
        let alpha = alpha_now + if self.on_ground { 0.0 } else { alpha_gust };

        // --- Aérodynamique ---
        let a_stall = 20f64.to_radians();
        let mut cl = if alpha <= a_stall { cla * alpha } else { cla * a_stall * (1.0 - (alpha - a_stall) * 2.0).max(0.3) };
        if self.fcs_lost.is_some() {
            cl *= 0.45;
        }
        // Effet de sol (aile delta, envergure ~20 m) : coussin d'air sous une demi-envergure,
        // portance accrue et traînée induite réduite — l'avion « flotte » à l'arrondi
        let ge = if self.on_ground { 0.0 } else { (1.0 - agl.max(0.0) / 22.0).clamp(0.0, 1.0) };
        cl *= 1.0 + 0.22 * ge * ge + 0.06 * ge;
        let k_ind = if mach < 0.9 { 0.22 } else { (1.0 / cla).max(0.3) } * (1.0 - 0.35 * ge);
        let keas = v * (air.rho / RHO0).sqrt() / KT;
        let mut cd = cd0(mach) + k_ind * cl * cl + 0.015 * self.gear_pos;
        if self.speedbrake {
            cd += if mach < 2.0 { 0.025 } else { 0.012 };
        }
        let lift = q * S_WING * cl;
        let drag = q * S_WING * cd;

        // --- Propulsion ---
        let thrust = self.engines(dt, mach, &air, q, alpha);
        // Poussée retrouvée : plus de relance en attente
        if self.eng.scram == ScramState::Lit || self.eng.ram == RamState::Lit || self.eng.side.iter().any(|s| *s == TurbState::Running) {
            self.fadec_armed = false;
        }
        self.fadec_relight(dt);

        // --- Dynamique du point matériel ---
        let gamma_prev = self.gamma;
        let vert_force = lift + thrust * alpha.sin();
        if self.on_ground {
            let n = (mass * g - vert_force).max(0.0);
            let mu = if self.brakes { 0.42 } else { 0.018 };
            let fric = if self.tas > 0.05 { mu * n } else { 0.0 };
            let acc = (thrust * alpha.cos() - drag - fric) / mass;
            self.tas = (self.tas + acc * dt).max(0.0);
            if self.tas < 0.05 && thrust < mu * n {
                self.tas = 0.0;
            }
            self.gamma = 0.0;
            self.alt = elev;
            // Annonces de course au décollage (VR selon la masse : CL de rotation ~ 9° d'incidence)
            let vr = self.vr_keas();
            let accel = acc > 0.5 && self.throttle > 0.5;
            let call = |bit: u8, c: &mut Self, txt: String| {
                if c.to_calls & bit == 0 {
                    c.to_calls |= bit;
                    c.msg(Level::Info, txt);
                }
            };
            if accel && keas > 100.0 {
                call(1, self, "100 KT — MOTEURS STABLES, PARAMETRES VERIFIES".into());
            }
            if accel && keas > vr - 10.0 {
                call(2, self, format!("V1 ({:.0} KEAS) — DECISION : DECOLLAGE CONTINUE", vr - 10.0));
            }
            if accel && keas > vr {
                call(4, self, format!("ROTATE ({vr:.0} KEAS) — ASSIETTE 10 DEG"));
            }
            if keas < 30.0 {
                self.to_calls &= !7;
            }
            // Tail strike : assiette > 12° roues au sol
            if self.theta > 12f64.to_radians() && keas > 80.0 && self.to_calls & 16 == 0 {
                self.to_calls |= 16;
                self.jolt = 0.6;
                self.msg(Level::Warning, "TAIL STRIKE — CONTACT ARRIERE DU FUSELAGE AVEC LA PISTE");
            }
            // Vent de travers : effet girouette (le nez part au vent), à contrer au palonnier/roulette
            if !self.ap.on && self.tas > 15.0 {
                let (we, wn) = self.wind;
                let cross = we * self.psi.cos() - wn * self.psi.sin(); // vent venant de gauche > 0
                let k = ((self.tas - 15.0) / 40.0).clamp(0.0, 1.0) * (1.0 - ((self.tas - 70.0) / 30.0).clamp(0.0, 1.0) * 0.6);
                self.psi -= (cross * 0.0004 * k).clamp(-0.004, 0.004) * dt;
            }
            if vert_force > mass * g && self.theta > 0.02 {
                self.on_ground = false;
                self.gamma = 0.002;
                self.msg(Level::Info, format!("DÉCOLLAGE — LIFTOFF {keas:.0} KEAS"));
                self.to_calls &= !(32 | 16);
            }
            if self.tas > 15.0 && !AIRPORTS.iter().any(|a| a.on_runway(self.lat, self.lon)) {
                self.crash("SORTIE DE PISTE");
            }
        } else {
            let acc = (thrust * alpha.cos() - drag) / mass - g * self.gamma.sin();
            self.tas = (self.tas + acc * dt).max(1.0);
            if self.to_calls & 32 == 0 && self.to_calls & 4 != 0 && self.d.vs > 2.0 && agl > 10.0 {
                self.to_calls |= 32;
                self.msg(Level::Info, if self.gear_down { "POSITIVE RATE — TRAIN SUR RENTREE (G)" } else { "POSITIVE RATE" });
            }
            let v = self.tas;
            self.gamma += (vert_force * self.phi.cos() / (mass * v) - (g / v - v / r) * self.gamma.cos()) * dt;
            self.psi += vert_force * self.phi.sin() / (mass * v * self.gamma.cos().abs().max(0.05)) * dt;
            // Passage par la verticale (looping, renversement) : la trajectoire continue sur le dos
            // — pente réfléchie, cap retourné, inclinaison +180° ; l'incidence est conservée
            use std::f64::consts::{FRAC_PI_2, PI};
            if self.gamma > FRAC_PI_2 || self.gamma < -FRAC_PI_2 {
                let a = self.theta - self.gamma;
                self.gamma = if self.gamma > 0.0 { PI - self.gamma } else { -PI - self.gamma };
                self.psi += PI;
                self.phi = wrap_pi(self.phi + PI);
                self.theta = self.gamma + a;
            }
        }
        self.psi = self.psi.rem_euclid(std::f64::consts::TAU);

        // --- Navigation ---
        let v = self.tas;
        self.alt += v * self.gamma.sin() * dt;
        let gs = v * self.gamma.cos();
        // Dérive : l'avion se déplace avec la masse d'air (pas au sol)
        let (we, wn) = if self.on_ground { (0.0, 0.0) } else { self.wind };
        self.lat += ((gs * self.psi.cos() + wn) / r * dt).to_degrees();
        self.lon += ((gs * self.psi.sin() + we) / (r * self.lat.to_radians().cos().max(0.01)) * dt).to_degrees();
        if self.lat.abs() > 89.5 {
            self.lat = self.lat.signum() * (179.0 - self.lat.abs());
            self.lon += 180.0;
            self.psi = (self.psi + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU);
        }
        self.lon = wrap180(self.lon);

        // --- Train, thermique ---
        let gt = if self.gear_down { 1.0 } else { 0.0 };
        if self.gear_alt {
            self.gear_pos = (self.gear_pos + dt / 20.0).min(1.0);
        } else if !self.fails.has(Fail::GearJam) {
            self.gear_pos += (gt - self.gear_pos).clamp(-dt / 8.0, dt / 8.0);
        }
        let teq = skin_equilibrium(self.alt, v);
        self.skin_temp += (teq - self.skin_temp) * (dt / 15.0).min(1.0);
        // Très haute vitesse en air dense : vitres et moteurs au-delà de leur tenue thermique
        {
            let skin_c = self.skin_temp - 273.15;
            self.win_temp += (skin_c * 0.98 - self.win_temp) * (dt / 20.0).min(1.0);
            if self.win_temp > 1_150.0 {
                self.win_hot_t += dt * (1.0 + (self.win_temp - 1_150.0) / 50.0);
            } else {
                self.win_hot_t = (self.win_hot_t - dt * 0.3).max(0.0);
            }
            if self.win_state == 0 && self.win_hot_t > 25.0 {
                self.win_state = 1;
                self.msg(Level::Warning, format!("VITRES FISSUREES — SURCHAUFFE {:.0} C : REDUIRE LE MACH OU MONTER", self.win_temp));
            }
            if self.win_state == 1 && self.win_temp > 1_210.0 && self.win_hot_t > 60.0 {
                self.win_state = 2;
                self.msg(Level::Warning, "VITRE AVANT ROMPUE — BAIE AVIONIQUE EXPOSEE, DONNEES AIR DEGRADEES");
            }
            // Moteurs : nacelles et chambres chauffées par la cellule, usure accélérée
            let x = ((skin_c - 1_150.0) / 100.0).max(0.0);
            if x > 0.0 {
                self.eng.health = (self.eng.health - dt * 0.0015 * x).max(0.0);
                if !self.eng_hot_warned {
                    self.eng_hot_warned = true;
                    self.msg(Level::Caution, format!("SURCHAUFFE MOTEURS — PEAU {skin_c:.0} C : RISQUE DE FEU, REDUIRE LE MACH OU MONTER"));
                }
            } else if skin_c < 1_100.0 {
                self.eng_hot_warned = false;
            }
        }

        // --- Dérivées pour l'affichage ---
        self.d = Derived {
            mach: v / air.a,
            q,
            keas,
            alpha,
            nz: vert_force / (mass * g),
            vs: v * self.gamma.sin(),
            agl: self.alt - elev,
            elev,
            thrust,
            drag,
            oat: air.t - 273.15,
            accel: if self.on_ground { 0.0 } else { (thrust * alpha.cos() - drag) / mass - g * self.gamma.sin() },
            gamma_dot: (self.gamma - gamma_prev) / dt,
        };
        self.max_mach = self.max_mach.max(self.d.mach);
        self.max_alt = self.max_alt.max(self.alt);
        if !self.on_ground {
            self.g_max = self.g_max.max(self.d.nz);
            self.g_min = self.g_min.min(self.d.nz);
        }

        // --- Contact sol / limites ---
        if !self.on_ground && self.alt <= elev {
            if let Some(c) = self.fcs_lost.clone() {
                self.crash(&format!("IMPACT — AVION INCONTROLABLE APRES {c}"));
                return;
            }
            self.touchdown(elev);
        }
        if q > Q_RUPTURE {
            self.crash("RUPTURE STRUCTURELLE — PRESSION DYNAMIQUE EXCESSIVE");
        }
        let (nb_pos, nb_neg) = self.n_break();
        if self.fcs_lost.is_none() && (self.d.nz > nb_pos || self.d.nz < nb_neg) {
            let n = self.d.nz;
            self.lose_fcs(format!("RUPTURE STRUCTURELLE — FACTEUR DE CHARGE {n:+.1} G (LIMITE CALCULEE {nb_pos:+.1} / {nb_neg:+.1} G)"));
        }
        if self.skin_temp - 273.15 > 1400.0 {
            self.crash("DÉFAILLANCE THERMIQUE DE LA STRUCTURE");
        }
        if self.fcs_lost.is_none() && self.fcs_overload_t > 1.5 {
            self.lose_fcs("DESTRUCTION DES GOUVERNES (FCS) — CHARGE AÉRODYNAMIQUE EXCESSIVE".into());
        }
        // Paroi au-delà de la limite de rupture : compte à rebours (8 s) avant la rupture
        let over = (self.eng.ram == RamState::Lit && self.eng.ram_wall > systems::RAM_WALL_BURST) || (self.eng.scram == ScramState::Lit && self.eng.scram_wall > systems::SCRAM_WALL_BURST);
        if over && !self.eng.combustor_failed {
            if self.eng.burst_t == 0.0 {
                let which = if self.eng.ram == RamState::Lit { "STATO" } else { "SCRAM" };
                self.msg(Level::Warning, format!("PAROI {which} AU-DELA DE LA LIMITE — RUPTURE DANS 20 S : REDUIRE LA MANETTE"));
            }
            self.eng.burst_t += dt;
            if self.eng.burst_t > 20.0 {
                self.eng.burst_now = true;
            }
        } else {
            self.eng.burst_t = (self.eng.burst_t - dt * 0.5).max(0.0);
        }
        // Rupture de la chambre commune : les deux moteurs sont détruits d'un coup (la cellule survit)
        if std::mem::take(&mut self.eng.burst_now) && !self.eng.combustor_failed {
            let e = &mut self.eng;
            e.combustor_failed = true;
            e.health = 0.0;
            e.scram = ScramState::Off;
            e.ram = RamState::Off;
            e.t_scram = 0.0;
            e.t_ram = 0.0;
            e.side = [TurbState::Failed; 2];
            e.turb = TurbState::Failed;
            e.n2s = [0.0; 2];
            e.n2 = 0.0;
            self.jolt = 2.5;
            self.msg(Level::Warning, "RUPTURE DE LA CHAMBRE DE COMBUSTION — MOTEURS G ET D DETRUITS");
            self.msg(Level::Warning, "PLUS AUCUNE POUSSEE : VOL PLANE — EMERGENCY OVERRIDE (autoland plane) OU EJECTION");
        }
        // Centrale inertielle : sans attitude, pas de pilote automatique
        {
            let moving = !self.on_ground || self.tas > 1.0;
            let ev = self.ins.update(dt, self.elec.bus_ok, moving);
            for (l, m) in ev {
                self.msg(l, m);
            }
            if self.ap.on && !self.ins.att_ok() {
                self.ap.on = false;
                self.msg(Level::Warning, "AP DISCONNECT — PAS D'ATTITUDE INS");
            }
        }
        // APU : régime, protections ; sa génératrice compte parmi les génératrices en ligne
        {
            let oat = self.d.oat;
            let ev = self.apu.update(dt, self.alt / FT, self.d.mach, self.fuel > 0.0, oat);
            for (l, m) in ev {
                self.msg(l, m);
            }
            self.fuel = (self.fuel - self.apu.ff * dt).max(0.0);
        }
        // Circuit électrique : génératrices en ligne, sinon pile à combustible (H2/O2), sinon batterie
        let gens = (0..2)
            .filter(|&i| self.eng.side[i] == TurbState::Running && self.eng.n2s[i] > 0.55 && !self.fails.has(if i == 0 { Fail::GenL } else { Fail::GenR }))
            .count() as u32
            + self.apu.gen_online() as u32;
        let h2_use = self.elec.update(dt, gens, self.h2 > 0.0, self.skin_temp - 273.15, self.on_ground);
        // APU : arrêt automatique une fois les moteurs en marche et leurs génératrices en ligne
        if self.cold_start && self.apu.running() {
            let eng_gens = (0..2).filter(|&i| self.eng.side[i] == TurbState::Running && self.eng.n2s[i] > 0.55).count();
            if eng_gens == 2 {
                self.apu_off_t += dt;
                if self.apu_off_t > 8.0 {
                    let _ = self.apu.stop();
                    self.msg(Level::Info, "APU : ARRET AUTOMATIQUE — MOTEURS EN MARCHE, GENERATRICES EN LIGNE");
                }
            } else {
                self.apu_off_t = 0.0;
            }
        }
        self.h2 = (self.h2 - h2_use * dt).max(0.0);
        if self.elec.lost {
            self.crash("PERTE TOTALE D'ALIMENTATION ÉLECTRIQUE — LIAISON PERDUE");
        }
    }

    fn touchdown(&mut self, elev: f64) {
        let vs = self.tas * self.gamma.sin();
        let fpm = vs / FT * 60.0;
        let on_rwy = AIRPORTS.iter().any(|a| a.on_runway(self.lat, self.lon));
        self.alt = elev;
        if self.gear_pos < 0.99 {
            self.crash("ATTERRISSAGE TRAIN RENTRÉ");
        } else if !on_rwy {
            self.crash(if elev <= 1.0 { "IMPACT — HORS PISTE / OCÉAN" } else { "IMPACT — HORS PISTE" });
        } else if vs < -4.0 {
            self.crash(&format!("IMPACT {fpm:.0} FT/MIN — TRAIN DÉTRUIT"));
        } else if self.phi.abs() > 12f64.to_radians() {
            self.crash("SAILLAGE AILE — INCLINAISON EXCESSIVE AU TOUCHER");
        } else if self.d.keas > 260.0 {
            self.crash("ÉCLATEMENT PNEUS — VITESSE DE TOUCHER EXCESSIVE");
        } else {
            self.on_ground = true;
            self.gamma = 0.0;
            self.phi = 0.0;
            self.ap.on = false;
            // Facteur de charge à l'écrasement des amortisseurs (course ~0,25 s)
            let g_td = 1.0 + (-vs).max(0.0) / (G0 * 0.25);
            let (tdz, dev) = crate::airports::runway_under(self.lat, self.lon, self.hdg_deg()).map(|(_, _, len, ahead, cross)| (len - ahead, cross)).unwrap_or((0.0, 0.0));
            let (q, l) = Aircraft::landing_rating(fpm);
            self.last_landing = Some((fpm, g_td, self.d.keas, tdz, dev, 0.0));
            let zone = if tdz > 900.0 { " — HORS ZONE DE TOUCHER (LONG)" } else if tdz < 100.0 { " — COURT" } else { "" };
            self.msg(l, format!("TOUCHER DES ROUES : {fpm:.0} FT/MIN ({q}), {g_td:.2} G a {:.0} KEAS, {tdz:.0} M DU SEUIL, AXE {:.1} M {}{zone}", self.d.keas, dev.abs(), if dev > 0.0 { "D" } else { "G" }));
        }
    }

    fn engines(&mut self, dt: f64, mach: f64, air: &Air, q: f64, alpha: f64) -> f64 {
        // Limiteur FADEC : réduit la poussée près des limites de peau et de q (sauf override)
        let skin_c = self.skin_temp - 273.15;
        let mut lim = self.thr_max();
        if !self.ovr_engine {
            // Régulation thermique : le nez est tenu vers 1100 °C, sous le seuil d'alerte capteurs (1150 °C)
            lim = lim.min(1.0 - ((skin_c - 1060.0) / 70.0).clamp(0.0, 0.8));
            lim = lim.min(1.0 - ((q - 92_000.0) / 8_000.0).clamp(0.0, 0.8));
        }
        self.fadec_limit = lim;
        let th_cmd = self.throttle.min(lim);
        let oat_k = air.t;
        let ram_wall_t = systems::ram_wall(mach, th_cmd, oat_k);
        let scram_wall_t = systems::scram_wall(mach, th_cmd, oat_k, self.fails.has(Fail::ScramCool));
        let pump_fail = self.fails.has(Fail::FuelPump);
        let doors_jam = self.fails.has(Fail::InletJam);
        // Limite physique : au-delà du mélange stœchiométrique la poussée sature (~+37 % max)
        let th = if th_cmd <= 1.0 { th_cmd } else { 1.0 + 0.4 * (1.0 - (-(th_cmd - 1.0) / 0.4).exp()) };
        let overboost = (th - 1.0).max(0.0);
        // Carburant en excès (manette au-delà de la saturation) : chaleur et usure sans poussée
        let rich = (th_cmd - 1.0).max(0.0) - overboost;
        let ovr = self.ovr_engine;
        let sigma = air.rho / RHO0;
        let has_fuel = self.fuel > 0.0;
        let has_h2 = self.h2 > 0.0;
        let mut flameout = false;
        // Panne de pompe : débit JP-7 limité (turbines et stato plafonnés à ~60 %)
        let th_jp = if pump_fail { th.min(0.6) } else { th };
        let e = &mut self.eng;
        e.th_eff = th;
        let dt_door = if e.inlet_open { 0.0 } else { 1.0 };
        if !doors_jam {
            e.doors += (dt_door - e.doors).clamp(-dt / 6.0, dt / 6.0);
        }
        // Parois des chambres : cible selon le régime quand allumée, sinon équilibre avec l'air d'impact
        let cavity = air.t - 273.15 + (air.t * 0.2 * mach * mach).min(900.0) * 0.5;
        let rw = if e.ram == RamState::Lit { ram_wall_t } else if e.scram == ScramState::Lit { e.scram_wall * 0.75 } else { cavity };
        let sw = if e.scram == ScramState::Lit { scram_wall_t } else { cavity };
        // Inertie thermique des parois (~20 s) : le temps de voir monter la température et de réagir
        let (ram_before, scram_before) = (e.ram_wall, e.scram_wall);
        e.ram_wall += (rw - e.ram_wall) * (dt / 20.0).min(1.0);
        e.scram_wall += (sw - e.scram_wall) * (dt / 20.0).min(1.0);
        let mut ev_walls: Vec<(Level, String)> = Vec::new();
        for (name, before, now, caution) in [("STATO", ram_before, e.ram_wall, systems::RAM_WALL_CAUTION), ("SCRAM", scram_before, e.scram_wall, systems::SCRAM_WALL_CAUTION)] {
            if before <= caution && now > caution {
                ev_walls.push((Level::Caution, format!("PAROI {name} CHAUDE — REDUIRE LA MANETTE AVANT LA LIMITE DE RUPTURE")));
            }
        }
        let mut ev: Vec<(Level, String)> = ev_walls;

        // Turbines gauche / droite (turboréacteurs à PC)
        // Démarrage : 25 s avec l'air de l'APU (ou en vol, moulinet), 45 s au sol sans APU
        let start_time = if e.alert_start { 8.0 } else if self.apu.bleed_air() || !self.on_ground { 25.0 } else { 45.0 };
        let any_running = e.side.contains(&TurbState::Running);
        e.ab_frac = if any_running { ((th_jp - 0.8) / 0.2).clamp(0.0, 1.0) } else { 0.0 };
        for i in 0..2 {
            let n = ["L", "R"][i];
            match e.side[i] {
                TurbState::Starting => {
                    e.n2s[i] += dt / start_time * 0.62;
                    if e.sw[i] != EngSw::On {
                        e.side[i] = TurbState::Off;
                    } else if e.n2s[i] >= 0.62 {
                        e.side[i] = TurbState::Running;
                        ev.push((Level::Info, format!("ENG {n} : RALENTI STABILISÉ (IDLE) — N2 62%")));
                    }
                }
                TurbState::Running => {
                    let tgt = 0.62 + 0.38 * (th_jp / 0.8).min(1.0) + 0.08 * overboost;
                    e.n2s[i] += (tgt - e.n2s[i]) * (dt / 3.0).min(1.0);
                    if e.sw[i] == EngSw::Off {
                        e.side[i] = TurbState::Off;
                        ev.push((Level::Info, format!("ENG {n} : COUPURE (INTERRUPTEUR OFF)")));
                    }
                }
                TurbState::Off if e.sw[i] == EngSw::Motor && e.inlet_open => {
                    // Ventilation au démarreur, sans carburant ni allumage
                    e.n2s[i] += (0.25 - e.n2s[i]) * (dt / 4.0).min(1.0);
                }
                _ => {
                    let wm = (mach * 0.15).min(0.3);
                    e.n2s[i] += (wm - e.n2s[i]) * (dt / 5.0).min(1.0);
                }
            }
            if !has_fuel && matches!(e.side[i], TurbState::Running | TurbState::Starting) {
                e.side[i] = TurbState::Off;
                e.fadec_fault[i] = true;
                ev.push((Level::Warning, format!("EXTINCTION ENG {n} — PLUS DE CARBURANT")));
            }
            e.t_side[i] = if e.side[i] == TurbState::Running && e.inlet_open {
                let nf = ((e.n2s[i] - 0.62) / 0.38).clamp(0.0, 1.0).powf(1.5) * 0.92 + 0.08;
                let mf = (1.0 + 0.7 * mach.min(2.6)) * ((3.3 - mach) / 0.7).clamp(0.0, 1.0);
                120_000.0 * sigma.powf(0.75) * mf * nf * (1.0 + 0.65 * e.ab_frac) * (1.0 + 0.5 * overboost)
            } else {
                0.0
            };
        }
        // États agrégés (affichage, procédures)
        e.turb = if e.side.contains(&TurbState::Running) {
            TurbState::Running
        } else if e.side.contains(&TurbState::Starting) {
            TurbState::Starting
        } else if e.side.iter().all(|s| *s == TurbState::Failed) {
            TurbState::Failed
        } else {
            TurbState::Off
        };
        e.n2 = 0.5 * (e.n2s[0] + e.n2s[1]);
        e.t_turb = e.t_side[0] + e.t_side[1];
        let egt_tgt = if e.turb == TurbState::Running || e.turb == TurbState::Starting {
            if e.n2 < 0.2 {
                air.t - 273.15
            } else {
                // EGT régulée par le FADEC (air de refroidissement) : ~800 °C à pleine PC, sous la limite
                380.0 + 330.0 * ((e.n2 - 0.6) / 0.4).max(0.0) + 90.0 * e.ab_frac + (mach - 2.8).max(0.0) * 900.0
            }
        } else if e.doors < 0.5 {
            // Moulinet : l'air d'impact traverse la turbine arrêtée
            air.t - 273.15 + 30.0 * mach * mach
        } else {
            // Portes fermées : cavité isolée, simple échauffement par conduction
            air.t - 273.15 + 3.0 * mach * mach
        };
        e.egt += (egt_tgt - e.egt) * (dt / 2.0).min(1.0);
        if e.turb == TurbState::Running && mach > 3.2 {
            e.overtemp_t += dt;
            if !ovr && e.overtemp_t > 3.0 {
                // Protection FADEC : coupure automatique, réarmement requis
                for i in 0..2 {
                    if e.side[i] == TurbState::Running {
                        e.side[i] = TurbState::Off;
                        e.fadec_fault[i] = true;
                    }
                }
                e.turb = TurbState::Off;
                ev.push((Level::Warning, "FADEC : COUPURE TURBINES PAR SURCHAUFFE (M>3.2) — FADEC RESET REQUIS".into()));
            } else if ovr && e.overtemp_t > 25.0 {
                for i in 0..2 {
                    if e.side[i] == TurbState::Running {
                        e.side[i] = TurbState::Failed;
                    }
                }
                e.turb = TurbState::Failed;
                ev.push((Level::Warning, "SURCHAUFFE TURBINES SOUS OVERRIDE — MOTEURS DÉTRUITS".into()));
            }
        } else {
            e.overtemp_t = (e.overtemp_t - dt).max(0.0);
        }

        // Statoréacteur
        if e.ram == RamState::Lit {
            if mach < 1.8 || q < 10_000.0 || mach > 7.0 || !has_fuel {
                e.ram = RamState::Off;
                flameout = true;
                ev.push((Level::Warning, "EXTINCTION STATORÉACTEUR (FLAMEOUT)".into()));
            }
        }
        e.t_ram = if e.ram == RamState::Lit { th_jp * q * ram_k(mach) } else { 0.0 };
        if flameout {
            self.fadec_armed = true;
        }
        let rt = if e.ram == RamState::Lit { 600.0 + 1500.0 * th } else { air.t - 273.15 };
        e.ram_temp += (rt - e.ram_temp) * (dt / 1.5).min(1.0);

        // Superstatoréacteur
        let a_deg = alpha.to_degrees();
        e.scram_margin = ((8.0 - a_deg) / 8.0).min((q - 18_000.0) / 30_000.0).min(mach - 4.5).min(a_deg + 2.0).clamp(0.0, 1.0);
        match e.scram {
            ScramState::Lit => {
                if a_deg > 8.0 || a_deg < -2.0 || q < 18_000.0 || mach < 4.5 || !has_h2 {
                    e.scram = ScramState::Unstart;
                    e.unstart_t = 0.0;
                    self.jolt = 1.5;
                    ev.push((Level::Warning, format!("SCRAM UNSTART ! (AoA {a_deg:.1}°, q {:.0} kPa, M{mach:.2})", q / 1000.0)));
                }
            }
            ScramState::Unstart => {
                e.unstart_t += dt;
            }
            _ => {}
        }
        e.t_scram = if e.scram == ScramState::Lit { th * q * scram_k(mach) } else { 0.0 };

        // Usure en surrégime : rupture de la chambre quand la santé tombe à zéro
        let burning = e.scram == ScramState::Lit || e.ram == RamState::Lit || e.turb == TurbState::Running;
        if overboost > 0.0 && burning {
            let before = e.health;
            e.health = (e.health - (overboost + 1.5 * rich) * 0.003 * dt).max(0.0);
            for (lvl, l, msg) in [
                (0.5, Level::Caution, "USURE DES CHAMBRES : SURVEILLANCE — REDUIRE LE SURREGIME"),
                (0.3, Level::Caution, "ENGINE DEGRADED : USURE DES CHAMBRES ELEVEE (page MOTEURS)"),
                (0.15, Level::Warning, "RUPTURE DES CHAMBRES IMMINENTE — REDUIRE LA MANETTE"),
            ] {
                if before >= lvl && e.health < lvl {
                    ev.push((l, msg.into()));
                }
            }
            if e.health <= 0.0 && !e.combustor_failed {
                e.burst_now = true;
            }
        }

        // Débit carburant (Isp effectifs)
        // Isp : ~3800 s à sec, ~1900 s en pleine PC (ordre de grandeur J58)
        let isp_turb = 3800.0 + (1900.0 - 3800.0) * e.ab_frac;
        let mut ff = e.t_turb / (isp_turb * G0) + e.t_ram / (1600.0 * G0);
        if matches!(e.turb, TurbState::Running | TurbState::Starting) {
            ff += 0.25;
        }
        if !has_fuel {
            e.t_turb = 0.0;
            e.t_ram = 0.0;
        }
        e.fuel_flow = if has_fuel { ff } else { 0.0 };
        // Hydrogène liquide : Isp élevé, réservé au scramjet
        e.h2_flow = if has_h2 { e.t_scram / (3300.0 * G0) } else { 0.0 };
        if !has_h2 {
            e.t_scram = 0.0;
        }
        let total = e.t_turb + e.t_ram + e.t_scram;
        self.fuel = (self.fuel - self.eng.fuel_flow * dt).max(0.0);
        if self.fuel_dump {
            self.fuel = (self.fuel - 30.0 * dt).max(0.0);
            if self.fuel <= 0.0 {
                self.fuel_dump = false;
            }
        }
        let dump = if self.h2_dump { 40.0 } else { 0.0 } + if self.fails.has(Fail::H2Leak) { 6.0 } else { 0.0 };
        self.h2 = (self.h2 - (self.eng.h2_flow + dump) * dt).max(0.0);
        if self.h2 <= 0.0 && self.h2_dump {
            self.h2_dump = false;
            ev.push((Level::Info, "EMER H2 DUMP TERMINÉ — RÉSERVOIR H2 VIDE".into()));
        }
        self.events.extend(ev);
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Montée AP avec consigne d'altitude relevée de 1000 ft à l'approche de chaque palier : la
    /// vitesse verticale reste régulière (pas de mise en palier puis cabré à chaque incrément).
    #[test]
    fn ap_climb_increments_smooth() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 15_000.0 * FT;
        ac.tas = 230.0;
        ac.throttle = 1.0;
        ac.set_turbines(TurbState::Running, 1.0);
        ac.ap.on = true;
        ac.ap.at_on = true;
        ac.ap.mach_tgt = 0.75;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.ap.alt_tgt_ft = 16_000.0;
        let (mut vmin, mut vmax, mut steps) = (f64::MAX, 0.0f64, 0);
        let mut t = 0.0f64;
        while t < 900.0 && ac.ap.alt_tgt_ft < 25_000.0 {
            ac.step(1.0 / 60.0, 0.0, 0.0);
            t += 1.0 / 60.0;
            if ac.alt / FT > ac.ap.alt_tgt_ft - 600.0 {
                ac.ap.alt_tgt_ft += 1_000.0;
                steps += 1;
            }
            if t > 40.0 {
                vmin = vmin.min(ac.d.vs);
                vmax = vmax.max(ac.d.vs);
            }
        }
        println!("increments {steps} vs min {vmin:.1} max {vmax:.1} m/s t {t:.0}");
        assert!(ac.crashed.is_none() && steps >= 8);
        assert!(vmin > 0.6 * vmax, "vitesse verticale irreguliere : {vmin:.1} .. {vmax:.1}");
    }

    /// Démarrage réaliste : cold & dark -> batterie -> APU -> turbines (air APU) -> APU coupé.
    #[test]
    fn cold_dark_start_sequence() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.cold_and_dark();
        let run = |ac: &mut Aircraft, secs: f64| {
            for _ in 0..(secs * 120.0) as usize {
                ac.step(1.0 / 120.0, 0.0, 0.0);
            }
        };
        run(&mut ac, 1.0);
        assert!(!ac.elec.bus_ok && ac.crashed.is_none(), "avion eteint sans crash au sol");
        // Turbines refusées sans alimentation / sans air
        ac.cmd_turbine();
        assert!(ac.eng.side.iter().all(|s| *s == TurbState::Off));
        // Batterie, puis APU
        ac.elec.batt_sw = true;
        run(&mut ac, 1.0);
        assert!(ac.elec.bus_ok);
        assert!(ac.apu.start(0.0, ac.elec.bus_ok, true).is_ok());
        run(&mut ac, 40.0);
        assert!(ac.apu.bleed_air(), "APU disponible");
        // Turbines avec l'air de l'APU
        ac.cmd_turbine();
        run(&mut ac, 45.0);
        assert!(ac.eng.side.iter().all(|s| *s == TurbState::Running), "{:?}", ac.eng.side);
        // L'APU s'arrête tout seul, l'avion reste alimenté par les génératrices
        run(&mut ac, 40.0);
        assert!(!ac.apu.running(), "APU arrete automatiquement");
        assert!(ac.elec.bus_ok && ac.crashed.is_none());
    }

    /// Très haute vitesse en air dense (M11, q ~100 kPa) : vitres fissurées et surchauffe moteurs ;
    /// le FCS, plus robuste, tient une petite ressource à cette pression dynamique.
    #[test]
    fn window_overheat() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.alt = 30_000.0;
        let a = crate::atmosphere::isa(ac.alt);
        ac.tas = 11.0 * a.a;
        ac.skin_temp = skin_equilibrium(ac.alt, ac.tas);
        ac.win_temp = ac.skin_temp - 273.15;
        let dt = 1.0 / 120.0;
        let mut msgs = Vec::new();
        for _ in 0..(60 * 120) {
            // Vitesse et altitude maintenues (essai thermique)
            ac.alt = 30_000.0;
            ac.tas = 11.0 * a.a;
            ac.gamma = 0.0;
            ac.step(dt, 0.0, 0.0);
            msgs.extend(ac.events.drain(..).map(|(_, m)| m));
        }
        println!("{msgs:?}");
        assert!(ac.crashed.is_none(), "{:?}", ac.crashed);
        assert_eq!(ac.win_state, 1, "vitres {:.0} C", ac.win_temp);
        assert!(msgs.iter().any(|m| m.contains("SURCHAUFFE MOTEURS")));
    }

    /// Vol complet scripté : décollage, montée, stato, scram, Mach 10.
    #[test]
    fn profile() {
        let mut ac = Aircraft::new_on_runway(0);
        let dt = 1.0 / 120.0;
        let mut t = 0.0;
        let mut last_print = -100.0;
        ac.cmd_turbine();
        let mut phase = 0;
        while t < 4000.0 {
            let d = ac.d;
            let alt_ft = ac.alt / FT;
            let mut pitch = 0.0;
            match phase {
                0 => {
                    if ac.eng.turb == TurbState::Running {
                        ac.brakes = false;
                        ac.throttle = 1.0;
                        phase = 1;
                    }
                }
                1 => {
                    if d.keas > 170.0 {
                        pitch = if ac.theta < 10f64.to_radians() { 1.0 } else { 0.0 };
                    }
                    if !ac.on_ground && d.agl > 150.0 {
                        ac.cmd_gear();
                        ac.ap.on = true;
                        ac.ap.alt_tgt_ft = 35_000.0;
                        ac.ap.hdg_tgt = ac.hdg_deg();
                        phase = 2;
                    }
                }
                2 => {
                    if d.mach > 1.6 && alt_ft > 34_000.0 {
                        ac.ap.alt_tgt_ft = 50_000.0;
                    }
                    if d.mach > 2.05 && ac.eng.ram == RamState::Off {
                        ac.cmd_ram();
                    }
                    if ac.eng.ram == RamState::Armed && ac.ram_ignition_check().is_ok() {
                        ac.cmd_ram();
                    }
                    if ac.eng.ram == RamState::Lit {
                        ac.ap.alt_tgt_ft = 58_000.0;
                        if d.mach > 3.05 {
                            ac.cmd_turbine();
                            ac.cmd_inlet();
                            phase = 3;
                        }
                    }
                }
                3 => {
                    ac.ap.alt_tgt_ft = if d.mach < 3.5 { 58_000.0 } else if d.mach < 4.2 { 72_000.0 } else { 80_000.0 };
                    if d.mach > 4.0 && ac.eng.scram == ScramState::Off {
                        ac.cmd_scram();
                    }
                    if ac.eng.scram == ScramState::Armed && ac.scram_ignition_check().is_ok() {
                        ac.cmd_scram();
                        phase = 4;
                    }
                }
                4 => {
                    ac.ap.alt_tgt_ft = if d.mach < 6.0 { 88_000.0 } else if d.mach < 8.0 { 98_000.0 } else { 108_000.0 };
                    if d.mach > 10.0 && phase == 4 {
                        println!(">>> MACH 10 à t={t:.0}s  JP={:.0} H2={:.0} — croisière M10 possible ~{:.0} min", ac.fuel, ac.h2, ac.h2 / ac.eng.h2_flow.max(0.1) / 60.0);
                        phase = 5;
                    }
                }
                _ => {}
            }
            ac.step(dt, pitch, 0.0);
            for (_, m) in ac.events.drain(..) {
                println!("[{t:7.1}] {m}");
            }
            if let Some(c) = &ac.crashed {
                println!("CRASH {c}");
                break;
            }
            if t - last_print >= 30.0 {
                last_print = t;
                println!(
                    "t={t:6.0} ph={phase} M={:5.2} alt={:7.0}ft keas={:4.0} q={:5.1}k a={:5.1} g={:4.2} T={:4.0}kN D={:4.0}kN fuel={:5.0} skin={:5.0}C",
                    d.mach, alt_ft, d.keas, d.q / 1000.0, d.alpha.to_degrees(), d.nz, d.thrust / 1000.0, d.drag / 1000.0, ac.fuel, ac.skin_temp - 273.15
                );
            }
            if phase == 5 || ac.fuel <= 0.0 {
                break;
            }
            t += dt;
        }
        assert!(ac.crashed.is_none());
    }

    fn run(ac: &mut Aircraft, max_t: f64, until: impl Fn(&Aircraft) -> bool) -> f64 {
        let dt = 1.0 / 120.0;
        let mut t = 0.0;
        let mut lp = -100.0;
        while t < max_t && !until(ac) && ac.crashed.is_none() {
            let cmd = ac.autoflight().unwrap_or((0.0, 0.0));
            ac.step(dt, cmd.0, cmd.1);
            for (_, m) in ac.events.drain(..) {
                println!("[{t:6.1}] {m}");
            }
            if t - lp > 20.0 {
                lp = t;
                println!("t={t:5.0} keas={:4.0} agl={:6.0}ft vs={:5.0}fpm thr={:.2} hdg={:3.0} gear={:.1}", ac.d.keas, ac.d.agl / FT, ac.d.vs / FT * 60.0, ac.throttle, ac.hdg_deg(), ac.gear_pos);
            }
            t += dt;
        }
        t
    }

    /// Autoland en configuration manuelle : l'horizon demande train et aérofreins ; opérateur qui
    /// répond → posé ; opérateur absent → remise des gaz « TRAIN NON SORTI », sans crash.
    #[test]
    fn autoland_operator_config() {
        use crate::airports::AIRPORTS;
        let edw = AIRPORTS.iter().position(|a| a.icao == "KEDW").unwrap();
        for respond in [true, false] {
            let mut ac = Aircraft::new_on_runway(0);
            ac.auto_config = false;
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = 10_000.0 * FT;
            ac.tas = 160.0;
            ac.set_turbines(TurbState::Running, 0.6);
            ac.engage_autoland(edw).unwrap();
            let (mut cued_gear, mut cued_sb, mut ga) = (false, false, false);
            let dt = 1.0 / 120.0;
            let mut t = 0.0;
            while t < 3_000.0 && ac.autoland.is_some() && ac.crashed.is_none() && !ga {
                let c = ac.autoflight().unwrap_or((0.0, 0.0));
                cued_gear |= ac.cue_gear;
                cued_sb |= ac.cue_sb.is_some();
                if respond {
                    if ac.cue_gear && !ac.gear_down {
                        ac.cmd_gear();
                    }
                    if let Some(x) = ac.cue_sb {
                        ac.speedbrake = x;
                    }
                }
                ac.step(dt, c.0, c.1);
                for (_, m) in ac.events.drain(..) {
                    ga |= m.contains("TRAIN NON SORTI");
                }
                t += dt;
            }
            println!("operateur={respond} : demande train {cued_gear}, aerofreins {cued_sb}, remise des gaz {ga}, sol {}, crash {:?}", ac.on_ground, ac.crashed);
            assert!(cued_gear && ac.crashed.is_none());
            if respond {
                assert!(ac.on_ground);
            } else {
                assert!(ga && !ac.gear_down);
            }
        }
    }

    /// Essai : Mach 11 en croisière scram, plafond selon le couloir de q.
    #[test]
    #[ignore]
    fn probe_mach11() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 98_000.0 * FT;
        ac.tas = 8.0 * isa(ac.alt).a;
        ac.set_turbines(TurbState::Off, 0.0);
        ac.eng.inlet_open = false;
        ac.eng.ram = RamState::Lit;
        ac.eng.scram = ScramState::Lit;
        ac.ap.on = true;
        ac.ap.vert = VertMode::Alt;
        ac.ap.alt_tgt_ft = 98_000.0;
        ac.ap.at_on = true;
        ac.ap.mach_tgt = 11.0;
        for k in 0..(1_500 * 120) {
            let m = ac.d.mach;
            ac.ap.alt_tgt_ft = std::env::var("ALT").ok().and_then(|x| x.parse().ok()).unwrap_or(if m < 8.0 { 98_000.0 } else if m < 9.5 { 108_000.0 } else { 118_000.0 });
            ac.step(1.0 / 120.0, 0.0, 0.0);
            if ac.crashed.is_some() { println!("CRASH {:?}", ac.crashed); break; }
            if k % (60 * 120) == 0 {
                println!("t={:4}s M{:.2} FL{:.0} q {:.0} kPa peau {:.0}C T {:.0} D {:.0} kN H2 {:.0} kg thr {:.2} scram {:?} wall {:.0}", k / 120, ac.d.mach, ac.alt / FT / 100.0, ac.d.q / 1000.0, ac.skin_temp - 273.15, ac.d.thrust / 1000.0, ac.d.drag / 1000.0, ac.h2, ac.throttle, ac.eng.scram, ac.eng.scram_wall);
            }
        }
    }

    #[test]
    fn autoland_runway_choice() {
        use crate::airports::AIRPORTS;
        let sfo = AIRPORTS.iter().position(|a| a.icao == "KSFO").unwrap();
        let a = &AIRPORTS[sfo];
        let idents: Vec<String> = a.runways().iter().enumerate().flat_map(|(k, r)| [a.runway_ident(k, r.hdg), a.runway_ident(k, r.hdg + 180.0)]).collect();
        println!("KSFO : {idents:?}");
        assert_eq!(idents.len(), 8);
        // Piste du plan de vol (magnétique) prioritaire : 28L = la plus au sud des deux parallèles 28
        let al = crate::autoflight::Autoland::new(sfo, 37.0, -122.0, "28L", (0.0, 0.0));
        let al_r = crate::autoflight::Autoland::new(sfo, 37.0, -122.0, "28R", (0.0, 0.0));
        println!("28L seuil {:.4},{:.4} cap {:.0} / 28R seuil {:.4},{:.4}", al.thr_lat, al.thr_lon, al.hdg, al_r.thr_lat, al_r.thr_lon);
        assert_eq!(al.rwy, "28L");
        assert!((al.hdg - 298.0).abs() < 1.0 && al.thr_lat < al_r.thr_lat);
        let al = crate::autoflight::Autoland::new(sfo, 37.0, -122.0, "19R", (0.0, 0.0));
        assert_eq!(al.rwy, "19R");
        // Sans préférence : face à un vent d'ouest de 20 kt (vers l'est)
        let al = crate::autoflight::Autoland::new(sfo, 37.62, -122.0, "", (10.0, 0.0));
        println!("vent d'ouest : piste {}", al.rwy);
        assert!(al.rwy.starts_with("30"), "cap vrai 298 face au vent d'ouest");
        // Atterrissage complet sur la piste 17 du lac sec d'Edwards
        let edw = AIRPORTS.iter().position(|a| a.icao == "KEDW").unwrap();
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 12_000.0 * FT;
        ac.tas = 160.0;
        ac.set_turbines(TurbState::Running, 0.6);
        ac.rwy_pref = "17".into();
        ac.engage_autoland(edw).unwrap();
        let rwy = ac.autoland.as_ref().unwrap().rwy.clone();
        run(&mut ac, 3000.0, |a| a.autoland.is_none());
        println!("piste {rwy} crash={:?} sol={}", ac.crashed, ac.on_ground);
        assert_eq!(rwy, "17");
        assert!(ac.crashed.is_none() && ac.on_ground);
    }

    #[test]
    fn autoland_and_takeoff() {
        // Décollage auto depuis Palmdale
        let mut ac = Aircraft::new_on_runway(0);
        ac.set_turbines(TurbState::Running, 0.62);
        ac.engage_takeoff(12_000.0).unwrap();
        run(&mut ac, 600.0, |a| a.alt / FT > 11_500.0 && a.autotakeoff.is_none());
        assert!(ac.crashed.is_none(), "{:?}", ac.crashed);
        // Autoland à Edwards depuis la position courante
        let edw = crate::airports::AIRPORTS.iter().position(|a| a.icao == "KEDW").unwrap();
        ac.engage_autoland(edw).unwrap();
        run(&mut ac, 3000.0, |a| a.autoland.is_none());
        println!("crash={:?} sol={} tas={:.1}", ac.crashed, ac.on_ground, ac.tas);
        assert!(ac.crashed.is_none(), "{:?}", ac.crashed);
        assert!(ac.on_ground && ac.tas < 3.0);
    }

    #[test]
    fn combustor_wear_gives_time_and_kills_both_engines() {
        // Scramjet à Mach 9,8, FADEC inhibé, manette à fond : surrégime maximal
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 105_000.0 * FT;
        ac.tas = 9.8 * crate::atmosphere::isa(ac.alt).a;
        ac.eng.inlet_open = false;
        ac.eng.scram = ScramState::Lit;
        ac.set_turbines(TurbState::Running, 0.62);
        ac.ap.on = true;
        ac.ap.alt_tgt_ft = 105_000.0;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.skin_temp = skin_equilibrium(ac.alt, ac.tas);
        ac.cmd_override_engine(true);
        ac.throttle = 2.0;
        let dt = 1.0 / 120.0;
        let mut t: f64 = 0.0;
        let mut first_alert = None;
        while t < 1_800.0 && !ac.eng.combustor_failed && ac.crashed.is_none() {
            ac.step(dt, 0.0, 0.0);
            for (_, m) in ac.events.drain(..) {
                if first_alert.is_none() && (m.starts_with("USURE") || m.starts_with("PAROI") || m.starts_with("ENGINE DEGRADED")) {
                    first_alert = Some(t);
                    println!("[{t:6.1}] {m}");
                }
            }
            t += dt;
        }
        println!("rupture a t={t:.0} s, premiere alerte a {first_alert:?}, crash={:?}", ac.crashed);
        assert!(ac.crashed.is_none(), "{:?}", ac.crashed);
        assert!(ac.eng.combustor_failed, "pas de rupture en 30 min");
        let alert = first_alert.expect("aucune alerte avant la rupture");
        // Pire cas (manette à 200 %, override) : au moins 45 s entre la première alerte et la rupture
        assert!(t - alert > 45.0, "trop peu de temps pour reagir ({:.0} s)", t - alert);
        assert_eq!(ac.eng.side, [TurbState::Failed; 2], "les deux moteurs doivent etre detruits");
    }

    #[test]
    fn dead_stick_autoland() {
        // Plané moteurs coupés vers Edwards depuis 14 NM, sur l'axe, au profil extérieur
        let edw = crate::airports::AIRPORTS.iter().position(|a| a.icao == "KEDW").unwrap();
        let apt = &crate::airports::AIRPORTS[edw];
        let along0 = 14.0 * NM;
        let (la, lo) = apt.point(-apt.len / 2.0 - along0, 0.0);
        let mut ac = Aircraft::new_on_runway(edw);
        ac.lat = la;
        ac.lon = lo;
        ac.psi = apt.hdg.to_radians();
        ac.on_ground = false;
        ac.brakes = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.alt = apt.elev + crate::autoflight::dead_stick_path(along0);
        ac.tas = 125.0;
        ac.gamma = -8f64.to_radians();
        ac.theta = ac.gamma + 4f64.to_radians();
        ac.set_turbines(TurbState::Off, 0.0);
        ac.throttle = 0.0;
        // Après vidange (procédure d'urgence moteurs coupés)
        ac.fuel = 2_500.0;
        ac.h2 = 300.0;
        ac.engage_autoland_dead_stick(edw).unwrap();
        let dt = 1.0 / 120.0;
        let mut t: f64 = 0.0;
        let mut max_thrust = 0.0f64;
        let mut last = (0.0, 0.0, 0.0);
        let mut max_throttle = 0.0f64;
        let mut lp = -100.0;
        while t < 900.0 && ac.autoland.is_some() && ac.crashed.is_none() {
            let cmd = ac.autoflight().unwrap_or((0.0, 0.0));
            if let Some(l) = &ac.autoland {
                last = (along_before(l.thr_lat, l.thr_lon, l.hdg, ac.lat, ac.lon), cross_track(l.thr_lat, l.thr_lon, l.hdg, ac.lat, ac.lon), ac.d.agl);
            }
            ac.step(dt, cmd.0, cmd.1);
            max_thrust = max_thrust.max(ac.eng.t_turb + ac.eng.t_ram + ac.eng.t_scram);
            max_throttle = max_throttle.max(ac.throttle);
            for (_, m) in ac.events.drain(..) {
                println!("[{t:6.1}] {m}");
            }
            if t - lp > 10.0 {
                lp = t;
                let al = ac.autoland.as_ref().map(|l| along_before(l.thr_lat, l.thr_lon, l.hdg, ac.lat, ac.lon)).unwrap_or(0.0);
                println!("t={t:5.0} keas={:4.0} agl={:6.0}ft vs={:6.0}fpm sb={} gear={:.1} seuil={:6.0}m", ac.d.keas, ac.d.agl / FT, ac.d.vs / FT * 60.0, ac.speedbrake, ac.gear_pos, al);
            }
            t += dt;
        }
        println!("crash={:?} sol={} tas={:.1} poussee max={max_thrust:.0} N manette max={max_throttle:.2} dernier seuil/ecart/hauteur={last:?}", ac.crashed, ac.on_ground, ac.tas);
        assert!(ac.crashed.is_none(), "{:?}", ac.crashed);
        assert!(ac.on_ground && ac.tas < 3.0, "pas arrete sur la piste");
        assert_eq!(max_thrust, 0.0, "poussee pendant le plane");
        assert_eq!(max_throttle, 0.0, "manette pendant le plane");
    }

    /// Auto-GCAS : piqué à 30°, 120° d'inclinaison, sans action pilote → récupération sans impact ;
    /// GCAS coupé → impact. Départ tardif → protections dépassées mais avion sauvé.
    /// Paraboles d'essai : à chaque vitesse, ressource (manche k) puis poussée vers 0 g, amplitude
    /// croissante jusqu'à la casse, FBW OVERRIDE (protections coupées). Donne la limite de casse
    /// réelle (structure : facteur de charge ; FCS : charge de charnière des gouvernes) et vérifie
    /// qu'elle correspond aux courbes calculées ; en loi normale, la parabole manche à fond ne
    /// casse jamais.
    #[test]
    fn parabolas_break_limit() {
        let start = |keas: f64, ovr: bool| {
            let mut ac = Aircraft::new_on_runway(0);
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = 25_000.0 * FT;
            ac.tas = keas * KT / (isa(ac.alt).rho / RHO0).sqrt();
            ac.gamma = 0.0;
            ac.theta = 2f64.to_radians();
            ac.set_turbines(TurbState::Running, 1.0);
            ac.throttle = 1.0;
            ac.gcas_on = false;
            ac.ovr_fbw = ovr;
            ac
        };
        // Une parabole : ressource 4 s (manche k), poussée 3 s (0 g), stabilisation 3 s
        let parabola = |ac: &mut Aircraft, k: f64, roll: f64| -> (f64, f64) {
            let (mut gmax, mut dmax) = (0.0f64, 0.0f64);
            for i in 0..(10 * 120) {
                let t = i as f64 / 120.0;
                let p = if t < 4.0 { k } else if t < 7.0 { (-(ac.d.nz) * 0.6).clamp(-1.0, 1.0) } else { (-ac.gamma * 3.0).clamp(-0.5, 0.5) };
                let r = if t < 4.0 { roll * if (t * 0.5).fract() < 0.5 { 1.0 } else { -1.0 } } else { (-ac.phi * 2.0).clamp(-1.0, 1.0) };
                ac.step(1.0 / 120.0, p, r);
                gmax = gmax.max(ac.d.nz);
                dmax = dmax.max(ac.fcs.defl_cmd);
                if ac.crashed.is_some() || ac.fcs_lost.is_some() {
                    break;
                }
            }
            (gmax, dmax)
        };
        for (roll, titre) in [(0.0, "RESSOURCE PURE"), (1.0, "RESSOURCE + ROULIS ALTERNE")] {
        println!("--- PARABOLES {titre} (FBW OVERRIDE) ---");
        println!("KEAS | q kPa | n rupture calc | g max sans casse | casse a k / g | cause");
        for keas in [300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 860.0, 880.0] {
            let mut last_ok = 0.0;
            let mut broke = None;
            let mut k = 0.2;
            while k <= 1.0 + 1e-9 {
                let mut ac = start(keas, true);
                let nb = ac.n_break().0;
                let (g, _d) = parabola(&mut ac, k, roll);
                match ac.fcs_lost.as_ref().or(ac.crashed.as_ref()) {
                    None => last_ok = g,
                    Some(c) => {
                        broke = Some((k, g, c.clone(), nb));
                        break;
                    }
                }
                k += 0.1;
            }
            let nb = start(keas, true).n_break().0;
            let qk = 0.5 * RHO0 * (keas * KT).powi(2) / 1000.0;
            match &broke {
                Some((k, g, c, _)) => println!("{keas:4.0} | {qk:5.0} | {nb:5.2} g | {last_ok:5.2} g | k {k:.1} / {g:5.2} g | {c}"),
                None => println!("{keas:4.0} | {qk:5.0} | {nb:5.2} g | {last_ok:5.2} g | pas de casse (portance / autorite limitee)"),
            }
            if let Some((_, g, c, nb)) = &broke {
                if c.contains("FACTEUR DE CHARGE") {
                    // La structure casse exactement à la limite calculée
                    assert!((g - nb).abs() < 0.25, "casse structurale a {g:.2} g pour {nb:.2} g calcules");
                }
            }
            // Loi normale : parabole manche à fond sans casse, g sous la limite de la loi
            let mut ac = start(keas, false);
            let (g, _) = parabola(&mut ac, 1.0, roll);
            assert!(ac.crashed.is_none() && ac.fcs_lost.is_none(), "loi normale {keas} KEAS : {:?} {:?}", ac.crashed, ac.fcs_lost);
            assert!(g < ac.n_break().0, "loi normale {keas} KEAS : {g:.2} g");
        }
        }
    }

    /// Vol d'essai, loi FCS LOW SPEED : ressource manche à fond à 300 / 350 KEAS (lourd / léger),
    /// g atteint sans casse ; comparaison avec la loi normale.
    #[test]
    fn test_low_speed_g() {
        println!("KEAS | masse | loi normale | LOW SPEED | limite calculee");
        for keas in [300.0, 350.0, 450.0, 500.0] {
            for fuel in [FUEL_MAX, 2_000.0] {
                let mut res = [0.0f64; 2];
                let mut lim = 0.0;
                for (k, low) in [false, true].into_iter().enumerate() {
                    let mut ac = Aircraft::new_on_runway(0);
                    ac.fuel = fuel;
                    ac.h2 = if fuel < FUEL_MAX { 0.0 } else { H2_MAX };
                    ac.on_ground = false;
                    ac.gear_down = false;
                    ac.gear_pos = 0.0;
                    ac.brakes = false;
                    ac.alt = 10_000.0 * FT;
                    ac.tas = keas * KT / (isa(ac.alt).rho / RHO0).sqrt();
                    ac.theta = 2f64.to_radians();
                    ac.set_turbines(TurbState::Running, 1.0);
                    ac.throttle = 1.0;
                    ac.gcas_on = false;
                    ac.test_mode = true;
                    ac.test_low_speed = low;
                    lim = ac.n_recovery();
                    let mut g: f64 = 0.0;
                    for _ in 0..(4 * 120) {
                        ac.step(1.0 / 120.0, 1.0, 0.0);
                        g = g.max(ac.d.nz);
                    }
                    if low {
                        // Protections de rupture désactivées : casse structurale possible
                        // Protection de dernière limite : pas de casse, g sous la rupture
                        assert!(ac.crashed.is_none() && ac.fcs_lost.is_none(), "{keas} KEAS : {:?} {:?}", ac.crashed, ac.fcs_lost);
                        assert!(g < ac.n_break().0, "{keas} KEAS : {g:.2} g / rupture {:.2}", ac.n_break().0);
                    } else {
                        assert!(ac.crashed.is_none(), "{keas} KEAS normale : {:?}", ac.crashed);
                    }
                    res[k] = g;
                }
                println!("{keas:4.0} | {:3.0} t | {:5.2} g | {:5.2} g | {lim:4.2} g", (M_EMPTY + fuel + if fuel < FUEL_MAX { 0.0 } else { H2_MAX }) / 1000.0, res[0], res[1]);
                // LOW SPEED : plus de limiteur de rupture, le g n'est borné que par l'avion
                assert!(res[1] >= res[0] - 0.05, "{keas} KEAS : {:.2} g", res[1]);
            }
        }
    }

    /// Casse structurale (over-G, protections désactivées) : la liaison reste, les FCS sont
    /// perdus (manche sans effet), l'avion tombe jusqu'à l'impact.
    #[test]
    fn break_keeps_link_loses_fcs() {
        let mut ac = Aircraft::new_on_runway(0);
        let elev = ground_elev(ac.lat, ac.lon);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = elev + 15_000.0 * FT;
        ac.tas = 520.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 1.0;
        ac.gcas_on = true;
        ac.test_mode = true;
        ac.test_low_speed = true;
        ac.guard_pct = 2.0; // protection de dernière limite désactivée
        let mut t = 0.0;
        while ac.fcs_lost.is_none() && t < 20.0 {
            ac.step(1.0 / 120.0, 1.0, 0.0);
            t += 1.0 / 120.0;
        }
        assert!(ac.fcs_lost.is_some() && ac.crashed.is_none(), "casse sans perte de liaison");
        // Manche à pousser : sans effet, l'avion ne se rétablit pas ; impact
        let mut t2 = 0.0;
        while ac.crashed.is_none() && t2 < 400.0 {
            ac.step(1.0 / 60.0, -1.0, 0.0);
            t2 += 1.0 / 60.0;
        }
        println!("casse a {t:.1} s : {:?} ; impact apres {t2:.0} s : {:?}", ac.fcs_lost, ac.crashed);
        assert!(ac.crashed.as_deref().is_some_and(|c| c.contains("INCONTROLABLE")));
    }

    /// ENGINE OVERRIDE : manette au-delà de 100 % -> plus de poussée et d'accélération.
    #[test]
    fn override_more_thrust() {
        for (mach, alt) in [(0.7, 15_000.0), (3.0, 60_000.0), (6.0, 95_000.0)] {
            let mut out = Vec::new();
            let mut acc: Vec<f64> = Vec::new();
            for (ovr, thr) in [(false, 1.0), (true, 1.0), (true, 1.3), (true, 1.6)] {
                let mut ac = Aircraft::new_on_runway(0);
                ac.on_ground = false;
                ac.gear_down = false;
                ac.gear_pos = 0.0;
                ac.brakes = false;
                ac.alt = alt * FT;
                ac.tas = mach * isa(ac.alt).a;
                ac.theta = 2f64.to_radians();
                if mach < 2.5 {
                    ac.set_turbines(TurbState::Running, 1.0);
                } else {
                    ac.set_turbines(TurbState::Off, 0.0);
                    ac.eng.inlet_open = false;
                    ac.eng.doors = 1.0;
                    if mach < 4.8 { ac.eng.ram = RamState::Lit; } else { ac.eng.scram = ScramState::Lit; }
                }
                if ovr {
                    ac.cmd_override_engine(true);
                }
                ac.throttle = thr;
                for _ in 0..(3 * 120) {
                    ac.step(1.0 / 120.0, 0.0, 0.0);
                }
                out.push(format!("ovr={ovr} thr={thr:.1} poussee {:.0} kN accel {:+.2} m/s2 th_eff {:.2}", ac.d.thrust / 1000.0, ac.d.accel, ac.eng.th_eff));
                acc.push(ac.d.accel);
            }
            println!("M{mach} : {}", out.join(" | "));
            assert!(acc[2] > acc[1] + 0.2 && acc[3] > acc[2], "M{mach} : surrégime sans gain {acc:?}");
        }
    }

    /// Looping complet en vol d'essai LOW SPEED : passage par la verticale et sur le dos sans
    /// blocage à +/-90°, retour au cap initial ; assiette cohérente (nez à l'intérieur de la boucle).
    #[test]
    fn full_loop() {
        let mut ac = Aircraft::new_on_runway(0);
        let elev = ground_elev(ac.lat, ac.lon);
        ac.fuel = 8_000.0;
        ac.h2 = 0.0;
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = elev + 15_000.0 * FT;
        ac.tas = 480.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
        ac.theta = 2f64.to_radians();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 1.0;
        ac.gcas_on = false;
        ac.test_mode = true;
        ac.test_low_speed = true;
        let hdg0 = ac.hdg_deg();
        let (mut gmax, mut inverted, mut tmax) = (-10.0f64, false, 0.0);
        let mut t = 0.0;
        let mut done = false;
        while t < 60.0 && ac.crashed.is_none() {
            ac.step(1.0 / 120.0, 0.8, 0.0);
            t += 1.0 / 120.0;
            gmax = gmax.max(ac.gamma.to_degrees());
            if ac.phi.abs() > 2.5 {
                inverted = true;
                // Sur le dos en haut de boucle : le nez (assiette) est sous la trajectoire
                if ac.gamma.abs() < 0.3 {
                    assert!(ac.pitch_att() < ac.gamma + 0.01, "assiette incoherente sur le dos");
                }
            }
            tmax = t;
            if inverted && ac.phi.abs() < 0.5 && ac.gamma > -0.05 && ac.gamma < 0.3 && t > 5.0 {
                done = true;
                break;
            }
        }
        println!("looping : boucle bouclee {done} en {tmax:.1} s, passage sur le dos {inverted}, cap {:.0} -> {:.0}, crash {:?}", hdg0, ac.hdg_deg(), ac.crashed);
        assert!(done && inverted && ac.crashed.is_none());
        assert!(crate::geo::wrap180(ac.hdg_deg() - hdg0).abs() < 20.0, "cap final");
    }

    /// Manche en avant à vitesse moyenne et supersonique : le nez descend franchement (6 s
    /// manche plein avant), dans la limite de -2 g.
    #[test]
    fn push_over_all_speeds() {
        for (mach, alt_ft) in [(0.5, 15_000.0), (0.9, 30_000.0), (1.0, 35_000.0), (1.5, 40_000.0), (2.0, 45_000.0), (3.0, 60_000.0)] {
            let mut ac = Aircraft::new_on_runway(0);
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = alt_ft * FT;
            ac.tas = mach * isa(ac.alt).a;
            ac.theta = 2f64.to_radians();
            ac.set_turbines(TurbState::Running, 1.0);
            ac.throttle = 0.8;
            ac.gcas_on = false;
            for _ in 0..240 {
                ac.step(1.0 / 120.0, 0.0, 0.0);
            }
            let g0 = ac.gamma.to_degrees();
            let mut nz_min: f64 = 9.0;
            for _ in 0..720 {
                ac.step(1.0 / 120.0, -1.0, 0.0);
                if ac.crashed.is_some() {
                    break;
                }
                nz_min = nz_min.min(ac.d.nz);
            }
            println!("M{mach} FL{:.0} : pente {g0:+.1} -> {:+.1} deg en 6 s, nz min {nz_min:+.2}, alpha {:+.1}", alt_ft / 100.0, ac.gamma.to_degrees(), (ac.theta - ac.gamma).to_degrees());
            // Au-delà de l'ancienne butée de piqué (-10 à -13° vers Mach 1-2)
            let want = if mach >= 3.0 { -5.0 } else if mach >= 2.0 { -12.0 } else { -15.0 };
            assert!(ac.gamma.to_degrees() < want, "M{mach} : le nez ne descend pas");
        }
    }

    /// Impulsions clavier (tapes de 0.3 s manche avant) en supersonique : chaque tape abaisse
    /// réellement la trajectoire, la loi ne la ramène pas à la pente d'avant.
    #[test]
    fn keyboard_taps_lower_nose() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 20_000.0 * FT;
        ac.tas = 1.2 * isa(ac.alt).a;
        ac.gamma = 7f64.to_radians();
        ac.theta = ac.gamma + 1f64.to_radians();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 1.0;
        ac.gcas_on = false;
        let dt = 1.0 / 120.0;
        for _ in 0..240 {
            ac.step(dt, 0.0, 0.0);
        }
        let g0 = ac.gamma.to_degrees();
        // Manche clavier : rampe 3/s vers -1 pendant 0.3 s, retour 6/s, puis 1.2 s relâché
        let mut stick: f64 = 0.0;
        for _ in 0..5 {
            for k in 0..180 {
                let tgt = if k < 36 { -1.0 } else { 0.0 };
                let rate = if tgt == 0.0 { 6.0 } else { 3.0 };
                stick += (tgt - stick).clamp(-rate * dt, rate * dt);
                ac.step(dt, stick, 0.0);
            }
        }
        for _ in 0..360 {
            ac.step(dt, 0.0, 0.0);
        }
        println!("5 tapes manche avant M1.2 : pente {g0:+.1} -> {:+.1} deg", ac.gamma.to_degrees());
        assert!(ac.gamma.to_degrees() < g0 - 6.0);
    }

    /// Dernier vol : AP tenant l'altitude, A/THR coupé, manette à 0 %, aérofreins sortis à basse
    /// altitude — l'alpha floor remet pleine poussée avant le décrochage.
    #[test]
    fn alpha_floor_saves_low_energy() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 5_000.0 * FT;
        ac.tas = 140.0;
        ac.set_turbines(TurbState::Running, 0.0);
        ac.throttle = 0.0;
        ac.speedbrake = true;
        ac.ap.on = true;
        ac.ap.at_on = false;
        ac.ap.alt_tgt_ft = 5_000.0;
        ac.ap.hdg_tgt = ac.hdg_deg();
        let mut amax: f64 = 0.0;
        let mut floor = false;
        for _ in 0..(120 * 60) {
            ac.step(1.0 / 60.0, 0.0, 0.0);
            amax = amax.max((ac.theta - ac.gamma).to_degrees());
            floor |= ac.alpha_floor;
            if ac.crashed.is_some() {
                break;
            }
        }
        println!("alpha floor {floor} ; incidence max {amax:.1} ; vitesse finale {:.0} KEAS ; manette {:.2} ; crash {:?}", ac.d.keas, ac.throttle, ac.crashed);
        assert!(floor && ac.crashed.is_none() && amax < 19.0 && !ac.speedbrake);
        assert!(ac.ap.at_on && ac.d.keas < 360.0, "A/THR repris apres l'alpha floor");
    }

    /// Vol 11-38 : désamorçage du scramjet en croisière (turbines coupées, entrées fermées) — le
    /// FADEC relance la propulsion au lieu de laisser l'avion planer jusqu'au décrochage.
    #[test]
    fn fadec_relights_after_unstart() {
        let mut ac = super::descent::hyper_start();
        for _ in 0..(5 * 60) {
            ac.step(1.0 / 60.0, 0.0, 0.0);
        }
        let m0 = ac.d.mach;
        ac.eng.scram = ScramState::Unstart;
        ac.eng.unstart_t = 0.0;
        let mut relit = false;
        for _ in 0..(120 * 60) {
            ac.step(1.0 / 60.0, 0.0, 0.0);
            if ac.eng.scram == ScramState::Lit || ac.eng.ram == RamState::Lit || ac.eng.side.iter().any(|s| matches!(s, TurbState::Running | TurbState::Starting)) {
                relit = true;
                break;
            }
        }
        let last: Vec<String> = ac.events.iter().rev().take(4).map(|m| m.1.clone()).collect();
        println!("desamorcage a M{m0:.1} : relance {relit}, M{:.1} ; scram {:?} stato {:?} ; {:?}", ac.d.mach, ac.eng.scram, ac.eng.ram, last);
        assert!(relit);
    }

    /// Loi normale : manche relâché en virage incliné à 45°, la pente est tenue (pas de piqué).
    #[test]
    fn neutral_stick_holds_path() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 15_000.0 * FT;
        ac.tas = 350.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
        ac.theta = 3f64.to_radians();
        ac.phi = 45f64.to_radians();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 0.9;
        ac.gcas_on = false;
        let alt0 = ac.alt;
        for _ in 0..(30 * 120) {
            ac.step(1.0 / 120.0, 0.0, 0.0);
        }
        let dz = (ac.alt - alt0) / FT;
        println!("virage 45 deg manche neutre 30 s : variation d'altitude {dz:+.0} ft, pente {:+.1} deg", ac.gamma.to_degrees());
        assert!(dz.abs() < 1_500.0 && ac.gamma.to_degrees().abs() < 3.0);
    }

    /// Pilote qui se dégage lui-même d'un piqué (ailes à plat, ressource franche) : l'Auto-GCAS ne
    /// doit pas prendre la main tant que la récupération du pilote passe.
    #[test]
    fn gcas_respects_pilot_pullout() {
        let mut ac = Aircraft::new_on_runway(0);
        let elev = ground_elev(ac.lat, ac.lon);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = elev + 6_000.0 * FT;
        ac.tas = 400.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
        ac.gamma = (-25f64).to_radians();
        ac.theta = ac.gamma + 2f64.to_radians();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 0.6;
        ac.gcas_on = true;
        let (mut trig, mut min_agl) = (false, f64::MAX);
        for _ in 0..(20 * 120) {
            ac.step(1.0 / 120.0, 1.0, 0.0);
            trig |= ac.gcas_active;
            min_agl = min_agl.min((ac.alt - ground_elev(ac.lat, ac.lon)) / FT);
            if ac.crashed.is_some() || ac.gamma > 10f64.to_radians() {
                break;
            }
        }
        println!("ressource pilote : declenchement {trig}, hauteur mini {min_agl:.0} ft, crash {:?}", ac.crashed);
        assert!(!trig && ac.crashed.is_none());
    }

    /// Vol du 15/11 (KXTA) : split-S sur le dos à 11 450 ft sol, plein gaz, manche tiré en continu.
    /// L'Auto-GCAS doit déclencher à temps, remettre à plat déchargé puis tirer, sans rupture.
    #[test]
    fn gcas_split_s() {
        let mut ac = Aircraft::new_on_runway(0);
        let elev = ground_elev(ac.lat, ac.lon);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = elev + 11_450.0 * FT;
        ac.tas = 287.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
        ac.gamma = 8f64.to_radians();
        ac.theta = ac.gamma + 16f64.to_radians();
        ac.phi = 167f64.to_radians();
        ac.set_turbines(TurbState::Running, 1.0);
        ac.throttle = 1.0;
        ac.gcas_on = true;
        let (mut min_agl, mut gmax, mut trig_agl) = (f64::MAX, 0.0f64, None);
        for _ in 0..(60 * 120) {
            ac.step(1.0 / 120.0, 1.0, 0.0);
            let agl = (ac.alt - ground_elev(ac.lat, ac.lon)) / FT;
            if ac.gcas_active && trig_agl.is_none() {
                trig_agl = Some((agl, ac.gamma.to_degrees()));
            }
            min_agl = min_agl.min(agl);
            gmax = gmax.max(ac.d.nz);
            if ac.crashed.is_some() || (trig_agl.is_some() && !ac.gcas_active) {
                break;
            }
        }
        println!("declenchement {trig_agl:?} ; hauteur mini {min_agl:.0} ft ; g max {gmax:.2} (rupture {:.2}) ; crash {:?}", ac.n_break().0, ac.crashed);
        assert!(ac.crashed.is_none() && min_agl > 300.0);
    }

    /// Enveloppe structurale : la récupération automatique tire jusqu'à 90 % de la rupture
    /// calculée (plus de g quand l'avion est léger), sans jamais l'atteindre.
    #[test]
    fn recovery_uses_computed_limit() {
        // Courbes : lourd < léger ; chaud < froid
        let (heavy, _) = n_break_at(M_MAX, 20.0);
        let (light, _) = n_break_at(M_EMPTY + 2_000.0, 20.0);
        let (hot, _) = n_break_at(M_MAX, 1_100.0);
        println!("rupture : lourd {heavy:.2} g, leger {light:.2} g, lourd chaud {hot:.2} g");
        assert!((light - 8.0).abs() < 0.01 && heavy < light && hot < heavy);
        for fuel in [FUEL_MAX, 2_000.0] {
            let mut ac = Aircraft::new_on_runway(0);
            let elev = ground_elev(ac.lat, ac.lon);
            ac.fuel = fuel;
            ac.h2 = if fuel < FUEL_MAX { 0.0 } else { H2_MAX };
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = elev + 4_000.0 * FT;
            ac.tas = 520.0 * KT / (isa(ac.alt).rho / RHO0).sqrt();
            ac.gamma = (-25f64).to_radians();
            ac.theta = ac.gamma + 2f64.to_radians();
            ac.phi = 20f64.to_radians();
            ac.set_turbines(TurbState::Running, 0.5);
            ac.throttle = 0.5;
            ac.gcas_on = true;
            let target = ac.n_recovery();
            let limit = ac.n_break().0;
            let mut gmax: f64 = 0.0;
            let mut law_max: f64 = 0.0;
            for _ in 0..(20 * 120) {
                ac.step(1.0 / 120.0, 0.0, 0.0);
                gmax = gmax.max(ac.d.nz);
                if ac.gcas_active {
                    law_max = law_max.max(ac.fcs.nz_max);
                }
                if ac.crashed.is_some() {
                    break;
                }
            }
            println!("masse {:.0} t : cible {target:.2} g, limite loi {law_max:.2} g, rupture {limit:.2} g, atteint {gmax:.2} g, crash {:?}", ac.mass() / 1000.0, ac.crashed);
            assert!(ac.crashed.is_none());
            assert!((law_max - target).abs() < 0.15, "limite de la loi {law_max:.2} au lieu de {target:.2}");
            assert!(gmax < limit, "rupture depassee : {gmax:.2} / {limit:.2}");
            if fuel == FUEL_MAX {
                assert!(gmax > 0.9 * target, "ressource lourde trop molle : {gmax:.2} / {target:.2}");
            }
        }
    }

    #[test]
    fn auto_gcas_recovers() {
        let run = |gcas: bool, agl_ft: f64, gam: f64, phi: f64, keas: f64| {
            let mut ac = Aircraft::new_on_runway(0);
            let elev = ground_elev(ac.lat, ac.lon);
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = elev + agl_ft * FT;
            ac.tas = keas * KT / (isa(ac.alt).rho / RHO0).sqrt();
            ac.gamma = gam.to_radians();
            ac.theta = ac.gamma + 2f64.to_radians();
            ac.phi = phi.to_radians();
            ac.set_turbines(TurbState::Running, 0.5);
            ac.throttle = 0.5;
            ac.gcas_on = gcas;
            let mut min_agl = f64::MAX;
            let mut trig = false;
            let mut ovr = false;
            for _ in 0..(40 * 120) {
                ac.step(1.0 / 120.0, 0.0, 0.0);
                if ac.crashed.is_some() {
                    break;
                }
                trig |= ac.gcas_active;
                ovr |= ac.gcas_ovr;
                min_agl = min_agl.min((ac.alt - ground_elev(ac.lat, ac.lon)) / FT);
            }
            println!("gcas={gcas} depart {agl_ft:.0} ft {gam:+.0} deg phi {phi:.0} : declenche={trig} ovr={ovr} hauteur min {min_agl:.0} ft g max {:.1} crash {:?} fcs {}", ac.g_max, ac.crashed, ac.fails.has(Fail::FcsDirect));
            (ac.crashed.is_none(), trig, ovr)
        };
        let (ok, trig, _) = run(true, 8_000.0, -30.0, 120.0, 420.0);
        assert!(ok && trig, "recuperation normale");
        let (ok, _, _) = run(false, 8_000.0, -30.0, 120.0, 420.0);
        assert!(!ok, "sans GCAS l'avion percute");
        let (ok, trig, _) = run(true, 2_200.0, -25.0, 30.0, 450.0);
        assert!(ok && trig, "recuperation basse");
        let (ok, trig, ovr) = run(true, 1_500.0, -30.0, 20.0, 480.0);
        assert!(ok && trig && ovr, "recuperation tardive au-dela des protections");
    }

    /// Survitesse : piqué à -24° à Mach 3,5 (dernier vol de l'utilisateur) → auto recovery sans
    /// rupture structurale ni des gouvernes ; désactivée → rupture.
    #[test]
    fn overspeed_recovery() {
        let run = |on: bool| {
            let mut ac = Aircraft::new_on_runway(0);
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = 52_000.0 * FT;
            ac.tas = 3.5 * isa(ac.alt).a;
            ac.gamma = (-24f64).to_radians();
            ac.theta = ac.gamma + 2f64.to_radians();
            ac.gcas_on = on;
            let (mut qmax, mut trig, mut dmax) = (0.0f64, false, 0.0f64);
            for _ in 0..(60 * 120) {
                ac.step(1.0 / 120.0, 0.0, 0.0);
                if ac.crashed.is_some() {
                    break;
                }
                qmax = qmax.max(ac.d.q);
                trig |= ac.osr_active;
                if ac.osr_active {
                    dmax = dmax.max(ac.osr_defl.0 / ac.osr_defl.1.max(1e-3));
                }
            }
            println!("osr={on} : declenche={trig} q max {:.0} kPa  braquage max {:.0} % de la rupture  g max {:.1}  crash {:?}", qmax / 1000.0, dmax * 100.0, ac.g_max, ac.crashed);
            (ac.crashed.is_none(), trig, dmax)
        };
        let (ok, trig, dmax) = run(true);
        assert!(ok && trig && dmax < 1.0);
        let (ok, _, _) = run(false);
        assert!(!ok);
    }

    /// Turbulence modérée : l'AP tient l'altitude et le cap, bosses de facteur de charge réalistes ;
    /// manche : la cellule a de l'inertie (pas de réponse instantanée).
    #[test]
    fn turbulence_and_inertia() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.alt = 3_000.0;
        ac.tas = 200.0;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.set_turbines(TurbState::Running, 0.7);
        ac.throttle = 0.7;
        ac.ap.on = true;
        ac.ap.vert = VertMode::Alt;
        ac.ap.alt_tgt_ft = 3_000.0 / FT;
        ac.ap.hdg_tgt = ac.hdg_deg();
        for _ in 0..(20 * 120) {
            ac.step(1.0 / 120.0, 0.0, 0.0);
        }
        ac.turb = 0.5;
        let (mut nz_lo, mut nz_hi, mut dev, mut bank) = (9.0f64, -9.0f64, 0.0f64, 0.0f64);
        for _ in 0..(120 * 120) {
            ac.step(1.0 / 120.0, 0.0, 0.0);
            nz_lo = nz_lo.min(ac.d.nz);
            nz_hi = nz_hi.max(ac.d.nz);
            dev = dev.max((ac.alt - 3_000.0).abs() / FT);
            bank = bank.max(ac.phi.to_degrees().abs());
        }
        println!("turbulence : nz {nz_lo:+.2}/{nz_hi:+.2}  ecart alt {dev:.0} ft  inclinaison max {bank:.1}");
        assert!(ac.crashed.is_none());
        assert!(nz_hi - nz_lo > 0.3, "turbulence sans effet");
        assert!(nz_hi < 2.5 && nz_lo > -0.5, "turbulence trop violente");
        assert!(dev < 400.0 && bank < 25.0);
        // Inertie : 0,1 s après un plein manche en roulis, la vitesse de roulis n'est pas encore établie
        ac.turb = 0.0;
        ac.ap.on = false;
        for _ in 0..12 {
            ac.step(1.0 / 120.0, 0.0, 1.0);
        }
        let early = ac.fcs.roll_rate;
        for _ in 0..120 {
            ac.step(1.0 / 120.0, 0.0, 1.0);
        }
        let late = ac.fcs.roll_rate;
        println!("roulis : {early:.1} deg/s a 0,1 s, {late:.1} deg/s a 1,1 s");
        assert!(early < late * 0.7 && late > 30.0);
    }

    #[test]
    fn pitch_hold() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.alt = 6_000.0;
        ac.tas = 220.0;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.set_turbines(TurbState::Running, 0.9);
        ac.throttle = 0.9;
        ac.ap.on = true;
        ac.ap.vert = VertMode::Pitch;
        ac.ap.hdg_tgt = ac.hdg_deg();
        for target in [10.0, -5.0] {
            ac.ap.pitch_tgt = target;
            for _ in 0..(25 * 120) {
                ac.step(1.0 / 120.0, 0.0, 0.0);
            }
            let th = ac.theta.to_degrees();
            println!("consigne {target:+.0}° -> assiette {th:+.2}°");
            assert!((th - target).abs() < 0.5, "assiette {th} pour consigne {target}");
        }
    }

    #[test]
    fn engine_override_unlocks_and_wears() {
        let run = |ovr: bool, lever: f64| {
            let mut ac = Aircraft::new_on_runway(0);
            ac.on_ground = false;
            ac.gear_down = false;
            ac.gear_pos = 0.0;
            ac.brakes = false;
            ac.alt = 105_000.0 * FT;
            ac.tas = 9.8 * crate::atmosphere::isa(ac.alt).a;
            ac.eng.inlet_open = false;
            ac.eng.scram = ScramState::Lit;
            ac.ap.on = true;
            ac.ap.alt_tgt_ft = 105_000.0;
            ac.ap.hdg_tgt = ac.hdg_deg();
            ac.skin_temp = skin_equilibrium(ac.alt, ac.tas);
            if ovr {
                ac.cmd_override_engine(true);
            }
            ac.throttle = lever.min(ac.thr_max());
            for _ in 0..(240 * 120) {
                ac.step(1.0 / 120.0, 0.0, 0.0);
                if ac.crashed.is_some() || ac.eng.combustor_failed {
                    break;
                }
            }
            (ac.max_mach, ac.eng.health, ac.crashed.clone())
        };
        let (m_norm, h_norm, c_norm) = run(false, 1.0);
        let (m_ovr, h_ovr, c_ovr) = run(true, 1.2);
        let (_, h_stop, c_stop) = run(true, 2.0);
        println!("normal : Mach max {m_norm:.2} santé {h_norm:.2} | override 120 % : Mach max {m_ovr:.2} santé {h_ovr:.2} | manette en butée : santé {h_stop:.2} {c_stop:?}");
        assert!(c_norm.is_none() && c_ovr.is_none());
        assert!(m_ovr > m_norm + 0.1);
        assert!(h_norm == 1.0 && h_ovr < 1.0 && h_ovr > 0.0);
        let exploded = c_stop.as_deref().is_some_and(|c| c.contains("EXPLOSION"));
        assert!(h_stop == 0.0 || exploded, "en butée : chambres détruites (usure) ou explosion");
    }

    #[test]
    fn engine_panel_procedures() {
        let dt = 1.0 / 120.0;
        // Démarrage du seul moteur gauche (interrupteur L ON, START) en ALERT START
        let mut ac = Aircraft::new_on_runway(0);
        ac.eng.alert_start = true;
        ac.cmd_eng_switch(0, EngSw::On);
        ac.cmd_start();
        for _ in 0..(10 * 120) {
            ac.step(dt, 0.0, 0.0);
        }
        assert_eq!(ac.eng.side, [TurbState::Running, TurbState::Off], "ALERT START : 8 s");
        // Moteur droit en MOTOR : ventilation sans allumage
        ac.cmd_eng_switch(1, EngSw::Motor);
        for _ in 0..(10 * 120) {
            ac.step(dt, 0.0, 0.0);
        }
        assert!(ac.eng.n2s[1] > 0.2 && ac.eng.side[1] == TurbState::Off);
        // Surchauffe M>3.2 sans override : coupure FADEC et défaut à réarmer
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.alt = 70_000.0 * FT;
        ac.tas = 3.4 * crate::atmosphere::isa(ac.alt).a;
        ac.set_turbines(TurbState::Running, 0.9);
        for _ in 0..(5 * 120) {
            ac.step(dt, 0.0, 0.0);
        }
        assert!(ac.eng.fadec_fault[0] && ac.eng.side[0] == TurbState::Off, "coupure FADEC attendue");
        ac.cmd_fadec_reset(0);
        assert!(!ac.eng.fadec_fault[0]);
    }
}

#[cfg(test)]
mod sweep {
    use super::*;

    #[test]
    #[ignore]
    fn turbine_max_mach() {
        for alt_ft in [35_000.0, 45_000.0, 50_000.0, 55_000.0, 60_000.0, 65_000.0] {
            for thr in [0.8, 1.0] {
                let mut ac = Aircraft::new_on_runway(0);
                ac.on_ground = false;
                ac.gear_down = false;
                ac.gear_pos = 0.0;
                ac.brakes = false;
                ac.alt = alt_ft * FT;
                ac.tas = 1.6 * crate::atmosphere::isa(ac.alt).a;
                ac.set_turbines(TurbState::Running, 0.9);
                ac.ap.on = true;
                ac.ap.alt_tgt_ft = alt_ft;
                ac.ap.hdg_tgt = ac.hdg_deg();
                ac.throttle = thr;
                for _ in 0..(600 * 60) {
                    ac.step(1.0 / 60.0, 0.0, 0.0);
                }
                println!("FL{:03.0} thr {:.0}% -> M{:.2}  T={:.0}kN D={:.0}kN a={:.1} egt={:.0} skin={:.0} lim={:.2} q={:.0}k ev={:?}",
                    alt_ft / 100.0, thr * 100.0, ac.d.mach, ac.d.thrust / 1e3, ac.d.drag / 1e3, ac.d.alpha.to_degrees(), ac.eng.egt, ac.skin_temp - 273.15, ac.fadec_limit, ac.d.q / 1e3, ac.eng.turb);
            }
        }
    }

    /// Procédure carte d'essais : décollage auto puis PC plein jusqu'à l'allumage stato.
    #[test]
    fn autotakeoff_then_climb() {
        let mut ac = Aircraft::new_on_runway(0);
        ac.set_turbines(TurbState::Running, 0.62);
        ac.engage_takeoff(15_000.0).unwrap();
        let dt = 1.0 / 60.0;
        for k in 0..(1500 * 60) {
            let c = ac.autoflight().unwrap_or((0.0, 0.0));
            ac.step(dt, c.0, c.1);
            if k == 120 * 60 {
                ac.ap.alt_tgt_ft = 50_000.0;
            }
            // TP-04 : manette poussée à 100 % (l'A/THR se coupe), comme indiqué par la carte d'essais
            if k == 300 * 60 {
                ac.ap.at_on = false;
                ac.throttle = 1.0;
            }
            if ac.d.mach > 2.05 && ac.eng.ram == RamState::Off {
                ac.cmd_ram();
            }
            if ac.eng.ram == RamState::Armed && ac.ram_ignition_check().is_ok() {
                ac.cmd_ram();
            }
        }
        println!("A/THR {} -> M{:.2} FL{:.0} manette {:.0}% stato {:?}", ac.ap.at_on, ac.d.mach, ac.alt / FT / 100.0, ac.throttle * 100.0, ac.eng.ram);
        assert_eq!(ac.eng.ram, RamState::Lit, "le stato doit pouvoir s'allumer en suivant la procédure");
    }
}

#[cfg(test)]
mod descent {
    use super::*;

    pub(super) fn hyper_start() -> Aircraft {
        let mut ac = Aircraft::new_on_runway(0);
        ac.on_ground = false;
        ac.gear_down = false;
        ac.gear_pos = 0.0;
        ac.brakes = false;
        ac.alt = 95_000.0 * FT;
        ac.tas = 6.2 * crate::atmosphere::isa(ac.alt).a;
        ac.theta = 3f64.to_radians();
        ac.eng.inlet_open = false;
        ac.skin_temp = skin_equilibrium(ac.alt, ac.tas);
        ac.ap.on = true;
        ac.ap.hdg_tgt = ac.hdg_deg();
        ac.throttle = 0.0;
        ac.speedbrake = true;
        ac
    }

    /// Descente au pilote auto (ALT 30000) depuis Mach 6.2 / 95 000 ft, manette réduite, aérofreins sortis.
    #[test]
    fn descent_q_limit() {
        let mut ac = hyper_start();
        ac.ap.alt_tgt_ft = 30_000.0;
        let mut qmax: f64 = 0.0;
        for _ in 0..(1500 * 60) {
            ac.step(1.0 / 60.0, 0.0, 0.0);
            qmax = qmax.max(ac.d.q);
            if ac.crashed.is_some() || (ac.d.mach < 0.95 && ac.alt / FT < 32_000.0) {
                break;
            }
        }
        println!("ALT 30000 : q max {:.0} kPa, fin M{:.2} FL{:.0}, crash {:?}", qmax / 1000.0, ac.d.mach, ac.alt / FT / 100.0, ac.crashed);
        assert!(ac.crashed.is_none());
        assert!(qmax < Q_LIMIT, "surpression : q max {:.0} kPa", qmax / 1000.0);
    }

    /// Instruction DESCENTE : q constant jusqu'au subsonique.
    #[test]
    fn descent_qhold() {
        let mut ac = hyper_start();
        ac.ap.vert = VertMode::QHold;
        ac.ap.q_tgt = 50_000.0;
        let mut qmax: f64 = 0.0;
        let mut t = 0.0;
        for _ in 0..(3000 * 60) {
            ac.step(1.0 / 60.0, 0.0, 0.0);
            t += 1.0 / 60.0;
            qmax = qmax.max(ac.d.q);
            if ac.crashed.is_some() || ac.ap.vert == VertMode::Alt {
                break;
            }
        }
        println!("DESCENTE : {:.0} s, q max {:.0} kPa, fin M{:.2} FL{:.0}, crash {:?}", t, qmax / 1000.0, ac.d.mach, ac.alt / FT / 100.0, ac.crashed);
        assert!(ac.crashed.is_none() && ac.ap.vert == VertMode::Alt);
        assert!(qmax < 0.8 * Q_LIMIT);
    }

    /// Piqué manuel à Mach 6 : la protection haute vitesse de la loi FBW évite la rupture.
    #[test]
    fn manual_dive_protection() {
        let mut ac = hyper_start();
        ac.ap.on = false;
        let mut qmax: f64 = 0.0;
        for _ in 0..(300 * 60) {
            ac.step(1.0 / 60.0, -0.6, 0.0); // manche poussé en continu
            qmax = qmax.max(ac.d.q);
            if ac.crashed.is_some() {
                break;
            }
        }
        println!("PIQUÉ MANUEL : q max {:.0} kPa, crash {:?}", qmax / 1000.0, ac.crashed);
        assert!(ac.crashed.is_none());
    }
}

/// Angle ramené dans ]-pi, pi].
pub fn wrap_pi(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    let r = (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI;
    if r <= -std::f64::consts::PI { r + t } else { r }
}
