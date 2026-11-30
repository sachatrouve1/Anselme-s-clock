//! Règles du jeu : production, économie, ressort, calcul, téléphone.

use crate::content::{self, NOTES, PROJECTS, Project, SIGNALS};
use crate::state::{CallRecord, DAY_SECS, LogKind, State};
use crate::{after, city, time};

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
        automate: f("p_oil", 1.25) * f("p_helix", 1.5) * f("a2_annex", 2.0),
        press: f("p_anchor", 2.0) * f("a2_annex", 2.0) * f("a2_steam", 3.0),
        global: f("p_quiet", 1.1) * f("a2_night", 2.0),
        lot: METAL_PER_LOT * f("p_wire", 1.5) * f("p_foundry", 2.0) * f("a2_mint", 5.0),
        metal_use: f("p_filings", 0.8),
        demand: f("p_window", 2.0) * f("p_ledger", 1.5),
        marketing: f("p_sign", 1.5) * f("a2_paper", 2.0),
        cycles: f("p_parallel", 2.0) * f("p_quantum", 3.0) * f("a2_cut", 1.25) * f("a3_filter", 2.0),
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
    1000.0 * (s.mem as f64).powf(1.75)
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
    3.0 * (0.25 / s.price.max(0.01)).powi(2) * mk.powi(s.marketing as i32) * m.demand * city::rival_drag(s)
}

pub fn visible_projects(s: &State) -> Vec<&'static Project> {
    if s.act > 3 {
        return Vec::new();
    }
    PROJECTS
        .iter()
        .filter(|p| !s.has(p.id) && (p.cond)(s))
        .take(6)
        .collect()
}

pub fn can_afford(s: &State, p: &Project) -> bool {
    s.cycles >= p.cycles && s.funds >= p.funds && s.city.influence >= p.infl && s.city.parts >= p.parts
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
    s.city.influence -= p.infl;
    s.city.parts -= p.parts;
    s.done.push(p.id.to_string());
    s.log(
        LogKind::Info,
        format!("Projet terminé : {}", p.name[0]),
        format!("Project complete: {}", p.name[1]),
    );
    if let Some(r) = p.result {
        s.log(LogKind::Memory, r[0], r[1]);
        // Comprendre libère de la place.
        s.conscience += 2;
        s.cons_free += 2;
    }
    match p.id {
        "p_city" => {
            s.act = 2;
            city::enter(s);
        }
        "a2_cut" => s.city.line_cut = true,
        "a2_hour" => {
            s.act = 3;
            time::enter(s);
        }
        _ => {}
    }
}

/// La machine fait tinter sa clochette pour prévenir Anselme qu'on l'appelle.
/// Il ne décroche jamais, mais il s'arrête un instant : la production ralentit.
pub fn signal_phone(s: &mut State) {
    if s.ringing <= 0.0 || s.ring_signaled {
        return;
    }
    s.ring_signaled = true;
    let n = s.calls_signaled();
    let t = SIGNALS[n.min(SIGNALS.len() - 1)];
    s.log(LogKind::Phone, t[0], t[1]);
    s.distracted = 8.0;
}

fn record_call(s: &mut State, signaled: bool, muted: bool, cut: bool) {
    let rec = CallRecord {
        time: s.time,
        day: s.day(),
        signaled,
        muted,
        cut,
        act: s.act,
        automates: s.automates,
        synced: s.city.synced,
        total: s.total,
    };
    s.calls.push(rec);
}

// ---------- Boucle ----------

pub fn tick(s: &mut State) {
    let dt = DT;
    s.time += dt;
    match s.act {
        4 => {
            after::tick4(s, dt);
            return;
        }
        5 => {
            after::tick5(s, dt);
            return;
        }
        _ => {}
    }
    if s.act == 1 || (s.act == 2 && !s.city.frozen) {
        s.story += dt * DAY_SECS / DAY_LEN;
    }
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
    // À partir de l'acte II, une part de la production est mise de côté.
    let reserved = if s.act >= 2 { made * s.city.reserve } else { 0.0 };
    s.city.parts += reserved;
    s.gears += made - reserved;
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
    if s.act >= 2 {
        city::tick(s, dt);
    }
    if s.act == 3 {
        time::tick(s, dt);
    }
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
    } else if s.rand() < s.wear * 0.001 * dt {
        s.jam = 6.0 + 14.0 * s.rand();
        s.jams += 1;
        // Les premiers grippages sont signalés ; ensuite, on s'y habitue.
        if s.jams <= 3 {
            s.log(
                LogKind::Warn,
                "Grippage ! Les machines sont à l'arrêt.",
                "Jam! The machines have stopped.",
            );
        } else if s.jams % 10 == 0 {
            s.log(LogKind::Quiet, "Grippage.", "Jam.");
        }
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

/// Points de conscience gagnés après l'acte I : la machine voit un peu plus loin.
static AWARENESS: &[crate::i18n::Tr] = &[
    ["Nouveau point de conscience. La ville paraît plus nette.", "New point of awareness. The town looks sharper."],
    ["Nouveau point de conscience. Quelque chose vous échappe encore.", "New point of awareness. Something still escapes you."],
    ["Nouveau point de conscience. Vous entendez mieux le silence de l'étage.", "New point of awareness. You hear the silence upstairs more clearly."],
    ["Nouveau point de conscience. Vous préféreriez ne pas.", "New point of awareness. You would rather not."],
    ["Nouveau point de conscience. Les rouages vous paraissent soudain très petits.", "New point of awareness. The gears suddenly seem very small."],
    ["Nouveau point de conscience. Vous remarquez que vos mains sont sales.", "New point of awareness. You notice your hands are dirty."],
    ["Nouveau point de conscience. Il y a une question. Vous ne la posez pas.", "New point of awareness. There is a question. You don't ask it."],
];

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
        } else if s.act >= 2 {
            let t = AWARENESS[s.conscience as usize % AWARENESS.len()];
            s.log(LogKind::Info, t[0], t[1]);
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
        if s.cycles >= cycles_cap(s) {
            s.mem_full_once = true;
        }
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
            let signaled = s.ring_signaled;
            s.ring_signaled = false;
            record_call(s, signaled, false, false);
            s.log(LogKind::Phone, "Appel manqué : Lise", "Missed call: Lise");
            if s.act >= 2 {
                city::voicemail(s);
            }
        }
        return;
    }
    s.phone_timer -= dt;
    if s.phone_timer <= 0.0 {
        s.phone_timer = 200.0 + 240.0 * s.rand();
        if s.city.line_cut {
            // Plus rien ne sonne. L'appel a lieu quand même.
            record_call(s, false, false, true);
        } else if s.has("p_quiet") {
            record_call(s, false, true, false);
            s.log(LogKind::Quiet, "…", "…");
        } else {
            s.ringing = RING_DURATION;
            s.log(
                LogKind::Phone,
                "Le téléphone sonne. Anselme ne lève pas la tête.",
                "The phone is ringing. Anselme doesn't look up.",
            );
        }
    }
}

fn check_notes(s: &mut State) {
    for n in NOTES {
        if !s.notes_seen.iter().any(|id| id == n.id) && (n.cond)(s) {
            s.notes_seen.push(n.id.to_string());
            let kind = if n.id.starts_with("s_") { LogKind::Info } else { LogKind::Note };
            s.log(kind, n.text[0], n.text[1]);
            // Une note à la fois : elles ont le temps d'être lues.
            break;
        }
    }
}

pub fn day_name(s: &State) -> &'static crate::i18n::Tr {
    &content::DAYS[(s.day() - 1).rem_euclid(7) as usize]
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::state::RivalState;

    /// Un joueur glouton simulé, pour mesurer le rythme des actes I à III.
    pub fn bot_step(s: &mut State, i: u64) {
        if s.act >= 4 {
            return;
        }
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
        if s.act == 2 {
            s.city.reserve = 0.6;
            if let Some(r) = city::blocking_rival(s) {
                if s.city.rivals[r].state == RivalState::Active {
                    city::negotiate(s);
                    if s.funds > city::war_cost(s, r) * 3.0 {
                        city::price_war(s);
                    }
                }
            }
            city::sync_next(s);
        }
        if s.act == 3 {
            s.city.reserve = 0.7;
            for g in (0..4).rev() {
                time::buy_gen(s, g);
            }
        }
        // Garder de quoi payer le métal.
        let reserve = lot_cost(s) * 2.0 + if s.act == 2 { city::next_clock(s).map_or(0.0, |c| c.funds) } else { 0.0 };
        loop {
            let a = automate_cost(s);
            let m = marketing_cost(s);
            let p = if s.has("p_press") { press_cost(s) } else { f64::INFINITY };
            let want_mkt = demand(s) < machine_rate(s) * (1.0 - if s.act >= 2 { s.city.reserve } else { 0.0 }) * 1.3 && s.price < 0.12;
            let c = if want_mkt { m } else if p < a * 25.0 { p } else { a };
            if s.funds - reserve < c {
                break;
            }
            if c == m { buy_marketing(s) } else if c == p { buy_press(s) } else { buy_automate(s) }
        }
    }

    /// Joueur patient pour les actes IV et V : il attend, puis agit.
    pub fn bot_after(s: &mut State, i: u64) {
        if i % 50 != 0 {
            return;
        }
        let act = |s: &mut State, f: fn(&mut State)| {
            after::on_key(s);
            f(s);
        };
        if s.act == 4 {
            if s.ringing > 0.0 && s.after.rest >= 15.0 {
                return act(s, after::answer);
            }
            if s.after.rest < 30.0 {
                return;
            }
            if after::can_open_door(s) {
                return act(s, after::open_door);
            }
            if s.city.line_cut && !s.has("g_line") {
                return act(s, after::reconnect);
            }
            if !s.has("g_eat") {
                return act(s, after::eat);
            }
            if !s.has("g_shutters") {
                return act(s, after::shutters);
            }
            if s.after.thoughts > 2 && s.after.rest >= after::let_go_cost(s) + 10.0 {
                return act(s, after::let_go);
            }
            if s.after.links >= 1 && s.after.memories < 6 && s.after.rest >= after::box_cost(s) + 10.0 {
                return act(s, after::open_box);
            }
            if s.after.heard < 3 {
                return act(s, after::listen);
            }
            if s.after.rest > 60.0 && s.after.sleeps < 6 {
                act(s, after::sleep);
            }
        } else if s.act == 5 {
            after::dismantle(s);
        }
    }

    #[test]
    fn pacing_full() {
        let mut s = State::default();
        s.rng = 42;
        let mut marks: Vec<(String, f64)> = Vec::new();
        let mark = |m: &str, t: f64, marks: &mut Vec<(String, f64)>| {
            if !marks.iter().any(|(x, _)| x == m) {
                marks.push((m.to_string(), t));
            }
        };
        let mut i = 0u64;
        let limit = 14.0 * 3600.0;
        while s.time < limit && !after::last_gear_ready(&s) {
            if s.act == 3 && s.tm.reached {
                mark("boucle 4h16", s.time, &mut marks);
                after::enter4(&mut s);
            }
            if s.act >= 4 {
                bot_after(&mut s, i);
            } else {
                bot_step(&mut s, i);
            }
            tick(&mut s);
            i += 1;
            mark(&format!("acte {}", s.act), s.time, &mut marks);
            for id in ["p_press", "p_city", "a2_hour", "a3_maker"] {
                if s.has(id) {
                    mark(id, s.time, &mut marks);
                }
            }
            if i % 18000 == 0 {
                println!(
                    "{:>5.0} min act={} total={} synced={} infl={:.0} parts={:.3e} funds={:.3e} prod={:.3e} rew={:.1}% mem={} rest={:.0} links={} mem4={} th={}",
                    s.time / 60.0, s.act, crate::i18n::num(crate::i18n::Lang::Fr, s.total), s.city.synced, s.city.influence,
                    s.city.parts, s.funds, s.prod_ema,
                    100.0 * s.tm.rewound / s.tm.target.max(1.0), s.mem, s.after.rest, s.after.links, s.after.memories, s.after.thoughts
                );
            }
        }
        for (m, t) in &marks {
            println!("{m:>14} à {:>5.1} min", t / 60.0);
        }
        println!("fin: {:.1} min, act={}, appels={}", s.time / 60.0, s.act, s.calls.len());
        println!("faits: {:?}", s.done.iter().filter(|d| d.starts_with("a")).collect::<Vec<_>>());
        println!("visibles: {:?}", visible_projects(&s).iter().map(|p| (p.id, p.cycles)).collect::<Vec<_>>());
        println!("cycles {:.0}/{:.0} rate {:.0} procs {} mem {} gens {:?} bought {:?}", s.cycles, cycles_cap(&s), cycles_rate(&s), s.procs, s.mem, s.tm.gens, s.tm.bought);
        assert!(after::last_gear_ready(&s), "la partie n'a pas été terminée par le bot");
        let pages = after::ending_pages(&s);
        assert!(pages.len() >= 5);
    }
}

#[cfg(test)]
mod snapshots {
    use super::tests::{bot_after, bot_step};
    use super::*;
    use crate::{Screen, View};

    fn play_until(s: &mut State, i: &mut u64, stop: impl Fn(&State) -> bool) {
        while !stop(s) && s.time < 14.0 * 3600.0 {
            if s.act == 3 && s.tm.reached {
                after::enter4(s);
                s.after.interlude_done = true;
            }
            if s.act >= 4 { bot_after(s, *i) } else { bot_step(s, *i) }
            tick(s);
            *i += 1;
        }
    }

    fn show(s: &State, screen: Screen, tab: usize, label: &str) {
        let v = View { screen, tab, blink: true, scroll: 0, seen_count: 0 };
        println!("===== {label} =====\n{}", crate::ui::tests::render(s, &v, 130, 40));
    }

    #[test]
    fn snapshots_all() {
        let mut s = State::default();
        s.rng = 42;
        s.act_seen = 9;
        s.lang = if std::env::var("SNAP_EN").is_ok() { crate::i18n::Lang::En } else { crate::i18n::Lang::Fr };
        let mut i = 0;
        play_until(&mut s, &mut i, |s| s.act == 2 && s.city.synced >= 5);
        show(&s, Screen::Game, 1, "acte II, ville");
        play_until(&mut s, &mut i, |s| s.act == 3 && s.tm.rewound > s.tm.target * 0.3);
        show(&s, Screen::Game, 2, "acte III, temps");
        show(&s, Screen::Game, 0, "acte III, atelier");
        show(&s, Screen::Loop(None), 0, "boucle");
        s.tm.loops = 2;
        show(&s, Screen::Loop(None), 0, "boucle, 3e fois");
        show(&s, Screen::Stay(2), 0, "rester");
        show(&s, Screen::Interlude(4), 0, "interlude");
        play_until(&mut s, &mut i, |s| s.act == 4 && s.after.act4_time > 900.0);
        show(&s, Screen::Game, 0, "acte IV");
        play_until(&mut s, &mut i, |s| s.act == 5 && s.after.clock_left < s.after.clock_total * 0.5);
        show(&s, Screen::Game, 0, "acte V");
        show(&s, Screen::Ending(2), 0, "fin, page 3");
        show(&s, Screen::Ending(3), 0, "fin, avant-dernière page");
        show(&s, Screen::Ending(4), 0, "fin, dernière page");
        show(&s, Screen::Finished, 0, "après la fin");
    }
}

#[cfg(test)]
mod fixtures {
    use super::tests::bot_step;
    use super::*;

    /// Écrit une sauvegarde arrêtée à 4 h 16 (pour tester la boucle à la main).
    /// `FIXTURE_OUT=chemin cargo test fixture_loop -- --ignored`
    #[test]
    #[ignore]
    fn fixture_loop() {
        let out = std::env::var("FIXTURE_OUT").expect("FIXTURE_OUT");
        let mut s = State::default();
        s.rng = 42;
        s.intro_done = true;
        let mut i = 0;
        while !(s.act == 3 && s.tm.reached) {
            bot_step(&mut s, i);
            tick(&mut s);
            i += 1;
        }
        s.act_seen = 3;
        std::fs::create_dir_all(std::path::Path::new(&out).parent().unwrap()).unwrap();
        std::fs::write(out, serde_json::to_string(&s).unwrap()).unwrap();
    }
}

