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

## What the four-year-old actually did — 2026-12-17, first real use

He played `one_more_one_less` with his father beside him. This is the only
evidence in this file that came from the reader rather than from reasoning about
him, so it outranks everything above it.

1. **He could not answer, and it was not his fault.** "One more than 5" and "one
   less than 6" drew the *identical* figure — six circles, five filled — because
   an unlit dot was dashed either way. Only the English prompt distinguished
   them. Fixed with `struck` on `Visual::Dots`: dashed now means one arriving, a
   cross means one gone. **The general rule this proves: at level 1 the figure
   IS the question.** If two rounds share a figure, they cannot have two
   answers. `level_one_never_asks_anybody_to_read` now asserts it.
2. **The page talked far too much.** It read the whole `why` aloud after every
   round — three sentences, six times. Cut to "Yes" or "Not quite".
3. **He is not an English speaker and learns by looking.** This is the big one
   and it is not yet solved. A spoken English paragraph is worse than silence to
   him: it talks over the figure he is reading. Everything essential must live
   in the picture. Treat English text and English speech as *assistance for the
   parent*, never as a channel to the child. A Nepali voice, or no voice plus a
   better picture, is an open question worth a session.
4. **He wanted to keep going and there was nothing there.** He finished and
   asked to learn more. The page ends in a dead end — this is why "practise
   more" and "explore by topic" moved up the plan, and the father asked for it
   to be *more creative*, not just more of the same.
5. **His father had to guide every round.** That is the measure to judge against
   from now on: a round the parent has to explain is a round that failed.

## What the adult reader actually said — 2026-12-17, same day

The owner played `determinant` and reported, in his own words: *"I surmised it
is like a cross product, but I had no idea where how and why of it and why it is
necessary to learn at all and its application."*

That is the grown-up track's version of the same failure, and it is worse,
because the lesson was *correct*. He got the right answer and learned nothing
durable. A round that is answerable and still leaves "why would anyone learn
this" unanswered has taught a trick, not an idea.

**What he asked for: the question should carry its teaching material — "exactly
how it means and how to understand it, like a proper reading course."** Four
things, every grown-up lesson, none optional:

- **What it actually is.** The plain-language meaning, before any notation. The
  determinant *is* the factor by which an area is scaled — say that first.
- **Where it comes from.** Why anybody invented it, what problem it answered.
  History is allowed to be one sentence, but it has to be there.
- **Why it is worth learning.** The honest answer, not a motivational one. For
  the determinant: it is zero exactly when the transformation destroys a
  dimension, which is why it decides invertibility, and that is why it appears
  in every linear-algebra result that has a "provided the matrix is invertible".
- **Where it is actually used.** Concretely. Not "in engineering" — in *changing
  variables in an integral*, in *checking whether three points are collinear*,
  in *the Jacobian*, in *whether a system of equations has one solution or
  infinitely many*.

And where it connects: he reached for the cross product unprompted and was
right to. A lesson that names the neighbour the reader already half-knows does
more than a lesson that defines itself in isolation.

He also said: *"I can get a lot of material out for 30 hrs"* — the expectation
is substantial written teaching, not a longer `why`. `Lesson.idea` is two
paragraphs today and that is the thing to grow. **Do `determinant` first and
make it the template the rest copy.**

## Silence is the one answer a game may never give — 1 Jan

The owner: *"there are points on game where there is no path to completion."*
He was right, and the bug was a missing `else`. A place took an exact armful:
equal, it finished; too many, it handed the lot back; **too few, nothing
happened at all** — no sound, no movement, no sign. Carry two cards toward a
target of seven with only a 5, a 5 and a 6 still lying about and you are
stuck, with the game saying nothing about it. The only escape was to
deliberately collect *too many* so the place would refuse them, which no child
will ever find.

Two things came out of it, and the second matters more than the first:

- **Every position must be one press from a winnable one.** Things are now
  taken and put down with Shift (`grabOrDrop`), so a wrong armful is undone.
  Nothing is swept up by walking any more, and the `stop` flag that used to
  mark "you must stand still for this" is gone with it — it existed only to
  limit a sweep that no longer happens.
- **Check for the silence, not just the failure.** `check-quest.mjs` now finds
  the shortest armful that cannot be completed (`deadArmful`), carries it to
  the place, and fails if the screen does not change. Silence passed every
  test this repo had, because every test asked "did the right thing work?" and
  none asked "does the wrong thing say so?"

Three smaller rules fell out of building it, each found by the gate:

- **A thing you put down must not jump back into your hand.** Dropped at your
  feet it is inside your own reach, so the next press retakes it and two taps
  look like nothing happened. It lands a stride in front, and what you just
  set down is un-takeable until you step away from it.
- **A press in mid-air can only take.** Otherwise holding the button while
  jumping for a high star puts the whole armful down behind you, one piece per
  frame. The checker did exactly that and arrived empty-handed.
- **Stand on a thing, press, and you get that thing.** `one_press_can_only_ever_take_one_thing`
  proves no two loose things in a lane are within `GRAB` of each other at a
  reachable height. The weaker claim is the right one: two things in reach at
  once is fine, the nearer wins — what would be unusable is walking up to the
  thing the arrow points at and getting its neighbour.

## The page is inside the binary — rebuild before you believe a play-through — 1 Jan

`web/src/main.rs` serves `quest.js` through `include_str!`, so **a page edit
does nothing until `cargo build -p web --release` runs.** Several rounds of
"fix, re-run the gate, same failure, fix harder" today were all spent on a
browser running the previous build. The tell is a failure message that does
not change at all — not even its numbers — after a change that should have
moved it.

Worse, it makes sabotage-verification lie: break a rule on the page, re-run,
watch the gate pass, and conclude the test is toothless when it is the
untouched binary being tested. The same two sabotages that "passed" before a
rebuild both failed correctly after one.

So: `taskkill //F //IM web.exe; cargo build -p web --release` between editing
the page and running `check-quest.mjs`, every time.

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
| `HOW-THE-PAGE-WORKS.md` | the whole pipeline: date to screen, the voice, the six renderers, what is shared |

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
   choices. A four-year-old is the test. **And no two rounds of a level-1 lesson
   may share a figure while expecting different answers** — there the figure is
   the whole question, so one picture cannot have two answers. That is the bug a
   four-year-old found on 2026-12-17; see `struck` on `Visual::Dots`.
10. **A grown-up lesson teaches where the idea came from, why it is worth
    learning, and where it is used.** Not just what it is and how to compute it.
    Asked for explicitly on 2026-12-17 after `determinant` left the owner able
    to answer the question and unable to say why the thing exists. Four parts —
    what it is in plain language, where it came from, why learn it, where it is
    used — and name the neighbouring idea the reader probably half-knows
    already. A correct lesson that leaves "why would anyone learn this"
    unanswered has taught a trick, not an idea.

11. **A lesson nobody can choose does not exist.** Every lesson is reachable
    three ways — by the date, by `/learn?topic=<slug>`, and as a tile on the
    FRONT PAGE, grouped by band for the kid track. Adding a lesson to `SHELF`
    gets all three for free, and `the_shelf_is_the_whole_shelf` fails if it ever
    stops being true. This is a rule because the failure is invisible: the site
    looks complete and the unreachable lesson is simply never offered. Asked for
    on 2026-12-21 — *"learn and all the quizzes are also accessible from the
    first page"*.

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

### The order to actually work in

The phases below are grouped by *kind*, not by priority, and three
reprioritisations on 2026-12-17 — two of them from real use — have left the
numbering out of step with the order. **This list wins over the phase
numbering.** Everything in it came from the reader rather than from reasoning
about the reader, which is why it outranks the plan it reorders.

| # | do this | why it is here |
|---|---|---|
| 1 | **11 — practise more** | the child finished and asked for more; there was nothing. A dead end at the moment a child wants to continue is the worst thing on the page |
| 2 | **10 — `determinant` rewritten as a proper reading section**, then rule 10 applied to the rest of the grown-up pool | the owner answered it correctly and still could not say why the idea exists. Make this lesson the template the others copy |
| 3 | **12 — explore by topic**, as a *picture* menu for the kid track | the other half of "he wanted to learn more", and "more creative" was asked for by name |
| 4 | **6 and 7 — the first three seconds, and colour** | the first judgement on returning is made by eye in three seconds, before a single lesson is read. A fortnight of real work must not look like nothing happened |
| 5 | **16 — friendliness, walked end to end as a four-year-old** | a round the parent has to explain is a round that failed |
| 6 | **4 and 5 — the levels** | still right, no longer urgent: two doors already cover the two readers who exist |
| 7 | **everything else, in phase order** | 8, 9, 13, 14, 15, 17, 18 |

### THE LADDER — this now outranks everything above (2026-12-21)

The owner asked for *"a gradual escalation with the hardness, not just 2
category but like a step by step ladder... i want this to be a common learning
platform"*. The design is **`THE-LADDER.md`** — read it in full before working
on any of this. One ladder everybody climbs; the two doors stay as entrances; a
lesson's place is **derived from what it assumes**, never asserted.

Step A is **done**: `lessons/src/ladder.rs` holds the prerequisite table for all
eighty lessons, four tests guard it, and `cargo test -p lessons the_derived_order
-- --nocapture` prints the order.

**The order to work in now:**

| | do this | note |
|---|---|---|
| 1 | **Build the lessons in `ladder::TO_BUILD`**, shallowest depth first | this REPLACES the "pick by gap" instruction above — the gap is now a checked list. Taking one off `TO_BUILD` and shipping the lesson is a complete, self-contained session's work, and the test fails if the two disagree |
| 1b | **The number system comes first within that list** | asked for in those words on 2026-12-21 — *"focus heavy on the number system"*. Where two `TO_BUILD` entries sit at the same depth, build the number-system one: `zero`, `digits-and-numbers`, `place-value`, `multiples`, `tenths`, `decimals-and-fractions`, `prime-factors`, `square-root`, `not-a-fraction`, `between-any-two`, `big-numbers` |
| 1c | **The workbench for `build-xor`** — the drag-and-drop gate puzzle | the data and the solvability guarantee are DONE (`lessons/src/build.rs`); what is missing is the drawing. Read "A round you build" in `THE-LADDER.md` first. `Round` needs an optional `build`, `well_formed` needs to learn that a round is either a choice or a build, and the page needs a bench, wires and a live truth table. **Do not loosen `every_puzzle_has_an_answer`** — a puzzle that cannot be solved teaches a child the wrong lesson about themselves, which is the whole reason the guarantee was built before the toy |
| 2 | **Step B** — group derived depths into named, balanced rungs | no reader-visible change |
| 3 | **Step C** — the ladder replaces levels | the change the request actually asks for; do not start it while `TO_BUILD` is non-empty |
| 4 | then E (placement), F ("what do I need first?"), G (the ladder drawn) | see the design |

#### The ten runs to 31 December — the optimal path, dated

Settled by the owner on 2026-12-21: *"follow the optimal path, i check on day 15
with proper eye"*. That is a decision against the shortcut. The shortcut was to
switch the ladder on over the existing eighty lessons and let the reader see the
holes; it was offered and it was declined. **The ladder goes live complete or it
does not go live.**

Day 1 was 2026-12-17 (the brief's own first commit), so **day 15 is 2026-12-31**
and the owner reviews properly that day. Ten unattended runs remain. The
`TO_BUILD` list is twenty-eight lessons, so the arithmetic only works if a build
day ships **four**, and today proves that is comfortable — five landed in the
first thirty minutes of this morning's run.

| day | date | the run ships |
|---|---|---|
| 6 | 22 Dec | **the gate chain and its workbench** — `and-or-not` (d2), `xor` (d3), `build-xor` (d4), then item 1c. The owner asked for the dragging by name; it is also the only item here that cannot be split across days, because `build-xor` has no lesson without a bench to build on |
| 7 | 23 Dec | `zero`, `digits-and-numbers` (d3–4), `multiples` (d4), `coordinates` (d5) |
| 8 | 24 Dec | `negatives` (d5), `a-letter-for-a-number` (d5), `place-value` (d6), `powers` (d6) |
| 9 | 25 Dec | `average` (d6), `square-root` (d6), `the-straight-line` (d6), `factors` (d7) |
| 10 | 26 Dec | `tenths` (d7), `big-numbers` (d7), `counting-in-base-two` (d7), `prime-factors` (d8) |
| 11 | 27 Dec | `decimals-and-fractions` (d8), `percentage` (d8), `ratio` (d8), `chance` (d8) |
| 12 | 28 Dec | `half-adder` (d8), `between-any-two` (d9), `not-a-fraction` (d9), `rate` (d9) — **`TO_BUILD` is now empty** |
| 13 | 29 Dec | **step B** (depths grouped into named rungs) and **step C** (the ladder replaces the three levels and the two pools). The gate that has been held all fortnight opens here, and only here |
| 14 | 30 Dec | **step E** (placement by bisection on a first visit) and **step F** (on a wrong answer, name the exact earlier lesson and offer it) |
| 15 | 31 Dec | **step G** — the ladder drawn on the front door, so the whole thing is visible in one look, which is what "with proper eye" will be looking at |

**If a day falls behind, catch up by cutting polish — never by skipping a
prerequisite, loosening a test, or shipping a lesson thinner than the eighty
already there.** A day that ships three good lessons instead of four has done
better than a day that ships four weak ones; the schedule then slides and steps
E to G compress, because B and C are the owner's actual request and E to G are
the payoff. Nothing in this table may push the ladder live with `TO_BUILD`
non-empty.

The depths in the table are today's derived depths and **will move** as lessons
land — a `TO_BUILD` node becomes a real node and everything above it settles.
That is the design working, not a problem. Re-run `cargo test -p lessons
the_derived_order -- --nocapture` at the start of every run and build the
shallowest real holes first; the dates above are the commitment, the exact
slugs are a plan.

**When you add any lesson, ladder or not, you must add its `NEEDS` entry** —
`the_table_covers_every_lesson_and_invents_none` fails otherwise, deliberately.
A prerequisite may name a lesson that does not exist yet *only* if it is in
`TO_BUILD`; that is the line between an honest hole and a typo.

**Added 2026-12-21, from the owner seeing the fortnight's work:** *"i hope there
is some focus on the landing page as well, and something like lesson of the day,
and learn and all the quizzes are also accessible from the first page"*. Done
the same day — the front door now wears the lesson palette, leads with today's
two lessons, and carries the whole shelf as tiles. What it leaves open, in
order:

| | still to do on the front door | why |
|---|---|---|
| a | **a picture for the grown-up track too** | its tiles are titles because a scatter of points two centimetres wide says nothing. A small, purpose-drawn glyph per idea would beat a title, but it is a seventh figure kind and needs thinking about |
| b | **the shelf, searchable** | eighty tiles is already a lot of scrolling; at a hundred and fifty it is unusable. A plain text filter over titles, no index, no fetch |
| c | **what you have already done** | the streak is on the door but not *which* lessons. The browser knows; the tiles could show it, and a child could see their own progress as a wall of ticked pictures |

Items 1 to 5 of that table are **done** (practise-more, rule 10 across the
grown-up pool, the picture menu, the warm repaint, and the 44px floor). Item 2,
the voice, is done and has since been *cut back*: see what the four-year-old
actually did.

**And every session still adds at least one lesson**, whatever else it does.
**The pools are now level and the old "level 1 is thinnest" note is wrong** — as
of 2026-12-21 the kid shelf is 19 / 20 / 20 across the three levels and the
grown-up pool is 21, eighty lessons in all. So pick by *gap*, not by count: read
the shelf and add what a child or a reader would miss, not whatever is next in
the file.

### THE GAME — settled by the owner 2026-12-29, and this outranks the lot

Read this before anything else in this file. It does not adjust the plan above,
it replaces what the plan was *for*.

**What he said, in his words:** the site is *"an overbloated collection of
really neat concepts in mathematic which close to no human will want to read"*,
and *"a lot of it is me not being fully clear about this experiment too"*. The
clarity he then gave:

- The experiment is **two hours a day for five years to build proper game
  engine knowledge**, and there should be a line on the site saying so.
- The foundation is **complex numbers**, then **Fourier series** and **Laplace
  transforms**, to *"build many shapes"* and *"give life to physics"*.
- With those mechanics in place, the app recursively improves to
  *"interactively and with subtlety teach people math"*.
- **There needs to be a story.** A beginning, a middle and an ending. **An A
  side and a B side.** The website *is* the game.
- Story rules: **Matt Stone and Trey Parker's but/therefore rule**, and
  **Dan Harmon's story circle**.
- **South Park's paper cut-outs**, because the circles we already have can
  build characters. **The first page is build your character.**
- Gameplay: the player **jumps and farts to propel themselves**, by the angle
  they set. The story decides how those are laid out.
- Cadence: as now, but **he may add extra wake-ups in a day**; this continues
  for the foreseeable future.

#### The finding that changes everything, 29 Dec

**The foundation he asked for already exists in this repository, and the
website had never touched one line of it.** The package description has said
so all along: *"Pulley system on the complex plane — geometry, dynamics, a
software rasteriser and a live HTMX console."*

| already built | where |
|---|---|
| any closed curve as a sum of rotating arrows | `shapes/src/fourier.rs` |
| the damped oscillator, as omega and zeta | `physics/src/oscillator.rs` |
| projectile motion with and without air | `physics/src/fall.rs` |
| a group that is itself a member, draggable | `shapes/src/troupe.rs` |
| a circle you drag to move and resize | `shapes/src/grab.rs` |
| every similarity of the plane as `z -> az + b` | `shapes/src/motion.rs` |
| the complex number everything shares | `plotkit::Cx` |

That is about 36,000 lines of engine. `lessons` + `web` is about 25,000 lines
of worksheet. **They shared nothing.** A fortnight went into polishing the half
with no engine in it, which is exactly why it reads as a collection.

**So the work is not to build a foundation. It is to put the website on top of
the one that is already here.**

#### A side and B side, which falls out of the mathematics

One object does both halves: `e^(i theta)` is a rotation.

- Stack rotations at whole-number speeds, tip to tail, and you get **any closed
  shape at all** — Fourier. **A side: everything you can draw.**
- Give the exponent a real part and you get growth, decay and wobble — every
  spring, every bounce, every settling thing — Laplace. **B side: everything
  that moves.**
- **The turn, which is the ending: they are the same formula. The A side is the
  B side with the clock stopped.**

Do not paste a story onto the mathematics. This structure *is* the mathematics,
which is the only reason it will hold for five years.

#### But/therefore is a testable rule, not a flourish

`ladder.rs` already holds the prerequisite edges for 131 lessons — but a
prerequisite says **"needs"**, which is *and then*. A story needs each edge to
say **but** or **therefore**. Converting them is real work and a Rust test can
refuse an "and then", exactly as the ladder already refuses a cycle.

#### What was built on 29 Dec, and the one rule it established

Two mechanics, both pure, both tested, neither needing the story:

1. **`physics/src/hop.rs`** — a jump with puffs. `v -> v + p`: a fart is an
   **impulse**, so it adds to the *velocity*, not the speed. That is vector
   addition delivered as a joke a four-year-old already finds funny. Between
   puffs nothing happens but `Fall`, so a hop is closed-form legs stitched
   together and is **never simulated**. Sideways is the same equation with
   gravity switched off (`Fall { g: 0.0, .. }`), so there is no second set of
   equations to keep in step. 45 degrees goes furthest, complementary angles
   tie, and drag lowers the best angle — all tests, none of them ever told to
   a player.
2. **`shapes/src/cutout.rs`** — a character is **ten small numbers**, not a
   drawing. A freeform tool can make something that is not a character and
   then the child must be told they did it wrong; so the broken states are
   removed from the toy rather than reported. `every_character_the_knobs_can_make_is_whole`
   sweeps all 540,225 reachable shapes. Colour is an **index**, never a value.
   Ten knobs, ten base-36 characters, so a character fits in a link and the
   site keeps its promise that nothing is stored.
3. **`/make`**, the workshop, linked from the front door.
4. **`/play`**, *the gap* — a sandbox, not a level. Set an angle, push off, tap
   in mid-air to fart. `Hop::furthest` and `Hop::clearable` are the level
   designer's functions and the player must never see either; the endpoint
   clamps a gap to 85% of what the current push can reach, so an unbeatable
   gap is **unreachable rather than discouraged**. Ask for 99 metres at a weak
   push and it offers 2.17.

   Two things worth keeping from building it. **An animation loop is allowed
   when it is a replay and not a simulation** — Rust solved the throw, the loop
   only moves somebody along the answer; a mid-air puff asks Rust for the
   *whole* throw again rather than patching the old arc. And a subtle tell the
   screenshot caught: the view had been framed by how far **this** throw went,
   so a better angle widened the picture, handing over the very thing the
   player is there to find — and moving the frame between attempts, which is
   exactly when comparing two angles is hardest. Frame by what the push
   **could** reach, which is constant.

**THE RULE THIS SET, and it is the important one:**

> **Rust owns the geometry; the page only places what Rust describes.**

`cutout.js` does no arithmetic at all — the three cuts map one-to-one onto
`circle`, `ellipse` and `rect`, and even the room arrives in the JSON so the
page keeps no copy of a Rust constant. Every earlier figure kind needed a
mirror rule (`Visual::ticks` exists *only* to agree with `drawLine`'s
thinning) and this one needs none. Moving a knob costs one tiny same-host
request. **Pay that request rather than duplicate a formula.**

**WASM is not needed yet and must not be reached for yet.** While the physics
is closed-form, Rust can hand the browser an answer. WASM becomes the move when
the physics stops being closed-form — cloth, fluid, rigid bodies — which is
later, and is the five-year arc rather than this week.

#### The aiming round, 29 Dec — the first gesture with no verdict

`Round.aim`, and it is different in kind from the six before it. Counting,
placing, filling, matching and choosing all end in a judgement. **This one ends
in a landing.** A short jump is not wrong, it is *short*, by a number of metres
the page reports; and the round can only END by succeeding. The score remembers
the attempt, the pit says the rest.

**It opens `adding-vectors` — `insert(0, ..)`, not `push`, and the idea box
stays folded when the round is an aiming one.** Reaching it by `push` put six
paragraphs and five questions in front of a reader before they could touch
anything, which is exactly the shape of the 29 Dec complaint. The check
`adding-vectors no longer OPENS with the round you do` guards the order,
because nothing else anywhere would notice a later edit moving it.

**The two promises, which pull against each other — assert both:**

| | why it must hold |
|---|---|
| some angle in range **does** get across | a gap nobody can clear teaches a child the one thing this site must never teach them |
| some angle in range does **not** | a gap you clear however you aim is a cutscene, and it quietly teaches that the angle does not matter — the opposite of the lesson |

Also: one knob, never two. A round with two knobs teaches neither, because a
failure never says which knob was wrong.

**The mirror, and the rule for every future one.** `lessons` has zero
dependencies and that is the point of it, so `Aim` carries its own
`v^2 sin(2t)/g` rather than borrowing `physics`. That is a mirror, and every
mirror here has eventually drifted. So `web` — the one crate that holds both —
carries **`the_lesson_agrees_with_the_engine`**, checking the formula against
`physics::hop::Hop` at every angle a finger can set. Moving gravity from 9.81
to 9.80 in `lessons` alone fails it.

> **When purity and one-source-of-truth collide, keep the purity and add a
> test in the crate that can see both sides.** Do not quietly add a dependency
> to `lessons`.

`gap.js` was extracted **before** the second caller existed, not after — the
lesson bench and `/play` draw the same picture.

#### The sabotage trap, met for the third time

`check-figures.mjs` fetches from the **running server**. A sabotage that edits
Rust and does not rebuild and restart proves nothing, and prints a clean run
that looks like proof. This cost a false "verified" on the placing round
(27 Dec), on the vessel (28 Dec), and again here. **Rebuild, restart, then
sabotage.**

#### The fart has a rule, and the rule is the game — 30 Dec

A puff aimed down buys hang time:

    extra time = [ p + sqrt( (v sin t)^2 + 2 u p + p^2 ) - v sin t ] / g

where `u` is how fast they are **still going up** when they let it go. That
grows with `u`, so a fart allowed at any moment has one best moment: the
first. Tap instantly, every time, and "when" is not a decision.

**So a fart only works on the way down.** There `u <= 0` and is largest at
the top, which makes the apex the right answer rather than a consolation —
and the skill gradient is real: at the top 12.43 m, a little late 11.69 m,
early refused and *not spent* (rule 7). `main.rs` enforces it with a 20 ms
grace and applies the puff AT the top, because `apexAt` ships rounded to
three decimals and a page tapping the instant it was told was the top must
not be refused. A correct tap doing nothing reads as a broken button.

Neither bench keeps a copy of the rule. They send the tap and read
`puffedAt` back; `null` means too early. One copy, in the thing that
enforces it.

**The closed form was wrong first, and only one test could tell.** I assumed
a puff at the top buys `2p/g` — true only if you fall back to the height you
puffed from. You fall to the ground, which is further. Caught by
`the_puffed_formula_matches_a_fart_the_engine_actually_flies` (lesson said
5.13 m, engine flew 4.74). The exact form is
`across * (up + p + sqrt(p*p + up*up)) / g`. **Any formula written twice
needs a test that flies it**, not a test that re-derives it.

#### Two traps, 30 Dec

**A screenshot harness is not the page.** The first render showed the arc as
a solid black blob. I nearly "fixed" a shipped bug that did not exist — my
harness loaded `learn.css` and `/play` loads `learn.css` **and** `make.css`,
which held the rules that made it a dotted trail. **Load every stylesheet
the real page loads, in the real order, or screenshot the real URL.**

It did surface a genuine fault: the same three rules existed in BOTH sheets
and had drifted by a declaration. One copy now, in `learn.css`, as
`svg.cutout.world` — `gap.js` tags its svg with both classes so the
character's parts style correctly inside it, and `make.css` caps
`svg.cutout` at 17rem; at equal specificity the winner would depend on which
sheet a page happened to load last.

**Draw it before believing it.** `top` was the apex plus 1.2, but
`shot.apex` is where their FEET get to and a character is drawn 1.8 tall.
Every jump over ~1.4 m had its head sliced off — the good ones. No test
caught it and no number looked wrong. Only the picture did.

### Taking a sound apart — 30 Dec

He asked: *"is there a way where i can play a sound and its harmonics are
captured so they can be played, i dont understand the mechanic behind the sound
fully and am not able to replicate the fart sound exactly"*.

`sound/src/listen.rs` is the answer, and `/listen` is the page. Record, and the
numbers come back. The claim is held by `a_fart_can_be_heard_back_into_its_own_knobs`
(build a fart from known numbers, play it, listen, get them back) and by
`scripts/check-ear.mjs` over HTTP, which `deploy/daily.sh` now gates on.

**Four traps, all of them hit, all of them now held by a test.** Each is a
measurement that looked right and was measuring the ruler.

1. **Autocorrelation reports an octave down.** A sound also looks like itself
   after two periods, and for anything decaying that later match can score
   *higher*. Taking the best answer gave 110 Hz for a 220 Hz note and a quarter
   of every flap rate. Take the FIRST peak that clears a share of the best, not
   the best — `first_strong_peak`.

2. **A chopped envelope invents a flap out of the pitch.** Peak-per-window with
   a window that is not a whole number of cycles rises and falls all by itself.
   Three farts, one with flapping switched off entirely, all read "28 flaps a
   second". Average `|x|` over exactly one cycle instead (`loudness`) — the mean
   of one cycle of anything periodic is the same wherever it starts.

3. **One cycle is still not exact, and the leftover is perfectly periodic.** At
   22050 a 60 Hz cycle is 367.5 samples; the half sample left over leaves a
   faint ripple at the pitch, which correlation adores. A steady note read as
   flapping 59.9 times a second. Size tells them apart, not regularity: a real
   flap shuts the sound most of the way, a rounding leftover is a fraction of a
   percent.

4. **A sliding sound has no spectrum.** Over the window worth looking at a fart
   falls 160 → 70 Hz, so its fourth harmonic sweeps through where the second and
   third live. Every bin is mush. The way round is `along_glide`: correlate
   against `e^(-i·n·φ(t))` where `φ` is the crate's own phase formula —
   **phase is the integral of frequency** — so the harmonic sits still in the
   glide's own frame. The same Fourier question asked from a turning chair.

And one textbook test that does **not** work here: *a harmonic stands above the
gaps either side of it*. The flapping fills the gaps. Shaking loudness 25 times
a second puts a copy of every harmonic 25 Hz either side, and at a 150 Hz
fundamental those land a sixth of the way to the next one. Measured: past the
third harmonic the peak-to-gap ratio sits at about 1.0 all the way up. What
works instead is the roll-off, with the noise floor measured from the top of the
range and subtracted — *what counts as a harmonic is what stands above the hiss*.

**The habit this reinforces:** when a measurement surprises you, suspect the
measurement before the thing measured. All four traps produced confident,
stable, repeatable numbers that were about the instrument.

### The shelf is 85% four buttons — 30 Dec

Counted, not guessed, with `Round::kind()`:

| what the round asks | rounds on the kid shelf |
|---|---|
| one of four buttons | **565** |
| find the place | 47 |
| fill the gap | 27 |
| count them | 13 |
| join them up | 11 |
| take aim / build it | **0** |

Sixty-one of seventy-seven kid lessons are nothing but four buttons. Per level
it is worse than the total suggests: **level 2 has exactly one lesson with
anything to touch on it** (`patterns`), and level 3 has only `place`.

`lessons/src/run.rs` works round this — `/learn?topic=mixed` assembles a lesson
from touch rounds borrowed across the shelf — but a run can only hand out what
exists. **The standing job is to give lessons touch rounds**, level 2 first.
`a_run_cannot_offer_what_the_shelf_does_not_hold` fails the day a kid-track
aiming or building round is written, which is the reminder to widen the run.

The owner's phrase for this, 30 Dec: *"instead of same question repeating"*. He
did not mean the numbers. He meant that his son taps one of four buttons
whatever the lesson is.

**When adding a kid round, prefer a gesture over a verdict.** `tally`, `place`,
`fill`, `pairs` and `aim` all exist, all have renderers, all have benches in
`learn.js`, and all are cheaper to write than another four-button round because
the answer is read off the figure rather than invented alongside it.

#### Two traps this turned up, both now held by a test

- **`day.json` is assembled by pushing strings, and each caller owns the comma
  in front of its own field.** Adding one without it emits valid-looking text
  that `JSON.parse` refuses, and the page cannot start. No Rust test saw it:
  they all inspect structures, never the text the browser parses.
  `the_whole_day_is_json_that_parses` in `web/src/learn.rs` does.
- **`practise()` dropped `&level=`**, so "practise more" quietly served level 1
  to everybody. Invisible on an ordinary lesson (`by_slug` ignores the level)
  and decisive on a run.

### A world you can see all of is a search, not a choice -- 1 Jan

The owner, after playing the platformer:

> *"the shape is getting better but its still not on a stage where the kid
> could understand what to do, even i have to look around, so lets make it more
> obvious and also on the same point lets enable the next path only after the
> current work is resolved"*

Note that he put those as **one** request, and he is right to. Seventy metres
of world with fifteen collectable-looking things in it does not give a
four-year-old a choice; it gives them a search, and a search has no feedback
until it ends. Shutting the road after each place collapses the question to
*what is in front of me*, which is the only question they can hold.

Four things, all the same idea:

1. **A gate after each place, opened by that place.** It is drawn — posts, a
   barred bar, a padlock — because a child already knows what a shut gate is.
   Walking into it bumps and rattles: silence at a barrier reads as broken
   controls.
2. **Only the job in hand is lit.** Everything belonging to a finished leg, or
   one not started, drops to 22% and desaturates. A thing that *looks*
   collectable and is not is the reason he had to look around.
3. **The place you are working for breathes**, and the things it wants bob.
4. **An arrow points at the next thing** — pinned to the screen edge while the
   target is off it, bobbing over the thing once it is in view, and swinging
   round to the place itself once you are carrying enough. No words.

The claim that makes a shut road a lesson rather than a soft-lock is
`nothing_you_need_is_behind_a_locked_gate`, and it has two halves. Everything a
leg needs is on the near side of its gate — obviously. And **everything a later
leg needs is on the far side**, which is less obvious and matters just as much:
a thing you can see through a shut gate and cannot reach is exactly the "look
around and wonder" the gates were added to remove.

`Item` now carries `stage`, and Rust checks it is true
(`everything_loose_belongs_to_the_place_that_wants_it`). The page dims by it.
Guessing a thing's leg from its x-coordinate is how something ends up dimmed on
the one screen where it mattered.

### A CSS transform on an SVG group throws its position away -- 1 Jan

Making the wanted items bob put `animation: wantbob` on the `<g>` that carried
`transform="translate(at, -up)"`. In SVG a CSS `transform` **replaces** the
presentation attribute rather than composing with it, so every lit item spent
the animation at the world origin — nine stars in a heap in the corner and an
arrow pointing at nothing.

One group holds the position, another does the moving. Worth remembering
because it fails *visually and silently*: no console error, no failing test,
and the thing still animates beautifully in the wrong place.

### Two numbers meaning one thing is one number too many -- 31 Dec

Adding height to the mission world put the same quantity in two places, twice,
and both cost a play-through.

`lessons::quest::REACH` is 2.7m -- how far up a child can reach -- and
`nothing_is_hung_where_it_cannot_be_got` uses it to decide what may be placed
where. `quest.js` had its own `tall + 0.45`, which comes to 2.25m. Everything
placed between the two was **proved reachable and was not reachable**. The page
now reads `reach` out of the JSON. Same story for the pickup radius: the page's
`GRAB = 0.55` is now `move.grab`, because it is the number that decides whether
a ledge carrying a card still has room to land beside it, and that is a claim
Rust makes.

The rule: **if a Rust test's conclusion depends on a number, the page may not
hold its own copy of that number.** Send it. A proof about a world the page is
not actually drawing is worth nothing, and nothing in either language will tell
you the two have drifted.

### Height is only a decision when it is higher than your arms -- 31 Dec

`you_cannot_be_forced_to_pick_up_too_much` exempted anything on a ledge, with
the comment *"a jump is a decision"*. It is not, when the ledge is two metres up
and a child reaches 2.7 -- you take what is on it by walking along the floor
underneath. The exemption had to be about **reach**, not about ledges, and the
cards had to become `stop: true` so a number is only ever taken on purpose.

The general shape of this mistake: a test whose exemption is phrased in terms of
*how a thing was built* ("it is on a ledge") rather than *what the player can
do* ("it is above their hands"). Write the second kind. The first kind stops
being true the day the world changes and says nothing when it does.

### Whoever owns the rule owns the route -- 31 Dec

The play-through gate has to get onto every platform, and which platform you
jump from to reach which is decided by `can_reach`. The obvious move is to let
the gate work that out. **Don't.** Then the rules of jumping live in two places,
the gate agrees with its own copy, and the day they drift the gate reports a
pass.

`lessons::quest::routes` returns the breadth-first predecessor of every ledge
and the JSON carries it as `from` (-1 for the floor). The gate follows it. The
gate is now incapable of disagreeing with the level, which is the only honest
arrangement -- and the route is also a hint the page could draw.

### A colour that is not a colour fails in silence -- 31 Dec

Twice now a stylesheet has shipped with `#3b4striking` -- a word landing inside
a hex colour. A browser does exactly what the standard says: it throws the whole
declaration away and says nothing. No build step complains. The only symptom is
that one border is invisible against a dark background, which is a bug you find
by noticing *nothing*.

`web::learn::every_colour_is_a_colour` now reads every stylesheet at compile
time and refuses anything in value position that is not 3, 4, 6 or 8 hex digits.
Writing it immediately found a second one: `fill: url(#skygrad)` pointing at a
gradient **no version of the page has ever defined**, so the night sky had been
invisible since the day it was written and the page background was standing in
for it. `check-quest.mjs` now also checks that every `url(#name)` in the live
stylesheet resolves to an element the page actually drew.

Worth generalising: **a silent fallback is worse than an error.** CSS has
several, SVG paint references are another, and `undefined` rendering as nothing
is a third. Each deserves a check, because none of them will ever fail a test
you did not write.

### Walking to a panel is still clicking a button -- 31 Dec

The walkable world shipped, and the owner's next note was: *"its better looks
right, now needs the mechanic correct, instead of clicking it maybe moves
around to get collect the number from the surroundings."*

**The second miss is subtler than the first, and it is the one worth
remembering.** Replacing the console with a world fixed the *framing* and left
the *interaction* alone: you still walked up to a thing, a panel opened, and
you tapped a number in it. The world had become a corridor between five
worksheets. A theme is not a mechanic, and neither is a camera.

The test for whether an interaction is real: **can the number be wrong in a way
that is physical?** Tapping "5" of four options cannot. Arriving at a thing
carrying five stars when it wanted six can -- it does not take them, and you
walk back.

Rules that came out of rebuilding it as gather-and-deliver:

- **Make the quantity be the object, and let the arithmetic fall out of what
  objects are worth.** One verb -- walk -- gives counting (stars worth one),
  addition (cards worth their face), difference (spare fins against sockets
  already filled) and constrained sums (scoops of 2 / 1 / 3) with no second
  mechanic anywhere.
- **Check that the world cannot force a mistake.** The cards lie across the
  only path to the place that wants them; swept up on contact, every route
  arrives over the target and there is no winning move. Anything with spares
  has to be taken deliberately. `you_cannot_be_forced_to_pick_up_too_much`
  adds up what is unavoidable and compares it to what is asked -- it found a
  trap I would have shipped.
- **Let the count set the size of the world, not the other way round.** The
  first layout fixed the gaps and squeezed however many things were wanted
  into them, so the more there were to count the harder they were to count one
  at a time. Backwards. Now a world wanting nine stars is a longer walk than
  one wanting three.
- **Draw every quantity one way: pips in rows of five, numeral alongside.**
  Pips alone teach no digits; a digit alone means nothing to a non-reader.
  Together the digit is labelled by the amount it names. Size the block to
  whatever it sits on -- laying pips out rightwards from an origin ran a card
  worth five off its own edge and dropped the numeral into the night sky.
- **Hang a label off the thing's own height, never a fixed one.** A constant
  put the gas chamber's pips behind the gas chamber's pipe.
- **Repaint, then flash.** `paintProps` replaces the node a flash animation
  sits on, so flashing first throws it away in the same tick -- the same bug
  the console had with its explanations.

**Failure has to be a mess, not a verdict.** Too many handed back onto the
ground where they were; too much in the tank fizzes it to nothing. Both cost a
stroll and neither says anybody was wrong.

### A theme painted on a worksheet is still a worksheet — 31 Dec

Built the owner's rocket mission as a ten-sheet console with a fuel gauge. He
looked at it: *"i have no idea what you built... its a list of reading long
paragraph and clicking on no. on several screen."* He wanted a character walking
about a scene, finding things.

**The tell was there before he said it** and it is the same tell as the shelf
count: every screen ended in a verdict and began with prose. When a design can
be described as "a step, then a step, then a step", it is a worksheet whatever
is drawn on it. **Make the unit a PLACE, not a step.**

Three rules that came out of the rebuild and apply to anything built for the
four-year-old:

- **Make "no reading" a test, not an intention.**
  `a_child_is_never_shown_a_paragraph` refuses over 80 characters or more than
  one sentence, and it failed on three of my own lines the first time it ran. A
  rule nobody can breach by accident is the only kind that survives.
- **Pick the one constant that makes a puzzle always finishable, and nail it.**
  The gas chamber's vinegar is always worth 1. That single fact is the whole
  solvability proof -- with a 1 in the set no sequence of taps can strand a
  child above zero and below the line -- and it replaces a search.
- **Anchor coordinates where the meaning is.** Ground at `y = 0`, up negative,
  no `Y()` helper. The draft that converted through one drew two shapes pointing
  down through the floor. And set zoom by **pixels-per-metre**, not a fixed
  viewBox: fixing the width ballooned the sky on a phone, fixing the height
  zoomed in to a single prop.

**Gate it by playing it.** `scripts/check-quest.mjs` drives a real headless
Chrome over CDP (`--remote-debugging-port` + node's global `WebSocket`), walks
the character to every prop in three worlds, solves what it finds and flies the
rocket -- then plays a fourth deliberately wrong, because the failure a child
will actually hit has to recover. It skips itself where there is no Chrome
rather than blocking a deploy. It found four bugs no Rust test could reach,
including `?day=` being ignored so the archive served the wrong world.

### Play it, do not read it — 31 Dec

`/mission` is ten steps with state carried between them, done on the owner's
floor with a paper rocket. Three of its bugs were invisible to inspection and
fell straight out of *simulating a player*, which is now the standing way to
check anything with a flow through it.

**Write the simulation before you trust the design.** `scripts/check-mission.mjs`
flies every mission two ways:

- **sensibly** — always the biggest burn that does not overshoot. If this
  cannot land, the design is broken.
- **recklessly** — fill the cup to the brim, never learn. This does **not**
  assert a landing: a pure brim-filler provably cannot land on most missions,
  because from a checkpoint it just overshoots to the same checkpoint. Asserting
  it lands is testing a strawman. It asserts *nothing breaks* — no negative
  resource, nothing off the board, never a state with no legal move.
- and a **random child**, seeded. This one must land, because a mission a child
  cannot stumble into is too fiddly for the person it was built for.

**The flaw only the simulation could find.** The first rule was that an
overshoot cost the fuel *and* sent the rocket back. Reading it, that is
obviously fine. Flying it: 141 scoops spent to travel 15 spaces, 94 wasted,
five trips to the kitchen — a child sitting on a checkpoint overshooting over
and over, punished twice for one mistake. **Print the trace, do not just assert
on the outcome**; the pattern in the log is what names the problem.

Two traps either side of it:

- **Bound a generated number on both sides.** The cup was picked from its upper
  bound only (`2*cup < moon`, so three burns are needed) and the lower bound
  was never written, so a Moon at 18 could draw a cup of 3 and nine spaces of
  reach. Every generated quantity needs both the thing that makes it
  interesting *and* the thing that makes it possible.
- **A page that re-renders after an answer throws the answer away.** The
  console called `render()` from its `done()` so the gauges would move;
  `render()` rebuilt the sheet, which built a fresh `why`, so the explanation
  was appended and discarded in the same tick. Keep handles on the few things
  that change and refresh those in place.

**And drive the real browser.** Chrome headless over CDP (`--remote-debugging-port`
plus node's global `WebSocket`) clicks through all ten steps and screenshots
them. That is what caught `shot.across` — the field `/play/hop.json` returns is
`clears`, and a silently-undefined property renders as nothing rather than as
an error.

#### Where the story plugs in, for whenever he brings one

He is writing it and asked to be told when we are ready to integrate. The
seams that exist now, so the answer stays honest:

| the story will want | what it already has |
|---|---|
| a character who is *you* | `Character`, in a link |
| a gap to cross, an angle to pick | `Hop`, closed-form, with a landing |
| "that one was unfair" never happening | the clearable guarantee, to be written as `every_gap_the_story_sets_can_be_cleared`, in the shape of `every_puzzle_has_an_answer` |
| beats that cause each other | `ladder.rs`'s 131 edges, needing but/therefore |
| an A side and a B side | `shapes::fourier` and `physics::oscillator` |

**The guarantee to write the moment levels exist, before any level does:** a
gap the story sets must be clearable with the puffs it grants. A level that
cannot be beaten teaches a child the wrong lesson about themselves, which is
the same reason `every_puzzle_has_an_answer` was built before the gate toy.

**Do not invent the story.** He is writing it, and a story invented here would
have to be unpicked.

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

### Phase 4 — the rabbit hole · **PULLED FORWARD, do straight after phase 1**

Reordered 2026-12-17: the four-year-old finished his lesson and **asked to learn
more**, and there was nothing there. A dead end at the exact moment a child
wants to continue is the worst thing on the page — worse than a grey palette,
worse than a thin pool. His father asked for it to be *more creative*, not
merely more rounds.

11. **Practise more.** Finishing early leaves nothing. Reseed from the day *plus
    an attempt number*, which keeps attempt 0 replayable for ever. Do this one
    first of the three.
12. **Explore by topic.** Let somebody who liked one idea follow it, instead of
    waiting for the date to come round again. For the kid track this wants to be
    a *picture* menu, not a list of words.
10. **The archive.** `?day=` already replays any date exactly — surface it. The
    owner comes back to fifteen days he did not see and there is currently no
    way to reach them.

"More creative" is the open part and deserves real thought rather than a
`?attempt=` parameter. Some directions, none settled: a next thing to learn
offered *as a picture* at the end instead of a dead stop; a short chain of
related lessons so finishing one opens another; something collected or built up
across a session that is visible and pleasing; a two-player round a parent and
child can do together. Judge each by the same rule as always — would somebody
understand something afterwards that they did not before — and not by whether it
feels like a game.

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

### Phase 6 — friendliness, and then other people

Added 2026-12-17 on the owner's instruction for the thirty-hour stretch: *"work
on recursively improve, the ui, the user friendliness, maybe smartly approach
the way to attract other users to it whatever can be done"*. This replaces the
old "outside traffic is a someday" rule, which is now struck through below.

16. **User-friendliness, measured against one person.** Not an abstraction: the
    test is a four-year-old holding a phone with a parent beside him. Can he
    start without being told what to tap? Does any round need explaining? Can he
    get back, or try again, without reading? Walk the whole path — front door,
    door choice, six rounds, the end — and remove every step where the answer is
    no. **A round the parent has to explain is a round that failed.**
17. **Then the adult path.** Different reader, different friendliness: an adult
    arriving cold should know within three seconds what this is, what it costs
    (nothing) and what they get. The hook and the first figure do that work.
18. **Attracting other people, cheaply and honestly.** Only after the above, and
    only within the standing constraints: **nothing that costs money, nothing
    that tracks anybody, no accounts.** That rules out most of what "growth"
    normally means and leaves the honest parts:
    - A lesson is already a *permanent URL* (`?day=`). A page worth sending to
      one friend is the whole strategy; make a lesson shareable as itself.
    - Server-rendered title and description per lesson, so a pasted link shows
      what the lesson teaches rather than a bare domain. This is real work and
      costs nothing to run.
    - The page currently needs JavaScript to show anything. Something
      meaningful in the HTML would be both more robust and more findable.
    - Being genuinely good at one searchable thing beats being vaguely present
      at many. "Why is the bell curve bell-shaped" is a better claim than
      "maths practice".

    What is still forbidden: analytics, trackers, a mailing list, an account, a
    paid anything. If a growth idea needs one of those, it is the wrong idea for
    this site.

### Always, alongside

- **More lessons.** Each is roughly 80 lines and extends the no-repeat cycle by
  a day. ~~Level 1 of the kid track is the thinnest pool and takes priority.~~
  **Stale — corrected 2026-12-21.** The pools are level now (19 / 20 / 20 kid,
  21 grown) and the queue is no longer a judgement call: build what
  `ladder::TO_BUILD` says, shallowest derived depth first, on the dated schedule
  above. Raise `POOL`, add the arm to `lesson()`, and the test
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
- ~~Outside traffic is a *someday*.~~ **Changed 2026-12-17.** The owner asked
  for the thirty-hour stretch to go on "the UI, the user friendliness, maybe
  smartly approach the way to attract other users to it". So traffic is in
  scope now — see phase 6. It is still last of the six, because a page nobody
  should visit yet is a page not worth advertising, and nothing here may cost
  money or track anybody.

### Step B is done (2026-12-27); how step C must work

`ladder::rungs()` returns fourteen balanced rungs, derived from the depths and
named by landmark. `TO_BUILD` emptied on 24 December, so step C is unblocked
and is the next visible change.

Already built and tested in `lessons/src/ladder.rs`, do not rebuild:

| function | what it gives |
|---|---|
| `rungs()` | the fourteen rungs, each with its depth span, landmark and slugs |
| `height()` | how many rungs there are |
| `lesson_told(day, rung, attempt, picture_told)` | the lesson a rung serves, in the register asked for |
| `menu(day, rung)` | everything on a rung, as tiles, in the rung's order |
| `top_for_a_non_reader(day)` | the highest picture-told rung, derived — currently 12 |
| `readingless(slug, day)` | which register a lesson is written in |
| `build_by_slug(slug, day, attempt)` | a lesson from whichever shelf defines it |

**The measured fact that decides step C's shape:** the reading register already
tracks the rung (`cargo test -p lessons the_register_of_each_rung --
--nocapture`). Rungs 1–10 are about nine-tenths picture-told; 11 and 12 mostly
prose; 13 and 14 prose only, which is correct. So **step C reinterprets the two
shelves as register rather than deleting them** — they were standing in for
difficulty, which they never measured, and the rung carries that now. No new
table and no per-lesson annotation.

Selection is asymmetric and `lesson_told` already implements it: a prose reader
placing low is served the picture-told version (same mathematics, plainer
words), while the picture-told door is capped at `top_for_a_non_reader`. Do not
add a fallback in the other direction, and do not loosen
`a_child_is_never_handed_a_readers_lesson` — it checks the served lesson
against the kid shelf directly rather than through `readingless`, because
asserting through the helper the code uses would make the two agree by
construction and prove nothing.

So step C is:

1. `Daily.kid_level: u8` becomes a rung; the other door gains its own rung.
   Both call `lesson_told` — one function, two readers.
2. `kid_menu` / `grown_menu` become `ladder::menu(day, rung)`.
3. `day.json` carries the rung, `height` and the cap. `learn.js` keeps a rung
   per door in `localStorage` instead of `kidLevel`, and the run-of-three dial
   moves the rung. Migrate a stored level: 1 → rung 1, 2 → rung 4, 3 → rung 7.
4. `home.html`'s three hand-written `BANDS` are replaced by the real rungs.

A low rung holding a prose-only lesson (`bits` on rung 1, `and-or-not` on 2,
`xor` on 4) is **not a bug**: the mathematics is reachable there and the
picture-told account is simply not written yet. That is the content queue for
after steps C to G, in the same way `TO_BUILD` was the queue of holes.

### Round shapes beyond tap-one-of-four — owner direction 2026-12-27

*"the visual is not very appealing, the kid doesn't care for the constantly
clicking the 1 of the 4 answers as the option some variation and some
interactivity would help there, something that teaches the animation it relies
on, same on the shapes too its all plain and repeating"*

Two of the three were answered the same day:

- **figures arrive instead of being there.** Each renderer marks the elements
  that are events and gives each an `--i`; the stylesheet staggers on it. The
  order is the teaching, so nothing is authored per lesson and all 124 gained
  it at once. See the comment block at the end of `learn.css`.
- **the counting round.** `Round::count` + `countBench`: the figure's dots are
  the buttons, there is no wrong tap, and the round is finished by having
  finished counting. In `how-many` and `altogether` so far.

**What is left, in order.** Each is one round shape, end to end — Rust
guarantee, page, and a `check-figures.mjs` verifier that drives the gesture, in
that order. The guarantee comes before the toy; that rule has now caught real
bugs three times.

| | shape | gesture | lessons it serves | the guarantee Rust must hold |
|---|---|---|---|---|
| 1 | ~~**place**~~ | **done 2026-12-28, `de3b33b`**, in `number-track`. Still to spread to `hops`, `counting-on`, `nearest-ten`, `middle`, `between-any-two`, `negatives` | `Round::place` + `placeBench`; guarantee is `Visual::ticks` |
| 2 | **share** | drag things into groups until each is equal | `sharing`, `grouping`, `remainders`, `fraction-of`, `ratio` | the amount divides as the round claims, remainder included |
| 3 | **count a subset** | touch only the empty ones, or only the ones left | `fill-the-frame`, `take-away`, `bonds-to-ten` | the subset exists and is non-empty in the figure as drawn |
| 4 | **order** | drag three or more amounts into order | `biggest`, `compare`, `compare-fractions` | no two items are equal, so the order asked for is unique |

#### What the placing round added to these rules, 2026-12-28

**A verifier that is never reached looks exactly like a verifier that works.**
Both sabotage tests for the placing round came back clean, and not because the
checks were right: a three-day window contained no placing round at all. The
brief already said this about the construction round and it still happened. So:
**every new round shape is fetched BY NAME in `check-figures.mjs`, on the same
day it is written**, not left to the rotation. `build-xor`, `number-track`.

**A guarantee that mirrors the renderer has to be checked from both sides.**
`Visual::ticks` copies the thinning in `drawLine` — past about two
dozen the line keeps every second, every third, every thirteenth tick. A copy
drifts. The Rust side refuses a target on a tick that was thinned away; the JS
verifier drives the real renderer and refuses the same thing, so the two cannot
quietly disagree. Sabotaging the renderer's thinning alone is caught.

**Look at the round before believing it teaches anything.** The first draft
drew the target bead in `Subject` and the rest in `Quiet`. It passed every
test, and it gave the answer away: one blue bead among grey ones is findable by
a child who cannot read a numeral, which is the exact shortcut the round exists
to close. **A new round shape should be screenshotted and asked one question:
can this be got right without doing the thing it is testing?**

**The "way out" rule has an exception, and it is about the ANSWER.** The build
and counting benches need "move on" because they can be abandoned half-done
with nothing decided. A placing round is settled by its first touch, so it can
never trap anybody, and a skip button would only offer a way to not answer.
The test is not "does it have an escape" but "can a learner get stuck here".

Rules that apply to all of them, learned from the two that exist:

- **No gesture may have a wrong move.** A counted dot is inert; a mis-placed
  marker slides back. Being wrong belongs to the answer, not to the hand.
- **Every one needs a way out beside it** — the bench and the counting round
  both carry "move on", which records neither a win nor a mistake. A round with
  no button on it is a trap.
- **Pass what the bench needs as arguments.** `countBench` originally read the
  page's globals for the voice and the checker fell over on it at once. A seam
  a checker cannot cross is a seam no test can cross.
- **One vocabulary of motion.** A dot you count reuses the same `arrive`
  animation as a dot the page counts for you. Do not invent a second.

**The third item — "the shapes too, all plain and repeating" — is not answered
yet.** Half of all figures drawn are dots (28,524 of 58,875 on the last sweep),
and there is no renderer that draws a *shape*: `area` and `perimeter` are told
in squares, and symmetry, which wants a shape to fold, is still unwritten. This
is the strongest case yet for the seventh figure kind the brief has been
holding off, and it should be a polygon — a shape with edges, vertices and an
optional fold line — not a clock face.

### The recipe — owner idea, 2026-12-28

> *"game idea for kids / build a cake recipe (other similar ideas), / pick 4
> cherries from tree, get 30 gm or flour, mix 100 ml of water / a single game
> is concentration of multiple concepts"*

#### Why this is different from everything else here

Every lesson on the site is an EXERCISE: here is an idea, here are six
questions about it. A recipe is a TASK. The maths stands between somebody and
something they want, which is the only way measurement is ever actually
learned — nobody learns grams by being asked about grams, they learn
it because the cake needs thirty of them.

It is also the first thing here with a GOAL that is not mathematical. The
reward is the cake. That matters for the same reason the hoard had to be made
of place value rather than stickers: the motivation and the mathematics should
be the same object wherever possible, and where they cannot be, the
mathematics should at least be in the way of something wanted.

#### What it is, architecturally — not a new engine

**A recipe step is a round shape that already exists, with a target and a
story on it.** This is the whole reason the idea is affordable:

| step | what it is underneath |
|---|---|
| pick 4 cherries from the tree | the counting round (`Round::count`) |
| 30 g of flour | `Round::place`, generalised off the number line onto a graduated vessel |
| 100 ml of water | the same gesture, a different vessel |
| half the sugar | the same gesture, read as a fraction |
| twice the raisins | the same gesture, read as doubling |

So a `Recipe` is **an ordered list of steps, each one a round, plus a line of
story and a picture of what you are making**. The "concentration of multiple
concepts" is not something to engineer: it falls out of letting consecutive
steps be different round shapes.

**Do the gestures first and the recipe costs very little. Do the recipe first
and every gesture gets reinvented inside it.** This is the argument for keeping
the agreed order (fill-in, then match) before building this.

#### What it needs that does not exist yet

1. **A graduated vessel — the eighth figure kind.** A container with
   tick marks and a fill level. One renderer serves a measuring jug (ml), a
   kitchen scale (g), a thermometer, a ruler. Same shape of work as the
   polygon: a description, a renderer, a Rust guarantee, a checker verifier.
2. **Units.** Nothing on the site carries a unit today; every number is bare.
   `measuring` exists as a lesson but is told, not handled. A quantity with a
   unit is a small type, and captions need it.
3. **A target gesture off the number line.** `Round::place` currently requires
   `Visual::Line` and proves the target sits on a tick the renderer really
   draws (`Visual::ticks`). The same guarantee generalises directly: the
   vessel must draw a graduation at the target. **Reuse `ticks()`, do not write
   a second one.**

#### The guarantee a recipe must hold

Every step must be reachable with the tool offered, and the whole recipe must
be completable:

- the tree holds at least as many cherries as the step asks for
- the scale's range includes the target and draws a graduation there
- the jug's graduations include the target
- no step asks for something a previous step consumed
- and the recipe has at least two steps using DIFFERENT concepts, or it is a
  lesson wearing an apron

That last one is the one worth enforcing in Rust, because it is the one that
would quietly stop being true as recipes get written in a hurry.

#### Other similar ideas, since he asked for them

Each is a goal with measurement in the way, and each concentrates a different
cluster:

- **Shopping with coins** — money, totals, change, "have I enough?".
  Serves `money`, `altogether`, `difference`.
- **Planting a garden bed** — rows and columns, so the bed IS an
  array. Serves `arrays`, `area`, `multiply-by-ten`.
- **Laying the table for six** — one-to-one correspondence, the
  foundation under counting. Serves `matching`, `sharing`.
- **Building a den** — lengths that must add up, and a plank that is
  too short. Serves `measuring`, `perimeter`, `difference`.
- **A journey on a map** — distance and time, and arriving when you
  said you would. Serves `number-track`, `hops`, `counting-on`.

Cooking is the right FIRST one: the quantities are small, the units are the
two a child meets earliest (grams and millilitres), and a cake is a thing a
four-year-old already wants.

#### The grown-up half, asked for the same day

> *"similar puzzle for the grownups too"*

Same structure — a goal with mathematics in the way, several
concepts in one sitting — but **the gesture has to change, and that
is the whole design question.**

A child touches quantities because quantity is the thing being learned. An
adult does not need to touch thirty grams. What an adult needs is to find out
that their intuition is WRONG, in a specific and nameable way. So:

> **The grown-up gesture is: commit to a guess, then see what it actually
> was.** The gap between the two is the lesson, and it is a lesson nobody
> forgets, because they put their own number on it first.

That is `Round::place` with the stakes moved rather than a new mechanism: no
right or wrong, a slider you must move before the reveal, and then the truth
beside your guess. Predicting before being told is the difference between
reading an answer and having one corrected.

It also explains why the PLAY generalises upward better than it looks. For a
four-year-old a handle is a manipulative; for an adult the same handle is a
model to poke — move the rate and watch the total — and
the only thing that needs adding is a consequence attached to the handle
rather than a caption.

**First grown-up task, recommended: the positive test result.** Natural
frequencies, and the most famous "everybody gets this wrong" in mathematics.
A test is 99% accurate, the disease affects one in a thousand, your result is
positive — how worried should you be? Almost everyone says about
99%. It is about 9%. Chosen because:

- the goal is not mathematical (*should I be worried?*), which is the whole
  point of the form
- it needs **no new figure kind**: a natural-frequency tree is a grid of dots,
  and `Dots` already draws one
- `natural-frequencies`, `bell-curve` and `expected-value` are already on the
  ladder, so it concentrates lessons that exist
- the reveal is visceral. You said 99 and it was 9, and you will not need
  telling twice

**Others, in rough order of how often an adult actually faces them:**

- **Is this "0% interest" offer free?** — percentage, ratio,
  compounding. Nearly everybody has made this decision and very few have done
  the arithmetic. Note it is also the owner's own domain, so take care it
  teaches rather than demonstrates.
- **Take the bet or not** — expected value against a payout designed
  to feel generous.
- **How long will this take at this rate?** — `big-o` and
  `logarithm`, by way of a thing that is fine at a thousand rows and hopeless
  at a million.
- **Which average is lying to you?** — mean against median on a
  salary distribution, where both numbers are true and only one is honest.

#### Where the grown-up track is going: things that WORK

> *"adult can go on and make a rotating engine, push a boulder of a cliff with
> proper force application etc"*

A third gesture class, and the most powerful of the three:

1. **Child:** touch the quantity. Counting, placing, filling.
2. **Adult, estimating:** commit to a guess, see the truth beside it.
3. **Adult, building:** set the parameters, and find out whether the thing
   WORKS.

Three is different in kind. The maths is not checked, it is *necessary*: get
the force vector wrong and the boulder does not clear the ledge. There is no
tick, no cross and no marking — the world simply does or does not do
what you wanted. That is the strongest feedback available anywhere in
teaching, and it is why this is the right destination for the grown-up track.

It is also where the owner's own stated goal points (simulations, graphics, an
engine), so the grown track and his own learning path are the same path.

##### The insight that makes it affordable: THE HANDLE IS THE CRANKSHAFT

The obvious reading is "we need an animation loop". **Resist it.** This site
has no clock at all — every moving thing on it is static SVG plus a
CSS keyframe — and adding one would be the largest change ever made
here.

It is also not needed, because for almost all of this the ANIMATION IS NOT THE
LESSON:

- **The engine.** An engine animated at sixty frames a second teaches less
  than a crank you turn by hand. Make the handle the crank ANGLE: move it, and
  the piston moves. The relationship between angle and position is sine and
  cosine, felt directly. Turning it yourself is better pedagogy than watching
  it spin, because you control the rate and can stop at the interesting part.
- **The boulder.** Do not animate the flight. Set the angle and the force, and
  draw the WHOLE ARC at once. Change the angle, the arc changes, and the
  family of arcs is the thing worth seeing. An animation shows you one arc
  slowly; a handle shows you all of them.

So the first simulations cost very little: they are `play` handles whose
caption has been replaced by a consequence. **Add the clock later for delight,
never for understanding, and only once something genuinely needs time in it
(a collision, a race, an orbit).**

##### How it scales, which is a different story from the figures

The figures scale because there is one renderer per KIND. Physics cannot work
that way — but it does not need to, and for a good reason: there are
not many laws.

- **a point mass under forces** — the boulder, projectiles, springs,
  orbits, friction
- **a rigid body rotating** — the engine, gears, wheels, levers

Two solvers cover an enormous amount of school and first-year mechanics. The
small number is not a convenience, it is the physics. So the rule is: **a new
simulation is new PARAMETERS, not new code. If it needs a third solver, say so
out loud and justify it.**

##### Where the guarantee lives, and the trap

Today's rule is that a guarantee which mirrors JS has to be checked from both
sides, because copies drift (`Visual::ticks` against `drawLine`). A physics
step function implemented in both Rust and JS would be that trap at ten times
the size.

**So do not simulate in Rust. Solve it.** For the mechanics worth teaching the
answer has a closed form — projectile range, time of flight, crank
and piston position — so Rust can prove *a setting exists in the
offered range that clears the ledge* analytically, without stepping anything,
while the page draws the arc. The guarantee comes before the toy, as always,
and here it is cheaper than the toy rather than more expensive.

If a simulation ever genuinely needs stepping on both sides, that is the point
to consider WASM, and the point to weigh it against the project's standing
refusal to own a build step. Not before.

#### What the matching round settled, 2026-12-28

Both shapes he named are now built. What came out of the second one, that the
first did not teach:

**A matching round is not four questions stacked up, and the difference is
worth defending.** Every other round here shows ONE picture. This is the only
shape that asks what tells two pictures APART. Reading a number off a picture
is counting; deciding THIS picture and not that one carries it is comparing.
If a future matching round could be answered by looking at each row on its
own, it has lost the only thing it has that the four-button round does not.

**Elimination is the method, not a cheat.** With four rows, pairing the three
you are sure of leaves the fourth. That is the round working. It is also why
three rows is the floor in Rust and two is refused: with two there is nothing
to rule out.

**Two rows must never be swappable, and that needs TWO checks from opposite
ends.** Same label on two rows = two labels fit one picture. Same picture on
two rows = two pictures fit one label. Both mark a correct answer wrong, which
is the one failure a child can neither argue with nor learn from.

**Compare pictures with the tones stripped out.** `bare()` in `tests_support`
runs the real serialiser and removes every `"tone":"..."`, because tone is
what a figure MEANS and not what it shows — two pies both
three-quarters shaded are one picture to somebody matching them, however
differently they are coloured. Built from the serialiser rather than a second
hand-written description, so a figure kind added later is covered the day it
is added and no copy exists to drift. The `ticks()`-against-`drawLine` lesson,
applied before it could bite.

**A round that can only END by being correct is better than one that marks.**
A wrong join marks both cards and leaves them in play; the round is over when
every row is joined. So the screen can never finish in a wrong state, the
finished table is always the true one, and `onDone(wrong === 0)` is the only
place the mistake is remembered. Fill does the same thing by always dropping
the right number into the gap. **This is now the house style for a new round
shape: the page shows the truth, the score remembers the attempt.**

**The level-1 ledger must learn every new shape, and this is not tidiness.**
`subitise` now draws ten-frames in two different round shapes in the same
lesson, from two shuffles that overlap. The check that two rounds sharing a
figure cannot have two answers had to be taught to read matching rows, or the
2026-12-17 trap would have been rebuilt inside a single lesson. **Any new
round shape that carries figures: extend that ledger in the same commit.**

**The limit of the check, which matters most for matching.** `well_formed`
refuses two rows that are the SAME figure. Nothing in Rust can refuse two that
merely LOOK the same. `symmetry`'s isosceles triangle had sides of 4, 3.77 and
3.77 — six per cent off equilateral, indistinguishable beside the
equilateral row, and a reasonable answer would have been marked wrong. It had
also been unfair in its own choice round all along, where "3" was a perfectly
defensible answer to a triangle that looks equilateral. **Every matching round
gets looked at before it ships, and a near-regular figure is near enough to
regular to be wrong.**

**And the proof the shape was built right:** the second matching round, on the
grown track, cost a table of four shapes and a prompt. No new bench, no new
figure kind, nothing in `lib.rs`. That is the bar for the next round shape
too.

#### Two harness traps that cost a screenshot each

Neither is a product bug, and both will happen again.

**A scratch page's script must be wrapped in an IIFE.** `learn.js` declares
`app` (and more) with `const` at top level. A second top-level `const app` in
a later `<script>` is a PARSE error for that whole block, so it never runs,
nothing renders, and the screenshot comes back blank with no error anywhere —
`window.onerror` set inside the same block was never installed. Second time
this exact trap has cost a screenshot (the first was a variable named `s`,
which collides with `figure.js`'s SVG helper).

**Headless Chrome ignores `--window-size` for the viewport.** It crops the
IMAGE to that width while laying the page out at whatever it likes (526px when
asked for 430). A column sitting past the crop looks deleted. To test a narrow
screen, force it: `document.body.style.width = '360px'` and measure
`getBoundingClientRect()`, rather than trusting what the picture shows.

**And the real bug those two were hiding, which no figure check can ever
catch:** a grid column holding a full-width SVG refuses to shrink below the
figure's intrinsic width, so on a 360px phone the whole label column laid out
past the right edge — rendered, focusable, correct, invisible. The fix
needs BOTH `grid-template-columns: minmax(0, 1fr) auto` on the track AND
`min-width: 0` on the item: they fix two different refusals (the column's
minimum, and the item's), and either alone leaves it broken. **Check any new
two-column layout at 360px before shipping it.**

#### The risk, stated plainly

A recipe is the most tempting thing in this repo to hand-build, and a
hand-built one would be the nicest single screen on the site and the last one
anybody ever wrote. **If writing the second recipe is not three or four lines
in a table, the design is wrong** — same test the play had to pass.

### Settled by the owner, 2026-12-27 (late) — PLAY BEFORE QUESTIONS

Given after the four items above were finished and live, in his words:

> *"on the subject both grownup and child, it immediately jumps to question,
> let it be an interactive shell with slider, buttons clicker etc that gives
> the understanding of the subject and then moves to the question, my kid like
> few where he had to touch the screen, he is very akin to match the following,
> fil in the missing part kind of thing"*

**This outranks everything else, including the remaining round shapes.** It is
the most serious thing anybody has said about this site, because it is not a
complaint about a feature — it is that the shape of a lesson is wrong.

#### Why he is right, stated so no session argues with it

A lesson today is: title, hook, `idea` (two or more paragraphs of prose), then
six questions. The claim written all over this repo is that the teaching lives
in the `idea` and the `why`, and that the questions only check it.

**For a non-reader that claim is false.** He cannot read the `idea`. What
actually reaches him is: a picture, and a question about it. So for the reader
the lesson teaches and then asks, and for the four-year-old it *only asks* —
which is exactly what he said. The `idea` being well written does not help; it
is addressed to somebody else.

So the principle, and it is not a feature request:

> **The play IS the idea, for somebody who cannot read the idea.**

Not a warm-up, not a reward, not a toy bolted on the front. It carries the same
load the prose carries for a reader, and it is judged the same way: does
somebody understand something afterwards that they did not before?

#### What it must not become

**Not 124 hand-built toys.** The whole architecture is that a figure is a
DESCRIPTION and a renderer draws it, which is why all 124 lessons gained
animation, a restyle and a gleam in one pass each. A play authored per lesson
would be the first thing here that does not scale, and the fiftieth one would
be written badly or not at all.

So a play is **a figure plus a handle on one of its numbers**: the same
`Visual` the lesson already draws, plus which number the handle moves, between
what and what, and one line to say at each setting. That is three or four lines
per lesson, it is checkable in Rust like everything else, and a new renderer
gets playable for free.

**Slider AND steppers.** He asked for "slider, buttons clicker" and both are
needed for different reasons: a slider is how you *sweep* and see a trend, a
stepper is how you go up by exactly one, which is the whole of early number.
A four-year-old also cannot drag precisely, so steppers are the accessible
path and the slider is the discovery one.

#### The two round shapes he named, which jump the queue

He named them because the child actually likes them, which outranks my
ordering by how many lessons they serve:

| | shape | gesture | the guarantee Rust must hold |
|---|---|---|---|
| **match the following** | pair left to right by touching one then the other | the pairing is a bijection: every left has exactly one right, no item appears twice, and no two pairs are interchangeable (two identical rights would make a "wrong" answer correct) |
| **fill in the missing part** | touch the piece that belongs in the gap | the gap has exactly one piece that fits, and the pieces offered include it |

`place` and `count` already exist. `share` and `order` from the earlier table
move behind these two.

#### Order of work

1. **The play**, generic, with the first handles: `lit` on a ten-frame,
   `shaded` on a pie, a marker sliding on the line. Those three cover most of
   what the kid track draws.
2. **Fill in the missing part** — closest to what he already likes,
   and `number-track` already asks it with buttons, so there is a direct
   before-and-after.
3. ~~**Match the following.**~~ Done 2026-12-28 (`70b0d85`), in `subitise`.
4. More handles: a shape that grows, a bar, a curve's parameter.

Everything in the 27 Dec list above is done and live (`185f434`, `963e131`,
`de3b33b`, `911fe20`). The ladder stays stood down.

### Settled by the owner, 2026-12-27 — this governs 28 to 31 December

Asked directly, answered directly. These four **outrank the dated ladder
schedule above**, which is now explicitly deferred.

**1. The four remaining run-days go on the look and feel, not the ladder.**
Steps C, E, F and G are pushed past the 31st. The ladder's foundation is built,
tested and inert, and its visible payoff is about one day's work whenever it is
picked up again — so it loses nothing by waiting, and the thing the owner
actually noticed wins. **Do not start step C before the four items below are
done**, however tempting it is on a morning when the ladder looks like the
tidier job.

**2. "Plain and repeating" meant both, and the restyle comes first.** The six
renderers are correct but thin — flat fills, four muted tones, no weight and no
character — and there is also no renderer that draws a shape. Order:

| | | |
|---|---|---|
| a | ~~**restyle all six renderers**~~ | **done 2026-12-28, `185f434`.** See "What the restyle settled" below |
| b | ~~**a polygon renderer, the seventh kind**~~ | **done 2026-12-28, `963e131`.** `Visual::Shape` — corners, side labels, fold lines, an optional clipped unit grid. See below |

A half-applied restyle is worse than none: six renderers restyled inconsistently
reads as a bug. Do all six in one pass or none of them.

#### What the restyle settled, 2026-12-28 — four rules, not one change

All six went in one pass, as required. What is worth carrying forward is not
the pixels but the four rules the pass produced, because the next renderer
(the polygon, item b) has to obey them or it will be the odd one out.

**One. There are still four meanings. `edgeOf` and `washOf` are how one is
drawn, not a fifth.** Both live beside `toneOf` in `figure.js` and both are
derived from `var(--tone)`, so a repaint that changes the four values changes
these with no line of its own:

- `edgeOf(t)` — the meaning as an EDGE, 74% of the tone mixed toward a warm
  brown. A filled shape with a rim sits *on* the page; without one it is a
  stain on it. Darkened toward brown rather than black so a rim never reads as
  soot on the warm ground.
- `washOf(t, pct)` — the meaning as GROUND. An empty place on a ten-frame is a
  *place*, "nothing here yet", and drawing it as bare paper made it a hole: a
  figure saying "four of ten" only ever showed the four.

**Two. Every stroke added has to say something the flat version could not.**
That was the test each change had to pass, and it is the reason the restyle is
teaching rather than decoration:

| the bar's track | a short bar is visibly a small SHARE, not merely short |
| every fifth tick taller | how anybody reads a ruler: find the long mark, count on |
| the ring under a marker | it marks a PLACE, it is not a dot that happens to sit there |
| the pie's crust | twelve slice edges on bare background look like a broken plate |
| the plane's origin dot | every arrow starts there unless it says otherwise |
| the curve's shadow | the curve stops belonging to the grid it is drawn on |
| the dot's rim and gleam | a bead a hand could pick up; a child reaches for a *thing* |

**Three. A figure is drawn into a viewBox and then stretched to the sheet's
width.** Right for a ten-frame, absurd for a pie: on a phone it became a dinner
plate taller than the question above it, and every stroke scaled up with it, so
a 2.5px crust rendered as a tyre. `figure.fig svg` now carries
`max-height: 340px`, which letterboxes the square kinds and leaves the wide
ones alone. **Any new renderer with a roughly square viewBox inherits this and
should be eyed at full width before shipping.** This was found by looking, not
by a test — see rule four.

**Four. State that a stylesheet depends on must be proved, not remembered.**
The gleam is shown by `circle.lit + ellipse.gleam`, never by the renderer. That
sibling rule is what makes a dot a FINGER fills gleam exactly like a dot the
page fills, with the counting bench knowing nothing about gleams — one
vocabulary enforced by the stylesheet instead of by two bits of code agreeing
to remember. It is also silently fragile: slip any element between a circle and
its gleam and every lit dot loses its gleam, or, through the `:not`, every
*empty* dot gains one, which is a figure that lies about how many are filled.
So `check-figures.mjs` now proves the adjacency, and its NaN sweep covers
`fill`, `stroke` and `transform`, which the restyle made computed for the first
time. Both proved by sabotage before being trusted: 11,616 and 3,577 problems
reported, zero when restored.

#### The seventh kind, 2026-12-28 — what it is for and what it does not do

`Visual::Shape { pts, sides, folds, grid, tone }`. Corners in order, the last
joining back to the first. Deliberately NOT width-and-height: a rectangle's
perimeter has a formula and the formula hides the idea, while a shape with a
bite out of it has no formula and has to be walked.

**It is already wired into `perimeter`, which is what it was built for.** That
lesson used to draw a solid block of dots and then ask how far it is round the
EDGE, and then spend a whole round's explanation undoing the confusion its own
figure had caused. It now draws an outline with every side labelled, over a
clipped unit grid so the squares are still there for the round that holds area
and perimeter side by side.

**`area` was deliberately left on dots, and this is not an oversight.** Do not
"finish the job" by converting it. Its figure is an array of countable things,
which is what its own argument leans on (`{w} in every row and `{h}` rows, so
you may multiply) and what its prerequisite `arrays` teaches. Perimeter's dots
were wrong because they drew the inside while asking about the outline; area's
dots are drawing exactly what area asks about.

**What it unlocked the same day:** cut a corner off a box and the perimeter is
unchanged, because the two little edges you detour along are the same length
as the two pieces of old edge you no longer walk — while the area does
change. That round is the clearest proof available that the two are different
measurements, and it could not be asked at all while every figure was a
rectangle. Still open, and easier now: **symmetry** (`folds` exists and draws,
nothing uses it yet), and shapes with more than four sides.

**`well_drawn()` is the guarantee, and it lives in Rust on purpose.** A bad
shape is the one kind of bad figure that DRAWS fine: crossed edges render
without a single NaN and are simply not the shape the words describe, so
`check-figures.mjs` can never catch one. Any new figure kind should ask the
same question — is there a way this can be *wrong* rather than
*unrenderable*? — and answer it in Rust if so.

Two orderings inside it are load-bearing, both found by a test failing:

- **The crossing check runs before the area check.** A bowtie encloses equal
  area clockwise and anticlockwise, so its signed area is exactly zero; it was
  being turned away as "no inside", which is true in a useless way.
- **The grid is clipped to the shape.** Across the bounding box instead, an L
  came back with a tidy grid filling the corner that is not part of it.

**And a working habit worth keeping.** Headless Chrome is on this machine at
`/c/Program Files/Google/Chrome/Application/chrome.exe`. A throwaway page in
the scratchpad that inlines `learn.css` and `figure.js` and calls `drawFigure`
on one sample of each kind, screenshotted with `--headless --screenshot`,
renders the whole vocabulary in about ten seconds. The pie's size and the
crust's weight were both invisible to 58,887 checked figures and obvious in the
first picture. **Look at a visual change before shipping it.**

**3. Something collected across days, for the youngest.** **Done 2026-12-28,
`911fe20`: the hoard.** One bead per round ever answered right, drawn as three
ten-frames — hundreds, tens, ones. Ten beads in the ones frame do not
become eleven: the frame empties and one bead appears in the tens frame. That
is not a picture of carrying, it is carrying. It also answers "how much is a
hundred?" the only honest way: a hundred is how long the middle frame takes to
fill. On the front door and the finish screen, `localStorage` only, hidden
until the first bead. **Next, if it is ever picked up: animate the carry
itself** — today the frames are recomputed from the count, so the
ten appears correctly but does not visibly travel. The original wording, kept
because the constraint in it is the whole reason the design is what it is: Asked for in those
words. It lives in `localStorage` and nowhere else — no account, no server,
same as the streak. Keep the standing tension honest: the test is still whether
somebody understands something afterwards that they did not before, so the
collected thing must be *made of the mathematics* rather than bolted beside it.
A sticker per lesson is a bribe; a picture that gets built out of the figures a
reader has actually earned is the same reward and also a record of what they
know.

#### The push, solved properly on 2026-12-28

Three days of "the credential needs a person" turned out not to be about the
credential at all. The whole chain, because every step of it was a wrong guess
worth not repeating:

1. **"The push is slow."** It was not. It was waiting to ask something with no
   terminal to ask in. `GCM_INTERACTIVE=never` made it fail in seconds instead
   of eating ten minutes before the deploy (`3f31fa0`).
2. **"The token has expired."** It had not. An interactive push worked first
   time.
3. **"GCM is storing nothing."** It was storing fine. That reading came from
   `cmdkey /list` run in Git Bash, where `/list` is mangled into a path and the
   command never runs — it printed its usage text, which does not
   look like an error at a glance. **Run `cmdkey /list` through PowerShell, or
   `cmdkey //list`.** This is a general trap on this machine, not a git one.
4. **The actual cause.** Four GitHub identities are in the Windows credential
   store: `dtsushant`, `sushantpandey-citytech`, `x-access-token`, and a bare
   `github.com`. With more than one, GCM must ask WHICH ACCOUNT —
   and `GCM_INTERACTIVE=never` forbids asking, so it returns nothing and git
   falls back to a prompt that cannot appear either.

The fix is to remove the question, repo-locally:

```
git config --local credential.credentialStore wincredman
git config --local credential.https://github.com.username dtsushant
```

Verified by running the exact command `daily.sh` runs
(`GIT_TERMINAL_PROMPT=0 GCM_INTERACTIVE=never git push origin HEAD:main`) and
getting exit 0. **Repo-local on purpose:** the owner was asked, and chose not
to change global git config, because the work repos on this machine
authenticate as `sushantpandey-citytech` and must keep doing so. See
`vertical-kinds-subtractive` style reasoning — one account per
remote, never a machine-wide default.

If this ever regresses, the question to ask is not "has the token expired" but
**"how many accounts does GCM have for this host, and has anybody told it
which one to use?"**

#### The box fills up, 2026-12-27 — read this before debugging a failed ship

The fourth ship of the day failed: twenty-three minutes, then
`Connection reset by peer` during "building and restarting", then
`STOPPED: ship.sh failed -- the previous version is still serving`. That last
line is `ship.sh` behaving correctly — a failed build must leave the
old version up — so **a STOPPED line is not a bug in the deploy, it is
a symptom. Go and look at the box.**

The cause was disk. 47G total, 3.6G free, 93% used, and a Rust build inside
Docker needs more than that. Two things hold the space, and only one of them
is ours:

- **`/var/lib/containerd`, 22G of Docker build cache.** Nothing prunes it and
  two projects build on this box, so it grows without limit.
  `sudo docker builder prune -af` reclaimed 20.5G and took it to 55%. It
  touches only Docker's own cache, no files of anyone's, and all five
  containers stayed up through it. The cost is that the next deploy of
  supernoobie AND of Corporate Mapper rebuilds from scratch.
- **`/home/myadmin/check/target`, 14G.** This is a **Loop** checkout's Rust
  build artifacts, last touched 7 December. **Not ours.** It was offered to the
  owner and he chose not to clear it. Do not touch it.

**Check `df -h /` on the box before concluding anything about a slow or failed
ship.** A ship that normally takes two minutes took twenty-three before dying,
and the slowness was the only early signal.

The owner was asked before anything was cleared, because that box is shared
with Corporate Mapper. Ask again next time: a prune is cheap to undo and a
wrong guess on a shared production box is not.

**4. The daily job is now two-sourced.** The owner will log in, and will also
**send a wake-up prompt in chat to start a two-hour session, possibly twice a
day**. So a session may begin either from `schtasks` at 05:43 or from a typed
prompt at any hour. Two consequences:

- **Never assume you are the only session today.** Read `git log` first, as the
  brief already says, and check for a stale `deploy/daily.lock`.
- **A chat-started session must not run `deploy/daily.sh` without
  `--no-think`.** Doing so starts a second autonomous pass that edits the same
  files underneath you. This happened on 2026-12-27 and was caught only because
  the log was being watched; `--no-think` runs the test, figure-check, push,
  proxy-preserve and ship steps with no second agent.
