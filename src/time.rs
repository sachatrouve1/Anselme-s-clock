//! Acte III : le temps. Remonter jusqu'à 4 h 16, la minute d'avant.
//! (Étape cachée : le marchandage.)

use crate::i18n::Tr;
use crate::state::{DAY_SECS, LogKind, State};

pub struct Gen {
    pub name: Tr,
    pub desc: Tr,
    pub parts: f64,
    pub growth: f64,
    pub infl: f64,
    /// Projet nécessaire pour l'acheter.
    pub unlock: Option<&'static str>,
}

pub static GENS: [Gen; 4] = [
    Gen {
        name: ["Échappement inverse", "Reverse escapement"],
        desc: ["remonte 10 s par seconde", "winds back 10 s per second"],
        parts: 5e6,
        growth: 1.15,
        infl: 0.0,
        unlock: None,
    },
    Gen {
        name: ["Balancier rétrograde", "Retrograde balance"],
        desc: ["fabrique des échappements", "builds escapements"],
        parts: 2e7,
        growth: 1.18,
        infl: 5e3,
        unlock: Some("a3_order"),
    },
    Gen {
        name: ["Cœur du beffroi", "Belfry heart"],
        desc: ["fabrique des balanciers", "builds balances"],
        parts: 6e7,
        growth: 1.22,
        infl: 5e4,
        unlock: Some("a3_procs"),
    },
    Gen {
        name: ["Échappement du monde", "World escapement"],
        desc: ["fabrique des cœurs", "builds hearts"],
        parts: 1.5e8,
        growth: 1.3,
        infl: 5e5,
        unlock: Some("a3_memory"),
    },
];

const REWIND_PER_GEN0: f64 = 10.0;
const CASCADE: f64 = 0.03;

/// Heure de la mort de Margot : 4 h 17, douze jours avant le début du jeu.
pub const DEATH_DAY: i32 = -12;
pub const TARGET_HOUR: f64 = 4.0 * 3600.0 + 16.0 * 60.0;

pub fn enter(s: &mut State) {
    s.tm.story0 = s.story;
    let target_story = (DEATH_DAY - 1) as f64 * DAY_SECS + TARGET_HOUR;
    s.tm.target = s.story - target_story;
    s.tm.past_day = s.day();
    s.tm.thought_timer = 30.0;
}

pub fn gen_unlocked(s: &State, i: usize) -> bool {
    GENS[i].unlock.is_none_or(|id| s.has(id))
}

pub fn gen_cost(s: &State, i: usize) -> (f64, f64) {
    let k = GENS[i].growth.powi(s.tm.bought[i] as i32);
    (GENS[i].parts * k, GENS[i].infl * k)
}

pub fn buy_gen(s: &mut State, i: usize) {
    if s.act != 3 || !gen_unlocked(s, i) {
        return;
    }
    let (p, inf) = gen_cost(s, i);
    if s.city.parts >= p && s.city.influence >= inf {
        s.city.parts -= p;
        s.city.influence -= inf;
        s.tm.bought[i] += 1;
        s.tm.gens[i] += 1.0;
    }
}

pub fn rewind_mult(s: &State) -> f64 {
    let mut m = if s.has("a3_gild") { 2.0 } else { 1.0 };
    for id in ["a3_order", "a3_origin", "a3_procs", "a3_memory", "a3_dial"] {
        if s.has(id) {
            m *= 1.5;
        }
    }
    m
}

pub fn rewind_rate(s: &State) -> f64 {
    s.tm.gens[0] * REWIND_PER_GEN0 * rewind_mult(s)
}

/// Jusqu'où le mécanisme accepte de remonter, selon ce qui a été compris.
/// Chaque palier demande un projet d'introspection.
pub fn rewind_limit(s: &State) -> (f64, Option<(&'static str, Tr)>) {
    let t = s.tm.target;
    let gates: [(&str, f64, &str, Tr); 4] = [
        ("a3_order", 0.25, "s_gate1", [
            "Le mécanisme résiste. Quelque chose, dans la consigne, ne tourne pas rond.",
            "The mechanism resists. Something in the instruction doesn't run true.",
        ]),
        ("a3_procs", 0.5, "s_gate2", [
            "Le mécanisme résiste. Il faut comprendre ce qui calcule.",
            "The mechanism resists. You need to understand what is doing the computing.",
        ]),
        ("a3_memory", 0.75, "s_gate3", [
            "Le mécanisme résiste. La mémoire est pleine de choses qui ne devraient pas y être.",
            "The mechanism resists. Memory is full of things that shouldn't be there.",
        ]),
        ("a3_maker", 1.0, "s_minute", [
            "4 h 17. Une minute de trop. Le mécanisme refuse d'aller plus loin.",
            "4:17. One minute too many. The mechanism refuses to go further.",
        ]),
    ];
    for (id, frac, note, text) in gates {
        if !s.has(id) {
            let lim = if frac >= 1.0 { t - 60.0 } else { t * frac };
            return (lim, Some((note, text)));
        }
    }
    (t, None)
}

/// Le temps restant à remonter.
pub fn remaining(s: &State) -> f64 {
    (s.tm.target - s.tm.rewound).max(0.0)
}

pub fn tick(s: &mut State, dt: f64) {
    if s.tm.target <= 0.0 {
        enter(s);
    }
    // Cascade : chaque mécanisme fabrique celui du dessous.
    for i in (1..4).rev() {
        let add = s.tm.gens[i] * CASCADE * dt;
        s.tm.gens[i - 1] += add;
    }
    let (limit, barrier) = rewind_limit(s);
    let before = s.tm.rewound;
    s.tm.rewound = (s.tm.rewound + rewind_rate(s) * dt).min(limit);
    if before < limit && s.tm.rewound >= limit {
        if let Some((id, t)) = barrier {
            if !s.seen(id) {
                s.notes_seen.push(id.into());
                s.log(LogKind::Warn, t[0], t[1]);
            }
        }
    }
    s.story = s.tm.story0 - s.tm.rewound;
    if s.has("a3_maker") && s.tm.rewound >= s.tm.target {
        s.tm.reached = true;
    }

    narrate_past(s);
    intrusive_thoughts(s, dt);
}

fn narrate_past(s: &mut State) {
    let d = s.day();
    // Au plus un jour raconté par pas, pour laisser le temps de lire.
    if d < s.tm.past_day {
        s.tm.past_day -= 1;
        let day = s.tm.past_day;
        if day >= 2 {
            let calls: Vec<_> = s.calls.iter().filter(|c| c.day == day).cloned().collect();
            for c in calls.iter().take(2) {
                let (fr, en) = if c.cut {
                    (
                        format!("Jour {day}. Lise a appelé. La ligne était coupée."),
                        format!("Day {day}. Lise called. The line was cut."),
                    )
                } else if c.muted {
                    (
                        format!("Jour {day}. Lise a appelé. L'atelier était insonorisé."),
                        format!("Day {day}. Lise called. The workshop was soundproofed."),
                    )
                } else if c.signaled {
                    (
                        format!("Jour {day}. Lise a appelé. La clochette a tinté. Personne n'a décroché."),
                        format!("Day {day}. Lise called. The little bell rang. Nobody picked up."),
                    )
                } else {
                    (
                        format!("Jour {day}. Lise a appelé. Vous fabriquiez des rouages. {} automates.", c.automates),
                        format!("Day {day}. Lise called. You were making gears. {} automatons.", c.automates),
                    )
                };
                s.log(LogKind::Memory, fr, en);
            }
        } else if day == 1 {
            s.log(
                LogKind::Memory,
                "Jour 1. Une petite machine fabrique son premier rouage. Il est un peu de travers.",
                "Day 1. A little machine makes its first gear. It's a little crooked.",
            );
        } else {
            let i = (-day) as usize;
            if let Some(t) = PAST.get(i) {
                s.log(LogKind::Memory, format!("Jour {day}. {}", t[0]), format!("Day {day}. {}", t[1]));
            }
        }
    }
}

fn intrusive_thoughts(s: &mut State, dt: f64) {
    if s.has("a3_filter") {
        return;
    }
    let cap = crate::sim::cycles_cap(s);
    if s.cycles < cap * 0.98 {
        return;
    }
    s.tm.thought_timer -= dt;
    if s.tm.thought_timer <= 0.0 {
        s.tm.thought_timer = 20.0 + 25.0 * s.rand();
        let t = THOUGHTS[s.tm.thoughts_seen as usize % THOUGHTS.len()];
        s.tm.thoughts_seen += 1;
        s.log(LogKind::Thought, t[0], t[1]);
        // Les pensées encombrent la mémoire.
        s.cycles *= 0.9;
    }
}

/// Doit-on faire « vaciller » un libellé de l'interface ? (acte III)
pub fn flicker(s: &State, salt: u64) -> bool {
    if s.act != 3 {
        return false;
    }
    let slot = (s.time / 0.4) as u64;
    let h = (slot ^ salt.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 58;
    h == 0 && (slot % 3 == 0)
}

/// Pensées parasites : fragments de Margot qui débordent de la mémoire.
pub static THOUGHTS: &[Tr] = &[
    ["Margot aimait le bleu de Prusse.", "Margot loved Prussian blue."],
    ["Le cadran, elle voulait des chiffres romains.", "The dial — she wanted Roman numerals."],
    ["Elle chantait faux. Exprès, disait-elle.", "She sang off-key. On purpose, she said."],
    ["Le jeudi, elle allait chez les sœurs Brun.", "On Thursdays, she went to see the Brun sisters."],
    ["Ses mains froides, en hiver. Toujours.", "Her cold hands, in winter. Always."],
    ["Elle m'appelait « mon horloger ».", "She called me \"my watchmaker\"."],
    ["L'escalier craque à la septième marche.", "The stairs creak on the seventh step."],
    [
        "Elle dort à l'étage. Elle dort à l'étage. Elle dort.",
        "She's sleeping upstairs. She's sleeping upstairs. She's sleeping.",
    ],
    ["La lampe de chevet est restée allumée.", "The bedside lamp was left on."],
    ["Elle a dit quelque chose. Quoi ?", "She said something. What?"],
    ["« Appelle… »", "\"Call…\""],
    ["Le médecin a dit : quelques mois.", "The doctor said: a few months."],
    ["Il reste une boîte de thé à la bergamote.", "There's still a tin of bergamot tea."],
    [
        "Elle riait quand je me concentrais. Je tire la langue, paraît-il.",
        "She laughed when I concentrated. Apparently I stick my tongue out.",
    ],
    ["Sa place, à table.", "Her place at the table."],
    ["Les draps sentent encore.", "The sheets still smell of her."],
    ["Lise lui ressemble quand elle se fâche.", "Lise looks like her when she's angry."],
    ["Il faisait encore nuit.", "It was still dark."],
    ["Une minute. Il restait une minute.", "One minute. There was one minute left."],
    ["Pourquoi je ne suis pas monté plus tôt ?", "Why didn't I go up sooner?"],
];

/// Les jours d'avant le jeu, racontés en remontant (index = -jour).
pub static PAST: &[Tr] = &[
    [
        "Vous allumez une machine pour la première fois. Vous lui dites : aide-moi à gagner du temps.",
        "You switch on a machine for the first time. You tell it: help me buy some time.",
    ],
    ["L'atelier est resté éclairé toute la nuit.", "The workshop stayed lit all night."],
    [
        "Lise est repartie. Elle a laissé un mot sur l'établi : « Appelle-moi. Je t'aime. »",
        "Lise left. She put a note on the workbench: \"Call me. I love you.\"",
    ],
    [
        "Lise a dormi dans son ancienne chambre. Vous l'avez entendue pleurer. Vous n'êtes pas monté.",
        "Lise slept in her old room. You heard her crying. You didn't go up.",
    ],
    [
        "Vous avez dit à Lise que tout allait bien. Elle n'a pas cru un mot.",
        "You told Lise everything was fine. She didn't believe a word.",
    ],
    [
        "L'enterrement. Il pleuvait. Vous avez regardé votre montre du début à la fin.",
        "The funeral. It was raining. You looked at your watch from start to finish.",
    ],
    ["Les fleurs. Trop de fleurs. L'atelier sentait l'église.", "Flowers. Too many flowers. The workshop smelled like a church."],
    [
        "Les pompes funèbres. Il a fallu choisir. Vous avez choisi le premier modèle.",
        "The undertaker. You had to choose. You chose the first one.",
    ],
    ["Bertin a apporté une soupe. Vous ne l'avez pas mangée.", "Bertin brought some soup. You didn't eat it."],
    ["Vous avez remonté toutes les horloges de la maison. Deux fois.", "You wound every clock in the house. Twice."],
    [
        "Lise est arrivée par le premier train. Elle ne vous a rien reproché. C'était pire.",
        "Lise arrived on the first train. She didn't blame you for anything. That was worse.",
    ],
    [
        "Le médecin est venu pour les papiers. Il a écrit une heure : 4 h 17.",
        "The doctor came for the paperwork. He wrote down a time: 4:17.",
    ],
    ["4 h 16.", "4:16."],
];

// ---------------------------------------------------------------------------
// La boucle de 4 h 16
// ---------------------------------------------------------------------------

pub struct Choice {
    pub label: Tr,
    pub outcome: Tr,
}

pub static LOOP_INTRO: Tr = [
    "4 h 16.\n\nLa chambre, à l'étage. La lampe de chevet est allumée. Margot respire mal.\nElle vous regarde. Elle sourit quand même.\n\n« Appelle Lise », dit-elle.\n\nIl reste une minute.",
    "4:16.\n\nThe bedroom, upstairs. The bedside lamp is on. Margot is struggling to breathe.\nShe looks at you. She smiles anyway.\n\n\"Call Lise,\" she says.\n\nThere is one minute left.",
];

pub static LOOP_AGAIN: Tr = [
    "Le temps reboucle.\n\n4 h 16. La lampe. Sa respiration. « Appelle Lise. »\n\nIl reste une minute.",
    "Time loops.\n\n4:16. The lamp. Her breathing. \"Call Lise.\"\n\nThere is one minute left.",
];

pub static CHOICES: [Choice; 4] = [
    Choice {
        label: ["Descendre finir le mécanisme", "Go down and finish the mechanism"],
        outcome: [
            "Vous descendez à l'atelier. Vos mains savent quoi faire. Elles ont toujours su.\nLe mécanisme est presque terminé quand l'horloge de l'atelier marque 4 h 17.\n\nÀ l'étage, le silence.",
            "You go down to the workshop. Your hands know what to do. They always have.\nThe mechanism is almost finished when the workshop clock strikes 4:17.\n\nUpstairs, silence.",
        ],
    },
    Choice {
        label: ["Appeler le médecin", "Call the doctor"],
        outcome: [
            "Vous composez le numéro. Ça sonne. Vous expliquez. On vous dit qu'on arrive.\nPersonne ne peut arriver en une minute.\n\n4 h 17.",
            "You dial the number. It rings. You explain. They say they're on their way.\nNobody can arrive in one minute.\n\n4:17.",
        ],
    },
    Choice {
        label: ["Appeler Lise", "Call Lise"],
        outcome: [
            "Vous prenez le combiné. Vos doigts cherchent le numéro de Lise.\nVous ne vous en souvenez pas. Vous l'avez su par cœur pendant trente ans.\n\n4 h 17.",
            "You pick up the receiver. Your fingers search for Lise's number.\nYou can't remember it. You've known it by heart for thirty years.\n\n4:17.",
        ],
    },
    Choice {
        label: ["Remonter le ressort au maximum", "Wind the spring to the maximum"],
        outcome: [
            "Tout s'accélère : vos pensées, vos mains, l'horloge. Gagner du temps.\nLa minute passe plus vite que jamais.\n\n4 h 17.",
            "Everything speeds up: your thoughts, your hands, the clock. Buy some time.\nThe minute goes by faster than ever.\n\n4:17.",
        ],
    },
];

pub static STAY_LABEL: Tr = ["Rester auprès d'elle", "Stay with her"];
pub static STAY_HINT: Tr = ["(ne change rien)", "(changes nothing)"];

pub static STAY: &[Tr] = &[
    [
        "Vous ne faites rien.\n\nVous vous asseyez au bord du lit. Vous prenez sa main.\nElle est chaude.",
        "You do nothing.\n\nYou sit on the edge of the bed. You take her hand.\nIt is warm.",
    ],
    [
        "« Tu as toujours été lent pour les choses importantes, mon horloger. »\n\nElle rit un peu. Ça la fait tousser.",
        "\"You've always been slow with the important things, my watchmaker.\"\n\nShe laughs a little. It makes her cough.",
    ],
    [
        "« Appelle Lise. Demain. Promets-le. »\n\nVous promettez.",
        "\"Call Lise. Tomorrow. Promise me.\"\n\nYou promise.",
    ],
    [
        "« Et arrête-toi un peu. Les horloges, ça se remonte. Pas les gens. »",
        "\"And stop for a while. Clocks can be wound back up. People can't.\"",
    ],
    [
        "L'horloge de l'atelier marque 4 h 17.\n\nVous ne la regardez pas.",
        "The workshop clock strikes 4:17.\n\nYou don't look at it.",
    ],
    ["4 h 18.", "4:18."],
    [
        "Le temps reprend. Il n'y a plus rien à remonter.\n\nQuelque part dans l'atelier, un ressort trop tendu depuis trop longtemps cède.",
        "Time moves on. There is nothing left to wind back.\n\nSomewhere in the workshop, a spring wound too tight for too long gives way.",
    ],
];

/// Faux message de plantage affiché quand le ressort casse.
/// La dernière ligne est un indice discret : il faut relancer.
pub fn fake_panic(l: crate::i18n::Lang) -> String {
    let hint = l.t(
        "note: le ressort a cédé. Relancez l'atelier quand vous serez prêt.",
        "note: the mainspring gave way. Restart the workshop when you are ready.",
    );
    format!(
        "\nthread 'main' panicked at src/sim.rs:417:13:\nassertion failed: spring.tension <= spring.limit\n  left: 1.0000000000000002\n right: 1.0\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n{hint}\n"
    )
}
