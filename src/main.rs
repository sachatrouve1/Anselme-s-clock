mod content;
mod i18n;
mod save;
mod sim;
mod state;
mod ui;

use i18n::Lang;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use state::State;
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Language,
    Notice,
    Title,
    Game,
}

const AUTOSAVE_EVERY: f64 = 30.0;

fn usage() -> ! {
    println!(
        "gagner-du-temps [--lang fr|en] [--reset]\n\n\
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
    if let Some(l) = lang_arg {
        state.lang = l;
    }
    let screen = if state.intro_done {
        Screen::Game
    } else if lang_arg.is_some() {
        Screen::Notice
    } else {
        Screen::Language
    };

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut state, screen);
    ratatui::restore();
    save::store(&state)?;
    result
}

fn run(terminal: &mut DefaultTerminal, s: &mut State, mut screen: Screen) -> std::io::Result<()> {
    let tick = Duration::from_secs_f64(sim::DT);
    let mut last_tick = Instant::now();
    let mut since_save = 0.0;
    let started = Instant::now();

    loop {
        let blink = (started.elapsed().as_millis() / 500) % 2 == 0;
        terminal.draw(|f| match screen {
            Screen::Language => ui::draw_lang_select(f),
            Screen::Notice => ui::draw_notice(f, s.lang),
            Screen::Title => ui::draw_title(f, s.lang),
            Screen::Game => ui::draw_game(f, s, blink),
        })?;

        let timeout = tick.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(());
                }
                if key.code == KeyCode::F(2) {
                    s.lang = s.lang.toggle();
                    continue;
                }
                match screen {
                    Screen::Language => match key.code {
                        KeyCode::Char('1') | KeyCode::Char('f') => {
                            s.lang = Lang::Fr;
                            screen = Screen::Notice;
                        }
                        KeyCode::Char('2') | KeyCode::Char('e') => {
                            s.lang = Lang::En;
                            screen = Screen::Notice;
                        }
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    },
                    Screen::Notice => match key.code {
                        KeyCode::Enter | KeyCode::Char(' ') => screen = Screen::Title,
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    },
                    Screen::Title => match key.code {
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            s.intro_done = true;
                            screen = Screen::Game;
                        }
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    },
                    Screen::Game => {
                        if handle_game_key(s, key.code) {
                            return Ok(());
                        }
                    }
                }
            }
        }

        // Simulation à pas fixe, avec rattrapage limité.
        if screen == Screen::Game && !(s.act >= 2 && !s.act_end_seen) {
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
            if since_save >= AUTOSAVE_EVERY {
                since_save = 0.0;
                let _ = save::store(s);
            }
        } else if last_tick.elapsed() >= tick {
            last_tick = Instant::now();
        }
    }
}

/// Retourne `true` pour quitter.
fn handle_game_key(s: &mut State, code: KeyCode) -> bool {
    if s.act >= 2 && !s.act_end_seen {
        match code {
            KeyCode::Enter => s.act_end_seen = true,
            KeyCode::Char('q') | KeyCode::Esc => return true,
            _ => {}
        }
        return false;
    }
    match code {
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
        KeyCode::Char('t') => sim::answer_phone(s),
        KeyCode::Char(c @ '1'..='6') => sim::start_project(s, (c as u8 - b'1') as usize),
        KeyCode::Char('q') | KeyCode::Esc => return true,
        _ => {}
    }
    false
}
