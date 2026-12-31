// ===========================================================================
// quest.js -- a world you walk about in, with a rocket to build in it.
//
// Replaces a launch console that the owner looked at and said, in so many
// words, that it was a list of paragraphs and numbers to click on several
// screens. He is right. A four-year-old does not read a heading and consider
// his fuel budget; he drags a person about and pokes things.
//
// So there are no screens here. There is ONE scene. You tap where you want to
// go, the character walks there, and the thing standing on that spot asks for
// something. Solving it changes the world you can see: a part leaves the
// ground and appears on the rocket, the tank fills, the rocket goes.
//
// ## What this file is allowed to decide
//
// Walking, drawing and animating. That is all. `lessons::quest` owns how wide
// the world is, where every prop stands, where the Moon hangs, what each thing
// asks, and the guarantee that every puzzle can be solved -- including that
// the fuel tank can always be finished from wherever it has got to.
//
// The character is the one they built at /make, if they have built one.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  // **The ground is y = 0 and up is negative, everywhere.**
  //
  // The first draft put the ground part-way down a fixed 13-metre box and
  // converted through a `Y()` helper. Two shapes were then written with up as
  // positive and came out pointing through the floor, and on a tall phone the
  // whole thing was letterboxed into a band across the middle with the sky
  // squashed and the dirt filling half the screen.
  //
  // Anchoring on the ground fixes both at once: every shape is written with
  // negative y for up and there is nothing to convert, and resizing moves only
  // the viewBox. How much world you see ACROSS is what decides how big the
  // character looks, so that is the number held fixed; the sky then grows to
  // fill whatever screen it is on, which is the right way round for a game
  // about a rocket.
  const DIRT = 2.6; // metres of ground showing under the horizon
  let VIEW_W = 10;
  let VIEW_H = 9; // recomputed from the element's shape
  const WALK = 5.0; // metres a second

  const s = (name, attrs, ...kids) => {
    const n = document.createElementNS(NS, name);
    for (const k in attrs || {}) if (attrs[k] !== null && attrs[k] !== undefined) n.setAttribute(k, attrs[k]);
    for (const kid of kids.flat()) if (kid) n.append(kid);
    return n;
  };
  const h = (tag, attrs, ...kids) => {
    const n = document.createElement(tag);
    for (const k in attrs || {}) {
      const v = attrs[k];
      if (v === null || v === undefined) continue;
      if (k.startsWith('on') && typeof v === 'function') n.addEventListener(k.slice(2), v);
      else if (k === 'class') n.className = v;
      else n.setAttribute(k, v);
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      n.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    }
    return n;
  };

  // -- the noise ------------------------------------------------------------
  // Lifted wholesale from flap.js: decoded once and replayed from memory,
  // because a fart that arrives after the fart is not a sound effect.
  let audio = null;
  let farts = [];
  async function loadNoises() {
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      audio = new Ctx();
      farts = await Promise.all(
        [0.4, 0.7, 1.0].map(async (p) => audio.decodeAudioData(await (await fetch('/fart.wav?push=' + p)).arrayBuffer()))
      );
    } catch (e) {
      farts = []; // a silent game is still a game
    }
  }
  function parp(n) {
    if (!audio || !farts.length) return;
    if (audio.state === 'suspended') audio.resume();
    const src = audio.createBufferSource();
    src.buffer = farts[Math.min(farts.length - 1, n | 0)];
    src.connect(audio.destination);
    src.start();
  }

  // -- state ----------------------------------------------------------------
  const app = document.getElementById('quest');
  let Q = null;
  const st = {
    at: 0, // where the character is standing
    going: null, // where they are walking to
    got: {}, // which props are done, by index
    fuel: 0, // what is in the tank
    flying: false,
    landed: false,
    open: null, // the prop index whose panel is up
  };
  let svg, world, person, rocket, camX = 0, last = 0;

  const doneCount = () => Object.keys(st.got).length;
  const partsOn = () => Q.props.filter((p, i) => p.part && st.got[i]).length;
  const fuelled = () => st.got[Q.props.findIndex((p) => p.puzzle.kind === 'mix')] === true;
  const ready = () => partsOn() === 3 && fuelled();

  // -- drawing the world ----------------------------------------------------
  function propShape(p, i) {
    const got = !!st.got[i];
    const g = s('g', { class: 'prop ' + p.kind + (got ? ' got' : ''), transform: `translate(${p.at},0)` });
    if (p.kind === 'nose') {
      if (!got) g.append(s('polygon', { points: '-0.6,0 0.6,0 0,-1.5', class: 'part nose' }));
    } else if (p.kind === 'body') {
      if (!got) g.append(s('rect', { x: -0.55, y: -1.6, width: 1.1, height: 1.6, rx: 0.25, class: 'part body' }));
    } else if (p.kind === 'fins') {
      if (!got) {
        g.append(s('polygon', { points: '-0.9,0 -0.1,0 -0.1,-1.0', class: 'part fin' }));
        g.append(s('polygon', { points: '0.9,0 0.1,0 0.1,-1.0', class: 'part fin' }));
      }
    } else if (p.kind === 'chamber') {
      g.append(s('rect', { x: -1.0, y: -2.6, width: 2.0, height: 2.6, rx: 0.3, class: 'tankwall' }));
      g.append(s('rect', { x: -0.75, y: -2.35 + 2.1 * (1 - (got ? 1 : 0)), width: 1.5, height: 2.1 * (got ? 1 : 0), class: 'goo' }));
      g.append(s('rect', { x: -0.18, y: -3.3, width: 0.36, height: 0.8, class: 'pipe' }));
    } else if (p.kind === 'pad') {
      g.append(s('rect', { x: -2.2, y: -0.35, width: 4.4, height: 0.35, class: 'padbase' }));
      rocket = s('g', { class: 'rocket', transform: 'translate(0,0)' });
      g.append(rocket);
      paintRocket();
    }
    // A label floating above, so you can see what a thing is before you get
    // there. Three words, never a sentence -- the sentence waits until you
    // arrive.
    if (!got || p.kind === 'pad') {
      g.append(s('text', { x: 0, y: -3.6, class: 'tag' }, document.createTextNode(p.name)));
    }
    return g;
  }

  // The rocket, which gains a part each time one is found. Missing parts are
  // drawn as a faint dashed outline, so what is left to do is visible from
  // across the world rather than written down anywhere.
  function paintRocket() {
    if (!rocket) return;
    const have = (k) => Q.props.some((p, i) => p.kind === k && st.got[i]);
    const ghost = (k) => (have(k) ? '' : ' ghost');
    const tank = fuelled() ? 1 : 0;
    rocket.replaceChildren(
      s('polygon', { points: '-0.9,-2.0 0,-3.4 0.9,-2.0', class: 'part nose' + ghost('nose') }),
      s('rect', { x: -0.9, y: -2.0, width: 1.8, height: 2.0, rx: 0.2, class: 'part body' + ghost('body') }),
      // the fuel inside the body, which is the only readout in the game
      s('rect', { x: -0.62, y: -0.25 - 1.5 * tank, width: 1.24, height: 1.5 * tank, class: 'goo' }),
      s('polygon', { points: '-1.7,0 -0.9,0 -0.9,-0.9', class: 'part fin' + ghost('fins') }),
      s('polygon', { points: '1.7,0 0.9,0 0.9,-0.9', class: 'part fin' + ghost('fins') })
    );
  }

  function build() {
    svg = s('svg', {
      viewBox: `0 0 ${VIEW_W} ${VIEW_H}`,
      class: 'world',
      role: 'img',
      'aria-label': 'a world with a rocket to build in it',
    });
    // night sky, stars, Moon
    const sky = s('g', { class: 'sky' });
    sky.append(s('rect', { x: -500, y: -200, width: 2000, height: 900, class: 'night' }));
    svg.append(sky);
    const stars = s('g', { class: 'stars' });
    svg.append(stars);
    const moon = s('g', { class: 'moonbox' });
    svg.append(moon);
    world = s('g', { class: 'ground-and-things' });
    svg.append(world);

    world.append(s('rect', { x: -40, y: 0, width: Q.width + 120, height: 90, class: 'dirt' }));
    world.append(s('line', { x1: -40, y1: 0, x2: Q.width + 80, y2: 0, class: 'floor' }));
    for (let i = 0; i < Q.props.length; i += 1) world.append(propShape(Q.props[i], i));

    person = window.cutoutGroup(Q.who);
    world.append(person);

    // Stars: a field in screen space with a touch of parallax, so the sky
    // reads as far away rather than as scenery sliding past at walking pace.
    for (let i = 0; i < 70; i += 1) {
      const a = Math.sin(i * 12.9898) * 43758.5453;
      const b = Math.sin(i * 78.233) * 12345.678;
      stars.append(
        s('circle', {
          cx: (a - Math.floor(a)) * 60,
          cy: -(b - Math.floor(b)) * 40,
          r: 0.03 + (a - Math.floor(a)) * 0.04,
          class: 'star',
        })
      );
    }
    // The Moon's size comes off how much world is visible ACROSS, not off the
    // height. Sized against the height it grew with the screen and ended up
    // looking like a street lamp two fields away rather than the Moon.
    const mr = Q.moon.r * 14;
    moon.append(s('circle', { cx: 0, cy: 0, r: mr, class: 'moon' }));
    moon.append(s('circle', { cx: -mr * 0.3, cy: -mr * 0.25, r: mr * 0.22, class: 'crater' }));
    moon.append(s('circle', { cx: mr * 0.35, cy: mr * 0.3, r: mr * 0.15, class: 'crater' }));
    app.replaceChildren(svg, panelHost, hud);
    measure();
    place();
    addEventListener('resize', () => { measure(); place(); });
  }

  // **How big a metre is, in pixels.**
  //
  // Holding the width fixed made the sky balloon on a tall phone -- the
  // character ended up a thumbnail at the bottom of twenty-eight metres of
  // empty night. Holding the height fixed did the opposite and zoomed in until
  // you could see one prop and nothing else.
  //
  // So neither is held: the SCALE is. A metre is between 34 and 72 pixels,
  // picked so a character is a comfortable thumb-sized thing, and both the
  // width and the height of the world follow from the screen. A phone sees
  // about eight metres across and sixteen up; a laptop sees a street.
  function measure() {
    const r = svg.getBoundingClientRect();
    if (!(r.width > 0 && r.height > 0)) return;
    const px = Math.max(34, Math.min(72, Math.min(r.width / 8, r.height / 15)));
    VIEW_W = r.width / px;
    VIEW_H = r.height / px;
  }

  function place() {
    // The camera keeps them a third of the way in, as flap.js does, and the
    // top of the box is however much sky this screen has room for above the
    // dirt showing under the horizon.
    camX = Math.max(0, Math.min(Math.max(0, Q.width - VIEW_W), st.at - VIEW_W / 3));
    const top = -(VIEW_H - DIRT) + camY;
    svg.setAttribute('viewBox', `${camX} ${top} ${VIEW_W} ${VIEW_H}`);
    const k = Q.tall / (Q.who.height || 2.0);
    person.setAttribute('transform', `translate(${st.at},0) scale(${st.face * k},${k})`);
    svg.querySelector('.stars').setAttribute('transform', `translate(${camX * 0.85},${top * 0.12})`);
    svg.querySelector('.moonbox').setAttribute('transform', `translate(${camX + Q.moon.x * VIEW_W},${top + Q.moon.y * VIEW_H})`);
  }
  let camY = 0;
  st.face = 1;

  // -- walking --------------------------------------------------------------
  function walkTo(x) {
    if (st.flying) return;
    closePanel();
    st.going = Math.max(0.5, Math.min(Q.width - 1, x));
    st.face = st.going < st.at ? -1 : 1;
  }

  function step(now) {
    const dt = Math.min(0.05, (now - last) / 1000 || 0);
    last = now;
    if (st.going !== null) {
      const d = st.going - st.at;
      const move = WALK * dt;
      if (Math.abs(d) <= move) {
        st.at = st.going;
        st.going = null;
        arrived();
      } else {
        st.at += Math.sign(d) * move;
      }
      // a little bob, so walking looks like walking
      place();
      person.setAttribute(
        'transform',
        person.getAttribute('transform') + ` translate(0,${Math.abs(Math.sin(st.at * 3)) * -0.09})`
      );
    }
    requestAnimationFrame(step);
  }

  function arrived() {
    let near = -1;
    for (let i = 0; i < Q.props.length; i += 1) {
      if (Math.abs(Q.props[i].at - st.at) < 1.6) near = i;
    }
    if (near >= 0) openPanel(near);
  }

  // -- the panel ------------------------------------------------------------
  const panelHost = h('div', { class: 'panelhost' });
  const hud = h('div', { class: 'hud' });

  function paintHud() {
    hud.replaceChildren(
      h('span', { class: 'chip' + (partsOn() >= 1 ? ' on' : '') }, '🔺'),
      h('span', { class: 'chip' + (partsOn() >= 2 ? ' on' : '') }, '🟦'),
      h('span', { class: 'chip' + (partsOn() >= 3 ? ' on' : '') }, '🔻'),
      h('span', { class: 'chip' + (fuelled() ? ' on' : '') }, '⛽')
    );
  }

  function closePanel() {
    st.open = null;
    panelHost.replaceChildren();
  }

  function openPanel(i) {
    const p = Q.props[i];
    if (st.got[i]) return;
    if (p.kind === 'pad' && !ready()) {
      return say(partsOn() < 3 ? 'The rocket is not finished.' : 'There is no fuel in it.');
    }
    st.open = i;
    const body = (GESTURES[p.puzzle.kind] || GESTURES.press)(p.puzzle, () => solved(i), p);
    panelHost.replaceChildren(
      h(
        'div',
        { class: 'panel' },
        h('button', { class: 'shut', type: 'button', 'aria-label': 'go back', onclick: closePanel }, '×'),
        h('p', { class: 'ask' }, p.say),
        body
      )
    );
  }

  function say(line) {
    panelHost.replaceChildren(h('div', { class: 'panel tiny' }, h('p', { class: 'ask' }, line)));
    setTimeout(() => { if (panelHost.querySelector('.tiny')) closePanel(); }, 2200);
  }

  function solved(i) {
    st.got[i] = true;
    const p = Q.props[i];
    closePanel();
    if (p.kind === 'pad') return liftoff();
    // redraw the world so the part is gone from the ground and on the rocket
    const old = world.querySelectorAll('.prop')[i];
    if (old) old.replaceWith(propShape(p, i));
    paintRocket();
    paintHud();
    if (p.part) parp(0);
    const left = Q.props.filter((q, k) => q.kind !== 'pad' && !st.got[k]).length;
    say(left ? 'Got it! ' + left + ' more to find.' : 'All done — go to the pad!');
  }

  // -- the gestures ---------------------------------------------------------
  const GESTURES = {};

  // Touch every star. No number to pick: the counting happens out loud.
  GESTURES.count = (z, done) => {
    let hit = 0;
    const row = h('div', { class: 'stars-row' });
    for (let k = 0; k < z.things; k += 1) {
      const b = h('button', {
        class: 'starbtn',
        type: 'button',
        onclick: () => {
          if (b.classList.contains('on')) return;
          b.classList.add('on');
          hit += 1;
          if (hit === z.things) setTimeout(done, 260);
        },
      }, '★');
      row.append(b);
    }
    return row;
  };

  // Two numbers that make the target. Over, and they fall off again.
  GESTURES.pair = (z, done) => {
    const picked = new Set();
    const row = h('div', { class: 'cards' });
    z.cards.forEach((c, k) => {
      const b = h('button', {
        class: 'card',
        type: 'button',
        onclick: () => {
          if (picked.has(k)) { picked.delete(k); b.classList.remove('on'); return; }
          picked.add(k);
          b.classList.add('on');
          let t = 0;
          for (const j of picked) t += z.cards[j];
          if (t === z.target && picked.size >= 2) return setTimeout(done, 250);
          if (t > z.target || picked.size > 2) {
            setTimeout(() => {
              picked.clear();
              for (const n of row.children) n.classList.remove('on');
            }, 320);
          }
        },
      }, String(c));
      row.append(b);
    });
    return row;
  };

  // Put the rest of the fins on: one empty socket per missing fin.
  GESTURES.more = (z, done) => {
    let on = z.has;
    const row = h('div', { class: 'sockets' });
    const redraw = () => {
      row.replaceChildren(
        ...Array.from({ length: z.needs }, (_, k) =>
          h('button', {
            class: 'socket' + (k < on ? ' filled' : ''),
            type: 'button',
            onclick: () => { if (k >= on) { on += 1; redraw(); if (on === z.needs) setTimeout(done, 260); } },
          }, k < on ? '🔻' : '')
        )
      );
    };
    redraw();
    return row;
  };

  // The gas chamber. Three taps of different sizes, a line to stop on, and a
  // fizz over the top if you go past it.
  GESTURES.mix = (z, done) => {
    let got = 0;
    const fill = h('div', { class: 'fill' });
    const read = h('strong', {}, '0');
    const line = h('div', { class: 'line' });
    const glass = h('div', { class: 'glass' }, fill, line);
    const redraw = () => {
      // The line sits at the top of the glass, which IS the target: the glass
      // is drawn as the whole target, so "full" and "on the line" are the same
      // picture and there is nothing to read.
      line.style.bottom = 'calc(100% - 4px)';
      fill.style.height = Math.min(100, (got / z.target) * 100) + '%';
      read.textContent = String(got);
      glass.classList.toggle('full', got === z.target);
    };
    const add = (n, sound) => {
      if (got >= z.target) return;
      got += n;
      if (sound) parp(2);
      if (got > z.target) {
        glass.classList.add('over');
        setTimeout(() => { got = 0; glass.classList.remove('over'); redraw(); }, 700);
      } else if (got === z.target) {
        setTimeout(done, 500);
      }
      redraw();
    };
    redraw();
    return h(
      'div',
      { class: 'mixer' },
      h('div', { class: 'tankrow' }, glass, h('div', { class: 'tally' }, read, h('span', {}, 'of ' + z.target))),
      h(
        'div',
        { class: 'taps' },
        h('button', { class: 'tap soda', type: 'button', onclick: () => add(z.soda) }, h('b', {}, '+' + z.soda), 'soda'),
        h('button', { class: 'tap vin', type: 'button', onclick: () => add(z.vinegar) }, h('b', {}, '+' + z.vinegar), 'vinegar'),
        h('button', { class: 'tap fart', type: 'button', onclick: () => add(z.fart, true) }, h('b', {}, '+' + z.fart), 'fart')
      )
    );
  };

  GESTURES.press = (z, done) =>
    h('div', { class: 'bigrow' }, h('button', { class: 'bigred', type: 'button', onclick: done }, 'GO'));

  // -- liftoff --------------------------------------------------------------
  function liftoff() {
    st.flying = true;
    parp(2);
    const pad = Q.props[4].at;
    st.at = pad - 3.2;
    place();
    const began = performance.now();
    const climb = (now) => {
      const t = (now - began) / 1000;
      const up = 2.2 * t * t; // metres up, accelerating, because rockets do
      rocket.setAttribute('transform', `translate(0,${-up})`);
      camY = -Math.max(0, up - 3);
      place();
      if (up < 46) return requestAnimationFrame(climb);
      st.landed = true;
      arrive();
    };
    requestAnimationFrame(climb);
  }

  function arrive() {
    panelHost.replaceChildren(
      h(
        'div',
        { class: 'panel win' },
        h('p', { class: 'ask big' }, 'On the Moon! 🌕'),
        h(
          'div',
          { class: 'bigrow' },
          h('button', { class: 'bigred', type: 'button', onclick: () => (location.href = '/mission?attempt=' + (attemptOf() + 1)) }, 'again'),
          h('button', { class: 'tap', type: 'button', onclick: () => (location.href = '/make') }, 'change who'),
          h('button', { class: 'tap', type: 'button', onclick: () => (location.href = '/learn') }, 'lessons')
        )
      )
    );
  }

  const attemptOf = () => Number(new URLSearchParams(location.search).get('attempt') || 0) || 0;

  // -- go -------------------------------------------------------------------
  async function start() {
    const q = new URLSearchParams();
    // **Pass the date through.** Every other page on the site takes `?day=` and
    // serves that morning's world, which is what makes the archive free and is
    // the only way to test a world other than today's. Leaving it out meant
    // `/mission?day=2027-08-21` quietly served today -- invisible in a browser,
    // and it made the play-through gate walk to coordinates from another world.
    const here = new URLSearchParams(location.search);
    for (const k of ['day', 'attempt']) if (here.get(k)) q.set(k, here.get(k));
    try {
      const who = localStorage.getItem('supernoobie.who') || '';
      if (who) q.set('c', who);
    } catch (e) {
      /* a locked-down browser just gets the starter character */
    }
    try {
      const res = await fetch('/mission/world.json' + (q.toString() ? '?' + q : ''));
      if (!res.ok) throw new Error('world.json said ' + res.status);
      Q = await res.json();
    } catch (e) {
      app.replaceChildren(h('div', { class: 'panel' }, h('p', { class: 'ask' }, 'No world today: ' + (e.message || e))));
      return;
    }
    st.at = Q.start;
    build();
    paintHud();
    loadNoises();
    // Tap the world to walk there. One control, like the corridor.
    svg.addEventListener('click', (e) => {
      const pt = svg.createSVGPoint();
      pt.x = e.clientX;
      pt.y = e.clientY;
      const w = pt.matrixTransform(svg.getScreenCTM().inverse());
      walkTo(w.x);
    });
    requestAnimationFrame(step);
  }

  start();
})();
