# webtype

A minimal typing test for the browser, in the spirit of
[monkeytype](https://monkeytype.com). It is the web sibling of `termtype` and
scores tests by the same rules, so the two report the same numbers for the
same typing.

- **Modes:** time (15/30/60/120 s), words (10/25/50/100), quote
  (short/medium/long/all) and zen (untimed free typing).
- **Modifiers:** punctuation, numbers, and a 200- or 1000-word English list.
- **Live feedback:** per-letter colouring, underlined mistakes, a smooth caret,
  countdown or word counter, and running speed.
- **Results:** wpm, accuracy, raw wpm, consistency, a character breakdown and a
  per-second speed chart, plus a personal best for each configuration.
- Static site, no backend, no tracking. Settings and personal bests stay in
  the browser's `localStorage`.

## Getting started

Requires Node 22 or later (`.nvmrc` pins 24).

```bash
npm install
npm run dev        # http://localhost:5173
```

| Script                  | Does                                              |
| ----------------------- | ------------------------------------------------- |
| `npm run dev`           | Vite dev server with hot reload                   |
| `npm run build`         | Type-check, then build the static site to `dist/` |
| `npm run preview`       | Serve the production build                        |
| `npm test`              | Unit tests (Vitest + jsdom)                       |
| `npm run test:coverage` | Unit tests with a coverage report and thresholds  |
| `npm run test:e2e`      | Browser tests (Playwright, builds the site first) |
| `npm run lint`          | ESLint with the strict type-checked rule set      |
| `npm run format`        | Prettier                                          |
| `npm run check`         | Format check, lint, typecheck and coverage, as CI |

Before the first `test:e2e`, run `npx playwright install chromium`.

## Keys

| Key                              | Does                                    |
| -------------------------------- | --------------------------------------- |
| any character                    | starts the test                         |
| `space`                          | next word                               |
| `backspace`                      | delete a character                      |
| `ctrl`/`alt`/`cmd` + `backspace` | delete a word                           |
| `tab`                            | new test (also from the results screen) |
| `esc`                            | end a zen session; otherwise a new test |

You can only backspace into a previous word if it contains a mistake, as in
most typing tests. The controls fade while you type; moving the mouse brings
them back. Input comes from a physical keyboard: on-screen mobile keyboards
are not supported.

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
`time 30` or `words 50 punctuation`.

## Architecture

```
src/
  core/            pure logic, no DOM: everything that decides a score
    typingTest.ts  the state machine: keystrokes in, typed text and stats out
    rules.ts       what makes each mode different, expressed as data
    scoring.ts     pure functions: credited characters, breakdown, wpm, consistency
    sampler.ts     per-second speed samples for the chart and consistency
    factory.ts     builds a test (rules + text source) from settings
    settings.ts    settings type, defaults, validation and labels
    text/          word generation, punctuation/numbers, quotes, text sources
  storage/         KeyValueStore abstraction, settings and personal bests
  ui/              DOM views and the App controller that wires them together
  content.ts       the bundled word lists and quotes
  main.ts          composition root: the only place concrete pieces meet
```

The engine never branches on a mode's name. Modes differ only by their
`ModeRules` (time limit, whether the text ends the test, free typing) and by
their `TextSource` (endless random words, a fixed number, a quote, nothing).
Adding a mode means adding rules and a source, not editing the engine.

Everything with a side effect sits behind an interface and is injected: the
`Clock`, the `Random` generator, the `KeyValueStore`, the `ContentProvider` and
the `Ticker` that drives the frame loop. That keeps the engine and the
controller testable with a manual clock, and `main.ts` is the only file that
touches `window`.

Each view owns one piece of the page. `WordsView` keeps only a window of words
in the DOM, updates a word only when its typed text changes, and drops the top
line when the caret reaches the third, so the active line stays put.

## Testing

- **Unit tests** (`tests/`) cover the engine, scoring, text generation,
  storage and every view, including the controller end to end on jsdom with a
  manual clock and ticker. Coverage thresholds are enforced in
  `vite.config.ts`.
- **End-to-end tests** (`e2e/`) run the production build in Chromium. They
  check what jsdom can't: real layout and line scrolling, a timed test
  expiring under Playwright's fake clock, and settings surviving a reload.

## CI and deployment

`.github/workflows/ci.yml` runs on every push and pull request:

1. **check**: format, lint, typecheck, unit tests with coverage
2. **e2e**: Playwright against the production build
3. **build**: builds `dist/` and uploads it as the Pages artifact
4. **deploy**: on pushes to `main` only, once the other three pass, publishes
   to GitHub Pages

To turn deployment on, set **Settings → Pages → Build and deployment → Source**
to **GitHub Actions** in the repository. The build uses relative asset paths,
so it works at any sub-path. Dependabot keeps npm packages and actions current.

## Content

The word lists are plain English frequency data, and the quotes are original
text, both shared with termtype. To use your own quotes, replace
`src/data/quotes.json` (an array of `{ "text", "source" }`).
