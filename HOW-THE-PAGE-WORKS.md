# How the maths page works

`supernoobie.com/learn`, end to end: where a lesson comes from, how the voice
speaks, how a figure becomes a picture, and what is genuinely shared versus what
only looks like it.

Written 2026-12-17, after a four-year-old played it and found a bug nobody's
tests had.

---

## The shape of it, in one sentence

**A date goes in and two lessons come out, with nothing stored anywhere.**

Everything else follows from that. There is no database, no account, no session,
no record of what anybody has answered. A day's lesson is a pure function of its
date, so the server holds nothing that could leak, drift or need migrating, and
the only state in the whole system is a streak in the visitor's own
`localStorage` — which belongs to them and which nothing on the server can read.

That is why the archive is free. `?day=2026-12-16` serves that morning exactly,
for ever, because there was never a stored copy that could have gone stale.

---

## The journey of one lesson

```
  a date                      2026-12-21
     |
     | day_index()            → 20808  (days since 1970-01-01)
     v
  lessons/src/day.rs          slot(day, pool, salt) picks WHICH lesson
     |                        Seed::new(...)        picks its NUMBERS
     v
  lessons/src/kid.rs          one_more_one_less(&mut seed) -> Lesson
  lessons/src/grown.rs
     |
     | Lesson { title, hook, idea, rounds, takeaway }
     | Round  { prompt, choices, answer, why, visual }
     v
  lessons/src/lib.rs          hand-written JSON, zero dependencies
     |
     | GET /learn/day.json?day=2026-12-21&level=1
     v
  web/src/learn.rs            two routes, no state
     |
     v
  web/static/learn.js         six renderers turn descriptions into SVG
     |                        speech turns prompts into sound
     v
  a page
```

Six files. Around 6,800 lines, of which 4,200 are the lessons themselves.

### Why a date and not a random number

`lessons` contains no RNG and will not get one. Everything is derived from the
date through `splitmix64`, and that buys three things at once:

- **The archive works.** Any past day can be replayed exactly.
- **Two people see the same lesson.** There is a lesson *of the day*, not a
  lesson *per visitor*.
- **There is nothing to store.** The whole site is a pure function.

Reaching for `rand` would quietly break all three.

### How the day picks a lesson

`slot(day, pool, salt)` does not do `day % pool`. It shuffles the pool **per
cycle** with Fisher–Yates, so across any window of `pool` days every lesson
appears exactly once, in an order that differs from cycle to cycle. You never
get the same lesson twice in a fortnight and you never get a predictable
rotation. The `salt` is why the kid and grown-up pools don't move in lockstep.

### The levels

The kid track has three levels; the SHELF declares which level each lesson
serves:

```rust
const SHELF: &[(u8, fn(&mut Seed) -> Lesson)] = &[
    (1, how_many), (1, subitise), (1, more_or_fewer), (1, one_more_one_less),
    (1, fill_the_frame), (1, partners),
    (2, bonds_to_ten), (2, doubles), ...
    (3, tens_and_ones), (3, nearest_ten), (3, below_zero),
];
```

`pool(level)` counts the arms for a level and `lesson(day, level)` picks among
only those. Adding a lesson is one line here plus the function — the test
`every_level_can_offer_something` fails if a level is ever left empty.

**Level 1 is a contract, not a difficulty setting.** At level 1 nothing may
depend on reading: no prompt whose meaning lives only in its words, no choice
that is a word where it could be a number, never more than three choices,
nothing smaller than a 44px tap target. `level_one_never_asks_anybody_to_read`
enforces all of it.

---

## How the voice works

`web/static/learn.js`, the `speech` object. Browser-native
`speechSynthesis` — no network, no API key, no cost.

Three things that each cost a version of the page to learn:

- **Voices arrive late.** `getVoices()` returns empty on the first call in
  Chrome and fills in after a `voiceschanged` event. A voice chosen at startup
  is usually no voice at all, so `speech.pick()` is wired to that event as well
  as called once up front.
- **iOS wants a real gesture.** Safari refuses to speak until `speak()` has been
  called once from inside a genuine tap. That is why tapping a door speaks the
  first prompt — the tap *is* the unlock. Entering by URL or a reload passes
  nothing and stays deliberately silent; a page that started talking on load
  would be the worst thing on it.
- **`cancel()` before every `speak()`.** Otherwise a fast tapper queues four
  prompts and hears them all, in order, long after moving on.

### What actually gets spoken

Deliberately very little, as of 2026-12-17:

| moment | spoken |
|---|---|
| entering a lesson by tapping a door | the first prompt |
| moving to the next round | that round's prompt |
| answering | **"Yes"** or **"Not quite"** — nothing more |
| tapping the 🔉 button | the prompt again |

It used to read the full `why` aloud after every round. A `why` is sixty
characters minimum by rule and usually three sentences, so six rounds meant six
spoken paragraphs. For a child who learns by looking and does not speak English,
that is worse than silence — it talks over the figure he is actually reading.
The explanation now stays on screen, where it was always aimed: **at level 1 the
words are for the parent**, and a parent reads faster than any synthesiser
speaks.

Read-aloud defaults **on** for the kid track and **off** for the grown-up one,
remembered per track in `localStorage`.

### `speakable()` — notation read as language

"3 × 4" spoken literally comes out "three four", and "1/8" as "one eight" —
which is not merely unhelpful to a child learning fractions, it is the exact
misunderstanding the lesson exists to prevent. So a small table rewrites
notation before speaking: `×` → "times", `1/8` → "1 over 8", `√` → "the square
root of", `λ` → "lambda", and so on.

One trap recorded in the code: `/\bλ/` matches nothing, because a word boundary
needs a word character on one side and a Greek letter isn't one in JavaScript's
default regex. The rule silently did nothing until the `\b` came off.

---

## How a figure becomes a picture

**The server never sends a picture.** It sends a *description*:

```json
{"kind":"dots","rows":1,"cols":7,"lit":6,"pair":false,"struck":1}
```

and the browser draws it. There are exactly six kinds, and six is a deliberate
ceiling:

| kind | what it is | uses |
|---|---|---|
| `Dots` | a grid of circles — arrays, ten-frames, pairing up | 21 |
| `Bars` | labelled bars — comparing amounts, a distribution | 16 |
| `Line` | a number line with ticks and markers | 14 |
| `Plane` | squared paper with arrows — vectors, eigenvectors | 8 |
| `Graph` | a sampled curve with segments laid over it | 5 |
| `Pie` | a circle cut into slices | 4 |

Each maps to one `draw*()` function in **`figure.js`** that returns an SVG
element. `drawFigure(v)` is the dispatch.

They live in their own file because **two pages draw them**: the lesson page,
inside a round and as the tiles of its topic menu; and the front door, as the
tiles of the whole shelf. The move needed no changes to the renderers at all,
which is the evidence they were the right shape — a figure describes a meaning,
not an appearance, so the same SVG drops onto a warm front door and a warm
lesson sheet without an argument about colour.

### Colour is a meaning, never a colour

A figure names `Tone::Subject`, `Other`, `Key` or `Quiet` — *the thing being
talked about*, *what it is compared against*, *the answer*, *scaffolding*. One
function turns that into CSS:

```js
const toneOf = (t) => `var(--${t || 'quiet'})`;
```

So the entire palette is four lines of CSS, and a repaint — dark mode, high
contrast, a warmer scheme — changes no Rust and no renderer. This is the single
highest-leverage decision in the page.

### The `struck` field, and why it exists

`Dots` draws unlit circles as a **dashed outline**. That made "one more than 5"
(six circles, five filled) and "one less than 6" (six circles, five filled) the
*same picture*, asked for two different answers — with only the English prompt
telling them apart. At level 1, where nothing may depend on reading, that round
was not hard. It was unanswerable. A four-year-old proved it on 2026-12-17.

`struck` is how many trailing empty circles are drawn **crossed out** instead of
dashed. Dashed now means one *arriving*; a cross means one *gone*. A cross needs
no language.

### Figures are checked, because a broken one is invisible

A `NaN` coordinate in an SVG throws nothing, warns nothing and draws nothing — a
broken figure looks exactly like a working page. So `scripts/check-figures.mjs`
loads `learn.js`'s **own** renderers into a `vm` context, feeds them months of
real server output, and asserts every coordinate is finite and on the canvas.
Current run: 120 days, 2,563 figures, all six kinds exercised.

It runs in the deploy gate before anything is pushed or shipped, and refuses
both on a single bad number.

---

## The two pages, and how you reach a lesson

There are two HTML pages, and they are deliberately the same temperature.

| | the front door `/` | the lesson page `/learn` |
|---|---|---|
| stylesheet | `home.css` | `learn.css` |
| script | inline, plus `figure.js` | `learn.js`, plus `figure.js` |
| what it is for | *what is there?* | *doing one lesson* |
| data | one `day.json` | one `day.json` |

The studio (`/studio`, `app.css`) is a third thing and stays dark: it is a
drawing tool with a toolbar, and it shares the palette variables with neither.
Keeping the three stylesheets apart means a change to one cannot disturb the
others — the same bargain throughout.

### Three ways to reach a lesson

1. **The date.** `/learn` — today's two. The front door, because the page has
   to be openable cold after three weeks away.
2. **A topic.** `/learn?topic=hops` — that lesson, for ever, on any day. The
   same URL the tiles use, so a tile is something you can bookmark or send.
3. **The archive.** `/learn?day=2026-12-16` — that morning exactly, including
   its menus.

All three are pure functions of their arguments, which is why none of them
needs anything stored.

### The shelf, and why it is on the first page

`kid::menu(day, level)` is **one level's worth** — right for the lesson page,
where a reader at level 1 should not be offered level 3. `kid::shelf(day)` is
**everything**, which is the honest answer to the question the first page asks.
Both are built from the same `tile()`, so a topic cannot look like one thing on
the front door and another inside.

On the front page the kid shelf is grouped into three bands with ages in plain
words, because 59 unlabelled pictures is not a menu, it is a wall. The grown-up
pool is not repeated in the payload — `grownMenu` was already the whole pool and
both pages read it.

`the_shelf_is_the_whole_shelf` guards the failure this exists to end: a lesson
that is built, that the date will one day serve, and that **nobody can choose**.
That failure is invisible from the outside — the site looks complete, and the
missing lesson is simply never offered.

---

## Is everything reused?

Mostly, and in the places that matter. Honestly:

**Genuinely shared** — these are the load-bearing abstractions:

| thing | uses | what it saves |
|---|---|---|
| `Round::numeric` / `worded` | 190 | choice building, shuffling, **deduplication** |
| `Visual` (6 kinds) | 128 | 80 lessons draw from six renderers |
| `Seed` (`spread`/`order`/`between`) | 98 | all variety, from one date |
| `Tone` → `toneOf()` | every figure | the palette is 4 CSS lines |
| `h()` / `s()` | all of the UI, **on both pages** | there is no framework here |
| `figure.js` | the lesson page and the front door | one copy of the six renderers |
| `kid::tile()` | the level menu and the whole shelf | a topic looks the same everywhere |
| `well_formed()` | every lesson, 2 years of days | nine rules, one helper |

`Round::numeric` deduplicating the choices is the clearest case of why this
shape pays: two identical buttons is a round with two right answers, and fixing
it *where the choices are built* means no lesson author can reintroduce it.

**Not shared, deliberately:** each lesson's teaching. The `idea`, the `why`, the
choice of numbers — those are written by hand, per lesson, because that is the
actual product. A generic "fill in the template" lesson generator would be
shorter and would teach nothing.

**Where reuse is still incomplete:** `Seed::between` has 51 uses against
`spread`'s 47 — closing, but not closed. `between` called once per round is the exact pattern that
produced the duplicate-round bug in eight lessons — independent draws are free
to agree with each other. `spread` exists to replace it and hasn't finished the
job. If you are editing a lesson and see `between` inside a round loop, that is
a bug waiting for a date to land on it.

---

## The rules, and where they are enforced

Nine rules govern a lesson. None of them is a style preference; each is a test,
or was added after something went wrong:

1. Every round explains itself, right or wrong — `why` over 60 chars.
2. Show the thing before asking about it; the answer is visible in the figure.
3. Whole numbers wherever possible.
4. No randomness — everything from the date.
5. A figure names a meaning, never a colour.
6. Distractors deduplicated in `Round`, not by callers.
7. No timers, no lives, no punishment.
8. No two rounds ask the same question.
9. At level 1, nothing depends on reading.

Rules 6, 8 and 9 each exist because a bug shipped. Rule 9 is the one a child
found.

---

## Deployment, briefly

`deploy/daily.sh` runs on this machine, not in a cloud: think → gate → push →
ship → confirm. `ship.sh` sends a **tarball over ssh** and builds on the server,
which is why GitHub is an off-machine backup rather than a link in the chain.

Two things that matter and are easy to get wrong:

- It ships a `git archive HEAD` export, not the working tree, so an
  uncommitted edit cannot ride along silently.
- The proxy on that server is **shared with Corporate Mapper**
  (`bidnwin.supernoobie.com`, `market.supernoobie.com`). `daily.sh` reads the
  live Caddyfile off the server and puts it back unchanged, aborting if it
  cannot, because the live one is ahead of this repository.
