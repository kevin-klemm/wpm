//! Composition root: the only place the real terminal, clock, random source
//! and filesystem meet the rest of the program.

use std::io::{self, Write};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;

use clap::Parser;
use jiff::tz::TimeZone;
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::{execute, terminal};

use wpm::app::App;
use wpm::cli::Cli;
use wpm::content::BundledContent;
use wpm::core::clock::SystemClock;
use wpm::core::factory::TestFactory;
use wpm::core::random::Mulberry32;
use wpm::input::command_for_key;
use wpm::storage::personal_bests::PersonalBestStore;
use wpm::storage::settings_repository::SettingsRepository;
use wpm::storage::store::{FileStore, KeyValueStore, MemoryStore};
use wpm::ui::Ui;
use wpm::ui::format::bests_table;

/// How often the screen refreshes while a test runs, for a smooth counter.
const FRAME: Duration = Duration::from_millis(33);
/// How long to wait for input when nothing is moving.
const IDLE: Duration = Duration::from_millis(500);

fn main() -> ExitCode {
    let cli = Cli::parse();
    let store = open_store();

    if cli.stats {
        let bests = PersonalBestStore::new(store).all();
        print!("{}", bests_table(&bests, &TimeZone::system()));
        return ExitCode::SUCCESS;
    }

    let repo = SettingsRepository::new(Rc::clone(&store));
    let settings = cli.apply(repo.load());
    let factory = TestFactory::new(
        Box::new(BundledContent::new()),
        Box::new(Mulberry32::from_entropy()),
        Rc::new(SystemClock::new()),
    );
    let app = App::new(factory, repo, PersonalBestStore::new(store), settings);

    let mut terminal = ratatui::init();
    let enhanced = enable_key_disambiguation();
    let outcome = run(&mut terminal, app);
    restore(enhanced);

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("wpm: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Settings and bests live in the config directory; without one they last
/// only for this session.
fn open_store() -> Rc<dyn KeyValueStore> {
    match FileStore::default_dir() {
        Some(dir) => Rc::new(FileStore::new(dir)),
        None => Rc::new(MemoryStore::new()),
    }
}

/// Asks the terminal to report Esc and modified keys unambiguously, where it
/// supports the kitty keyboard protocol. Returns whether it was turned on.
fn enable_key_disambiguation() -> bool {
    let supported = terminal::supports_keyboard_enhancement().unwrap_or(false);
    supported
        && execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )
        .is_ok()
}

fn restore(enhanced: bool) {
    let mut out = io::stdout();
    if enhanced {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    let _ = execute!(out, SetCursorStyle::DefaultUserShape);
    let _ = out.flush();
    ratatui::restore();
}

fn run(terminal: &mut DefaultTerminal, mut app: App) -> io::Result<()> {
    let mut ui = Ui::new();
    let mut cursor: Option<SetCursorStyle> = None;
    loop {
        app.tick();
        if app.should_quit() {
            return Ok(());
        }
        terminal.draw(|frame| ui.draw(frame, &app))?;
        update_cursor(&mut cursor, &app)?;

        let timeout = if app.is_running() { FRAME } else { IDLE };
        if event::poll(timeout)? {
            handle(event::read()?, &mut app);
            // Apply everything already queued before drawing again, so fast
            // typing never waits on the screen.
            while event::poll(Duration::ZERO)? {
                handle(event::read()?, &mut app);
            }
        }
    }
}

fn handle(event: Event, app: &mut App) {
    if let Event::Key(key) = event
        && let Some(command) = command_for_key(key, app.phase())
    {
        app.dispatch(command);
    }
}

/// A blinking bar while idle, a steady one while typing.
fn update_cursor(current: &mut Option<SetCursorStyle>, app: &App) -> io::Result<()> {
    let wanted = if app.is_running() {
        SetCursorStyle::SteadyBar
    } else {
        SetCursorStyle::BlinkingBar
    };
    if *current != Some(wanted) {
        execute!(io::stdout(), wanted)?;
        *current = Some(wanted);
    }
    Ok(())
}
