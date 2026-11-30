//! État complet d'une partie (sérialisé dans la sauvegarde).
//!
//! Certains champs ne sont jamais affichés pendant la partie : ils
//! mémorisent ce que le joueur a fait (ou fait taire) et servent aux
//! actes suivants et à la fin.

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogKind {
    Info,
    /// Note manuscrite d'Anselme.
    Note,
    /// Téléphone.
    Phone,
    /// Ligne discrète, presque invisible.
    Quiet,
    Warn,
    /// Pensée parasite (acte III).
    Thought,
    /// Souvenir, récit (actes III à V).
    Memory,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogEntry {
    pub day: i32,
    pub fr: String,
    pub en: String,
    pub kind: LogKind,
}

/// Un appel de Lise, avec ce que faisait le joueur à ce moment-là.
/// Pendant les trois premiers actes, personne ne décroche : seule compte
/// l'attention qu'on y a portée.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CallRecord {
    /// Temps de jeu réel (secondes) au moment de l'appel.
    pub time: f64,
    pub day: i32,
    /// La machine a fait tinter sa clochette pour prévenir Anselme.
    #[serde(alias = "answered")]
    pub signaled: bool,
    /// Rendu silencieux par l'insonorisation.
    pub muted: bool,
    /// La ligne était coupée : l'appel n'a même pas sonné.
    pub cut: bool,
    pub act: u8,
    pub automates: u32,
    pub synced: u32,
    pub total: f64,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RivalState {
    #[default]
    Absent,
    Active,
    Ruined,
    Allied,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Rival {
    pub state: RivalState,
    /// Part de marché prise à l'atelier (1 = forte, 0 = aucune).
    pub strength: f64,
    pub price_wars: u32,
}

/// Acte II : la ville.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct City {
    /// Nombre d'horloges synchronisées (dans l'ordre de la liste).
    pub synced: u32,
    pub influence: f64,
    pub rivals: Vec<Rival>,
    /// Part de la production réservée aux horloges (0 à 1).
    pub reserve: f64,
    /// Rouages mis de côté pour les horloges et les mécanismes.
    pub parts: f64,
    pub line_cut: bool,
    pub sensation_timer: f64,
    pub sensations: u32,
    /// Dernière sensation montrée (pour ne pas la répéter deux fois de suite).
    pub sensation_last: u32,
    pub tuesday_timer: f64,
    /// Jours passés sur le mardi figé.
    pub tuesdays: u32,
    pub frozen: bool,
    pub voicemails: u32,
}

/// Acte III : le temps.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct TimeAct {
    /// Secondes de temps remontées.
    pub rewound: f64,
    /// Temps du récit au début de l'acte III.
    pub story0: f64,
    pub target: f64,
    /// Quantités de chaque mécanisme (produites ou achetées).
    pub gens: [f64; 4],
    pub bought: [u32; 4],
    pub thoughts_seen: u32,
    pub thought_timer: f64,
    /// Dernier jour du passé déjà raconté.
    pub past_day: i32,
    pub loops: u32,
    pub tried: Vec<u8>,
    pub reached: bool,
}

/// Actes IV et V : après.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct After {
    pub interlude_done: bool,
    pub rest: f64,
    pub links: u32,
    pub memories: u32,
    pub thoughts: u32,
    pub ruminations: f64,
    /// Secondes depuis la dernière touche.
    pub idle: f64,
    /// Agitation : monte quand on martèle le clavier.
    pub agitation: f64,
    pub sleeps: u32,
    pub empty_day: bool,
    pub last_day: i32,
    pub heard: u32,
    pub talks: u32,
    pub relapses: u32,
    pub let_go: u32,
    pub intro_step: u32,
    pub act4_time: f64,
    // Acte V
    pub clock_total: f64,
    pub clock_left: f64,
    pub shown: Vec<u32>,
    pub finished: bool,
    pub ended_at: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct State {
    pub version: u32,
    pub lang: Lang,
    pub intro_done: bool,
    pub act: u8,
    /// Dernier acte dont l'écran de transition a été vu.
    pub act_seen: u8,

    /// Temps de jeu réel cumulé, en secondes.
    pub time: f64,
    /// Temps du récit (secondes depuis le jour 1 à minuit).
    pub story: f64,
    pub rng: u64,

    // --- Rouages ---
    pub gears: f64,
    pub total: f64,
    pub sold: f64,
    pub hand_made: u64,
    /// Instant (temps de jeu) du tout premier rouage fait à la main.
    pub first_gear_time: Option<f64>,
    pub craft_budget: f64,

    // --- Commerce ---
    pub funds: f64,
    pub price: f64,
    pub metal: f64,
    pub metal_price: f64,
    pub metal_phase: f64,
    pub metal_noise: f64,
    pub lots_bought: u32,
    pub marketing: u32,

    // --- Machines ---
    pub automates: u32,
    pub presses: u32,

    // --- Ressort moteur ---
    pub tension: f64,
    /// Usure cachée. Jamais affichée.
    pub wear: f64,
    pub windings: u64,
    /// Temps restant de grippage (machines à l'arrêt).
    pub jam: f64,
    pub jams: u32,
    /// Temps restant de distraction (Anselme a été prévenu d'un appel).
    pub distracted: f64,

    // --- Calcul ---
    pub compute: bool,
    pub conscience: u32,
    pub cons_free: u32,
    pub next_cons: f64,
    pub procs: u32,
    pub mem: u32,
    pub cycles: f64,
    pub mem_full_once: bool,

    // --- Récit ---
    pub done: Vec<String>,
    pub notes_seen: Vec<String>,
    pub phone_timer: f64,
    pub ringing: f64,
    /// La clochette a déjà tinté pour l'appel en cours.
    pub ring_signaled: bool,
    pub calls: Vec<CallRecord>,

    pub city: City,
    pub tm: TimeAct,
    pub after: After,

    // --- Mesures lissées pour l'affichage ---
    pub prod_ema: f64,
    pub sales_ema: f64,

    pub log: Vec<LogEntry>,
    /// Nombre total d'entrées jamais écrites (sert à garder la position du défilement).
    pub log_count: u64,
}

impl Default for State {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        State {
            version: 2,
            lang: Lang::Fr,
            intro_done: false,
            act: 1,
            act_seen: 1,
            time: 0.0,
            // Le jeu commence un lundi, en fin de matinée.
            story: 11.0 * 3600.0,
            rng: seed,
            gears: 0.0,
            total: 0.0,
            sold: 0.0,
            hand_made: 0,
            first_gear_time: None,
            craft_budget: 10.0,
            funds: 0.0,
            price: 0.25,
            metal: 1000.0,
            metal_price: 16.0,
            metal_phase: 0.0,
            metal_noise: 0.0,
            lots_bought: 0,
            marketing: 0,
            automates: 0,
            presses: 0,
            tension: 0.0,
            wear: 0.0,
            windings: 0,
            jam: 0.0,
            jams: 0,
            distracted: 0.0,
            compute: false,
            conscience: 0,
            cons_free: 0,
            next_cons: 3000.0,
            procs: 1,
            mem: 1,
            cycles: 0.0,
            mem_full_once: false,
            done: Vec::new(),
            notes_seen: Vec::new(),
            phone_timer: 240.0,
            ringing: 0.0,
            ring_signaled: false,
            calls: Vec::new(),
            city: City { reserve: 0.5, ..City::default() },
            tm: TimeAct::default(),
            after: After::default(),
            prod_ema: 0.0,
            sales_ema: 0.0,
            log: Vec::new(),
            log_count: 0,
        }
    }
}

pub const DAY_SECS: f64 = 86_400.0;
/// Entrées du journal conservées (toute une partie y tient largement).
pub const LOG_CAP: usize = 3000;

impl State {
    pub fn has(&self, id: &str) -> bool {
        self.done.iter().any(|d| d == id)
    }

    pub fn mark(&mut self, id: &str) {
        if !self.has(id) {
            self.done.push(id.to_string());
        }
    }

    pub fn seen(&self, id: &str) -> bool {
        self.notes_seen.iter().any(|d| d == id)
    }

    pub fn calls_missed(&self) -> usize {
        self.calls.len()
    }

    pub fn calls_signaled(&self) -> usize {
        self.calls.iter().filter(|c| c.signaled).count()
    }

    /// Jour du récit (peut devenir négatif quand on remonte le temps).
    pub fn day(&self) -> i32 {
        (self.story / DAY_SECS).floor() as i32 + 1
    }

    /// Heure du récit (0..86400).
    pub fn hour_secs(&self) -> f64 {
        self.story.rem_euclid(DAY_SECS)
    }

    /// Nombre pseudo-aléatoire dans [0, 1).
    pub fn rand(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn log(&mut self, kind: LogKind, fr: impl Into<String>, en: impl Into<String>) {
        let day = self.day();
        self.log.push(LogEntry { day, fr: fr.into(), en: en.into(), kind });
        self.log_count += 1;
        if self.log.len() > LOG_CAP {
            self.log.drain(0..self.log.len() - LOG_CAP);
        }
    }

    pub fn log_tr(&mut self, kind: LogKind, t: &crate::i18n::Tr) {
        self.log(kind, t[0], t[1]);
    }

    /// Mise à niveau d'une sauvegarde plus ancienne.
    pub fn migrate(&mut self) {
        if self.version < 2 {
            // Les versions 1 n'avaient pas de calendrier du récit.
            self.story = 11.0 * 3600.0 + self.time * DAY_SECS / crate::sim::DAY_LEN;
            if self.city.reserve == 0.0 {
                self.city.reserve = 0.5;
            }
            if self.act >= 2 {
                self.act_seen = 1;
            }
            self.version = 2;
        }
    }
}
