// learn.js — the daily mathematics page.
//
// ## What this file is allowed to decide
//
// Almost nothing. The server sends a day's two lessons with every question,
// every answer and every explanation already settled; this file draws them and
// counts taps. The split is the same one the studio makes, for the same
// reason: the mathematics is tested in Rust, and a browser is where a layout
// and a tap live.
//
// The one thing it decides is **which day it is**, because only the browser
// knows what timezone its owner is standing in.
//
// ## The figures
//
// Six renderers, each taking a description — `{kind:'dots', rows, cols, lit}` —
// and returning an SVG. A figure never names a colour: it names a meaning
// (subject / other / key / quiet) and `learn.css` says what that looks like.
// Which means the palette is four lines, and a dark-mode or high-contrast
// variant does not touch this file at all.

'use strict';

// ---------------------------------------------------------------------------
// what day is it
// ---------------------------------------------------------------------------

// The BROWSER's today, not the server's. A page that asked the server would
// roll over at midnight UTC, which in Kathmandu is quarter to six in the
// morning — so a lesson opened at 5am would be yesterday's and a lesson opened
// at 6am would be today's, with no visible reason for the change.
function localDay(d) {
  d = d || new Date();
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

function shiftDay(iso, by) {
  const [y, m, d] = iso.split('-').map(Number);
  return localDay(new Date(y, m - 1, d + by));
}

function prettyDay(iso) {
  const [y, m, d] = iso.split('-').map(Number);
  return new Date(y, m - 1, d).toLocaleDateString(undefined, {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
  });
}

// ---------------------------------------------------------------------------
// what this browser remembers
//
// Everything about a visitor lives here and nowhere else. No account, no
// server-side record, nothing to leak — and a streak somebody has built is
// theirs, on their own device, to clear whenever they like.
// ---------------------------------------------------------------------------

const KEY = 'supernoobie.learn.v1';

function load() {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) || '{}');
    return {
      streak: raw.streak | 0,
      best: raw.best | 0,
      last: raw.last || '',
      xp: raw.xp | 0,
      done: raw.done && typeof raw.done === 'object' ? raw.done : {},
      // Read-aloud, per track. `undefined` is meaningful here -- it is "never
      // chosen", which is not the same as "chosen off" -- so these are copied
      // across rather than coerced.
      aloud_kid: raw.aloud_kid,
      aloud_grown: raw.aloud_grown,
      // The kid track's level, and the rolling run of answers that moves it.
      // Carried across here because `save()` writes the whole object back, so a
      // field `load()` forgot would be dropped on the next write. See
      // `kidLevel` for what they mean and why only the kid track has them.
      lvl_kid: raw.lvl_kid,
      up: raw.up | 0,
      down: raw.down | 0,
      // The hoard: one bead for every round ever answered right, on this
      // device, since the day it started. See `hoard()`.
      beads: raw.beads | 0,
    };
  } catch (e) {
    // A corrupt or unavailable store (private browsing refuses it in some
    // browsers) must not stop the lesson. Losing a streak is a pity; a blank
    // page is a bug.
    return { streak: 0, best: 0, last: '', xp: 0, done: {} };
  }
}

function save(s) {
  // Keep only the recent past. An unbounded map would grow for ever in a
  // store with a few megabytes in it, and nothing reads further back.
  const days = Object.keys(s.done).sort();
  while (days.length > 60) delete s.done[days.shift()];
  try {
    localStorage.setItem(KEY, JSON.stringify(s));
  } catch (e) {
    /* full, or refused. Not worth telling anybody about. */
  }
}

// A lesson was finished. Returns what changed, so the page can say so.
function recordDone(day, track, score, total) {
  const s = load();
  const had = s.done[day] || [];
  if (!had.includes(track)) had.push(track);
  s.done[day] = had;

  let grew = false;
  if (s.last !== day) {
    // Yesterday continues the run; anything older starts a new one. Today is
    // compared against the day BEFORE it, so a gap of one missed day resets —
    // which is the whole point of a streak.
    s.streak = s.last === shiftDay(day, -1) ? s.streak + 1 : 1;
    s.last = day;
    grew = true;
  }
  if (s.streak > s.best) s.best = s.streak;
  s.xp += score * 10 + (score === total ? 25 : 0);
  const beadsBefore = s.beads | 0;
  s.beads = beadsBefore + score;
  save(s);
  return {
    streak: s.streak,
    grew,
    xp: s.xp,
    both: (s.done[day] || []).length >= 2,
    beads: s.beads,
    // What the hoard was BEFORE this lesson, so the finish screen can say what
    // arrived -- and, when a ten filled, that a ten filled.
    beadsBefore,
  };
}

// ---------------------------------------------------------------------------
// the level, and the run of answers that moves it
//
// Only the KID track has levels today: level 1 is for a four- to six-year-old
// who cannot read, and levels 2 and 3 are the reader's end of primary. The dial
// moves itself -- three right in a row steps up, three wrong steps down -- and
// it does so with NO announcement, because a four-year-old cannot read a "level
// up!" banner and pressure is the one thing this page refuses to add. The
// grown-up track has no levels yet, so this is deliberately kid-only: a
// grown-up's answers must never nudge the child's level.
//
// The level shapes which lesson the DATE serves and which lessons the picture
// menu offers. It is read once, at boot, and sent as `&level=`; a step takes
// effect on the next lesson the date brings round, not under the child's hands
// mid-lesson. That delay is the point -- nothing shifts while a round is open,
// which is the same no-surprise rule the whole page is built on.
// ---------------------------------------------------------------------------

const MAX_LEVEL = 3;
const RUN_TO_STEP = 3;

// The kid track's level right now, always a sane 1..3 whatever the store holds.
function kidLevel() {
  const s = load();
  return Math.min(MAX_LEVEL, Math.max(1, s.lvl_kid || 1));
}

// Record one answered round on the kid track and move the level if a run of
// three has built up. Returns nothing on purpose: the new level is picked up by
// the next fetch, so the lesson in hand never changes underfoot. A right answer
// grows the "up" run and clears the "down" one, and the reverse for a wrong
// one; reaching three in either direction steps the level and resets both.
function noteKidAnswer(right) {
  const s = load();
  let up = right ? (s.up | 0) + 1 : 0;
  let down = right ? 0 : (s.down | 0) + 1;
  let lvl = Math.min(MAX_LEVEL, Math.max(1, s.lvl_kid || 1));
  if (up >= RUN_TO_STEP) {
    lvl = Math.min(MAX_LEVEL, lvl + 1);
    up = 0;
    down = 0;
  } else if (down >= RUN_TO_STEP) {
    lvl = Math.max(1, lvl - 1);
    up = 0;
    down = 0;
  }
  s.up = up;
  s.down = down;
  s.lvl_kid = lvl;
  save(s);
}

// ---------------------------------------------------------------------------
// reading it out
//
// The kid track is aimed at five to nine year olds and the prompts are
// WRITTEN. A five-year-old who cannot yet read a sentence can still count dots
// and tap an answer, so the reading was the only part of the page standing
// between them and the mathematics — and it was standing there for no reason,
// because every browser has had a speech synthesiser built in for a decade and
// it costs nothing to run.
//
// Three things worth knowing, each of which cost a version of this to learn:
//
// - **Voices arrive late.** `getVoices()` is empty on first call in Chrome and
//   fills in after a `voiceschanged` event, so a voice chosen at startup is
//   usually no voice at all.
// - **iOS wants a gesture.** Safari will not speak until `speak()` has been
//   called once from inside a real tap. The toggle button IS that tap, which is
//   why turning it on says something out loud rather than silently arming.
// - **`cancel()` before `speak()`, always.** Otherwise a fast tapper queues up
//   four prompts and hears them all, in order, long after moving on.
// ---------------------------------------------------------------------------

const speech = {
  can: typeof speechSynthesis !== 'undefined' && typeof SpeechSynthesisUtterance !== 'undefined',
  voice: null,

  // A clear English voice if there is one, otherwise whatever the browser has.
  // Not fussy: a slightly wrong accent reading the question aloud beats a
  // correct accent that does not exist on this device.
  pick() {
    if (!this.can) return;
    const all = speechSynthesis.getVoices();
    if (!all.length) return;
    this.voice =
      all.find((v) => /^en-GB/i.test(v.lang) && /female|google|samantha|serena/i.test(v.name)) ||
      all.find((v) => /^en-GB/i.test(v.lang)) ||
      all.find((v) => /^en/i.test(v.lang)) ||
      all[0];
  },

  say(text) {
    if (!this.can || !text) return;
    try {
      speechSynthesis.cancel();
      const u = new SpeechSynthesisUtterance(speakable(text));
      if (this.voice) u.voice = this.voice;
      // Slower than default. The point is to be followed, not to be brisk, and
      // the default rate is tuned for an adult skimming a notification.
      u.rate = 0.9;
      u.pitch = 1.05;
      speechSynthesis.speak(u);
    } catch (e) {
      /* A browser that refuses is a browser that reads nothing. Fine. */
    }
  },

  hush() {
    if (this.can) {
      try {
        speechSynthesis.cancel();
      } catch (e) { /* nothing to stop */ }
    }
  },
};

if (speech.can) {
  speech.pick();
  speechSynthesis.addEventListener('voiceschanged', () => speech.pick());
}

// Mathematical notation read aloud.
//
// "3 × 4" spoken literally comes out as "three four" in most voices, and "1/8"
// as "one eight" — which is not merely unhelpful to a child learning
// fractions, it is the exact misunderstanding the lesson is trying to prevent.
function speakable(t) {
  return String(t)
    .replace(/(\d+)\s*\/\s*(\d+)/g, '$1 over $2')
    .replace(/×/g, ' times ')
    .replace(/÷/g, ' divided by ')
    .replace(/−|–/g, ' minus ')
    .replace(/\+/g, ' plus ')
    .replace(/≈/g, ' about ')
    .replace(/≤/g, ' at most ')
    .replace(/≥/g, ' at least ')
    .replace(/²/g, ' squared ')
    .replace(/³/g, ' cubed ')
    // No `\b` in front of these: a word boundary needs a word character on one
    // side, and a Greek letter is not one in JavaScript's default regex -- so
    // `/\bλ/` matches nothing at all and the rule silently did nothing.
    .replace(/λ/g, ' lambda ')
    .replace(/θ/g, ' theta ')
    .replace(/π/g, ' pi ')
    .replace(/ρ/g, ' rho ')
    .replace(/√/g, ' the square root of ')
    .replace(/·/g, ' dot ')
    .replace(/\s+/g, ' ')
    .trim();
}

// Read-aloud is remembered, and defaults ON for the kid track and OFF for the
// grown-up one — an adult reading about eigenvectors does not want them
// narrated, and a five-year-old needs it before anything else on the page.
function readingAloud(track) {
  const st = load();
  const key = 'aloud_' + track;
  return st[key] === undefined ? track === 'kid' : !!st[key];
}

function setReadingAloud(track, on) {
  const st = load();
  st['aloud_' + track] = !!on;
  save(st);
}

// ---------------------------------------------------------------------------
// DOM helpers, tones, and the six figures: see `figure.js`
//
// They moved out when the front door started drawing the same pictures. `h`,
// `s`, `toneOf` and `drawFigure` are loaded before this file and used below
// exactly as they were when they lived here -- one copy, two pages.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// the page
// ---------------------------------------------------------------------------

const app = document.getElementById('app');
let DATA = null;
let DAY = null;

function masthead() {
  const st = load();
  return h(
    'header',
    { class: 'top' },
    h('h1', {}, h('a', { href: '/' }, 'supernoobie'), ' · maths every day'),
    h(
      'div',
      { class: 'row' },
      h('span', { class: 'when' }, prettyDay(DAY)),
      st.streak > 0
        ? h('span', { class: 'streak', title: `best run: ${st.best} days` }, '🔥 ', h('b', {}, st.streak), st.streak === 1 ? ' day' : ' days')
        : null,
      // Only while a lesson is open: on the doors there is nothing to read.
      run && speech.can ? aloudToggle() : null
    )
  );
}

// Turning it ON speaks straight away, and that is not a flourish: Safari will
// not speak at all until `speak()` has been called once from inside a real tap,
// so the confirmation IS the permission.
function aloudToggle() {
  const on = readingAloud(run.track);
  return h(
    'button',
    {
      class: 'streak aloud' + (on ? ' on' : ''),
      type: 'button',
      'aria-pressed': on ? 'true' : 'false',
      title: on ? 'reading the questions out loud' : 'read the questions out loud',
      onclick: () => {
        const want = !readingAloud(run.track);
        setReadingAloud(run.track, want);
        if (want) {
          const r = run.lesson.rounds[run.at];
          speech.say(r ? r.prompt : 'Reading out loud is on.');
        } else {
          speech.hush();
        }
        draw();
      },
    },
    on ? '🔊 reading aloud' : '🔇 read aloud'
  );
}

function doors() {
  const st = load();
  const didToday = st.done[DAY] || [];
  // A picture, not a word, tells the two doors apart. A four-year-old cannot
  // read "for a kid" but knows the teddy is theirs and the coffee is a
  // grown-up's -- so the one door the non-reader most needs to find is findable
  // on sight, which is the whole of item 3. The emoji is aria-hidden because
  // the `who` text already names the door for a screen reader; to that reader a
  // spoken "bear" would be noise, not help.
  const card = (track, who, pic) => {
    const l = DATA[track];
    return h(
      'button',
      // The track is in the class too, so the stylesheet can give each door its
      // own colour -- the kid's warm, the grown-up's calm. A non-reader lands on
      // the picture first and the colour second, both before any word.
      { class: `door door-${track}`, onclick: () => go(track, true) },
      h('span', { class: 'pic', 'aria-hidden': 'true' }, pic),
      h('span', { class: 'who' }, who),
      h('span', { class: 'ttl' }, l.title),
      h('span', { class: 'hk' }, l.hook),
      didToday.includes(track) ? h('span', { class: 'done' }, '✓ done today — open it again?') : null
    );
  };
  return h(
    'div',
    {},
    h('div', { class: 'doors' }, card('kid', 'for a kid', '🧸'), card('grown', 'for a grown-up', '☕')),
    // Explore by topic. A door picks the day's lesson; this opens the whole
    // shelf as pictures, so nobody is stuck waiting for the date to bring an
    // idea round. The picture on each button mirrors its door, so the one a
    // non-reader wants is the one with the teddy on it.
    h(
      'div',
      { class: 'explore-doors' },
      h('button', { class: 'explore-link', onclick: () => openExplore('kid') }, '🧸 ', h('span', {}, 'explore kid topics')),
      h('button', { class: 'explore-link', onclick: () => openExplore('grown') }, '☕ ', h('span', {}, 'explore grown-up topics'))
    ),
    curio(),
    // The hoard on the front door, not only on the finish screen. A thing
    // "collected across days" has to be visible on a day you have not played
    // yet, or it is not a collection -- it is a receipt. Hidden until the
    // first bead, because three empty frames say nothing to somebody who has
    // not started.
    st.beads > 0 ? hoard(st.beads, 0) : null,
    h(
      'p',
      { class: 'quiet', style: 'margin-top:1.5rem;text-align:center' },
      h('button', { class: 'asLink', onclick: () => jump(-1) }, '← yesterday'),
      '  ·  ',
      DAY < localDay()
        ? h('button', { class: 'asLink', onclick: () => jump(1) }, 'next day →')
        : h('span', {}, 'today')
    )
  );
}

function curio() {
  return h(
    'div',
    { class: 'curio' },
    h('span', { class: 'lead' }, 'one strange true thing'),
    h('p', { class: 'claim' }, DATA.curio.text),
    h('p', { class: 'because' }, DATA.curio.because)
  );
}

// A lesson in progress. Deliberately a plain object rather than anything
// clever: a round index, what was answered, the lesson's slug (so "practise
// more" re-rolls THIS lesson, whether it came from the date or was chosen from
// the menu), and that is the whole of it.
let run = null;

// The picture menu, when it is open: 'kid' or 'grown', else null. Kept separate
// from `run` because it is a place you are BEFORE a lesson, not during one.
let explore = null;

// Say the current round's prompt, if the voice is on for this track and there
// is a round to read. The single place that decides "read the question", so
// entering a lesson, moving on a round and turning the voice on all speak the
// same way and from the same gesture rules.
function speakPrompt() {
  if (!run) return;
  const r = run.lesson.rounds[run.at];
  if (r && readingAloud(run.track)) speech.say(r.prompt);
}

function go(track, spoken) {
  speech.hush();
  // `attempt` is "practise more": 0 is the day as loaded into DATA, and a
  // higher number is the same lesson re-rolled, fetched on demand by
  // `practise()`. Entering a door always starts at the day itself. The slug is
  // carried so practising re-rolls this exact lesson and not the day's pick,
  // which matters once a lesson can be reached by topic rather than by date.
  run = { track, at: 0, marks: [], lesson: DATA[track], attempt: 0, slug: DATA[track].slug, played: false };
  explore = null;
  location.hash = `#${track}`;
  draw();
  // **The voice leads, but only once a tap has unlocked it.** When entering was
  // itself a tap -- a door, or "go again" -- that tap is the gesture iOS
  // demands before its first `speak()`, so the opening question can be read
  // straight away and every round after it follows from `next()`. A non-reader
  // should never have to find and press the ear to hear the first question.
  //
  // Entering cold by URL (`/learn#kid`) or a reload is NOT a gesture, and a
  // page that began talking on load would be the worst thing on it -- so that
  // path passes nothing and stays silent until `next()` or a deliberate tap.
  if (spoken) speakPrompt();
}

function jump(by) {
  const want = shiftDay(DAY, by);
  if (want > localDay()) return; // tomorrow has not happened yet
  location.search = `?day=${want}`;
}

// ---------------------------------------------------------------------------
// explore by topic
//
// The random day is the front door, because the page has to be openable cold
// after three weeks away. But a child who finished a lesson and wanted another
// used to hit a dead end, and somebody who liked one idea had to wait for the
// date to bring it round again. So every lesson a track knows is also a tile
// you can tap -- and for the kid track the tile is a PICTURE, the lesson's own
// first figure, because a four-year-old cannot read "Hopping along the line"
// but knows the number line on sight.
//
// The menus arrive inside the day's JSON (`DATA.kidMenu`, `DATA.grownMenu`), so
// opening the picture menu costs no extra request, and each tile names a lesson
// the server will serve by `?topic=` for ever.
// ---------------------------------------------------------------------------

// Open the picture menu for a track. This is a tap, so it may lead straight to
// a spoken lesson without tripping iOS's gesture rule.
function openExplore(track) {
  speech.hush();
  run = null;
  explore = track;
  location.hash = `#explore-${track}`;
  draw();
  window.scrollTo({ top: 0 });
}

function leaveExplore() {
  speech.hush();
  explore = null;
  location.hash = '';
  draw();
}

// Enter a lesson chosen from the menu rather than by the date. Fetches that one
// topic (the other track stays the day's) and drops the reader straight into
// it. Being a tap, it carries the gesture the voice needs, so the first
// question reads aloud at once -- the same rule every door and "go again"
// follows.
async function enterTopic(track, slug) {
  speech.hush();
  try {
    const r = await fetch(`/learn/day.json?day=${encodeURIComponent(DAY)}&topic=${encodeURIComponent(slug)}`);
    if (!r.ok) throw new Error(`server said ${r.status}`);
    const data = await r.json();
    const l = data[track];
    if (!l || !l.rounds || !l.rounds.length) throw new Error('empty lesson');
    run = { track, at: 0, marks: [], lesson: l, attempt: 0, slug: l.slug, played: false };
  } catch (e) {
    // The tile named a lesson the server would not serve (a stale link, or
    // offline). Leaving the reader where they are beats a blank screen.
    return;
  }
  explore = null;
  location.hash = `#${track}`;
  draw();
  speakPrompt();
}

// The picture menu itself: one big tap target per topic, each carrying the
// lesson's own first figure. `exclude` drops the lesson just finished, and
// `limit` shows only the first few (for the end-of-lesson "what next", where a
// full grid would bury the takeaway).
function topicTiles(track, exclude, limit) {
  let menu = (DATA[`${track}Menu`] || []).filter((t) => t.slug !== exclude);
  if (limit) menu = menu.slice(0, limit);
  return h(
    'div',
    { class: 'tiles' },
    menu.map((t) =>
      h(
        'button',
        {
          class: 'tile',
          type: 'button',
          // The title is read out and shown to a screen reader, so a tile is
          // never a mystery to somebody who cannot see the picture -- but to
          // the child the picture leads and the word follows.
          title: t.title,
          'aria-label': t.title,
          onclick: () => enterTopic(track, t.slug),
        },
        h('span', { class: 'tpic', 'aria-hidden': 'true' }, drawFigure(t.icon)),
        h('span', { class: 'tname' }, t.title)
      )
    )
  );
}

function exploreView(track) {
  const kid = track === 'kid';
  return h(
    'div',
    { class: 'sheet explore' },
    h('h2', {}, kid ? 'Pick a picture' : 'Explore by topic'),
    h(
      'p',
      { class: 'hk' },
      kid
        ? 'Every picture is a different thing to learn. Tap one — and come back for another whenever you like.'
        : 'Every idea this track knows. Follow one now instead of waiting for the day to bring it round.'
    ),
    topicTiles(track, null, 0),
    h(
      'div',
      { class: 'row', style: 'justify-content:center;margin-top:1.3rem' },
      h('button', { class: 'btn', onclick: leaveExplore }, '← back')
    )
  );
}

// ---------------------------------------------------------------------------
// the workbench — a round you BUILD, not a round you pick
//
// `build-xor` is the first construction round. Instead of choices, the server
// sends `round.build = {inputs, parts, target, name}`: a bench of gates to
// wire up and the output wanted. The learner assembles a circuit and the page
// checks it. The split is the same as every figure's — the MATHEMATICS (is
// this puzzle solvable at all?) is settled in Rust, where `build.rs` searches
// for a solution before the round may ship; evaluating a gate is mechanical,
// `a && b` in any language, so the browser is allowed to do it. See "A round
// you build" in THE-LADDER.md.
//
// There is no drag here on purpose. HTML5 drag-and-drop does not work on a
// touchscreen without a library, and the reader is a child holding a phone, so
// a literal drag would fail on the one device that matters. Tapping to place a
// gate and tapping an input to cycle its wire is the same construction —
// assemble the parts, watch the output change, reach the target — done with
// the one gesture a phone always has.
// ---------------------------------------------------------------------------

// Gate semantics. Mechanical, and identical to `Part::apply` in build.rs.
function gateApply(part, a, b) {
  if (part === 'and') return a && b;
  if (part === 'or') return a || b;
  if (part === 'not') return !a;
  if (part === 'xor') return a !== b;
  return false;
}

// How many wires a gate takes in. NOT takes one; the rest take two.
function gateArity(part) {
  return part === 'not' ? 1 : 2;
}

// Every combination of `n` inputs, in counting order — 00, 01, 10, 11 for two.
// The same order `target` is written in, so row k lines up with target[k].
function buildInputRows(n) {
  const rows = [];
  for (let m = 0; m < 1 << n; m++) {
    const row = [];
    for (let i = 0; i < n; i++) row.push(((m >> (n - 1 - i)) & 1) === 1);
    rows.push(row);
  }
  return rows;
}

// Where one wire comes from: 'a'/'b' are the puzzle's own inputs, 'gK' is the
// output of gate K. Mirrors `Src::In` / `Src::Of`.
function srcValue(src, row, out) {
  if (src === 'a') return row[0] || false;
  if (src === 'b') return row[1] || false;
  const k = parseInt(src.slice(1), 10);
  return out[k] || false; // a wire to a gate not placed yet reads as no
}

// Run a wiring on one input row and return the last gate's output — the output
// of the circuit. Mirrors `Build::run` row by row: no gate placed yet is `null`
// (nothing built), not `false`, so the table can say "—" rather than a wrong 0.
function runWiringRow(wiring, row) {
  const out = [];
  for (const g of wiring) {
    const a = srcValue(g.a, row, out);
    const b = gateArity(g.part) === 2 ? srcValue(g.b, row, out) : false;
    out.push(gateApply(g.part, a, b));
  }
  return out.length ? out[out.length - 1] : null;
}

// The circuit's output for every input row.
function wiringOutputs(build, wiring) {
  return buildInputRows(build.inputs).map((row) => runWiringRow(wiring, row));
}

// Does this wiring hit the target on every row? Empty bench never solves.
function wiringSolves(build, wiring) {
  if (!wiring.length) return false;
  const outs = wiringOutputs(build, wiring);
  return build.target.every((t, i) => outs[i] === t);
}

// The valid sources for gate number `index`: the two inputs, and every gate
// placed before it. A gate can never read its own or a later gate's output,
// which is what keeps a circuit built this way loop-free.
function sourcesFor(index) {
  const out = ['a', 'b'];
  for (let k = 0; k < index; k++) out.push('g' + k);
  return out;
}

// A human label for a source, for the chips and the output line.
function srcLabel(src) {
  return src === 'a' ? 'a' : src === 'b' ? 'b' : 'g' + src.slice(1);
}

// Build the whole bench for a construction round, and manage its own state.
// `onSolved` is called once, the moment the circuit first matches the target.
// Where a round came from, when it came from somewhere.
//
// Only a run sets this (see `lessons::run`): a run borrows its rounds from all
// over the shelf, and a child who has just enjoyed one should be able to go and
// find the lesson it lives in. On a lesson's own rounds it is absent and
// nothing is drawn, which is why this returns null rather than an empty box.
//
// Not spoken. The voice reads the teaching; it does not read the footnotes.
function cameFrom(r) {
  if (!r.from) return null;
  return h('p', { class: 'camefrom' }, 'from the lesson ', h('span', { class: 'nm' }, r.from));
}

function buildBench(r, onSolved) {
  const build = r.build;
  const rowsIn = buildInputRows(build.inputs);
  // What is placed, and what is left in the tray. The tray starts as the parts
  // the server offered, repeats and all ("two ANDs" means two.)
  let wiring = [];
  let tray = build.parts.slice();
  let solved = false;

  const bench = h('div', { class: 'bench' });

  const rowName = (row) => row.map((v) => (v ? '1' : '0')).join('');

  function render() {
    const outs = wiringOutputs(build, wiring);
    const done = wiringSolves(build, wiring);

    // The tray: one button per remaining part. Tapping it places a gate.
    const trayEl = h('div', { class: 'tray' }, h('span', { class: 'tray-lead' }, 'parts:'));
    if (!tray.length) trayEl.append(h('span', { class: 'tray-empty' }, 'all placed'));
    tray.forEach((part, i) => {
      trayEl.append(
        h(
          'button',
          {
            class: 'part',
            type: 'button',
            disabled: solved ? '' : null,
            onclick: () => {
              if (solved) return;
              const index = wiring.length;
              const srcs = sourcesFor(index);
              // Default wiring: a (and b, for a two-input gate). The learner
              // changes it by tapping the chips.
              wiring.push({ part, a: srcs[0], b: srcs.length > 1 ? srcs[1] : srcs[0] });
              tray.splice(i, 1);
              settle();
            },
          },
          part.toUpperCase()
        )
      );
    });

    // The bench: one row per placed gate. Each input is a chip you tap to cycle
    // through its legal sources.
    const gatesEl = h('div', { class: 'gates' });
    if (!wiring.length) {
      gatesEl.append(h('p', { class: 'bench-hint' }, 'Tap a part above to place your first gate.'));
    }
    wiring.forEach((g, index) => {
      const srcs = sourcesFor(index);
      const chip = (which) =>
        h(
          'button',
          {
            class: 'chip',
            type: 'button',
            disabled: solved ? '' : null,
            title: 'tap to change this wire',
            onclick: () => {
              if (solved) return;
              const cur = srcs.indexOf(g[which]);
              g[which] = srcs[(cur + 1) % srcs.length];
              settle();
            },
          },
          srcLabel(g[which])
        );
      const row = h(
        'div',
        { class: 'gate' + (index === wiring.length - 1 ? ' out' : '') },
        h('span', { class: 'gname' }, 'g' + index),
        h('span', { class: 'gpart' }, g.part.toUpperCase()),
        chip('a'),
        gateArity(g.part) === 2 ? chip('b') : null,
        // Only the last gate can be taken back, so earlier gates never vanish
        // from under a wire that points at them.
        index === wiring.length - 1 && !solved
          ? h(
              'button',
              {
                class: 'ungate',
                type: 'button',
                title: 'remove this gate',
                onclick: () => {
                  if (solved) return;
                  const last = wiring.pop();
                  tray.push(last.part);
                  settle();
                },
              },
              '✕'
            )
          : null
      );
      gatesEl.append(row);
    });

    const outName =
      wiring.length ? 'output = g' + (wiring.length - 1) : 'output = (nothing built yet)';

    // The truth table: every input row, the circuit's output, the target, and
    // whether they agree. This is the whole feedback loop — the learner wires,
    // and watches the ticks arrive.
    const table = h('div', { class: 'ttable' });
    table.append(
      h(
        'div',
        { class: 'trow thead' },
        h('span', { class: 'tin' }, build.inputs === 2 ? 'a b' : 'in'),
        h('span', { class: 'tcell' }, 'yours'),
        h('span', { class: 'tcell' }, 'want'),
        h('span', { class: 'tmark' }, '')
      )
    );
    rowsIn.forEach((row, k) => {
      const got = outs[k];
      const want = build.target[k];
      const ok = got === want;
      table.append(
        h(
          'div',
          { class: 'trow' + (ok ? ' ok' : '') },
          h('span', { class: 'tin' }, rowName(row)),
          h('span', { class: 'tcell' }, got === null ? '—' : got ? '1' : '0'),
          h('span', { class: 'tcell want' }, want ? '1' : '0'),
          h('span', { class: 'tmark' }, got === null ? '' : ok ? '✓' : '·')
        )
      );
    });

    bench.replaceChildren(
      trayEl,
      gatesEl,
      h('p', { class: 'outline' }, outName),
      h('p', { class: 'wantline' }, 'make the output say yes only when a and b DIFFER'),
      table,
      done ? null : h('button', { class: 'asLink skip', onclick: () => onSolved(false) }, 'skip this one for now →')
    );
  }

  // Re-render, and fire the celebration the first time the circuit is right.
  function settle() {
    const done = wiringSolves(build, wiring);
    render();
    if (done && !solved) {
      solved = true;
      render(); // freeze the controls
      onSolved(true);
    }
  }

  render();
  return bench;
}

// ---------------------------------------------------------------------------
// the counting round
// ---------------------------------------------------------------------------
//
// Asked for on 2026-12-27: *"the kid doesn't care for the constantly clicking
// the 1 of the 4 answers as the option some variation and some interactivity
// would help there"*. Counting is the obvious first answer, because it is the
// one thing on this whole site that multiple choice genuinely cannot ask.
// "How many?" with four buttons tests whether you can RECOGNISE six. It does
// not touch one-to-one correspondence -- every thing counted once, nothing
// counted twice, nothing missed, and the last number you say is how many there
// are -- which is the actual skill, and the one a four-year-old is in the
// middle of acquiring.
//
// So here the figure's own dots are the buttons. Tap one and it fills and says
// its number. There is no wrong tap, by construction: an already-counted dot
// is inert, so double-counting is impossible, and the round is finished by
// having finished counting. That is deliberate -- there is nothing to be wrong
// about until you are done, which is the opposite of a quiz and the whole
// reason this round shape exists.
//
// `tally` on the round says how many there are, and Rust guarantees it is the
// number the figure actually draws (`Visual::things`, and `well_formed`
// refuses a round that asks for more than it shows). The page never counts the
// picture itself, because two places counting the same thing is two places to
// disagree.
// `say` is passed in rather than read off the page's globals. The first draft
// called `readingAloud(run.track)` from inside the tap handler, and
// check-figures.mjs -- which drives a real tap -- fell over on it immediately:
// the bench was reaching out of itself for something only the lesson view
// knows. A seam the checker cannot cross is a seam no test can cross either.
// A placing round: the number line's ticks are the buttons.
//
// The counting round took "how many?" away from four buttons; this takes
// "where?". Asked which of 3, 7, 12, 18 goes here you can often be right by
// elimination, having located nothing; asked to put a finger ON seven you have
// to find it.
//
// One tap is the answer, exactly as on a choice round -- which is why there is
// no "move on" button here and there is one on the counting bench. A counting
// round can be abandoned halfway through with nothing decided; a placing round
// is decided by the first touch, so it can never trap anybody.
//
// What it does differently from a choice round is what happens when the answer
// is wrong: your tick is marked AND the right one is marked beside it, and the
// gap between the two stays on the line while the explanation is read. A child
// who put seven where twelve goes needs to see the distance. Being told the
// number is what the four buttons already failed at.
//
// `say` comes in as an argument for the reason the counting bench learned the
// hard way: a bench that reaches for a page global is a bench no checker can
// drive.
function placeBench(r, onDone, say) {
  const want = Number(r.place);
  const fig = drawFigure(r.visual);
  const spots = [...fig.querySelectorAll('circle')].filter((c) => c.getAttribute('data-at') !== null);
  // A graduated figure may also carry the ANSWER AS A PICTURE, prepared by the
  // renderer and hidden. The vessel does: one invisible body of water per
  // mark, so that answering "pour it to sixty" can fill the jug to sixty
  // instead of putting a dot in the air above it. Found by attribute, like
  // everything else here, so the checker's tag-only DOM can find it too; empty
  // for a number line, where a dot on the line is exactly the right answer and
  // nothing extra happens.
  const levels = [...fig.querySelectorAll('rect')].filter(
    (x) => x.getAttribute('data-at') !== null
  );
  const pourTo = (at) => {
    const want = at.toFixed(4);
    for (const lv of levels) {
      if (lv.getAttribute('data-at') === want) lv.classList.add('poured');
    }
  };
  const box = h('div', { class: 'placing' }, fig);
  const readout = h('div', { class: 'row', style: 'justify-content:center' });
  box.append(readout);
  let live = true;

  const mark = (c, tone, big) => {
    c.setAttribute('fill', toneOf(tone));
    c.setAttribute('stroke', edgeOf(tone));
    c.setAttribute('stroke-width', '1.5');
    c.setAttribute('r', big ? '11' : '9');
    c.classList.add('mark');
    c.style.setProperty('--i', '0');
  };

  const touch = (c) => {
    if (!live) return;
    live = false;
    const at = Number(c.getAttribute('data-at'));
    const won = Math.abs(at - want) < 1e-3;
    box.classList.add('done');
    spots.forEach((o) => o.removeAttribute('tabindex'));
    mark(c, won ? 'key' : 'other', true);
    // Fill to where they actually poured, right or wrong. The jug shows what
    // they did; the readout below says what was asked for. Showing the TRUE
    // level instead would quietly rewrite the mistake, and the house rule here
    // is the other way round -- the page shows the truth, and for a pour the
    // truth is where the hand stopped.
    pourTo(at);
    if (!won) {
      // Where it should have gone, marked in the key tone, left on the line.
      const right = spots.find((o) => Math.abs(Number(o.getAttribute('data-at')) - want) < 1e-3);
      if (right) mark(right, 'key', true);
    }
    readout.append(h('span', { class: 'chose' + (won ? ' right' : '') }, String(want)));
    if (say) say(want);
    onDone(won);
  };

  spots.forEach((c) => {
    c.setAttribute('tabindex', '0');
    c.setAttribute('role', 'button');
    c.addEventListener('click', () => touch(c));
    c.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        touch(c);
      }
    });
  });

  return box;
}

function countBench(r, onDone, say) {
  const want = r.tally | 0;
  const fig = drawFigure(r.visual);
  const spots = [...fig.querySelectorAll('circle')];
  let got = 0;
  let live = true;

  const readout = h('div', { class: 'tally' }, h('span', { class: 'n' }, '0'), h('span', { class: 'of' }, `of ${want}`));

  const finishUp = (won) => {
    if (!live) return;
    live = false;
    spots.forEach((c) => {
      c.classList.remove('tapme');
      c.removeAttribute('tabindex');
    });
    onDone(won);
  };

  const touch = (c, k) => {
    if (!live || c.dataset.counted) return;
    c.dataset.counted = '1';
    got += 1;
    c.setAttribute('fill', toneOf('subject'));
    // The rim, not bare `none`. A dot the learner filled has to end up looking
    // exactly like a dot the page filled, and since the restyle a filled dot
    // has an edge. The gleam needs no line here: the stylesheet hangs it off
    // the `lit` class added four lines down.
    c.setAttribute('stroke', edgeOf('subject'));
    c.setAttribute('stroke-width', '1.5');
    c.removeAttribute('stroke-dasharray');
    c.classList.remove('tapme');
    // Reusing the figure's own arrival animation, so a dot you count looks
    // exactly like a dot the page counted for you in any other lesson. One
    // vocabulary of motion, not two.
    c.classList.add('lit');
    c.style.setProperty('--i', '0');
    readout.querySelector('.n').textContent = String(got);
    // The number spoken as it is touched is the point for a learner who cannot
    // read it: the sound, the touch and the dot filling are the same event.
    if (say) say(got);
    if (got >= want) {
      readout.classList.add('done');
      setTimeout(() => finishUp(true), 450);
    }
  };

  spots.forEach((c, k) => {
    c.classList.add('tapme');
    c.setAttribute('tabindex', '0');
    c.setAttribute('role', 'button');
    c.addEventListener('click', () => touch(c, k));
    c.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        touch(c, k);
      }
    });
  });

  return h(
    'div',
    { class: 'counting' },
    fig,
    readout,
    // The way out, beside the thing it is a way out of. A child who stops
    // enjoying it mid-count must not be trapped in a round with no button on
    // it; the lesson goes on and the explanation still arrives.
    h(
      'div',
      { class: 'row' },
      h('button', { class: 'btn', type: 'button', onclick: () => finishUp(false) }, 'move on')
    )
  );
}

// A fill-in-the-missing-part round: touch the tile that belongs in the gap.
//
// Asked for on 2026-12-27, when the owner watched his four-year-old and named
// the shapes the child actually reaches for -- *"match the following, fil in
// the missing part kind of thing"*. This one is first because the child
// already likes it and `number-track` already asked it with four buttons, so
// there is a straight before-and-after: the row of numbers with one empty
// place used to be a question with abstract buttons below it, and now the
// empty place is a hole you fill by touching a tile and watching the number
// drop in.
//
// What it does that four buttons could not is put the answer back INTO the
// picture. A button says "the answer is 5"; a tile dropped into the gap says
// "5 is the number that was missing from THIS row, right here". The figure is
// complete afterwards and reads as the thing it is -- a row of counting
// numbers in order -- which is the lesson.
//
// It has a right answer, so one tap decides it, exactly like the placing round
// and unlike the two benches that can be abandoned half-done: there is no
// "move on", because a round settled by its first touch can never trap anybody.
// On a miss the gap is filled with the number that really belonged and the tile
// that fits is marked, so the completed row is correct either way and the child
// sees where their tile should have gone -- the same thing `placeBench` does by
// leaving the right tick marked beside the wrong one.
//
// `say` comes in as an argument, not read off a page global, for the reason the
// counting bench learned the hard way: a bench that reaches for a global is a
// bench no checker can drive.
function fillBench(r, onDone, say) {
  const fill = r.fill;
  const fig = drawFigure(r.visual);
  // The gap the renderer tagged -- the one `?` on the line. Found by attribute,
  // the way `placeBench` finds its ticks, so the checker's tagless DOM can find
  // it too. `null` when the figure has no gap, which Rust refuses to ship but
  // the bench still guards against rather than throwing on.
  const gap = [...fig.querySelectorAll('text')].find((t) => t.getAttribute('data-gap') !== null);
  const tray = h('div', { class: 'tiles' });
  const box = h('div', { class: 'filling' }, fig, tray);
  let live = true;

  // Held in an array, not read back off `tray` afterwards: the figure checker's
  // DOM has no `.children`, and a bench that reaches for a browser-only property
  // is a bench no checker can drive -- the same lesson the counting bench
  // learned about page globals. The checker caught exactly this.
  const tiles = fill.pieces.map((label, i) => {
    const b = h('button', { class: 'tile', type: 'button' }, label);
    b.addEventListener('click', () => settle(i));
    b.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        settle(i);
      }
    });
    return b;
  });

  function settle(i) {
    if (!live) return;
    live = false;
    const won = i === fill.fits;
    if (gap) {
      // The chosen number drops into the gap, in the key tone on a hit and the
      // "other" tone on a miss -- but filled with the number that truly belongs
      // either way, so the row is never left wrong.
      gap.textContent = won ? fill.pieces[i] : fill.pieces[fill.fits];
      gap.classList.remove('gap');
      gap.classList.add('landed', won ? 'right' : 'wrong');
      gap.setAttribute('fill', toneOf(won ? 'key' : 'other'));
      gap.style.setProperty('--i', '0');
    }
    tiles.forEach((t, j) => {
      t.disabled = true;
      if (j === fill.fits) t.classList.add('right');
      else if (j === i) t.classList.add('wrong');
      else t.classList.add('dim');
    });
    if (won) tiles[i].classList.add('chosen');
    if (say) say(fill.pieces[fill.fits]);
    onDone(won);
  }

  tray.append(...tiles);
  return box;
}

// ---------------------------------------------------------------------------
// match the following
//
// The second shape the owner named on 2026-12-27, watching his four-year-old:
// *"he is very akin to match the following, fil in the missing part kind of
// thing"*.
//
// Every other round on this page asks about ONE picture. This is the only one
// that asks what tells two pictures APART, and that is a different act: to be
// sure which frame holds the seven you have to read the one beside it too.
// Reading a number off a picture is counting. Holding two amounts side by side
// is comparing, and comparing is where arithmetic starts.
//
// ## Three decisions worth the words
//
// **Joined pairs leave the columns and stack up underneath.** They could just
// as easily grey out in place, which is less code. But then the round ends
// with two empty columns and nothing to look at, and the finished table IS the
// lesson — four frames each sitting beside its own numeral, in the
// order they were found. The same reason a fill round leaves the row reading
// 3, 4, 5, 6, 7 instead of just saying "right".
//
// **A wrong join is not fatal and not final.** Both cards are marked as not
// going together and STAY IN PLAY, and the round is not over until every row
// is correctly joined. So the page can never finish in a wrong state, and a
// child who gets one wrong still ends up looking at the true table.
// `onDone(wrong === 0)` is what the score hears; the screen only ever shows
// the truth.
//
// The mark does not move. `learn.css` says why, next to the answer tiles:
// rule 7 forbids punishment, and a shake is one. A wrong pair is told apart
// by a quiet still outline, never by being jostled.
//
// **Elimination is the method, not a cheat.** With four rows, pairing the
// three you are sure of leaves the fourth forced. That is not a hole in the
// round — working out the last one by ruling out the others is exactly
// what "which of these is different" teaches, and it is why three rows is the
// floor in Rust: with two there is no ruling out to do.
//
// No timers anywhere. The mark clears on the next touch rather than after
// 500ms, so a mistake stays visible for exactly as long as the child is still
// looking at it, and the state is something `check-figures.mjs` can observe
// rather than something that has already expired by the time it looks.
// ---------------------------------------------------------------------------
// THE AIMING BENCH, added 2026-12-29.
//
// The first round here that is not answered. There is no right choice to
// recognise and no number to produce: there is a gap, and either you are
// across it or you are in it. So, like the matching bench, THE ROUND CAN ONLY
// END BY SUCCEEDING -- a short jump is not marked wrong, it just does not get
// you across, and you try again. The score remembers the attempt; the pit
// says the rest.
//
// It draws nothing itself. `gap.js` owns the picture and `/play/hop.json`
// owns the physics, which is the same arrangement the workshop uses.
// ---------------------------------------------------------------------------
function aimBench(r, onDone, say) {
  const a = r.aim;
  let angle = 45;
  let tries = 0;
  let flying = null;
  let shot = null;
  let spent = false;

  const stage = h('div', { class: 'stage aimstage', onclick: () => fart() });
  const reading = h('span', { class: 'reading' }, '45°');
  const note = h('p', { class: 'said' }, '');

  // Their own character if this browser has made one -- the workshop and the
  // lesson are the same game.
  let who = '';
  try {
    who = localStorage.getItem('supernoobie.who') || '';
  } catch (e) {
    /* a locked-down browser just gets the starter */
  }

  const ask = async (extra) => {
    const q = new URLSearchParams({ angle: angle, speed: a.speed, gap: a.gap });
    if (who) q.set('c', who);
    // The fart's strength comes from the lesson, never from here. A bench that
    // invented its own would be promising a jump `well_formed` never checked.
    if (a.puff > 0) q.set('p', a.puff);
    if (extra !== undefined) q.set('puff', extra);
    const res = await fetch('/play/hop.json?' + q.toString());
    if (!res.ok) throw new Error('hop.json said ' + res.status);
    return res.json();
  };

  const paint = (at) => {
    if (shot) stage.replaceChildren(window.drawGap(shot, at));
  };

  const setAngle = async (v) => {
    if (flying) return;
    angle = Math.max(a.low, Math.min(a.high, v));
    reading.textContent = angle.toFixed(0) + '\u00b0';
    try {
      shot = await ask();
      paint(0);
    } catch (e) {
      note.textContent = 'could not reach the ground';
    }
  };

  const step = () => {
    if (!flying) return;
    const at = (performance.now() - flying) / 1000;
    if (at >= shot.lands) {
      flying = null;
      paint(shot.lands);
      if (shot.clears) {
        box.classList.add('closed');
        note.textContent = 'across.';
        onDone(tries === 1);
      } else {
        // Not "wrong". Short.
        const by = (shot.gap - shot.range).toFixed(1);
        note.textContent =
          a.puff > 0 && !spent
            ? 'short by ' + by + ' m — and you never used the fart.'
            : 'short by ' + by + ' m. Try another angle.';
      }
      return;
    }
    paint(at);
    requestAnimationFrame(step);
  };

  const jump = () => {
    if (flying || !shot) return;
    tries += 1;
    spent = false;
    note.textContent = a.puff > 0 ? 'tap the picture at the top to fart' : '';
    flying = performance.now();
    step();
  };

  // ONE fart per jump, spent whenever they tap. Rust is asked for the WHOLE
  // throw again with the puff in it, and the flight carries on at the same
  // moment -- so the arc that appears is the real one and not a patch over the
  // one already drawn.
  const fart = async () => {
    if (!flying || spent || !(a.puff > 0)) return;
    const at = (performance.now() - flying) / 1000;
    // Whether a tap counts is the server's to say, not ours -- it owns the
    // rule that a fart only works on the way down, and we would only be
    // keeping a second copy of it that could drift. So send the tap and read
    // `puffedAt` back: null means too early, and the fart is NOT spent,
    // because rule 7 forbids punishing a try.
    spent = true;
    try {
      const next = await ask(at);
      if (next.puffedAt == null) {
        spent = false;
        note.textContent = 'not yet \u2014 wait until you stop going up';
        return;
      }
      shot = next;
      note.textContent = 'pfff';
    } catch (e) {
      // Keep flying on the old arc rather than dropping them mid-air.
      spent = false;
    }
  };

  const knob = h(
    'div',
    { class: 'knob' },
    h('span', { class: 'word' }, 'angle'),
    h(
      'button',
      { type: 'button', 'aria-label': 'shallower', onclick: () => setAngle(angle - 5) },
      '\u2212'
    ),
    reading,
    h('button', { type: 'button', 'aria-label': 'steeper', onclick: () => setAngle(angle + 5) }, '+')
  );

  const box = h(
    'div',
    { class: 'aiming' },
    stage,
    knob,
    h(
      'div',
      { class: 'row', style: 'margin-top:.6rem' },
      h('button', { class: 'btn primary', type: 'button', onclick: jump }, 'jump')
    ),
    note
  );

  setAngle(45);
  return box;
}

function matchBench(r, onDone, say) {
  const m = r.pairs;
  const done = h('div', { class: 'mdone' });
  const pics = h('div', { class: 'mcol mpics' });
  const labs = h('div', { class: 'mcol mlabs' });
  const box = h('div', { class: 'matching' }, h('div', { class: 'mcols' }, pics, labs), done);

  let pick = null; // {side, i} -- the one card currently waiting for a partner
  let wrong = 0;
  let left = m.rows.length;
  let live = true;

  // Held in arrays rather than read back off the DOM, for the reason
  // `fillBench` records: the checker's DOM matches selectors by TAG only, so a
  // bench that reaches for `.mcard` is a bench no checker can drive.
  // Real `<button>` elements, not divs wearing `role="button"`. Three reasons
  // and all of them earned: Enter and Space already work, focus order is
  // already right, and `check-figures.mjs` can find them — its DOM matches
  // selectors by TAG, so a bench built from anonymous divs is a bench no
  // checker can drive, and an unreachable card is exactly as silent as a NaN.
  const picCards = m.rows.map((row, i) =>
    h(
      'button',
      { class: 'mcard mpic', type: 'button', onclick: () => choose('pic', i) },
      drawFigure(row.shows)
    )
  );
  const labCards = m.shown.map((owner, k) =>
    h(
      'button',
      { class: 'mcard mlab', type: 'button', onclick: () => choose('lab', k) },
      h('span', { class: 'mword' }, m.rows[owner].label)
    )
  );
  const cardsOf = (side) => (side === 'pic' ? picCards : labCards);

  function clearPick() {
    if (pick) cardsOf(pick.side)[pick.i].classList.remove('picked');
    pick = null;
  }

  function choose(side, i) {
    if (!live) return;
    const card = cardsOf(side)[i];
    if (card.classList.contains('joined')) return;
    // Any touch clears the last mistake, so the mark needs no clock.
    for (const c of picCards) c.classList.remove('apart');
    for (const c of labCards) c.classList.remove('apart');
    if (pick && pick.side === side) {
      // Tapping the same column again moves the selection rather than doing
      // nothing: a child who picked the wrong frame should be able to change
      // their mind by touching the right one, not by hunting for a cancel.
      const was = pick.i;
      clearPick();
      if (was === i) return;
      pick = { side, i };
      card.classList.add('picked');
      return;
    }
    if (!pick) {
      pick = { side, i };
      card.classList.add('picked');
      return;
    }
    const pi = side === 'pic' ? i : pick.i;
    const lk = side === 'lab' ? i : pick.i;
    clearPick();
    join(pi, lk);
  }

  function join(pi, lk) {
    const pc = picCards[pi];
    const lc = labCards[lk];
    if (m.shown[lk] !== pi) {
      wrong++;
      pc.classList.add('apart');
      lc.classList.add('apart');
      return;
    }
    pc.classList.add('joined');
    lc.classList.add('joined');
    pc.disabled = true;
    lc.disabled = true;
    // The pair moves out of the columns and into the table building up below.
    // `append` moves a node in a browser; in the checker's stub it copies, which
    // costs that script a duplicate figure to sweep and nothing else.
    done.append(h('div', { class: 'mrow' }, pc, lc));
    if (say) say(m.rows[pi].label);
    left--;
    if (left === 0) {
      live = false;
      // Both columns are empty now and hidden, so the rule that separated them
      // from the finished table has nothing left above it and reads as a stray
      // line across the top of the page. Said here rather than with `:has`,
      // which would make a cosmetic detail depend on a selector this file does
      // not otherwise need.
      box.classList.add('closed');
      onDone(wrong === 0);
    }
  }

  pics.append(...picCards);
  labs.append(...labCards);
  return box;
}

// ---------------------------------------------------------------------------
// the hoard
//
// Asked for on 2026-12-27, in these words: *"something collected across
// days"*. The constraint set with it is the whole design: it has to be made
// OF the mathematics rather than bolted beside it. A sticker per lesson is a
// bribe. There is already an `xp` number in this store doing exactly that, and
// it teaches nobody anything.
//
// So the hoard is one bead per round ever answered right, and it is drawn as
// PLACE VALUE. Ten beads in the ones frame do not become eleven: the frame
// empties and a single bead appears in the tens frame. That is not a metaphor
// for carrying, it IS carrying, and a child watching his own collection do it
// is watching the thing `tens-and-ones`, `bonds-to-ten` and `grouping` all
// spend six rounds explaining.
//
// It is also, quietly, the answer to "how much is a hundred?". A hundred is
// how long it takes to fill the middle frame. Nothing on this page can tell
// somebody that; only collecting a hundred of something can.
//
// `localStorage` and nowhere else, like the streak: no account, no server
// record, nothing to leak, and his to clear whenever he likes.
function hoard(n, arrived) {
  const total = Math.max(0, n | 0);
  const ones = total % 10;
  const tens = Math.floor(total / 10) % 10;
  const hundreds = Math.min(10, Math.floor(total / 100));

  const frame = (lit, name) =>
    h(
      'div',
      { class: 'frame' },
      drawFigure({ kind: 'dots', rows: 2, cols: 5, lit, pair: false, struck: 0 }),
      h('span', { class: 'fname' }, name)
    );

  return h(
    'div',
    { class: 'hoard' },
    // Written large-to-small, the way a number is written, so the picture and
    // the numeral agree about which end is which.
    h('div', { class: 'frames' }, frame(hundreds, 'hundreds'), frame(tens, 'tens'), frame(ones, 'ones')),
    h(
      'p',
      { class: 'hcount' },
      h('b', {}, String(total)),
      total === 1 ? ' bead, ever' : ' beads, ever',
      arrived > 0 ? ` · ${arrived} today` : ''
    )
  );
}

// ---------------------------------------------------------------------------
// the play
//
// Something to fiddle with, before anything is asked. Asked for on 2026-12-27:
// *"it immediately jumps to question, let it be an interactive shell with
// slider, buttons clicker etc that gives the understanding of the subject and
// then moves to the question"*.
//
// **The play is the `idea`, for somebody who cannot read the `idea`.** For a
// reader the lesson teaches in prose and then asks; for a four-year-old the
// prose does not arrive, so the lesson only asks. This carries the same load
// the paragraphs carry, by hand instead of by eye.
//
// Slider AND steppers, both, and not for symmetry. A slider is how you SWEEP
// and see a trend; a stepper is how you go up by exactly one, which is the
// whole of early number -- and a four-year-old cannot drag precisely, so the
// steppers are the path that actually works and the slider is the one that
// shows the shape of the thing.
//
// The page is handed every setting, each with its figure already drawn by the
// server. It never computes what a setting looks like, so it cannot disagree
// with Rust about one. The same reason figures are descriptions at all.
function playView(pl, onDone, track) {
  let at = Math.min(pl.start | 0, pl.steps.length - 1);

  const fig = h('div', { class: 'pfig' });
  const num = h('div', { class: 'pnum' });
  const cap = h('p', { class: 'pcap' });
  const slider = h('input', {
    type: 'range', min: '0', max: String(pl.steps.length - 1), value: String(at),
    class: 'pslide', 'aria-label': 'change the picture',
  });

  const show = (spoken) => {
    const st = pl.steps[at];
    fig.replaceChildren(drawFigure(st.visual));
    num.textContent = String(st.n);
    // A caption that is only the number is already on the screen, twice the
    // size, directly above. Printing it again is noise -- and for a learner
    // who is matching a shape to a numeral, two numerals is one more thing to
    // work out than there needs to be.
    cap.textContent = st.caption === String(st.n) ? '' : st.caption;
    slider.value = String(at);
    down.disabled = at === 0;
    up.disabled = at === pl.steps.length - 1;
    // Said out loud when the hand moved it, never on first paint. A page that
    // starts talking by itself is the worst thing on it, and the rule is
    // already settled elsewhere in this file: the voice follows a gesture.
    if (spoken && readingAloud(track)) speech.say(st.caption);
  };

  const step = (d) => {
    const next = Math.min(pl.steps.length - 1, Math.max(0, at + d));
    if (next === at) return;
    at = next;
    show(true);
  };

  // Big, and labelled with signs rather than words, because the person most
  // likely to press them cannot read either word.
  const down = h('button', { class: 'pstep', type: 'button', 'aria-label': 'one fewer', onclick: () => step(-1) }, '−');
  const up = h('button', { class: 'pstep', type: 'button', 'aria-label': 'one more', onclick: () => step(1) }, '+');
  slider.addEventListener('input', () => {
    at = Math.min(pl.steps.length - 1, Math.max(0, slider.value | 0));
    show(true);
  });

  show(false);

  return h(
    'div',
    { class: 'play' },
    h('p', { class: 'psays' }, pl.says),
    fig,
    h('div', { class: 'preadout' }, down, num, up),
    slider,
    cap,
    // The way on, and only a way on: there is nothing to get wrong here, so
    // there is nothing to escape from. It is deliberately not the primary
    // button -- the play is the lesson, and hurrying past it is the habit this
    // whole screen exists to break.
    h(
      'div',
      { class: 'row', style: 'justify-content:center;margin-top:1rem' },
      h('button', { class: 'btn', type: 'button', onclick: onDone }, 'ask me questions →')
    )
  );
}

function lessonView() {
  const l = run.lesson;
  // The play comes first, and only once. A lesson that has one opens on it
  // rather than on a question -- which is the entire change, and the reason
  // it is checked here rather than tucked inside the round view: there must
  // be no path that reaches round zero without passing through it.
  if (l.play && !run.played && run.at === 0) {
    return h(
      'div',
      { class: 'sheet' },
      h('h2', {}, l.title),
      h('p', { class: 'hk' }, l.hook),
      playView(
        l.play,
        () => {
          run.played = true;
          draw();
          window.scrollTo({ top: 0, behavior: 'smooth' });
        },
        run.track
      )
    );
  }
  const r = l.rounds[run.at];

  const pips = h(
    'div',
    { class: 'pips' },
    l.rounds.map((_, i) =>
      h('div', {
        class: 'pip' + (run.marks[i] === true ? ' good' : run.marks[i] === false ? ' bad' : i === run.at ? ' at' : ''),
      })
    )
  );

  if (!r) return h('div', { class: 'sheet' }, pips, finish());

  const choices = h('div', { class: 'choices' });
  const why = h('div', {});

  // **A construction round shows a bench, not buttons.** When `r.build` is set
  // there is nothing to pick: the learner wires a circuit, and the page reveals
  // the explanation the moment it matches the target. `onSolved(true)` is the
  // win; `onSolved(false)` is the "skip for now" that keeps a stuck reader from
  // being trapped, since there is no wrong answer here to move them along.
  // **A counting round makes the figure the buttons.** `r.tally` says how many
  // things are there; the learner touches each one. Same `why` afterwards, same
  // "move on" escape as the bench, and the same rule that the explanation
  // arrives either way.
  // **A placing round makes the number line the buttons.** `r.place` says
  // which number the finger goes on. Unlike the two benches above it has a
  // right answer, so one tap decides it and the pip is a real win or a real
  // mistake -- and for that same reason it needs no "move on", since a round
  // settled by its first touch can never trap anybody.
  if (r.place !== null && r.place !== undefined) {
    const land = (won) => {
      if (run.marks[run.at] !== undefined) return;
      run.marks[run.at] = won;
      why.append(
        h(
          'div',
          { class: 'why' },
          h('span', { class: 'lead' }, won ? 'found it — and here is why' : 'here is where it goes'),
          h('p', {}, r.why),
          cameFrom(r),
          h(
            'div',
            { class: 'row', style: 'margin-top:.9rem' },
            h('button', { class: 'btn primary', onclick: next }, run.at + 1 < l.rounds.length ? 'next →' : 'finish')
          )
        )
      );
      why.querySelector('.btn').focus();
      window.scrollTo({ top: document.body.scrollHeight, behavior: 'smooth' });
    };
    const bench = placeBench(r, land, (n) => {
      if (readingAloud(run.track)) speech.say(String(n));
    });
    return h(
      'div',
      { class: 'sheet' },
      pips,
      h('h2', {}, l.title),
      h('p', { class: 'hk' }, l.hook),
      h(
        'details',
        // Open by default on the first round -- EXCEPT when that round is
        // something to do. A lesson that opens with a gap to cross must not
        // bury it under six paragraphs; the prose is better read once you
        // have felt what it is about. "Play before questions", 2026-12-27.
        { class: 'idea-box', open: run.at === 0 ? '' : null },
        h(
          'summary',
          {},
          r.aim ? 'what is going on here' : run.at === 0 ? 'read this first' : 'the idea, again'
        ),
        h('div', { class: 'idea' }, l.idea.map((p) => h('p', {}, p)))
      ),
      h(
        'div',
        { class: 'askrow' },
        h('p', { class: 'prompt' }, r.prompt),
        speech.can
          ? h('button', { class: 'say', type: 'button', title: 'read it out again', 'aria-label': 'read the question out loud', onclick: () => speech.say(r.prompt) }, '🔉')
          : null
      ),
      bench,
      why
    );
  }
  if (r.tally) {
    const land = (counted) => {
      if (run.marks[run.at] !== undefined) return;
      // Counting all of them is a win. Moving on part-way is neither a win nor
      // a mistake -- `null` leaves the pip neutral, because giving up on a
      // count is not a wrong answer and must not be scored as one.
      run.marks[run.at] = counted ? true : null;
      why.append(
        h(
          'div',
          { class: 'why' },
          h('span', { class: 'lead' }, counted ? 'counted them — and here is what it means' : 'here is what it means'),
          h('p', {}, r.why),
          cameFrom(r),
          h(
            'div',
            { class: 'row', style: 'margin-top:.9rem' },
            h('button', { class: 'btn primary', onclick: next }, run.at + 1 < l.rounds.length ? 'next →' : 'finish')
          )
        )
      );
      if (readingAloud(run.track)) speech.say(counted ? `${r.tally}` : 'Here is what it means');
      why.querySelector('.btn').focus();
      window.scrollTo({ top: document.body.scrollHeight, behavior: 'smooth' });
    };
    const bench = countBench(r, land, (n) => {
      if (readingAloud(run.track)) speech.say(String(n));
    });
    return h(
      'div',
      { class: 'sheet' },
      pips,
      h('h2', {}, l.title),
      h('p', { class: 'hk' }, l.hook),
      h(
        'details',
        { class: 'idea-box', open: run.at === 0 ? '' : null },
        h('summary', {}, run.at === 0 ? 'read this first' : 'the idea, again'),
        h('div', { class: 'idea' }, l.idea.map((p) => h('p', {}, p)))
      ),
      h(
        'div',
        { class: 'askrow' },
        h('p', { class: 'prompt' }, r.prompt),
        speech.can
          ? h('button', { class: 'say', type: 'button', title: 'read it out again', 'aria-label': 'read the question out loud', onclick: () => speech.say(r.prompt) }, '🔉')
          : null
      ),
      bench,
      why
    );
  }

  if (r.build) {
    const reveal = (won) => {
      if (run.marks[run.at] !== undefined) return;
      run.marks[run.at] = won ? true : null; // null: moved on without solving
      why.append(
        h(
          'div',
          { class: 'why' },
          h('span', { class: 'lead' }, won ? 'built it — and here is why it works' : 'here is how it goes'),
          h('p', {}, r.why),
          cameFrom(r),
          h(
            'div',
            { class: 'row', style: 'margin-top:.9rem' },
            h('button', { class: 'btn primary', onclick: next }, run.at + 1 < l.rounds.length ? 'next →' : 'finish')
          )
        )
      );
      if (readingAloud(run.track)) speech.say(won ? 'You built it' : 'Here is how it goes');
      why.querySelector('.btn').focus();
      window.scrollTo({ top: document.body.scrollHeight, behavior: 'smooth' });
    };
    const bench = buildBench(r, reveal);
    return h(
      'div',
      { class: 'sheet' },
      pips,
      h('h2', {}, l.title),
      h('p', { class: 'hk' }, l.hook),
      h(
        'details',
        { class: 'idea-box', open: run.at === 0 ? '' : null },
        h('summary', {}, run.at === 0 ? 'read this first' : 'the idea, again'),
        h('div', { class: 'idea' }, l.idea.map((p) => h('p', {}, p)))
      ),
      h(
        'div',
        { class: 'askrow' },
        h('p', { class: 'prompt' }, r.prompt),
        speech.can
          ? h('button', { class: 'say', type: 'button', title: 'read it out again', 'aria-label': 'read the question out loud', onclick: () => speech.say(r.prompt) }, '🔉')
          : null
      ),
      bench,
      why
    );
  }

  // **The two shapes that put the answer into the picture itself.**
  //
  // A fill round makes the figure's gap the answer slot: `r.fill` carries the
  // tiles and which one belongs, and the learner touches a tile and watches it
  // drop into the `?` on the line. A matching round makes the whole table the
  // answer: `r.pairs` carries the rows, and joining them correctly builds it.
  //
  // They share this block because the sheet around them is identical — the
  // same pips, title, hook, idea-box, prompt and why. Only the bench and the
  // wording of the verdict differ, which is two ternaries rather than a sixth
  // copy of forty lines.
  //
  // Both settle themselves and have a right answer, so both move the kid level
  // (a run of three) and neither needs a "move on" button.
  if (r.fill || r.pairs || r.aim) {
    const land = (won) => {
      if (run.marks[run.at] !== undefined) return;
      run.marks[run.at] = won;
      if (run.track === 'kid') noteKidAnswer(won);
      why.append(
        h(
          'div',
          { class: 'why' },
          h(
            'span',
            { class: 'lead' },
            won
              ? r.aim
                ? 'across, first go — and here is why'
                : r.pairs
                  ? 'all joined — and here is why'
                  : 'that fits — and here is why'
              : r.aim
                ? 'across in the end — here is what was going on'
                : r.pairs
                  ? 'joined in the end — here is the quick way'
                  : 'here is what goes there'
          ),
          h('p', {}, r.why),
          cameFrom(r),
          h(
            'div',
            { class: 'row', style: 'margin-top:.9rem' },
            h('button', { class: 'btn primary', onclick: next }, run.at + 1 < l.rounds.length ? 'next →' : 'finish')
          )
        )
      );
      if (readingAloud(run.track)) speech.say(won ? 'Yes' : 'Not quite');
      why.querySelector('.btn').focus();
      window.scrollTo({ top: document.body.scrollHeight, behavior: 'smooth' });
    };
    const speak = (n) => {
      if (readingAloud(run.track)) speech.say(String(n));
    };
    const bench = r.aim
      ? aimBench(r, land, speak)
      : r.pairs
        ? matchBench(r, land, speak)
        : fillBench(r, land, speak);
    return h(
      'div',
      { class: 'sheet' },
      pips,
      h('h2', {}, l.title),
      h('p', { class: 'hk' }, l.hook),
      h(
        'details',
        // Open by default on the first round -- EXCEPT when that round is
        // something to DO. A lesson that opens with a gap to cross must not
        // bury it under six paragraphs; the prose reads better once you have
        // felt what it is about. "Play before questions", 2026-12-27.
        { class: 'idea-box', open: run.at === 0 && !r.aim ? '' : null },
        h(
          'summary',
          {},
          r.aim ? 'what is going on here' : run.at === 0 ? 'read this first' : 'the idea, again'
        ),
        h('div', { class: 'idea' }, l.idea.map((p) => h('p', {}, p)))
      ),
      h(
        'div',
        { class: 'askrow' },
        h('p', { class: 'prompt' }, r.prompt),
        speech.can
          ? h('button', { class: 'say', type: 'button', title: 'read it out again', 'aria-label': 'read the question out loud', onclick: () => speech.say(r.prompt) }, '🔉')
          : null
      ),
      bench,
      why
    );
  }

  r.choices.forEach((text, i) => {
    const b = h('button', { class: 'choice', type: 'button' }, text);
    b.addEventListener('click', () => {
      if (run.marks[run.at] !== undefined) return;
      const right = i === r.answer;
      run.marks[run.at] = right;
      // Move the kid track's level on a run of three, quietly. Only the kid
      // track has levels, so a grown-up's answers leave it alone; the new level
      // is read at the next fetch, never mid-lesson.
      if (run.track === 'kid') noteKidAnswer(right);
      [...choices.children].forEach((c, j) => {
        c.disabled = true;
        if (j === r.answer) c.classList.add('right');
        else if (j === i) c.classList.add('wrong');
        else c.classList.add('dim');
      });
      // Celebrate only the button the child actually chose, and only when it
      // was right -- so the correct answer shown after a miss (also `.right`)
      // does not pop as if the miss were a win. See `.choice.right.chosen`.
      if (right) choices.children[i].classList.add('chosen');
      // **The explanation appears whether the answer was right or wrong.**
      // A lucky guess is exactly the moment somebody needs the reason, and a
      // page that only explains mistakes teaches nobody who is doing well.
      why.append(
        h(
          'div',
          { class: 'why' },
          h('span', { class: 'lead' }, right ? 'right — and here is why' : 'not quite — here is why'),
          h('p', {}, r.why),
          cameFrom(r),
          h(
            'div',
            { class: 'row', style: 'margin-top:.9rem' },
            h('button', { class: 'btn primary', onclick: next }, run.at + 1 < l.rounds.length ? 'next →' : 'finish')
          )
        )
      );
      // **A verdict, not the paragraph.**
      //
      // This used to speak `r.why` in full after every single round. A `why`
      // is at least sixty characters by rule and usually three sentences, so
      // six rounds meant six paragraphs read aloud at rate 0.9 -- and on
      // 2026-12-17 a four-year-old sat through it and his father reported the
      // page talked far too much. He is also not an English speaker and learns
      // by looking, which makes a spoken English paragraph worse than silence:
      // it covers the figure he is actually reading.
      //
      // So the voice now says only whether he was right. The explanation stays
      // on SCREEN, where it has always been aimed -- at level 1 the words are
      // for the parent, and a parent can read faster than any synthesiser can
      // talk.
      if (readingAloud(run.track)) {
        speech.say(right ? 'Yes' : 'Not quite');
      }
      why.querySelector('.btn').focus();
    });
    choices.append(b);
  });

  return h(
    'div',
    { class: 'sheet' },
    pips,
    h('h2', {}, l.title),
    h('p', { class: 'hk' }, l.hook),
    h(
      'details',
      { class: 'idea-box', open: run.at === 0 ? '' : null },
      h('summary', {}, run.at === 0 ? 'read this first' : 'the idea, again'),
      h('div', { class: 'idea' }, l.idea.map((p) => h('p', {}, p)))
    ),
    h(
      'div',
      { class: 'askrow' },
      h('p', { class: 'prompt' }, r.prompt),
      speech.can
        ? h(
            'button',
            {
              class: 'say',
              type: 'button',
              title: 'read it out again',
              'aria-label': 'read the question out loud',
              onclick: () => speech.say(r.prompt),
            },
            '🔉'
          )
        : null
    ),
    drawFigure(r.visual),
    choices,
    why
  );
}

function next() {
  run.at += 1;
  draw();
  window.scrollTo({ top: 0, behavior: 'smooth' });
  speakPrompt();
}

function finish() {
  const l = run.lesson;
  const score = run.marks.filter(Boolean).length;
  const total = l.rounds.length;
  const st = recordDone(DAY, run.track, score, total);
  const perfect = score === total;
  return h(
    'div',
    { class: 'seal' },
    h('div', { class: 'mark' }, perfect ? '🏅' : score > total / 2 ? '✨' : '🌱'),
    h('h3', {}, perfect ? 'All of them.' : score > total / 2 ? 'Good run.' : 'Worth another go.'),
    h('p', { class: 'tally' }, `${score} of ${total} first time` + (st.both ? ' · both lessons done today' : '')),
    h('div', { class: 'take' }, h('strong', {}, 'Take away: '), l.takeaway),
    st.grew
      ? h('p', { class: 'tally' }, `🔥 ${st.streak} ${st.streak === 1 ? 'day' : 'days'} in a row`)
      : null,
    hoard(st.beads, score),
    // Said only when it happens, and said plainly, because it is the one event
    // in the whole collection that is a piece of mathematics rather than a
    // milestone: ten ones left the first frame and came back as one ten.
    Math.floor(st.beads / 10) > Math.floor(st.beadsBefore / 10)
      ? h('p', { class: 'carried' }, 'ten ones just became one ten')
      : null,
    h(
      'div',
      { class: 'row', style: 'justify-content:center;margin-top:1rem' },
      // **Practise more** is the primary action, because a child who finishes
      // and wants to keep going is the whole reason this screen was changed:
      // before, the only offer was the same six questions again, and the page
      // dead-ended at the exact moment a four-year-old asked for more
      // (2026-12-17). `practise()` fetches a fresh ATTEMPT of the same lesson --
      // same idea, new numbers -- so there is always a next thing.
      //
      // **Go again** stays, and now means what it says: replay the questions
      // just played, numbers and all. That is still the replay guarantee, kept
      // as its own button rather than being the only option.
      h('button', { class: 'btn primary', onclick: practise }, 'practise more'),
      h('button', { class: 'btn', onclick: goAgain }, 'go again'),
      h('button', { class: 'btn', onclick: leave }, 'back')
    ),
    // **A next thing to learn, offered as a picture.** The four-year-old on
    // 2026-12-17 finished and asked for more, and there was nothing -- a dead
    // end at the exact moment a child wants to continue. "Practise more" above
    // keeps him on this idea; this offers a NEW one, by picture, so following
    // his curiosity does not need a grown-up to read him a menu. A handful here,
    // and the whole shelf one tap further on.
    moreToExplore()
  );
}

// The "or learn something new" strip at the end of a lesson. Kept to a few
// tiles so it invites rather than overwhelms, with the full picture menu one
// tap away. Nothing to show if the track has only the lesson just done.
function moreToExplore() {
  const track = run.track;
  const menu = (DATA[`${track}Menu`] || []).filter((t) => t.slug !== run.slug);
  if (!menu.length) return null;
  return h(
    'div',
    { class: 'more' },
    h('p', { class: 'more-lead' }, track === 'kid' ? 'or learn something new' : 'or follow another idea'),
    topicTiles(track, run.slug, 4),
    menu.length > 4
      ? h('button', { class: 'asLink', onclick: () => openExplore(track) }, 'see all topics →')
      : null
  );
}

// Fetch the next attempt of the lesson just finished -- same idea, fresh
// numbers. This IS a tap, so it carries the gesture iOS needs before `speak()`,
// which is why the first question of the new set can be read straight away.
async function practise() {
  const track = run.track;
  const slug = run.slug;
  const next = (run.attempt || 0) + 1;
  speech.hush();
  try {
    // Carry the slug, so a lesson reached by topic re-rolls THAT lesson rather
    // than jumping to the day's pick. For the day's own lesson the slug is the
    // day's pick, so `&topic=` is a no-op there and the path is one.
    // The level goes too. **It did not, and for a run that is the whole
    // content.** `day.json` falls back to level 1 when nobody says, so a
    // reader at level 3 pressing "practise more" was quietly handed a level-1
    // run -- invisible on an ordinary lesson, where `by_slug` searches the
    // whole shelf and ignores the level, and decisive on a run, which is
    // assembled from the level it is asked for.
    const q =
      `/learn/day.json?day=${encodeURIComponent(DAY)}&level=${kidLevel()}&attempt=${next}` +
      (slug ? `&topic=${encodeURIComponent(slug)}` : '');
    const r = await fetch(q);
    if (!r.ok) throw new Error(`server said ${r.status}`);
    const data = await r.json();
    if (!data[track] || !data[track].rounds || !data[track].rounds.length) throw new Error('empty lesson');
    // `played: true` on practise and replay. Both buttons are an explicit
    // request for more QUESTIONS -- somebody who has just finished the lesson
    // asking to go again does not want the toy put in front of them a second
    // time. Entering the lesson fresh, by door or by topic, always plays.
    run = { track, at: 0, marks: [], lesson: data[track], attempt: next, slug, played: true };
  } catch (e) {
    // Offline, or the fetch failed: replay what we already have rather than
    // leave a dead button. A fresh go at the same numbers still beats nothing.
    run = { track, at: 0, marks: [], lesson: run.lesson, attempt: run.attempt, slug, played: true };
  }
  draw();
  speakPrompt();
}

// Replay the lesson currently in hand -- the same numbers, including a
// practised attempt. The replay guarantee, as a deliberate choice.
function goAgain() {
  speech.hush();
  run = { track: run.track, at: 0, marks: [], lesson: run.lesson, attempt: run.attempt, slug: run.slug, played: true };
  draw();
  speakPrompt();
}

function leave() {
  speech.hush();
  run = null;
  location.hash = '';
  draw();
}

function draw() {
  app.replaceChildren();
  app.append(masthead());
  app.append(run ? lessonView() : explore ? exploreView(explore) : doors());
}

function fail(msg) {
  app.replaceChildren(
    h('div', { class: 'sheet' }, h('h2', {}, 'Could not load today'), h('p', { class: 'hk' }, msg))
  );
}

(async function start() {
  const q = new URLSearchParams(location.search);
  const asked = q.get('day');
  DAY = asked && /^\d{4}-\d{2}-\d{2}$/.test(asked) ? asked : localDay();
  try {
    // The kid lesson is served at the reader's own level, which the browser
    // remembers and the date respects; the grown-up lesson ignores it. A step
    // taken last session shows up here, on the next day's pick, quietly.
    // A topic named in the address is asked for in this same request, so a
    // link to a lesson costs exactly what the day costs -- one fetch.
    const named = q.get('topic');
    const r = await fetch(
      `/learn/day.json?day=${encodeURIComponent(DAY)}&level=${kidLevel()}` +
        (named ? `&topic=${encodeURIComponent(named)}` : '')
    );
    if (!r.ok) throw new Error(`server said ${r.status}`);
    DATA = await r.json();
    DAY = DATA.day || DAY;
  } catch (e) {
    fail(String(e && e.message ? e.message : e));
    return;
  }
  // A lesson named in the address opens straight away.
  //
  // **This used to be a promise the page did not keep.** `day.json` has served
  // `?topic=` since the picture menu was built, and the menu's tiles work --
  // but they work by fetching, and the PAGE ignored the parameter entirely. So
  // every "permanent link to a lesson" handed out, pasted or bookmarked served
  // the day's lesson instead, silently, which is the worst way for a link to
  // fail. The front door now links straight at topics, so the page has to
  // honour them.
  //
  // Not spoken, deliberately: arriving by URL is not a tap, and iOS refuses
  // `speak()` without a gesture. The reader's first tap -- an answer, or the
  // speaker button -- starts the voice, exactly as it does on the day's lesson.
  const topic = q.get('topic');
  if (topic) {
    const lesson = openedByName(topic);
    if (lesson) {
      run = lesson;
      draw();
      return;
    }
  }

  const want = location.hash.replace('#', '');
  if (want === 'kid' || want === 'grown') go(want);
  else if (want === 'explore-kid') explore = 'kid';
  else if (want === 'explore-grown') explore = 'grown';
  if (!run) draw();
})();

// Find the track a slug belongs to and build a run for it, using the lessons
// already in hand. No second fetch: `day.json?topic=` was asked for in the
// opening request, so the named lesson is already the one that track carries.
function openedByName(slug) {
  for (const track of ['kid', 'grown']) {
    const l = DATA[track];
    if (l && l.slug === slug && l.rounds && l.rounds.length) {
      return { track, at: 0, marks: [], lesson: l, attempt: 0, slug };
    }
  }
  return null;
}
