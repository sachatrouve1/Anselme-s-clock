//! Acte II : la ville. Synchroniser toutes les horloges sur celle de l'atelier.
//! (Étape cachée : la colère.)

use crate::i18n::Tr;
use crate::state::{LogKind, Rival, RivalState, State};

pub struct TownClock {
    pub name: Tr,
    pub parts: f64,
    pub funds: f64,
    pub infl: f64,
    /// Influence produite par seconde une fois synchronisée.
    pub rate: f64,
    /// Horloge tenue par un concurrent : il faut d'abord régler son cas.
    pub rival: Option<usize>,
}

pub static CLOCKS: [TownClock; 12] = [
    TownClock { name: ["Café du Commerce", "Café du Commerce"], parts: 20e3, funds: 20e3, infl: 0.0, rate: 1.0, rival: None },
    TownClock { name: ["Bureau de poste", "Post office"], parts: 60e3, funds: 50e3, infl: 0.0, rate: 2.0, rival: None },
    TownClock { name: ["Pharmacie Morel", "Morel's pharmacy"], parts: 150e3, funds: 100e3, infl: 20.0, rate: 4.0, rival: None },
    TownClock { name: ["École communale", "Village school"], parts: 400e3, funds: 200e3, infl: 100.0, rate: 7.0, rival: None },
    TownClock { name: ["Horlogerie Brun", "Brun's clock shop"], parts: 800e3, funds: 300e3, infl: 300.0, rate: 10.0, rival: Some(0) },
    TownClock { name: ["Marché couvert", "Covered market"], parts: 2e6, funds: 600e3, infl: 800.0, rate: 16.0, rival: None },
    TownClock { name: ["Hôpital Saint-Jean", "Saint-Jean hospital"], parts: 4e6, funds: 5e5, infl: 2e3, rate: 25.0, rival: None },
    TownClock { name: ["Église Saint-Rémi", "Saint-Rémi church"], parts: 8e6, funds: 1e6, infl: 5e3, rate: 40.0, rival: None },
    TownClock { name: ["Horlogerie Ruiz", "Ruiz's clock shop"], parts: 14e6, funds: 1.5e6, infl: 10e3, rate: 60.0, rival: Some(1) },
    TownClock { name: ["Gare", "Railway station"], parts: 25e6, funds: 2e6, infl: 20e3, rate: 90.0, rival: None },
    TownClock { name: ["Horlogerie Lenoir", "Lenoir's clock shop"], parts: 40e6, funds: 3e6, infl: 35e3, rate: 130.0, rival: Some(2) },
    TownClock { name: ["Beffroi", "Belfry"], parts: 70e6, funds: 5e6, infl: 50e3, rate: 200.0, rival: None },
];

pub struct RivalInfo {
    pub name: Tr,
    /// Nombre d'horloges synchronisées à partir duquel il apparaît.
    pub appears_at: u32,
    pub war_cost: f64,
    pub deal_infl: f64,
    pub arrive: Tr,
    pub war: Tr,
    pub ruin: Tr,
    pub deal: Tr,
}

pub static RIVALS: [RivalInfo; 3] = [
    RivalInfo {
        name: ["Les sœurs Brun", "The Brun sisters"],
        appears_at: 1,
        war_cost: 20e3,
        deal_infl: 200.0,
        arrive: [
            "Les sœurs Brun baissent leurs prix. Vos clients traversent la rue.",
            "The Brun sisters cut their prices. Your customers cross the street.",
        ],
        war: [
            "Vous vendez à perte devant leur vitrine. Odette Brun vous regarde faire.",
            "You sell at a loss in front of their window. Odette Brun watches you do it.",
        ],
        ruin: [
            "Les sœurs Brun ont fermé. Odette a baissé le rideau en pleurant. Elles tenaient la boutique depuis quarante ans.",
            "The Brun sisters have closed. Odette pulled down the shutter in tears. They had run the shop for forty years.",
        ],
        deal: [
            "Accord avec les sœurs Brun. Odette vous serre la main longtemps. « Margot venait nous voir le jeudi, vous savez. Elle nous manque. »",
            "Agreement with the Brun sisters. Odette holds your hand a long time. \"Margot used to visit us on Thursdays, you know. We miss her.\"",
        ],
    },
    RivalInfo {
        name: ["Fernand Ruiz", "Fernand Ruiz"],
        appears_at: 5,
        war_cost: 400e3,
        deal_infl: 4e3,
        arrive: [
            "Fernand Ruiz ouvre une deuxième boutique, près de la gare.",
            "Fernand Ruiz opens a second shop, near the station.",
        ],
        war: [
            "Vous rachetez ses fournisseurs un par un. Fernand ne comprend pas pourquoi.",
            "You buy out his suppliers one by one. Fernand doesn't understand why.",
        ],
        ruin: [
            "Fernand a vendu ses outils. Il a trois enfants. Le plus jeune venait regarder vos automates par la vitrine.",
            "Fernand has sold his tools. He has three children. The youngest used to watch your automatons through the window.",
        ],
        deal: [
            "Fernand accepte de régler son horloge sur la vôtre. Il vous dévisage : « Vous avez l'air épuisé, Anselme. » Vous ne répondez pas.",
            "Fernand agrees to set his clock to yours. He studies you: \"You look exhausted, Anselme.\" You don't answer.",
        ],
    },
    RivalInfo {
        name: ["Victor Lenoir", "Victor Lenoir"],
        appears_at: 8,
        war_cost: 3e6,
        deal_infl: 25e3,
        arrive: [
            "Victor Lenoir, le plus ancien horloger de la ville, refuse de régler son horloge sur la vôtre.",
            "Victor Lenoir, the town's oldest watchmaker, refuses to set his clock to yours.",
        ],
        war: [
            "Vous inondez la ville de rouages. Victor ne baisse pas ses prix. Il attend.",
            "You flood the town with gears. Victor doesn't lower his prices. He waits.",
        ],
        ruin: [
            "Victor Lenoir a fermé. Il est venu devant votre vitrine, il a regardé longtemps, et il est reparti sans rien dire.",
            "Victor Lenoir has closed. He came to your window, looked for a long time, and left without a word.",
        ],
        deal: [
            "Victor signe. Il hésite, puis : « J'ai su, pour Margot. Si un jour vous voulez parler… » Vous rangez le contrat sans lever les yeux.",
            "Victor signs. He hesitates, then: \"I heard, about Margot. If you ever want to talk…\" You put the contract away without looking up.",
        ],
    },
];

/// Ce que « perçoit » la machine. Des sensations qu'une machine n'a pas.
pub static SENSATIONS: &[Tr] = &[
    ["Capteur thermique : mains froides.", "Thermal sensor: hands cold."],
    [
        "Niveau d'énergie insuffisant. Dernier repas : inconnu.",
        "Energy level insufficient. Last meal: unknown.",
    ],
    [
        "Capteur de lumière : il fait jour. Aucune donnée de sommeil.",
        "Light sensor: it is daytime. No sleep data.",
    ],
    [
        "Fréquence mesurée : 112 battements par minute. Source inconnue.",
        "Measured frequency: 112 beats per minute. Source unknown.",
    ],
    [
        "Pression thoracique anormale. Aucune pièce concernée.",
        "Abnormal chest pressure. No part affected.",
    ],
    [
        "Humidité détectée sur les joues. Origine inconnue.",
        "Moisture detected on the cheeks. Origin unknown.",
    ],
    [
        "Tremblement des mains : 4 hertz. Les machines ne tremblent pas.",
        "Hand tremor: 4 hertz. Machines don't tremble.",
    ],
];

/// Fragments de répondeur, entendus de loin quand personne ne décroche.
pub static VOICE_FRAGMENTS: &[Tr] = &[
    ["Répondeur : « Papa, c'est moi… »", "Answering machine: \"Dad, it's me…\""],
    ["Répondeur : « … juste savoir si tu… »", "Answering machine: \"… just wanted to know if you…\""],
    ["Répondeur : « … les volets étaient fermés… »", "Answering machine: \"… the shutters were closed…\""],
    ["Répondeur : « … trois semaines, papa… »", "Answering machine: \"… three weeks, Dad…\""],
    ["Répondeur : « … elle était ma mère aussi… »", "Answering machine: \"… she was my mother too…\""],
    ["Répondeur : « … rappelle-moi. »", "Answering machine: \"… call me back.\""],
];

pub fn enter(s: &mut State) {
    if s.city.rivals.len() < RIVALS.len() {
        s.city.rivals = vec![Rival::default(); RIVALS.len()];
    }
    s.city.sensation_timer = 120.0;
    s.city.reserve = 0.5;
}

pub fn influence_rate(s: &State) -> f64 {
    let base: f64 = CLOCKS.iter().take(s.city.synced as usize).map(|c| c.rate).sum();
    let f = |id: &str| if s.has(id) { 2.0 } else { 1.0 };
    base * f("a2_decree") * f("a2_bells")
}

/// Multiplicateur de demande : les concurrents prennent des clients.
pub fn rival_drag(s: &State) -> f64 {
    let sum: f64 = s
        .city
        .rivals
        .iter()
        .filter(|r| r.state == RivalState::Active)
        .map(|r| r.strength)
        .sum();
    1.0 / (1.0 + sum)
}

pub fn next_clock(s: &State) -> Option<&'static TownClock> {
    CLOCKS.get(s.city.synced as usize)
}

/// Le concurrent qui bloque l'horloge suivante, s'il y en a un.
pub fn blocking_rival(s: &State) -> Option<usize> {
    let c = next_clock(s)?;
    let r = c.rival?;
    match s.city.rivals.get(r).map(|r| r.state) {
        Some(RivalState::Ruined) | Some(RivalState::Allied) => None,
        _ => Some(r),
    }
}

/// Le premier concurrent encore actif (cible des actions).
pub fn target_rival(s: &State) -> Option<usize> {
    s.city.rivals.iter().position(|r| r.state == RivalState::Active)
}

pub fn can_sync(s: &State) -> bool {
    match next_clock(s) {
        Some(c) => {
            blocking_rival(s).is_none() && s.city.parts >= c.parts && s.funds >= c.funds && s.city.influence >= c.infl
        }
        None => false,
    }
}

pub fn sync_next(s: &mut State) {
    if s.act != 2 || !can_sync(s) {
        return;
    }
    let c = next_clock(s).unwrap();
    s.city.parts -= c.parts;
    s.funds -= c.funds;
    s.city.influence -= c.infl;
    s.city.synced += 1;
    // Chaque horloge réglée élargit un peu la conscience.
    s.conscience += 1;
    s.cons_free += 1;
    s.log(
        LogKind::Info,
        format!("Horloge synchronisée : {}", c.name[0]),
        format!("Clock synchronised: {}", c.name[1]),
    );
}

pub fn war_cost(s: &State, i: usize) -> f64 {
    RIVALS[i].war_cost * 1.6f64.powi(s.city.rivals[i].price_wars as i32)
}

pub fn price_war(s: &mut State) {
    let Some(i) = target_rival(s) else { return };
    let c = war_cost(s, i);
    if s.funds < c {
        return;
    }
    s.funds -= c;
    let r = &mut s.city.rivals[i];
    r.price_wars += 1;
    r.strength -= 0.25;
    if r.strength <= 0.01 {
        r.strength = 0.0;
        r.state = RivalState::Ruined;
        s.log_tr(LogKind::Warn, &RIVALS[i].ruin);
    } else {
        s.log_tr(LogKind::Info, &RIVALS[i].war);
    }
}

pub fn negotiate(s: &mut State) {
    let Some(i) = target_rival(s) else { return };
    let c = RIVALS[i].deal_infl;
    if s.city.influence < c {
        return;
    }
    s.city.influence -= c;
    let r = &mut s.city.rivals[i];
    r.state = RivalState::Allied;
    r.strength = 0.0;
    s.log_tr(LogKind::Info, &RIVALS[i].deal);
}

pub fn reserve_up(s: &mut State) {
    s.city.reserve = ((s.city.reserve * 10.0).round() + 1.0).min(10.0) / 10.0;
}

pub fn reserve_down(s: &mut State) {
    s.city.reserve = ((s.city.reserve * 10.0).round() - 1.0).max(0.0) / 10.0;
}

pub fn ruined_count(s: &State) -> usize {
    s.city.rivals.iter().filter(|r| r.state == RivalState::Ruined).count()
}

pub fn tick(s: &mut State, dt: f64) {
    if s.city.rivals.len() < RIVALS.len() {
        enter(s);
    }
    s.city.influence += influence_rate(s) * dt;

    // Arrivée des concurrents (acte II uniquement).
    if s.act == 2 {
        for (i, info) in RIVALS.iter().enumerate() {
            if s.city.rivals[i].state == RivalState::Absent && s.city.synced >= info.appears_at {
                s.city.rivals[i].state = RivalState::Active;
                s.city.rivals[i].strength = 1.0;
                s.log_tr(LogKind::Warn, &info.arrive);
            }
        }
    }

    // Sensations impossibles.
    if s.act == 2 || s.act == 3 {
        s.city.sensation_timer -= dt;
        if s.city.sensation_timer <= 0.0 {
            s.city.sensation_timer = 150.0 + 150.0 * s.rand();
            let t = SENSATIONS[s.city.sensations as usize % SENSATIONS.len()];
            s.city.sensations += 1;
            s.log(LogKind::Info, t[0], t[1]);
        }
    }

    // Le calendrier se fige sur un mardi.
    if s.act == 2 && !s.city.frozen && s.day().rem_euclid(7) == 2 {
        s.city.frozen = true;
    }
    if s.city.frozen && s.act == 2 {
        s.city.tuesday_timer += dt;
        if s.city.tuesday_timer >= crate::sim::DAY_LEN {
            s.city.tuesday_timer = 0.0;
            s.log(LogKind::Quiet, "Mardi.", "Tuesday.");
        }
    }
}

/// Fragment de répondeur pour un appel manqué de l'acte II.
pub fn voicemail(s: &mut State) {
    let i = s.city.voicemails as usize;
    if i < VOICE_FRAGMENTS.len() {
        let t = VOICE_FRAGMENTS[i];
        s.log(LogKind::Phone, t[0], t[1]);
    }
    s.city.voicemails += 1;
}
