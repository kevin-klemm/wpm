//! The event loop: draws the app, waits for input and feeds it in.
//!
//! The loop knows nothing about the real terminal. It reads input from an
//! [`EventSource`] and sets the caret shape through a [`CaretControl`], so
//! it runs the same over crossterm in production and over a scripted source
//! and ratatui's `TestBackend` in tests.

use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{self, Event};
use ratatui::crossterm::execute;

use crate::app::App;
use crate::core::clock::ManualClock;
use crate::input::command_for_key;
use crate::ui::Ui;

/// How often the screen refreshes while a test runs, for a smooth counter.
pub const FRAME: Duration = Duration::from_millis(33);
/// How long to wait for input when nothing is moving.
pub const IDLE: Duration = Duration::from_millis(500);

/// Where input comes from.
pub trait EventSource {
    /// The next event, waiting at most `timeout` for one. `None` means the
    /// wait ran out.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Event>>;
}

/// The terminal's input, read through crossterm.
#[derive(Debug, Default)]
pub struct TerminalEvents;

impl EventSource for TerminalEvents {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        if event::poll(timeout)? {
            event::read().map(Some)
        } else {
            Ok(None)
        }
    }
}

/// One step of a [`ScriptedEvents`] script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Delivers an event.
    Input(Event),
    /// Lets one wait run out, moving the clock on by its timeout.
    Wait,
}

/// Input from a script, for driving the loop in tests. Waiting moves a
/// [`ManualClock`] on, so timed tests can expire without real time passing.
/// Running out of script is an error, which ends the loop.
#[derive(Debug)]
pub struct ScriptedEvents {
    steps: VecDeque<Step>,
    clock: ManualClock,
}

impl ScriptedEvents {
    pub fn new(steps: impl IntoIterator<Item = Step>, clock: ManualClock) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
        }
    }
}

impl EventSource for ScriptedEvents {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        match self.steps.front() {
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the event script ran out",
            )),
            // A zero timeout only checks what is queued; it is not a wait.
            Some(Step::Wait) if timeout.is_zero() => Ok(None),
            Some(Step::Wait) => {
                self.steps.pop_front();
                self.clock.advance(timeout.as_secs_f64() * 1000.0);
                Ok(None)
            }
            Some(Step::Input(_)) => match self.steps.pop_front() {
                Some(Step::Input(event)) => Ok(Some(event)),
                _ => unreachable!("the front step was input"),
            },
        }
    }
}

/// The caret's shape, which shows whether a test is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaretStyle {
    /// Blinking, while waiting for the first keystroke.
    Idle,
    /// Steady, while typing.
    Typing,
}

/// Changes the shape of the terminal cursor.
pub trait CaretControl {
    fn set(&mut self, style: CaretStyle) -> io::Result<()>;
}

/// Sets the real terminal cursor: a blinking bar idle, a steady bar typing.
#[derive(Debug, Default)]
pub struct TerminalCaret;

impl CaretControl for TerminalCaret {
    fn set(&mut self, style: CaretStyle) -> io::Result<()> {
        let shape = match style {
            CaretStyle::Idle => SetCursorStyle::BlinkingBar,
            CaretStyle::Typing => SetCursorStyle::SteadyBar,
        };
        execute!(io::stdout(), shape)
    }
}

/// Runs `app` until it quits, drawing to `terminal`.
///
/// Each turn ticks the app, draws, then waits for input: one frame while a
/// test is running, longer while idle. Everything already queued is applied
/// before the next draw, so fast typing never waits on the screen.
pub fn run<B>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    events: &mut dyn EventSource,
    caret: &mut dyn CaretControl,
) -> io::Result<()>
where
    B: Backend,
    B::Error: Send + Sync + 'static,
{
    let mut ui = Ui::new();
    let mut shown: Option<CaretStyle> = None;
    loop {
        app.tick();
        if app.should_quit() {
            return Ok(());
        }
        terminal
            .draw(|frame| ui.draw(frame, app))
            .map_err(io::Error::other)?;

        let style = if app.is_running() {
            CaretStyle::Typing
        } else {
            CaretStyle::Idle
        };
        if shown != Some(style) {
            caret.set(style)?;
            shown = Some(style);
        }

        let timeout = if app.is_running() { FRAME } else { IDLE };
        let mut next = events.next(timeout)?;
        while let Some(event) = next {
            handle(&event, app);
            if app.should_quit() {
                return Ok(());
            }
            next = events.next(Duration::ZERO)?;
        }
    }
}

/// Applies one input event. Only key presses do anything; the terminal is
/// redrawn at its new size on the next turn anyway.
fn handle(event: &Event, app: &mut App) {
    if let Event::Key(key) = event
        && let Some(command) = command_for_key(*key, app.phase())
    {
        app.dispatch(command);
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::*;
    use crate::app::{Phase, Services};
    use crate::core::factory::{ContentProvider, TestFactory};
    use crate::core::random::Mulberry32;
    use crate::core::settings::{Language, Mode, TestSettings};
    use crate::core::text::quotes::Quote;
    use crate::storage::json_bests::JsonBestsRepository;
    use crate::storage::json_settings::JsonSettingsStore;
    use crate::storage::store::MemoryStore;

    struct OneWord;

    impl ContentProvider for OneWord {
        fn words(&self, _: Language) -> Rc<[String]> {
            Rc::from(vec!["go".to_owned()])
        }

        fn quotes(&self) -> &[Quote] {
            &[]
        }
    }

    #[derive(Default)]
    struct RecordingCaret(Vec<CaretStyle>);

    impl CaretControl for RecordingCaret {
        fn set(&mut self, style: CaretStyle) -> io::Result<()> {
            self.0.push(style);
            Ok(())
        }
    }

    fn app(settings: TestSettings, clock: &ManualClock) -> App {
        let store = Rc::new(MemoryStore::new());
        App::new(
            Services {
                tests: Box::new(TestFactory::new(
                    Box::new(OneWord),
                    Box::new(Mulberry32::new(1)),
                    Rc::new(clock.clone()),
                )),
                settings: Box::new(JsonSettingsStore::new(store.clone())),
                bests: Box::new(JsonBestsRepository::new(store)),
                wall_clock: Box::new(clock.clone()),
            },
            settings,
        )
    }

    fn words(count: u32) -> TestSettings {
        TestSettings {
            mode: Mode::Words,
            word_count: count,
            ..TestSettings::default()
        }
    }

    fn key(code: KeyCode) -> Step {
        Step::Input(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }

    fn ctrl_c() -> Step {
        Step::Input(Event::Key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        )))
    }

    fn typed(text: &str) -> impl Iterator<Item = Step> + '_ {
        text.chars().map(|c| key(KeyCode::Char(c)))
    }

    /// Runs a script to completion, returning the app, the screen and the
    /// caret changes.
    fn run_script(
        settings: TestSettings,
        script: impl Fn(&ManualClock) -> Vec<Step>,
    ) -> (io::Result<()>, App, Terminal<TestBackend>, Vec<CaretStyle>) {
        let clock = ManualClock::new();
        let mut app = app(settings, &clock);
        let mut events = ScriptedEvents::new(script(&clock), clock);
        let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
        let mut caret = RecordingCaret::default();
        let outcome = run(&mut terminal, &mut app, &mut events, &mut caret);
        (outcome, app, terminal, caret.0)
    }

    fn screen_text(terminal: &Terminal<TestBackend>) -> String {
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(usize::from(buffer.area.width))
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn quits_on_ctrl_c_and_draws_the_test() {
        let (outcome, app, terminal, caret) = run_script(words(1), |_| vec![ctrl_c()]);
        assert!(outcome.is_ok());
        assert!(app.should_quit());
        assert!(screen_text(&terminal).contains("go"));
        assert_eq!(caret, [CaretStyle::Idle]);
    }

    #[test]
    fn typing_a_test_shows_the_results() {
        let (outcome, app, terminal, caret) = run_script(words(2), |_| {
            let mut steps: Vec<Step> = typed("go").collect();
            steps.push(Step::Wait);
            steps.extend(typed(" go"));
            steps.push(Step::Wait);
            steps.push(ctrl_c());
            steps
        });
        assert!(outcome.is_ok());
        assert_eq!(app.phase(), Phase::Result);
        assert!(screen_text(&terminal).contains("wpm"));
        assert_eq!(
            caret,
            [CaretStyle::Idle, CaretStyle::Typing, CaretStyle::Idle]
        );
    }

    #[test]
    fn a_timed_test_expires_while_waiting() {
        let settings = TestSettings {
            mode: Mode::Time,
            seconds: 15,
            ..TestSettings::default()
        };
        let (outcome, app, _, _) = run_script(settings, |_| {
            let mut steps: Vec<Step> = typed("g").collect();
            // Each wait while running lasts one frame.
            let frames = 15_000 / FRAME.as_millis() as usize + 1;
            steps.extend(std::iter::repeat_n(Step::Wait, frames));
            steps.push(ctrl_c());
            steps
        });
        assert!(outcome.is_ok());
        assert_eq!(app.phase(), Phase::Result);
        assert!(app.test().elapsed_ms() >= 15_000.0);
    }

    #[test]
    fn ignores_events_other_than_keys() {
        let (outcome, app, _, _) = run_script(words(1), |_| {
            vec![
                Step::Input(Event::Resize(80, 24)),
                Step::Input(Event::FocusLost),
                ctrl_c(),
            ]
        });
        assert!(outcome.is_ok());
        assert!(!app.test().is_started());
    }

    #[test]
    fn running_out_of_input_is_an_error() {
        let (outcome, app, _, _) = run_script(words(1), |_| vec![Step::Wait]);
        assert_eq!(outcome.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        assert!(!app.should_quit());
    }

    #[test]
    fn scripted_waits_advance_the_clock_by_the_timeout() {
        let clock = ManualClock::new();
        let mut events = ScriptedEvents::new([Step::Wait, key(KeyCode::Tab)], clock.clone());
        assert_eq!(events.next(Duration::ZERO).unwrap(), None);
        assert_eq!(crate::core::clock::Clock::now_ms(&clock), 0.0);
        assert_eq!(events.next(IDLE).unwrap(), None);
        assert_eq!(crate::core::clock::Clock::now_ms(&clock), 500.0);
        assert!(matches!(events.next(IDLE).unwrap(), Some(Event::Key(_))));
        assert!(events.next(IDLE).is_err());
    }
}
