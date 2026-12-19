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
  save(s);
  return { streak: s.streak, grew, xp: s.xp, both: (s.done[day] || []).length >= 2 };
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
// DOM helpers
// ---------------------------------------------------------------------------

function h(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const k in attrs || {}) {
    if (k === 'class') e.className = attrs[k];
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), attrs[k]);
    else if (attrs[k] !== null && attrs[k] !== undefined) e.setAttribute(k, attrs[k]);
  }
  for (const c of kids.flat()) {
    if (c === null || c === undefined || c === false) continue;
    // **Always a text node, never innerHTML.** Lesson text comes from the
    // server and is ours, but "ours today" is a poor reason to build a page by
    // string concatenation, and `textContent` costs nothing.
    e.append(typeof c === 'string' || typeof c === 'number' ? document.createTextNode(String(c)) : c);
  }
  return e;
}

const NS = 'http://www.w3.org/2000/svg';

function s(tag, attrs, ...kids) {
  const e = document.createElementNS(NS, tag);
  for (const k in attrs || {}) {
    if (attrs[k] !== null && attrs[k] !== undefined) e.setAttribute(k, attrs[k]);
  }
  for (const c of kids.flat()) {
    if (c === null || c === undefined || c === false) continue;
    e.append(typeof c === 'string' || typeof c === 'number' ? document.createTextNode(String(c)) : c);
  }
  return e;
}

// A meaning, turned into the colour the stylesheet chose for it. One function,
// so the mapping exists once.
const toneOf = (t) => `var(--${t || 'quiet'})`;

// ---------------------------------------------------------------------------
// the six figures
// ---------------------------------------------------------------------------

function svgBox(w, hh) {
  return s('svg', {
    viewBox: `0 0 ${w} ${hh}`,
    role: 'img',
    preserveAspectRatio: 'xMidYMid meet',
  });
}

// Dots. `pair` fills COLUMN by column so that pairs form and a leftover dot
// stands on its own — which is what makes odd and even visible rather than
// stated. Without it, filling runs along each row in reading order.
function drawDots(v) {
  const rows = Math.max(1, Math.min(12, v.rows | 0));
  const cols = Math.max(1, Math.min(14, v.cols | 0));
  const lit = Math.max(0, Math.min(rows * cols, v.lit | 0));
  // How many of the trailing EMPTY circles are crossed out rather than dashed.
  // Clamped to the empty ones: striking a filled circle would say two opposite
  // things at once, and a lesson that asked for it has a bug, not a figure.
  const struck = Math.max(0, Math.min(rows * cols - lit, v.struck | 0));
  const firstStruck = rows * cols - struck;
  const gap = 34;
  const r = 12;
  const pad = 22;
  const W = cols * gap + pad * 2;
  const H = rows * gap + pad * 2;
  const g = svgBox(W, H);
  g.setAttribute(
    'aria-label',
    struck
      ? `${lit} of ${rows * cols} dots, ${struck} crossed out`
      : `${lit} of ${rows * cols} dots`
  );

  // Pairing lines go behind the dots.
  if (v.pair && rows === 2) {
    for (let c = 0; c < cols; c++) {
      const bothLit = (c + 1) * 2 <= lit;
      if (!bothLit) continue;
      const x = pad + c * gap + gap / 2;
      g.append(
        s('line', {
          x1: x, y1: pad + gap / 2, x2: x, y2: pad + gap + gap / 2,
          stroke: toneOf('key'), 'stroke-width': 3, opacity: 0.45,
        })
      );
    }
  }

  for (let c = 0; c < cols; c++) {
    for (let row = 0; row < rows; row++) {
      const index = v.pair && rows === 2 ? c * rows + row : row * cols + c;
      const on = index < lit;
      const gone = index >= firstStruck;
      const cx = pad + c * gap + gap / 2;
      const cy = pad + row * gap + gap / 2;
      g.append(
        s('circle', {
          cx,
          cy,
          r,
          fill: on ? toneOf('subject') : 'none',
          // A struck circle gets a SOLID outline so the cross has something to
          // sit on; an ordinary empty one stays dashed.
          stroke: on ? 'none' : toneOf(gone ? 'other' : 'quiet'),
          'stroke-width': 2,
          'stroke-dasharray': on || gone ? null : '3 3',
        })
      );
      // The cross. Two strokes, drawn over the circle, meaning "this one is
      // not here any more" -- which a four-year-old reads without a word of
      // English, and which is the entire point of the field.
      if (gone) {
        const d = r * 0.78;
        for (const [x1, y1, x2, y2] of [
          [cx - d, cy - d, cx + d, cy + d],
          [cx - d, cy + d, cx + d, cy - d],
        ]) {
          g.append(
            s('line', {
              x1, y1, x2, y2,
              stroke: toneOf('other'),
              'stroke-width': 3,
              'stroke-linecap': 'round',
            })
          );
        }
      }
    }
  }
  return g;
}

function drawBars(v) {
  const bars = (v.bars || []).slice(0, 8);
  if (!bars.length) return svgBox(10, 10);
  const max = Math.max(...bars.map((b) => Math.abs(b.value)), 1e-9);
  const rowH = 44;
  const W = 520;
  const labelW = 190;
  const H = bars.length * rowH + 16;
  const g = svgBox(W, H);
  bars.forEach((b, i) => {
    const y = 8 + i * rowH;
    const w = Math.max(3, ((W - labelW - 24) * Math.abs(b.value)) / max);
    g.append(s('text', { x: 0, y: y + rowH / 2 + 5 }, b.label));
    g.append(
      s('rect', {
        x: labelW, y: y + 7, width: w, height: rowH - 22,
        rx: 6, fill: toneOf(b.tone),
      })
    );
  });
  return g;
}

function drawLine(v) {
  const from = v.from;
  const to = v.to;
  const span = Math.max(1e-9, to - from);
  const W = 560;
  const H = 110;
  const pad = 30;
  const X = (x) => pad + ((x - from) / span) * (W - pad * 2);
  const axis = 72;
  const g = svgBox(W, H);
  g.append(s('line', { x1: pad, y1: axis, x2: W - pad, y2: axis, stroke: toneOf('quiet'), 'stroke-width': 2 }));

  // Ticks, but never more than will fit. A step of 1 over a range of 300 would
  // be a grey smear; thinning it keeps the line readable and costs nothing,
  // since the marks carry the meaning.
  const count = Math.round(span / (v.step || 1));
  const every = Math.max(1, Math.ceil(count / 24));
  for (let k = 0; k <= count; k += every) {
    const x = X(from + k * (v.step || 1));
    g.append(s('line', { x1: x, y1: axis - 6, x2: x, y2: axis + 6, stroke: toneOf('quiet'), 'stroke-width': 2 }));
  }

  for (const m of v.marks || []) {
    const x = X(m.at);
    g.append(s('circle', { cx: x, cy: axis, r: 9, fill: toneOf(m.tone) }));
    if (m.label) {
      g.append(
        s('text', { x, y: axis - 20, 'text-anchor': 'middle', class: 'big', fill: toneOf(m.tone) }, m.label)
      );
    }
  }
  return g;
}

function drawPie(v) {
  const total = Math.max(1, Math.min(24, v.total | 0));
  const shaded = Math.max(0, Math.min(total, v.shaded | 0));
  const R = 85;
  const C = 100;
  const g = svgBox(200, 200);
  g.setAttribute('aria-label', `${shaded} of ${total} shaded`);
  for (let k = 0; k < total; k++) {
    // Start at twelve o'clock and go clockwise, which is how anybody cuts a
    // cake and how everybody reads one.
    const a0 = (k / total) * Math.PI * 2 - Math.PI / 2;
    const a1 = ((k + 1) / total) * Math.PI * 2 - Math.PI / 2;
    const x0 = C + R * Math.cos(a0);
    const y0 = C + R * Math.sin(a0);
    const x1 = C + R * Math.cos(a1);
    const y1 = C + R * Math.sin(a1);
    const big = a1 - a0 > Math.PI ? 1 : 0;
    g.append(
      s('path', {
        d: total === 1
          ? `M ${C - R} ${C} A ${R} ${R} 0 1 1 ${C + R} ${C} A ${R} ${R} 0 1 1 ${C - R} ${C} Z`
          : `M ${C} ${C} L ${x0} ${y0} A ${R} ${R} 0 ${big} 1 ${x1} ${y1} Z`,
        fill: k < shaded ? toneOf('subject') : 'none',
        stroke: toneOf('quiet'),
        'stroke-width': 2,
      })
    );
  }
  return g;
}

// Squared paper with arrows on it. The complex plane, a pair of vectors, an
// eigenvector and its image, the parallelogram of a determinant.
function drawPlane(v) {
  const span = Math.max(2, v.span || 5);
  const W = 420;
  const C = W / 2;
  const k = (W / 2 - 24) / span;
  const X = (x) => C + x * k;
  const Y = (y) => C - y * k; // y counts UP, as mathematics does and screens do not
  const g = svgBox(W, W);

  for (let i = -Math.floor(span); i <= Math.floor(span); i++) {
    const on0 = i === 0;
    g.append(s('line', { x1: X(i), y1: 0, x2: X(i), y2: W, stroke: toneOf('quiet'), 'stroke-width': on0 ? 2 : 1, opacity: on0 ? 0.9 : 0.3 }));
    g.append(s('line', { x1: 0, y1: Y(i), x2: W, y2: Y(i), stroke: toneOf('quiet'), 'stroke-width': on0 ? 2 : 1, opacity: on0 ? 0.9 : 0.3 }));
  }

  if ((v.fill || []).length >= 3) {
    g.append(
      s('polygon', {
        points: v.fill.map((d) => `${X(d.at[0])},${Y(d.at[1])}`).join(' '),
        fill: toneOf('key'),
        opacity: 0.18,
        stroke: toneOf('key'),
        'stroke-width': 2,
      })
    );
  }

  for (const a of v.arrows || []) {
    const [x0, y0] = a.from;
    const [x1, y1] = a.to;
    const dx = X(x1) - X(x0);
    const dy = Y(y1) - Y(y0);
    const len = Math.hypot(dx, dy) || 1;
    const head = Math.min(13, len * 0.35);
    const ux = dx / len;
    const uy = dy / len;
    // Stop the shaft short of the point so the head is a head and not a blob.
    g.append(
      s('line', {
        x1: X(x0), y1: Y(y0),
        x2: X(x1) - ux * head * 0.8, y2: Y(y1) - uy * head * 0.8,
        stroke: toneOf(a.tone), 'stroke-width': 3, 'stroke-linecap': 'round',
      })
    );
    g.append(
      s('polygon', {
        points: [
          `${X(x1)},${Y(y1)}`,
          `${X(x1) - ux * head + uy * head * 0.5},${Y(y1) - uy * head - ux * head * 0.5}`,
          `${X(x1) - ux * head - uy * head * 0.5},${Y(y1) - uy * head + ux * head * 0.5}`,
        ].join(' '),
        fill: toneOf(a.tone),
      })
    );
    if (a.label) {
      g.append(
        s('text', {
          x: X(x1) + ux * 16, y: Y(y1) + uy * 16 + 5,
          'text-anchor': ux < -0.3 ? 'end' : ux > 0.3 ? 'start' : 'middle',
          class: 'big', fill: toneOf(a.tone),
        }, a.label)
      );
    }
  }

  for (const d of v.dots || []) {
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 6, fill: toneOf(d.tone) }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 10, y: Y(d.at[1]) - 10 }, d.label));
  }
  return g;
}

function drawGraph(v) {
  const pts = v.pts || [];
  if (!pts.length) return svgBox(10, 10);
  const W = 480;
  const H = 320;
  const pad = 36;
  const xs = pts.map((p) => p[0]);
  // The curve decides the x range; the y range is clipped to something a
  // person can read. An exponential sampled over four doubling periods goes to
  // 16, and letting it set the scale would flatten everything else to the axis.
  const ys = pts.map((p) => p[1]).filter((y) => Number.isFinite(y));
  const x0 = Math.min(...xs);
  const x1 = Math.max(...xs);
  let y0 = Math.min(...ys, 0);
  let y1 = Math.max(...ys, 1);
  const extra = (y1 - y0) * 0.08 || 1;
  y0 -= extra;
  y1 += extra;
  const X = (x) => pad + ((x - x0) / (x1 - x0 || 1)) * (W - pad * 2);
  const Y = (y) => H - pad - ((y - y0) / (y1 - y0 || 1)) * (H - pad * 2);
  const g = svgBox(W, H);

  // Axes, drawn at zero if zero is on screen and at the edge if it is not.
  const ax = Math.min(Math.max(X(0), pad), W - pad);
  const ay = Math.min(Math.max(Y(0), pad), H - pad);
  g.append(s('line', { x1: pad, y1: ay, x2: W - pad, y2: ay, stroke: toneOf('quiet'), 'stroke-width': 1.5, opacity: 0.7 }));
  g.append(s('line', { x1: ax, y1: pad, x2: ax, y2: H - pad, stroke: toneOf('quiet'), 'stroke-width': 1.5, opacity: 0.7 }));
  if (v.xlabel) g.append(s('text', { x: W - pad, y: ay + 18, 'text-anchor': 'end' }, v.xlabel));
  if (v.ylabel) g.append(s('text', { x: ax + 6, y: pad - 8 }, v.ylabel));

  g.append(
    s('polyline', {
      points: pts.filter((p) => Number.isFinite(p[1])).map((p) => `${X(p[0])},${Y(p[1])}`).join(' '),
      fill: 'none',
      stroke: toneOf('subject'),
      'stroke-width': 3,
      'stroke-linejoin': 'round',
    })
  );

  for (const seg of v.segs || []) {
    g.append(
      s('line', {
        x1: X(seg.from[0]), y1: Y(seg.from[1]),
        x2: X(seg.to[0]), y2: Y(seg.to[1]),
        stroke: toneOf(seg.tone), 'stroke-width': 2.5, 'stroke-dasharray': '7 5',
      })
    );
  }

  for (const d of v.dots || []) {
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 6, fill: toneOf(d.tone) }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 9, y: Y(d.at[1]) - 9, fill: toneOf(d.tone) }, d.label));
  }
  return g;
}

function drawFigure(v) {
  if (!v) return null;
  const by = {
    dots: drawDots,
    bars: drawBars,
    line: drawLine,
    pie: drawPie,
    plane: drawPlane,
    graph: drawGraph,
  };
  const fn = by[v.kind];
  // An unknown kind means the server knows a figure this page does not. Draw
  // nothing rather than break the round — the question and its explanation are
  // still worth having, and a page that fell over would lose them too.
  if (!fn) return null;
  try {
    return h('figure', { class: 'fig' }, fn(v));
  } catch (e) {
    return null;
  }
}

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
  run = { track, at: 0, marks: [], lesson: DATA[track], attempt: 0, slug: DATA[track].slug };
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
    run = { track, at: 0, marks: [], lesson: l, attempt: 0, slug: l.slug };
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

function lessonView() {
  const l = run.lesson;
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
    const q =
      `/learn/day.json?day=${encodeURIComponent(DAY)}&attempt=${next}` +
      (slug ? `&topic=${encodeURIComponent(slug)}` : '');
    const r = await fetch(q);
    if (!r.ok) throw new Error(`server said ${r.status}`);
    const data = await r.json();
    if (!data[track] || !data[track].rounds || !data[track].rounds.length) throw new Error('empty lesson');
    run = { track, at: 0, marks: [], lesson: data[track], attempt: next, slug };
  } catch (e) {
    // Offline, or the fetch failed: replay what we already have rather than
    // leave a dead button. A fresh go at the same numbers still beats nothing.
    run = { track, at: 0, marks: [], lesson: run.lesson, attempt: run.attempt, slug };
  }
  draw();
  speakPrompt();
}

// Replay the lesson currently in hand -- the same numbers, including a
// practised attempt. The replay guarantee, as a deliberate choice.
function goAgain() {
  speech.hush();
  run = { track: run.track, at: 0, marks: [], lesson: run.lesson, attempt: run.attempt, slug: run.slug };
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
  const asked = new URLSearchParams(location.search).get('day');
  DAY = asked && /^\d{4}-\d{2}-\d{2}$/.test(asked) ? asked : localDay();
  try {
    // The kid lesson is served at the reader's own level, which the browser
    // remembers and the date respects; the grown-up lesson ignores it. A step
    // taken last session shows up here, on the next day's pick, quietly.
    const r = await fetch(`/learn/day.json?day=${encodeURIComponent(DAY)}&level=${kidLevel()}`);
    if (!r.ok) throw new Error(`server said ${r.status}`);
    DATA = await r.json();
    DAY = DATA.day || DAY;
  } catch (e) {
    fail(String(e && e.message ? e.message : e));
    return;
  }
  const want = location.hash.replace('#', '');
  if (want === 'kid' || want === 'grown') go(want);
  else if (want === 'explore-kid') explore = 'kid';
  else if (want === 'explore-grown') explore = 'grown';
  if (!run) draw();
})();
