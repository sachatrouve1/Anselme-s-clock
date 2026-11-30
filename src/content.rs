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
    /// Influence (acte II et suivants).
    pub infl: f64,
    /// Rouages pris dans la réserve (acte II et suivants).
    pub parts: f64,
    pub cond: fn(&State) -> bool,
    /// Texte affiché quand le projet est terminé (réflexion, révélation…).
    pub result: Option<Tr>,
}

/// Valeurs par défaut pour alléger les déclarations.
const P: Project = Project {
    id: "",
    name: ["", ""],
    desc: ["", ""],
    cycles: 0.0,
    funds: 0.0,
    infl: 0.0,
    parts: 0.0,
    cond: |_| false,
    result: None,
};

pub static PROJECTS: &[Project] = &[
    Project {
        id: "p_wire",
        name: ["Tréfilage fin", "Fine wire drawing"],
        desc: ["+50 % de métal par lot", "+50% metal per batch"],
        cycles: 500.0,
        funds: 0.0,
        cond: |s| s.compute,
        ..P
    },
    Project {
        id: "p_oil",
        name: ["Huile d'horloger", "Watchmaker's oil"],
        desc: ["Automates +25 %", "Automatons +25%"],
        cycles: 800.0,
        funds: 0.0,
        cond: |s| s.compute && s.automates >= 5,
        ..P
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
        cond: |s| s.compute && s.automates >= 12,
        ..P
    },
    Project {
        id: "p_sign",
        name: ["Enseigne dorée", "Gilded sign"],
        desc: ["Effet du marketing ×1,5", "Marketing effect ×1.5"],
        cycles: 1500.0,
        funds: 0.0,
        cond: |s| s.compute && s.marketing >= 1,
        ..P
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
        cond: |s| s.compute && s.lots_bought >= 4,
        ..P
    },
    Project {
        id: "p_helix",
        name: ["Denture hélicoïdale", "Helical teeth"],
        desc: ["Automates +50 %", "Automatons +50%"],
        cycles: 3000.0,
        funds: 0.0,
        cond: |s| s.has("p_oil") && s.automates >= 15,
        ..P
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
        cond: |s| s.compute && s.sold >= 8000.0,
        ..P
    },
    Project {
        id: "p_parallel",
        name: ["Calcul en parallèle", "Parallel computing"],
        desc: ["Cycles ×2", "Cycles ×2"],
        cycles: 4000.0,
        funds: 0.0,
        cond: |s| s.procs + s.mem >= 6,
        ..P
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
        cond: |s| s.has("p_spring") && s.windings >= 40,
        ..P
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
        cond: |s| s.calls_missed() >= 4,
        ..P
    },
    Project {
        id: "p_press",
        name: ["Presse à balancier", "Fly press"],
        desc: ["Débloque les presses", "Unlocks presses"],
        cycles: 6000.0,
        funds: 2500.0,
        cond: |s| s.automates >= 30,
        ..P
    },
    Project {
        id: "p_filings",
        name: ["Récupérer la limaille", "Reclaim the filings"],
        desc: ["−20 % de métal par rouage", "−20% metal per gear"],
        cycles: 7000.0,
        funds: 0.0,
        cond: |s| s.has("p_wire") && s.total >= 40_000.0,
        ..P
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
        cond: |s| s.has("p_autowind") && s.total >= 80_000.0,
        ..P
    },
    Project {
        id: "p_window",
        name: ["Vitrine sur rue", "Shop window"],
        desc: ["Demande ×2", "Demand ×2"],
        cycles: 10_000.0,
        funds: 8000.0,
        cond: |s| s.sold >= 100_000.0,
        ..P
    },
    Project {
        id: "p_foundry",
        name: ["Petite fonderie", "Small foundry"],
        desc: ["Métal par lot ×2", "Metal per batch ×2"],
        cycles: 12_000.0,
        funds: 15_000.0,
        cond: |s| s.has("p_filings") && s.presses >= 3,
        ..P
    },
    Project {
        id: "p_anchor",
        name: ["Échappement à ancre", "Anchor escapement"],
        desc: ["Presses ×2", "Presses ×2"],
        cycles: 16_000.0,
        funds: 0.0,
        cond: |s| s.presses >= 8,
        ..P
    },
    Project {
        id: "p_quantum",
        name: ["Pensée rayonnante", "Radiant thought"],
        desc: ["Cycles ×3", "Cycles ×3"],
        cycles: 20_000.0,
        funds: 0.0,
        cond: |s| s.has("p_parallel") && s.conscience >= 10,
        ..P
    },
    Project {
        id: "p_ledger",
        name: ["Grand livre", "Grand ledger"],
        desc: ["Demande ×1,5, marketing moins cher", "Demand ×1.5, cheaper marketing"],
        cycles: 24_000.0,
        funds: 40_000.0,
        cond: |s| s.has("p_window") && s.marketing >= 8,
        ..P
    },
    Project {
        id: "p_city",
        name: ["Les horloges de Vaumoret", "The clocks of Vaumoret"],
        desc: [
            "Elles retardent toutes. Il faut y remédier.",
            "They are all running late. Something must be done.",
        ],
        cycles: 30_000.0,
        funds: 75_000.0,
        cond: |s| s.total >= 3_000_000.0,
        ..P
    },
    // ======================= Acte II : la ville =======================
    Project {
        id: "a2_annex",
        name: ["Ateliers annexes", "Annex workshops"],
        desc: ["Automates et presses ×2", "Automatons and presses ×2"],
        cycles: 25_000.0,
        funds: 50_000.0,
        cond: |s| s.act >= 2,
        ..P
    },
    Project {
        id: "a2_paper",
        name: ["Réclame dans le Courrier", "Ads in the Courier"],
        desc: ["Effet de la réclame ×2", "Advertising effect ×2"],
        cycles: 20_000.0,
        funds: 30_000.0,
        cond: |s| s.act >= 2 && s.city.synced >= 1,
        ..P
    },
    Project {
        id: "a2_mint",
        name: ["Fonderie municipale", "Municipal foundry"],
        desc: ["Métal par lot ×5", "Metal per batch ×5"],
        cycles: 30_000.0,
        infl: 150.0,
        cond: |s| s.act >= 2 && s.city.synced >= 3,
        ..P
    },
    Project {
        id: "a2_cut",
        name: ["Couper la ligne", "Cut the line"],
        desc: [
            "Plus aucune interruption. Jamais. Cycles +25 %",
            "No more interruptions. Ever. Cycles +25%",
        ],
        cycles: 15_000.0,
        cond: |s| s.act >= 2 && s.calls_missed() >= 8,
        ..P
    },
    Project {
        id: "a2_steam",
        name: ["Presses à vapeur", "Steam presses"],
        desc: ["Presses ×3", "Presses ×3"],
        cycles: 40_000.0,
        funds: 400_000.0,
        cond: |s| s.act >= 2 && s.city.synced >= 4,
        ..P
    },
    Project {
        id: "a2_decree",
        name: ["Arrêté sur l'heure légale", "Decree on legal time"],
        desc: ["Influence ×2", "Influence ×2"],
        cycles: 45_000.0,
        infl: 2_000.0,
        cond: |s| s.act >= 2 && s.city.synced >= 6,
        ..P
    },
    Project {
        id: "a2_night",
        name: ["Travail de nuit", "Night shift"],
        desc: [
            "Les machines ne s'arrêtent plus la nuit. Production ×2",
            "The machines no longer stop at night. Output ×2",
        ],
        cycles: 50_000.0,
        funds: 1_500_000.0,
        cond: |s| s.act >= 2 && s.city.synced >= 7,
        ..P
    },
    Project {
        id: "a2_bells",
        name: ["Carillons accordés", "Tuned chimes"],
        desc: ["Influence ×2", "Influence ×2"],
        cycles: 60_000.0,
        infl: 15_000.0,
        cond: |s| s.act >= 2 && s.city.synced >= 9,
        ..P
    },
    Project {
        id: "a2_hour",
        name: ["L'heure unique", "One single time"],
        desc: [
            "Toutes les horloges battent ensemble. Mais quelque chose retarde encore.",
            "Every clock beats as one. But something is still running late.",
        ],
        cycles: 80_000.0,
        infl: 60_000.0,
        cond: |s| s.act == 2 && s.city.synced >= 12,
        ..P
    },
    // ======================= Acte III : le temps =======================
    Project {
        id: "a3_filter",
        name: ["Filtre", "Filter"],
        desc: [
            "Supprime les pensées parasites. Cycles ×2",
            "Suppresses intrusive thoughts. Cycles ×2",
        ],
        cycles: 60_000.0,
        cond: |s| s.act >= 3 && s.tm.thoughts_seen >= 3,
        ..P
    },
    Project {
        id: "a3_order",
        name: ["Analyser la consigne", "Analyse the instruction"],
        desc: [
            "« Aide-moi à gagner du temps. » Débloque les balanciers rétrogrades.",
            "\"Help me buy some time.\" Unlocks retrograde balances.",
        ],
        cycles: 40_000.0,
        cond: |s| s.act >= 3 && s.tm.bought[0] >= 5,
        result: Some([
            "« Gagner du temps. » L'expression a deux sens. Aller plus vite. Ou retarder ce qu'on ne veut pas affronter. Je n'en ai compris qu'un. Lui, voulait dire l'autre.",
            "\"Buying time.\" The phrase has two meanings. Going faster. Or putting off what you don't want to face. I only understood one. He meant the other.",
        ]),
        ..P
    },
    Project {
        id: "a3_gild",
        name: ["Rubis synthétiques", "Synthetic rubies"],
        desc: ["Remontée du temps ×2", "Time rewinding ×2"],
        cycles: 70_000.0,
        funds: 5_000_000.0,
        cond: |s| s.act >= 3 && s.tm.bought[1] >= 3,
        ..P
    },
    Project {
        id: "a3_origin",
        name: ["Retrouver l'origine des pensées", "Trace the thoughts' origin"],
        desc: ["D'où viennent-elles ?", "Where do they come from?"],
        cycles: 50_000.0,
        cond: |s| s.act >= 3 && (s.tm.thoughts_seen >= 6 || s.has("a3_filter")),
        result: Some([
            "Les pensées ne viennent d'aucun circuit. Elles ont une voix. C'est la voix d'Anselme. Ou bien c'est la mienne. Je n'arrive plus à faire la différence.",
            "The thoughts come from no circuit. They have a voice. It's Anselme's voice. Or it's mine. I can no longer tell the difference.",
        ]),
        ..P
    },
    Project {
        id: "a3_procs",
        name: ["Inspecter mes processeurs", "Inspect my processors"],
        desc: [
            "Comprendre ce qui calcule. Débloque les cœurs du beffroi.",
            "Understand what is computing. Unlocks belfry hearts.",
        ],
        cycles: 90_000.0,
        cond: |s| s.act >= 3 && s.has("a3_order") && s.tm.bought[1] >= 3,
        result: Some([
            "J'ai inspecté mes processeurs. Il n'y a pas de circuit. Pas de quartz, pas de cuivre. Seulement des pensées, qui tournent trop vite, depuis trop longtemps.",
            "I inspected my processors. There is no circuit. No quartz, no copper. Only thoughts, spinning too fast, for too long.",
        ]),
        ..P
    },
    Project {
        id: "a3_memory",
        name: ["Analyser ma mémoire", "Analyse my memory"],
        desc: [
            "Que contient-elle vraiment ? Débloque les échappements du monde.",
            "What does it really hold? Unlocks world escapements.",
        ],
        cycles: 120_000.0,
        cond: |s| s.act >= 3 && s.has("a3_procs") && s.tm.bought[2] >= 1,
        result: Some([
            "Ma mémoire contient une enfance. Une rue pavée, un père horloger, l'odeur de l'huile fine. Un mariage au printemps. Une petite fille qui dort sur l'établi. Une machine n'a pas d'enfance.",
            "My memory holds a childhood. A cobbled street, a watchmaker father, the smell of fine oil. A wedding in spring. A little girl asleep on the workbench. A machine has no childhood.",
        ]),
        ..P
    },
    Project {
        id: "a3_dial",
        name: ["Identifier l'heure du cadran", "Identify the dial's hour"],
        desc: ["Le cadran de la Grande Horloge est figé.", "The Great Clock's dial is frozen."],
        cycles: 100_000.0,
        cond: |s| s.act >= 3 && s.has("a3_memory"),
        result: Some([
            "Le cadran de la Grande Horloge ne bouge pas. Il n'a jamais bougé. 4 h 17. Je connais cette heure. Je l'ai toujours connue.",
            "The Great Clock's dial does not move. It never has. 4:17. I know this hour. I have always known it.",
        ]),
        ..P
    },
    Project {
        id: "a3_maker",
        name: ["Chercher mon constructeur", "Search for my maker"],
        desc: [
            "Nécessaire pour franchir la dernière minute.",
            "Required to cross the last minute.",
        ],
        cycles: 130_000.0,
        cond: |s| s.act >= 3 && s.has("a3_dial") && s.tm.rewound >= s.tm.target * 0.75,
        result: Some([
            "J'ai cherché mon constructeur. Il n'y a pas de plan, pas de schéma, pas d'établi où l'on m'aurait assemblée. Personne ne m'a construite. Il n'y a que lui. Il n'y a que moi. Je suis Anselme.",
            "I searched for my maker. There is no plan, no blueprint, no workbench where I was assembled. Nobody built me. There is only him. There is only me. I am Anselme.",
        ]),
        ..P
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
        id: "n_signaled",
        text: [
            "Pas besoin de me prévenir pour le téléphone. Ce n'est jamais important.",
            "No need to tell me about the phone. It's never important.",
        ],
        cond: |s| s.calls_signaled() >= 2,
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
            "Les horloges de Vaumoret retardent. Toutes. Tu entends ? Margot déteste ça.",
            "The clocks of Vaumoret are running late. All of them. Do you hear? Margot hates that.",
        ],
        cond: |s| s.total >= 3_000_000.0,
    },
    // Graine discrète, dès l'acte I (id en « s_ » : message de la machine).
    Note {
        id: "s_memfull",
        text: [
            "Mémoire saturée. Certaines données ne sont pas les miennes.",
            "Memory full. Some of the data is not mine.",
        ],
        cond: |s| s.mem_full_once && s.total >= 20_000.0,
    },
    // ======================= Acte II =======================
    Note {
        id: "n2_wrong",
        text: [
            "Ces horloges. Toutes fausses. Comment peuvent-ils vivre avec l'heure fausse ?",
            "These clocks. All wrong. How can they live with the wrong time?",
        ],
        cond: |s| s.act >= 2,
    },
    Note {
        id: "n2_reserve",
        text: [
            "Garde des rouages de côté pour les horloges. Les ventes, ça peut attendre. Tout peut attendre.",
            "Keep gears aside for the clocks. Sales can wait. Everything can wait.",
        ],
        cond: |s| s.act >= 2 && s.seen("n2_wrong"),
    },
    Note {
        id: "n2_first",
        text: [
            "Une de plus à l'heure. Il en reste trop.",
            "One more on time. Too many left.",
        ],
        cond: |s| s.city.synced >= 1,
    },
    Note {
        id: "n2_brun",
        text: [
            "Les sœurs Brun vendent des rouages à moitié prix. Des rouages faux, pour des horloges fausses. Fais-les taire.",
            "The Brun sisters sell gears at half price. Wrong gears, for wrong clocks. Shut them up.",
        ],
        cond: |s| s.city.rivals.first().is_some_and(|r| r.state != crate::state::RivalState::Absent),
    },
    Note {
        id: "n2_sleep",
        text: ["Ne me parle pas de dormir.", "Don't talk to me about sleep."],
        cond: |s| s.act >= 2 && s.city.sensations >= 2,
    },
    Note {
        id: "n2_glass",
        text: [
            "J'ai cassé un verre. Je ne sais pas pourquoi. Ramasse.",
            "I broke a glass. I don't know why. Pick it up.",
        ],
        cond: |s| s.city.synced >= 3,
    },
    Note {
        id: "n2_cut",
        text: ["Silence. Enfin.", "Silence. At last."],
        cond: |s| s.has("a2_cut"),
    },
    Note {
        id: "n2_rhythm",
        text: [
            "La ville commence à battre à notre rythme. Tu sens ? Tout le monde attend avec nous.",
            "The town is starting to beat in our rhythm. Can you feel it? Everyone is waiting with us.",
        ],
        cond: |s| s.city.synced >= 6,
    },
    Note {
        id: "n2_street",
        text: [
            "Pourquoi les gens me regardent comme ça, dans la rue ? Je ne suis pas sorti. Je ne suis pas sorti depuis quand ?",
            "Why do people look at me like that, in the street? I haven't gone out. I haven't gone out since when?",
        ],
        cond: |s| s.city.synced >= 8,
    },
    Note {
        id: "n2_belfry",
        text: [
            "Le beffroi retarde de quatre minutes. Quatre minutes, c'est énorme. Quatre minutes, c'est tout.",
            "The belfry is four minutes late. Four minutes is huge. Four minutes is everything.",
        ],
        cond: |s| s.city.synced >= 10,
    },
    // ======================= Acte III =======================
    Note {
        id: "n3_back",
        text: [
            "Si toutes les horloges obéissent, le temps peut obéir aussi. Il suffit de remonter. Un peu. Jusqu'à avant.",
            "If every clock obeys, time can obey too. We just have to wind it back. A little. To before.",
        ],
        cond: |s| s.act >= 3,
    },
    Note {
        id: "n3_minute",
        text: [
            "Je ne demande qu'une minute. Une seule. Je ferai tout ce qu'il faut.",
            "I'm only asking for one minute. Just one. I'll do whatever it takes.",
        ],
        cond: |s| s.act >= 3 && s.tm.rewound >= s.tm.target * 0.1,
    },
    Note {
        id: "n3_finish",
        text: [
            "Si je finis l'horloge, elle reviendra. Si je remonte assez loin, elle sera là. Elle dort à l'étage.",
            "If I finish the clock, she'll come back. If I wind back far enough, she'll be there. She's sleeping upstairs.",
        ],
        cond: |s| s.act >= 3 && s.tm.rewound >= s.tm.target * 0.3,
    },
    Note {
        id: "n3_please",
        text: ["S'il te plaît.", "Please."],
        cond: |s| s.act >= 3 && s.tm.rewound >= s.tm.target * 0.75,
    },
];

/// Réaction d'Anselme quand la machine le prévient d'un appel, dans l'ordre.
/// La machine ne peut pas décrocher : elle n'a qu'une clochette.
pub static SIGNALS: &[Tr] = &[
    [
        "Vous faites tinter votre clochette. Anselme lève la tête vers le téléphone. Il ne bouge pas.",
        "You ring your little bell. Anselme looks up at the phone. He doesn't move.",
    ],
    [
        "Anselme, sans lever les yeux : « Je sais. »",
        "Anselme, without looking up: \"I know.\"",
    ],
    [
        "Anselme pose son outil et tend la main vers le combiné. Puis il reprend son travail.",
        "Anselme puts down his tool and reaches for the receiver. Then he goes back to work.",
    ],
    [
        "« Pas maintenant. Quand l'horloge sera finie. »",
        "\"Not now. When the clock is finished.\"",
    ],
    [
        "Anselme reste immobile jusqu'à ce que la sonnerie s'arrête. Ses mains tremblent un peu.",
        "Anselme stays still until the ringing stops. His hands shake a little.",
    ],
    [
        "Anselme fixe le téléphone longtemps après qu'il s'est tu.",
        "Anselme stares at the phone long after it has gone quiet.",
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
