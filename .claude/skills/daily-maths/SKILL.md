---
name: daily-maths
description: The daily job on supernoobie.com's learning page — what to improve, in what order, and the rules a lesson must satisfy before it ships. Use at the start of any session whose job is "today's work on the maths page", and before adding or editing anything in lessons/, web/src/learn.rs or web/static/learn.*.
---

# The daily job on the maths page

## What this is for

`supernoobie.com/learn` shows two lessons a day — one aimed at a child, one at
an adult — chosen by the date. The owner opens it in the morning, sometimes
with his kid. The standing instruction is: **spend about two hours a day on it,
teach something real, keep it free, commit every day.**

The point is teaching, not traffic. Judge every change by *would somebody
understand something afterwards that they did not before*, and nothing else.

## Who this is actually for — settled 2026-12-17, do not guess again

The owner answered four questions on 2026-12-17, before going away for about
fifteen days. These are the governing constraints. Everything below serves them.

1. **The child is 4 to 6, and cannot read.** This is the big one, and most of
   the existing kid pool is pitched well above it. Place value to 99, times
   tables to 42, eighths — a four-year-old can do none of that. **Level 1 of
   the kid track must work with no reading at all**: the figure carries the
   question, the voice reads the words, and the answer is something you can
   count or see. Text at level 1 is for the parent, not the child.
2. **Two doors, adaptive inside.** Not four age bands. "For a kid" and "for a
   grown-up" stay, and each carries *levels* that move with the reader — three
   right in a row steps up, three wrong steps down. That is how two doors cover
   "all ages and skill levels" without splitting the pools four ways and making
   each grow four times slower.
3. **Random by default, a course you can opt into.** The surprise-a-day stays
   the front door, because it must be openable cold after three weeks away. The
   sequence that builds (toward `learning/roadmap.md`: linear algebra →
   calculus → probability → the graphics and quaternion path) is a second,
   opt-in path. Nobody is ever *behind*.
4. **A short core and a deep rabbit hole.** The five-minute daily pair stays the
   ritual. Past it, the page should open out — practise more, the days you
   missed, a topic to fall into — so a visit can be five minutes or forty and
   neither feels wrong.

And one more, given the same day: **design is part of the work, not a coat of
paint.** Colour, layout, rhythm, what the eye lands on first. A page somebody
wants to stay on is a page that looks like somebody cared. Budget real sessions
for it; see phase 3.

## Read this before touching anything

| file | what lives there |
|---|---|
| `lessons/src/lib.rs` | the `Lesson` / `Round` / `Visual` types, and the hand-written JSON |
| `lessons/src/day.rs` | date → lesson, deterministically. No RNG anywhere. `Seed::spread` |
| `lessons/src/kid.rs` | the kid pool. `POOL` must equal the number of arms in `lesson()` |
| `lessons/src/grown.rs` | the grown-up pool, same rule |
| `web/src/learn.rs` | two routes, no state |
| `web/static/learn.js` | the six figure renderers, the game loop, and the voice |
| `web/static/learn.css` | four colour *meanings*, not colours |
| `deploy/daily.sh` | what runs every morning. Read it before changing how shipping works |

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
8. **No two rounds in a lesson ask the same question.** Deal the round's numbers
   from one `Seed::spread` or `order`, never from a `between` per round —
   independent draws agree with themselves, and on 2026-12-17 that was
   repeating a question in *eight* of the lessons, up to three times in six
   rounds. Nothing crashed and no figure was wrong; the lesson just wasted a
   third of itself. `well_formed` now rejects it.
9. **At level 1, nothing depends on reading.** No prompt whose meaning lives
   only in its words, no choice that is a word where it could be a picture or a
   number, nothing smaller than a 44px tap target, and never more than three
   choices. A four-year-old is the test.

## The daily routine

```bash
cd learning/recursion1-rs
cargo test -p lessons                      # fast, and the real gate
cargo build -p web && ./target/debug/web   # or web.exe on Windows
node scripts/check-figures.mjs $(date +%F) 120
cargo test --workspace                     # before committing
```

`check-figures.mjs` is the one that earns its keep: a `NaN` coordinate in an
SVG does not throw, does not warn and does not draw, so a broken figure looks
exactly like a working page. It runs `learn.js`'s own renderers over months of
real server output and insists every number is finite and on the canvas.

Then commit. One commit a day, with a message that says what somebody can now
learn that they could not yesterday.

**Shipping is not your job.** `deploy/daily.sh` runs the tests again and
deploys only if they pass. Do not run `ship.sh` yourself, and never commit
something you have not seen `cargo test -p lessons` pass on — a broken commit
blocks every following day, and the owner is not watching.

**If `deploy/STUCK` exists**, a previous run's tests failed and nothing has been
deployed since. Read it, fix what it names, delete it. Before anything new.

## The fifteen-day plan

Written 2026-12-17 for the stretch while the owner is away. Work down it, and
**keep going**: a session runs to a two-hour budget, not to the end of one item.
When an item is finished -- tests green and committed -- take the next one. One
item in twenty minutes and then stopping wastes five sixths of the day, which is
what happened on the first run; the owner asked for the full two hours on
2026-12-17 and `deploy/daily.sh` now loops until they are spent.

Commit **each item as you finish it**, never in one commit at the end. A pass
can be cut off at any moment, and the handover to the next one is the commit
log, not the working tree -- anything uncommitted is invisible and gets done
twice. **Every session should also add at least one lesson** to whichever pool
is thinner, so breadth keeps growing underneath the structural work. Check
`git log` to see where the last session stopped.

**One deliberate exception to the order: do item 6 and item 7 early** — straight
after phase 1, before the levels. The owner's first judgement on returning will
be made in three seconds, by eye, before he reads a single lesson, and a plan
that leaves every visible change until day nine risks a fortnight of real work
that looks from the outside like nothing happened. Content first is still right
— a beautiful page a four-year-old cannot use is worth nothing — but "first"
means first, not only.

### Phase 1 — make it usable by a four-year-old (first, and most important)

Nothing else matters if the child cannot use it. Today he cannot.

1. **Level 1 kid lessons, no reading required.** Counting to ten; *subitising*
   (how many without counting — the skill that makes arithmetic possible);
   more or fewer; matching and sorting; shapes by their look; one more and one
   less. Four or five of these, with two or three big choices each.
2. **The voice leads, the text follows.** Read-aloud on by default for the kid
   track, and every prompt spoken automatically once a tap has unlocked the
   browser's audio — not only when the ear is pressed. `speechSynthesis` needs
   a real gesture before its first `speak()` on iOS; after that it is free.
3. **A door a non-reader can find.** The two doors are currently told apart by
   the words on them. Give the kid door a picture.

### Phase 2 — the levels, so two doors cover everybody

4. **Adaptive difficulty.** A level per track in `localStorage`; three right in
   a row steps up, three wrong steps down, no announcement either way. Existing
   kid lessons become levels 2 and 3; the new phase-1 ones are level 1. The
   grown-up track gets levels too — there the same idea reads as "how much is
   spelled out for you".
5. **Honest coverage.** A lesson declares which levels it can serve, and the
   day's pick respects the reader's level. A test should fail if any level has
   nothing to offer.

### Phase 3 — design, because somebody has to want to look at it

Explicitly asked for: *what grabs human attention — the colour, the layout,
everything*. It is not polish applied at the end.

6. **A real first three seconds.** What the eye lands on, in what order. Today
   the page is competent and grey. Decide what it is *about* visually and
   commit to it.
7. **Colour that means something and still delights.** The four-meaning rule
   stays — it is why a figure survives a repaint. But four muted tones on a dark
   panel is a dashboard, not a thing a child leans toward. Warmth, contrast, and
   a palette that still reads in sunlight on a phone.
8. **Motion and reward.** Something satisfying when a round is right. A
   completion that feels like finishing. Progress you can feel. All of it behind
   `prefers-reduced-motion`, all of it fast.
9. **Typography and rhythm.** Numbers are the content here and deserve a face
   chosen for them. Figures need room. The layout that matters is a phone held
   by a child, not a desktop.

### Phase 4 — the rabbit hole

10. **The archive.** `?day=` already replays any date exactly — surface it. The
    owner comes back to fifteen days he did not see and there is currently no
    way to reach them. The most obviously missing thing on the site.
11. **Practise more.** Finishing early leaves nothing. Reseed from the day *plus
    an attempt number*, which keeps attempt 0 replayable for ever.
12. **Explore by topic.** Let somebody who liked one idea follow it, instead of
    waiting for the date to come round again.

### Phase 5 — the course you can opt into

13. **A sequence that builds**, toward `learning/roadmap.md`. Position in
    `localStorage`, never on the server. The random day stays the default, so
    anybody who ignores the course is never behind.
14. **Breadth.** The pools are arithmetic-heavy. Whole areas are missing:
    **geometry and proof**, logic, graphs and networks, sequences and series,
    trigonometry as circles rather than triangles, information in bits. "All
    areas of maths" was asked for explicitly.
15. **Typed answers.** Everything is multiple choice, so it can be passed by
    elimination. A number pad closes that for the kid track, and for the
    grown-up track it is the difference between recognising and knowing.

### Always, alongside

- **More lessons.** Each is roughly 80 lines and extends the no-repeat cycle by
  a day. **Level 1 of the kid track is the thinnest pool and takes priority**:
  as of 2026-12-17 it holds five lessons against the grown-up pool's fourteen,
  so the four-year-old this track exists for meets a repeat every fifth day
  while an adult goes a fortnight without one. Raise `POOL`, add the arm to `lesson()`, and the test
  `the_whole_pool_is_reachable` catches a mismatch.
  - *kid, not yet written:* telling the time · measuring and units · symmetry
    and folding · division with a remainder · multiplying by ten · reading a
    simple chart
  - *grown, not yet written:* matrix multiplication as composition · why e turns
    up · Fourier as "any wave is a sum of pure ones" · the normal distribution ·
    gradient descent · quaternions and the 720° turn · Taylor series · why the
    primes do not run out
- **A seventh figure kind, only if a lesson genuinely needs it.** Six renderers
  is a deliberate ceiling. A clock face and a two-way table are the two
  candidates with a real case behind them.

## Things that are settled — do not re-decide them

- **No accounts, no server-side storage.** Streaks, levels and course position
  live in `localStorage` and belong to the visitor. This is the whole site's
  position, not just this page's.
- **The browser names the day,** so the lesson rolls over at the reader's local
  midnight and the archive works. The server only falls back to UTC.
- **`lessons` has zero dependencies** and will keep them. The JSON is written by
  hand for the same reason `easel::wire` is.
- **Free, and no tracking.** Nothing is added that costs money to run.
- Two lessons a day, not one and not five. One for each reader.
- **The proxy on the server is shared and is not ours to deploy.** `caddy` in
  `deploy/own/docker-compose.yml` also fronts Corporate Mapper on
  `bidnwin.supernoobie.com` and `market.supernoobie.com`. `daily.sh` reads the
  live Caddyfile and puts it back unchanged, because the live one is ahead of
  this repository. Do not "fix" that by committing the repo's copy.
- Outside traffic is a *someday*, said so explicitly. Do not spend a session on
  SEO, analytics or sharing until the pools are deep and the page is good.
