// Check the construction round — the workbench for `build-xor`.
//
//     node scripts/check-build.mjs            # against a running server
//     node scripts/check-build.mjs 2026-12-22
//
// ## Why this exists, and why it is not check-figures
//
// A construction round carries no `visual`, so check-figures.mjs never touches
// it — its whole sweep is over `round.visual`. But the workbench is exactly the
// kind of thing that can be silently wrong: a gate evaluated the wrong way, a
// wire read from the wrong place, a "solved" test that fires early or never.
// None of that throws; it just teaches a child the wrong thing quietly, which
// is the failure this whole site is built to avoid.
//
// So this loads learn.js's OWN bench logic — the same functions the browser
// runs — and checks three things no amount of staring at the code proves:
//
//   1. the four gates mean what they are called;
//   2. the classic four-gate wiring really does produce XOR, and an empty or
//      wrong bench does not (so "solved" cannot fire by accident or refuse to);
//   3. the bench renders for the real server round without throwing, and puts
//      no NaN into the DOM.
//
// It is the Rust `build.rs` tests' habit applied to the half of the guarantee
// that lives in the browser. Rust proves the puzzle CAN be solved; this proves
// the page agrees about WHEN it is.

import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const day = process.argv[2] || new Date().toISOString().slice(0, 10);
const base = process.env.BASE || 'http://127.0.0.1:8088';

// --- the smallest DOM learn.js will load against (as in check-figures) ------

function node(tag, ns) {
  return {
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
      this.kids.push(...cs.filter((c) => c !== null && c !== undefined && c !== false));
    },
    replaceChildren(...cs) {
      this.kids = cs.filter((c) => c !== null && c !== undefined && c !== false);
    },
    querySelector() {
      return { focus() {} };
    },
    focus() {},
    get classList() {
      return { add: () => {}, remove: () => {} };
    },
  };
}

const app = node('main');
const sandbox = {
  console,
  URLSearchParams,
  Math,
  Number,
  String,
  Object,
  Array,
  Error,
  isFinite,
  parseInt,
  fetch: () => Promise.reject(new Error('not needed')),
  localStorage: { store: {}, getItem: (k) => sandbox.localStorage.store[k] ?? null, setItem(k, v) { this.store[k] = v; } },
  location: { search: '', hash: '', href: '' },
  window: { scrollTo() {} },
  document: {
    body: {},
    createElement: (t) => node(t),
    createElementNS: (ns, t) => node(t, ns),
    createTextNode: (t) => ({ text: String(t) }),
    getElementById: () => app,
  },
};
sandbox.globalThis = sandbox;
vm.createContext(sandbox);
for (const f of ['web/static/figure.js', 'web/static/learn.js']) {
  vm.runInContext(readFileSync(f, 'utf8'), sandbox, { filename: f });
}

const {
  gateApply,
  buildInputRows,
  wiringOutputs,
  wiringSolves,
  buildBench,
} = sandbox;

let problems = 0;
const bad = (m) => {
  console.error('  BAD  ' + m);
  problems++;
};

// --- 1. the gates mean what they are called --------------------------------

// Checked against hand-written truth tables, exactly as build.rs does, so the
// two sides of the construction cannot drift apart.
const T = true;
const F = false;
const gateRow = (part) => buildInputRows(2).map((r) => gateApply(part, r[0], part === 'not' ? undefined : r[1]));
const eq = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
if (!eq(gateRow('and'), [F, F, F, T])) bad('AND is not AND: ' + gateRow('and'));
if (!eq(gateRow('or'), [F, T, T, T])) bad('OR is not OR: ' + gateRow('or'));
if (!eq(gateRow('xor'), [F, T, T, F])) bad('XOR is not XOR: ' + gateRow('xor'));
// NOT follows its first input and ignores the second.
if (!eq(buildInputRows(2).map((r) => gateApply('not', r[0], r[1])), [T, T, F, F])) bad('NOT is not NOT');

// --- 2. fetch the real round and check the solve condition ------------------

let round;
try {
  const res = await fetch(`${base}/learn/day.json?day=${day}&topic=build-xor`);
  if (!res.ok) throw new Error(`server said ${res.status}`);
  const data = await res.json();
  round = (data.grown.rounds || []).find((r) => r.build);
  if (!round) throw new Error('build-xor served no construction round');
} catch (e) {
  console.error(`could not fetch the build-xor round: ${e.message}`);
  console.error('is the server running the current build?  cargo build -p web && ./target/debug/web');
  process.exit(2);
}

const build = round.build;
if (!eq(build.target, [F, T, T, F])) bad('the build target is not XOR: ' + build.target);

// The classic smallest wiring, exactly as `build.rs the_smallest_xor` prints:
//   g0 = a and b ; g1 = a or b ; g2 = not g0 ; g3 = g1 and g2  (output)
const solution = [
  { part: 'and', a: 'a', b: 'b' },
  { part: 'or', a: 'a', b: 'b' },
  { part: 'not', a: 'g0', b: 'g0' },
  { part: 'and', a: 'g1', b: 'g2' },
];
if (!eq(wiringOutputs(build, solution), build.target)) {
  bad('the known XOR wiring does not produce the target: ' + wiringOutputs(build, solution));
}
if (!wiringSolves(build, solution)) bad('wiringSolves rejected the correct wiring');

// Must NOT fire on an empty bench, a half-built circuit, or a plain OR — else a
// child "solves" it without building XOR, which teaches the wrong thing.
if (wiringSolves(build, [])) bad('an empty bench counts as solved');
if (wiringSolves(build, solution.slice(0, 2))) bad('a half-built circuit counts as solved');
if (wiringSolves(build, [{ part: 'or', a: 'a', b: 'b' }])) bad('a single OR counts as solving XOR');

// --- 3. the bench renders without throwing and puts no NaN in the DOM -------

const NUM = /^(cx|cy|r|x|y|x1|y1|x2|y2|width|height|rx|ry)$/;
function inspect(el) {
  if (!el || !el.attrs) return;
  for (const [k, v] of Object.entries(el.attrs)) {
    if (NUM.test(k) && !Number.isFinite(Number(v))) bad(`<${el.tag} ${k}="${v}"> in the bench`);
  }
  for (const kid of el.kids || []) inspect(kid);
}
try {
  let solvedWith = null;
  const el = buildBench(round, (won) => {
    solvedWith = won;
  });
  inspect(el);
  if (solvedWith !== null) bad('the bench reported solved before anything was placed');
} catch (e) {
  bad('buildBench threw: ' + e.message);
}

// --- verdict ----------------------------------------------------------------

if (problems) {
  console.error(`\n${problems} problem(s) in the workbench.`);
  process.exit(1);
}
console.log('workbench: gates correct, XOR wiring solves, empty/partial do not, bench renders clean.');
