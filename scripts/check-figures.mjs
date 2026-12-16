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
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
    addEventListener() {},
    append(...cs) {
      this.kids.push(...cs);
    },
    replaceChildren(...cs) {
      this.kids = cs;
    },
    querySelector() {
      return { focus() {} };
    },
    focus() {},
    get classList() {
      return { add: () => {} };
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
  document: {
    createElement: (t) => node(t),
    createElementNS: (ns, t) => node(t, ns),
    createTextNode: (t) => ({ text: String(t) }),
    getElementById: () => app,
  },
};
sandbox.globalThis = sandbox;
vm.createContext(sandbox);
vm.runInContext(readFileSync('web/static/learn.js', 'utf8'), sandbox, {
  filename: 'learn.js',
});

const drawFigure = sandbox.drawFigure;
if (typeof drawFigure !== 'function') {
  console.error('learn.js did not expose drawFigure — did the file move?');
  process.exit(2);
}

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
    if ((k === 'points' || k === 'd') && /NaN|Infinity|undefined/.test(v)) {
      console.error(`  BAD  ${where} <${el.tag} ${k}> contains ${v.match(/NaN|Infinity|undefined/)[0]}`);
      problems++;
    }
    if (k === 'viewBox' && /NaN|Infinity/.test(v)) {
      console.error(`  BAD  ${where} viewBox="${v}"`);
      problems++;
    }
  }
  for (const kid of el.kids) inspect(kid, where);
}

function countLeaves(el, kinds) {
  if (!el || !el.tag) return;
  if (el.ns) kinds.add(el.tag);
  for (const kid of el.kids || []) countLeaves(kid, kinds);
}

// --- run -------------------------------------------------------------------

const shapes = new Set();
const seenKinds = new Map();
let rounds = 0;

for (let i = 0; i < days; i++) {
  const d = new Date(from);
  d.setDate(d.getDate() + i);
  const day = d.toISOString().slice(0, 10);
  const res = await fetch(`${base}/learn/day.json?day=${day}`);
  if (!res.ok) {
    console.error(`server said ${res.status} for ${day}`);
    process.exit(2);
  }
  const data = await res.json();
  for (const track of ['kid', 'grown']) {
    for (const [n, round] of data[track].rounds.entries()) {
      rounds++;
      if (!round.visual) continue;
      const kind = round.visual.kind;
      seenKinds.set(kind, (seenKinds.get(kind) || 0) + 1);
      const fig = drawFigure(round.visual);
      if (!fig) {
        console.error(`  NONE ${day} ${track}#${n}: ${kind} drew nothing`);
        problems++;
        continue;
      }
      drawn++;
      inspect(fig, `${day} ${track}#${n} ${kind}`);
      countLeaves(fig, shapes);
    }
  }
}

console.log(`\n${days} days · ${rounds} rounds · ${drawn} figures drawn`);
console.log('figure kinds :', [...seenKinds.entries()].map(([k, v]) => `${k}×${v}`).join('  '));
console.log('svg elements :', [...shapes].sort().join(' '));

// Every renderer must have been exercised, or the run proves less than it looks.
for (const want of ['dots', 'bars', 'line', 'pie', 'plane', 'graph']) {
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
