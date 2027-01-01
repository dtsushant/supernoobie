// ===========================================================================
// quest.js -- a world with height and depth, gathered by jumping about in it.
//
// ## Three corrections, all from the owner, all worth keeping
//
// 1. A launch console: *"its a list of reading long paragraph and clicking on
//    no. on several screen."* So it became a world you walk about.
// 2. *"instead of clicking it maybe moves around to get collect the number
//    from the surroundings."* Walking up to a thing and having a panel open
//    is still clicking a number, so the panels went and everything became
//    something you gather by walking over it.
// 3. *"The game needs up down arrow or wasd to move around space to fart and
//    jump, the current is a 2d layout, lets try to bring the 3d aspect, for
//    now jump across multiple platform to collect items."*
//
// So the world now has two axes it did not have.
//
// **Height.** The cards and the spare fins sit on ledges, and getting to one
// is a jump. That is a better question than it sounds: choosing which two
// cards make seven is now choosing which two platforms to jump to, so the
// arithmetic is the route rather than a thing you answer about the route.
//
// **Depth.** Three lanes, changed with up and down. Not free movement in two
// dimensions -- a four-year-old steering in a plane while also jumping is a
// child wedged in a corner -- but three is enough for a world to have a front
// and a behind.
//
// ## The perspective is real
//
// Each lane is drawn through an actual pinhole divide, `D / (D + z)`, about
// the camera's eye: the same division as `render3.rs`, which is the whole of
// perspective and the thing every other awkwardness in 3-D follows from.
// Lanes are painted far to near, which is the painter's algorithm. It is one
// multiply per lane and it is not a fake.
//
// ## What this file is allowed to decide
//
// Drawing, and which key does what. **Not the physics**: `g`, the jump, what
// a fart adds and how many you get all arrive in the JSON from
// `lessons::quest`, which used them to prove every ledge can be reached --
// and `web` cross-checks that arithmetic against `physics::hop::Hop`. The
// update below is `y += v dt - g dt^2 / 2` and `v -= g dt`, which is *exact*
// for constant acceleration, so this is the same physics and not a lookalike.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  // The ground is y = 0 and up is NEGATIVE on screen, positive in the world.
  // Screen y is `-worldY` and the conversion happens only where a transform
  // is written, never inside the physics.
  // How much ground shows below the floor line. It is what lifts the world
  // clear of the thumb pad: the player's feet must never be under your thumb.
  const DIRT = 3.0;
  let VIEW_W = 10;
  let VIEW_H = 9;
  // How close to pick a thing up arrives in `move.grab` from Rust, because
  // it is the number that decides whether a ledge carrying a card still has
  // somewhere clear to land on the way past.
  const NEAR = 1.4; // how close for a place to notice you
  const EYE = 2.4; // camera eye height, metres
  const DEPTH = 15.0; // how far the camera stands back from the middle lane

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
  const txt = (t) => document.createTextNode(String(t));

  // -- noises ---------------------------------------------------------------
  //
  // Every one of these is SYNTHESISED by `sound::kit` from a strength, not
  // recorded: "a ball dropped from a table and one nudged off a step make the
  // same event and must not make the same noise, or the ear learns to ignore
  // both." Fetched once, decoded once, replayed from memory -- a sound that
  // arrives after the thing that caused it is not a sound effect.
  let audio = null;
  const heard = new Map();
  const WANTED = [
    ['fart', '/fart.wav?push=0.45'],
    ['fart2', '/fart.wav?push=0.75'],
    ['fart3', '/fart.wav?push=1.0'],
    ['land', '/sfx/bounce.wav?strength=0.45'],
    ['thud', '/sfx/bounce.wav?strength=0.9'],
    ['take', '/sfx/tap.wav'],
    ['gave', '/sfx/home.wav'],
    ['nope', '/sfx/cut.wav'],
    ['step', '/sfx/step.wav'],
  ];
  async function loadNoises() {
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      audio = new Ctx();
      await Promise.all(
        WANTED.map(async ([name, url]) => {
          try {
            const buf = await (await fetch(url)).arrayBuffer();
            heard.set(name, await audio.decodeAudioData(buf));
          } catch (e) {
            /* one missing noise is not a broken game */
          }
        })
      );
    } catch (e) {
      /* a silent game is still a game */
    }
  }
  function noise(name, gain) {
    if (!audio || st.muted || !heard.has(name)) return;
    if (audio.state === 'suspended') audio.resume();
    const src = audio.createBufferSource();
    src.buffer = heard.get(name);
    const g = audio.createGain();
    g.gain.value = gain === undefined ? 1 : gain;
    src.connect(g);
    g.connect(audio.destination);
    src.start();
  }

  // -- state ----------------------------------------------------------------
  const app = document.getElementById('quest');
  let Q = null;
  let P = null; // the movement constants, from Rust
  const st = {
    at: 0,
    y: 0, // height above the floor
    vy: 0,
    lane: 1,
    face: 1,
    footing: null, // the ledge underfoot, null for the floor, false for air
    farts: 0, // farts left before the feet are down again
    going: null, // a tapped destination, for touch
    got: {},
    // In the order taken. Each entry is `{pocket, worth, item}` -- `item` so
    // putting one back knows exactly what to put back, and where.
    carry: [],
    items: [],
    on: null,
    tank: 0,
    flying: false,
    muted: false,
    music: false,
  };
  const keys = Object.create(null);
  let svg, world, laneG = [], person, rocket, camX = 0, camY = 0, last = 0;

  // **What you are carrying is an ordered, numbered set.**
  //
  // The owner, 1 Jan: *"lets collect ordered and numbered set, shift to grab
  // the item and shift do drop it."* It used to be a bag per kind with the
  // order thrown away, which made "put the last one back" impossible to say.
  // Now it is one list in the order things were taken: first, second, third.
  // That is a better thing to show a child anyway -- an ordinal beside a
  // cardinal beside a running total, all of it the same three objects.
  const held = (k) => st.carry.reduce((a, c) => (c.pocket === k ? a + c.worth : a), 0);
  const pocketOf = (k) => st.carry.filter((c) => c.pocket === k).map((c) => c.worth);

  // **The job in hand**: the first place that is not finished.
  //
  // The owner, 1 Jan: *"its still not on a stage where the kid could
  // understand what to do, even i have to look around."* Everything below --
  // the shut gates, the dimming, the pointer -- is one answer to that, and all
  // of it is computed from this index. A world where anything could be done
  // next is a world where a four-year-old does nothing.
  const job = () => {
    for (let i = 0; i < Q.props.length; i += 1) if (!st.got[i]) return i;
    return Q.props.length - 1;
  };

  // Whether a thing still matters. Something already gathered, or belonging to
  // a leg that is over, is scenery.
  const wanted = (it) => it.stage === job() && !it.gone;

  // The barrier you cannot yet pass, if there is one.
  const shut = () => {
    for (const g of Q.gates) if (!st.got[g.after]) return g;
    return null;
  };
  const partsOn = () => Q.props.filter((p, i) => p.part && st.got[i]).length;
  const fuelled = () => Q.props.some((p, i) => p.fills && st.got[i]);
  const ready = () => partsOn() === 3 && fuelled();
  const grounded = () => st.footing !== false;
  const walking = () => !!(keys.ArrowLeft || keys.ArrowRight || keys.KeyA || keys.KeyD || st.going !== null);

  // -- a quantity, the one way one is ever drawn ---------------------------
  function tally(n, lit, cls, per) {
    per = per || 5;
    const g = s('g', { class: 'tally ' + (cls || '') });
    const gap = 0.24;
    g.append(s('text', { x: 0, y: -0.3, class: 'numeral' }, txt(n)));
    for (let i = 0; i < n; i += 1) {
      const row = Math.floor(i / per);
      const inRow = Math.min(per, n - row * per);
      g.append(
        s('circle', {
          cx: (i % per) * gap - ((inRow - 1) * gap) / 2,
          cy: 0.12 + row * gap,
          r: 0.082,
          class: 'pip' + (i < lit ? ' lit' : ''),
        })
      );
    }
    return g;
  }

  function starPoints(r) {
    const p = [];
    for (let i = 0; i < 10; i += 1) {
      const a = (Math.PI / 5) * i - Math.PI / 2;
      const rr = i % 2 ? r * 0.45 : r;
      p.push(`${(Math.cos(a) * rr).toFixed(3)},${(Math.sin(a) * rr).toFixed(3)}`);
    }
    return p.join(' ');
  }

  // -- the loose things -----------------------------------------------------
  function itemShape(it) {
    const outer = s('g', { class: 'item ' + it.look, transform: `translate(${it.at},${-it.up})` });
    // **The bob goes on an inner group, and this is not fussiness.**
    //
    // In SVG a CSS `transform` *replaces* the `transform` attribute rather
    // than composing with it. Animating the outer group therefore throws away
    // `translate(at, -up)` for the whole keyframe, and every lit item lands on
    // the world origin -- which is exactly what the first screenshot showed:
    // nine stars stacked in a heap in the corner and an arrow pointing at
    // nothing. One group holds the position, another does the moving.
    const g = s('g', { class: 'bobber' });
    outer.append(g);
    // **Only the job in hand is lit.** Everything belonging to a leg that is
    // finished, or to one that has not started, is scenery -- and scenery that
    // looks like a thing to collect is the reason he had to look around.
    if (!wanted(it)) outer.classList.add('past');
    if (it.look === 'star') {
      g.append(s('polygon', { points: starPoints(0.3), class: 'starshape' }));
    } else if (it.look === 'card') {
      g.append(s('rect', { x: -0.52, y: -1.0, width: 1.04, height: 1.6, rx: 0.12, class: 'cardface' }));
      const t = tally(it.worth, it.worth, 'oncard', 3);
      t.setAttribute('transform', 'translate(0,-0.42) scale(0.86)');
      g.append(t);
    } else if (it.look === 'fin') {
      g.append(s('polygon', { points: '-0.45,0 0.45,0 0.2,-0.5', class: 'finshape' }));
    } else {
      const wide = 0.5 + it.worth * 0.06;
      const high = wide * 1.1;
      g.append(s('path', { d: `M${-wide},0 Q0,${-high * 2} ${wide},0 Z`, class: 'mound ' + it.look }));
      if (it.look === 'vinegar') g.append(s('rect', { x: -0.14, y: -high - 0.5, width: 0.28, height: 0.5, rx: 0.07, class: 'bottle' }));
      if (it.look === 'fart') g.append(s('circle', { cx: 0, cy: -high - 0.3, r: 0.22, class: 'puffmark' }));
      const t = tally(it.worth, it.worth, 'onpile');
      t.setAttribute('transform', `translate(0,${-high - 2.1})`);
      g.append(t);
    }
    return outer;
  }

  // **A shut gate, which a child reads without being told.**
  //
  // Posts, a barred bar across, and a padlock. Open, it lifts above head
  // height and stays drawn, because a gate you walked through and that then
  // vanished teaches nothing -- seeing the one you opened behind you is how
  // the road reads as progress rather than as scenery changing.
  function gateShape(g, open) {
    const grp = s('g', { class: 'gate' + (open ? ' open' : ''), transform: `translate(${g.at},0)` });
    grp.dataset.at = g.at;
    const H = 3.4;
    grp.append(s('rect', { x: -1.05, y: -H, width: 0.3, height: H, rx: 0.08, class: 'gatepost' }));
    grp.append(s('rect', { x: 0.75, y: -H, width: 0.3, height: H, rx: 0.08, class: 'gatepost' }));
    const bar = s('g', { class: 'gatebar', transform: `translate(0,${open ? -H - 1.0 : 0})` });
    for (let i = 0; i < 3; i += 1) {
      bar.append(s('rect', { x: -0.95, y: -0.75 - i * 0.95, width: 1.9, height: 0.42, rx: 0.1, class: 'gateslat' }));
    }
    grp.append(bar);
    if (!open) {
      // The lock, and under it the thing that opens it: the same pips the
      // place itself is showing, so a child can see the gate and the job as
      // one picture without walking between them.
      const lock = s('g', { class: 'gatelock', transform: 'translate(0,-2.0)' });
      lock.append(s('path', { d: 'M-0.18,-0.1 A0.18,0.2 0 0 1 0.18,-0.1', class: 'shackle' }));
      lock.append(s('rect', { x: -0.26, y: -0.1, width: 0.52, height: 0.44, rx: 0.1, class: 'lockbody' }));
      grp.append(lock);
    }
    return grp;
  }

  function ledgeShape(l) {
    const g = s('g', { class: 'ledge', transform: `translate(${l.at},${-l.top})` });
    // Stubs, not posts to the ground. Legs drawn all the way down turn a
    // world with eight ledges in it into a thicket of dashed lines with the
    // player somewhere behind them.
    const legs = Math.max(2, Math.round(l.wide / 1.4));
    const deep = Math.min(0.9, l.top * 0.45);
    for (let k = 0; k < legs; k += 1) {
      const x = 0.25 + (k * (l.wide - 0.5)) / Math.max(1, legs - 1);
      g.append(s('line', { x1: x, y1: 0, x2: x, y2: deep, class: 'ledgeleg' }));
    }
    g.append(s('rect', { x: 0, y: -0.26, width: l.wide, height: 0.26, rx: 0.08, class: 'ledgetop' }));
    return g;
  }

  // -- the places -----------------------------------------------------------
  const TOP = { nose: 1.5, body: 1.6, fins: 1.0, chamber: 3.4, pad: 3.5 };

  function propShape(p, i) {
    const got = !!st.got[i];
    const now = i === job();
    // The place you are working for pulses; the rest stand back.
    const g = s('g', {
      class: 'prop ' + p.kind + (got ? ' got' : '') + (now ? ' now' : ' past'),
      transform: `translate(${p.at},0)`,
      'data-prop': i,
    });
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
      const fill = Math.min(1, st.tank / p.wants) * 2.1;
      g.append(s('rect', { x: -0.75, y: -0.25 - fill, width: 1.5, height: fill, class: 'goo' }));
      g.append(s('rect', { x: -0.18, y: -3.3, width: 0.36, height: 0.8, class: 'pipe' }));
    } else if (p.kind === 'pad') {
      g.append(s('rect', { x: -2.2, y: -0.35, width: 4.4, height: 0.35, class: 'padbase' }));
      rocket = s('g', { class: 'rocket', transform: 'translate(0,0)' });
      g.append(rocket);
      paintRocket();
    }
    if (!got && p.wants > 0) {
      const lit = p.fills ? st.tank : held(p.takes);
      const y = -(TOP[p.kind] + 0.95);
      // Just told "not enough": the slots still dark are the answer, so they
      // are the thing that moves. No new symbol -- a child who has read this
      // tally once already knows what an unlit dot means.
      const asks = st.short && st.short.prop === i && performance.now() < st.short.until ? ' asks' : '';
      if (p.fitted > 0) {
        const f = tally(p.fitted, p.fitted, 'already');
        f.setAttribute('transform', `translate(-0.95,${y}) scale(0.82)`);
        g.append(f);
        const t = tally(p.wants, Math.min(lit, p.wants), 'wants' + asks);
        t.setAttribute('transform', `translate(0.6,${y})`);
        g.append(t);
      } else {
        const t = tally(p.wants, Math.min(lit, p.wants), 'wants' + asks);
        t.setAttribute('transform', `translate(0,${y})`);
        g.append(t);
      }
    }
    if (!got || p.kind === 'pad') {
      g.append(s('text', { x: 0, y: -(TOP[p.kind] + 1.95), class: 'tag' }, txt(p.name)));
    }
    return g;
  }

  function paintRocket() {
    if (!rocket) return;
    const have = (k) => Q.props.some((p, i) => p.kind === k && st.got[i]);
    const ghost = (k) => (have(k) ? '' : ' ghost');
    const tank = fuelled() ? 1 : 0;
    rocket.replaceChildren(
      s('polygon', { points: '-0.9,-2.0 0,-3.4 0.9,-2.0', class: 'part nose' + ghost('nose') }),
      s('rect', { x: -0.9, y: -2.0, width: 1.8, height: 2.0, rx: 0.2, class: 'part body' + ghost('body') }),
      s('rect', { x: -0.62, y: -0.25 - 1.5 * tank, width: 1.24, height: 1.5 * tank, class: 'goo' }),
      s('polygon', { points: '-1.7,0 -0.9,0 -0.9,-0.9', class: 'part fin' + ghost('fins') }),
      s('polygon', { points: '1.7,0 0.9,0 0.9,-0.9', class: 'part fin' + ghost('fins') })
    );
  }

  // Everything that lives in a lane, repainted. Far lanes first, so nearer
  // ones draw over them -- the painter's algorithm, which is all the depth
  // sorting a world of three flat lanes needs.
  function paintLanes() {
    for (let n = 0; n < P.lanes; n += 1) {
      const g = laneG[n];
      g.replaceChildren();
      g.append(s('rect', { x: -40, y: 0, width: Q.width + 120, height: 90, class: 'dirt' }));
      g.append(s('line', { x1: -40, y1: 0, x2: Q.width + 80, y2: 0, class: 'floor' }));
      for (const l of Q.ledges) if (l.lane === n) g.append(ledgeShape(l));
      for (let i = 0; i < Q.props.length; i += 1) if (Q.props[i].lane === n) g.append(propShape(Q.props[i], i));
      for (const it of st.items) if (!it.gone && it.lane === n) g.append(itemShape(it));
      // The barrier spans the depth, so it is drawn in every lane.
      for (const gate of Q.gates) g.append(gateShape(gate, !!st.got[gate.after]));
      if (n === st.lane) g.append(person);
    }
  }

  // **Where to go next, pointed at.**
  //
  // The whole of *"even i have to look around"* in one arrow. It points at the
  // nearest thing the job in hand still needs; once you are carrying enough,
  // it swings round and points at the place that wants it. A chevron at the
  // edge of the screen while the target is off-screen, and a bobbing arrow
  // over the thing itself once it is in view.
  //
  // No words, and nothing to press. A four-year-old follows an arrow.
  function target() {
    const i = job();
    const p = Q.props[i];
    if (!p) return null;
    if (p.takes === 'nothing') return { at: p.at, up: TOP[p.kind] + 0.6, kind: 'place' };
    // Carrying what it asked for? Then the answer is the place.
    const carrying = p.fills ? held('fuel') + st.tank : held(p.takes);
    if (carrying >= p.wants && !p.fills) return { at: p.at, up: TOP[p.kind] + 0.6, kind: 'place' };
    if (p.fills && st.tank + held('fuel') >= p.wants) return { at: p.at, up: TOP[p.kind] + 0.6, kind: 'place' };
    // Otherwise the nearest thing it still needs.
    let best = null;
    for (const it of st.items) {
      if (!wanted(it)) continue;
      const d = Math.abs(it.at - st.at);
      // Clear of the thing itself. A card stands 1.6m tall on its ledge, so
      // an arrow half a metre above its origin sits across the numeral it is
      // meant to be drawing the eye to.
      const over = it.look === 'card' ? 1.75 : it.pile ? 1.3 : 0.85;
      if (!best || d < best.d) best = { at: it.at, up: it.up + over, kind: 'thing', d };
    }
    return best || { at: p.at, up: TOP[p.kind] + 0.6, kind: 'place' };
  }

  let pointer = null;
  function paintPointer() {
    if (!pointer) return;
    const t = target();
    if (!t || st.flying) {
      pointer.setAttribute('opacity', '0');
      return;
    }
    const left = camX + 1.2;
    const right = camX + VIEW_W - 1.2;
    const offLeft = t.at < left;
    const offRight = t.at > right;
    pointer.setAttribute('opacity', '1');
    if (offLeft || offRight) {
      // Off screen: a chevron pinned to the edge, pointing the way to walk.
      const x = offLeft ? left : right;
      const y = -(DIRT < VIEW_H ? VIEW_H * 0.42 : 2);
      pointer.setAttribute('transform', `translate(${x},${y}) rotate(${offLeft ? 180 : 0})`);
      pointer.firstChild.setAttribute('class', 'pointarrow edge');
    } else {
      // On screen: bobbing just above the thing itself, pointing down at it.
      const bob = Math.sin(performance.now() / 260) * 0.18;
      pointer.setAttribute('transform', `translate(${t.at},${-t.up - 0.5 + bob}) rotate(90)`);
      pointer.firstChild.setAttribute('class', 'pointarrow at ' + t.kind);
    }
  }

  // -- the pocket -----------------------------------------------------------
  const hud = h('div', { class: 'hud' });

  function paintHud() {
    const kids = [
      h('span', { class: 'chip' + (partsOn() >= 1 ? ' on' : '') }, '🔺'),
      h('span', { class: 'chip' + (partsOn() >= 2 ? ' on' : '') }, '🟦'),
      h('span', { class: 'chip' + (partsOn() >= 3 ? ' on' : '') }, '🔻'),
      h('span', { class: 'chip' + (fuelled() ? ' on' : '') }, '⛽'),
    ];
    // **What you are carrying, in the order you picked it up, numbered.**
    //
    // The owner asked for "an ordered and numbered set" and that is a better
    // idea than the bag of totals this replaced. It puts three different
    // numbers side by side on the same three objects -- *which* one it is
    // (first, second, third), *how much* each is worth, and what they come to
    // -- so counting up is something a child watches happen rather than
    // something a box tells them. Take a fourth and the sum changes in front
    // of them; put one back and it changes again.
    //
    // It is also the only honest way to show a drop. "You are carrying 10"
    // cannot say what leaves when you put one down. "①2 ②1 ③7" can.
    const faces = { star: '⭐', card: '🔢', fin: '🔻', fuel: '🧪' };
    if (st.carry.length) {
      const ord = '①②③④⑤⑥⑦⑧⑨⑩';
      const set = h('span', { class: 'set' });
      st.carry.forEach((c, n) => {
        set.append(
          h(
            'span',
            { class: 'one' + (n === st.carry.length - 1 ? ' last' : ''), title: n === st.carry.length - 1 ? 'shift puts this one back' : '' },
            h('i', { class: 'nth' }, ord[n] || `${n + 1}.`),
            faces[c.pocket],
            h('b', null, String(c.worth))
          )
        );
      });
      const sum = st.carry.reduce((a, c) => a + c.worth, 0);
      if (st.carry.length > 1) set.append(h('span', { class: 'sum' }, '=', h('b', null, String(sum))));
      kids.push(set);
      kids.push(
        h('button', { class: 'pocket', type: 'button', title: 'put it all back', onclick: () => dropAll() }, '↩')
      );
    }
    // How many farts are left before the feet are down. Shown as the things
    // themselves, because a number of farts is a number.
    const puffs = h('span', { class: 'puffs' });
    for (let i = 0; i < P.farts; i += 1) puffs.append(h('i', { class: 'puff' + (i < st.farts ? ' on' : '') }, '💨'));
    kids.push(puffs);
    kids.push(
      h('button', { class: 'knob' + (st.muted ? '' : ' on'), type: 'button', title: 'sound', onclick: () => toggleSound() }, st.muted ? '🔇' : '🔊')
    );
    kids.push(
      h('button', { class: 'knob' + (st.music ? ' on' : ''), type: 'button', title: 'music', onclick: () => toggleMusic() }, '🎵')
    );
    hud.replaceChildren(...kids);
  }

  // The nearest clear place to set something down: a stride in front, and
  // further out if something is already lying there. Ahead if there is room,
  // behind if there is not, and at your feet only if the world has run out --
  // which only happens in a corner, and is better than losing the thing.
  function dropSpot() {
    const step = P.grab * 2 + 0.2;
    const clear = (x) =>
      x > 0.5 &&
      x < Q.width - 0.8 &&
      !st.items.some((o) => !o.gone && o.lane === st.lane && Math.abs(o.at - x) < step && Math.abs(o.up - st.y) <= Q.reach);
    for (let k = 1; k <= 4; k += 1) {
      const ahead = st.at + st.face * (P.grab + 0.25 + (k - 1) * step);
      if (clear(ahead)) return ahead;
      const behind = st.at - st.face * (P.grab + 0.25 + (k - 1) * step);
      if (clear(behind)) return behind;
    }
    return Math.max(0.6, Math.min(Q.width - 1.2, st.at));
  }

  // Everything at once, back where it was lying. Used when a place refuses
  // an armful, and by the pocket button.
  function dropAll() {
    let any = false;
    for (const c of st.carry) {
      if (c.scooped || !c.item.gone) continue;
      c.item.at = c.item.home.at;
      c.item.up = c.item.home.up;
      c.item.lane = c.item.home.lane;
      c.item.onLedge = c.item.home.onLedge;
      c.item.gone = false;
      any = true;
    }
    st.carry = [];
    if (any) paintLanes();
    paintHud();
  }

  // -- moving ---------------------------------------------------------------
  //
  // The update is exact, not approximate. For a constant acceleration,
  //
  //     y(t + dt) = y + v dt - g dt^2 / 2        v(t + dt) = v - g dt
  //
  // are both exactly right, which is why this agrees with the closed form
  // `lessons::quest` used to prove the ledges reachable and with
  // `physics::hop::Hop` that `web` checks it against. Plain Euler would drift
  // from both and the game would be subtly harder than the level it promised.
  function physics(dt) {
    const wantLeft = keys.ArrowLeft || keys.KeyA;
    const wantRight = keys.ArrowRight || keys.KeyD;
    let dir = (wantRight ? 1 : 0) - (wantLeft ? 1 : 0);

    // Touch: a tapped destination walks itself, and any key cancels it.
    if (dir !== 0) st.going = null;
    if (st.going !== null) {
      const d = st.going - st.at;
      if (Math.abs(d) < 0.08) st.going = null;
      else dir = Math.sign(d);
    }
    if (dir !== 0) {
      // **The road is shut until the job is done.** Not a wall you bump into
      // silently -- the gate is drawn, it has a lock on it, and walking into
      // it bumps you. A child who cannot go on should be able to see why
      // without anybody reading them a sentence.
      const bar = shut();
      const stop = bar ? bar.at - 0.75 : Q.width - 1;
      const want = st.at + dir * P.walk * dt;
      st.at = Math.max(0.5, Math.min(stop, want));
      if (want > stop && st.at >= stop - 0.001) bump();
      st.face = dir;
    }

    const wasY = st.y;
    st.y += st.vy * dt - 0.5 * P.g * dt * dt;
    st.vy -= P.g * dt;

    // Landing. Only while descending, and only down THROUGH the top of a
    // ledge -- so you can jump up past one from underneath, which is what
    // makes a stack of them a route rather than a ceiling.
    let landed = null;
    if (st.vy <= 0) {
      for (const l of Q.ledges) {
        if (l.lane !== st.lane) continue;
        if (st.at < l.at - 0.25 || st.at > l.at + l.wide + 0.25) continue;
        if (wasY >= l.top - 1e-9 && st.y <= l.top) {
          if (!landed || l.top > landed.top) landed = l;
        }
      }
    }
    if (landed) {
      st.y = landed.top;
      st.vy = 0;
      touchdown(landed);
    } else if (st.y <= 0) {
      st.y = 0;
      st.vy = 0;
      touchdown(null);
    } else if (st.footing !== false && !overFooting()) {
      // Walked off the end of whatever you were standing on.
      st.footing = false;
    }
  }

  function overFooting() {
    if (st.footing === null) return st.y <= 0.0001;
    const l = st.footing;
    return l.lane === st.lane && st.at >= l.at - 0.25 && st.at <= l.at + l.wide + 0.25 && Math.abs(st.y - l.top) < 0.02;
  }

  function touchdown(l) {
    if (st.footing === false) {
      const hard = Math.min(1, Math.abs(st.vy) / 12);
      noise(hard > 0.55 ? 'thud' : 'land', 0.5 + hard * 0.5);
      paintHud();
    }
    st.footing = l;
    st.farts = P.farts;
  }

  // A nudge when you walk into a shut gate: a small noise and a shake, not
  // often enough to nag. Silence at a barrier reads as the controls breaking.
  let lastBump = 0;
  function bump() {
    const now = performance.now();
    if (now - lastBump < 900) return;
    lastBump = now;
    noise('nope', 0.45);
    const bar = shut();
    if (!bar) return;
    for (const g of svg.querySelectorAll('.gate')) {
      if (Math.abs(Number(g.dataset.at) - bar.at) > 0.01) continue;
      g.classList.add('rattle');
      setTimeout(() => g.classList.remove('rattle'), 420);
    }
  }

  function leap() {
    if (st.flying) return;
    if (grounded()) {
      st.vy = P.jump;
      st.footing = false;
      st.farts = P.farts;
      noise('fart', 0.7);
    } else if (st.farts > 0) {
      // **A fart ADDS to your velocity**, which is why one on the way up is
      // worth more than one at the top, and why mashing the button at the
      // launch gets you highest. Nobody is told that.
      st.vy += P.fart;
      st.farts -= 1;
      noise(st.farts === 0 ? 'fart3' : 'fart2', 0.9);
    }
    paintHud();
  }

  function shift(by) {
    if (st.flying || !grounded()) return;
    const want = Math.max(0, Math.min(P.lanes - 1, st.lane + by));
    if (want === st.lane) return;
    st.lane = want;
    // Stepping across leaves whatever you were standing on behind, so you
    // fall unless there is something under you in the new lane.
    st.footing = false;
    noise('step', 0.6);
    paintLanes();
  }

  // -- gathering and giving -------------------------------------------------
  // **How far up you can reach comes from Rust**, because `quest::REACH` is
  // what `nothing_is_hung_where_it_cannot_be_got` used to decide where things
  // could be hung. The page had its own `tall + 0.45`, which came to 2.25m
  // against Rust's 2.7m -- so anything placed between the two was declared
  // reachable by the proof and could not actually be taken. Two numbers
  // meaning one thing is one number too many.
  // **What you just put down does not jump back into your hand.**
  //
  // Dropping aims for a clear spot a stride in front, but in a crowded corner
  // there may not be one and it has to land at your feet. Then the next press
  // picks it straight back up, two taps look like nothing happened, and
  // putting down three things is impossible. So a thing you have just set
  // down is not takeable again until you step away from it -- which is what
  // hands do, and a child already knows it.
  const justDropped = (it) => st.put && st.put.item === it && Math.abs(st.at - st.put.at) < 0.45;

  const inReach = (it) =>
    !it.gone &&
    !justDropped(it) &&
    it.lane === st.lane &&
    Math.abs(it.at - st.at) <= P.grab &&
    it.up >= st.y - 0.35 &&
    it.up <= st.y + Q.reach;

  // The nearest thing you could pick up, or null. Nearest, not first: stand
  // between two and the one you are closer to is the one you get, which is
  // what a hand does.
  function atHand() {
    let best = null;
    for (const it of st.items) {
      if (!inReach(it)) continue;
      const d = Math.abs(it.at - st.at);
      if (!best || d < best.d) best = { it, d };
    }
    return best && best.it;
  }

  // **One button: take what is here, or put back the last thing you took.**
  //
  // This replaces picking things up by walking over them, and it is not a
  // convenience -- the old rule had a dead end in it. Carry three when seven
  // is wanted, with only a 7, a 6 and a 2 still lying about, and no choice
  // completes the sum; the only way out was to deliberately collect too many
  // so the place would hand the lot back. A child will not find that, and
  // walking up to the place with too few did nothing at all: no sound, no
  // movement, no sign that anything was wrong. See `give`.
  //
  // With a drop there is no such state. Anything you are carrying can go back
  // on the ground, so every position in the game is one press away from a
  // position you can win from.
  function grabOrDrop() {
    if (st.flying) return;
    const it = atHand();
    if (it) {
      take(it);
      return;
    }
    // **You can only put something down with your feet on the ground.**
    //
    // Not a rule for its own sake -- without it a press in mid-air, where
    // nothing is within reach, puts a thing down instead, and a child holding
    // the button while jumping for a high star scatters the whole armful
    // behind them one piece per frame. (The play-through gate did exactly
    // that and arrived empty-handed.) Things also have nowhere to land up
    // there. So in the air a press can only take.
    if (!grounded()) {
      noise('nope', 0.3);
      return;
    }
    putBack();
  }

  function take(it) {
    if (it.pile) {
      // A pile is inexhaustible: each press is one scoop of what it is worth.
      st.carry.push({ pocket: it.pocket, worth: it.worth, item: it, scooped: true });
    } else {
      it.gone = true;
      st.carry.push({ pocket: it.pocket, worth: it.worth, item: it });
    }
    st.put = null;
    noise(it.look === 'fart' ? 'fart' : 'take', 0.8);
    paintLanes();
    paintHud();
  }

  // Put back the last thing taken, at your feet. Last in, first out, because
  // that is the one a child is still thinking about -- and because it makes
  // the numbered list on screen mean something: the highest number goes.
  function putBack() {
    const last = st.carry.pop();
    if (!last) {
      noise('nope', 0.3);
      return;
    }
    if (!last.scooped) {
      // **In front of you, not under you.**
      //
      // Dropping it at your own feet looks right and is not: it lands inside
      // your reach, so the very next press picks it straight back up and two
      // taps look like nothing happened. It goes just past arm's length,
      // where you can see it and step to it -- and where a second press puts
      // the next one down instead of undoing the first. Put down three and
      // they lie in a row, which is the ordered set made real on the ground.
      last.item.at = dropSpot();
      last.item.up = st.y;
      last.item.lane = st.lane;
      last.item.onLedge = st.footing !== null && st.footing !== false;
      last.item.gone = false;
      st.put = { item: last.item, at: st.at };
    }
    noise('step', 0.7);
    paintLanes();
    paintHud();
  }

  function offer() {
    for (let i = 0; i < Q.props.length; i += 1) {
      const p = Q.props[i];
      if (st.got[i] || p.lane !== st.lane) continue;
      if (Math.abs(p.at - st.at) > NEAR || st.y > 1.2) continue;
      give(i, p);
    }
  }

  function give(i, p) {
    if (p.kind === 'pad') {
      if (ready()) liftoff();
      return;
    }
    const bring = held(p.takes);
    if (bring === 0) return;

    if (p.fills) {
      st.tank += bring;
      st.carry = st.carry.filter((c) => c.pocket !== 'fuel');
      const over = st.tank > p.wants;
      if (over) st.tank = 0;
      if (st.tank === p.wants) {
        finish(i, p);
        return;
      }
      paintLanes();
      paintHud();
      if (over) fizz(p);
      return;
    }

    if (bring === p.wants) {
      finish(i, p);
    } else if (bring > p.wants) {
      dropAll();
      spit(p);
    } else {
      // **Too few has to say something.**
      //
      // It used to do nothing at all -- no sound, no movement, nothing. A
      // child walks up with three when seven is wanted, presses, and the game
      // is simply silent; there is no way to tell "wrong amount" from "wrong
      // button" from "broken". Silence is the one answer a game may never
      // give. Now the place shakes its head and says how short you are, and
      // the drop button means you can do something about it.
      short(p, p.wants - bring);
    }
  }

  // Not enough yet. A number, not a scolding: the place shows how far short
  // you are, in the same place it has been showing what it wants all along.
  function short(p, by) {
    st.short = { prop: Q.props.indexOf(p), by, until: performance.now() + 2200 };
    noise('nope', 0.45);
    flash(p, 'fizz');
    paintLanes();
    paintHud();
  }

  function finish(i, p) {
    st.got[i] = true;
    // The road opening is the reward. It gets its own noise, after the one for
    // handing the thing over, so the two read as cause and effect.
    if (Q.gates.some((g) => g.after === i)) setTimeout(() => noise('gave', 0.8), 260);
    st.carry = [];
    if (p.fills) st.tank = p.wants;
    noise('gave', 1);
    paintLanes();
    paintHud();
    paintRocket();
    flash(p, 'took');
  }

  function fizz(p) {
    noise('nope', 1);
    flash(p, 'fizz');
  }
  function spit(p) {
    noise('nope', 1);
    flash(p, 'fizz');
  }

  function flash(p, cls) {
    const g = world.querySelector(`.prop[data-prop="${Q.props.indexOf(p)}"]`);
    if (!g) return;
    g.classList.add(cls);
    setTimeout(() => g.classList.remove(cls), 650);
  }

  // -- the world ------------------------------------------------------------
  function build() {
    svg = s('svg', { viewBox: `0 0 ${VIEW_W} ${VIEW_H}`, class: 'world', role: 'img', 'aria-label': 'a world with a rocket to build in it' });
    // The gradient the sky is painted with. `quest.css` has asked for
    // `url(#skygrad)` since the day the page was written and nothing has ever
    // defined it -- an unresolvable paint falls back to none, silently, so the
    // sky rect has been invisible the whole time and the page background was
    // standing in for it. A Rust test now refuses to ship a colour that is not
    // one, which is how this surfaced.
    const defs = s('defs');
    const grad = s('linearGradient', { id: 'skygrad', x1: 0, y1: 0, x2: 0, y2: 1 });
    grad.append(s('stop', { offset: '0%', 'stop-color': '#05060f' }));
    grad.append(s('stop', { offset: '55%', 'stop-color': '#121a3e' }));
    grad.append(s('stop', { offset: '100%', 'stop-color': '#2a2550' }));
    defs.append(grad);
    svg.append(defs);
    const sky = s('g', { class: 'sky' });
    sky.append(s('rect', { x: -500, y: -200, width: 2000, height: 900, class: 'night' }));
    svg.append(sky);
    const stars = s('g', { class: 'stars' });
    svg.append(stars);
    const moon = s('g', { class: 'moonbox' });
    svg.append(moon);
    world = s('g', { class: 'ground-and-things' });
    svg.append(world);
    pointer = s('g', { class: 'pointer' });
    pointer.append(s('polygon', { points: '0,-0.42 0.78,0 0,0.42 0.2,0 0,-0.42', class: 'pointarrow' }));
    svg.append(pointer);

    person = window.cutoutGroup(Q.who);
    // Far lanes first: the painter's algorithm.
    laneG = [];
    for (let n = P.lanes - 1; n >= 0; n -= 1) {
      const g = s('g', { class: 'lane lane' + n });
      laneG[n] = g;
      world.append(g);
    }
    paintLanes();

    for (let i = 0; i < 70; i += 1) {
      const a = Math.sin(i * 12.9898) * 43758.5453;
      const b = Math.sin(i * 78.233) * 12345.678;
      stars.append(s('circle', { cx: (a - Math.floor(a)) * 60, cy: -(b - Math.floor(b)) * 40, r: 0.03 + (a - Math.floor(a)) * 0.04, class: 'star' }));
    }
    // Smaller than it was. The Moon is where you are going, not something to
    // read the platforms through.
    const mr = Q.moon.r * 9;
    moon.append(s('circle', { cx: 0, cy: 0, r: mr, class: 'moon' }));
    moon.append(s('circle', { cx: -mr * 0.3, cy: -mr * 0.25, r: mr * 0.22, class: 'crater' }));
    moon.append(s('circle', { cx: mr * 0.35, cy: mr * 0.3, r: mr * 0.15, class: 'crater' }));

    app.replaceChildren(svg, winHost, hud, pad());
    measure();
    place();
    addEventListener('resize', () => {
      measure();
      place();
    });
  }

  // **How much world to show.**
  //
  // Sized from the jump rather than from the screen. The highest a player can
  // ever get is `move.ceiling` -- Rust worked it out and proved the ledges
  // against it -- so showing much more than that is a screen of empty sky,
  // which is what the first build did: twenty metres of view for a seven-metre
  // jump, with the character a thumbnail at the bottom.
  //
  // On a tall phone the two wants fight (a 1:2 screen cannot be both 10m wide
  // and 12m tall), and height wins, because a platformer is read vertically.
  function measure() {
    const r = svg.getBoundingClientRect();
    if (!(r.width > 0 && r.height > 0)) return;
    const wantH = (P.ceiling || 7) + DIRT + 3.2;
    // 6.0, not 7.5: on a 1:2 phone the wider want wins and drags the height
    // back up to fifteen metres of view for a seven-metre jump. Cropping a
    // little more across makes the *height* the binding constraint, which is
    // the one that was asked for.
    const px = Math.max(26, Math.min(r.height / wantH, r.width / 6.0));
    VIEW_W = r.width / px;
    VIEW_H = r.height / px;
  }

  // **The perspective divide, once per lane.**
  //
  // A point at depth `z` is drawn at `eye + (p - eye) * D / (D + z)`. That is
  // the whole of perspective -- things far away look small because you divide
  // by how far away they are -- and it is the same division `render3.rs` does
  // per vertex. Here `z` takes three values, so it is three transforms rather
  // than a loop over every point, but it is not a different idea.
  function place() {
    camX = Math.max(0, Math.min(Math.max(0, Q.width - VIEW_W), st.at - VIEW_W / 3));
    const top = -(VIEW_H - DIRT) + camY;
    svg.setAttribute('viewBox', `${camX} ${top} ${VIEW_W} ${VIEW_H}`);

    const ex = camX + VIEW_W / 3; // the eye looks along the character
    const ey = -EYE;
    for (let n = 0; n < P.lanes; n += 1) {
      const z = (n - 1) * P.laneDepth;
      const k = DEPTH / (DEPTH + z);
      laneG[n].setAttribute('transform', `translate(${ex * (1 - k)},${ey * (1 - k)}) scale(${k})`);
      // The lane you are in is the sharp one. Perspective alone is too
      // subtle on a phone to say which of three overlapping rows of cards is
      // the one you can actually reach.
      laneG[n].setAttribute('opacity', n === st.lane ? '1' : '0.32');
    }

    // **And the lane you are in is drawn last, whatever its depth.**
    //
    // Strict painter's order is the honest thing and it plays badly: the
    // front lane is nearer the camera, so it is scaled *up*, and a card you
    // cannot reach looms over the ledge you are standing on. Correct
    // perspective, unreadable game. The depth cues -- size, dimming, the
    // divide -- all stay; only the stacking is overruled, and only for the
    // one lane the player is actually in.
    if (laneG[st.lane] && laneG[st.lane].parentNode === world) {
      world.append(laneG[st.lane]);
    }

    const scale = Q.tall / (Q.who.height || 2.0);
    const bob = grounded() && walking() ? Math.abs(Math.sin(st.at * 3)) * -0.09 : 0;
    person.setAttribute('transform', `translate(${st.at},${-st.y + bob}) scale(${st.face * scale},${scale})`);
    svg.querySelector('.stars').setAttribute('transform', `translate(${camX * 0.85},${top * 0.12})`);
    svg.querySelector('.moonbox').setAttribute('transform', `translate(${camX + Q.moon.x * VIEW_W},${top + Q.moon.y * VIEW_H})`);
  }

  function step(now) {
    const dt = Math.min(0.033, (now - last) / 1000 || 0);
    last = now;
    if (!st.flying) {
      physics(dt);
      offer();
      paintHand();
    }
    place();
    paintPointer();
    requestAnimationFrame(step);
  }

  // -- controls -------------------------------------------------------------
  //
  // Keys for a laptop, a thumb pad for a phone. The phone is not an
  // afterthought: it is what a four-year-old actually holds.
  function pad() {
    const hit = (fn) => ({
      onpointerdown: (e) => {
        e.preventDefault();
        fn(true);
      },
      onpointerup: () => fn(false),
      onpointercancel: () => fn(false),
      onpointerleave: () => fn(false),
    });
    const hold = (code) =>
      hit((down) => {
        keys[code] = down;
        if (down) st.going = null;
      });
    return h(
      'div',
      { class: 'pad' },
      h(
        'div',
        { class: 'dpad' },
        h('button', Object.assign({ class: 'key up', type: 'button', 'aria-label': 'step back' }, hit((d) => d && shift(1))), '▲'),
        h(
          'div',
          { class: 'row' },
          h('button', Object.assign({ class: 'key', type: 'button', 'aria-label': 'left' }, hold('ArrowLeft')), '◀'),
          h('button', Object.assign({ class: 'key', type: 'button', 'aria-label': 'right' }, hold('ArrowRight')), '▶')
        ),
        h('button', Object.assign({ class: 'key down', type: 'button', 'aria-label': 'step forward' }, hit((d) => d && shift(-1))), '▼')
      ),
      h(
        'div',
        { class: 'acts' },
        // The hand. It shows which of its two jobs it is about to do, so the
        // button itself is the instruction: an open hand when there is
        // something to take, a down-arrow when all it can do is put back.
        h(
          'button',
          Object.assign(
            { class: 'grab', type: 'button', 'aria-label': 'pick up or put down' },
            hit((d) => d && grabOrDrop())
          ),
          '✋'
        ),
        h('button', Object.assign({ class: 'jump', type: 'button', 'aria-label': 'jump and fart' }, hit((d) => d && leap())), '💨')
      )
    );
  }

  // **The button says which of its two jobs it is about to do.**
  //
  // A child should not have to press a thing to find out what it does. An
  // open hand over something takeable, a down-arrow when all it can do is put
  // back, and nothing lit when it can do neither.
  let handWas = '';
  function paintHand() {
    const btn = app.querySelector('.pad .grab');
    if (!btn) return;
    const kind = atHand() ? 'ready' : st.carry.length ? 'full' : '';
    if (kind === handWas) return;
    handWas = kind;
    btn.classList.toggle('ready', kind === 'ready');
    btn.classList.toggle('full', kind === 'full');
    btn.textContent = kind === 'full' ? '👇' : '✋';
    btn.setAttribute('aria-label', kind === 'full' ? 'put it back' : 'pick it up');
  }

  function toggleSound() {
    st.muted = !st.muted;
    if (st.muted) stopMusic();
    else if (st.music) startMusic();
    try {
      localStorage.setItem('supernoobie.muted', st.muted ? '1' : '');
    } catch (e) {}
    paintHud();
  }

  function toggleMusic() {
    st.music = !st.music;
    if (st.music && !st.muted) startMusic();
    else stopMusic();
    try {
      localStorage.setItem('supernoobie.music', st.music ? '1' : '');
    } catch (e) {}
    paintHud();
  }

  // Background music, off by default and remembered. One looping buffer, so
  // turning it on costs one fetch and turning it off costs nothing.
  let musicNode = null;
  let musicBuf = null;
  async function startMusic() {
    if (!audio || musicNode) return;
    try {
      if (!musicBuf) {
        const day = new URLSearchParams(location.search).get('day');
        const buf = await (await fetch('/sfx/music.wav' + (day ? '?day=' + day : ''))).arrayBuffer();
        musicBuf = await audio.decodeAudioData(buf);
      }
      if (audio.state === 'suspended') audio.resume();
      musicNode = audio.createBufferSource();
      musicNode.buffer = musicBuf;
      musicNode.loop = true;
      const g = audio.createGain();
      g.gain.value = 0.28;
      musicNode.connect(g);
      g.connect(audio.destination);
      musicNode.start();
    } catch (e) {
      musicNode = null; // no tune is not a broken game
    }
  }
  function stopMusic() {
    if (!musicNode) return;
    try {
      musicNode.stop();
    } catch (e) {}
    musicNode = null;
  }

  // -- liftoff --------------------------------------------------------------
  const winHost = h('div', { class: 'panelhost' });

  function liftoff() {
    st.flying = true;
    st.going = null;
    noise('fart3', 1);
    const padAt = Q.props[Q.props.length - 1].at;
    st.at = padAt - 3.2;
    st.y = 0;
    place();
    const began = performance.now();
    const climb = (now) => {
      const t = (now - began) / 1000;
      const up = 2.2 * t * t;
      rocket.setAttribute('transform', `translate(0,${-up})`);
      camY = -Math.max(0, up - 3);
      place();
      if (up < 46) return requestAnimationFrame(climb);
      arrive();
    };
    requestAnimationFrame(climb);
  }

  function arrive() {
    stopMusic();
    winHost.replaceChildren(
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
    const here = new URLSearchParams(location.search);
    for (const k of ['day', 'attempt']) if (here.get(k)) q.set(k, here.get(k));
    try {
      const who = localStorage.getItem('supernoobie.who') || '';
      if (who) q.set('c', who);
      st.muted = !!localStorage.getItem('supernoobie.muted');
      st.music = !!localStorage.getItem('supernoobie.music');
    } catch (e) {}
    try {
      const res = await fetch('/mission/world.json' + (q.toString() ? '?' + q : ''));
      if (!res.ok) throw new Error('world.json said ' + res.status);
      Q = await res.json();
      P = Q.move;
    } catch (e) {
      app.replaceChildren(h('div', { class: 'panel' }, h('p', { class: 'ask' }, 'No world today: ' + (e.message || e))));
      return;
    }
    st.at = Q.start;
    st.lane = 1;
    st.farts = P.farts;
    st.items = Q.items.map((it) =>
      Object.assign({}, it, {
        gone: false,
        // Where it was lying to begin with, so a refused armful can go back
        // exactly there. A single deliberate drop puts it at your feet
        // instead -- that is the difference between an accident and a choice.
        home: { at: it.at, up: it.up, lane: it.lane, onLedge: it.onLedge },
      })
    );
    build();
    paintHud();
    loadNoises().then(() => {
      if (st.music && !st.muted) startMusic();
    });

    addEventListener('keydown', (e) => {
      if (e.code === 'Space') {
        e.preventDefault();
        if (!e.repeat) leap();
        return;
      }
      // **Shift takes, and Shift puts back.** The owner's words, 1 Jan. One
      // key for both because they are one idea -- your hand either has hold
      // of something or it does not -- and because a child hunting for a
      // second key is a child who has stopped playing.
      if (e.code === 'ShiftLeft' || e.code === 'ShiftRight') {
        e.preventDefault();
        if (!e.repeat) grabOrDrop();
        return;
      }
      if (e.code === 'ArrowUp' || e.code === 'KeyW') {
        e.preventDefault();
        if (!e.repeat) shift(1);
        return;
      }
      if (e.code === 'ArrowDown' || e.code === 'KeyS') {
        e.preventDefault();
        if (!e.repeat) shift(-1);
        return;
      }
      keys[e.code] = true;
    });
    addEventListener('keyup', (e) => {
      keys[e.code] = false;
    });
    addEventListener('blur', () => {
      for (const k in keys) keys[k] = false;
    });

    // Tapping the world still walks there, for a finger with no keyboard.
    svg.addEventListener('click', (e) => {
      if (e.target.closest && e.target.closest('button')) return;
      const pt = svg.createSVGPoint();
      pt.x = e.clientX;
      pt.y = e.clientY;
      const w = pt.matrixTransform(svg.getScreenCTM().inverse());
      st.going = Math.max(0.5, Math.min(Q.width - 1, w.x));
    });
    requestAnimationFrame(step);
  }

  // What the play-through gate drives, so it presses the same things a thumb
  // does rather than reaching inside the physics.
  window.__quest = {
    hold: (code, down) => {
      keys[code] = !!down;
      if (down) st.going = null;
    },
    leap,
    shift,
    grab: grabOrDrop,
    // Where the loose things are *now*, not where Rust first put them. Once
    // anything can be put down somewhere else, the world JSON stops being a
    // map of the floor and the checker has to ask the game.
    loose: () =>
      st.items
        .filter((it) => !it.gone)
        .map((it) => ({ look: it.look, pocket: it.pocket, worth: it.worth, at: it.at, up: it.up, lane: it.lane, onLedge: it.onLedge, pile: it.pile })),
    walkTo: (x) => {
      st.going = Math.max(0.5, Math.min(Q.width - 1, x));
    },
    where: () => ({ at: st.at, y: st.y, lane: st.lane, vy: st.vy, grounded: grounded(), farts: st.farts }),
    state: () => ({
      got: Object.keys(st.got).length,
      tank: st.tank,
      // Both shapes: the totals the gate used to check, and the ordered list
      // itself, because the order is now part of what the game is saying.
      pocket: { star: pocketOf('star'), card: pocketOf('card'), fin: pocketOf('fin'), fuel: pocketOf('fuel') },
      carry: st.carry.map((c) => ({ pocket: c.pocket, worth: c.worth })),
      reach: (() => { const it = atHand(); return it && { look: it.look, worth: it.worth, at: it.at, up: it.up }; })(),
      flying: st.flying,
    }),
    world: () => Q,
  };

  start();
})();
