---
name: daily-maths
description: The daily job on supernoobie.com's learning page — what to improve, in what order, and the rules a lesson must satisfy before it ships. Use at the start of any session whose job is "today's work on the maths page", and before adding or editing anything in lessons/, web/src/learn.rs or web/static/learn.*.
---

# The daily job on the maths page

## What this is for

`supernoobie.com/learn` shows two lessons a day — one aimed at a child, one at
an adult — chosen by the date. The owner opens it in the morning, sometimes with
his kid. The standing instruction is: **spend about two hours a day on it, teach
something real, keep it free, commit every day.**

The point is teaching, not traffic. Judge every change by *would somebody
understand something afterwards that they did not before*, and nothing else.

## Read this before touching anything

| file | what lives there |
|---|---|
| `lessons/src/lib.rs` | the `Lesson` / `Round` / `Visual` types, and the hand-written JSON |
| `lessons/src/day.rs` | date → lesson, deterministically. No RNG anywhere |
| `lessons/src/kid.rs` | the kid pool. `POOL` must equal the number of arms in `lesson()` |
| `lessons/src/grown.rs` | the grown-up pool, same rule |
| `web/src/learn.rs` | two routes, no state |
| `web/static/learn.js` | the six figure renderers and the game loop |
| `web/static/learn.css` | four colour *meanings*, not colours |

## The rules a lesson has to obey

These are not style preferences. Each one is enforced by a test, or was added
after something went wrong.

1. **Every round explains itself, right or wrong.** The `why` is the lesson; the
   question is only the excuse to show it. A lucky guess is exactly the moment
   somebody needs the reason. Tests reject a `why` shorter than 60 characters.
2. **Show the thing before asking about the thing.** The answer should be
   *visible in the figure* for the kid track — a child who cannot recall 3 × 4
   must still be able to count twelve dots. Counting is how it gets learned.
3. **Whole numbers wherever possible.** An answer of `6.4823` tests arithmetic,
   not understanding. Choose matrices with integer eigenvectors, curves with
   integer derivatives, disease rates that divide exactly.
4. **No randomness.** Everything comes from the date. This is what makes a day
   replayable, makes two people see the same lesson, and makes the whole site a
   pure function with nothing to store. Reaching for `rand` breaks all three.
5. **A figure names a meaning, never a colour** — `Tone::Subject`, not
   `0x4FBCD4`. The palette then lives in four CSS lines.
6. **Distractors are deduplicated in `Round::numeric`/`worded`, not by callers.**
   Two identical buttons is a round with two right answers. It happened; the
   fix belongs where the choices are built.
7. **No timers, no lives, no punishment.** Pressure helps recall and hurts
   understanding, and this is about understanding.
8. **No two rounds in a lesson ask the same question.** Deal the round's
   numbers from one `Seed::spread` or `order`, never from a `between` per
   round — independent draws agree with themselves, and on 2026-12-17 that
   was repeating a question in *eight* of the lessons, up to three times in six
   rounds. Nothing crashed and no figure was wrong; the lesson just wasted a
   third of itself. `well_formed` now rejects it.

## The daily routine

```bash
cd learning/recursion1-rs
cargo test -p lessons                      # fast, and the real gate
cargo build -p web && ./target/debug/web    # or web.exe on Windows
node scripts/check-figures.mjs $(date +%F) 120
cargo test --workspace                     # before committing
```

`check-figures.mjs` is the one that earns its keep: a `NaN` coordinate in an
SVG does not throw, does not warn and does not draw, so a broken figure looks
exactly like a working page. It runs `learn.js`'s own renderers over months of
real server output and insists every number is finite and on the canvas.

Then commit. One commit a day, with a message that says what somebody can now
learn that they could not yesterday.

## What to work on, in order

Pick from the top. Do not start a second thing before the first is committed and
green.

1. **More lessons.** The pools are the product. Each new one is roughly 80 lines
   and extends the no-repeat cycle by a day. Raise `POOL` and add the arm to
   `lesson()` — the test `the_whole_pool_is_reachable` will catch a mismatch.
   Both pools stand at **12** as of 2026-12-17, so a lesson cannot repeat
   inside a twelve-day cycle.
   - *kid, not yet written:* telling the time · measuring and units · symmetry
     and folding · shapes and their names · division with a remainder ·
     multiplying by ten · reading a simple table or chart
   - *grown, not yet written:* matrix multiplication as composition · why e
     turns up · Fourier as "any wave is a sum of pure ones" · the normal
     distribution and why averages are normal · gradient descent · quaternions
     and the 720° turn · Taylor series as a local polynomial · conditional
     probability without Bayes' formula · information as surprise, in bits ·
     why the primes do not run out
   - *written on 2026-12-17:* kid — sharing (division), money and change,
     rounding to the nearest ten, numbers below zero. Grown — the chain rule
     as a rate of a rate, expected value, big-O as what dominates, the
     pigeonhole principle.
2. **A seventh figure kind, only if a lesson genuinely needs it.** Six renderers
   is a deliberate ceiling. A clock face and a two-way table are the two
   candidates with a real case behind them.
3. **Hard things the page still cannot do.** In rough order of value:
   - *No typed answers.* Everything is multiple choice, so a child can pass by
     elimination. A number pad for the kid track would fix that.
   - *No adaptation.* The kid track is one difficulty. It should notice three
     wrong in a row and step down, three right and step up — in `localStorage`,
     never on the server.
   - *The lesson is the same all day.* Finishing early leaves nothing. A
     "practise more" mode could reseed from the day *plus an attempt number*,
     which keeps the replay guarantee for attempt 0.
   - ~~*Nothing is read aloud.*~~ Done 2026-12-16: `speech` in `learn.js`, with
     `speakable()` translating notation first, because most voices read "1/8"
     as "one eight".
4. **Join it to the Ludo game.** The long-standing plan (see the repo README and
   `samples/ludogame.easel`) is `step = die + points`: each turn poses a problem
   and the move distance is the roll plus what was earned solving it. The lesson
   rounds here are exactly the problems that would feed it. This is the biggest
   single idea left and it is not small.

## Things that are settled — do not re-decide them

- **No accounts, no server-side storage.** Streaks live in `localStorage` and
  belong to the visitor. This is the whole site's position, not just this page's.
- **The browser names the day,** so the lesson rolls over at the reader's local
  midnight and the archive works. The server only falls back to UTC.
- **`lessons` has zero dependencies** and will keep them. The JSON is written by
  hand for the same reason `easel::wire` is.
- **Free, and no tracking.** Nothing is added that costs money to run.
- Two lessons a day, not one and not five. One for each reader.
