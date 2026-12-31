// ===========================================================================
// check-quest.mjs -- play the world to the Moon, in a real browser.
//
// The Rust tests prove every puzzle is solvable. They cannot prove the page
// can be played: that a tap walks the character, that arriving opens the right
// gesture, that solving it puts a part on the rocket, that the tank fizzes
// over when you go past the line, and that the big red button flies.
//
// So this drives headless Chrome over CDP and plays a whole world: walk to
// every thing, solve what is standing there, fill the tank, press GO, and
// check the Moon screen arrives. Then it does it again having deliberately
// overfilled the tank, because the fizz-over is the one failure a child WILL
// hit and it has to recover.
//
//   node scripts/check-quest.mjs
//   BASE=https://supernoobie.com node scripts/check-quest.mjs
// ===========================================================================
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const BASE = process.env.BASE || 'http://127.0.0.1:8088';
const PORT = 9412;
const DAYS = ['2026-12-31', '2027-02-09', '2027-08-21'];

const CHROMES = [
  process.env.CHROME,
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].filter(Boolean);
const chrome = CHROMES.find((c) => fs.existsSync(c));
if (!chrome) {
  // Not a failure. A machine with no Chrome still gets every other gate, and
  // refusing to deploy because a browser is missing would be the tail wagging
  // the dog.
  console.log('no Chrome found -- skipping the play-through (the Rust tests still ran)');
  process.exit(0);
}

const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'quest-'));
const proc = spawn(chrome, [
  '--headless=new', '--disable-gpu', '--mute-audio', '--no-first-run',
  `--remote-debugging-port=${PORT}`, `--user-data-dir=${profile}`, 'about:blank',
], { stdio: 'ignore' });

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const fail = (m) => { console.error('  FAIL  ' + m); failures += 1; };

async function target() {
  for (let i = 0; i < 40; i += 1) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
      const page = list.find((t) => t.type === 'page');
      if (page) return page;
    } catch (e) { /* not up yet */ }
    await wait(250);
  }
  throw new Error('Chrome never answered on ' + PORT);
}

const page = await target();
const ws = new WebSocket(page.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
await new Promise((r) => (ws.onopen = r));
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
};
const send = (method, params = {}) =>
  new Promise((res) => { const i = ++id; pending.set(i, res); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => {
  const r = await send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true });
  const ex = r.result?.exceptionDetails;
  if (ex) throw new Error(ex.exception?.description || ex.text);
  return r.result?.result?.value;
};

await send('Page.enable');
await send('Runtime.enable');
await send('Emulation.setDeviceMetricsOverride', { width: 430, height: 860, deviceScaleFactor: 1, mobile: true });

// Walk by driving the page's own click handler, in world coordinates, which is
// exactly what a finger does.
const tapWorld = (x) => ev(`(()=>{
  const svg=document.querySelector('svg.world');
  const vb=svg.getAttribute('viewBox').split(' ').map(Number);
  const r=svg.getBoundingClientRect();
  const px=r.left+((${x}-vb[0])/vb[2])*r.width;
  const py=r.top+r.height*0.8;
  svg.dispatchEvent(new MouseEvent('click',{clientX:px,clientY:py,bubbles:true}));
  return 'ok';})()`);

const walkTo = async (x) => { await tapWorld(x); await wait(2600); };
const panelKind = () => ev(`(()=>{
  const p=document.querySelector('.panelhost .panel'); if(!p) return 'none';
  if(p.querySelector('.starbtn')) return 'count';
  if(p.querySelector('.card')) return 'pair';
  if(p.querySelector('.socket')) return 'more';
  if(p.querySelector('.glass')) return 'mix';
  if(p.querySelector('.bigred')) return 'press';
  return 'tiny';})()`);

async function playWorld(day, overfillFirst) {
  const tag = day + (overfillFirst ? ' (overfilling on purpose)' : '');
  await send('Page.navigate', { url: `${BASE}/mission?day=${day}` });
  await wait(2200);
  await ev(`window.__errs=[];addEventListener('error',e=>window.__errs.push(String(e.message)));
            addEventListener('unhandledrejection',e=>window.__errs.push('promise: '+e.reason));'ok'`);

  const world = await ev(`(async()=>{const r=await fetch('/mission/world.json?day=${day}');return await r.json()})()`);
  if (!world || !world.props) { fail(tag + ': no world served'); return; }

  for (const p of world.props) {
    await walkTo(p.at);
    const kind = await panelKind();
    if (kind === 'none' || kind === 'tiny') {
      fail(`${tag}: walking to ${p.name} at ${p.at} opened "${kind}", not ${p.puzzle.kind}`);
      return;
    }
    if (kind !== p.puzzle.kind) {
      fail(`${tag}: ${p.name} opened a ${kind}, but Rust says ${p.puzzle.kind}`);
      return;
    }
    if (kind === 'count') {
      await ev(`document.querySelectorAll('.starbtn').forEach(b=>b.click());'ok'`);
    } else if (kind === 'pair') {
      const r = await ev(`(()=>{const bs=[...document.querySelectorAll('.card')];const cs=bs.map(b=>+b.textContent);
        const t=${p.puzzle.target};
        for(let i=0;i<cs.length;i++)for(let j=i+1;j<cs.length;j++)if(cs[i]+cs[j]===t){bs[i].click();bs[j].click();return 'ok';}
        return 'NO PAIR in '+cs+' for '+t;})()`);
      if (r !== 'ok') { fail(tag + ': ' + r); return; }
    } else if (kind === 'more') {
      await ev(`document.querySelectorAll('.socket:not(.filled)').forEach(b=>b.click());'ok'`);
      // clicking a live list mutates it; press whatever is still empty
      for (let k = 0; k < 8; k += 1) {
        const left = await ev(`document.querySelectorAll('.socket:not(.filled)').length`);
        if (!left) break;
        await ev(`document.querySelector('.socket:not(.filled)')?.click();'ok'`);
        await wait(80);
      }
    } else if (kind === 'mix') {
      const { target, soda, vinegar, fart } = p.puzzle;
      if (overfillFirst) {
        // Slam the biggest tap until it goes over, then check it recovers.
        for (let k = 0; k < Math.ceil(target / fart) + 2; k += 1) {
          await ev(`document.querySelector('.tap.fart')?.click();'ok'`);
          await wait(120);
        }
        await wait(1100);
        const after = await ev(`document.querySelector('.tally strong')?.textContent`);
        if (after === null || after === undefined) { fail(tag + ': the tank vanished after fizzing over'); return; }
        if (Number(after) !== 0) fail(`${tag}: the tank read ${after} after going over, not 0`);
      }
      // Now fill it exactly: as many farts as fit, then soda, then vinegar.
      let got = 0;
      const press = async (sel, n) => { await ev(`document.querySelector('${sel}')?.click();'ok'`); got += n; await wait(120); };
      while (got + fart <= target) await press('.tap.fart', fart);
      while (got + soda <= target) await press('.tap.soda', soda);
      while (got + vinegar <= target) await press('.tap.vin', vinegar);
      if (got !== target) { fail(`${tag}: could only reach ${got} of ${target} -- the tank cannot be filled`); return; }
      await wait(800);
    } else if (kind === 'press') {
      await ev(`document.querySelector('.bigred')?.click();'ok'`);
      await wait(1000);
    }
    await wait(900);
  }

  // The rocket should have flown by now.
  for (let k = 0; k < 24; k += 1) {
    if (await ev(`!!document.querySelector('.panel.win')`)) break;
    await wait(500);
  }
  if (!(await ev(`!!document.querySelector('.panel.win')`))) {
    fail(tag + ': the rocket never reached the Moon');
    return;
  }
  const errs = await ev('window.__errs');
  if (errs && errs.length) { fail(tag + ': the page threw -- ' + JSON.stringify(errs)); return; }
  console.log('  ok    ' + tag + ': walked to all five, solved them, and landed on the Moon');
}

console.log('playing the world at ' + BASE);
try {
  for (const day of DAYS) await playWorld(day, false);
  await playWorld(DAYS[0], true);

  // The page must version its assets, or a returning child is pinned to an old
  // script for a year behind immutable caching.
  const html = await (await fetch(BASE + '/mission')).text();
  if (html.includes('v=ASSETS')) fail('/mission ships the literal text "v=ASSETS"');
  for (const m of html.match(/(?:src|href)="(\/[a-z.]+\.(?:js|css)(?:\?v=[^"]*)?)"/g) || []) {
    if (!m.includes('?v=')) fail('/mission asks for ' + m + ' with no version');
  }
} finally {
  try { ws.send(JSON.stringify({ id: ++id, method: 'Browser.close' })); } catch (e) { /* closing anyway */ }
  await wait(400);
  try { proc.kill(); } catch (e) { /* already gone */ }
  try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) { /* best effort */ }
}

if (failures) {
  console.error('\n' + failures + ' problem(s) playing the world');
  process.exit(1);
}
console.log('\nthe world can be played to the Moon (' + (DAYS.length + 1) + ' play-throughs in a real browser)');
process.exit(0);
