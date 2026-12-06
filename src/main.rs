//! Composition root: the only place the real terminal, clocks, random source
//! and filesystem meet the rest of the program.

use std::io::{self, Write};
use std::process::ExitCode;
use std::rc::Rc;

use clap::Parser;
use jiff::tz::TimeZone;
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::{execute, terminal};

use wpm::app::{App, Services};
use wpm::cli::Cli;
use wpm::content::BundledContent;
use wpm::core::clock::{SystemClock, SystemWallClock};
use wpm::core::factory::TestFactory;
use wpm::core::ports::{BestsRepository, SettingsStore};
use wpm::core::random::Mulberry32;
use wpm::runtime::{self, TerminalCaret, TerminalEvents};
use wpm::storage::json_bests::JsonBestsRepository;
use wpm::storage::json_settings::JsonSettingsStore;
use wpm::storage::store::{FileStore, KeyValueStore, MemoryStore};
use wpm::ui::format::bests_table;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let store = open_store();
    let bests = JsonBestsRepository::new(Rc::clone(&store));

    if cli.stats {
        print!("{}", bests_table(&bests.load(), &TimeZone::system()));
        return ExitCode::SUCCESS;
    }

    let settings_store = JsonSettingsStore::new(store);
    let settings = cli.apply(settings_store.load());
    let services = Services {
        tests: Box::new(TestFactory::new(
            Box::new(BundledContent::new()),
            Box::new(Mulberry32::from_entropy()),
            Rc::new(SystemClock::new()),
        )),
        settings: Box::new(settings_store),
        bests: Box::new(bests),
        wall_clock: Box::new(SystemWallClock),
    };
    let mut app = App::new(services, settings);

    let outcome = {
        let mut session = TerminalSession::start();
        runtime::run(
            &mut session.terminal,
            &mut app,
            &mut TerminalEvents,
            &mut TerminalCaret,
        )
    };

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

/// The terminal in full-screen mode. Dropping it puts the terminal back as
/// it was, however the session ends.
struct TerminalSession {
    terminal: DefaultTerminal,
    /// Whether the kitty keyboard protocol was turned on, and so must be
    /// turned off.
    enhanced: bool,
}

impl TerminalSession {
    fn start() -> Self {
        let terminal = ratatui::init();
        // Ask the terminal to report Esc and modified keys unambiguously,
        // where it supports the kitty keyboard protocol.
        let enhanced = terminal::supports_keyboard_enhancement().unwrap_or(false)
            && execute!(
                io::stdout(),
                PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
            )
            .is_ok();
        Self { terminal, enhanced }
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let mut out = io::stdout();
        if self.enhanced {
            let _ = execute!(out, PopKeyboardEnhancementFlags);
        }
        let _ = execute!(out, SetCursorStyle::DefaultUserShape);
        let _ = out.flush();
        ratatui::restore();
    }
}
