// ===========================================================================
// check-wasm.mjs -- the browser's engine and the server's engine are one
// engine.
//
// `web/static/engine.wasm` is BUILT, not written:
//
//     cargo build -p wasm --target wasm32-unknown-unknown --release
//     cp target/wasm32-unknown-unknown/release/wasm.wasm web/static/engine.wasm
//
// and it is committed so the server image needs no wasm toolchain. Which means
// it can go stale: change `physics` and forget this step, and the page keeps
// flying last week's gravity through this week's walls. Both halves would look
// completely fine on their own.
//
// So: build the same corridor on both sides and refuse to let them differ.
// Run it against a server built from the SAME checkout -- a running server is
// the thing this script trusts, and an old one proves nothing.
// ===========================================================================
import { readFileSync } from 'node:fs';

const base = process.env.BASE || 'http://127.0.0.1:8088';
const bytes = readFileSync(new URL('../web/static/engine.wasm', import.meta.url));

const mod = await WebAssembly.compile(bytes);
if (WebAssembly.Module.imports(mod).length) {
  console.error('BAD engine.wasm asks the browser for something; it is meant to need nothing');
  process.exit(1);
}
const E = (await WebAssembly.instantiate(mod)).exports;

let bad = 0;
const near = (a, b, tol, what) => {
  if (!(Math.abs(a - b) <= tol)) {
    console.error(`BAD ${what}: wasm says ${a}, the server says ${b}`);
    bad += 1;
  }
};

// ---- the corridor ---------------------------------------------------------
let walls = 0;
for (const seed of [0, 1, 2, 7, 41, 999, 12345]) {
  const level = await (await fetch(`${base}/flap/level.json?seed=${seed}&walls=30`)).json();
  if (!level.flyable) {
    console.error(`BAD seed ${seed} was served as a corridor nobody can fly`);
    bad += 1;
  }
  E.flap_level(seed, level.walls.length);
  near(E.flap_walls(), level.walls.length, 0, `seed ${seed} wall count`);
  near(E.flap_push(), level.push, 1e-9, `seed ${seed} push`);
  // The numbers the page draws with. A wall was once 1.1 wide on screen and a
  // thin line in the rule, so you could clip one and live.
  near(E.flap_thick(), level.thick, 1e-9, `seed ${seed} wall depth`);
  near(E.flap_half_h(), level.halfH, 1e-9, `seed ${seed} flier half-height`);
  level.walls.forEach((w, i) => {
    near(E.flap_wall_at(i), w.at, 1e-3, `seed ${seed} wall ${i} position`);
    near(E.flap_wall_low(i), w.low, 1e-3, `seed ${seed} wall ${i} hole bottom`);
    near(E.flap_wall_high(i), w.high, 1e-3, `seed ${seed} wall ${i} hole top`);
    walls += 1;
  });
}

// ---- the flight -----------------------------------------------------------
// The same throw the aiming lesson is solved with, flown in the browser's
// copy and checked against the server's. This is what catches a change to
// `Hop` or `Fall` that never reached the committed wasm.
let samples = 0;
for (const [angle, speed] of [
  [45, 9],
  [30, 12],
  [70, 7],
]) {
  const t = (angle * Math.PI) / 180;
  const shot = await (await fetch(`${base}/play/hop.json?angle=${angle}&speed=${speed}&gap=4`)).json();
  E.flap_start(0, 0, speed * Math.cos(t), speed * Math.sin(t), 9.81, 0);
  for (const [x, y] of shot.path) {
    // Walk the server's own path and ask the wasm where it would have been.
    const when = x / (speed * Math.cos(t));
    near(E.flap_y(when), y, 2e-3, `${angle}deg at x=${x.toFixed(2)}`);
    samples += 1;
  }
}

// ---- and the impulse ------------------------------------------------------
E.flap_start(0, 0, 4, 0, 9.81, 0);
const alone = E.flap_rise(0.4);
E.flap_puff(0.2, 3);
E.flap_puff(0.2, 3);
near(E.flap_rise(0.4) - alone, 6, 1e-9, 'two farts of 3 adding up');

console.log(`walls compared        : ${walls}`);
console.log(`flight points compared: ${samples}`);
if (bad) {
  console.error(`\n${bad} disagreement(s). engine.wasm is stale -- rebuild and copy it.`);
  process.exit(1);
}
console.log('the browser and the server are flying the same physics.');
