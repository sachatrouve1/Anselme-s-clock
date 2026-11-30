mod after;
mod city;
mod content;
mod i18n;
mod save;
mod sim;
mod state;
mod time;
mod ui;

use i18n::Lang;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use state::State;
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Screen {
    Language,
    Notice,
    Title,
    /// Le jeu lui-même (actes I à V).
    Game,
    /// 4 h 16. `None` : le choix ; `Some(i)` : le résultat du choix i.
    Loop(Option<usize>),
    /// « Rester auprès d'elle », page par page.
    Stay(usize),
    /// Lise, à l'hôpital. Le nombre de rappels déjà tentés.
    Interlude(usize),
    InterludeEnd,
    Ending(usize),
    Finished,
}

/// Ce que l'interface a besoin de savoir en plus de l'état sauvegardé.
pub struct View {
    pub screen: Screen,
    /// Onglet affiché aux actes II et III : 0 atelier, 1 ville, 2 temps.
    pub tab: usize,
    pub blink: bool,
    /// Défilement du journal, en entrées depuis la plus récente (0 = en bas de l'histoire).
    pub scroll: usize,
    /// `log_count` au dernier affichage, pour ne pas bouger quand de nouvelles lignes arrivent.
    pub seen_count: u64,
}

enum Exit {
    Quit,
    /// Le ressort a cédé.
    Crash,
}

const AUTOSAVE_EVERY: f64 = 30.0;

fn usage() -> ! {
    println!(
        "anselmes-clock [--lang fr|en] [--reset]\n\n\
         --lang fr|en   choisir la langue / choose the language\n\
         --reset        effacer la sauvegarde / delete the save file"
    );
    std::process::exit(0)
}

fn main() -> std::io::Result<()> {
    let mut lang_arg = None;
    let mut reset = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lang" | "-l" => lang_arg = args.next().as_deref().and_then(Lang::parse),
            "--reset" => reset = true,
            "-h" | "--help" => usage(),
            other => {
                if let Some(v) = other.strip_prefix("--lang=") {
                    lang_arg = Lang::parse(v);
                } else {
                    usage();
                }
            }
        }
    }
    if reset {
        save::delete();
    }

    let mut state = save::load().unwrap_or_default();
    state.migrate();
    if let Some(l) = lang_arg {
        state.lang = l;
    }
    let screen = initial_screen(&state, lang_arg.is_some());

    let mut terminal = ratatui::init();
    let mut view = View { screen, tab: 0, blink: false, scroll: 0, seen_count: state.log_count };
    let result = run(&mut terminal, &mut state, &mut view);
    ratatui::restore();
    save::store(&state)?;
    match result? {
        Exit::Quit => Ok(()),
        Exit::Crash => {
            // Un vrai faux plantage : on quitte comme un programme qui panique.
            eprint!("{}", time::fake_panic(state.lang));
            std::process::exit(101);
        }
    }
}

fn initial_screen(s: &State, lang_given: bool) -> Screen {
    if s.after.finished {
        Screen::Finished
    } else if s.act == 4 && !s.after.interlude_done {
        Screen::Interlude(0)
    } else if s.act == 3 && s.tm.reached {
        Screen::Loop(None)
    } else if s.intro_done {
        Screen::Game
    } else if lang_given {
        Screen::Notice
    } else {
        Screen::Language
    }
}

/// Une transition d'acte attend-elle d'être lue ?
fn overlay_pending(s: &State) -> bool {
    (s.act == 2 || s.act == 3) && s.act_seen < s.act
}

fn run(terminal: &mut DefaultTerminal, s: &mut State, v: &mut View) -> std::io::Result<Exit> {
    let tick = Duration::from_secs_f64(sim::DT);
    let mut last_tick = Instant::now();
    let mut since_save = 0.0;
    let started = Instant::now();

    loop {
        v.blink = (started.elapsed().as_millis() / 500) % 2 == 0;
        // Si l'on remonte dans le journal, la vue reste sur les mêmes lignes.
        if v.scroll > 0 {
            v.scroll += (s.log_count - v.seen_count) as usize;
        }
        v.seen_count = s.log_count;
        v.scroll = v.scroll.min(s.log.len().saturating_sub(1));
        terminal.draw(|f| ui::draw(f, s, v))?;

        let timeout = tick.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(Exit::Quit);
                }
                if key.code == KeyCode::F(2) {
                    s.lang = s.lang.toggle();
                    continue;
                }
                if let Some(exit) = handle_key(s, v, key.code) {
                    return Ok(exit);
                }
            }
        }

        // Simulation à pas fixe, avec rattrapage limité.
        let running = v.screen == Screen::Game && !overlay_pending(s) && !s.after.finished;
        if running {
            let mut steps = 0;
            while last_tick.elapsed() >= tick && steps < 50 {
                sim::tick(s);
                last_tick += tick;
                steps += 1;
                since_save += sim::DT;
            }
            if steps == 50 {
                last_tick = Instant::now();
            }
            if s.act == 3 && s.tm.reached {
                v.screen = Screen::Loop(None);
                let _ = save::store(s);
            }
            if since_save >= AUTOSAVE_EVERY {
                since_save = 0.0;
                let _ = save::store(s);
            }
        } else if last_tick.elapsed() >= tick {
            last_tick = Instant::now();
        }
    }
}

fn is_quit(code: KeyCode) -> bool {
    matches!(code, KeyCode::Char('q') | KeyCode::Esc)
}

fn is_next(code: KeyCode) -> bool {
    matches!(code, KeyCode::Enter | KeyCode::Char(' '))
}

/// Chiffres de la rangée du haut, y compris en AZERTY sans majuscule.
/// (« - » et « ( » restent réservés au prix et à la réserve.)
fn digit(c: char) -> Option<u8> {
    match c {
        '0'..='9' => Some(c as u8 - b'0'),
        '&' => Some(1),
        'é' => Some(2),
        '"' => Some(3),
        '\'' => Some(4),
        'è' => Some(7),
        '_' => Some(8),
        'ç' => Some(9),
        'à' => Some(0),
        _ => None,
    }
}

fn handle_key(s: &mut State, v: &mut View, code: KeyCode) -> Option<Exit> {
    match v.screen {
        Screen::Language => match code {
            KeyCode::Char('1') | KeyCode::Char('&') | KeyCode::Char('f') => {
                s.lang = Lang::Fr;
                v.screen = Screen::Notice;
            }
            KeyCode::Char('2') | KeyCode::Char('é') | KeyCode::Char('e') => {
                s.lang = Lang::En;
                v.screen = Screen::Notice;
            }
            c if is_quit(c) => return Some(Exit::Quit),
            _ => {}
        },
        Screen::Notice => match code {
            c if is_next(c) => v.screen = Screen::Title,
            c if is_quit(c) => return Some(Exit::Quit),
            _ => {}
        },
        Screen::Title => match code {
            c if is_next(c) => {
                s.intro_done = true;
                v.screen = Screen::Game;
            }
            c if is_quit(c) => return Some(Exit::Quit),
            _ => {}
        },
        Screen::Game => return game_key(s, v, code),
        Screen::Loop(None) => {
            if let KeyCode::Char(c) = code {
                if let Some(d) = digit(c) {
                    let d = d as usize;
                    if (1..=4).contains(&d) {
                        let i = d - 1;
                        if !s.tm.tried.contains(&(i as u8)) {
                            s.tm.tried.push(i as u8);
                        }
                        v.screen = Screen::Loop(Some(i));
                    } else if d == 5 && stay_available(s) {
                        v.screen = Screen::Stay(0);
                    }
                }
            }
            if is_quit(code) {
                return Some(Exit::Quit);
            }
        }
        Screen::Loop(Some(_)) => {
            if is_next(code) {
                s.tm.loops += 1;
                v.screen = Screen::Loop(None);
            } else if is_quit(code) {
                return Some(Exit::Quit);
            }
        }
        Screen::Stay(page) => {
            if is_next(code) {
                if page + 1 < time::STAY.len() {
                    v.screen = Screen::Stay(page + 1);
                } else {
                    // Le ressort cède. On sauvegarde l'acte IV avant de « planter ».
                    after::enter4(s);
                    s.after.interlude_done = false;
                    return Some(Exit::Crash);
                }
            }
        }
        Screen::Interlude(tries) => match code {
            KeyCode::Char('r') => v.screen = Screen::Interlude(tries + 1),
            c if is_next(c) && tries >= 3 => v.screen = Screen::InterludeEnd,
            c if is_quit(c) => return Some(Exit::Quit),
            _ => {}
        },
        Screen::InterludeEnd => {
            if is_next(code) {
                s.after.interlude_done = true;
                v.screen = Screen::Game;
            } else if is_quit(code) {
                return Some(Exit::Quit);
            }
        }
        Screen::Ending(page) => {
            if is_next(code) {
                let n = after::ending_pages(s).len();
                if page + 1 < n {
                    v.screen = Screen::Ending(page + 1);
                } else {
                    s.after.finished = true;
                    s.after.ended_at = Some(s.time);
                    let _ = save::store(s);
                    v.screen = Screen::Finished;
                }
            }
        }
        Screen::Finished => {
            if is_quit(code) || code == KeyCode::Enter {
                return Some(Exit::Quit);
            }
        }
    }
    None
}

/// « Rester auprès d'elle » n'apparaît qu'après deux tentatives.
pub fn stay_available(s: &State) -> bool {
    s.tm.loops >= 2
}

fn game_key(s: &mut State, v: &mut View, code: KeyCode) -> Option<Exit> {
    if is_quit(code) {
        return Some(Exit::Quit);
    }
    // Défilement du journal, à tous les actes.
    let max = s.log.len().saturating_sub(1);
    match code {
        KeyCode::PageUp => {
            v.scroll = (v.scroll + 5).min(max);
            return None;
        }
        KeyCode::PageDown => {
            v.scroll = v.scroll.saturating_sub(5);
            return None;
        }
        // Comme vim : J descend (vers le passé), K remonte (vers le présent).
        // Majuscules, car `k` minuscule est déjà une action.
        KeyCode::Char('J') => {
            v.scroll = (v.scroll + 1).min(max);
            return None;
        }
        KeyCode::Char('K') => {
            v.scroll = v.scroll.saturating_sub(1);
            return None;
        }
        KeyCode::Home => {
            v.scroll = max;
            return None;
        }
        KeyCode::End => {
            v.scroll = 0;
            return None;
        }
        _ => {}
    }
    if overlay_pending(s) {
        if code == KeyCode::Enter {
            s.act_seen = s.act;
            v.tab = if s.act == 2 { 1 } else { 2 };
        }
        return None;
    }
    match s.act {
        4 => {
            after::on_key(s);
            if let KeyCode::Char(c) = code {
                match c {
                    'd' => after::sleep(s),
                    'n' => after::eat(s),
                    'o' => after::shutters(s),
                    'l' => after::let_go(s),
                    'e' => after::listen(s),
                    't' => after::answer(s),
                    'b' => after::reconnect(s),
                    'k' => after::open_box(s),
                    'w' => after::relapse(s),
                    's' => after::open_door(s),
                    _ => {}
                }
            }
            None
        }
        5 => {
            if code == KeyCode::Char(' ') {
                if after::last_gear_ready(s) {
                    v.screen = Screen::Ending(0);
                } else {
                    after::dismantle(s);
                }
            }
            None
        }
        _ => {
            economy_key(s, v, code);
            None
        }
    }
}

fn economy_key(s: &mut State, v: &mut View, code: KeyCode) {
    let tabs = ui::tabs_available(s);
    match code {
        KeyCode::Tab | KeyCode::Right => {
            if tabs > 1 {
                v.tab = (v.tab + 1) % tabs;
            }
        }
        KeyCode::BackTab | KeyCode::Left => {
            if tabs > 1 {
                v.tab = (v.tab + tabs - 1) % tabs;
            }
        }
        KeyCode::Char(' ') => sim::craft(s),
        KeyCode::Char('a') => {
            sim::buy_metal(s);
        }
        KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Up => sim::price_up(s),
        KeyCode::Char('-') | KeyCode::Down => sim::price_down(s),
        KeyCode::Char('u') => sim::buy_automate(s),
        KeyCode::Char('p') => sim::buy_press(s),
        KeyCode::Char('m') => {
            if s.total >= 60.0 || s.marketing > 0 {
                sim::buy_marketing(s)
            }
        }
        KeyCode::Char('w') => sim::wind(s),
        KeyCode::Char('c') => sim::add_proc(s),
        KeyCode::Char('r') => sim::add_mem(s),
        KeyCode::Char('t') => sim::signal_phone(s),
        // Acte II
        KeyCode::Char('s') => city::sync_next(s),
        KeyCode::Char('k') => city::price_war(s),
        KeyCode::Char('n') => city::negotiate(s),
        KeyCode::Char('<') | KeyCode::Char(',') | KeyCode::Char('(') | KeyCode::Char('[') => {
            if s.act >= 2 {
                city::reserve_down(s)
            }
        }
        KeyCode::Char('>') | KeyCode::Char('.') | KeyCode::Char(')') | KeyCode::Char(']') => {
            if s.act >= 2 {
                city::reserve_up(s)
            }
        }
        KeyCode::Char(c) => {
            if let Some(d) = digit(c) {
                match d {
                    1..=6 => sim::start_project(s, (d - 1) as usize),
                    7..=9 => time::buy_gen(s, (d - 7) as usize),
                    0 => time::buy_gen(s, 3),
                    _ => {}
                }
            }
        }
        _ => {}
    }
}
