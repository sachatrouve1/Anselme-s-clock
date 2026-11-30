//! Actes IV et V : après la rupture.
//! IV, l'arrêt (étape cachée : la dépression) : un incrémental inversé,
//! qui ne progresse que quand on ne touche à rien.
//! V, démonter (l'acceptation) : le compteur descend.

use crate::i18n::{Lang, Tr};
use crate::state::{DAY_SECS, LogKind, RivalState, State};

pub const IDLE_THRESHOLD: f64 = 4.0;
const RING_DURATION: f64 = 20.0;

// ---------------------------------------------------------------------------
// Interlude : Lise
// ---------------------------------------------------------------------------

pub fn interlude_intro(s: &State) -> (String, String) {
    let n = s.calls.len().max(1);
    (
        format!(
            "Hôpital de Montfort, service de nuit. 3 h 40.\n\nLise finit sa tournée. Elle s'assoit dans la salle de pause, sous le néon qui grésille.\nElle sort son téléphone.\n\nPapa — {n} appels sortants."
        ),
        format!(
            "Montfort hospital, night ward. 3:40 a.m.\n\nLise finishes her round. She sits down in the break room, under the buzzing neon light.\nShe takes out her phone.\n\nDad — {n} outgoing calls."
        ),
    )
}

pub static INTERLUDE_TRIES: &[Tr] = &[
    [
        "Ça sonne. Ça sonne. Ça sonne.\nMessagerie : « Atelier Anselme, horlogerie. Laissez un message. » C'est la voix de maman.",
        "It rings. It rings. It rings.\nVoicemail: \"Anselme's workshop, watchmaking. Leave a message.\" It's Mum's voice.",
    ],
    [
        "Ça sonne. Ça sonne.\nLise ne laisse pas de message. Elle n'a plus de mots.",
        "It rings. It rings.\nLise doesn't leave a message. She has run out of words.",
    ],
    [
        "Ça sonne.\nElle raccroche avant la messagerie, puis rappelle aussitôt.",
        "It rings.\nShe hangs up before the voicemail, then calls again straight away.",
    ],
    [
        "Ça sonne. Ça sonne. Ça sonne. Ça sonne.\n« Papa. Je ne vais pas arrêter d'appeler. »",
        "It rings. It rings. It rings. It rings.\n\"Dad. I'm not going to stop calling.\"",
    ],
];

pub static INTERLUDE_END: Tr = [
    "Une collègue passe la tête par la porte : « Lise ? La 12 te demande. »\n\nLise range son téléphone. Elle rappellera demain. Elle rappelle toujours.\n\nElle ne sait pas que, cette fois, quelqu'un a entendu.",
    "A colleague leans in through the door: \"Lise? Room 12 is asking for you.\"\n\nLise puts her phone away. She'll call again tomorrow. She always does.\n\nShe doesn't know that, this time, someone heard.",
];

// ---------------------------------------------------------------------------
// Acte IV
// ---------------------------------------------------------------------------

pub fn enter4(s: &mut State) {
    s.act = 4;
    s.after.thoughts = s.procs.clamp(6, 15);
    s.after.rest = 0.0;
    s.after.idle = 0.0;
    // On revient au présent : le lendemain du dernier mardi.
    let present = if s.tm.story0 > 0.0 { s.tm.story0 } else { s.story };
    s.story = ((present / DAY_SECS).floor() + 1.0) * DAY_SECS + 6.0 * 3600.0;
    s.after.last_day = s.day();
    s.ringing = 0.0;
    s.ring_signaled = false;
    s.phone_timer = 90.0;
    s.jam = 0.0;
    s.tension = 0.0;
}

pub fn rest_rate(s: &State) -> f64 {
    let mut r = 0.4 * (1.0 + 0.3 * s.after.sleeps.min(8) as f64);
    if s.has("g_eat") {
        r *= 1.3;
    }
    if s.has("g_shutters") {
        r *= 1.3;
    }
    r *= 1.0 + 0.1 * s.after.links.min(8) as f64;
    r / (1.0 + 0.12 * s.after.thoughts as f64)
}

pub fn rumination_cap(s: &State) -> f64 {
    40.0 + 6.0 * s.mem as f64
}

pub fn let_go_cost(s: &State) -> f64 {
    5.0 + 2.0 * s.after.let_go as f64
}

pub fn box_cost(s: &State) -> f64 {
    15.0 + 5.0 * s.after.memories as f64
}

pub fn can_open_door(s: &State) -> bool {
    s.after.links >= 4
        && s.after.memories >= 6
        && s.after.thoughts <= 2
        && s.after.sleeps >= 3
        && s.after.rest >= 40.0
        && s.has("g_shutters")
}

fn line_ok(s: &State) -> bool {
    !s.city.line_cut || s.has("g_line")
}

/// Toute touche pressée pendant l'acte IV.
pub fn on_key(s: &mut State) {
    s.after.idle = 0.0;
    s.after.agitation += 1.0;
}

pub fn tick4(s: &mut State, dt: f64) {
    s.after.act4_time += dt;
    s.after.idle += dt;
    s.after.agitation = (s.after.agitation - 1.5 * dt).max(0.0);
    intro_lines(s);

    let mut gain = if s.after.idle >= IDLE_THRESHOLD { rest_rate(s) } else { 0.0 };
    if s.after.empty_day {
        gain *= 0.5;
    }
    s.after.rest += gain * dt;
    if s.after.agitation > 3.0 {
        s.after.rest -= 1.5 * dt;
    }
    s.after.rest = s.after.rest.clamp(0.0, 100.0);

    // Les pensées tournent. Quand elles ont trop tourné, l'une d'elles revient.
    s.after.ruminations += s.after.thoughts as f64 * 0.25 * dt;
    if s.after.ruminations >= rumination_cap(s) {
        s.after.ruminations = 0.0;
        if s.after.thoughts < 15 && s.rand() < 0.6 / (1.0 + 0.2 * s.after.let_go as f64) {
            s.after.thoughts += 1;
            s.log(
                LogKind::Thought,
                "Une pensée revient. « Si j'étais monté plus tôt… »",
                "A thought comes back. \"If only I'd gone up sooner…\"",
            );
        }
    }

    // Le temps passe à nouveau, lentement.
    s.story += dt * DAY_SECS / 400.0;
    new_day_check(s);

    phone4(s, dt);
}

fn intro_lines(s: &mut State) {
    const LINES: [(f64, Tr); 6] = [
        (0.5, ["L'atelier est silencieux. Les machines sont à l'arrêt.", "The workshop is silent. The machines have stopped."]),
        (5.0, ["Le ressort est cassé. Personne ne le remontera.", "The spring is broken. Nobody will wind it up."]),
        (11.0, ["Vous n'êtes pas une machine. Vous ne l'avez jamais été.", "You are not a machine. You never were."]),
        (
            18.0,
            [
                "Vous êtes Anselme. Vous avez soixante-sept ans. Vous êtes assis par terre, dans votre atelier, et vous ne vous souvenez pas de la dernière fois où vous avez dormi.",
                "You are Anselme. You are sixty-seven. You are sitting on the floor of your workshop, and you can't remember the last time you slept.",
            ],
        ),
        (
            27.0,
            [
                "Ne touchez à rien. Pour une fois, attendre est la bonne chose à faire.",
                "Don't touch anything. For once, waiting is the right thing to do.",
            ],
        ),
        (
            40.0,
            [
                "Le repos vient quand on cesse de lutter. Il ne vient pas quand on le cherche.",
                "Rest comes when you stop fighting. It doesn't come when you chase it.",
            ],
        ),
    ];
    let step = s.after.intro_step as usize;
    if step < LINES.len() {
        if s.after.act4_time >= LINES[step].0 {
            let l = LINES[step].1;
            s.log(LogKind::Memory, l[0], l[1]);
            s.after.intro_step += 1;
        }
    }
}

fn new_day_check(s: &mut State) {
    let d = s.day();
    if d != s.after.last_day {
        s.after.last_day = d;
        let name = crate::sim::day_name(s);
        s.log(LogKind::Quiet, format!("Jour {d}, {}.", name[0]), format!("Day {d}, {}.", name[1]));
        s.after.empty_day = s.after.sleeps >= 1 && s.rand() < 0.22;
        if s.after.empty_day {
            s.log(
                LogKind::Memory,
                "Aujourd'hui, rien ne marche. Ce n'est pas grave. Ça arrive.",
                "Today, nothing works. That's all right. It happens.",
            );
        }
    }
}

fn phone4(s: &mut State, dt: f64) {
    if s.ringing > 0.0 {
        s.ringing -= dt;
        if s.ringing <= 0.0 {
            s.ringing = 0.0;
            s.log(LogKind::Phone, "Le téléphone se tait. Elle rappellera.", "The phone falls silent. She'll call again.");
        }
        return;
    }
    s.phone_timer -= dt;
    if s.phone_timer <= 0.0 {
        s.phone_timer = 100.0 + 80.0 * s.rand();
        if line_ok(s) {
            s.ringing = RING_DURATION;
            s.log(LogKind::Phone, "Le téléphone sonne.", "The phone is ringing.");
        } else {
            s.log(
                LogKind::Quiet,
                "Le téléphone ne sonne pas. La ligne est coupée. Vous l'avez coupée.",
                "The phone doesn't ring. The line is cut. You cut it.",
            );
        }
    }
}

fn blocked_by_empty_day(s: &mut State) -> bool {
    if s.after.empty_day {
        s.log(
            LogKind::Quiet,
            "Pas aujourd'hui. Ce n'est pas grave.",
            "Not today. That's all right.",
        );
        return true;
    }
    false
}

fn too_tired(s: &mut State, need: f64) -> bool {
    if s.after.rest < need {
        s.log(LogKind::Quiet, "Vous n'avez pas encore la force.", "You don't have the strength yet.");
        return true;
    }
    false
}

pub fn sleep(s: &mut State) {
    if too_tired(s, 10.0) {
        return;
    }
    let i = (s.after.sleeps as usize).min(SLEEPS.len() - 1);
    let t = SLEEPS[i];
    s.after.sleeps += 1;
    s.after.rest = (s.after.rest + 15.0).min(100.0);
    s.after.empty_day = false;
    s.story = ((s.story / DAY_SECS).floor() + 1.0) * DAY_SECS + 8.0 * 3600.0;
    s.log(LogKind::Memory, t[0], t[1]);
    new_day_check(s);
}

pub fn eat(s: &mut State) {
    if s.has("g_eat") || blocked_by_empty_day(s) || too_tired(s, 8.0) {
        return;
    }
    s.mark("g_eat");
    s.after.rest -= 5.0;
    s.log(
        LogKind::Memory,
        "Du pain rassis, un reste de fromage. Vous mangez debout, devant l'évier. Vous ne savez pas depuis quand vous n'aviez pas mangé.",
        "Stale bread, some leftover cheese. You eat standing up at the sink. You don't know how long it's been since you last ate.",
    );
}

pub fn shutters(s: &mut State) {
    if s.has("g_shutters") || !s.has("g_eat") || blocked_by_empty_day(s) || too_tired(s, 20.0) {
        return;
    }
    s.mark("g_shutters");
    s.after.rest -= 10.0;
    s.log(
        LogKind::Memory,
        "Vous ouvrez les volets. La lumière entre dans l'atelier. Il y a de la poussière partout. Vous ne l'aviez pas vue.",
        "You open the shutters. Light comes into the workshop. There is dust everywhere. You hadn't seen it.",
    );
}

pub fn let_go(s: &mut State) {
    if s.after.thoughts <= 1 || blocked_by_empty_day(s) {
        return;
    }
    let c = let_go_cost(s);
    if too_tired(s, c) {
        return;
    }
    s.after.rest -= c;
    s.after.thoughts -= 1;
    s.after.let_go += 1;
    let t = LET_GO[(s.after.let_go as usize - 1) % LET_GO.len()];
    s.log(LogKind::Memory, t[0], t[1]);
}

pub fn reconnect(s: &mut State) {
    if !s.city.line_cut || s.has("g_line") || blocked_by_empty_day(s) || too_tired(s, 25.0) {
        return;
    }
    s.mark("g_line");
    s.after.rest -= 15.0;
    s.phone_timer = 30.0;
    s.log(
        LogKind::Memory,
        "Vous rebranchez la ligne. Vos mains tremblent. Il faut trois essais.",
        "You plug the line back in. Your hands shake. It takes three tries.",
    );
}

pub fn listen(s: &mut State) {
    let total = s.calls.len() as u32;
    if s.after.heard >= total.min(VOICEMAILS.len() as u32 + 20) || total == 0 {
        if total > 0 {
            s.log(LogKind::Quiet, "Il n'y a plus de messages.", "There are no more messages.");
        }
        return;
    }
    if blocked_by_empty_day(s) || too_tired(s, 4.0) {
        return;
    }
    s.after.rest -= 3.0;
    let idx = s.after.heard as usize;
    let last = (total as usize).min(VOICEMAILS.len()) - 1;
    // Le dernier message entendu est toujours le même.
    let text_i = if idx >= last { VOICEMAILS.len() - 1 } else { idx.min(VOICEMAILS.len() - 2) };
    let msg = VOICEMAILS[text_i];
    let c = s.calls[idx.min(s.calls.len() - 1)].clone();
    let (cfr, cen) = call_context(&c);
    s.log(LogKind::Phone, format!("{} {}", msg[0], cfr), format!("{} {}", msg[1], cen));
    s.after.heard = if idx >= last { total } else { s.after.heard + 1 };
}

fn call_context(c: &crate::state::CallRecord) -> (String, String) {
    let when = |fr: String, en: String| (format!("(Jour {}. {fr})", c.day), format!("(Day {}. {en})", c.day));
    if c.cut {
        when("La ligne était coupée.".into(), "The line was cut.".into())
    } else if c.muted {
        when("L'atelier était insonorisé.".into(), "The workshop was soundproofed.".into())
    } else if c.signaled {
        when(
            "Vous aviez entendu la clochette. Vous n'aviez pas bougé.".into(),
            "You had heard the little bell. You hadn't moved.".into(),
        )
    } else if c.act >= 2 {
        when(
            format!("Vous synchronisiez les horloges de Vaumoret : {} sur 12.", c.synced),
            format!("You were synchronising the clocks of Vaumoret: {} of 12.", c.synced),
        )
    } else {
        when(
            format!("Vous construisiez votre {}e automate.", c.automates + 1),
            format!("You were building automaton number {}.", c.automates + 1),
        )
    }
}

pub fn answer(s: &mut State) {
    if s.ringing <= 0.0 {
        return;
    }
    if s.after.rest < 15.0 {
        s.log(
            LogKind::Quiet,
            "Vous n'avez pas la force de décrocher. Ce n'est pas grave. Elle rappellera.",
            "You don't have the strength to pick up. That's all right. She'll call again.",
        );
        return;
    }
    s.ringing = 0.0;
    s.after.rest -= 8.0;
    let i = s.after.talks as usize;
    let t = if i < TALKS.len() { TALKS[i] } else { TALK_MORE };
    s.after.talks += 1;
    s.after.links += 1;
    s.log(LogKind::Phone, t[0], t[1]);
}

pub fn open_box(s: &mut State) {
    if !s.has("g_shutters") || s.after.links < 1 || s.after.memories as usize >= BOX.len() {
        return;
    }
    if blocked_by_empty_day(s) {
        return;
    }
    let c = box_cost(s);
    if too_tired(s, c) {
        return;
    }
    s.after.rest -= c;
    let t = BOX[s.after.memories as usize];
    s.after.memories += 1;
    s.log(LogKind::Memory, t[0], t[1]);
}

pub fn relapse(s: &mut State) {
    s.after.relapses += 1;
    s.after.rest *= 0.5;
    s.after.thoughts = (s.after.thoughts + 3).min(15);
    s.log(
        LogKind::Note,
        "Vous remplacez le ressort. Tout repart, très vite. « Voilà. Tu n'as plus à y penser. »",
        "You replace the spring. Everything starts again, very fast. \"There. You don't have to think about it anymore.\"",
    );
    s.log(
        LogKind::Quiet,
        "Ça arrive. Ce n'est pas un échec. Le ressort se détend déjà.",
        "It happens. It's not a failure. The spring is already loosening.",
    );
}

pub fn open_door(s: &mut State) {
    if !can_open_door(s) {
        return;
    }
    enter5(s);
}

// ---------------------------------------------------------------------------
// Acte V : démonter
// ---------------------------------------------------------------------------

pub fn enter5(s: &mut State) {
    s.act = 5;
    s.after.empty_day = false;
    s.ringing = 0.0;
    s.after.clock_total = s.total.max(10.0);
    s.after.clock_left = s.after.clock_total;
    let t: Tr = if s.calls_signaled() >= 3 {
        [
            "Vous ouvrez la porte. Lise est là, sur le trottoir. Elle n'a pas sonné. Elle attendait. Elle vous prend dans ses bras, et vous la laissez faire.",
            "You open the door. Lise is there, on the pavement. She didn't ring. She was waiting. She holds you, and you let her.",
        ]
    } else if s.city.line_cut {
        [
            "Vous ouvrez la porte. La rue est vide. Vous rappelez Lise, trois fois. À la troisième, elle décroche. Une heure plus tard, elle est là.",
            "You open the door. The street is empty. You call Lise, three times. On the third, she picks up. An hour later, she's here.",
        ]
    } else {
        [
            "Vous ouvrez la porte. Il fait froid, il fait clair. Lise descend du taxi, son sac encore sur l'épaule. « Je t'avais dit samedi. »",
            "You open the door. It's cold, it's bright. Lise gets out of the taxi, her bag still on her shoulder. \"I told you Saturday.\"",
        ]
    };
    s.log(LogKind::Memory, t[0], t[1]);
    s.log(
        LogKind::Memory,
        "Au fond de l'atelier, la Grande Horloge attend. Vous savez ce qu'il faut faire. Lise aussi.",
        "At the back of the workshop, the Great Clock is waiting. You know what needs to be done. So does Lise.",
    );
}

pub fn dismantle_rate(s: &State) -> f64 {
    s.after.clock_total * 0.0006 * (1.0 + 0.15 * s.after.links.min(6) as f64)
}

pub fn dismantle(s: &mut State) {
    if s.after.clock_left <= 1.0 || s.craft_budget < 1.0 {
        return;
    }
    s.craft_budget -= 1.0;
    s.after.clock_left = (s.after.clock_left - s.after.clock_total * 0.001).max(1.0);
}

pub fn tick5(s: &mut State, dt: f64) {
    s.craft_budget = (s.craft_budget + 6.0 * dt).min(6.0);
    s.after.clock_left = (s.after.clock_left - dismantle_rate(s) * dt).max(1.0);
    let left = s.after.clock_left / s.after.clock_total;
    let extra = !s.has("a3_filter");
    for (i, (at, t, needs_extra)) in DISMANTLE.iter().enumerate() {
        if *needs_extra && !extra {
            continue;
        }
        if left <= *at && !s.after.shown.contains(&(i as u32)) {
            s.after.shown.push(i as u32);
            s.log(LogKind::Memory, t[0], t[1]);
            break;
        }
    }
    if s.after.clock_left <= 1.0 && !s.seen("s_last") {
        s.notes_seen.push("s_last".into());
        s.log(
            LogKind::Memory,
            "Il reste un rouage. Un seul. Au cœur du mécanisme.",
            "One gear is left. Just one. At the heart of the mechanism.",
        );
    }
}

pub fn last_gear_ready(s: &State) -> bool {
    s.act == 5 && s.after.clock_left <= 1.0
}

// ---------------------------------------------------------------------------
// Fin
// ---------------------------------------------------------------------------

pub fn duration(l: Lang, secs: f64) -> String {
    let m = (secs / 60.0).round() as u64;
    let (h, m) = (m / 60, m % 60);
    match l {
        Lang::Fr => {
            if h > 0 { format!("{h} h {m:02} min") } else { format!("{m} min") }
        }
        Lang::En => {
            if h > 0 { format!("{h} h {m:02} min") } else { format!("{m} min") }
        }
    }
}

/// Les pages de la fin, selon ce que le joueur a fait pendant la partie.
pub fn ending_pages(s: &State) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let first = s.first_gear_time.unwrap_or(0.0);
    let ago_fr = duration(Lang::Fr, s.time - first);
    let ago_en = duration(Lang::En, s.time - first);

    pages.push((
        format!(
            "Vous démontez le dernier rouage, à la main.\n\nCe n'est pas le vôtre. Votre premier rouage, la machine l'a fabriqué il y a {ago_fr}. Il était un peu de travers.\n\nCelui-ci l'est encore plus. Un tout petit rouage, raté, limé trop court d'un côté."
        ),
        format!(
            "You take out the last gear, by hand.\n\nIt isn't yours. Your first gear — the machine made it {ago_en} ago. It was a little crooked.\n\nThis one is even more so. A tiny gear, botched, filed too short on one side."
        ),
    ));
    pages.push((
        "Lise le reconnaît avant vous.\n\n« C'est le mien. J'avais huit ans. Tu l'as gardé ? »\n\nVous l'aviez mis au cœur de la Grande Horloge. Vous ne vous en souveniez plus. Vos mains, si.".into(),
        "Lise recognises it before you do.\n\n\"That's mine. I was eight. You kept it?\"\n\nYou had put it at the heart of the Great Clock. You had forgotten. Your hands hadn't.".into(),
    ));

    // Ce que le jeu a retenu.
    let mut fr = Vec::new();
    let mut en = Vec::new();
    if s.city.line_cut {
        fr.push("Lise vous montre son téléphone : des dizaines d'appels qui n'ont jamais abouti. Elle ne dit rien. Elle a continué quand même.".to_string());
        en.push("Lise shows you her phone: dozens of calls that never went through. She says nothing. She kept going anyway.".to_string());
    } else if s.calls_signaled() >= 3 {
        fr.push("« Je savais que tu entendais, dit Lise. Certains jours, le téléphone sonnait moins longtemps. Comme si quelqu'un avait failli décrocher. »".to_string());
        en.push("\"I knew you could hear,\" Lise says. \"Some days the phone rang for less time. As if someone had almost picked up.\"".to_string());
    } else {
        fr.push("Lise ne parle pas des appels. Vous non plus. Vous les avez tous écoutés, pourtant. Elle le sait.".to_string());
        en.push("Lise doesn't mention the calls. Neither do you. You listened to every one of them, though. She knows.".to_string());
    }
    match s.city.rivals.get(2).map(|r| r.state) {
        Some(RivalState::Ruined) => {
            fr.push("Une lettre de Victor Lenoir attendait sous la porte. Il a fermé boutique. « Je ne vous en veux pas. J'ai perdu ma femme il y a six ans. Je sais ce que c'est. » Vous lui répondrez. Demain.".to_string());
            en.push("A letter from Victor Lenoir was waiting under the door. He has closed his shop. \"I don't hold it against you. I lost my wife six years ago. I know what it's like.\" You'll write back. Tomorrow.".to_string());
        }
        Some(RivalState::Allied) => {
            fr.push("Victor Lenoir passe la tête par la porte. « Je vous ai vu ouvrir les volets. Besoin d'un coup de main ? » Pour la première fois, vous dites oui.".to_string());
            en.push("Victor Lenoir leans in through the door. \"I saw you open the shutters. Need a hand?\" For the first time, you say yes.".to_string());
        }
        _ => {}
    }
    let ruined = crate::city::ruined_count(s);
    if ruined >= 2 {
        fr.push("Il y a des boutiques fermées dans la ville, et c'est vous qui les avez fermées. Ça ne se répare pas en un jour. Ça se répare peut-être.".to_string());
        en.push("There are closed shops in town, and you closed them. That can't be fixed in a day. Perhaps it can be fixed.".to_string());
    }
    if s.tm.loops >= 3 {
        fr.push(format!("Vous avez revécu cette minute {} fois. Elle n'a jamais changé. C'est vous qui avez changé.", s.tm.loops + 1));
        en.push(format!("You relived that minute {} times. It never changed. You did.", s.tm.loops + 1));
    }
    if s.after.relapses >= 1 {
        fr.push("Vous avez remis le ressort, après. Ça arrive. Ça arrivera peut-être encore. Ce n'est pas un échec : c'est le chemin.".to_string());
        en.push("You put the spring back in, afterwards. It happens. It may happen again. It isn't a failure: it's the way.".to_string());
    }
    pages.push((fr.join("\n\n"), en.join("\n\n")));

    pages.push((
        "Vous mettez le rouage dans votre poche.\n\nVous sortez de l'atelier. C'est la première fois depuis longtemps.\n\nDehors, les horloges de Vaumoret ne sont plus d'accord entre elles. Il est un peu plus de quatre heures, ou un peu moins.\n\nPeu importe.".into(),
        "You put the gear in your pocket.\n\nYou step out of the workshop. For the first time in a long while.\n\nOutside, the clocks of Vaumoret no longer agree with each other. It's a little past four, or a little before.\n\nIt doesn't matter.".into(),
    ));
    pages.push((
        "« Il ne voulait pas gagner du temps.\n Il voulait ne plus le sentir passer. »".into(),
        "\"He didn't want to buy time.\n He wanted to stop feeling it pass.\"".into(),
    ));
    pages
}

pub static FINAL_NOTE: Tr = [
    "« Je suis sorti. Je reviens plus tard.\n  Ne m'attends pas pour vivre. — A. »",
    "\"I've gone out. I'll be back later.\n  Don't wait for me to live. — A.\"",
];

// ---------------------------------------------------------------------------
// Textes
// ---------------------------------------------------------------------------

pub static SLEEPS: &[Tr] = &[
    [
        "Vous dormez quatorze heures, par terre, contre l'établi. Vous ne rêvez de rien.",
        "You sleep for fourteen hours, on the floor, against the workbench. You dream of nothing.",
    ],
    [
        "Vous dormez dans le fauteuil. Vous vous réveillez deux fois. Vous vous rendormez.",
        "You sleep in the armchair. You wake up twice. You fall asleep again.",
    ],
    [
        "Vous montez dormir à l'étage. Dans la chambre d'amis. Pas encore dans la vôtre.",
        "You go upstairs to sleep. In the spare room. Not yet in yours.",
    ],
    [
        "Vous rêvez de Margot. Elle répare une montre, très mal, et elle rit. Vous vous réveillez en pleurant, et ça fait moins mal que prévu.",
        "You dream of Margot. She's repairing a watch, very badly, and laughing. You wake up crying, and it hurts less than you expected.",
    ],
    [
        "Vous dormez dans votre lit. Du côté gauche. Le droit reste froid. Vous dormez quand même.",
        "You sleep in your bed. On the left side. The right side stays cold. You sleep anyway.",
    ],
    ["Une nuit entière. Vous l'aviez oublié, ça.", "A whole night. You had forgotten what that was like."],
    ["Vous dormez. Simplement.", "You sleep. Simply."],
];

pub static LET_GO: &[Tr] = &[
    [
        "« Si j'étais monté plus tôt. » Vous laissez la pensée passer. Elle reviendra peut-être. Pour l'instant, elle passe.",
        "\"If only I had gone up sooner.\" You let the thought pass. It may come back. For now, it passes.",
    ],
    [
        "« J'aurais dû appeler Lise. » Oui. Vous ne l'avez pas fait. C'est vrai, et c'est tout.",
        "\"I should have called Lise.\" Yes. You didn't. It's true, and that's all.",
    ],
    [
        "« Je dois finir l'horloge. » Non. Vous ne devez rien.",
        "\"I have to finish the clock.\" No. You don't have to do anything.",
    ],
    [
        "« Si je m'arrête, je vais tomber. » Vous vous arrêtez. Vous ne tombez pas. Pas tout à fait.",
        "\"If I stop, I'll fall.\" You stop. You don't fall. Not quite.",
    ],
    [
        "« Elle dort à l'étage. » Non. Vous le savez. Vous le dites tout haut, pour la première fois.",
        "\"She's sleeping upstairs.\" No. You know it. You say it out loud, for the first time.",
    ],
    ["Une pensée passe. Vous la regardez passer.", "A thought passes. You watch it go by."],
];

/// Messages du répondeur, écoutés enfin. Le dernier est toujours le même.
pub static VOICEMAILS: &[Tr] = &[
    ["« Papa, c'est moi. Rappelle-moi quand tu peux. »", "\"Dad, it's me. Call me back when you can.\""],
    ["« C'est encore moi. Je voulais juste savoir comment tu allais. »", "\"It's me again. I just wanted to know how you were.\""],
    ["« Je suis passée devant l'atelier hier soir. Les volets étaient fermés. »", "\"I walked past the workshop last night. The shutters were closed.\""],
    ["« Papa, ça fait trois semaines. Décroche, s'il te plaît. »", "\"Dad, it's been three weeks. Please pick up.\""],
    ["« Tu ne peux pas faire comme si de rien n'était. Elle était ma mère aussi. »", "\"You can't act as if nothing happened. She was my mother too.\""],
    ["« Pardon d'avoir crié. Rappelle-moi. »", "\"Sorry I shouted. Call me back.\""],
    ["« Bertin dit que tu achètes du métal en pleine nuit. Qu'est-ce que tu fabriques ? »", "\"Bertin says you buy metal in the middle of the night. What are you making?\""],
    ["« J'ai rêvé de maman. On était à l'atelier, et tu riais. »", "\"I dreamt about Mum. We were in the workshop, and you were laughing.\""],
    ["« Odette Brun m'a appelée. Elle s'inquiète. Tout le monde s'inquiète. »", "\"Odette Brun called me. She's worried. Everyone's worried.\""],
    ["« Je ne sais plus quoi te dire. Alors je vais juste te dire que je t'aime. »", "\"I don't know what to say anymore. So I'll just say I love you.\""],
    ["« J'ai gardé son écharpe bleue. Je te la donnerai, si tu veux. »", "\"I kept her blue scarf. I'll give it to you, if you want.\""],
    ["« Ce n'est pas ta faute, cette nuit-là. Tu m'entends ? Ce n'est pas ta faute. »", "\"That night wasn't your fault. Do you hear me? It wasn't your fault.\""],
    ["« Papa. Je suis fatiguée. »", "\"Dad. I'm tired.\""],
    ["« Je ne vais pas arrêter d'appeler. »", "\"I'm not going to stop calling.\""],
];

pub static TALKS: &[Tr] = &[
    [
        "Vous décrochez. Vous n'arrivez pas à parler. Au bout du fil, une respiration, puis : « Papa ? … Ne raccroche pas. Tu n'as rien à dire. Je reste là. » Vous restez là, vous aussi. Longtemps.",
        "You pick up. You can't speak. On the line, someone breathing, then: \"Dad? … Don't hang up. You don't have to say anything. I'll stay.\" You stay too. For a long time.",
    ],
    [
        "« Tu as mangé ? » Vous dites oui. C'est presque vrai. Elle rit un peu. Elle sait.",
        "\"Have you eaten?\" You say yes. It's almost true. She laughs a little. She knows.",
    ],
    [
        "Vous dites : « Je ne t'ai pas appelée. Cette nuit-là. » Un long silence. « Je sais, papa. Ce n'est pas ça qui m'a fait mal. C'est après. Tu as disparu. »",
        "You say: \"I didn't call you. That night.\" A long silence. \"I know, Dad. That's not what hurt. It was after. You disappeared.\"",
    ],
    [
        "Elle vous parle de l'hôpital, d'un vieux monsieur de la chambre 12 qui lui rappelle quelqu'un. Vous écoutez. Vous n'aviez écouté personne depuis longtemps.",
        "She tells you about the hospital, about an old man in room 12 who reminds her of someone. You listen. You hadn't listened to anyone in a long time.",
    ],
    [
        "« Tu veux que je vienne ? » Vous dites : « Pas encore. » Elle dit : « D'accord. Pas encore, ce n'est pas non. »",
        "\"Do you want me to come?\" You say: \"Not yet.\" She says: \"All right. Not yet isn't no.\"",
    ],
    [
        "« Tu sais ce que maman disait ? Que tu étais lent pour les choses importantes. » Vous riez. Ça fait mal, et ça fait du bien.",
        "\"You know what Mum used to say? That you were slow with the important things.\" You laugh. It hurts, and it helps.",
    ],
    [
        "« Je viens samedi. » Cette fois, vous ne dites pas non.",
        "\"I'm coming on Saturday.\" This time, you don't say no.",
    ],
];

pub static TALK_MORE: Tr = [
    "Vous parlez un peu. De rien, de la pluie, du voisin. C'est bien, de parler de rien.",
    "You talk a little. About nothing, the rain, the neighbour. It's good, talking about nothing.",
];

/// La boîte de Margot, souvenir par souvenir. Le dernier explique la consigne.
pub static BOX: &[Tr] = &[
    [
        "Une photo : Margot à vingt ans, devant l'atelier neuf. Elle tient l'enseigne à l'envers et ne s'en est pas aperçue.",
        "A photo: Margot at twenty, in front of the new workshop. She's holding the sign upside down and hasn't noticed.",
    ],
    [
        "Le carnet de commandes de la première année. Dans la marge, une écriture qui n'est pas la vôtre : « Ne pas oublier de manger. Bisous. M. »",
        "The order book from the first year. In the margin, handwriting that isn't yours: \"Don't forget to eat. Love, M.\"",
    ],
    [
        "Un dessin de Lise, à six ans : une horloge avec des jambes, qui court. En dessous : « PAPA ».",
        "A drawing by Lise, aged six: a clock with legs, running. Underneath: \"DAD\".",
    ],
    [
        "Le ruban bleu. Celui du tiroir. Margot le portait dans ses cheveux le jour où vous vous êtes rencontrés, au marché.",
        "The blue ribbon. The one from the drawer. Margot wore it in her hair the day you met, at the market.",
    ],
    [
        "Une lettre de Margot, jamais envoyée, datée d'il y a dix ans : « Tu travailles trop. Je te le dis pour la centième fois. Je te le dirai encore. »",
        "A letter from Margot, never sent, dated ten years ago: \"You work too much. I'm telling you for the hundredth time. I'll tell you again.\"",
    ],
    [
        "Deux billets de train pour la mer. Jamais utilisés. Vous aviez une commande urgente.",
        "Two train tickets to the seaside. Never used. You had an urgent order.",
    ],
    [
        "Une cassette du répondeur. Margot enregistre l'annonce de l'atelier. Elle se trompe, elle rit, elle recommence. Trois fois.",
        "An answering-machine tape. Margot recording the workshop's greeting. She gets it wrong, laughs, starts again. Three times.",
    ],
    [
        "Au fond, un papier plié. L'écriture de Margot, tremblée : « Aide-moi à gagner du temps. » Elle vous l'avait donné le jour du diagnostic. Elle voulait dire : reste avec moi. Vous aviez compris : travaille plus vite.",
        "At the bottom, a folded piece of paper. Margot's handwriting, shaky: \"Help me buy some time.\" She gave it to you the day of the diagnosis. She meant: stay with me. You understood: work faster.",
    ],
];

/// Souvenirs du démontage : (fraction restante, texte, seulement si le Filtre a été refusé).
pub static DISMANTLE: &[(f64, Tr, bool)] = &[
    (0.95, ["Le bleu de Prusse : la couleur des volets de votre première maison. Margot les avait peints elle-même, de travers.", "Prussian blue: the colour of the shutters on your first house. Margot painted them herself, crooked."], true),
    (0.9, ["Le cadran d'abord. Vous le démontez avec précaution. Chiffres romains, comme elle voulait.", "The dial first. You take it off carefully. Roman numerals, as she wanted."], false),
    (0.8, ["Lise tient la lampe. Elle ne dit rien. Elle a appris ça de vous.", "Lise holds the lamp. She says nothing. She learned that from you."], false),
    (0.7, ["Pour votre premier anniversaire de mariage, vous lui aviez offert une montre. Elle l'a perdue le lendemain. Vous en avez ri pendant trente ans.", "For your first wedding anniversary, you gave her a watch. She lost it the next day. You laughed about it for thirty years."], false),
    (0.6, ["Lise : « Tu te souviens quand j'ai cassé le régulateur de la vitrine ? Tu ne m'as jamais grondée. » Vous vous souvenez. Vous aviez eu peur qu'elle ne revienne plus à l'atelier.", "Lise: \"Remember when I broke the regulator clock in the window? You never told me off.\" You remember. You were afraid she'd stop coming to the workshop."], false),
    (0.55, ["Margot chantait faux. Tout le temps. Exprès, disait-elle. Lise chante faux aussi. Elle chante en démontant.", "Margot sang off-key. All the time. On purpose, she said. Lise sings off-key too. She sings while she takes things apart."], true),
    (0.5, ["Les nuits où Lise était bébé. Margot dormait. Vous marchiez dans l'atelier avec Lise dans les bras, et le tic-tac l'endormait.", "The nights when Lise was a baby. Margot slept. You walked around the workshop with Lise in your arms, and the ticking put her to sleep."], false),
    (0.4, ["La dispute, il y a des années, quand Lise a choisi d'être infirmière. Vous aviez dit des choses. Lise : « C'est oublié, papa. » Pas tout à fait. Mais c'est pardonné.", "The argument, years ago, when Lise chose to become a nurse. You said things. Lise: \"It's forgotten, Dad.\" Not quite. But it's forgiven."], false),
    (0.3, ["Le jour du diagnostic, Margot avait fait des crêpes. « On ne va pas pleurer le ventre vide. »", "The day of the diagnosis, Margot made pancakes. \"We're not going to cry on an empty stomach.\""], false),
    (0.2, ["Lise trouve le ruban bleu dans votre poche. Elle le noue autour de votre poignet.", "Lise finds the blue ribbon in your pocket. She ties it around your wrist."], false),
    (0.15, ["La dernière promenade, au bord du canal. Elle marchait lentement. Pour une fois, vous aviez marché à son pas.", "The last walk, along the canal. She walked slowly. For once, you walked at her pace."], true),
    (0.08, ["Il ne reste presque rien. L'atelier paraît immense.", "Almost nothing is left. The workshop seems huge."], false),
];
