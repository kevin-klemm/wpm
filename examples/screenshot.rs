//! Renders the README screenshots from the real UI: a test in progress and
//! a results screen, typed by a scripted typist on a manual clock so every
//! run produces the same images.
//!
//! ```sh
//! cargo run --example screenshot   # writes assets/test.svg and assets/results.svg
//! ```

use std::fs;
use std::path::Path;
use std::rc::Rc;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use wpm::app::{App, Command, Phase, Services};
use wpm::content::BundledContent;
use wpm::core::clock::ManualClock;
use wpm::core::factory::TestFactory;
use wpm::core::random::{Mulberry32, Random};
use wpm::core::settings::{Mode, TestSettings};
use wpm::storage::json_bests::JsonBestsRepository;
use wpm::storage::json_settings::JsonSettingsStore;
use wpm::storage::store::MemoryStore;
use wpm::ui::Ui;
use wpm::ui::svg::to_svg;

const WIDTH: u16 = 82;
const HEIGHT: u16 = 20;
/// 2026-12-06, so the bests table shows a plausible date.
const EPOCH_MS: f64 = 1_796_515_200_000.0;

fn main() -> std::io::Result<()> {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    fs::create_dir_all(&out)?;

    let mut typist = Typist::new(TestSettings {
        mode: Mode::Time,
        seconds: 30,
        ..TestSettings::default()
    });
    typist.type_words(11);
    typist.app.dispatch(Command::Type('w')); // a slip in the current word
    typist.app.dispatch(Command::Type('h'));
    fs::write(out.join("test.svg"), typist.render())?;

    let mut typist = Typist::new(TestSettings {
        mode: Mode::Words,
        word_count: 25,
        punctuation: true,
        ..TestSettings::default()
    });
    while typist.app.phase() == Phase::Test {
        typist.type_words(1);
    }
    fs::write(out.join("results.svg"), typist.render())?;

    println!("wrote {}", out.display());
    Ok(())
}

/// A steady typist at about 90 wpm who makes the odd mistake.
struct Typist {
    app: App,
    clock: ManualClock,
    rng: Mulberry32,
    ui: Ui,
}

impl Typist {
    fn new(settings: TestSettings) -> Self {
        let clock = ManualClock::new();
        clock.advance(EPOCH_MS);
        let store = Rc::new(MemoryStore::new());
        let services = Services {
            tests: Box::new(TestFactory::new(
                Box::new(BundledContent::new()),
                Box::new(Mulberry32::new(2026)),
                Rc::new(clock.clone()),
            )),
            settings: Box::new(JsonSettingsStore::new(store.clone())),
            bests: Box::new(JsonBestsRepository::new(store)),
            wall_clock: Box::new(clock.clone()),
        };
        Self {
            app: App::new(services, settings),
            clock,
            rng: Mulberry32::new(7),
            ui: Ui::new(),
        }
    }

    /// Types the next `count` words and the spaces after them.
    fn type_words(&mut self, count: usize) {
        for _ in 0..count {
            if self.app.phase() != Phase::Test {
                return;
            }
            let test = self.app.test();
            let word = test.words()[test.index()].target_string();
            let last = test.index() + 1 == test.words().len();
            for c in word.chars() {
                // One keystroke in 25 is a typo, noticed and fixed.
                if self.rng.next_f64() < 0.04 {
                    self.key(Command::Type('x'));
                    self.key(Command::Backspace);
                }
                self.key(Command::Type(c));
            }
            if !last {
                self.key(Command::Type(' '));
            }
        }
    }

    /// Presses a key after a human-looking pause: 90 wpm is 133 ms a key.
    fn key(&mut self, command: Command) {
        self.clock.advance(90.0 + self.rng.next_f64() * 90.0);
        self.app.tick();
        self.app.dispatch(command);
    }

    fn render(&mut self) -> String {
        let mut buffer = Buffer::empty(Rect::new(0, 0, WIDTH, HEIGHT));
        let caret = self.ui.render(&self.app, buffer.area, &mut buffer);
        to_svg(&buffer, caret)
    }
}
