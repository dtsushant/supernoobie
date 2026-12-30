// Draw every figure the server can produce, and check the SVG is real.
//
//     node scripts/check-figures.mjs            # against a running server
//     node scripts/check-figures.mjs 2026-12-16 400
//
// ## Why this exists
//
// A bad coordinate in an SVG does not throw, does not warn and does not draw.
// `cx="NaN"` is a circle that is simply not there, and the page around it looks
// completely normal — so the one failure mode that matters most here is also
// the one that is invisible from a terminal and nearly invisible in a browser.
//
// So: run `learn.js`'s own renderers over a year of real server output and
// insist that every number that reaches an attribute is finite and on the
// canvas. It is the Rust tests' habit applied to the half of the system that
// is not Rust.
//
// Deliberately NOT a `cargo test`. It needs node and a running server, and
// this repository's claim that `cargo test` is the whole toolchain is worth
// more than the convenience of one command.

import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const from = process.argv[2] || new Date().toISOString().slice(0, 10);
const days = Number(process.argv[3] || 60);
const base = process.env.BASE || 'http://127.0.0.1:8088';

// --- the smallest DOM that learn.js will accept ----------------------------

function node(tag, ns) {
  const e = {
    tag,
    ns,
    attrs: {},
    kids: [],
    className: '',
    classes: new Set(),
    dataset: {},
    style: { setProperty() {} },
    on: {},
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
    removeAttribute(k) {
      delete this.attrs[k];
    },
    // Added 2026-12-28 for the placing round, which asks each tick which
    // number it stands for. `null` for a missing attribute, exactly as a
    // browser answers, because `placeBench` sorts its tap targets from the
    // rest of the figure with `!== null` and a stub that said `undefined`
    // would hand it every circle on the line.
    getAttribute(k) {
      return k in this.attrs ? this.attrs[k] : null;
    },
    // Handlers are RECORDED, not discarded, so this script can drive an
    // interactive round the way a finger would. A counting round that cannot
    // be finished -- no tap targets, or a tap that does not count -- throws
    // nothing and logs nothing, which is the same kind of silent failure as a
    // NaN coordinate and belongs in the same net.
    addEventListener(type, fn) {
      (this.on[type] ||= []).push(fn);
    },
    fire(type, ev = {}) {
      for (const fn of this.on[type] || []) fn(ev);
    },
    append(...cs) {
      this.kids.push(...cs);
    },
    replaceChildren(...cs) {
      this.kids = cs;
    },
    querySelector() {
      return { focus() {}, textContent: '' };
    },
    querySelectorAll(sel) {
      const want = sel.trim();
      const out = [];
      const walk = (n) => {
        if (!n || !n.kids) return;
        if (n.tag === want) out.push(n);
        for (const k of n.kids) walk(k);
      };
      for (const k of this.kids) walk(k);
      return out;
    },
    focus() {},
    get classList() {
      const set = this.classes;
      return {
        add: (...c) => c.forEach((x) => set.add(x)),
        remove: (...c) => c.forEach((x) => set.delete(x)),
        contains: (c) => set.has(c),
      };
    },
  };
  return e;
}

const app = node('main');
const sandbox = {
  console,
  URLSearchParams,
  Math,
  Number,
  String,
  Date,
  JSON,
  Object,
  Array,
  Error,
  isFinite,
  parseInt,
  fetch: () => Promise.reject(new Error('not needed')),
  localStorage: {
    store: {},
    getItem(k) {
      return this.store[k] ?? null;
    },
    setItem(k, v) {
      this.store[k] = v;
    },
  },
  location: { search: '', hash: '', href: '' },
  window: { scrollTo() {} },
  // Immediate, on purpose: the counting round defers its "done" by 450ms so the
  // last dot has time to land. Here the deferral is not the thing being
  // checked, and waiting for it would only make the check slower and flakier.
  setTimeout: (fn) => fn(),
  document: {
    createElement: (t) => node(t),
    createElementNS: (ns, t) => node(t, ns),
    createTextNode: (t) => ({ text: String(t) }),
    getElementById: () => app,
  },
};
sandbox.globalThis = sandbox;
vm.createContext(sandbox);
// The renderers moved into `figure.js` when the front door started drawing the
// same pictures, so that is what this checks -- and `learn.js` is loaded after
// it, exactly as the browser loads them, so a renderer the page needs and the
// shared file no longer has fails here rather than on somebody's screen.
for (const f of ['web/static/figure.js', 'web/static/learn.js']) {
  vm.runInContext(readFileSync(f, 'utf8'), sandbox, { filename: f });
}

const drawFigure = sandbox.drawFigure;
if (typeof drawFigure !== 'function') {
  console.error('figure.js did not expose drawFigure — did the file move?');
  process.exit(2);
}

// The construction round (`build-xor`) carries no `visual`, so the figure sweep
// below skips it — but its workbench is a drawn, tappable surface where a wrong
// gate or a mis-fired "solved" is exactly as invisible as a NaN in an SVG. So
// this file checks it too, using learn.js's OWN bench logic. Rust (`build.rs`)
// proves the puzzle CAN be solved; this proves the page agrees about WHEN it
// is. These are the same functions the browser runs.
const { gateApply, buildInputRows, wiringSolves, buildBench, countBench, placeBench, fillBench, matchBench } =
  sandbox;

// --- walk every attribute of every element ---------------------------------

// An attribute that holds coordinates. `d`, `points` and the `x1..y2` family
// are the ones where a NaN hides without complaint.
const NUMERIC =
  /^(cx|cy|r|x|y|x1|y1|x2|y2|width|height|rx|ry|opacity|stroke-width|font-size)$/;

let problems = 0;
let drawn = 0;

function inspect(el, where) {
  if (!el || !el.attrs) return;
  for (const [k, v] of Object.entries(el.attrs)) {
    if (NUMERIC.test(k)) {
      const n = Number(v);
      if (!Number.isFinite(n)) {
        console.error(`  BAD  ${where} <${el.tag} ${k}="${v}">`);
        problems++;
      } else if (Math.abs(n) > 5000) {
        console.error(`  OFF  ${where} <${el.tag} ${k}="${v}"> is off the canvas`);
        problems++;
      }
    }
    // `style` carries the stagger (`--i`), added 2026-12-27 so figures arrive
    // in the order they are meant to be read. A NaN in there is a dot whose
    // animation-delay never resolves, which in some browsers is a dot that
    // never appears -- invisible in exactly the way this whole script exists
    // to catch.
    // `fill`, `stroke` and `transform` joined this net on 2026-12-28, when the
    // restyle started COMPUTING them: a tone is now drawn as
    // `color-mix(in srgb, var(--subject) 74%, #3b2a14)` and the curve's shadow
    // as `translate(0 2.5)`. A NaN anywhere in those is a declaration the
    // browser throws away in silence -- a shape with no fill at all, or a
    // shadow stacked exactly on the line it is meant to sit under. Both are
    // invisible in precisely the way this script exists to catch, and neither
    // would have been caught an hour ago.
    if (
      (k === 'points' || k === 'd' || k === 'style' || k === 'fill' || k === 'stroke' || k === 'transform') &&
      /NaN|Infinity|undefined/.test(v)
    ) {
      console.error(`  BAD  ${where} <${el.tag} ${k}> contains ${v.match(/NaN|Infinity|undefined/)[0]}`);
      problems++;
    }
    if (k === 'viewBox' && /NaN|Infinity/.test(v)) {
      console.error(`  BAD  ${where} viewBox="${v}"`);
      problems++;
    }
  }
  for (let i = 0; i < el.kids.length; i++) {
    const kid = el.kids[i];
    // A gleam must be the element IMMEDIATELY after its own circle. The
    // stylesheet reaches it with `circle.lit + ellipse.gleam` and with
    // `circle:not(.lit) + ellipse.gleam`, which is what lets a dot filled by a
    // finger gleam exactly like a dot filled by the page without the counting
    // bench knowing gleams exist. Slip anything between the two and every lit
    // dot quietly loses its gleam -- or, through the `:not`, every EMPTY dot
    // gains one, which is a figure that lies about how many are filled.
    // `figure.js` would not complain either way, and neither would the browser.
    if (kid.tag === 'ellipse' && (kid.attrs.class || '').includes('gleam')) {
      const before = el.kids[i - 1];
      if (!before || before.tag !== 'circle') {
        console.error(`  BAD  ${where} a gleam does not sit straight after a circle`);
        problems++;
      }
    }
    inspect(kid, where);
  }
}

function countLeaves(el, kinds) {
  if (!el || !el.tag) return;
  if (el.ns) kinds.add(el.tag);
  for (const kid of el.kids || []) countLeaves(kid, kinds);
}

// Exercise a counting round the way a finger will. A counting round has no
// buttons, so every way it can fail is silent: no tap targets at all, a tap
// that does not register, a double tap that counts twice, or a round that
// reports itself finished before anything was touched. None of those throw.
function verifyCount(round, where) {
  let found = 0;
  const flag = (m) => {
    console.error(`  BAD  ${where}: ${m}`);
    found++;
  };
  const want = round.tally | 0;

  let reported = null;
  let el;
  try {
    el = countBench(round, (won) => {
      reported = won;
    });
  } catch (e) {
    flag(`the counting bench threw: ${e.message}`);
    return found;
  }
  inspect(el, where);
  if (reported !== null) flag('the round reported itself finished before anything was touched');

  const spots = el.querySelectorAll('circle');
  if (spots.length !== want) {
    flag(`asks to count ${want} but offers ${spots.length} things to touch`);
    return found;
  }

  // Touching the same one twice must not count twice, or the round finishes
  // early and the count on screen is a lie.
  spots[0].fire('click');
  spots[0].fire('click');
  if (want > 1 && reported !== null) flag('one dot touched twice finished the round');

  for (const c of spots.slice(1)) c.fire('click');
  if (reported !== true) flag('touching every dot did not finish the round');

  countsChecked++;
  return found;
}

// Exercise a placing round the way a finger will. Every way it can fail is
// silent, and one of them is silent in a nastier way than anything the
// counting round can do: a target the number line thins away leaves a question
// whose answer cannot be touched at all. Rust refuses to ship one —
// `Visual::ticks` mirrors the renderer's thinning — but the whole
// point of that mirror is that it is a COPY of what `drawLine` does, and a
// copy can drift. This is the side that checks the real renderer, so the two
// cannot quietly disagree.
function verifyPlace(round, where) {
  let found = 0;
  const flag = (m) => {
    console.error(`  BAD  ${where}: ${m}`);
    found++;
  };
  const want = Number(round.place);

  let reported = null;
  let el;
  try {
    el = placeBench(round, (won) => {
      reported = won;
    });
  } catch (e) {
    flag(`the placing bench threw: ${e.message}`);
    return found;
  }
  inspect(el, where);
  if (reported !== null) flag('the round reported itself answered before anything was touched');

  const spots = el
    .querySelectorAll('circle')
    .filter((c) => c.attrs['data-at'] !== undefined);
  if (!spots.length) {
    flag('a placing round with nothing on the line to touch');
    return found;
  }
  // The mirror, checked against the thing it mirrors: the tick Rust promised
  // has to be one the renderer actually drew.
  const target = spots.find((c) => Math.abs(Number(c.attrs['data-at']) - want) < 1e-3);
  if (!target) {
    flag(`asks for ${want} but the line draws no tick there`);
    return found;
  }

  // A wrong tap must settle the round as wrong rather than do nothing, and a
  // right tap must settle it as right. A bench that silently ignored a tap
  // would look identical to one waiting patiently.
  const other = spots.find((c) => c !== target);
  if (other) {
    other.fire('click');
    if (reported !== false) flag('touching the wrong tick did not answer the round');
    // And once answered it stays answered: a second tap must not overwrite a
    // mistake with a win.
    target.fire('click');
    if (reported !== false) flag('a second tap changed the answer after the round was settled');
  }

  // Now a fresh one, answered correctly.
  let won = null;
  const fresh = placeBench(round, (w) => {
    won = w;
  });
  const right = fresh
    .querySelectorAll('circle')
    .filter((c) => c.attrs['data-at'] !== undefined)
    .find((c) => Math.abs(Number(c.attrs['data-at']) - want) < 1e-3);
  right.fire('click');
  if (won !== true) flag('touching the right tick did not win the round');

  placesChecked++;
  return found;
}

// Exercise a fill round the way a finger will. It has a right answer, so unlike
// the counting bench its ways of failing silently are the placing round's: a
// gap the tile has nowhere to land in, a wrong tile that answers nothing, a
// tap that keeps changing a settled answer. And one more of its own -- a figure
// with no gap at all, which is the fill version of a placing round whose tick
// was thinned away: the question looks complete and simply cannot be answered.
function verifyFill(round, where) {
  let found = 0;
  const flag = (m) => {
    console.error(`  BAD  ${where}: ${m}`);
    found++;
  };
  const fill = round.fill;

  let reported = null;
  let el;
  try {
    el = fillBench(round, (won) => {
      reported = won;
    });
  } catch (e) {
    flag(`the fill bench threw: ${e.message}`);
    return found;
  }
  inspect(el, where);
  if (reported !== null) flag('the round reported itself answered before anything was touched');

  // The gap has to be in the figure, or the tile has nowhere to land -- as
  // silent as a NaN. Found the same way the renderer tags it: by attribute.
  const gap = el.querySelectorAll('text').find((t) => t.attrs['data-gap'] !== undefined);
  if (!gap) {
    flag('a fill round with no gap in its figure to fill');
    return found;
  }

  // One tile per piece, or there is a piece with nothing to touch.
  const tiles = el.querySelectorAll('button');
  if (tiles.length !== fill.pieces.length) {
    flag(`offers ${fill.pieces.length} tiles but renders ${tiles.length} to touch`);
    return found;
  }

  // A wrong tile settles the round as wrong rather than doing nothing, and a
  // second tap must not overwrite the mistake with a win.
  const wrongIdx = fill.pieces.findIndex((_, i) => i !== fill.fits);
  if (wrongIdx >= 0) {
    tiles[wrongIdx].fire('click');
    if (reported !== false) flag('touching a wrong tile did not answer the round');
    tiles[fill.fits].fire('click');
    if (reported !== false) flag('a second tap changed the answer after the round was settled');
  }

  // A fresh bench, answered correctly.
  let won = null;
  const fresh = fillBench(round, (w) => {
    won = w;
  });
  fresh.querySelectorAll('button')[fill.fits].fire('click');
  if (won !== true) flag('touching the fitting tile did not win the round');

  fillsChecked++;
  return found;
}

// A matching round, driven the way two fingers would drive it.
//
// What is silent here and nowhere else: a matching round only ENDS when every
// row is joined. If one card cannot be reached, or a correct join is not
// recognised, the page does not throw and does not warn -- it simply never
// finishes, and the learner is left tapping at a table that will not close.
// That is the placing round's thinned-away tick all over again, so it goes in
// the same net.
function verifyMatch(round, where) {
  let found = 0;
  const flag = (m) => {
    console.error(`  BAD  ${where}: ${m}`);
    found++;
  };
  const m = round.pairs;

  // Every row's figure is a figure like any other, and gets the same sweep.
  for (const [k, row] of m.rows.entries()) {
    const fig = drawFigure(row.shows);
    if (!fig) {
      flag(`row ${k}: ${row.shows && row.shows.kind} drew nothing`);
      continue;
    }
    drawn++;
    inspect(fig, `${where} row#${k} ${row.shows.kind}`);
    countLeaves(fig, shapes);
  }

  // A fresh bench, and the cards as the page lays them out: pictures first,
  // then labels, which is the order `matchBench` appends them in.
  const open = (sink) => {
    const el = matchBench(round, sink);
    inspect(el, where);
    const all = el.querySelectorAll('button');
    return { el, pics: all.slice(0, m.rows.length), labs: all.slice(m.rows.length) };
  };

  let reported = null;
  let bench;
  try {
    bench = open((won) => {
      reported = won;
    });
  } catch (e) {
    flag(`the matching bench threw: ${e.message}`);
    return found;
  }
  if (bench.pics.length !== m.rows.length || bench.labs.length !== m.rows.length) {
    flag(
      `${m.rows.length} rows but ${bench.pics.length} pictures and ${bench.labs.length} ` +
        `labels to touch`
    );
    return found;
  }
  if (reported !== null) flag('the round reported itself answered before anything was touched');

  // A wrong join must not end the round, and must not take the two cards out
  // of play -- a child who mismatches two frames has to be able to try again.
  const badLabel = m.shown.findIndex((owner) => owner !== 0);
  if (badLabel >= 0) {
    bench.pics[0].fire('click');
    bench.labs[badLabel].fire('click');
    if (reported !== null) flag('a wrong join ended the round');
    // The right label for picture 0 is still reachable afterwards.
    const rightLabel = m.shown.indexOf(0);
    bench.pics[0].fire('click');
    bench.labs[rightLabel].fire('click');
    if (reported !== null) flag('the round ended before every row was joined');
  }

  // Joined correctly all the way through, on a clean bench: the round ends,
  // and it ends WON, because nothing was mismatched.
  let won = null;
  const clean = open((w) => {
    won = w;
  });
  for (let i = 0; i < m.rows.length; i++) {
    clean.pics[i].fire('click');
    clean.labs[m.shown.indexOf(i)].fire('click');
  }
  if (won === null) flag('joining every row correctly never finished the round');
  else if (won !== true) flag('a round joined with no mistakes was not reported as won');

  // And once more with a single mismatch on the way: it still finishes, and it
  // finishes NOT won. Both halves matter -- a round that cannot record a
  // mistake is a round that flatters, and one that cannot finish after a
  // mistake is a trap.
  if (m.rows.length >= 2 && badLabel >= 0) {
    let after = null;
    const slip = open((w) => {
      after = w;
    });
    slip.pics[0].fire('click');
    slip.labs[badLabel].fire('click');
    for (let i = 0; i < m.rows.length; i++) {
      slip.pics[i].fire('click');
      slip.labs[m.shown.indexOf(i)].fire('click');
    }
    if (after === null) flag('a round with one mismatch in it never finished');
    else if (after !== false) flag('a round with a mismatch in it was still reported as won');
  }

  matchesChecked++;
  return found;
}

// --- run -------------------------------------------------------------------

const shapes = new Set();
const seenKinds = new Map();
let rounds = 0;
let buildsChecked = 0;
let countsChecked = 0;
let placesChecked = 0;
// ---------------------------------------------------------------------------
// An aiming round, checked from the JSON the page actually receives.
//
// This recomputes the two promises rather than trusting them: `well_formed`
// asserts them in Rust and `the_lesson_agrees_with_the_engine` checks the
// formula against the engine, but neither of those reads the SHIPPED bytes.
// A serialisation slip -- a gap that loses a digit on the way out -- would
// pass both and arrive here as an uncrossable gap. So the sums are done again,
// here, on what was sent.
// ---------------------------------------------------------------------------
function verifyAim(round, where) {
  let problems = 0;
  const a = round.aim;
  const say = (m) => {
    console.log(`BAD ${where}: ${m}`);
    problems++;
  };
  for (const k of ['gap', 'speed', 'low', 'high', 'g']) {
    if (typeof a[k] !== 'number' || !Number.isFinite(a[k])) {
      say(`aim.${k} is ${a[k]}`);
      return problems;
    }
  }
  if (a.gap <= 0 || a.speed <= 0) say(`a gap of ${a.gap} at a push of ${a.speed}`);
  const reach = (d) => (a.speed * a.speed * Math.sin((2 * d * Math.PI) / 180)) / a.g;
  // The puffed throw, worked out here as well -- a third opinion on the one
  // formula in this project that lives in two places.
  const puffed = (d) => {
    const t = (d * Math.PI) / 180;
    const up = a.speed * Math.sin(t);
    const across = a.speed * Math.cos(t);
    const p = a.puff || 0;
    return (across * (up + p + Math.sqrt(p * p + up * up))) / a.g;
  };
  const fly = a.puff > 0 ? puffed : reach;

  let best = -Infinity;
  let bestAt = 0;
  for (let d = a.low; d <= a.high; d += 0.5) {
    if (fly(d) > best) {
      best = fly(d);
      bestAt = d;
    }
  }
  // ONE: something in range gets across.
  if (!(best > a.gap)) {
    say(
      `asks for ${a.gap.toFixed(2)} m but the best angle in range (${bestAt}\u00b0) ` +
        `reaches only ${best.toFixed(2)} m, so nobody gets across`,
    );
  }
  // TWO: something in range does not. On a fart round BOTH ends must fail, so
  // what wins is a band in the middle rather than a knob shoved to its stop.
  if (fly(a.low) > a.gap) {
    say(`the shallowest angle allowed (${a.low}\u00b0) already clears it, so it needs no aiming`);
  }
  if (a.puff > 0) {
    if (fly(a.high) > a.gap) {
      say(`the steepest angle allowed (${a.high}\u00b0) also clears it`);
    }
    // THREE: the fart has to be NEEDED, or it is decoration.
    let bestPlain = -Infinity;
    for (let d = a.low; d <= a.high; d += 0.5) bestPlain = Math.max(bestPlain, reach(d));
    if (bestPlain > a.gap) {
      say(
        `aiming alone reaches ${bestPlain.toFixed(2)} m against a ${a.gap.toFixed(2)} m gap, ` +
          `so the fart is decoration`,
      );
    }
    // FOUR: and the whole discovery -- with a fart, flatter beats 45.
    if (bestAt >= 44) {
      say(`with the fart the best angle is ${bestAt}\u00b0, so there is nothing to find`);
    }
  }
  // And the choices really are absent -- an aiming round is crossed, not picked.
  if (round.choices && round.choices.length) {
    say(`an aiming round arrived carrying ${round.choices.length} choices`);
  }
  aimsChecked++;
  return problems;
}

let aimsChecked = 0;
let fillsChecked = 0;
let matchesChecked = 0;
let playSettings = 0;

// Exercise a construction round the way the browser will. Returns how many
// problems it found (added to the running total, same as `inspect`).
function verifyBuild(round, where) {
  const build = round.build;
  let found = 0;
  const flag = (m) => {
    console.error(`  BAD  ${where}: ${m}`);
    found++;
  };
  const T = true;
  const F = false;
  const eq = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);

  // The four gates mean what they are called, checked against hand-written
  // truth tables exactly as build.rs does, so the two sides cannot drift.
  const row = (p) => buildInputRows(2).map((r) => gateApply(p, r[0], p === 'not' ? undefined : r[1]));
  if (!eq(row('and'), [F, F, F, T])) flag('AND is not AND');
  if (!eq(row('or'), [F, T, T, T])) flag('OR is not OR');
  if (!eq(row('xor'), [F, T, T, F])) flag('XOR is not XOR');
  if (!eq(buildInputRows(2).map((r) => gateApply('not', r[0], r[1])), [T, T, F, F])) flag('NOT is not NOT');

  // An empty bench must never read as solved, or a child "wins" having built
  // nothing.
  if (wiringSolves(build, [])) flag('an empty bench counts as solved');

  // For the XOR target, the classic smallest wiring must solve and a partial
  // one must not — so "solved" fires exactly when the circuit is really XOR.
  if (eq(build.target, [F, T, T, F])) {
    const solution = [
      { part: 'and', a: 'a', b: 'b' },
      { part: 'or', a: 'a', b: 'b' },
      { part: 'not', a: 'g0', b: 'g0' },
      { part: 'and', a: 'g1', b: 'g2' },
    ];
    if (!wiringSolves(build, solution)) flag('the known XOR wiring is not recognised as solved');
    if (wiringSolves(build, solution.slice(0, 2))) flag('a half-built circuit counts as solved');
  }

  // The bench renders without throwing and puts no NaN in the DOM, and does not
  // report itself solved before anything is placed.
  try {
    let reported = null;
    const el = buildBench(round, (won) => {
      reported = won;
    });
    inspect(el, where);
    if (reported !== null) flag('the bench reported solved before anything was placed');
  } catch (e) {
    flag('buildBench threw: ' + e.message);
  }

  buildsChecked++;
  return found;
}

// How many attempts ("practise more") to sweep per day. Attempt 0 is the day
// as served; 1 and 2 are re-rolls of the same lessons with fresh numbers.
//
// A re-roll draws brand-new figures the checker has otherwise never seen, so
// without this it would go half blind to the whole "practise more" feature --
// exactly the quiet blindness the level sweep above was added to cure. Kept
// small (three) because the renderers are shared across attempts, so a handful
// of re-rolls over months of days exercises every path many times over. Raise
// it with the env var if a figure is ever suspected of breaking only on a later
// attempt.
const attempts = Number(process.env.ATTEMPTS || 3);

for (let i = 0; i < days; i++) {
  const d = new Date(from);
  d.setDate(d.getDate() + i);
  const day = d.toISOString().slice(0, 10);
  for (let attempt = 0; attempt < attempts; attempt++) {
    // Every level, not just the default.
    //
    // The kid track gained levels on 2026-12-17 and `day.json` serves level 1
    // unless asked otherwise -- so a sweep of days alone stopped seeing two
    // thirds of the lessons, and promptly reported that nothing draws a pie.
    // Nothing had broken; the checker had just gone half blind, which is the
    // most dangerous thing a checker can do quietly.
    //
    // The grown lesson does not vary with the level, so it is inspected once
    // per (day, attempt) -- but it DOES vary with the attempt, so it is fetched
    // afresh for each one rather than only at attempt 0.
    const seen = [];
    for (const level of [1, 2, 3]) {
      const res = await fetch(`${base}/learn/day.json?day=${day}&level=${level}&attempt=${attempt}`);
      if (!res.ok) {
        console.error(`server said ${res.status} for ${day} level ${level} attempt ${attempt}`);
        process.exit(2);
      }
      const data = await res.json();
      seen.push(['kid', level, data.kid]);
      if (level === 1) seen.push(['grown', level, data.grown]);

      // The runs are a NEW surface over the same figures: `lessons::run`
      // borrows rounds from all over the shelf and serves them as one lesson,
      // so a child meets these pictures in combinations no single lesson ever
      // produced. The figures themselves are the lessons' own and are already
      // swept above -- but the run picks a different handful every day and at
      // every level, so a figure that only breaks in some arrangement, or one
      // the level filter hides from the day sweep, shows up here and nowhere
      // else. Swept on the first attempt only; the run changes with the
      // attempt, and the day loop already gives plenty of them.
      if (attempt === 0) {
        for (const topic of ['mixed', 'mixed-count', 'mixed-place', 'mixed-fill', 'mixed-match']) {
          const got = await fetch(
            `${base}/learn/day.json?day=${day}&level=${level}&topic=${encodeURIComponent(topic)}`
          );
          if (!got.ok) {
            console.error(`server said ${got.status} for ${topic} on ${day} level ${level}`);
            process.exit(2);
          }
          const run = (await got.json()).kid;
          // A run that fell back to the day's lesson is not a run; that is the
          // server saying this kind has nothing for children, which is a fact
          // about the shelf and not a broken figure.
          if (run && run.slug === topic) seen.push([`run:${topic}`, level, run]);
        }
      }

      // The "explore by topic" menu is a NEW figure surface: each tile carries
      // a lesson's first picture, drawn by the same renderers but reached by a
      // different path. A NaN there is exactly as invisible as one in a round,
      // so it gets the same sweep. The kid menu follows the level; the grown
      // menu does not, so it is inspected once (at level 1).
      //
      // `kidShelf` is the same surface again, as the FRONT DOOR draws it: the
      // whole shelf, every level, on the first page somebody sees. It is swept
      // once (at level 1) because it does not vary with the level -- that is
      // rather the point of it.
      const icons = [...(data.kidMenu || [])];
      if (level === 1) icons.push(...(data.grownMenu || []), ...(data.kidShelf || []));
      for (const t of icons) {
        if (!t.icon) continue;
        const kind = t.icon.kind;
        seenKinds.set(kind, (seenKinds.get(kind) || 0) + 1);
        const fig = drawFigure(t.icon);
        if (!fig) {
          console.error(`  NONE ${day}/a${attempt} menu:${t.slug}: ${kind} drew nothing`);
          problems++;
          continue;
        }
        drawn++;
        inspect(fig, `${day}/a${attempt} menu:${t.slug} ${kind}`);
        countLeaves(fig, shapes);
      }
    }
    for (const [track, level, lesson] of seen) {
      const where = `${day}/a${attempt} ${track}/L${level}`;
      // The play, added 2026-12-28. Every setting of the handle carries its
      // own finished figure, and the page draws whichever one the hand lands
      // on — so a NaN in the ninth setting of a ten-frame is a
      // picture that vanishes the ninth time a child presses `+`, and nothing
      // else here would ever look at it. They are figures like any other and
      // belong in the same net.
      if (lesson.play && Array.isArray(lesson.play.steps)) {
        for (const [k, st] of lesson.play.steps.entries()) {
          const pfig = drawFigure(st.visual);
          if (!pfig) {
            console.error(`  NONE ${where} play#${k}: ${st.visual && st.visual.kind} drew nothing`);
            problems++;
            continue;
          }
          drawn++;
          playSettings++;
          inspect(pfig, `${where} play#${k} ${st.visual.kind}`);
          countLeaves(pfig, shapes);
        }
      }
      for (const [n, round] of lesson.rounds.entries()) {
        rounds++;
        if (round.build) {
          problems += verifyBuild(round, `${where}#${n} build`);
          continue;
        }
        if (round.place !== null && round.place !== undefined) {
          problems += verifyPlace(round, `${where}#${n} place`);
          // Falls through: a placing round still has a figure, and that figure
          // gets the same sweep as any other.
        }
        if (round.tally) {
          problems += verifyCount(round, `${where}#${n} count`);
          // Falls through on purpose: a counting round still has a figure, and
          // that figure gets the same NaN sweep as any other.
        }
        if (round.aim) {
          problems += verifyAim(round, `${where}#${n} aim`);
          continue;
        }
        if (round.pairs) {
          problems += verifyMatch(round, `${where}#${n} match`);
          // No fall-through: a matching round has no `visual` of its own, and
          // its rows' figures are swept inside the verifier.
          continue;
        }
        if (round.fill) {
          problems += verifyFill(round, `${where}#${n} fill`);
          // Falls through: a fill round's figure gets the same sweep as any
          // other, and the gap it draws is a figure element like the rest.
        }
        if (!round.visual) continue;
        const kind = round.visual.kind;
        seenKinds.set(kind, (seenKinds.get(kind) || 0) + 1);
        const fig = drawFigure(round.visual);
        if (!fig) {
          console.error(`  NONE ${where}#${n}: ${kind} drew nothing`);
          problems++;
          continue;
        }
        drawn++;
        inspect(fig, `${where}#${n} ${kind}`);
        countLeaves(fig, shapes);
      }
    }
  }
}

// Rare round shapes are rare in the ROTATION, so a short window can miss them
// entirely and report a clean run that proved nothing about them. Fetch them
// by name as well, so the workbench and the number line are driven on every
// run regardless of which days were swept.
//
// Learned twice. The construction round needed this from the start. The
// placing round was added on 2026-12-28 and its two sabotage tests both came
// back clean — not because the checks were right, but because a
// three-day window contained no placing round at all. A verifier that is
// never reached is indistinguishable from a verifier that works.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=number-track`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.kid.rounds || []).find((r) => r.place !== null && r.place !== undefined);
    if (round) problems += verifyPlace(round, 'number-track (by name)');
    else {
      console.error('  BAD  number-track carries no placing round');
      problems++;
    }
    // The fill round, added 2026-12-28. Fetched by name for the same reason as
    // the placing round above was: a fill round is rare in the rotation, and a
    // short window could sweep clean having driven its gesture not once. A
    // verifier that is never reached is indistinguishable from one that works.
    const filled = (data.kid.rounds || []).find((r) => r.fill);
    if (filled) problems += verifyFill(filled, 'number-track fill (by name)');
    else {
      console.error('  BAD  number-track carries no fill round');
      problems++;
    }
  } else {
    console.error('  BAD  number-track could not be fetched');
    problems++;
  }
}

// The matching round, added 2026-12-28, lives in `subitise`. Fetched by name
// for the third time for the same reason — and this one is the clearest
// case yet, because a matching round appears in exactly ONE lesson out of the
// whole pool. A sixty-day sweep that happened to miss `subitise` would print
// "matching rounds checked: 0" among its green numbers and nobody would read
// that line.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=subitise`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.kid.rounds || []).find((r) => r.pairs);
    if (round) problems += verifyMatch(round, 'subitise match (by name)');
    else {
      console.error('  BAD  subitise carries no matching round');
      problems++;
    }
  } else {
    console.error('  BAD  subitise could not be fetched');
    problems++;
  }
}

// The vessel INSIDE a matching round, in `match-the-jugs` (added 2026-12-30).
// Named for the reason every rare shape is: the combination is new -- the
// eighth figure kind drawn in a matching row, in a column a third of the usual
// width -- and a short window could sweep clean having driven it not once. The
// subitise and symmetry blocks above prove dots and polygons survive a matching
// row; this is the only place a jug does.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=match-the-jugs`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.kid.rounds || []).find(
      (r) => r.pairs && r.pairs.rows.some((row) => row.shows && row.shows.kind === 'vessel')
    );
    if (round) problems += verifyMatch(round, 'match-the-jugs match (by name)');
    else {
      console.error('  BAD  match-the-jugs carries no matching round of jugs');
      problems++;
    }
  } else {
    console.error('  BAD  match-the-jugs could not be fetched');
    problems++;
  }
}

// The vessel's placing round, in `measuring`. By name for the reason the other
// three are: it is the only round on the site that asks somebody to touch a
// mark on a jug, and a short sweep that missed `measuring` would report a
// clean run having never drawn the eighth figure kind at all.
//
// This one matters more than most, because the vessel's marks are THINNED by
// the same arithmetic the number line uses, mirrored in Rust by `ticks()`. If
// those two ever disagree the jug still draws, still looks right, and the one
// mark the question needs is simply not on it.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=measuring`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.kid.rounds || []).find(
      (r) => r.place !== null && r.place !== undefined && r.visual && r.visual.kind === 'vessel'
    );
    if (round) problems += verifyPlace(round, 'measuring vessel (by name)');
    else {
      console.error('  BAD  measuring carries no vessel placing round');
      problems++;
    }
  } else {
    console.error('  BAD  measuring could not be fetched');
    problems++;
  }
}

// The aiming round, added 2026-12-29, lives in `adding-vectors`. Named here
// for the reason the vessel taught on 28 Dec: a short window drew none at all,
// so the first sabotage of it came back clean and proved exactly nothing. The
// lesson that holds the newest thing gets fetched by name, always.
//
// This also guards the ORDER. The round you DO has to be the first one in the
// lesson -- "play before questions", settled 2026-12-27 -- and nothing else
// anywhere would notice if a later edit quietly pushed it to the end.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=adding-vectors`);
  if (res.ok) {
    const data = await res.json();
    const rounds = (data.grown.rounds || []).filter((r) => r.aim);
    if (rounds.length) {
      for (const r of rounds) problems += verifyAim(r, 'adding-vectors aim (by name)');
    } else {
      console.error('  BAD  adding-vectors carries no aiming round');
      problems++;
    }
    if (!data.grown.rounds[0] || !data.grown.rounds[0].aim) {
      console.error('  BAD  adding-vectors no longer OPENS with the round you do');
      problems++;
    }
  } else {
    console.error('  BAD  adding-vectors could not be fetched');
    problems++;
  }
}

// And the grown track's matching round, in `symmetry`. Named separately rather
// than trusted to the sweep for the same reason, and because it is the one
// matching round whose rows are SHAPES rather than dots — a kind with
// corners, an inside and a scale of its own, drawn in a column a third of the
// usual width. If any figure kind is going to come out wrong in a matching
// row, it is this one.
{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=symmetry`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.grown.rounds || []).find((r) => r.pairs);
    if (round) problems += verifyMatch(round, 'symmetry match (by name)');
    else {
      console.error('  BAD  symmetry carries no matching round');
      problems++;
    }
  } else {
    console.error('  BAD  symmetry could not be fetched');
    problems++;
  }
}

{
  const res = await fetch(`${base}/learn/day.json?day=${from}&topic=build-xor`);
  if (res.ok) {
    const data = await res.json();
    const round = (data.grown.rounds || []).find((r) => r.build);
    if (round) problems += verifyBuild(round, 'build-xor (by name)');
    else {
      console.error('  GAP  build-xor served no construction round');
      problems++;
    }
  }
}

console.log(`\n${days} days · ${attempts} attempt(s) each · ${rounds} rounds · ${drawn} figures drawn`);
console.log(`construction rounds checked : ${buildsChecked}`);
console.log(`counting rounds checked     : ${countsChecked}`);
console.log(`placing rounds checked      : ${placesChecked}`);
console.log(`aiming rounds checked       : ${aimsChecked}`);
console.log(`fill rounds checked         : ${fillsChecked}`);
console.log(`matching rounds checked     : ${matchesChecked}`);
console.log(`play settings drawn         : ${playSettings}`);
console.log('figure kinds :', [...seenKinds.entries()].map(([k, v]) => `${k}×${v}`).join('  '));
console.log('svg elements :', [...shapes].sort().join(' '));

// Every renderer must have been exercised, or the run proves less than it looks.
for (const want of ['dots', 'bars', 'line', 'pie', 'plane', 'graph', 'shape', 'vessel']) {
  if (!seenKinds.has(want)) {
    console.error(`  GAP  no lesson in this window produced a '${want}' figure`);
    problems++;
  }
}

if (problems) {
  console.error(`\n${problems} problem(s).`);
  process.exit(1);
}
console.log('\nall figures are finite and on the canvas.');
