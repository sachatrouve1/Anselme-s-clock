//! Contenu du jeu : projets de recherche, notes d'Anselme, appels de Lise.
//!
//! Tous les textes sont donnés en paire [français, anglais].

use crate::i18n::Tr;
use crate::state::State;

pub struct Project {
    pub id: &'static str,
    pub name: Tr,
    pub desc: Tr,
    pub cycles: f64,
    pub funds: f64,
    pub gears: f64,
    pub cond: fn(&State) -> bool,
}

pub static PROJECTS: &[Project] = &[
    Project {
        id: "p_wire",
        name: ["Tréfilage fin", "Fine wire drawing"],
        desc: ["+50 % de métal par lot", "+50% metal per batch"],
        cycles: 500.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.compute,
    },
    Project {
        id: "p_oil",
        name: ["Huile d'horloger", "Watchmaker's oil"],
        desc: ["Automates +25 %", "Automatons +25%"],
        cycles: 800.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.compute && s.automates >= 5,
    },
    Project {
        id: "p_spring",
        name: ["Ressort moteur", "Mainspring"],
        desc: [
            "Un ressort à remonter. Plus il est tendu, plus tout va vite.",
            "A spring to wind. The tighter it is, the faster everything goes.",
        ],
        cycles: 1200.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.compute && s.automates >= 12,
    },
    Project {
        id: "p_sign",
        name: ["Enseigne dorée", "Gilded sign"],
        desc: ["Effet du marketing ×1,5", "Marketing effect ×1.5"],
        cycles: 1500.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.compute && s.marketing >= 1,
    },
    Project {
        id: "p_clerk",
        name: ["Commis aux achats", "Purchasing clerk"],
        desc: [
            "Rachète du métal quand le stock baisse",
            "Buys metal when stock runs low",
        ],
        cycles: 2000.0,
        funds: 300.0,
        gears: 0.0,
        cond: |s| s.compute && s.lots_bought >= 4,
    },
    Project {
        id: "p_helix",
        name: ["Denture hélicoïdale", "Helical teeth"],
        desc: ["Automates +50 %", "Automatons +50%"],
        cycles: 3000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.has("p_oil") && s.automates >= 15,
    },
    Project {
        id: "p_price",
        name: ["Le juste prix", "The right price"],
        desc: [
            "Ajuste le prix de vente automatiquement",
            "Adjusts the selling price automatically",
        ],
        cycles: 3500.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.compute && s.sold >= 8000.0,
    },
    Project {
        id: "p_parallel",
        name: ["Calcul en parallèle", "Parallel computing"],
        desc: ["Cycles ×2", "Cycles ×2"],
        cycles: 4000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.procs + s.mem >= 6,
    },
    Project {
        id: "p_autowind",
        name: ["Remontage automatique", "Automatic winding"],
        desc: [
            "Le ressort se remonte tout seul. Plus besoin d'y penser.",
            "The spring winds itself. No need to think about it anymore.",
        ],
        cycles: 5000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.has("p_spring") && s.windings >= 40,
    },
    Project {
        id: "p_quiet",
        name: ["Insonorisation", "Soundproofing"],
        desc: [
            "Le téléphone ne dérange plus l'atelier. Production +10 %",
            "The phone no longer disturbs the workshop. Output +10%",
        ],
        cycles: 4500.0,
        funds: 500.0,
        gears: 0.0,
        cond: |s| s.calls_missed() >= 4,
    },
    Project {
        id: "p_press",
        name: ["Presse à balancier", "Fly press"],
        desc: ["Débloque les presses", "Unlocks presses"],
        cycles: 6000.0,
        funds: 2500.0,
        gears: 0.0,
        cond: |s| s.automates >= 30,
    },
    Project {
        id: "p_filings",
        name: ["Récupérer la limaille", "Reclaim the filings"],
        desc: ["−20 % de métal par rouage", "−20% metal per gear"],
        cycles: 7000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.has("p_wire") && s.total >= 40_000.0,
    },
    Project {
        id: "p_forced",
        name: ["Remontage forcé", "Forced winding"],
        desc: [
            "Le ressort peut dépasser 100 %. Ça tiendra.",
            "The spring can go past 100%. It will hold.",
        ],
        cycles: 9000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.has("p_autowind") && s.total >= 80_000.0,
    },
    Project {
        id: "p_window",
        name: ["Vitrine sur rue", "Shop window"],
        desc: ["Demande ×2", "Demand ×2"],
        cycles: 10_000.0,
        funds: 8000.0,
        gears: 0.0,
        cond: |s| s.sold >= 100_000.0,
    },
    Project {
        id: "p_foundry",
        name: ["Petite fonderie", "Small foundry"],
        desc: ["Métal par lot ×2", "Metal per batch ×2"],
        cycles: 12_000.0,
        funds: 15_000.0,
        gears: 0.0,
        cond: |s| s.has("p_filings") && s.presses >= 3,
    },
    Project {
        id: "p_anchor",
        name: ["Échappement à ancre", "Anchor escapement"],
        desc: ["Presses ×2", "Presses ×2"],
        cycles: 16_000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.presses >= 8,
    },
    Project {
        id: "p_quantum",
        name: ["Pensée rayonnante", "Radiant thought"],
        desc: ["Cycles ×3", "Cycles ×3"],
        cycles: 20_000.0,
        funds: 0.0,
        gears: 0.0,
        cond: |s| s.has("p_parallel") && s.conscience >= 10,
    },
    Project {
        id: "p_ledger",
        name: ["Grand livre", "Grand ledger"],
        desc: ["Demande ×1,5, marketing moins cher", "Demand ×1.5, cheaper marketing"],
        cycles: 24_000.0,
        funds: 40_000.0,
        gears: 0.0,
        cond: |s| s.has("p_window") && s.marketing >= 8,
    },
    Project {
        id: "p_city",
        name: ["Les horloges de la ville", "The town's clocks"],
        desc: [
            "Elles retardent toutes. Il faut y remédier.",
            "They are all running late. Something must be done.",
        ],
        cycles: 30_000.0,
        funds: 75_000.0,
        gears: 0.0,
        cond: |s| s.total >= 3_000_000.0,
    },
];

/// Note manuscrite d'Anselme, affichée une seule fois quand `cond` devient vraie.
pub struct Note {
    pub id: &'static str,
    pub text: Tr,
    pub cond: fn(&State) -> bool,
}

pub static NOTES: &[Note] = &[
    Note {
        id: "n_hello",
        text: [
            "Bonjour, petite machine. Je m'appelle Anselme. Je t'ai construite pour une seule chose : aide-moi à gagner du temps.",
            "Hello, little machine. My name is Anselme. I built you for one thing only: help me buy some time.",
        ],
        cond: |_| true,
    },
    Note {
        id: "n_first",
        text: [
            "Ton premier rouage. Un peu de travers. Les premiers le sont toujours.",
            "Your first gear. A little crooked. First ones always are.",
        ],
        cond: |s| s.hand_made >= 1 && s.notes_seen.len() >= 1,
    },
    Note {
        id: "n_ten",
        text: [
            "Un rouage, c'est une promesse : tant qu'il tourne, quelque chose avance.",
            "A gear is a promise: as long as it turns, something moves forward.",
        ],
        cond: |s| s.total >= 15.0,
    },
    Note {
        id: "n_sell",
        text: [
            "Margot dit que mes rouages sont trop beaux pour être vendus. Elle exagère. Vends-les.",
            "Margot says my gears are too pretty to sell. She exaggerates. Sell them.",
        ],
        cond: |s| s.sold >= 20.0,
    },
    Note {
        id: "n_metal",
        text: [
            "Achète le métal quand il est bon marché. Le vieux Bertin triche sur la balance, mais il est honnête sur le reste.",
            "Buy metal when it's cheap. Old Bertin cheats on the scales, but he's honest about everything else.",
        ],
        cond: |s| s.funds >= 15.0 || s.metal < 300.0,
    },
    Note {
        id: "n_auto",
        text: [
            "Un automate ! Il ne parle pas beaucoup. Comme moi, d'après Margot.",
            "An automaton! It doesn't say much. Like me, according to Margot.",
        ],
        cond: |s| s.automates >= 1,
    },
    Note {
        id: "n_late",
        text: [
            "Il est tard, je crois. L'atelier n'a pas de fenêtre de ce côté.",
            "It's late, I think. The workshop has no window on this side.",
        ],
        cond: |s| s.total >= 400.0,
    },
    Note {
        id: "n_compute",
        text: [
            "Tu penses ! Enfin, tu calcules. C'est un début. Moi aussi, au début, je calculais.",
            "You think! Well, you compute. It's a start. I used to compute too, at first.",
        ],
        cond: |s| s.compute,
    },
    Note {
        id: "n_let_ring",
        text: ["Laisse sonner. On a du travail.", "Let it ring. We have work to do."],
        cond: |s| s.calls_missed() >= 1,
    },
    Note {
        id: "n_coffee",
        text: [
            "Le café est froid. Je ne me souviens pas de l'avoir fait.",
            "The coffee is cold. I don't remember making it.",
        ],
        cond: |s| s.total >= 3000.0,
    },
    Note {
        id: "n_answered",
        text: [
            "Pas maintenant. Plus tard. Quand ce sera fini.",
            "Not now. Later. When it's finished.",
        ],
        cond: |s| s.calls_answered() >= 1,
    },
    Note {
        id: "n_ten_auto",
        text: [
            "Dix automates. Margot va rire quand elle verra ça.",
            "Ten automatons. Margot is going to laugh when she sees this.",
        ],
        cond: |s| s.automates >= 10,
    },
    Note {
        id: "n_spring",
        text: [
            "Le ressort moteur. Remonte-le et tout ira plus vite. Ne t'inquiète pas pour la tension : un bon ressort, ça tient.",
            "The mainspring. Wind it and everything will go faster. Don't worry about the tension: a good spring holds.",
        ],
        cond: |s| s.has("p_spring"),
    },
    Note {
        id: "n_jam",
        text: [
            "Un grippage. Ce n'est rien. Remonte un peu plus et ça repartira.",
            "A jam. It's nothing. Wind it a little more and it'll start again.",
        ],
        cond: |s| s.jams >= 1,
    },
    Note {
        id: "n_ribbon",
        text: [
            "J'ai trouvé un ruban bleu dans le tiroir de l'établi. Je l'ai remis où il était.",
            "I found a blue ribbon in the workbench drawer. I put it back where it was.",
        ],
        cond: |s| s.total >= 12_000.0,
    },
    Note {
        id: "n_talk",
        text: [
            "Les gens s'arrêtent devant la vitrine. D'habitude, c'est Margot qui leur parle. Elle sait parler aux gens.",
            "People stop in front of the shop. Usually Margot is the one who talks to them. She knows how to talk to people.",
        ],
        cond: |s| s.marketing >= 2,
    },
    Note {
        id: "n_autowind",
        text: [
            "Voilà. Tu n'as plus à y penser. C'est mieux comme ça.",
            "There. You don't have to think about it anymore. It's better this way.",
        ],
        cond: |s| s.has("p_autowind"),
    },
    Note {
        id: "n_quiet",
        text: [
            "Enfin un peu de calme. On travaille mieux sans ce bruit.",
            "Finally some quiet. We work better without that noise.",
        ],
        cond: |s| s.has("p_quiet"),
    },
    Note {
        id: "n_how_many",
        text: [
            "Combien de rouages faut-il pour une horloge parfaite ? Je crois que je le sais. Je crois que c'est beaucoup.",
            "How many gears does a perfect clock need? I think I know. I think it's a lot.",
        ],
        cond: |s| s.total >= 50_000.0,
    },
    Note {
        id: "n_press",
        text: [
            "Une presse ! Le sol tremble. Pas trop de bruit : Margot dort à l'étage.",
            "A press! The floor shakes. Not too loud: Margot is sleeping upstairs.",
        ],
        cond: |s| s.presses >= 1,
    },
    Note {
        id: "n_forced",
        text: [
            "Plus fort. Encore. Je te promets que ça tient.",
            "Tighter. More. I promise you it holds.",
        ],
        cond: |s| s.has("p_forced"),
    },
    Note {
        id: "n_dream",
        text: [
            "J'ai rêvé que l'horloge sonnait. C'est bizarre, je ne me souviens pas d'avoir dormi.",
            "I dreamt the clock was chiming. Strange, I don't remember sleeping.",
        ],
        cond: |s| s.total >= 200_000.0,
    },
    Note {
        id: "n_days",
        text: [
            "Quel jour on est ? Peu importe. Les jours, c'est pour les gens qui ont fini.",
            "What day is it? Doesn't matter. Days are for people who are done.",
        ],
        cond: |s| s.day() >= 25,
    },
    Note {
        id: "n_million",
        text: [
            "Un million. Ça devrait suffire. Ça ne suffit pas.",
            "One million. That should be enough. It isn't enough.",
        ],
        cond: |s| s.total >= 1_000_000.0,
    },
    Note {
        id: "n_clocks",
        text: [
            "Les horloges de la ville retardent. Toutes. Tu entends ? Margot déteste ça.",
            "The town's clocks are running late. All of them. Do you hear? Margot hates that.",
        ],
        cond: |s| s.total >= 3_000_000.0,
    },
];

/// Ce que l'on entend en décrochant, dans l'ordre.
pub static ANSWERS: &[Tr] = &[
    [
        "Vous décrochez. Une voix de femme : « Papa ? C'est moi. » Anselme secoue la tête depuis l'établi. Vous raccrochez.",
        "You pick up. A woman's voice: \"Dad? It's me.\" Anselme shakes his head from the workbench. You hang up.",
    ],
    [
        "« Papa, je sais que tu es là. » Anselme ne lève pas les yeux. Vous raccrochez.",
        "\"Dad, I know you're there.\" Anselme doesn't look up. You hang up.",
    ],
    [
        "« Tu manges, au moins ? » Anselme fait signe : plus tard. Vous raccrochez.",
        "\"Are you at least eating?\" Anselme gestures: later. You hang up.",
    ],
    [
        "« Je peux venir ce week-end. » Silence. Vous raccrochez.",
        "\"I can come this weekend.\" Silence. You hang up.",
    ],
    [
        "« Ce n'est pas ta faute, papa. » Anselme pose son outil. Puis le reprend. Vous raccrochez.",
        "\"It's not your fault, Dad.\" Anselme puts down his tool. Then picks it up again. You hang up.",
    ],
];

pub static DAYS: [Tr; 7] = [
    ["lundi", "Monday"],
    ["mardi", "Tuesday"],
    ["mercredi", "Wednesday"],
    ["jeudi", "Thursday"],
    ["vendredi", "Friday"],
    ["samedi", "Saturday"],
    ["dimanche", "Sunday"],
];
