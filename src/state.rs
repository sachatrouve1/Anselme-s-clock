//! État complet d'une partie (sérialisé dans la sauvegarde).
//!
//! Certains champs ne sont jamais affichés pendant la partie : ils
//! mémorisent ce que le joueur a fait (ou fait taire) et serviront aux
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
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogEntry {
    pub day: u32,
    pub fr: String,
    pub en: String,
    pub kind: LogKind,
}

/// Un appel de Lise, avec ce que faisait le joueur à ce moment-là.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CallRecord {
    /// Temps de jeu réel (secondes) au moment de l'appel.
    pub time: f64,
    pub day: u32,
    pub answered: bool,
    /// Rendu silencieux par l'insonorisation.
    pub muted: bool,
    pub automates: u32,
    pub total: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct State {
    pub version: u32,
    pub lang: Lang,
    pub intro_done: bool,
    pub act: u8,
    pub act_end_seen: bool,

    /// Temps de jeu réel cumulé, en secondes.
    pub time: f64,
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
    /// Temps restant de distraction (après un appel décroché).
    pub distracted: f64,

    // --- Calcul ---
    pub compute: bool,
    pub conscience: u32,
    pub cons_free: u32,
    pub next_cons: f64,
    pub procs: u32,
    pub mem: u32,
    pub cycles: f64,

    // --- Récit ---
    pub done: Vec<String>,
    pub notes_seen: Vec<String>,
    pub phone_timer: f64,
    pub ringing: f64,
    pub calls: Vec<CallRecord>,

    // --- Mesures lissées pour l'affichage ---
    pub prod_ema: f64,
    pub sales_ema: f64,

    pub log: Vec<LogEntry>,
}

impl Default for State {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        State {
            version: 1,
            lang: Lang::Fr,
            intro_done: false,
            act: 1,
            act_end_seen: false,
            time: 0.0,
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
            done: Vec::new(),
            notes_seen: Vec::new(),
            phone_timer: 240.0,
            ringing: 0.0,
            calls: Vec::new(),
            prod_ema: 0.0,
            sales_ema: 0.0,
            log: Vec::new(),
        }
    }
}

impl State {
    pub fn has(&self, id: &str) -> bool {
        self.done.iter().any(|d| d == id)
    }

    pub fn calls_missed(&self) -> usize {
        self.calls.iter().filter(|c| !c.answered).count()
    }

    pub fn calls_answered(&self) -> usize {
        self.calls.iter().filter(|c| c.answered).count()
    }

    pub fn day(&self) -> u32 {
        1 + (self.time / crate::sim::DAY_LEN) as u32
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
        if self.log.len() > 200 {
            self.log.drain(0..self.log.len() - 200);
        }
    }
}
