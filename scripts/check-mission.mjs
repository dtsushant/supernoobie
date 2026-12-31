// ===========================================================================
// check-mission.mjs -- fly the mission, over HTTP, before it ships.
//
// The Rust tests prove the arithmetic. This proves the arithmetic SURVIVES the
// journey to a browser: the JSON parses, the fields the console indexes into
// are there and are numbers, and -- the part no Rust test can reach -- a whole
// mission can be flown to the Moon using exactly the three mechanical rules
// `mission.js` applies, and a player who flies it badly recovers instead of
// going negative or getting stuck.
//
// Same shape as check-ear.mjs and for the same reason: a deploy script's exit
// code says the commands ran, not that the thing works.
//
//   node scripts/check-mission.mjs            (against the local server)
//   BASE=https://supernoobie.com node scripts/check-mission.mjs
// ===========================================================================

const BASE = process.env.BASE || 'http://127.0.0.1:8088';
const DAYS = ['2026-12-31', '2027-01-01', '2027-03-14', '2027-07-04', '2025-02-02', '2028-11-30'];

let failures = 0;
const fail = (m) => {
  console.error('  FAIL  ' + m);
  failures += 1;
};
const ok = (m) => console.log('  ok    ' + m);

async function get(path) {
  const res = await fetch(BASE + path);
  if (!res.ok) throw new Error(path + ' answered ' + res.status);
  return res.json();
}

// The three mechanical facts the console is allowed to work out for itself.
const past = (m, at, n) => at + n > m.moon;
const backTo = (m, at) => m.checks.reduce((best, c) => (c <= at && c > best ? c : best), 0);

// Fly it sensibly: always take the biggest burn that does not overshoot.
// This is the strategy a parent nudges a child towards, and if it cannot reach
// the Moon then neither can anybody.
function flySensibly(m) {
  let at = 0;
  let fuel = m.moon; // mixed exactly enough, the tightest honest choice
  let burns = m.burns;
  const log = [];
  for (let guard = 0; guard < 50; guard += 1) {
    if (at === m.moon) return { landed: true, log, fuel };
    const want = Math.min(m.cup, m.moon - at, fuel);
    if (want < 1) return { landed: false, why: 'ran dry at ' + at, log, fuel };
    at += want;
    fuel -= want;
    burns -= 1;
    log.push('+' + want + ' -> ' + at);
    if (at === m.moon) return { landed: true, log, fuel };
    if (burns <= 0) {
      // A sensible flight should never need a reset; if it does, that is the
      // reachability guarantee failing in practice.
      return { landed: false, why: 'out of burns at ' + at, log, fuel };
    }
  }
  return { landed: false, why: 'never finished', log, fuel };
}

// Fly it recklessly: fill the cup to the brim every single time and never
// learn. No real child does this forever -- after one overshoot they try
// smaller -- and for most missions it provably cannot land, because from a
// checkpoint it just overshoots to the same checkpoint again. So this does NOT
// ask whether it lands. It asks whether anything BREAKS: fuel going negative,
// the rocket leaving the track, or the console reaching a state with no legal
// move, which is a four-year-old staring at a dead screen.
function flyRecklessly(m) {
  let at = 0;
  let fuel = m.tin;
  let burns = m.burns;
  for (let guard = 0; guard < 300; guard += 1) {
    if (at === m.moon) return { ok: true, why: 'landed' };
    if (fuel <= 0) {
      // The console's own offer. Always available, so never a dead end.
      fuel = m.tin;
      burns = m.burns;
      continue;
    }
    const n = Math.min(m.cup, fuel);
    if (n < 1) return { ok: false, why: 'no legal burn at ' + at + ' with ' + fuel + ' scoops' };
    burns -= 1;
    if (past(m, at, n)) {
      // Aborted: the fuel stays in the tin. See mission.js for the measurement
      // that settled this.
      at = backTo(m, at);
      burns = m.burns;
    } else {
      fuel -= n;
      if (fuel < 0) return { ok: false, why: 'fuel went negative' };
      at += n;
      if (at !== m.moon && burns <= 0) {
        at = backTo(m, at);
        burns = m.burns;
      }
    }
    if (at < 0 || at > m.moon) return { ok: false, why: 'the rocket left the track at ' + at };
  }
  return { ok: true, why: 'still flying, in one piece' };
}

// Fly it the way a child actually does: a different amount every time, with no
// plan. This one DOES have to land -- if a mission cannot be stumbled into
// with random burns and a couple of trips to the kitchen, it is too fiddly for
// the person it was built for. Seeded, so a failure is reproducible.
function flyRandomly(m, seed) {
  let x = seed >>> 0;
  const rnd = (n) => {
    x = (x * 1664525 + 1013904223) >>> 0;
    return 1 + (x % n);
  };
  let at = 0;
  let fuel = m.tin;
  let burns = m.burns;
  let lost = 0;
  let remixes = 0;
  for (let guard = 0; guard < 400; guard += 1) {
    if (at === m.moon) return { landed: true, lost, remixes };
    if (fuel <= 0) {
      remixes += 1;
      if (remixes > 3) return { landed: false, why: 'a fourth trip to the kitchen', lost, remixes };
      fuel = m.tin;
      burns = m.burns;
      continue;
    }
    const n = rnd(Math.min(m.cup, fuel));
    burns -= 1;
    if (past(m, at, n)) {
      lost += 1;
      at = backTo(m, at);
      burns = m.burns;
    } else {
      fuel -= n;
      at += n;
      if (at !== m.moon && burns <= 0) {
        lost += 1;
        at = backTo(m, at);
        burns = m.burns;
      }
    }
  }
  return { landed: false, why: 'never landed in 400 burns', lost, remixes };
}

console.log('checking the mission at ' + BASE);

for (const day of DAYS) {
  for (const attempt of [0, 1]) {
    const tag = day + (attempt ? ' (go ' + (attempt + 1) + ')' : '');
    let m;
    try {
      m = await get('/mission/today.json?day=' + day + '&attempt=' + attempt);
    } catch (e) {
      fail(tag + ': ' + e.message);
      continue;
    }

    // The fields the console indexes into, and their types.
    for (const k of ['moon', 'cup', 'tin', 'burns']) {
      if (!Number.isInteger(m[k])) fail(tag + ': ' + k + ' is ' + JSON.stringify(m[k]) + ', not a whole number');
    }
    if (!Array.isArray(m.steps) || m.steps.length !== 10) fail(tag + ': ' + (m.steps || []).length + ' steps, wanted 10');
    if (!Array.isArray(m.kit) || m.kit.length < 3) fail(tag + ': the kit is too thin to set up');
    for (const [i, s] of (m.steps || []).entries()) {
      if (!s.say || !s.why || !s.wants || !s.wants.kind) fail(tag + ': step ' + (i + 1) + ' is missing something');
    }

    // The guarantees, restated from the outside.
    if (m.tin <= m.moon) fail(tag + ': a tin of ' + m.tin + ' for a Moon at ' + m.moon + ' leaves nothing to decide');
    if (2 * m.cup >= m.moon) fail(tag + ': two cups of ' + m.cup + ' reach a Moon at ' + m.moon + ' -- no middle');
    if (m.burns * m.cup < m.moon) fail(tag + ': ' + m.burns + ' cups of ' + m.cup + ' cannot reach ' + m.moon);
    if (!m.kit.join(' ').includes(m.moon + ' spaces')) fail(tag + ': the kit never says how long the track is');

    // And fly it, both ways.
    const good = flySensibly(m);
    if (!good.landed) fail(tag + ': a sensible flight does not land -- ' + good.why + ' [' + good.log.join(', ') + ']');

    const wild = flyRecklessly(m);
    if (!wild.ok) fail(tag + ': flying it recklessly breaks the console -- ' + wild.why);

    // Several seeds, because one lucky child proves nothing.
    let worst = null;
    for (const seed of [1, 7, 42, 1234, 99991]) {
      const r = flyRandomly(m, seed);
      if (!r.landed) {
        fail(tag + ': a child burning random amounts never lands (seed ' + seed + ') -- ' + r.why);
        worst = null;
        break;
      }
      if (!worst || r.lost > worst.lost) worst = r;
    }

    if (!failures) {
      ok(
        tag +
          ': Moon ' + m.moon + ', cup ' + m.cup + ', tin ' + m.tin +
          ', stars ' + JSON.stringify(m.checks) +
          ' — sensible lands with ' + good.fuel + ' spare; a random child lands after at most ' + (worst ? worst.lost : '?') + ' lost'
      );
    }
  }
}

// The page itself has to be reachable and has to version its assets.
for (const path of ['/mission', '/mission.js', '/mission.css']) {
  const res = await fetch(BASE + path);
  if (!res.ok) fail(path + ' answered ' + res.status);
}
const html = await (await fetch(BASE + '/mission')).text();
if (html.includes('v=ASSETS')) fail('/mission ships the literal text "v=ASSETS", so its scripts can never update');
for (const ref of html.match(/(?:src|href)="(\/[a-z.]+\.(?:js|css)(?:\?v=[^"]*)?)"/g) || []) {
  if (!ref.includes('?v=')) fail('/mission asks for ' + ref + ' with no version, behind a year of immutable caching');
}

if (failures) {
  console.error('\n' + failures + ' problem(s) with the mission');
  process.exit(1);
}
console.log('\nthe mission can be flown (' + DAYS.length * 2 + ' missions, sensibly and badly, over HTTP)');
