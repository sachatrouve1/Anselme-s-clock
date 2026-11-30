//! Affichage dans le terminal.

use crate::i18n::{Lang, money, num, percent, rate, tr};
use crate::sim::{self, mults};
use crate::state::{LogKind, RivalState, State};
use crate::{Screen, View, after, city, time};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

const ACCENT: Color = Color::Rgb(214, 170, 90);
const NOTE: Color = Color::Rgb(232, 210, 160);
const DIM: Color = Color::DarkGray;
const PHONE: Color = Color::Rgb(120, 180, 200);
const WARN: Color = Color::Rgb(220, 100, 90);

pub fn title(l: Lang) -> &'static str {
    l.t("L'Horloge d'Anselme", "Anselme's Clock")
}

fn panel(name: &str) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(DIM))
        .title(Span::styled(format!(" {name} "), Style::new().fg(ACCENT).bold()))
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h)
}

/// Ligne « libellé ........ valeur [touche] ».
fn row<'a>(label: &str, value: String, key: Option<&str>, enabled: bool) -> Line<'a> {
    let mut spans = vec![
        Span::raw(format!("{label:<17}")),
        Span::styled(format!("{value:>13}"), Style::new().bold()),
    ];
    if let Some(k) = key {
        let style = if enabled { Style::new().fg(ACCENT) } else { Style::new().fg(DIM) };
        spans.push(Span::styled(format!("  [{k}]"), style));
    }
    Line::from(spans)
}

fn heading<'a>(text: &str) -> Line<'a> {
    Line::from(Span::styled(text.to_uppercase(), Style::new().fg(DIM).add_modifier(Modifier::BOLD)))
}

// ---------------------------------------------------------------------------
// Écrans d'introduction
// ---------------------------------------------------------------------------

pub fn draw_lang_select(f: &mut Frame) {
    let area = centered(f.area(), 46, 9);
    let text = vec![
        Line::from(""),
        Line::from("Choisissez votre langue").centered(),
        Line::from("Choose your language").fg(DIM).centered(),
        Line::from(""),
        Line::from(vec![
            Span::styled("[1] ", Style::new().fg(ACCENT)),
            Span::raw("Français     "),
            Span::styled("[2] ", Style::new().fg(ACCENT)),
            Span::raw("English"),
        ])
        .centered(),
    ];
    f.render_widget(Paragraph::new(text).block(panel("⚙")), area);
}

pub fn draw_notice(f: &mut Frame, l: Lang) {
    let area = centered(f.area(), 56, 9);
    let text = vec![
        Line::from(""),
        Line::from(l.t("Ce jeu aborde des thèmes sensibles.", "This game deals with sensitive themes.")).centered(),
        Line::from(""),
        Line::from(l.t("Prenez soin de vous.", "Take care of yourself.")).fg(DIM).centered(),
        Line::from(""),
        Line::from(l.t("[Entrée] continuer", "[Enter] continue")).fg(ACCENT).centered(),
    ];
    f.render_widget(Paragraph::new(text).block(panel("")), area);
}

pub fn draw_title(f: &mut Frame, l: Lang) {
    let area = centered(f.area(), 60, 11);
    let text = vec![
        Line::from(""),
        Line::from(title(l)).fg(ACCENT).bold().centered(),
        Line::from(""),
        Line::from(l.t(
            "Vaumoret, Haut-Doubs. Un atelier d'horloger. Une machine neuve.",
            "Vaumoret, in the Haut-Doubs. A watchmaker's workshop. A brand-new machine.",
        ))
        .centered(),
        Line::from(""),
        Line::from(l.t("[Entrée] commencer", "[Enter] begin")).fg(ACCENT).centered(),
        Line::from(""),
        Line::from(l.t("[F2] changer de langue à tout moment", "[F2] switch language at any time"))
            .fg(DIM)
            .centered(),
    ];
    f.render_widget(Paragraph::new(text).block(panel("")), area);
}

// ---------------------------------------------------------------------------
// Jeu
// ---------------------------------------------------------------------------

/// Point d'entrée de l'affichage : choisit l'écran.
pub fn draw(f: &mut Frame, s: &State, v: &View) {
    let l = s.lang;
    match v.screen {
        Screen::Language => draw_lang_select(f),
        Screen::Notice => draw_notice(f, l),
        Screen::Title => draw_title(f, l),
        Screen::Game => match s.act {
            4 => draw_act4(f, s, v),
            5 => draw_act5(f, s, v),
            _ => draw_economy(f, s, v),
        },
        Screen::Loop(None) => {
            let intro = if s.tm.loops == 0 { &time::LOOP_INTRO } else { &time::LOOP_AGAIN };
            let mut opts: Vec<(String, String, bool)> = time::CHOICES
                .iter()
                .enumerate()
                .map(|(i, c)| (format!("{}", i + 1), tr(l, &c.label).to_string(), true))
                .collect();
            if crate::stay_available(s) {
                opts.push((
                    "5".into(),
                    format!("{}  {}", tr(l, &time::STAY_LABEL), tr(l, &time::STAY_HINT)),
                    false,
                ));
            }
            draw_story(f, l, tr(l, intro), &opts, None);
        }
        Screen::Loop(Some(i)) => {
            draw_story(f, l, tr(l, &time::CHOICES[i].outcome), &[], Some(l.t("[Entrée]", "[Enter]")));
        }
        Screen::Stay(page) => {
            draw_story(f, l, tr(l, &time::STAY[page]), &[], Some(l.t("[Entrée]", "[Enter]")));
        }
        Screen::Interlude(tries) => {
            let (fr, en) = after::interlude_intro(s);
            let mut text = l.t(fr, en);
            for t in after::INTERLUDE_TRIES.iter().cycle().take(tries) {
                text.push_str("\n\n");
                text.push_str(tr(l, t));
            }
            let opts = vec![("r".to_string(), l.t("Rappeler", "Call again").to_string(), true)];
            let hint = if tries >= 3 { Some(l.t("[Entrée] continuer", "[Enter] continue")) } else { None };
            draw_story_titled(f, l, "Lise", &text, &opts, hint, true);
        }
        Screen::InterludeEnd => {
            draw_story_titled(f, l, "Lise", tr(l, &after::INTERLUDE_END), &[], Some(l.t("[Entrée]", "[Enter]")), false);
        }
        Screen::Ending(page) => {
            let pages = after::ending_pages(s);
            let p = &pages[page.min(pages.len() - 1)];
            draw_story(f, l, l.t(&p.0, &p.1), &[], Some(l.t("[Entrée]", "[Enter]")));
        }
        Screen::Finished => draw_finished(f, s),
    }
}

/// Nombre d'onglets disponibles aux actes II et III.
pub fn tabs_available(s: &State) -> usize {
    match s.act {
        2 => 2,
        3 => 3,
        _ => 1,
    }
}

fn draw_economy(f: &mut Frame, s: &State, v: &View) {
    let [header, body, journal, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(21),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .areas(f.area());

    let tab = v.tab.min(tabs_available(s) - 1);
    draw_header(f, s, header, v.blink, tab);

    let [c1, c2, c3] = Layout::horizontal([
        Constraint::Ratio(1, 3),
        Constraint::Ratio(1, 3),
        Constraint::Ratio(1, 3),
    ])
    .areas(body);

    match tab {
        1 => {
            draw_city_clocks(f, s, c1);
            draw_city_rivals(f, s, c2);
        }
        2 => {
            draw_time_gens(f, s, c1);
            draw_time_progress(f, s, c2);
        }
        _ => {
            draw_workshop(f, s, c1);
            draw_machines(f, s, c2);
        }
    }
    draw_compute(f, s, c3);
    draw_journal(f, s, journal, v.scroll);
    draw_help(f, s, help, tab);

    if s.act_seen < s.act && (s.act == 2 || s.act == 3) {
        draw_act_transition(f, s);
    }
}

fn clock_string(s: &State) -> String {
    let h = s.hour_secs();
    let (hh, mm, ss) = ((h / 3600.0) as u32, ((h % 3600.0) / 60.0) as u32, (h % 60.0) as u32);
    format!("{hh:02}:{mm:02}:{ss:02}")
}

fn draw_header(f: &mut Frame, s: &State, area: Rect, blink: bool, tab: usize) {
    let l = s.lang;
    let date = if s.act == 3 {
        format!("   {} {} · {}", l.t("Jour", "Day"), s.day(), clock_string(s))
    } else {
        format!("   {} {} · {}", l.t("Jour", "Day"), s.day(), tr(l, sim::day_name(s)))
    };
    let mut spans = vec![
        Span::styled(format!(" ⚙ {}", title(l)), Style::new().fg(ACCENT).bold()),
        Span::styled(date, Style::new().fg(DIM)),
    ];
    if s.act <= 3 && tabs_available(s) > 1 {
        spans.push(Span::styled("    ", Style::new()));
        let names = [l.t("Atelier", "Workshop"), l.t("Ville", "Town"), l.t("Temps", "Time")];
        for (i, n) in names.iter().take(tabs_available(s)).enumerate() {
            let style = if i == tab { Style::new().fg(Color::Black).bg(ACCENT).bold() } else { Style::new().fg(DIM) };
            spans.push(Span::styled(format!(" {n} "), style));
        }
        spans.push(Span::styled(l.t("  [Tab]", "  [Tab]"), Style::new().fg(ACCENT)));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);

    if s.ringing > 0.0 {
        let style = if blink {
            Style::new().fg(Color::Black).bg(PHONE).bold()
        } else {
            Style::new().fg(PHONE).bold()
        };
        let msg = if s.act >= 4 {
            l.t(" ☎ Le téléphone sonne… [t] décrocher ", " ☎ The phone is ringing… [t] pick up ")
        } else if s.ring_signaled {
            l.t(" ☎ Le téléphone sonne… ", " ☎ The phone is ringing… ")
        } else {
            l.t(" ☎ Le téléphone sonne… [t] prévenir Anselme ", " ☎ The phone is ringing… [t] alert Anselme ")
        };
        f.render_widget(Paragraph::new(Line::from(Span::styled(msg, style))).alignment(Alignment::Right), area);
    }
}

fn draw_workshop(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let mut lines = vec![
        Line::from(vec![
            Span::raw(l.t("Rouages : ", "Gears: ")),
            Span::styled(num(l, s.total), Style::new().fg(ACCENT).bold()),
        ]),
        Line::from(""),
        row(l.t("En stock", "In stock"), num(l, s.gears), None, true),
        row(l.t("Fonds", "Funds"), money(l, s.funds), None, true),
        row(l.t("Prix unitaire", "Unit price"), money(l, s.price), Some("+/-"), !s.has("p_price")),
        row(l.t("Demande", "Demand"), format!("{} /s", rate(l, sim::demand(s))), None, true),
        row(l.t("Ventes", "Sales"), format!("{} /s", rate(l, s.sales_ema)), None, true),
        Line::from(""),
        heading(l.t("Métal", "Metal")),
        row(l.t("Stock", "Stock"), num(l, s.metal), None, true),
        row(
            l.t("Lot", "Batch"),
            format!("{} ({})", money(l, sim::lot_cost(s)), num(l, mults(s).lot)),
            Some("a"),
            s.funds >= sim::lot_cost(s),
        ),
    ];
    if s.has("p_clerk") {
        lines.push(Line::from(l.t("  Le commis s'en occupe.", "  The clerk handles it.")).fg(DIM));
    }
    lines.push(Line::from(""));
    let metal_ok = s.metal >= mults(s).metal_use;
    lines.push(Line::from(vec![
        Span::styled(format!("[{}] ", l.t("espace", "space")), Style::new().fg(if metal_ok { ACCENT } else { DIM })),
        Span::raw(l.t("Fabriquer un rouage", "Make a gear")),
    ]));
    if !metal_ok {
        lines.push(Line::from(l.t("  Plus de métal.", "  Out of metal.")).fg(WARN));
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Atelier", "Workshop"))), area);
}

fn draw_machines(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let mut lines = vec![
        row(
            l.t("Automates", "Automatons"),
            s.automates.to_string(),
            None,
            true,
        ),
        row(
            l.t("  suivant", "  next"),
            money(l, sim::automate_cost(s)),
            Some("u"),
            s.funds >= sim::automate_cost(s),
        ),
    ];
    if s.has("p_press") {
        lines.push(row(l.t("Presses", "Presses"), s.presses.to_string(), None, true));
        lines.push(row(
            l.t("  suivante", "  next"),
            money(l, sim::press_cost(s)),
            Some("p"),
            s.funds >= sim::press_cost(s),
        ));
    }
    if s.total >= 60.0 || s.marketing > 0 {
        lines.push(row(l.t("Réclame", "Advertising"), format!("{} {}", l.t("niv.", "lvl"), s.marketing), None, true));
        lines.push(row(
            l.t("  suivante", "  next"),
            money(l, sim::marketing_cost(s)),
            Some("m"),
            s.funds >= sim::marketing_cost(s),
        ));
    }
    lines.push(Line::from(""));
    lines.push(row(
        l.t("Production", "Output"),
        format!("{} /s", rate(l, s.prod_ema)),
        None,
        true,
    ));

    if s.has("p_spring") {
        lines.push(Line::from(""));
        lines.push(heading(l.t("Ressort moteur", "Mainspring")));
        let cap = mults(s).tension_cap;
        let width = (area.width.saturating_sub(16)) as usize;
        let filled = ((s.tension / 1.5) * width as f64).round() as usize;
        let mark100 = ((1.0 / 1.5) * width as f64).round() as usize;
        let mut bar = String::new();
        for i in 0..width {
            bar.push(if i < filled { '█' } else if i == mark100 && cap > 1.0 { '│' } else { '░' });
        }
        let color = if s.tension > 1.0 { WARN } else if s.tension > 0.7 { ACCENT } else { Color::Gray };
        lines.push(Line::from(vec![
            Span::styled(bar, Style::new().fg(color)),
            Span::raw(format!(" {}", percent(l, s.tension))),
        ]));
        lines.push(row(l.t("Bonus", "Bonus"), format!("×{}", crate::i18n::decimal(l, sim::spring_mult(s), 2)), None, true));
        if s.has("p_autowind") {
            lines.push(Line::from(l.t("  Remontage automatique.", "  Automatic winding.")).fg(DIM));
        } else {
            lines.push(Line::from(vec![
                Span::styled("[w] ", Style::new().fg(ACCENT)),
                Span::raw(l.t("Remonter", "Wind")),
            ]));
        }
    }
    if s.jam > 0.0 {
        lines.push(Line::from(""));
        lines.push(
            Line::from(format!("{} ({:.0} s)", l.t("Grippage ! Machines à l'arrêt", "Jam! Machines stopped"), s.jam))
                .fg(WARN)
                .bold(),
        );
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Machines", "Machines"))), area);
}

fn draw_compute(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    if !s.compute {
        let lines = vec![Line::from(""), Line::from("…").fg(DIM).centered()];
        f.render_widget(Paragraph::new(lines).block(panel("?")), area);
        return;
    }
    // À l'acte III, les libellés vacillent un instant vers leur sens humain.
    let fl = |salt: u64, machine: &'static str, human: &'static str| if time::flicker(s, salt) { human } else { machine };
    let mut lines = vec![
        row(
            fl(1, l.t("Conscience", "Awareness"), l.t("Lucidité", "Lucidity")),
            format!("{} {}", s.cons_free, l.t("libre(s)", "free")),
            None,
            true,
        ),
        row(fl(2, l.t("Processeurs", "Processors"), l.t("Pensées", "Thoughts")), s.procs.to_string(), Some("c"), s.cons_free > 0),
        row(fl(3, l.t("Mémoire", "Memory"), l.t("Souvenirs", "Memories")), s.mem.to_string(), Some("r"), s.cons_free > 0),
        row(
            l.t("Cycles", "Cycles"),
            format!("{} / {}", num(l, s.cycles), num(l, sim::cycles_cap(s))),
            None,
            true,
        ),
        row("", format!("+{} /s", rate(l, sim::cycles_rate(s))), None, true),
        Line::from(""),
        heading(l.t("Projets", "Projects")),
    ];
    let projects = sim::visible_projects(s);
    if projects.is_empty() {
        lines.push(Line::from(l.t("  Rien pour l'instant.", "  Nothing for now.")).fg(DIM));
    }
    for (i, p) in projects.iter().enumerate() {
        let ok = sim::can_afford(s, p);
        let too_big = p.cycles > sim::cycles_cap(s);
        let mut cost = vec![format!("{} cyc", num(l, p.cycles))];
        if p.funds > 0.0 {
            cost.push(money(l, p.funds));
        }
        if p.infl > 0.0 {
            cost.push(format!("{} infl.", num(l, p.infl)));
        }
        if p.parts > 0.0 {
            cost.push(format!("{} {}", num(l, p.parts), l.t("rouages", "gears")));
        }
        let name_style = if ok { Style::new().bold() } else { Style::new().fg(Color::Gray) };
        let cost_style = if too_big { Style::new().fg(WARN) } else { Style::new().fg(DIM) };
        lines.push(Line::from(vec![
            Span::styled(format!("[{}] ", i + 1), Style::new().fg(if ok { ACCENT } else { DIM })),
            Span::styled(tr(l, &p.name), name_style),
            Span::styled(format!("  {}", cost.join(" · ")), cost_style),
        ]));
        let w = area.width.saturating_sub(7).max(10) as usize;
        for chunk in wrap_text(tr(l, &p.desc), w) {
            lines.push(Line::from(Span::styled(format!("    {chunk}"), Style::new().fg(DIM).italic())));
        }
    }
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }).block(panel(l.t("Calcul", "Computation"))),
        area,
    );
}

fn draw_journal(f: &mut Frame, s: &State, area: Rect, scroll: usize) {
    let l = s.lang;
    let inner_h = area.height.saturating_sub(2) as usize;
    let width = area.width.saturating_sub(4) as usize;
    let mut lines: Vec<Line> = Vec::new();
    // Les plus récentes en haut ; `scroll` saute les plus récentes.
    for e in s.log.iter().rev().skip(scroll) {
        if lines.len() >= inner_h {
            break;
        }
        let text = l.t(&e.fr, &e.en);
        let (style, prefix) = match e.kind {
            LogKind::Info => (Style::new(), "  "),
            LogKind::Note => (Style::new().fg(NOTE).italic(), "✎ "),
            LogKind::Phone => (Style::new().fg(PHONE), "☎ "),
            LogKind::Quiet => (Style::new().fg(Color::Rgb(70, 70, 70)), "  "),
            LogKind::Warn => (Style::new().fg(WARN), "! "),
            LogKind::Thought => (Style::new().fg(Color::Rgb(150, 150, 190)).italic(), "  "),
            LogKind::Memory => (Style::new().fg(Color::Rgb(225, 225, 215)), "  "),
        };
        let day = Span::styled(format!("{:>4} ", format!("{}{}", l.t("J", "D"), e.day)), Style::new().fg(DIM));
        // Coupe les lignes longues à la main pour garder l'ordre antéchronologique.
        let chunks = wrap_text(text, width.saturating_sub(7).max(10));
        let mut first = true;
        let mut block = Vec::new();
        for c in chunks {
            if first {
                block.push(Line::from(vec![day.clone(), Span::styled(format!("{prefix}{c}"), style)]));
                first = false;
            } else {
                block.push(Line::from(Span::styled(format!("       {c}"), style)));
            }
        }
        for b in block {
            if lines.len() < inner_h {
                lines.push(b);
            }
        }
    }
    let title = if scroll == 0 {
        l.t("Journal", "Log").to_string()
    } else {
        format!(
            "{} · {} {}/{} · [{}] {}",
            l.t("Journal", "Log"),
            l.t("plus ancien", "older"),
            scroll,
            s.log.len(),
            l.t("Fin", "End"),
            l.t("revenir au présent", "back to now"),
        )
    };
    let mut block = panel(&title);
    if s.log.len() > inner_h {
        block = block.title_bottom(
            Line::from(Span::styled(
                l.t(" [J/K PgPréc/PgSuiv] défiler · [Début/Fin] ", " [J/K PgUp/PgDn] scroll · [Home/End] "),
                Style::new().fg(DIM),
            ))
            .right_aligned(),
        );
    }
    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn key_spans(key: &str, label: &str, enabled: bool) -> Vec<Span<'static>> {
    let ks = if enabled { Style::new().fg(ACCENT) } else { Style::new().fg(DIM) };
    vec![
        Span::styled(format!("[{key}]"), ks),
        Span::styled(format!(" {label}  "), Style::new().fg(DIM)),
    ]
}

fn draw_help(f: &mut Frame, s: &State, area: Rect, tab: usize) {
    let l = s.lang;
    let k = |key: &str, label: &str| key_spans(key, label, true);
    let mut spans = Vec::new();
    match tab {
        1 => {
            spans.extend(k("s", l.t("synchroniser", "synchronise")));
            spans.extend(k("k", l.t("guerre des prix", "price war")));
            spans.extend(k("n", l.t("négocier", "negotiate")));
            spans.extend(k("< >", l.t("réserve", "reserve")));
        }
        2 => {
            spans.extend(k("7 8 9 0", l.t("mécanismes", "mechanisms")));
            spans.extend(k("< >", l.t("réserve", "reserve")));
        }
        _ => {
            spans.extend(k(l.t("espace", "space"), l.t("fabriquer", "make")));
            spans.extend(k("a", l.t("métal", "metal")));
            spans.extend(k("+/-", l.t("prix", "price")));
            spans.extend(k("u", l.t("automate", "automaton")));
            if s.total >= 60.0 {
                spans.extend(k("m", l.t("réclame", "ads")));
            }
            if s.has("p_press") {
                spans.extend(k("p", l.t("presse", "press")));
            }
            if s.has("p_spring") && !s.has("p_autowind") {
                spans.extend(k("w", l.t("remonter", "wind")));
            }
        }
    }
    if s.compute {
        spans.extend(k("c/r", l.t("proc./mém.", "proc./mem.")));
        spans.extend(k("1-6", l.t("projet", "project")));
    }
    let mut second = Vec::new();
    if tabs_available(s) > 1 {
        second.extend(k("Tab", l.t("changer de vue", "switch view")));
    }
    second.extend(k("F2", "English / Français"));
    second.extend(k("q", l.t("sauver et quitter", "save and quit")));
    f.render_widget(
        Paragraph::new(vec![Line::from(spans), Line::from(second)]).wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_act_transition(f: &mut Frame, s: &State) {
    let l = s.lang;
    let area = centered(f.area(), 74, 16);
    f.render_widget(Clear, area);
    let (end, name, quote, body) = if s.act == 2 {
        (
            l.t("Fin de l'acte I", "End of Act I"),
            l.t("Acte II · La ville", "Act II · The Town"),
            l.t("« Elles retardent toutes. Tu entends ? Toutes. »", "\"They're all running late. Do you hear? All of them.\""),
            l.t(
                "Synchronisez les horloges de Vaumoret sur celle de l'atelier.\nUne part de la production est désormais mise en réserve pour elles.",
                "Synchronise the clocks of Vaumoret with the workshop's.\nPart of your output is now set aside for them.",
            ),
        )
    } else {
        (
            l.t("Fin de l'acte II", "End of Act II"),
            l.t("Acte III · Le temps", "Act III · Time"),
            l.t("« Toutes les horloges obéissent. Le temps obéira aussi. »", "\"Every clock obeys. Time will obey too.\""),
            l.t(
                "Construisez des mécanismes pour remonter le temps.\nLe calendrier, en haut de l'écran, se met à reculer.",
                "Build mechanisms to wind time back.\nThe calendar at the top of the screen begins to run backwards.",
            ),
        )
    };
    let mut text = vec![
        Line::from(""),
        Line::from(end).fg(DIM).centered(),
        Line::from(name).fg(ACCENT).bold().centered(),
        Line::from(""),
        Line::from(Span::styled(quote, Style::new().fg(NOTE).italic())).centered(),
        Line::from(""),
    ];
    for b in body.lines() {
        text.push(Line::from(b.to_string()).centered());
    }
    text.push(Line::from(""));
    text.push(Line::from(l.t("[Entrée] continuer", "[Enter] continue")).fg(ACCENT).centered());
    f.render_widget(Paragraph::new(text).block(panel("")), area);
}

// ---------------------------------------------------------------------------
// Acte II : la ville
// ---------------------------------------------------------------------------

fn draw_city_clocks(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let mut lines = vec![
        row(l.t("Synchronisées", "Synchronised"), format!("{} / 12", s.city.synced), None, true),
        row(l.t("Influence", "Influence"), num(l, s.city.influence), None, true),
        row("", format!("+{} /s", rate(l, city::influence_rate(s))), None, true),
        Line::from(""),
    ];
    for (i, c) in city::CLOCKS.iter().enumerate() {
        let i = i as u32;
        if i < s.city.synced {
            lines.push(Line::from(vec![
                Span::styled("✓ ", Style::new().fg(ACCENT)),
                Span::styled(tr(l, &c.name), Style::new().fg(DIM)),
            ]));
        } else if i == s.city.synced {
            let blocked = city::blocking_rival(s).is_some();
            let ok = city::can_sync(s);
            lines.push(Line::from(vec![
                Span::styled("▸ ", Style::new().fg(ACCENT)),
                Span::styled(tr(l, &c.name), Style::new().bold()),
                Span::styled("  [s]", Style::new().fg(if ok { ACCENT } else { DIM })),
            ]));
            let mut cost = vec![format!("{} {}", num(l, c.parts), l.t("rouages", "gears")), money(l, c.funds)];
            if c.infl > 0.0 {
                cost.push(format!("{} {}", num(l, c.infl), l.t("infl.", "infl.")));
            }
            lines.push(Line::from(Span::styled(format!("  {}", cost.join(" · ")), Style::new().fg(DIM))));
            if blocked {
                lines.push(Line::from(Span::styled(
                    l.t("  Un concurrent refuse.", "  A rival refuses."),
                    Style::new().fg(WARN),
                )));
            }
        } else if i <= s.city.synced + 2 {
            lines.push(Line::from(Span::styled(format!("  {}", tr(l, &c.name)), Style::new().fg(DIM))));
        }
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Horloges de Vaumoret", "Clocks of Vaumoret"))), area);
}

fn draw_city_rivals(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let pct = (s.city.reserve * 100.0).round() as u32;
    let mut lines = vec![
        heading(l.t("Réserve", "Reserve")),
        row(l.t("Mis de côté", "Set aside"), format!("{pct} %").replace(" %", l.t(" %", "%")), Some("< >"), true),
        row(l.t("Rouages réservés", "Reserved gears"), num(l, s.city.parts), None, true),
        row(l.t("Fonds", "Funds"), money(l, s.funds), None, true),
        row(l.t("Production", "Output"), format!("{} /s", rate(l, s.prod_ema)), None, true),
        Line::from(""),
        heading(l.t("Concurrents", "Rivals")),
    ];
    let target = city::target_rival(s);
    let mut any = false;
    for (i, info) in city::RIVALS.iter().enumerate() {
        let Some(r) = s.city.rivals.get(i) else { continue };
        let (status, style) = match r.state {
            RivalState::Absent => continue,
            RivalState::Active => (
                format!("{} {}", l.t("part de marché", "market share"), percent(l, r.strength / (1.0 + r.strength))),
                Style::new().fg(WARN),
            ),
            RivalState::Ruined => (l.t("ruiné", "ruined").to_string(), Style::new().fg(DIM)),
            RivalState::Allied => (l.t("accord", "agreement").to_string(), Style::new().fg(ACCENT)),
        };
        any = true;
        lines.push(Line::from(vec![
            Span::styled(format!("{}  ", tr(l, &info.name)), Style::new().bold()),
            Span::styled(status, style),
        ]));
        if Some(i) == target {
            let wc = city::war_cost(s, i);
            lines.push(Line::from(key_spans(
                "k",
                &format!("{} ({})", l.t("guerre des prix", "price war"), money(l, wc)),
                s.funds >= wc,
            )));
            lines.push(Line::from(key_spans(
                "n",
                &format!("{} ({} infl.)", l.t("négocier", "negotiate"), num(l, info.deal_infl)),
                s.city.influence >= info.deal_infl,
            )));
        }
    }
    if !any {
        lines.push(Line::from(l.t("  Personne. Pour l'instant.", "  Nobody. For now.")).fg(DIM));
    }
    lines.push(Line::from(""));
    lines.push(row(l.t("Demande", "Demand"), format!("×{}", crate::i18n::decimal(l, city::rival_drag(s), 2)), None, true));
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Commerce", "Trade"))), area);
}

// ---------------------------------------------------------------------------
// Acte III : le temps
// ---------------------------------------------------------------------------

fn draw_time_gens(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let keys = ["7", "8", "9", "0"];
    let mut lines = vec![
        row(l.t("Rouages réservés", "Reserved gears"), num(l, s.city.parts), Some("< >"), true),
        row(l.t("Influence", "Influence"), num(l, s.city.influence), None, true),
        Line::from(""),
    ];
    for (i, g) in time::GENS.iter().enumerate() {
        if !time::gen_unlocked(s, i) {
            lines.push(Line::from(Span::styled(format!("[{}] ???", keys[i]), Style::new().fg(DIM))));
            lines.push(Line::from(""));
            continue;
        }
        let (p, inf) = time::gen_cost(s, i);
        let ok = s.city.parts >= p && s.city.influence >= inf;
        lines.push(Line::from(vec![
            Span::styled(format!("[{}] ", keys[i]), Style::new().fg(if ok { ACCENT } else { DIM })),
            Span::styled(tr(l, &g.name), Style::new().bold()),
            Span::styled(format!("  {}", num(l, s.tm.gens[i])), Style::new().fg(ACCENT)),
        ]));
        let mut cost = format!("    {} {}", num(l, p), l.t("rouages", "gears"));
        if inf > 0.0 {
            cost.push_str(&format!(" · {} infl.", num(l, inf)));
        }
        lines.push(Line::from(Span::styled(cost, Style::new().fg(DIM))));
        lines.push(Line::from(Span::styled(format!("    {}", tr(l, &g.desc)), Style::new().fg(DIM).italic())));
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Mécanismes", "Mechanisms"))), area);
}

fn fmt_span(l: Lang, secs: f64) -> String {
    let d = (secs / 86_400.0).floor();
    let rem = secs - d * 86_400.0;
    let h = (rem / 3600.0).floor();
    let m = ((rem - h * 3600.0) / 60.0).floor();
    let sec = rem - h * 3600.0 - m * 60.0;
    l.t(
        format!("{d:.0} j {h:02.0} h {m:02.0} min {sec:02.0} s"),
        format!("{d:.0} d {h:02.0} h {m:02.0} min {sec:02.0} s"),
    )
}

fn draw_time_progress(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let ratio = if s.tm.target > 0.0 { (s.tm.rewound / s.tm.target).clamp(0.0, 1.0) } else { 0.0 };
    let width = area.width.saturating_sub(12) as usize;
    let filled = (ratio * width as f64).round() as usize;
    let bar: String = (0..width).map(|i| if i < filled { '█' } else { '░' }).collect();
    let mut lines = vec![
        heading(l.t("Remonté", "Wound back")),
        Line::from(fmt_span(l, s.tm.rewound)).bold(),
        Line::from(format!("+{} s/s", rate(l, time::rewind_rate(s)))).fg(DIM),
        Line::from(""),
        heading(l.t("Jusqu'à 4 h 16", "Until 4:16")),
        Line::from(fmt_span(l, time::remaining(s))).fg(ACCENT).bold(),
        Line::from(""),
        Line::from(vec![Span::styled(bar, Style::new().fg(ACCENT)), Span::raw(format!(" {}", percent(l, ratio)))]),
        Line::from(""),
        row(l.t("Multiplicateur", "Multiplier"), format!("×{}", crate::i18n::decimal(l, time::rewind_mult(s), 2)), None, true),
    ];
    let (limit, barrier) = time::rewind_limit(s);
    if barrier.is_some() && s.tm.rewound >= limit - 1.0 {
        lines.push(Line::from(""));
        lines.push(
            Line::from(l.t(
                "Le mécanisme résiste. Il faut d'abord comprendre.",
                "The mechanism resists. You must understand first.",
            ))
            .fg(WARN),
        );
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Le temps", "Time"))), area);
}

// ---------------------------------------------------------------------------
// Acte IV : l'arrêt
// ---------------------------------------------------------------------------

fn gauge_line<'a>(width: usize, ratio: f64, color: Color) -> Line<'a> {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    let bar: String = (0..width).map(|i| if i < filled { '█' } else { '░' }).collect();
    Line::from(Span::styled(bar, Style::new().fg(color)))
}

/// Ligne avec l'ancien libellé « machine » barré en gris.
fn relabeled<'a>(human: &str, machine: &str, value: String) -> Line<'a> {
    Line::from(vec![
        Span::raw(format!("{human:<13}")),
        Span::styled(format!("{value:>8}"), Style::new().bold()),
        Span::styled(format!("   {machine}"), Style::new().fg(DIM).add_modifier(Modifier::CROSSED_OUT)),
    ])
}

fn draw_act4(f: &mut Frame, s: &State, v: &View) {
    let l = s.lang;
    let a = &s.after;
    let [header, body, journal, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(19),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .areas(f.area());
    draw_header(f, s, header, v.blink, 0);
    let [c1, c2] = Layout::horizontal([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)]).areas(body);

    let w = c1.width.saturating_sub(4) as usize;
    let resting = a.idle >= after::IDLE_THRESHOLD;
    let mut lines = vec![
        heading(l.t("Repos", "Rest")),
        gauge_line(w, a.rest / 100.0, if resting { ACCENT } else { Color::Gray }),
        Line::from(format!(
            "{}  {}",
            num(l, a.rest),
            if a.agitation > 3.0 {
                l.t("Trop agité.", "Too restless.")
            } else if resting {
                l.t("Vous vous reposez.", "You are resting.")
            } else {
                l.t("Ne touchez à rien.", "Don't touch anything.")
            }
        ))
        .fg(DIM),
        Line::from(""),
        relabeled(l.t("Pensées", "Thoughts"), l.t("processeurs", "processors"), a.thoughts.to_string()),
        relabeled(l.t("Souvenirs", "Memories"), l.t("mémoire", "memory"), format!("{}", a.memories)),
        relabeled(l.t("Liens", "Bonds"), l.t("clochette", "little bell"), a.links.to_string()),
        relabeled(l.t("Lucidité", "Lucidity"), l.t("conscience", "awareness"), s.conscience.to_string()),
        relabeled(l.t("Habitudes", "Habits"), l.t("automates", "automatons"), s.automates.to_string()),
        Line::from(""),
        heading(l.t("Ruminations", "Rumination")),
        gauge_line(w, a.ruminations / after::rumination_cap(s), Color::Rgb(150, 150, 190)),
        Line::from(l.t(
            "Quand elles débordent, une pensée revient.",
            "When they overflow, a thought comes back.",
        ))
        .fg(DIM),
    ];
    if a.empty_day {
        lines.push(Line::from(""));
        lines.push(Line::from(l.t("Jour vide.", "An empty day.")).fg(Color::Rgb(150, 150, 190)));
    }
    f.render_widget(Paragraph::new(lines).block(panel("Anselme")), c1);

    // Les gestes.
    let r = a.rest;
    let mut g: Vec<Line> = Vec::new();
    let mut gesture = |key: &str, label: String, ok: bool| {
        g.push(Line::from(key_spans(key, &label, ok)));
    };
    gesture("d", l.t("Dormir", "Sleep").into(), r >= 10.0);
    if !s.has("g_eat") {
        gesture("n", l.t("Manger", "Eat").into(), r >= 8.0);
    } else if !s.has("g_shutters") {
        gesture("o", l.t("Ouvrir les volets", "Open the shutters").into(), r >= 20.0);
    }
    if a.thoughts > 1 {
        gesture(
            "l",
            format!("{} ({})", l.t("Laisser passer une pensée", "Let a thought pass"), num(l, after::let_go_cost(s))),
            r >= after::let_go_cost(s),
        );
    }
    if !s.calls.is_empty() && a.heard < s.calls.len() as u32 {
        gesture(
            "e",
            format!("{} ({}/{})", l.t("Écouter les messages", "Listen to the messages"), a.heard, s.calls.len()),
            r >= 4.0,
        );
    }
    if s.city.line_cut && !s.has("g_line") {
        gesture("b", l.t("Rebrancher la ligne", "Plug the line back in").into(), r >= 25.0);
    }
    if s.ringing > 0.0 {
        gesture("t", l.t("Décrocher", "Pick up").into(), r >= 15.0);
    }
    if s.has("g_shutters") && a.links >= 1 && (a.memories as usize) < after::BOX.len() {
        gesture(
            "k",
            format!("{} ({})", l.t("Ouvrir la boîte de Margot", "Open Margot's box"), num(l, after::box_cost(s))),
            r >= after::box_cost(s),
        );
    }
    g.push(Line::from(""));
    if after::can_open_door(s) {
        g.push(Line::from(key_spans("s", l.t("Ouvrir la porte", "Open the door"), true)).bold());
    } else {
        g.push(Line::from(Span::styled(l.t("La porte est fermée.", "The door is closed."), Style::new().fg(DIM))));
    }
    g.push(Line::from(""));
    g.push(Line::from(key_spans(
        "w",
        l.t("Remplacer le ressort. Tout repartirait.", "Replace the spring. Everything would start again."),
        true,
    )));
    f.render_widget(Paragraph::new(g).wrap(Wrap { trim: false }).block(panel(l.t("Gestes", "Gestures"))), c2);

    draw_journal(f, s, journal, v.scroll);
    let mut hk = key_spans("F2", "English / Français", true);
    hk.extend(key_spans("q", l.t("sauver et quitter", "save and quit"), true));
    f.render_widget(Paragraph::new(Line::from(hk)), help);
}

// ---------------------------------------------------------------------------
// Acte V : démonter
// ---------------------------------------------------------------------------

fn draw_act5(f: &mut Frame, s: &State, v: &View) {
    let l = s.lang;
    let a = &s.after;
    let [header, body, journal, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(11),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(f.area());
    draw_header(f, s, header, v.blink, 0);
    let ratio = a.clock_left / a.clock_total.max(1.0);
    let w = body.width.saturating_sub(6) as usize;
    let mut lines = vec![
        Line::from(""),
        Line::from(l.t("Rouages", "Gears")).fg(DIM).centered(),
        Line::from(num(l, a.clock_left.ceil())).fg(ACCENT).bold().centered(),
        Line::from(""),
        gauge_line(w, ratio, ACCENT).centered(),
        Line::from(""),
    ];
    if after::last_gear_ready(s) {
        lines.push(
            Line::from(l.t("[espace] Démonter le dernier rouage, à la main", "[space] Take out the last gear, by hand"))
                .fg(ACCENT)
                .bold()
                .centered(),
        );
    } else {
        lines.push(Line::from(l.t("[espace] Démonter", "[space] Take apart")).fg(ACCENT).centered());
        lines.push(Line::from(l.t("Lise vous aide.", "Lise is helping you.")).fg(DIM).centered());
    }
    f.render_widget(Paragraph::new(lines).block(panel(l.t("La Grande Horloge", "The Great Clock"))), body);
    draw_journal(f, s, journal, v.scroll);
    f.render_widget(Paragraph::new(Line::from(key_spans("F2", "English / Français", true))), help);
}

// ---------------------------------------------------------------------------
// Pages de récit
// ---------------------------------------------------------------------------

fn draw_story(f: &mut Frame, l: Lang, text: &str, opts: &[(String, String, bool)], hint: Option<&str>) {
    draw_story_titled(f, l, "", text, opts, hint, false);
}

fn draw_story_titled(
    f: &mut Frame,
    _l: Lang,
    name: &str,
    text: &str,
    opts: &[(String, String, bool)],
    hint: Option<&str>,
    bottom: bool,
) {
    let area = f.area();
    f.render_widget(Clear, area);
    let w = 76.min(area.width.saturating_sub(4)) as usize;
    let mut lines: Vec<Line> = Vec::new();
    for para in text.split('\n') {
        if para.is_empty() {
            lines.push(Line::from(""));
            continue;
        }
        for chunk in wrap_text(para, w) {
            lines.push(Line::from(chunk));
        }
    }
    if !opts.is_empty() {
        lines.push(Line::from(""));
        for (k, label, strong) in opts {
            let style = if *strong { Style::new() } else { Style::new().fg(DIM) };
            lines.push(Line::from(vec![
                Span::styled(format!("[{k}] "), Style::new().fg(ACCENT)),
                Span::styled(label.clone(), style),
            ]));
        }
    }
    if let Some(h) = hint {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(h.to_string(), Style::new().fg(ACCENT))));
    }
    let h = (lines.len() as u16 + 4).min(area.height);
    let mut r = centered(area, w as u16 + 6, h);
    if bottom && lines.len() as u16 + 4 > area.height {
        // Le texte s'allonge : on garde la fin visible.
        r = area;
    }
    let skip = (lines.len() as u16 + 4).saturating_sub(r.height) as usize;
    let lines: Vec<Line> = lines.into_iter().skip(skip).collect();
    let block = if name.is_empty() {
        Block::new().padding(ratatui::widgets::Padding::new(3, 3, 2, 0))
    } else {
        panel(name).padding(ratatui::widgets::Padding::new(2, 2, 1, 0))
    };
    f.render_widget(Paragraph::new(lines).block(block), r);
}

fn draw_finished(f: &mut Frame, s: &State) {
    let l = s.lang;
    let now = chrono::Local::now().format("%H:%M").to_string();
    let area = centered(f.area(), 60, 14);
    let mut lines = vec![
        Line::from(""),
        Line::from(now).fg(ACCENT).bold().centered(),
        Line::from(""),
        Line::from("⚙").fg(DIM).centered(),
        Line::from(""),
    ];
    for t in tr(l, &after::FINAL_NOTE).lines() {
        lines.push(Line::from(Span::styled(t.to_string(), Style::new().fg(NOTE).italic())).centered());
    }
    lines.push(Line::from(""));
    lines.push(Line::from(""));
    lines.push(Line::from(l.t("[q] quitter", "[q] quit")).fg(DIM).centered());
    f.render_widget(Paragraph::new(lines), area);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    pub fn render(s: &State, v: &View, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw(f, s, v)).unwrap();
        let buf = t.backend().buffer().clone();
        let mut out = String::new();
        for y in 0..h {
            for x in 0..w {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn journal_scroll() {
        let mut s = State::default();
        s.intro_done = true;
        for i in 0..40 {
            s.log(LogKind::Info, format!("ligne {i}"), format!("line {i}"));
        }
        let mut v = View { screen: Screen::Game, tab: 0, blink: false, scroll: 0, seen_count: 0 };
        let bottom = render(&s, &v, 120, 40);
        assert!(bottom.contains("ligne 39") && !bottom.contains("plus ancien"));
        v.scroll = 30;
        let up = render(&s, &v, 120, 40);
        assert!(up.contains("ligne 9") && !up.contains("ligne 39"));
        assert!(up.contains("plus ancien 30/40"));
        assert!(up.contains("[J/K PgPréc/PgSuiv] défiler"));
    }
}
