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
const DAYS = ['2026-12-31', '2027-02-09', '2027-08-21'];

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
const send = (method, params = {}) =>
  new Promise((r) => {
    const n = ++id;
    pending.set(n, r);
    ws.send(JSON.stringify({ id: n, method, params }));
  });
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

// Walk there and wait until the character has actually arrived, rather than
// guessing at a duration -- a fixed sleep is how a slow machine turns into a
// flaky gate.
async function goTo(x) {
  await ev(`window.__quest.walkTo(${x});'ok'`);
  for (let i = 0; i < 80; i += 1) {
    await wait(100);
    const at = await where();
    if (Math.abs(at - x) < 0.08) {
      await wait(180); // a beat for the pickup and the repaint
      return true;
    }
  }
  return false;
}

// Standing on a pile gives one scoop per arrival, so a second scoop of the
// same pile means stepping off it and back on.
async function scoop(at) {
  await goTo(at + 1.3);
  await goTo(at);
}

const pipsLit = (i) => ev(`document.querySelectorAll('.prop[data-prop="${i}"] .tally.wants .pip.lit').length`);

// Which cards to pick up: any subset that makes the target exactly. Rust
// guarantees one exists; this finds it the dim way, which is fine for five.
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
  const before = await where();
  await tapWorld(before + 4);
  await wait(900);
  if ((await where()) <= before + 0.3) {
    fail(tag + ': tapping the world did not move anybody');
    return;
  }
  await goTo(world.start);

  const items = (pocket) => world.items.filter((it) => it.pocket === pocket);

  for (let i = 0; i < world.props.length; i += 1) {
    const p = world.props[i];

    if (p.takes === 'star') {
      // Swept up on the way, so this is one walk and the count has to come out
      // right by itself.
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
        // Take the lot, which must overshoot, and check it is handed back.
        for (const c of items('card')) await goTo(c.at);
        const over = (await state()).pocket.card || [];
        const sum = over.reduce((a, b) => a + b, 0);
        if (sum <= p.wants) {
          fail(`${tag}: picking up every card came to ${sum}, which is not over ${p.wants}`);
          return;
        }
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
      for (const c of pick) await goTo(c.at);
    } else if (p.takes === 'fin') {
      const fins = items('fin');
      for (let k = 0; k < p.wants; k += 1) await goTo(fins[k].at);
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
        for (let k = 0; k <= Math.ceil(world.fuel.target / big.worth); k += 1) await scoop(big.at);
        await goTo(p.at);
        await wait(900);
        const t = (await state()).tank;
        if (t !== 0) {
          fail(`${tag}: the tank read ${t} after going over the line, not 0`);
          return;
        }
      }
      for (const pile of plan) await scoop(pile.at);
      const fuelHeld = ((await state()).pocket.fuel || []).reduce((a, b) => a + b, 0);
      if (fuelHeld !== world.fuel.target) {
        fail(`${tag}: carried ${fuelHeld} of fuel to the chamber, not ${world.fuel.target}`);
        return;
      }
    }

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
  const errs = await ev('window.__errs');
  if (errs && errs.length) {
    fail(tag + ': the page threw -- ' + JSON.stringify(errs));
    return;
  }
  console.log('  ok    ' + tag + ': gathered it all off the ground and landed on the Moon');
}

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
} finally {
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

if (failures) {
  console.error('\n' + failures + ' problem(s) playing the world');
  process.exit(1);
}
console.log('\nthe world can be played to the Moon (' + (DAYS.length + 1) + ' play-throughs in a real browser)');
process.exit(0);
