# wpm

[![CI](https://github.com/kevin-klemm/wpm/actions/workflows/ci.yml/badge.svg)](https://github.com/kevin-klemm/wpm/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

A minimal typing test for the terminal, in the spirit of
[monkeytype](https://monkeytype.com). Formerly `webtype`, a browser app; this
is a Rust port of the same engine. It scores by the same rules, so the numbers
match.

- **Modes:** time (15/30/60/120 s), words (10/25/50/100), quote
  (short/medium/long/all) and zen (untimed free typing).
- **Modifiers:** punctuation, numbers, and a 200- or 1000-word English list.
- **Live feedback:** per-letter colouring, underlined mistakes, the terminal
  cursor as the caret, a countdown or word counter, and running speed.
- **Results:** wpm, accuracy, raw wpm, consistency, a character breakdown and
  a per-second speed chart, plus a personal best for each configuration.
- One static binary with the word lists and quotes compiled in. No network,
  no telemetry.

![A test in progress](assets/test.svg)

![The results of a test](assets/results.svg)

## Install

Requires the Rust toolchain ([rustup](https://rustup.rs)), 1.88 or later.

```sh
cargo install --path .       # install `wpm` onto your PATH
cargo run --release          # or run in place
```

Prebuilt binaries for Linux (x86_64) and macOS (arm64) are attached to each
[GitHub release](https://github.com/kevin-klemm/wpm/releases).

## Usage

```sh
wpm                  # the last configuration you used (default: time 30)
wpm -t 60            # 60-second test
wpm -w 50 -p         # 50 words with punctuation
wpm -q long          # a long quote (-q alone picks any length)
wpm -z               # zen: free typing, Esc to finish
wpm -l english1k -n  # 1000-word list, with numbers
wpm --stats          # print personal bests and exit
```

Options set up the first test; the keys below change settings from there.
Settings and personal bests are saved in `$XDG_CONFIG_HOME/wpm` (normally
`~/.config/wpm`).

## Keys

| Key                                | Does                                  |
| ---------------------------------- | ------------------------------------- |
| any character                      | starts the test                       |
| `space`                            | next word                             |
| `backspace`                        | delete a character                    |
| `ctrl`/`alt` + `backspace`, `^w`   | delete a word                         |
| `tab`                              | new test (also from the results)      |
| `esc`                              | finish a zen session; otherwise a new test |
| `←` `→`                            | change mode                           |
| `↑` `↓`                            | change duration / word count / quote length |
| `^p` `^n` `^l`                     | toggle punctuation, numbers, word list |
| `^b`                               | personal bests                        |
| `^c` / `^q`                        | quit                                  |

On the results screen: `enter` for the next test, `r` to repeat the same
text, `b` for personal bests, `q` or `esc` to quit.

### Personal bests

`^b` (or `b` on the results screen) opens a table of your best result for
every configuration, with the current one highlighted. `↑` `↓` (or `j` `k`,
`PgUp` `PgDn`, `Home` `End`) scroll, `esc`, `b`, `q` or `enter` go back to
where you were, and `tab` starts a new test. `wpm --stats` prints the same
table without starting the app.

Settings only change between tests, so a stray arrow key can't throw a test
away. You can only backspace into a previous word if it contains a mistake,
as in most typing tests. The controls hide while you type.

## How the numbers are worked out

- **wpm**: the characters of _correctly typed words_, plus the space after
  each, divided by five, per minute. A word with a mistake left in it
  contributes nothing.
- **raw**: the same, but counting everything typed, mistakes included.
- **accuracy**: correct keystrokes over total keystrokes. It counts what you
  _pressed_, so fixing a typo does not erase it. Backspace is not a keystroke.
- **consistency**: 100 minus the coefficient of variation of the per-second
  raw speed. Even typing scores high; bursts and stalls score low.
- **characters**: `correct / incorrect / extra / missed`. _Extra_ is typed past
  the end of a word, _missed_ is skipped by pressing space early.

A timed test's duration is capped at its limit, however late the final frame
arrives. Tests under one second, and zen sessions, don't count towards
personal bests. Personal bests are kept per configuration label, such as
`time 30` or `words 50 punctuation`. Live speed appears after the first
second, when it starts to mean something.

## Architecture

```
src/
  core/              pure logic, no terminal or filesystem: everything that decides a score
    typing_test.rs   the state machine: keystrokes in, typed text and stats out
    rules.rs         what makes each mode different, expressed as data
    scoring.rs       pure functions: credited characters, breakdown, wpm, consistency
    sampler.rs       per-second speed samples for the chart and consistency
    bests.rs         personal bests and the rules for which results count
    factory.rs       builds a test (rules + text source) from settings
    settings.rs      settings type, defaults, validation, labels and setting changes
    ports.rs         the interfaces the app depends on: tests, settings, bests
    text/            word generation, punctuation/numbers, quotes, text sources
    clock.rs         Clock and WallClock traits: system, manual and fixed clocks
    random.rs        Random trait: mulberry32, identical to webtype's seeded generator
  storage/           KeyValueStore (file and memory) and the JSON settings/bests stores
  app/               session controller: commands in, screens and results out
    screen.rs        which screen is showing, each carrying only its own data
    records.rs       connects finished tests to the bests rules, storage and calendar
  input/             one KeyMap per screen: its key bindings and the hints for them
  ui/                ratatui views: words, status, settings bar, results, chart, bests
    svg.rs           renders a buffer as SVG, for the screenshots above
  runtime.rs         the event loop, over any EventSource, CaretControl and backend
  content.rs         the bundled word lists and quotes (from data/)
  cli.rs             command-line options
  main.rs            composition root: the only place concrete pieces meet
```

The design follows SOLID:

- **Single responsibility.** Each piece has one reason to change: the
  engine (`TypingTest`) knows nothing of screens, the controller (`App`)
  nothing of keys or terminals, the key maps nothing of drawing, and storage
  only how bests and settings are written down. The rules for personal bests
  live in `core::bests`, apart from where they are saved.
- **Open/closed.** The engine never branches on a mode's name. Modes differ
  only by their `ModeRules` (time limit, whether the text ends the test, free
  typing) and their `TextSource` (endless random words, a fixed number, a
  quote, nothing), so adding a mode means adding rules and a source, not
  editing the engine. A new screen is a `Screen` variant and a `KeyMap`.
- **Liskov substitution.** Every trait has a real implementation and a test
  one that behaves the same way: `SystemClock`/`ManualClock`,
  `FileStore`/`MemoryStore`, `TerminalEvents`/`ScriptedEvents`.
- **Interface segregation.** The ports are small: `TestProvider` builds tests,
  `SettingsStore` and `BestsRepository` load and save one thing each, and a
  `KeyMap` only maps keys and lists hints.
- **Dependency inversion.** `App` depends on the traits in `core::ports`,
  handed to it in a `Services` struct, not on the factory or the JSON files.
  `runtime::run` takes its input, caret and backend as parameters. `main.rs`
  is the only file that picks concrete types.

The screen is an enum whose variants carry their own data
(`Screen::Result(ResultModel)`, `Screen::Bests { view, back }`), so a results
screen without a result, or a bests table with nowhere to go back to, cannot
be represented. The footer hints come from the same `KeyMap` that handles the
keys, and a test checks that every hinted key is bound.

The words view lays out a window of words and drops the top line when the
caret reaches the third, so the active line stays put.

## Development

```sh
cargo test                                 # unit and integration tests
cargo fmt --all --check                    # formatting
cargo clippy --all-targets -- -D warnings  # lints
cargo llvm-cov --summary-only              # coverage (cargo install cargo-llvm-cov)
cargo run --example screenshot             # regenerate assets/*.svg
```

- **Unit tests** sit beside the code they cover: the engine, scoring, text
  generation, the bests rules, storage, the controller (against in-memory
  fakes of its ports), every key map, every view (rendered into a ratatui
  test buffer) and the event loop (driven by a scripted event source on a
  manual clock).
- **Integration tests**: `tests/app.rs` drives whole sessions through the
  controller and the UI with a manual clock and an in-memory store, and
  `tests/cli.rs` runs the `wpm` binary against a temporary config directory.
- The screenshots are rendered from the real UI by a scripted typist, so they
  never drift from what the app draws.

## CI and releases

- `.github/workflows/ci.yml` runs on every push and pull request: formatting,
  clippy and docs (`lint`), build and tests on Linux and macOS (`test`), a
  check against the minimum supported Rust version in `Cargo.toml` (`msrv`),
  and line coverage with a 95% floor (`coverage`).
- `.github/workflows/release.yml` runs on a `v*` tag: it tests, builds
  release binaries for Linux x86_64 and macOS arm64, and publishes them as
  `.tar.gz` archives with SHA-256 checksums on a GitHub release.

```sh
git tag v0.1.0 && git push origin v0.1.0
```

Dependabot keeps the crates and actions current.

## Content

The word lists are plain English frequency data, and the quotes are
original text. To use your own quotes, replace `data/quotes.json` (an array
of `{ "text", "source" }`) and rebuild.

## License

[MIT](LICENSE) © 2026 Kevin Klemm
