// ===========================================================================
// check-quest.mjs -- play /mission to the Moon in a real browser.
//
// The Rust tests prove a world is solvable. They cannot prove it is PLAYABLE,
// and the difference has cost four bugs no unit test could have reached: a
// `?day=` the page ignored so the archive served a different world than it
// drew, a viewBox letterboxed into a band across the middle of a phone, two
// shapes pointing down through the floor, and a "fill to here" line sitting
// outside the glass where `overflow: hidden` ate it.
//
// So this drives Chrome over CDP and plays the thing: walks the character to
// every loose star, card, fin and pile, stands on the ones that have to be
// stood on, delivers each armful, fills the tank and flies the rocket.
//
// It also plays one world WRONG on purpose -- carrying too much to a place,
// and slopping too much into the tank -- because the failure a child will
// really hit is the one that has to recover, and an earlier version of this
// game put things back in a way that left them unreachable.
//
// No Chrome, no gate: it says so and exits 0 rather than blocking a deploy on
// a machine that has no browser.
// ===========================================================================
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const BASE = process.env.BASE || 'http://127.0.0.1:8088';
const PORT = 9412;
// Three days, or whichever ones you are chasing: `DAYS=2027-02-09 node
// scripts/check-quest.mjs`. A gate you cannot point at one failing case is a
// gate you end up reasoning about instead of measuring.
const DAYS = (process.env.DAYS || '2026-12-31,2027-02-09,2027-08-21').split(',');

const CHROMES = [
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
];
const chrome = CHROMES.find((c) => fs.existsSync(c));
if (!chrome) {
  console.log('no Chrome here, so the world was not played (not a failure)');
  process.exit(0);
}

const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'quest-'));
const proc = spawn(chrome, [
  '--headless=new',
  '--disable-gpu',
  '--no-first-run',
  '--mute-audio',
  `--user-data-dir=${profile}`,
  `--remote-debugging-port=${PORT}`,
  'about:blank',
]);

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const fail = (m) => {
  console.error('  FAIL  ' + m);
  failures += 1;
};

async function target() {
  for (let i = 0; i < 60; i += 1) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/list`);
      const list = await res.json();
      const page = list.find((t) => t.type === 'page');
      if (page) return page;
    } catch (e) {
      /* still starting */
    }
    await wait(250);
  }
  throw new Error('Chrome never opened a debugging port');
}

const page = await target();
const ws = new WebSocket(page.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
await new Promise((r) => (ws.onopen = r));
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && pending.has(msg.id)) pending.get(msg.id)(msg), pending.delete(msg.id);
};
// **Nothing here is allowed to wait forever.**
//
// This gate once hung a deploy for seven hours. It had played three worlds,
// started the fourth, and stopped -- and because a lost CDP reply left an
// un-resolved promise with no timer on it, `daily.sh` sat waiting on a node
// process that was never going to print another line. The deploy guard did
// its job (nothing shipped, the live version kept serving), but nobody was
// told anything, which is the worst possible failure for a thing that runs
// unattended.
//
// A check that can hang is worse than one that fails: a failure is a message.
const CALL_MS = Number(process.env.QUEST_CALL_MS || 60_000);
const WHOLE_MS = Number(process.env.QUEST_WHOLE_MS || 900_000);

let socketDead = null;
const send = (method, params = {}) =>
  new Promise((resolve, reject) => {
    if (socketDead) return reject(new Error(socketDead));
    const n = ++id;
    const timer = setTimeout(() => {
      pending.delete(n);
      reject(new Error(`the browser did not answer ${method} within ${CALL_MS / 1000}s`));
    }, CALL_MS);
    pending.set(n, (v) => {
      clearTimeout(timer);
      resolve(v);
    });
    try {
      ws.send(JSON.stringify({ id: n, method, params }));
    } catch (e) {
      clearTimeout(timer);
      pending.delete(n);
      reject(new Error(`could not speak to the browser: ${e.message}`));
    }
  });

// If Chrome goes away, say so now rather than waiting out a minute per call.
const giveUp = (why) => {
  socketDead = why;
  for (const [n, settle] of pending) {
    pending.delete(n);
    try {
      settle({ error: why });
    } catch (e) {
      /* already gone */
    }
  }
};
ws.onclose = () => giveUp('the browser closed the connection');
ws.onerror = () => giveUp('the connection to the browser broke');

// And a ceiling on the whole run, because a loop in this file would not be
// caught by a per-call timer.
const watchdog = setTimeout(() => {
  console.error(`\nthe play-through got stuck: ${WHOLE_MS / 1000}s is longer than any world takes`);
  try {
    proc.kill();
  } catch (e) {
    /* already gone */
  }
  process.exit(1);
}, WHOLE_MS);
watchdog.unref?.();
const ev = async (expr) => {
  const r = await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true });
  if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.text + ' :: ' + expr.slice(0, 90));
  return r.result?.result?.value;
};

await send('Page.enable');
await send('Runtime.enable');
await send('Emulation.setDeviceMetricsOverride', { width: 430, height: 860, deviceScaleFactor: 1, mobile: true });

// -- walking ---------------------------------------------------------------
//
// A real finger, once, to prove the tap handler is actually wired to the SVG;
// after that the page's own `walkTo`, because converting world metres back
// through a live viewBox on every step would be this script re-implementing
// the camera and then testing its own arithmetic.
const tapWorld = (x) => ev(`(()=>{
  const svg=document.querySelector('svg.world');
  const vb=svg.getAttribute('viewBox').split(' ').map(Number);
  const r=svg.getBoundingClientRect();
  const px=r.left+((${x}-vb[0])/vb[2])*r.width;
  svg.dispatchEvent(new MouseEvent('click',{clientX:px,clientY:r.top+r.height*0.8,bubbles:true}));
  return 'ok';})()`);

const where = () => ev('window.__quest.where()');
const state = () => ev('window.__quest.state()');

// -- the controls ----------------------------------------------------------
//
// The page is driven by the same three things a thumb drives: hold a
// direction, press jump, step a lane. Nothing here reaches into the physics
// and nothing here sets a position -- if the keys are not wired, the gate
// cannot move, which is the point.
const hold = (code, down) => ev(`window.__quest.hold('${code}',${down});'ok'`);
const leap = () => ev(`window.__quest.leap();'ok'`);
const shift = (by) => ev(`window.__quest.shift(${by});'ok'`);

// Step across until standing in the lane asked for. A lane change only
// happens with your feet down, so this waits for them.
async function toLane(want) {
  return drive(`
    for (let i = 0; i < 40; i += 1) {
      const w = q.where();
      if (w.lane === ${want}) return true;
      if (!w.grounded) { await s(60); continue; }
      q.shift(Math.sign(${want} - w.lane));
      await s(120);
    }
    return false;`);
}

// **Jump straight up onto a ledge.** Standing directly under its middle and
// going up with everything you have is the one route that always works: the
// feet pass up THROUGH the top -- a ledge only catches you on the way down --
// and come back onto it at the same x. `lessons::quest` has already proved the
// top is under the ceiling, so no cleverness about timing is needed.
async function hopOnto(ledge, farts, from) {
  // Straight up from where we already stand -- the caller has walked to a
  // clear spot, so coming down at the same x lands clear too.
  const back = from ? from.top + 0.3 : 0.1;
  return drive(`
    q.leap();
    for (let i = 0; i < ${farts}; i += 1) { await s(70); q.leap(); }
    for (let i = 0; i < 160; i += 1) {
      await s(25);
      const w = q.where();
      if (w.grounded && i > 4) {
        if (Math.abs(w.y - ${ledge.top}) < 0.3) return true;
        if (w.y < ${back}) return false;   // came back down onto what we left
      }
    }
    return false;`);
}

// **Jump from one ledge to another**, which is the actual platformer move:
// off the near edge, up with the farts, steering until over the target and
// then letting go so you drop onto it rather than sail past.
//
// The steering matters and is not a detail. Holding the direction for the
// whole flight overshoots a two-metre ledge by six metres, which is exactly
// the mistake a person makes the first time, and letting go at the right
// moment is the skill the level is asking for.
async function jumpAcross(world, from, to, farts, want) {
  // Aim for the stretch of the target that is clear of anything we are not
  // here for, so arriving does not cost us an unwanted armful.
  const spot = clearSpot(world, to, want);

  // **A ledge directly above has no edge to launch from.** A stack is built as
  // a step with a higher shelf right over it, so the two spans overlap and
  // there is nothing to jump *across* -- you stand underneath and go straight
  // up, passing through its underside (a ledge only catches you on the way
  // down) and landing on top. Steering off the near edge here walks you
  // straight past the thing you are aiming at, which is how the gate first
  // reported "could not climb to ledge 3".
  const lapLo = Math.max(from.at + 0.3, to.at + 0.3);
  const lapHi = Math.min(from.at + from.wide - 0.3, to.at + to.wide - 0.3);
  if (lapHi > lapLo) {
    await goTo(Math.min(lapHi, Math.max(lapLo, spot)));
    return hopOnto(to, farts, from);
  }

  const dir = to.at > from.at ? 1 : -1;
  const key = dir > 0 ? 'ArrowRight' : 'ArrowLeft';
  await goTo(dir > 0 ? from.at + from.wide - 0.35 : from.at + 0.35);
  const lo = Math.max(to.at + 0.25, spot - 0.5);
  const hi = Math.min(to.at + to.wide - 0.25, spot + 0.5);
  const floor = Math.min(from.top, to.top) - 0.3;
  return drive(`
    q.leap();
    for (let k = 0; k < ${farts}; k += 1) { await s(55); q.leap(); }
    for (let i = 0; i < 200; i += 1) {
      const w = q.where();
      if (w.grounded && i > 4) {
        if (Math.abs(w.y - ${to.top}) < 0.3) { q.hold('${key}', false); return true; }
        if (w.y < ${floor}) { q.hold('${key}', false); return false; }  // fell between them
      }
      // Steer until over the clear stretch, then let go so we drop onto it
      // rather than sail past. Letting go at the right moment is the skill
      // the level is actually asking for.
      q.hold('${key}', !(w.at >= ${lo} && w.at <= ${hi}));
      await s(20);
    }
    q.hold('${key}', false);
    return false;`);
}

// Follow the route Rust worked out: up onto the first ledge from the floor,
// then ledge to ledge. The gate does not decide what can be jumped to --
// `from` comes down in the JSON from `lessons::quest::routes`, the same
// breadth-first search the Rust tests check, so there is exactly one copy of
// the rule and the gate cannot agree with a wrong one.
async function climbTo(world, index, want) {
  const chain = [];
  for (let i = index; i >= 0; ) {
    chain.unshift(i);
    const f = world.ledges[i].from;
    if (f === undefined) throw new Error('the world does not say how to get up to a ledge');
    if (chain.length > world.ledges.length + 1) throw new Error('the route goes round in a circle');
    i = f;
  }
  const farts = world.move.farts;
  for (let k = 0; k < chain.length; k += 1) {
    const l = world.ledges[chain[k]];
    const w = await where();
    // Already standing on it, from a previous errand.
    if (w.lane === l.lane && Math.abs(w.y - l.top) < 0.25 && w.at > l.at - 0.3 && w.at < l.at + l.wide + 0.3) {
      continue;
    }
    // Only the ledge at the end of the chain is one we came for; the rest
    // are crossed, so land clear of everything on them.
    const here = k === chain.length - 1 ? want : null;
    if (k === 0) {
      if (!(await toLane(l.lane))) {
        note(`climb ${chain}: could not get into lane ${l.lane} for the first ledge`);
        return false;
      }
      const spot = clearSpot(world, l, here);
      await goTo(spot);
      const before = await where();
      if (!(await hopOnto(l, farts))) {
        const now = await where();
        note(
          `climb ${chain}: hop onto ledge ${chain[k]} (top ${l.top.toFixed(2)}) failed ` +
            `from ${before.at.toFixed(2)},${before.y.toFixed(2)} (aimed at ${spot.toFixed(2)}); ` +
            `ended ${now.at.toFixed(2)},${now.y.toFixed(2)} lane ${now.lane}`
        );
        return false;
      }
    } else {
      const prev = world.ledges[chain[k - 1]];
      // A lane change needs feet down, so it happens on the ledge below.
      if (l.lane !== prev.lane && !(await toLane(l.lane))) {
        note(`climb ${chain}: could not change to lane ${l.lane} on ledge ${chain[k - 1]}`);
        return false;
      }
      const before = await where();
      if (!(await jumpAcross(world, prev, l, farts, here))) {
        const now = await where();
        note(
          `climb ${chain}: jump ${chain[k - 1]}(${prev.top.toFixed(2)}) -> ${chain[k]}(${l.top.toFixed(2)}) ` +
            `failed from ${before.at.toFixed(2)},${before.y.toFixed(2)}; ` +
            `ended ${now.at.toFixed(2)},${now.y.toFixed(2)} lane ${now.lane}`
        );
        return false;
      }
    }
  }
  return true;
}

// **Somewhere clear to put your feet on a ledge you are only crossing.**
//
// This is the bug the first run with height in the world found. The route to
// the high card goes over a lower ledge, that ledge has a card lying on it,
// and landing in the middle of it picks the card up -- so you arrive at the
// body with three cards when it wanted two and it hands the lot back. The
// level was provably finishable and was not finishable, because the proof was
// about where things are and the problem was about where you have to stand to
// get past them.
//
// Rust now guarantees the clear stretch exists
// (`every_step_has_somewhere_clear_to_land`); this finds it. `want` is the one
// thing on the ledge we are actually here for, if any.
function clearSpot(world, ledge, want) {
  const foot = 0.35;
  const on = world.items.filter(
    (it) =>
      it !== want &&
      it.onLedge &&
      it.lane === ledge.lane &&
      it.at >= ledge.at - 0.3 &&
      it.at <= ledge.at + ledge.wide + 0.3 &&
      Math.abs(it.up - ledge.top) < 1.0
  );
  const mid = ledge.at + ledge.wide / 2;
  let best = null;
  for (let x = ledge.at + foot; x <= ledge.at + ledge.wide - foot; x += 0.05) {
    if (!on.every((it) => Math.abs(it.at - x) > world.move.grab + 0.15)) continue;
    if (best === null || Math.abs(x - mid) < Math.abs(best - mid)) best = x;
  }
  return best === null ? mid : best;
}

// The ledge an item is sitting on: the one in its lane whose top is just
// under it and whose span it is over.
function ledgeUnder(world, it) {
  let best = -1;
  for (let i = 0; i < world.ledges.length; i += 1) {
    const l = world.ledges[i];
    if (l.lane !== it.lane) continue;
    if (it.at < l.at - 0.3 || it.at > l.at + l.wide + 0.3) continue;
    if (l.top > it.up + 0.1) continue;
    if (best < 0 || l.top > world.ledges[best].top) best = i;
  }
  return best;
}

// Go and get one loose thing, wherever it is: the right lane, up the right
// ledges, then walk onto it.
async function fetchItem(world, it) {
  if (it.onLedge) {
    const i = ledgeUnder(world, it);
    if (i < 0) {
      fail(`a ${it.look} at ${it.at.toFixed(1)}m says it is on a ledge and no ledge is under it`);
      return false;
    }
    if (!(await climbTo(world, i, it))) {
      note(`could not climb to ledge ${i} (top ${world.ledges[i].top.toFixed(2)}m, lane ${world.ledges[i].lane}, from ${world.ledges[i].from})`);
      return false;
    }
    await goTo(it.at);
    return await press(world, it, false);
  }
  if (!(await toLane(it.lane))) {
    note(`could not step into lane ${it.lane}`);
    return false;
  }
  await goTo(it.at);
  return await press(world, it, it.up > world.reach);
}

// **Take it, and prove a press is what took it.**
//
// Nothing is picked up by walking any more -- the owner asked for an explicit
// grab on 1 Jan, because sweeping things up had a dead end in it. So the gate
// presses, and it checks the carried list grew by exactly one. A press that
// quietly took two, or nothing, is the failure mode worth catching.
async function press(world, it, jumpFor) {
  const before = (await state()).carry.length;
  // Above standing reach from the floor: jump, and grab at the top. Never
  // when already standing on the ledge it sits on -- there it is at your feet
  // and jumping only carries you away from it.
  if (jumpFor) {
    const got = await drive(`
      const n = ${before};
      q.leap();
      for (let k = 0; k < ${world.move.farts}; k += 1) { await s(70); q.leap(); }
      for (let i = 0; i < 160; i += 1) {
        // Only when it is actually within reach. A press with nothing in
        // reach is a request to put something down, and spraying those while
        // climbing is how this checker once arrived empty-handed.
        if (q.state().reach) q.grab();
        if (q.state().carry.length > n) break;
        await s(20);
        if (q.where().grounded && i > 6) break;
      }
      for (let i = 0; i < 160; i += 1) { await s(25); if (q.where().grounded && i > 4) break; }
      return q.state().carry.length;`);
    if (got !== before + 1) {
      note(`a press at ${it.at.toFixed(1)}m for the ${it.look} ${it.up.toFixed(2)}m up left ${got} in hand, not ${before + 1}`);
      return false;
    }
    return true;
  }
  const got = await drive('q.grab(); await s(60); return q.state().carry.length;');
  if (got !== before + 1) {
    note(`a press at ${it.at.toFixed(1)}m for the ${it.look} took ${got - before} things, not one`);
    return false;
  }
  return true;
}

// Walk there and wait until the character has actually arrived, rather than
// guessing at a duration -- a fixed sleep is how a slow machine turns into a
// flaky gate.
// **The control loops run inside the page, not across the wire.**
//
// Steering is a thing you do forty times a second. Done from here, each
// decision is a CDP round trip, every loop reads a hundred-millisecond-old
// position, and a play-through takes five minutes -- the first run with height
// in the world got through two days before the clock ran out. The loop itself
// is the same loop either way, so it belongs where the state is.
//
// What it is NOT allowed to do is set a position. Everything below goes
// through `hold`, `leap` and `shift` -- the same three things a thumb drives.
// If the keyboard handler breaks, none of this arrives anywhere.
const drive = (body) =>
  ev(`(async()=>{const q=window.__quest,s=ms=>new Promise(r=>setTimeout(r,ms));${body}})()`);

async function goTo(x) {
  return drive(`
    for (let i = 0; i < 400; i += 1) {
      const w = q.where(), d = ${x} - w.at;
      if (Math.abs(d) < 0.12) {
        q.hold('ArrowLeft', false); q.hold('ArrowRight', false);
        // **A walk is not over until the feet are down.**
        //
        // Arriving is a horizontal idea and the world is not. Walking off the
        // end of a ledge and returning the moment the x-coordinate matched
        // left the character falling: the next thing the gate did was press
        // jump, which in mid-air spends a fart instead of jumping, so the
        // climb started two metres of height short and failed. A place also
        // refuses to take anything while you are above its head, so the same
        // bug quietly skipped deliveries.
        for (let k = 0; k < 120; k += 1) { if (q.where().grounded) break; await s(25); }
        await s(200);               // a beat for the pickup and the repaint
        return true;
      }
      q.hold(d > 0 ? 'ArrowRight' : 'ArrowLeft', true);
      q.hold(d > 0 ? 'ArrowLeft' : 'ArrowRight', false);
      await s(16);
    }
    q.hold('ArrowLeft', false); q.hold('ArrowRight', false);
    return false;`);
}

// Standing on a pile gives one scoop per arrival, so a second scoop of the
// same pile means stepping off it and back on.
async function scoop(at) {
  await goTo(at);
  const got = await drive('const n = q.state().carry.length; q.grab(); await s(70); return q.state().carry.length - n;');
  if (got !== 1) {
    note(`a press over the pile at ${at.toFixed(1)}m scooped ${got}, not one`);
    return false;
  }
  return true;
}

const pipsLit = (i) => ev(`document.querySelectorAll('.prop[data-prop="${i}"] .tally.wants .pip.lit').length`);

// Which cards to pick up: any subset that makes the target exactly. Rust
// guarantees one exists; this finds it the dim way, which is fine for five.
// **The smallest armful you could be holding with no way to finish.**
//
// Too few for the target, and nothing still lying about completes it. This is
// exactly the spot the owner got stuck in on 1 Jan, and the shortest one is
// the one a child reaches first -- two cards into a leg, already lost, with
// the old game saying nothing about it.
//
// Returns null if no such armful exists in this world, in which case the leg
// could not dead-end and there is nothing here to prove.
function deadArmful(cards, wants) {
  const n = cards.length;
  let best = null;
  for (let mask = 1; mask < 1 << n; mask += 1) {
    const hand = [];
    let sum = 0;
    for (let i = 0; i < n; i += 1) if (mask & (1 << i)) (sum += cards[i].worth), hand.push(cards[i]);
    if (sum >= wants) continue;
    if (best && hand.length >= best.length) continue;
    const rest = cards.filter((c) => !hand.includes(c));
    if (chooseCards(rest, wants - sum)) continue;
    best = hand;
  }
  return best;
}

function chooseCards(cards, target) {
  const n = cards.length;
  for (let mask = 1; mask < 1 << n; mask += 1) {
    let sum = 0;
    const pick = [];
    for (let i = 0; i < n; i += 1) if (mask & (1 << i)) (sum += cards[i].worth), pick.push(cards[i]);
    if (sum === target) return pick;
  }
  return null;
}

// How to fill the tank: biggest scoops first, closed out by the vinegar, which
// Rust nails to 1 precisely so that this always terminates.
function planScoops(fuel, piles) {
  const want = fuel.target;
  const byWorth = [...piles].sort((a, b) => b.worth - a.worth);
  const plan = [];
  let got = 0;
  for (const pile of byWorth) {
    while (got + pile.worth <= want) {
      plan.push(pile);
      got += pile.worth;
    }
  }
  return got === want ? plan : null;
}

async function playWorld(day, beWrong) {
  const tag = day + (beWrong ? ' (playing it wrong on purpose)' : '');
  await send('Page.navigate', { url: `${BASE}/mission?day=${day}` });
  await wait(2000);
  await ev(`window.__errs=[];addEventListener('error',e=>window.__errs.push(String(e.message)));
            addEventListener('unhandledrejection',e=>window.__errs.push('promise: '+e.reason));'ok'`);

  const world = await ev('window.__quest && window.__quest.world()');
  if (!world || !world.props) {
    fail(tag + ': no world was served');
    return;
  }
  if (!world.items || world.items.length < 8) {
    fail(tag + ': the world has nothing lying about in it');
    return;
  }

  // One real tap, to prove the finger works at all.
  const before = (await where()).at;
  await tapWorld(before + 4);
  await wait(900);
  if ((await where()).at <= before + 0.3) {
    fail(tag + ': tapping the world did not move anybody');
    return;
  }

  // **The controls, before anything is gathered.** Four claims, each of which
  // would otherwise fail silently as "the gate cannot finish the level".
  if (!beWrong) {
    // 1. A held key walks.
    const from = (await where()).at;
    await hold('ArrowRight', true);
    await wait(500);
    await hold('ArrowRight', false);
    const moved = (await where()).at - from;
    if (moved < 1.0) {
      fail(`${tag}: holding right for half a second moved ${moved.toFixed(2)}m`);
      return;
    }
    await wait(400);

    // 2. A jump leaves the ground and comes back to it.
    await leap();
    await wait(140);
    if ((await where()).grounded) {
      fail(tag + ': pressing jump did not leave the ground');
      return;
    }
    let back = false;
    for (let i = 0; i < 30 && !back; i += 1) {
      await wait(100);
      back = (await where()).grounded;
    }
    if (!back) {
      fail(tag + ': the jump never came down');
      return;
    }

    // 3. **A fart adds to the climb.** A plain jump against one with the
    //    farts spent must differ, or the fart is decoration -- which is
    //    exactly the thing the owner said was wrong with the last version.
    const apex = (farts) =>
      drive(`
        q.leap();
        for (let k = 0; k < ${farts}; k += 1) { await s(55); q.leap(); }
        let high = 0;
        for (let i = 0; i < 200; i += 1) {
          await s(20);
          const w = q.where();
          high = Math.max(high, w.y);
          if (w.grounded && i > 6) break;
        }
        return high;`);
    const plain = await apex(0);
    await wait(300);
    const blown = await apex(world.move.farts);
    if (blown < plain + 0.8) {
      fail(`${tag}: a jump reached ${plain.toFixed(2)}m and ${world.move.farts} farts reached ${blown.toFixed(2)}m -- the fart does nothing`);
      return;
    }

    // 4. **The road really is shut.** A gate that never blocks anybody would
    //    pass every other check in this file in silence: the play-through
    //    walks the legs in order anyway, so it would never notice. Walk hard
    //    at the first barrier and insist on being stopped short of it.
    const g0 = world.gates[0];
    if (!g0) {
      fail(tag + ': the world has no gates, so nothing shuts the road');
      return;
    }
    await drive(`
      q.hold('ArrowRight', true);
      for (let i = 0; i < 200; i += 1) { await s(30); if (q.where().at > ${g0.at + 1}) break; }
      q.hold('ArrowRight', false); await s(150); return true;`);
    const held = (await where()).at;
    if (held > g0.at - 0.3) {
      fail(`${tag}: walked to ${held.toFixed(2)}m, past the shut gate at ${g0.at.toFixed(2)}m`);
      return;
    }
    if (held < g0.at - 3.0) {
      fail(`${tag}: stopped at ${held.toFixed(2)}m, nowhere near the gate at ${g0.at.toFixed(2)}m -- something else is blocking`);
      return;
    }
    // And the arrow is pointing at something on this side of it.
    const point = await ev(`(()=>{const p=document.querySelector('.pointer');
      if(!p||p.getAttribute('opacity')==='0')return null;
      const m=/translate\\(([-0-9.]+)/.exec(p.getAttribute('transform')||'');
      return m?Number(m[1]):null;})()`);
    if (point === null) {
      fail(tag + ': nothing is pointing at what to do next');
      return;
    }
    if (point > g0.at) {
      fail(`${tag}: the pointer is aimed at ${point.toFixed(1)}m, through a gate shut at ${g0.at.toFixed(1)}m`);
      return;
    }

    // 5. Up and down change lane.
    const lane0 = (await where()).lane;
    await shift(1);
    await wait(300);
    const lane1 = (await where()).lane;
    if (lane1 === lane0) {
      fail(tag + ': stepping back did not change lane');
      return;
    }
    if (!(await toLane(lane0))) {
      fail(tag + ': could not step back to the lane we started in');
      return;
    }
  }

  await toLane(1);
  await goTo(world.start);

  const items = (pocket) => world.items.filter((it) => it.pocket === pocket);

  for (let i = 0; i < world.props.length; i += 1) {
    const p = world.props[i];
    // Everything for this leg is on this side of its gate, so a barrier that
    // is still shut here means the leg before it was not really finished.
    const mine = world.gates.find((g) => g.after === i);
    if (mine && i > 0) {
      const prev = world.gates.find((g) => g.after === i - 1);
      if (prev && (await where()).at < prev.at) {
        const through = await drive(`
          q.hold('ArrowRight', true);
          for (let k = 0; k < 200; k += 1) { await s(30); if (q.where().at > ${prev.at + 1.2}) break; }
          q.hold('ArrowRight', false); await s(120); return q.where().at;`);
        if (through <= prev.at) {
          fail(`${tag}: ${world.props[i - 1].name} was finished and its gate at ${prev.at.toFixed(1)}m did not open`);
          return;
        }
      }
    }

    if (p.takes === 'star') {
      // Every one of them is now a press. The walk collects nothing by
      // itself, which is the whole point of the change -- so the gate has to
      // go to each star and take it.
      for (const star of items('star')) {
        if (!(await fetchItem(world, star))) {
          fail(`${tag}: could not take the star at ${star.at.toFixed(1)}m, ${star.up.toFixed(2)}m up`);
          return;
        }
      }
      await toLane(p.lane);
      await goTo(p.at - 2.4);
      const carried = (await state()).pocket.star || [];
      if (carried.length !== p.wants) {
        fail(`${tag}: walking to ${p.name} gathered ${carried.length} stars, and it wants ${p.wants}`);
        return;
      }
      const lit = await pipsLit(i);
      if (lit !== p.wants) {
        fail(`${tag}: ${p.name} shows ${lit} of its ${p.wants} pips lit while carrying ${carried.length}`);
        return;
      }
    } else if (p.takes === 'card') {
      const pick = chooseCards(items('card'), p.wants);
      if (!pick) {
        fail(`${tag}: no cards make ${p.wants}`);
        return;
      }
      if (beWrong) {
        // **No position in this game is a dead end.**
        //
        // This is the bug the owner reported on 1 Jan, and it is the reason
        // the grab exists at all. Take a wrong first card -- too few for the
        // target, with nothing left that completes it -- and the old game had
        // no answer: walking up to the place did nothing whatever (no sound,
        // no sign), and the only way out was to deliberately collect too many
        // so the place would refuse the lot. A child does not find that.
        //
        // So: take a card that cannot be part of any answer, check the place
        // says something about it, put it back with one press, and check it
        // is lying there again to be taken. If that holds, every position is
        // one press from a winnable one.
        const stuck = deadArmful(items('card'), p.wants);
        if (stuck) {
          for (const c of stuck) {
            if (!(await fetchItem(world, c))) {
              fail(`${tag}: could not take the ${c.worth} card at ${c.at.toFixed(1)}m`);
              return;
            }
          }
          await toLane(p.lane);
          await goTo(p.at);
          const told = await drive(`
            const n = document.querySelectorAll('.prop.fizz, .tally.asks').length;
            q.hold('ArrowRight', true); await s(90); q.hold('ArrowRight', false); await s(260);
            return n + document.querySelectorAll('.prop.fizz, .tally.asks').length;`);
          if (!told) {
            const sum = stuck.reduce((a, c) => a + c.worth, 0);
            fail(`${tag}: ${p.name} wants ${p.wants}, was brought ${sum}, and said nothing at all -- that is the dead end`);
            return;
          }
          // Put the whole wrong armful down, one press at a time. Each
          // press must shed exactly one, because the drop is the undo and an
          // undo that skips or doubles is not one.
          for (let k = stuck.length; k > 0; k -= 1) {
            const left = await drive(`q.grab(); await s(130); return q.state().carry.length;`);
            if (left !== k - 1) {
              fail(`${tag}: a press with nothing in reach left ${left} in hand, not ${k - 1} -- the drop is not one-for-one`);
              return;
            }
          }
          // And they are really lying there, not gone: every one of them is
          // somewhere on the ground in this lane, and can be picked back up.
          const down = (await drive('return q.loose();')).filter((c) => c.pocket === 'card');
          if (down.length !== items('card').length) {
            fail(`${tag}: ${items('card').length - down.length} card(s) vanished when they were put down`);
            return;
          }
          const one = down.find((c) => stuck.some((w) => w.worth === c.worth));
          if (!(await fetchItem(world, one))) {
            fail(`${tag}: a card was put down at ${one.at.toFixed(1)}m and could not be picked back up`);
            return;
          }
          await drive('q.grab(); await s(130);');
        }
        // Take the lot, which must overshoot, and check it is handed back.
        // Live positions, not the world JSON's: the card just put back is
        // lying where it was dropped, which is a different place.
        const loose = (await drive('return q.loose();')).filter((c) => c.pocket === 'card');
        for (const c of loose) {
          if (!(await fetchItem(world, c))) {
            fail(`${tag}: could not get to the ${c.worth} card at ${c.at.toFixed(1)}m`);
            return;
          }
        }
        const over = (await state()).pocket.card || [];
        const sum = over.reduce((a, b) => a + b, 0);
        if (sum <= p.wants) {
          fail(`${tag}: picking up every card came to ${sum}, which is not over ${p.wants}`);
          return;
        }
        await toLane(p.lane);
        await goTo(p.at);
        const after = await state();
        if ((after.pocket.card || []).length) {
          fail(`${tag}: ${p.name} kept an armful of ${sum} when it wanted ${p.wants}`);
          return;
        }
        const back = await ev(`document.querySelectorAll('.item.card').length`);
        if (back !== items('card').length) {
          fail(`${tag}: ${items('card').length - back} card(s) vanished instead of being put back`);
          return;
        }
      }
      for (const c of pick) {
        if (!(await fetchItem(world, c))) {
          fail(`${tag}: could not get to the ${c.worth} card at ${c.at.toFixed(1)}m (lane ${c.lane}, ${c.up.toFixed(2)}m up, onLedge ${c.onLedge})`);
          return;
        }
      }
    } else if (p.takes === 'fin') {
      const fins = items('fin');
      for (let k = 0; k < p.wants; k += 1) {
        if (!(await fetchItem(world, fins[k]))) {
          fail(`${tag}: could not get to the fin at ${fins[k].at.toFixed(1)}m (lane ${fins[k].lane}, ${fins[k].up.toFixed(2)}m up)`);
          return;
        }
      }
    } else if (p.takes === 'fuel') {
      const piles = items('fuel');
      const plan = planScoops(world.fuel, piles);
      if (!plan) {
        fail(`${tag}: no sequence of scoops reaches ${world.fuel.target}`);
        return;
      }
      if (beWrong) {
        // Slop in more than the line, which must fizz the tank back to nothing
        // and leave it fillable.
        const big = piles.reduce((a, b) => (b.worth > a.worth ? b : a));
        for (let k = 0; k <= Math.ceil(world.fuel.target / big.worth); k += 1) {
          if (!(await scoop(big.at))) {
            fail(`${tag}: could not scoop the pile at ${big.at.toFixed(1)}m`);
            return;
          }
        }
        await toLane(p.lane);
        await goTo(p.at);
        await wait(900);
        const t = (await state()).tank;
        if (t !== 0) {
          fail(`${tag}: the tank read ${t} after going over the line, not 0`);
          return;
        }
      }
      for (const pile of plan) {
        if (!(await scoop(pile.at))) {
          fail(`${tag}: could not scoop the pile at ${pile.at.toFixed(1)}m`);
          return;
        }
      }
      const fuelHeld = ((await state()).pocket.fuel || []).reduce((a, b) => a + b, 0);
      if (fuelHeld !== world.fuel.target) {
        fail(`${tag}: carried ${fuelHeld} of fuel to the chamber, not ${world.fuel.target}`);
        return;
      }
    }

    await toLane(p.lane);
    await goTo(p.at);
    await wait(500);

    if (p.kind !== 'pad') {
      const done = (await state()).got;
      if (done < i + 1) {
        fail(`${tag}: ${p.name} did not take what was brought to it (${done} of ${i + 1} places done)`);
        return;
      }
    }
  }

  for (let k = 0; k < 26; k += 1) {
    if (await ev(`!!document.querySelector('.panel.win')`)) break;
    await wait(500);
  }
  if (!(await ev(`!!document.querySelector('.panel.win')`))) {
    fail(tag + ': the rocket never reached the Moon');
    return;
  }
  // Every `url(#name)` in the stylesheet must point at something the page
  // actually drew. An unresolvable paint falls back to none in silence --
  // that is how the night sky shipped invisible for a fortnight.
  const dangling = await ev(`(()=>{
    const css=[...document.styleSheets].flatMap(s=>{try{return [...s.cssRules]}catch(e){return []}})
      .map(r=>r.cssText||'').join(' ');
    const want=[...css.matchAll(/url\\(#([^)"']+)\\)/g)].map(m=>m[1]);
    return want.filter(id=>!document.getElementById(id));})()`);
  if (dangling && dangling.length) {
    fail(tag + ': the stylesheet paints with ' + JSON.stringify(dangling) + ', which the page never defines');
    return;
  }

  const errs = await ev('window.__errs');
  if (errs && errs.length) {
    fail(tag + ': the page threw -- ' + JSON.stringify(errs));
    return;
  }
  played += 1;
  console.log('  ok    ' + tag + ': gathered it all off the ground and landed on the Moon');
}

// How many play-throughs actually finished, checked against how many were
// asked for -- so a day that quietly gives up cannot be reported as a pass.
let played = 0;
const trail = [];
const note = (why) => trail.push(why);

console.log('playing the world at ' + BASE);
try {
  for (const day of DAYS) await playWorld(day, false);
  await playWorld(DAYS[0], true);

  // The page must version its assets, or a returning child is pinned to a
  // year-old script by immutable caching.
  const html = await (await fetch(BASE + '/mission')).text();
  if (html.includes('v=ASSETS')) fail('/mission ships the literal text "v=ASSETS"');
  for (const m of html.match(/(?:src|href)="(\/[a-z.]+\.(?:js|css)(?:\?v=[^"]*)?)"/g) || []) {
    if (!m.includes('?v=')) fail('/mission asks for ' + m + ' with no version');
  }
} catch (e) {
  // An exception here is a failure of the gate, not a pass. Without this the
  // error escaped the try, `finally` tidied up, and node exited on an
  // unhandled rejection -- sometimes, and sometimes it just sat there.
  fail('the play-through itself broke: ' + (e && e.message ? e.message : e));
} finally {
  clearTimeout(watchdog);
  try {
    ws.send(JSON.stringify({ id: ++id, method: 'Browser.close' }));
  } catch (e) {
    /* closing anyway */
  }
  await wait(400);
  try {
    proc.kill();
  } catch (e) {
    /* already gone */
  }
  try {
    fs.rmSync(profile, { recursive: true, force: true });
  } catch (e) {
    /* best effort */
  }
}

const wanted = DAYS.length + 1;
if (played !== wanted && !failures) {
  fail(`${played} of ${wanted} play-throughs finished and none of them reported a problem`);
}
if (failures) {
  if (trail.length) console.error('  trail: ' + trail.join('; '));
  console.error('\n' + failures + ' problem(s) playing the world');
  process.exit(1);
}
console.log('\nthe world can be played to the Moon (' + (DAYS.length + 1) + ' play-throughs in a real browser)');
process.exit(0);
