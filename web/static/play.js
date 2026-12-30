// ===========================================================================
// play.js -- the gap.
//
// Set an angle, jump, and fart in mid-air. Nothing here knows any physics:
// `/play/hop.json` returns the whole arc already solved, and this walks along
// it. That is the same arrangement as the character workshop and for the same
// reason -- a second copy of a formula is the bug this project keeps paying
// for.
//
// There is an animation loop, and it is not a simulation. Rust solved the
// throw; the loop only moves somebody along the answer, which is the
// difference between replaying a curve and integrating one.
// ===========================================================================
(function () {
  'use strict';

  const PUFF = 5; // what one fart is worth, in metres a second, straight up

  let shot = null; // the last answer from Rust
  let angle = 45;
  let speed = 9;
  let gap = 4;
  let who = '';
  let flying = null; // { t0, from } while in the air
  let puffed = false;

  const root = document.getElementById('play');

  function h(tag, attrs, ...kids) {
    const n = document.createElement(tag);
    for (const k in attrs || {}) {
      if (k === 'class') n.className = attrs[k];
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), attrs[k]);
      else if (attrs[k] !== null && attrs[k] !== undefined)
        n.setAttribute(k, attrs[k]);
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      n.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    }
    return n;
  }

  async function solve(extra) {
    const p = new URLSearchParams({ angle: angle, speed: speed, gap: gap });
    if (who) p.set('c', who);
    p.set('p', PUFF);
    if (extra !== undefined && extra !== null) p.set('puff', extra);
    const r = await fetch('/play/hop.json?' + p.toString());
    if (!r.ok) throw new Error('hop.json said ' + r.status);
    return r.json();
  }

  // ---- drawing ------------------------------------------------------------
  //
  // The ledges, the pit, the arc and the flyer all live in gap.js, because
  // the aiming round inside a lesson draws exactly the same picture and two
  // copies of it would drift apart within a week.

  function paint(at) {
    const box = document.querySelector('.stage');
    if (box) box.replaceChildren(window.drawGap(shot, at === undefined ? 0 : at));
  }

  // ---- the throw ----------------------------------------------------------

  function go() {
    if (flying) return;
    puffed = false;
    flying = { t0: performance.now() };
    step();
  }

  function step() {
    if (!flying) return;
    const at = (performance.now() - flying.t0) / 1000;
    if (at >= shot.lands) {
      flying = null;
      paint(shot.lands);
      say(
        shot.clears
          ? 'across. ' + shot.range.toFixed(1) + ' metres.'
          : 'into the pit — ' + shot.range.toFixed(1) + ' of ' + shot.gap.toFixed(1),
        shot.clears,
      );
      return;
    }
    paint(at);
    requestAnimationFrame(step);
  }

  // A fart in mid-air. Rust is asked for the WHOLE throw again, with the puff
  // in it, and the flight carries on at the same moment -- so the arc that
  // appears is the real one and not a patch over the old one.
  async function puff() {
    if (!flying || puffed) return;
    const at = (performance.now() - flying.t0) / 1000;
    // Whether a tap counts is the server's to say -- see the note in main.rs.
    // Asking and reading `puffedAt` back beats keeping a second copy of the
    // rule here that could drift away from the one that matters.
    puffed = true;
    try {
      const next = await solve(at);
      if (next.puffedAt == null) {
        puffed = false;
        say('not yet \u2014 wait until you stop going up', true);
        return;
      }
      shot = next;
      say('pfff', true);
    } catch (e) {
      /* keep flying on the old arc rather than dropping them */
    }
  }

  function say(words, good) {
    const box = document.querySelector('.said');
    if (!box) return;
    box.textContent = words;
    box.style.color = good === false ? 'var(--wrong)' : 'var(--key)';
  }

  // ---- knobs --------------------------------------------------------------

  async function set(what, v) {
    if (flying) return;
    if (what === 'angle') angle = Math.max(5, Math.min(85, v));
    if (what === 'speed') speed = Math.max(4, Math.min(14, v));
    if (what === 'gap') gap = Math.max(1, v);
    shot = await solve();
    angle = shot.angle;
    speed = shot.speed;
    gap = shot.gap;
    build();
  }

  function row(word, what, value, stepBy, shown) {
    return h(
      'div',
      { class: 'knob' },
      h('span', { class: 'word' }, word),
      h(
        'button',
        { type: 'button', 'aria-label': 'less ' + word, onclick: () => set(what, value - stepBy) },
        '\u2212',
      ),
      h('span', { class: 'reading' }, shown),
      h(
        'button',
        { type: 'button', 'aria-label': 'more ' + word, onclick: () => set(what, value + stepBy) },
        '+',
      ),
    );
  }

  function build() {
    root.replaceChildren(
      h('h1', {}, 'the gap'),
      h(
        'p',
        { class: 'sub' },
        'Jump across. You can fart once, but not on the way up — so tap at the top. ' +
          'One angle goes further than all the others, and nobody is going to tell you which.',
      ),
      h('div', { class: 'stage', onclick: puff }),
      h(
        'div',
        { class: 'knobs' },
        row('angle', 'angle', angle, 5, angle.toFixed(0) + '\u00b0'),
        row('push', 'speed', speed, 1, speed.toFixed(0)),
        row('the gap', 'gap', gap, 0.5, gap.toFixed(1) + ' m'),
      ),
      h(
        'div',
        { class: 'doings' },
        h('button', { type: 'button', class: 'keep', onclick: go }, 'jump'),
        h('a', { href: '/make' }, 'change who'),
        h('a', { href: '/' }, 'back'),
      ),
      h('p', { class: 'said' }, ''),
    );
    paint(0);
  }

  async function start() {
    const q = new URLSearchParams(location.search);
    who = q.get('c') || '';
    if (!who) {
      try {
        who = localStorage.getItem('supernoobie.who') || '';
      } catch (e) {
        /* fine */
      }
    }
    try {
      shot = await solve();
      angle = shot.angle;
      speed = shot.speed;
      gap = shot.gap;
      build();
    } catch (e) {
      root.replaceChildren(h('p', { class: 'waiting' }, 'no ground to stand on — reload'));
    }
  }

  start();
})();
