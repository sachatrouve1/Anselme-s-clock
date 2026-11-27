//! Règles du jeu : production, économie, ressort, calcul, téléphone.

use crate::content::{self, ANSWERS, NOTES, PROJECTS, Project};
use crate::state::{CallRecord, LogKind, State};

/// Pas de simulation (secondes).
pub const DT: f64 = 0.1;
/// Durée d'une journée dans l'atelier (secondes réelles).
pub const DAY_LEN: f64 = 150.0;

const METAL_PER_LOT: f64 = 1000.0;
const AUTOMATE_RATE: f64 = 1.0;
const PRESS_RATE: f64 = 30.0;
const CYCLES_PER_PROC: f64 = 6.0;
const MAX_CRAFTS_PER_SEC: f64 = 15.0;
const RING_DURATION: f64 = 14.0;

pub struct Mults {
    pub automate: f64,
    pub press: f64,
    pub global: f64,
    pub lot: f64,
    pub metal_use: f64,
    pub demand: f64,
    pub marketing: f64,
    pub cycles: f64,
    pub tension_cap: f64,
}

pub fn mults(s: &State) -> Mults {
    let f = |id: &str, v: f64| if s.has(id) { v } else { 1.0 };
    Mults {
        automate: f("p_oil", 1.25) * f("p_helix", 1.5),
        press: f("p_anchor", 2.0),
        global: f("p_quiet", 1.1),
        lot: METAL_PER_LOT * f("p_wire", 1.5) * f("p_foundry", 2.0),
        metal_use: f("p_filings", 0.8),
        demand: f("p_window", 2.0) * f("p_ledger", 1.5),
        marketing: f("p_sign", 1.5),
        cycles: f("p_parallel", 2.0) * f("p_quantum", 3.0),
        tension_cap: if s.has("p_forced") { 1.5 } else { 1.0 },
    }
}

// ---------- Coûts ----------

pub fn automate_cost(s: &State) -> f64 {
    6.0 * 1.1f64.powi(s.automates as i32)
}

pub fn press_cost(s: &State) -> f64 {
    1500.0 * 1.13f64.powi(s.presses as i32)
}

pub fn marketing_cost(s: &State) -> f64 {
    let base = if s.has("p_ledger") { 60.0 } else { 100.0 };
    base * 1.75f64.powi(s.marketing as i32)
}

pub fn lot_cost(s: &State) -> f64 {
    s.metal_price
}

pub fn cycles_cap(s: &State) -> f64 {
    1000.0 * (s.mem as f64).powf(1.5)
}

pub fn cycles_rate(s: &State) -> f64 {
    s.procs as f64 * CYCLES_PER_PROC * mults(s).cycles
}

// ---------- Grandeurs dérivées ----------

pub fn spring_mult(s: &State) -> f64 {
    1.0 + s.tension
}

/// Production théorique des machines, en rouages par seconde.
pub fn machine_rate(s: &State) -> f64 {
    if s.jam > 0.0 {
        return 0.0;
    }
    let m = mults(s);
    let base = s.automates as f64 * AUTOMATE_RATE * m.automate + s.presses as f64 * PRESS_RATE * m.press;
    // L'usure ronge le rendement, sans jamais être annoncée.
    let erosion = 1.0 / (1.0 + 0.12 * s.wear);
    base * m.global * spring_mult(s) * erosion
}

pub fn demand(s: &State) -> f64 {
    let m = mults(s);
    let mk = 1.0 + 0.3 * m.marketing;
    3.0 * (0.25 / s.price.max(0.01)).powi(2) * mk.powi(s.marketing as i32) * m.demand
}

pub fn visible_projects(s: &State) -> Vec<&'static Project> {
    PROJECTS
        .iter()
        .filter(|p| !s.has(p.id) && (p.cond)(s))
        .take(6)
        .collect()
}

pub fn can_afford(s: &State, p: &Project) -> bool {
    s.cycles >= p.cycles && s.funds >= p.funds && s.gears >= p.gears
}

// ---------- Actions du joueur ----------

pub fn craft(s: &mut State) {
    if s.craft_budget < 1.0 {
        return;
    }
    let use_ = mults(s).metal_use;
    if s.metal < use_ {
        return;
    }
    s.craft_budget -= 1.0;
    s.metal -= use_;
    s.gears += 1.0;
    s.total += 1.0;
    s.hand_made += 1;
    if s.first_gear_time.is_none() {
        s.first_gear_time = Some(s.time);
    }
}

pub fn buy_metal(s: &mut State) -> bool {
    let c = lot_cost(s);
    if s.funds < c {
        return false;
    }
    s.funds -= c;
    s.metal += mults(s).lot;
    s.lots_bought += 1;
    // Acheter fait grimper le cours.
    s.metal_noise += 0.6;
    true
}

pub fn price_step(s: &State) -> f64 {
    if s.price < 1.0 { 0.01 } else if s.price < 10.0 { 0.1 } else { 1.0 }
}

pub fn price_up(s: &mut State) {
    s.price = ((s.price + price_step(s)) * 100.0).round() / 100.0;
}

pub fn price_down(s: &mut State) {
    let step = if s.price <= 1.0 { 0.01 } else { price_step(s) };
    s.price = (((s.price - step) * 100.0).round() / 100.0).max(0.01);
}

pub fn buy_automate(s: &mut State) {
    let c = automate_cost(s);
    if s.funds >= c {
        s.funds -= c;
        s.automates += 1;
    }
}

pub fn buy_press(s: &mut State) {
    if !s.has("p_press") {
        return;
    }
    let c = press_cost(s);
    if s.funds >= c {
        s.funds -= c;
        s.presses += 1;
    }
}

pub fn buy_marketing(s: &mut State) {
    let c = marketing_cost(s);
    if s.funds >= c {
        s.funds -= c;
        s.marketing += 1;
    }
}

pub fn wind(s: &mut State) {
    if !s.has("p_spring") {
        return;
    }
    let cap = mults(s).tension_cap;
    if s.tension < cap {
        s.tension = (s.tension + 0.05).min(cap);
        s.windings += 1;
    }
}

pub fn add_proc(s: &mut State) {
    if s.cons_free > 0 {
        s.cons_free -= 1;
        s.procs += 1;
    }
}

pub fn add_mem(s: &mut State) {
    if s.cons_free > 0 {
        s.cons_free -= 1;
        s.mem += 1;
    }
}

pub fn start_project(s: &mut State, index: usize) {
    let Some(p) = visible_projects(s).get(index).copied() else { return };
    if !can_afford(s, p) {
        return;
    }
    s.cycles -= p.cycles;
    s.funds -= p.funds;
    s.gears -= p.gears;
    s.done.push(p.id.to_string());
    s.log(
        LogKind::Info,
        format!("Projet terminé : {}", p.name[0]),
        format!("Project complete: {}", p.name[1]),
    );
    if p.id == "p_city" {
        s.act = 2;
    }
}

pub fn answer_phone(s: &mut State) {
    if s.ringing <= 0.0 {
        return;
    }
    s.ringing = 0.0;
    let n = s.calls_answered();
    let t = ANSWERS[n.min(ANSWERS.len() - 1)];
    record_call(s, true, false);
    s.log(LogKind::Phone, t[0], t[1]);
    // Le temps de l'appel, l'atelier tourne au ralenti.
    s.distracted = 8.0;
}

fn record_call(s: &mut State, answered: bool, muted: bool) {
    let rec = CallRecord {
        time: s.time,
        day: s.day(),
        answered,
        muted,
        automates: s.automates,
        total: s.total,
    };
    s.calls.push(rec);
}

// ---------- Boucle ----------

pub fn tick(s: &mut State) {
    let dt = DT;
    s.time += dt;
    s.craft_budget = (s.craft_budget + MAX_CRAFTS_PER_SEC * dt).min(MAX_CRAFTS_PER_SEC);

    update_market(s, dt);
    update_spring(s, dt);

    // Production des machines.
    let m = mults(s);
    let mut rate = machine_rate(s);
    if s.distracted > 0.0 {
        s.distracted -= dt;
        rate *= 0.25;
    }
    let wanted = rate * dt;
    let made = wanted.min(s.metal / m.metal_use).max(0.0);
    s.metal -= made * m.metal_use;
    s.gears += made;
    s.total += made;
    s.prod_ema += (made / dt - s.prod_ema) * 0.05;

    // Ventes.
    let noise = 0.75 + 0.5 * s.rand();
    let sold = (demand(s) * dt * noise).min(s.gears);
    s.gears -= sold;
    s.sold += sold;
    s.funds += sold * s.price;
    s.sales_ema += (sold / dt - s.sales_ema) * 0.05;

    if s.has("p_price") {
        auto_price(s);
    }
    if s.has("p_clerk") {
        let need = (machine_rate(s) * m.metal_use * 8.0).max(300.0);
        for _ in 0..20 {
            if s.metal >= need || !buy_metal(s) {
                break;
            }
        }
    }

    update_compute(s, dt);
    update_phone(s, dt);
    check_notes(s);
}

fn update_market(s: &mut State, dt: f64) {
    s.metal_phase += dt;
    s.metal_noise += (s.rand() - 0.5) * 0.4;
    s.metal_noise *= 0.995;
    let t = s.metal_phase;
    s.metal_price = (17.0 + 6.0 * (t / 41.0).sin() + 2.5 * (t / 13.0).sin() + s.metal_noise).max(6.0);
}

fn update_spring(s: &mut State, dt: f64) {
    if !s.has("p_spring") {
        return;
    }
    let cap = mults(s).tension_cap;
    // Le ressort se détend avec le temps.
    s.tension = (s.tension - 0.008 * dt).max(0.0);
    if s.has("p_autowind") {
        let target = if s.has("p_forced") { 1.4 } else { 0.9 };
        if s.tension < target {
            s.tension = (s.tension + 0.05).min(target).min(cap);
            s.windings += 1;
        }
    }
    // Usure cachée : elle monte quand le ressort est trop tendu.
    if s.tension > 0.5 {
        s.wear += (s.tension - 0.5).powi(2) * 0.004 * dt;
    } else {
        s.wear = (s.wear - 0.003 * dt).max(0.0);
    }
    s.wear = s.wear.min(4.0);

    if s.jam > 0.0 {
        s.jam -= dt;
        if s.jam <= 0.0 {
            s.jam = 0.0;
        }
    } else if s.rand() < s.wear * 0.003 * dt {
        s.jam = 6.0 + 14.0 * s.rand();
        s.jams += 1;
        s.log(
            LogKind::Warn,
            "Grippage ! Les machines sont à l'arrêt.",
            "Jam! The machines have stopped.",
        );
    }
}

fn auto_price(s: &mut State) {
    let d = demand(s);
    let flow = (machine_rate(s) + 0.5).max(1.0);
    // Garder environ dix secondes de stock.
    if s.gears > flow * 10.0 || d < flow * 0.9 {
        s.price = (s.price * 0.995).max(0.01);
    } else if s.gears < flow * 3.0 && d > flow * 1.1 {
        s.price *= 1.005;
    }
}

fn update_compute(s: &mut State, _dt: f64) {
    while s.total >= s.next_cons {
        s.next_cons *= 1.6;
        s.conscience += 1;
        s.cons_free += 1;
        if !s.compute {
            s.compute = true;
            s.log(
                LogKind::Info,
                "Quelque chose s'éveille dans vos engrenages.",
                "Something stirs in your gears.",
            );
        } else {
            s.log(
                LogKind::Info,
                "Nouveau point de conscience.",
                "New point of awareness.",
            );
        }
    }
    if s.compute {
        s.cycles = (s.cycles + cycles_rate(s) * DT).min(cycles_cap(s));
    }
}

fn update_phone(s: &mut State, dt: f64) {
    if s.total < 200.0 {
        return;
    }
    if s.ringing > 0.0 {
        s.ringing -= dt;
        if s.ringing <= 0.0 {
            s.ringing = 0.0;
            record_call(s, false, false);
            s.log(LogKind::Phone, "Appel manqué : Lise", "Missed call: Lise");
        }
        return;
    }
    s.phone_timer -= dt;
    if s.phone_timer <= 0.0 {
        s.phone_timer = 200.0 + 240.0 * s.rand();
        if s.has("p_quiet") {
            record_call(s, false, true);
            s.log(LogKind::Quiet, "…", "…");
        } else {
            s.ringing = RING_DURATION;
            s.log(LogKind::Phone, "Le téléphone sonne.", "The phone is ringing.");
        }
    }
}

fn check_notes(s: &mut State) {
    for n in NOTES {
        if !s.notes_seen.iter().any(|id| id == n.id) && (n.cond)(s) {
            s.notes_seen.push(n.id.to_string());
            s.log(LogKind::Note, n.text[0], n.text[1]);
            // Une note à la fois : elles ont le temps d'être lues.
            break;
        }
    }
}

pub fn day_name(s: &State) -> &'static crate::i18n::Tr {
    &content::DAYS[((s.day() - 1) % 7) as usize]
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Un joueur glouton simulé, pour mesurer le rythme de l'acte I.
    pub fn bot_step(s: &mut State, i: u64) {
        if i % 2 == 0 && s.automates < 25 {
            craft(s);
        }
        if !s.has("p_price") && i % 10 == 0 {
            let flow = machine_rate(s).max(2.0);
            if s.gears > flow * 6.0 {
                price_down(s);
            } else if s.gears < flow * 2.0 {
                price_up(s);
            }
        }
        if !s.has("p_clerk") {
            let need = (machine_rate(s) * 10.0).max(200.0);
            if s.metal < need && s.metal_price < 20.0 || s.metal < 50.0 {
                buy_metal(s);
            }
        }
        if s.has("p_spring") && s.tension < 0.95 {
            wind(s);
        }
        while s.cons_free > 0 {
            let next = visible_projects(s).iter().map(|p| p.cycles).fold(0.0, f64::max);
            if next > cycles_cap(s) || s.procs > s.mem * 2 { add_mem(s) } else { add_proc(s) }
        }
        for idx in 0..6 {
            start_project(s, idx);
        }
        // Garder de quoi payer le métal.
        let reserve = lot_cost(s) * 2.0;
        loop {
            let a = automate_cost(s);
            let m = marketing_cost(s);
            let p = if s.has("p_press") { press_cost(s) } else { f64::INFINITY };
            let want_mkt = demand(s) < machine_rate(s) * 1.3 && s.price < 0.12;
            let c = if want_mkt { m } else if p < a * 25.0 { p } else { a };
            if s.funds - reserve < c {
                break;
            }
            if c == m { buy_marketing(s) } else if c == p { buy_press(s) } else { buy_automate(s) }
        }
    }

    #[test]
    fn pacing_act1() {
        let mut s = State::default();
        s.rng = 42;
        let mut marks: Vec<(&str, f64)> = Vec::new();
        let mut i = 0u64;
        while s.act == 1 && s.time < 6.0 * 3600.0 {
            bot_step(&mut s, i);
            tick(&mut s);
            i += 1;
            for id in ["p_spring", "p_press", "p_autowind", "p_forced", "p_window", "p_city"] {
                if s.has(id) && !marks.iter().any(|(m, _)| *m == id) {
                    marks.push((id, s.time));
                }
            }
            if s.compute && !marks.iter().any(|(m, _)| *m == "compute") {
                marks.push(("compute", s.time));
            }
            if i % 6000 == 0 {
                println!(
                    "{:>5.0} min  total={:>12.0} auto={:>3} press={:>3} mkt={:>2} price={:.2} funds={:>10.0} cons={} p/m={}/{} wear={:.2} jams={} done={}",
                    s.time / 60.0, s.total, s.automates, s.presses, s.marketing, s.price, s.funds,
                    s.conscience, s.procs, s.mem, s.wear, s.jams, s.done.len()
                );
            }
        }
        for (m, t) in &marks {
            println!("{m:>12} à {:.1} min", t / 60.0);
        }
        println!("appels: {} manqués, {} rendus muets", s.calls_missed(), s.calls.iter().filter(|c| c.muted).count());
        println!("fin acte I: {:.1} min (acte={})", s.time / 60.0, s.act);
    }
}
