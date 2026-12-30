// ===========================================================================
// flap.js -- the corridor.
//
// This page is the one place on the site where the browser does the physics
// rather than being handed an answer, and it is worth being clear about why.
// Everywhere else a round trip is invisible: you set an angle, you press
// jump, Rust solves the throw and sends the arc. Here the player changes the
// answer several times a second, and no round trip is invisible at that rate.
//
// So the engine came to the browser instead. `/engine.wasm` is `physics`
// compiled for wasm32 -- the SAME `Hop`, the SAME `Corridor` -- not a
// JavaScript copy of it. This file contains no gravity, no impulse, no
// collision rule and no level generator. It asks and it draws.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  const AHEAD = 16; // how much corridor you can see at once, in metres
  // How tall the flier is drawn and how deep a wall is are BOTH the
  // corridor's, not this file's. A wall used to be drawn 1.1 wide here while
  // Rust tested an infinitely thin line at its leading edge, so you could fly
  // through the corner of one you could plainly see and live.
  let TALL = 1.8;
  let THICK = 1.1;

  function s(name, attrs) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  }
  function h(tag, attrs, ...kids) {
    const n = document.createElement(tag);
    for (const k in attrs || {}) {
      if (k === 'class') n.className = attrs[k];
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), attrs[k]);
      else n.setAttribute(k, attrs[k]);
    }
    for (const kid of kids) n.append(kid);
    return n;
  }

  // -- the noise ------------------------------------------------------------
  // Decoded once and replayed from memory, because a fart that arrives after
  // the fart is not a sound effect, it is a rumour.
  let audio = null;
  let farts = [];
  async function loadNoises() {
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      audio = new Ctx();
      farts = await Promise.all(
        [0.45, 0.7, 0.95].map(async (p) => {
          const bytes = await (await fetch('/fart.wav?push=' + p)).arrayBuffer();
          return await audio.decodeAudioData(bytes);
        }),
      );
    } catch (e) {
      farts = []; // a silent game is still a game
    }
  }
  function parp(n) {
    if (!audio || !farts.length) return;
    if (audio.state === 'suspended') audio.resume();
    const src = audio.createBufferSource();
    src.buffer = farts[Math.min(farts.length - 1, n)];
    src.connect(audio.destination);
    src.start();
  }

  // -- the page -------------------------------------------------------------
  const where = document.getElementById('flap');
  const qs = new URLSearchParams(location.search);
  const seed = Math.max(0, Math.floor(Number(qs.get('seed')) || Math.floor(Math.random() * 99999)));

  const sky = h('div', { class: 'sky' });
  const score = h('span', { class: 'big' }, '0');
  const best = h('span', {}, '0');
  const saying = h('p', { class: 'saying' }, 'tap, or press space');

  where.append(
    h('h1', {}, 'the corridor'),
    h(
      'p',
      { class: 'sub' },
      'One control, and it is a fart. It does not set how fast you are going up \u2014 it ' +
        'ADDS to it. Two in a row is twice as much, which is how most people meet the ceiling.',
    ),
    sky,
    h(
      'div',
      { class: 'tally' },
      h('span', { class: 'word' }, 'walls'),
      score,
      h('span', { class: 'word' }, 'best'),
      best,
    ),
    saying,
    h(
      'div',
      { class: 'knobs' },
      h('button', { type: 'button', class: 'keep', onclick: () => begin() }, 'again'),
      h('button', { type: 'button', onclick: () => (location.href = '/make') }, 'change who'),
      h('button', { type: 'button', onclick: () => (location.href = '/noise') }, 'the noise desk'),
      h('button', { type: 'button', onclick: () => (location.href = '/learn') }, 'back'),
    ),
  );

  // -- the engine -----------------------------------------------------------
  let E = null;
  let level = null;
  let svg = null;
  let person = null;
  let cloud = null;
  let state = 'waiting';
  let began = 0;
  let last = 0;
  let puffs = 0;
  let cloudAt = -9;
  let record = Number(localStorage.getItem('supernoobie.corridor') || 0);
  best.textContent = record;

  function frame() {
    const [floor, ceiling] = [level.floor, level.ceiling];
    svg = s('svg', {
      viewBox: `0 0 ${AHEAD} ${ceiling - floor}`,
      class: 'corridor',
      role: 'img',
      'aria-label': 'a corridor with walls to fly through',
    });
    const Y = (y) => ceiling - y;

    // Two slabs per wall: the floor side and the ceiling side. The hole
    // between them is the only way through, and both come from Rust.
    const walls = s('g', {});
    for (const w of level.walls) {
      walls.appendChild(s('rect', { x: w.at, y: Y(w.low), width: THICK, height: w.low - floor, class: 'wall' }));
      walls.appendChild(s('rect', { x: w.at, y: Y(ceiling), width: THICK, height: ceiling - w.high, class: 'wall' }));
    }
    svg.appendChild(walls);

    cloud = s('g', {});
    svg.appendChild(cloud);

    person = window.cutoutGroup(level.who);
    svg.appendChild(person);
    sky.replaceChildren(svg);
  }

  function draw(t) {
    const [floor, ceiling] = [level.floor, level.ceiling];
    const Y = (y) => ceiling - y;
    const x = E.flap_x(t);
    const y = E.flap_y(t);
    const rise = E.flap_rise(t);

    // The camera: they sit a third of the way in, so there is room to read
    // what is coming without losing where they are.
    // A quarter behind, three quarters ahead: enough room to read what is
    // coming without losing sight of where they are.
    svg.setAttribute('viewBox', `${x - AHEAD / 4} 0 ${AHEAD} ${ceiling - floor}`);

    const tilt = Math.max(-50, Math.min(50, (-Math.atan2(rise, level.across) * 180) / Math.PI));
    person.setAttribute(
      'transform',
      `translate(${x},${Y(y)}) rotate(${tilt}) scale(${TALL / level.who.height})`,
    );

    // The cloud: the frame that matches how old the fart is, placed at the
    // vent. Every number in it was worked out in Rust.
    const age = t - cloudAt;
    const frames = level.who.puff || [];
    if (age >= 0 && age < 0.42 && frames.length) {
      const k = Math.min(frames.length - 1, Math.floor((age / 0.42) * frames.length));
      const [vx, vy] = level.who.vent || [0, 0];
      const k2 = TALL / level.who.height;
      cloud.replaceChildren(
        ...frames[k].map(([dx, dy, r]) =>
          s('circle', { cx: x + (vx + dx) * k2, cy: Y(y + (vy + dy) * k2), r: r * k2, class: 'blob' }),
        ),
      );
    } else if (cloud.childNodes.length) {
      cloud.replaceChildren();
    }
  }

  function tick(now) {
    if (state !== 'flying') return;
    const t = (now - began) / 1000;
    const fate = E.flap_fate(last, t);
    last = t;
    draw(t);
    const got = E.flap_score(t);
    score.textContent = got;
    if (fate !== 0) return done(fate, got);
    if (got >= level.walls.length) return done(0, got);
    requestAnimationFrame(tick);
  }

  function done(fate, got) {
    state = 'over';
    if (got > record) {
      record = got;
      best.textContent = record;
      localStorage.setItem('supernoobie.corridor', String(record));
    }
    saying.textContent =
      fate === 3
        ? 'into the ceiling. Farts add up \u2014 two close together is twice as much lift.'
        : fate === 2
          ? 'into the floor. One more, a little sooner.'
          : fate === 1
            ? 'into a wall.'
            : 'all the way through. Nobody said it was long.';
  }

  function begin() {
    E.flap_level(seed, level.walls.length);
    puffs = 0;
    cloudAt = -9;
    last = 0;
    began = performance.now();
    state = 'flying';
    score.textContent = '0';
    saying.textContent = 'tap to fart';
    requestAnimationFrame(tick);
  }

  function go() {
    if (state === 'flying') {
      const t = (performance.now() - began) / 1000;
      E.flap_puff(t, E.flap_push());
      // The page does not keep its own tally. It asks whether the engine took
      // the fart, and only then makes a noise about it.
      const now = E.flap_puffs();
      if (now > puffs) {
        puffs = now;
        cloudAt = t;
        parp(1);
      }
    } else {
      begin();
    }
  }

  sky.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    go();
  });
  window.addEventListener('keydown', (e) => {
    if (e.code === 'Space' || e.code === 'ArrowUp') {
      e.preventDefault();
      go();
    }
  });

  (async function start() {
    const who = localStorage.getItem('supernoobie.who') || '';
    try {
      level = await (await fetch(`/flap/level.json?seed=${seed}&walls=30&c=${encodeURIComponent(who)}`)).json();
    } catch (e) {
      saying.textContent = 'could not fetch the corridor. Reload?';
      return;
    }
    try {
      const bytes = await (await fetch('/engine.wasm')).arrayBuffer();
      // No import object: the module asks the browser for nothing at all.
      E = (await WebAssembly.instantiate(bytes)).instance.exports;
    } catch (e) {
      // Almost always one thing: a Content-Security-Policy whose `script-src`
      // has no `'wasm-unsafe-eval'`. Compiling WebAssembly counts as eval to
      // a browser, and the site this runs on sets a policy that the machine
      // it was written on does not -- so it worked everywhere it was tested
      // and nowhere it was served.
      //
      // Say so, on the page, rather than leaving an empty box. A blank frame
      // and a silent console is the worst way for a page to be broken.
      sky.remove();
      saying.textContent =
        'The engine could not start: this site\u2019s content policy blocks WebAssembly. ' +
        'It needs \u2018wasm-unsafe-eval\u2019 in script-src. The gap at /play still works.';
      return;
    }
    E.flap_level(seed, level.walls.length);
    // Straight from the engine, so the drawing and the rule cannot drift.
    TALL = 2 * E.flap_half_h();
    THICK = E.flap_thick();
    frame();
    draw(0);
    loadNoises();
    saying.textContent = 'tap the picture, or press space';
  })();
})();
