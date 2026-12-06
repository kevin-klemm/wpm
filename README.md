# wpm

[![CI](https://github.com/kevin-klemm/wpm/actions/workflows/ci.yml/badge.svg)](https://github.com/kevin-klemm/wpm/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

A minimal typing test for the terminal. Type the words, get your speed.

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

## Development

```sh
cargo test                                 # unit and integration tests
cargo clippy --all-targets -- -D warnings  # lints
cargo llvm-cov --summary-only              # coverage
cargo run --example screenshot             # regenerate assets/*.svg
```

CI runs formatting, clippy, tests on Linux and macOS, an MSRV check and a
coverage gate on every pull request. Pushing a `v*` tag publishes release
binaries for Linux x86_64 and macOS arm64.

## Content

The word lists are plain English frequency data, and the quotes are
original text. To use your own quotes, replace `data/quotes.json` (an array
of `{ "text", "source" }`) and rebuild.

## License

[MIT](LICENSE) © 2026 Kevin Klemm
