//! Affichage dans le terminal.

use crate::i18n::{Lang, money, num, percent, rate, tr};
use crate::sim::{self, mults};
use crate::state::{LogKind, State};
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
    l.t("Gagner du temps", "Buying Time")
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
            "Un atelier d'horloger. Une machine neuve. Du travail.",
            "A watchmaker's workshop. A brand-new machine. Work to do.",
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

pub fn draw_game(f: &mut Frame, s: &State, blink: bool) {
    let l = s.lang;
    let [header, body, journal, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(21),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .areas(f.area());

    draw_header(f, s, header, blink);

    let [c1, c2, c3] = Layout::horizontal([
        Constraint::Ratio(1, 3),
        Constraint::Ratio(1, 3),
        Constraint::Ratio(1, 3),
    ])
    .areas(body);

    draw_workshop(f, s, c1);
    draw_machines(f, s, c2);
    draw_compute(f, s, c3);
    draw_journal(f, s, journal);
    draw_help(f, s, help);

    if s.act >= 2 && !s.act_end_seen {
        draw_act_end(f, l);
    }
}

fn draw_header(f: &mut Frame, s: &State, area: Rect, blink: bool) {
    let l = s.lang;
    let left = Line::from(vec![
        Span::styled(format!(" ⚙ {}", title(l)), Style::new().fg(ACCENT).bold()),
        Span::styled(
            format!("   {} {} · {}", l.t("Jour", "Day"), s.day(), tr(l, sim::day_name(s))),
            Style::new().fg(DIM),
        ),
    ]);
    f.render_widget(Paragraph::new(left), area);

    if s.ringing > 0.0 {
        let style = if blink {
            Style::new().fg(Color::Black).bg(PHONE).bold()
        } else {
            Style::new().fg(PHONE).bold()
        };
        let msg = l.t(" ☎ Le téléphone sonne… [t] décrocher ", " ☎ The phone is ringing… [t] answer ");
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
    let mut lines = vec![
        row(
            l.t("Conscience", "Awareness"),
            format!("{} {}", s.cons_free, l.t("libre(s)", "free")),
            None,
            true,
        ),
        row(l.t("Processeurs", "Processors"), s.procs.to_string(), Some("c"), s.cons_free > 0),
        row(l.t("Mémoire", "Memory"), s.mem.to_string(), Some("r"), s.cons_free > 0),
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
        if p.gears > 0.0 {
            cost.push(format!("{} {}", num(l, p.gears), l.t("rouages", "gears")));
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

fn draw_journal(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let inner_h = area.height.saturating_sub(2) as usize;
    let width = area.width.saturating_sub(4) as usize;
    let mut lines: Vec<Line> = Vec::new();
    // Les plus récentes en haut.
    for e in s.log.iter().rev() {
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
    f.render_widget(Paragraph::new(lines).block(panel(l.t("Journal", "Log"))), area);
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

fn draw_help(f: &mut Frame, s: &State, area: Rect) {
    let l = s.lang;
    let k = |key: &str, label: &str| -> Vec<Span<'static>> {
        vec![
            Span::styled(format!("[{key}]"), Style::new().fg(ACCENT)),
            Span::styled(format!(" {label}  "), Style::new().fg(DIM)),
        ]
    };
    let mut spans = Vec::new();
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
    if s.compute {
        spans.extend(k("c/r", l.t("proc./mém.", "proc./mem.")));
        spans.extend(k("1-6", l.t("projet", "project")));
    }
    let second = {
        let mut v = Vec::new();
        v.extend(k("F2", "English / Français"));
        v.extend(k("q", l.t("sauver et quitter", "save and quit")));
        v
    };
    f.render_widget(
        Paragraph::new(vec![Line::from(spans), Line::from(second)]).wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_act_end(f: &mut Frame, l: Lang) {
    let area = centered(f.area(), 70, 15);
    f.render_widget(Clear, area);
    let text = vec![
        Line::from(""),
        Line::from(l.t("Fin de l'acte I", "End of Act I")).fg(ACCENT).bold().centered(),
        Line::from(l.t("L'atelier", "The Workshop")).fg(DIM).centered(),
        Line::from(""),
        Line::from(Span::styled(
            l.t(
                "« Elles retardent toutes. Tu entends ? Toutes. »",
                "\"They're all running late. Do you hear? All of them.\"",
            ),
            Style::new().fg(NOTE).italic(),
        ))
        .centered(),
        Line::from(""),
        Line::from(l.t(
            "L'acte II, La ville, est en cours d'écriture.",
            "Act II, The Town, is still being written.",
        ))
        .centered(),
        Line::from(l.t("Votre partie est sauvegardée.", "Your game is saved.")).fg(DIM).centered(),
        Line::from(""),
        Line::from(l.t(
            "[Entrée] continuer dans l'atelier    [q] quitter",
            "[Enter] keep working in the workshop    [q] quit",
        ))
        .fg(ACCENT)
        .centered(),
    ];
    f.render_widget(Paragraph::new(text).block(panel("")), area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    pub fn render(s: &State, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw_game(f, s, true)).unwrap();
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
    fn snapshot() {
        let minutes: f64 = std::env::var("SNAP_MIN").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
        let mut s = State::default();
        s.rng = 7;
        s.lang = if std::env::var("SNAP_EN").is_ok() { Lang::En } else { Lang::Fr };
        let mut i = 0;
        while s.time < minutes * 60.0 && s.act == 1 {
            crate::sim::tests::bot_step(&mut s, i);
            crate::sim::tick(&mut s);
            i += 1;
        }
        s.ringing = 5.0;
        println!("{}", render(&s, 130, 42));
    }
}
