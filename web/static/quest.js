// ===========================================================================
// quest.js -- a world you walk about in, gathering the numbers off the ground.
//
// ## Two corrections, both from the owner, both on 2026-12-31
//
// The first version was a launch console: ten sheets of paper and a number to
// click on each. *"its a list of reading long paragraph and clicking on no. on
// several screen."* So it became a world with a character you walk about.
//
// He looked at that and said: *"its better looks right, now needs the mechanic
// correct, instead of clicking it maybe moves around to get collect the number
// from the surroundings."* Right again -- walking up to a thing and having a
// panel open **is still clicking a number**. The world had quietly become a
// corridor between five worksheets.
//
// ## So: there are no panels in this file.
//
// There is one verb. You walk. Everything else follows from where you are:
//
//   * walk over a loose thing  -> it goes in your pocket
//   * walk into a place        -> it takes your pocket, if your pocket is right
//   * walk into the pad ready  -> the rocket goes
//
// Nothing is asked and nothing is marked. A place that wants six and is
// offered four does not take them, and says so by not taking them. A place
// offered nine spits all nine back onto the ground where they came from, which
// is a mess rather than a verdict, and costs a stroll.
//
// ## Numerals are always shown beside the quantity they name
//
// Every count in this world is drawn as PIPS -- in rows of five, because five
// is what a small person can see without counting -- with the numeral next to
// them. Pips alone teach no digits; a digit alone means nothing to someone who
// cannot read. Together, the digit is labelled by the thing itself.
//
// ## What this file is allowed to decide
//
// Walking, drawing and animating. `lessons::quest` owns how wide the world is,
// where every single thing lies, what each is worth, what each place accepts,
// and the guarantee that what is lying about can make what is asked for.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  // **The ground is y = 0 and up is negative, everywhere.**
  //
  // The first draft put the ground part-way down a fixed box and converted
  // through a `Y()` helper. Two shapes were then written with up as positive
  // and came out pointing through the floor. Anchoring on the ground means
  // every shape is written with negative y for up and there is nothing to
  // convert.
  const DIRT = 2.6; // metres of ground showing under the horizon
  let VIEW_W = 10;
  let VIEW_H = 9; // recomputed from the element's shape
  const WALK = 5.2; // metres a second
  // How close you have to be to pick a thing up. Rust keeps everything of one
  // pocket at least 0.9m apart (`loose_things_stay_a_stride_apart`), so this
  // has room to be generous without ever sweeping up two at once.
  const GRAB = 0.45;
  // How close you have to be for a place to notice you.
  const NEAR = 1.4;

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
    face: 1,
    got: {}, // which places are finished, by index
    pocket: {}, // what is being carried, by pocket name: array of worths
    items: [], // the loose things, with a `gone` flag
    on: null, // the pile currently being stood on, so a scoop is one scoop
    tank: 0, // what is in the gas chamber
    flying: false,
  };
  let svg, world, person, rocket, things, camX = 0, camY = 0, last = 0;

  const held = (k) => (st.pocket[k] || []).reduce((a, b) => a + b, 0);
  const partsOn = () => Q.props.filter((p, i) => p.part && st.got[i]).length;
  const fuelled = () => Q.props.some((p, i) => p.fills && st.got[i]);
  const ready = () => partsOn() === 3 && fuelled();

  // -- pips -----------------------------------------------------------------
  //
  // **The one way a quantity is ever drawn.** Rows of five, because five is
  // what a small person can see at a glance without counting one-two-three,
  // and the numeral beside them so the digit is labelled by the quantity it
  // names rather than standing on its own meaning nothing.
  // A quantity, drawn the one way a quantity is ever drawn here: the numeral on
  // top, the pips under it in rows of at most `per`, the whole block CENTRED on
  // the origin so a caller only has to say where the middle goes.
  //
  // Centring is not fussiness. The first version laid pips out rightwards from
  // the origin and hung the numeral off the end, so a card worth five ran its
  // pips off the edge of the card and dropped the numeral into the night where
  // it was dark text on a dark sky. Anything drawn on a thing has to be sized
  // by the thing.
  function tally(n, lit, cls, per) {
    per = per || 5;
    const g = s('g', { class: 'tally ' + (cls || '') });
    const gap = 0.24;
    const rows = Math.ceil(n / per);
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
    // How far below the origin the block reaches, so a caller can clear it.
    g.setAttribute('data-drop', (0.12 + (rows - 1) * gap + 0.1).toFixed(3));
    return g;
  }

  // -- the loose things -----------------------------------------------------
  function itemShape(it) {
    const g = s('g', { class: 'item ' + it.look, transform: `translate(${it.at},${-it.up})` });
    if (it.look === 'star') {
      g.append(s('polygon', { points: starPoints(0.3), class: 'starshape' }));
    } else if (it.look === 'card') {
      // on a little post, at hand height. Three pips to a row, so nine still
      // fits inside the face instead of running off the side of it.
      g.append(s('line', { x1: 0, y1: 0, x2: 0, y2: it.up, class: 'post' }));
      g.append(s('rect', { x: -0.52, y: -0.8, width: 1.04, height: 1.6, rx: 0.12, class: 'cardface' }));
      const t = tally(it.worth, it.worth, 'oncard', 3);
      t.setAttribute('transform', 'translate(0,-0.22) scale(0.86)');
      g.append(t);
    } else if (it.look === 'fin') {
      g.append(s('polygon', { points: '-0.45,0 0.45,0 0.2,-0.5', class: 'finshape' }));
    } else {
      // A pile in the kitchen: a mound, and how much ONE scoop of it is worth,
      // floating clear above it. The first version drew a mound nearly two
      // metres across with its tally at head height, so the soda swallowed the
      // character's legs and the numeral sat behind his skull.
      const wide = 0.5 + it.worth * 0.06;
      const high = wide * 1.1;
      g.append(s('path', { d: `M${-wide},0 Q0,${-high * 2} ${wide},0 Z`, class: 'mound ' + it.look }));
      if (it.look === 'vinegar') g.append(s('rect', { x: -0.14, y: -high - 0.5, width: 0.28, height: 0.5, rx: 0.07, class: 'bottle' }));
      if (it.look === 'fart') g.append(s('circle', { cx: 0, cy: -high - 0.3, r: 0.22, class: 'puffmark' }));
      const t = tally(it.worth, it.worth, 'onpile');
      // Clear of a 1.8m head: you stand ON a pile to scoop it, so anything
      // drawn at head height is drawn behind the person doing the scooping.
      t.setAttribute('transform', `translate(0,${-high - 2.1})`);
      g.append(t);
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

  function paintThings() {
    things.replaceChildren(...st.items.filter((it) => !it.gone).map(itemShape));
  }

  // -- the places -----------------------------------------------------------
  //
  // How tall each place's own artwork stands, in metres, so that what it wants
  // and what it is called are hung above it rather than through it.
  const TOP = { nose: 1.5, body: 1.6, fins: 1.0, chamber: 3.4, pad: 3.5 };

  function propShape(p, i) {
    const got = !!st.got[i];
    const g = s('g', { class: 'prop ' + p.kind + (got ? ' got' : ''), transform: `translate(${p.at},0)`, 'data-prop': i });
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

    // **What it wants, as pips, lit by what you are carrying.**
    //
    // This is the whole instruction, and there is not a word in it. Nine dents
    // on the nose cone; four of them light up as you walk towards it with four
    // stars. The numeral rides alongside so the digit gets learnt by being
    // next to the amount it means.
    if (!got && p.wants > 0) {
      const lit = p.fills ? st.tank : held(p.takes);
      const y = -(TOP[p.kind] + 0.95);
      if (p.fitted > 0) {
        // The fins come part-fitted, so the question is how many MORE. The two
        // counts sit side by side -- what is on in blue, what to bring in gold
        // -- because that pair IS the subtraction, and putting one above the
        // other would read as a total.
        const f = tally(p.fitted, p.fitted, 'already');
        f.setAttribute('transform', `translate(-0.95,${y}) scale(0.82)`);
        g.append(f);
        const t = tally(p.wants, Math.min(lit, p.wants), 'wants');
        t.setAttribute('transform', `translate(0.6,${y})`);
        g.append(t);
      } else {
        const t = tally(p.wants, Math.min(lit, p.wants), 'wants');
        t.setAttribute('transform', `translate(0,${y})`);
        g.append(t);
      }
    }
    if (!got || p.kind === 'pad') {
      // Clear of this thing's own head. A fixed height put the gas chamber's
      // pips behind its own pipe, where they could not be counted at all.
      g.append(s('text', { x: 0, y: -(TOP[p.kind] + 1.95), class: 'tag' }, txt(p.name)));
    }
    return g;
  }

  function paintProps() {
    for (const old of world.querySelectorAll('.prop')) old.remove();
    for (let i = 0; i < Q.props.length; i += 1) world.insertBefore(propShape(Q.props[i], i), person);
  }

  // The rocket, which gains a part each time one is finished. Missing parts are
  // faint dashed outlines, so what is left to do is visible from across the
  // world rather than written down anywhere.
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

  // -- the pocket -----------------------------------------------------------
  const hud = h('div', { class: 'hud' });

  function paintHud() {
    const kids = [
      h('span', { class: 'chip' + (partsOn() >= 1 ? ' on' : '') }, '🔺'),
      h('span', { class: 'chip' + (partsOn() >= 2 ? ' on' : '') }, '🟦'),
      h('span', { class: 'chip' + (partsOn() >= 3 ? ' on' : '') }, '🔻'),
      h('span', { class: 'chip' + (fuelled() ? ' on' : '') }, '⛽'),
    ];
    // Everything being carried, as the things themselves and their total. Tap
    // it to put the lot back where it came from -- the way out of carrying too
    // much, so no pocket is ever a dead end.
    const faces = { star: '⭐', card: '🔢', fin: '🔻', fuel: '🧪' };
    for (const k of ['star', 'card', 'fin', 'fuel']) {
      const n = held(k);
      if (!n) continue;
      kids.push(
        h(
          'button',
          { class: 'pocket', type: 'button', title: 'put it all back', onclick: () => dropAll() },
          faces[k],
          h('b', null, n)
        )
      );
    }
    hud.replaceChildren(...kids);
  }

  function dropAll() {
    let any = false;
    for (const it of st.items) {
      if (it.gone && !it.pile) {
        it.gone = false;
        any = true;
      }
    }
    st.pocket = {};
    st.on = null;
    if (any) paintThings();
    paintHud();
    paintProps();
  }

  // -- walking, which is the only verb --------------------------------------
  function walkTo(x) {
    if (st.flying) return;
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
      } else {
        st.at += Math.sign(d) * move;
      }
    }
    if (!st.flying) {
      gather();
      offer();
    }
    place();
    if (st.going !== null) {
      person.setAttribute(
        'transform',
        person.getAttribute('transform') + ` translate(0,${Math.abs(Math.sin(st.at * 3)) * -0.09})`
      );
    }
    requestAnimationFrame(step);
  }

  // Walk over a thing and it is yours -- unless Rust marks it `stop`, in which
  // case you have to come to a halt on it.
  //
  // **That distinction is the difference between a game and a trap.** The
  // cards lie directly across the only path to the body; swept up on contact,
  // every route would arrive over the target with no winning move. So
  // anything there are spares of is taken by standing on it, and only things
  // you want all of come to you. `you_cannot_be_forced_to_pick_up_too_much`
  // proves the sums work out; this is the half that honours them.
  //
  // A pile gives one scoop per arrival and not one per frame, so filling the
  // tank is a series of trips to the kitchen, not a button held down.
  function gather() {
    let took = false;
    for (const it of st.items) {
      if (it.gone) continue;
      const near = Math.abs(it.at - st.at) <= GRAB;
      if (!near) {
        if (st.on === it) st.on = null;
        continue;
      }
      if (it.stop && st.going !== null) continue; // still walking: not yours yet
      if (it.pile) {
        if (st.on === it) continue;
        st.on = it;
      } else {
        it.gone = true;
      }
      (st.pocket[it.pocket] = st.pocket[it.pocket] || []).push(it.worth);
      if (it.look === 'fart') parp(1);
      took = true;
    }
    if (took) {
      paintThings();
      paintHud();
      paintProps(); // the pips on the place ahead light up as you carry more
    }
  }

  // Walk into a place and it takes what you are carrying, if what you are
  // carrying is what it wants.
  function offer() {
    for (let i = 0; i < Q.props.length; i += 1) {
      const p = Q.props[i];
      if (st.got[i]) continue;
      if (Math.abs(p.at - st.at) > NEAR) continue;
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
      // The chamber ACCUMULATES: every delivery goes in, and going over the
      // line fizzes the lot back to nothing. That is the one place where a
      // partial delivery means anything, and the vinegar being worth one is
      // what guarantees the line can always be hit from below.
      st.tank += bring;
      st.pocket.fuel = [];
      const over = st.tank > p.wants;
      if (over) st.tank = 0;
      if (st.tank === p.wants) {
        finish(i, p);
        return;
      }
      paintThings();
      paintHud();
      paintProps();
      // After the repaint, never before: `paintProps` replaces the very node
      // the flash is put on, so flashing first threw the animation away in the
      // same tick -- the same bug the old console had with its explanations.
      if (over) fizz(p);
      return;
    }

    if (bring === p.wants) {
      finish(i, p);
    } else if (bring > p.wants) {
      // Too many. It does not take them and it does not say anything: it puts
      // every one back exactly where it was lying. A mess, not a verdict.
      dropAll();
      spit(p);
    }
    // Too few is not an event. The pips show how far short, and you walk back.
  }

  function finish(i, p) {
    st.got[i] = true;
    st.pocket = {};
    st.on = null;
    if (p.fills) st.tank = p.wants;
    parp(0);
    paintThings();
    paintHud();
    paintProps();
    paintRocket();
    flash(p, 'took');
  }

  function fizz(p) {
    parp(2);
    flash(p, 'fizz');
  }

  function spit(p) {
    flash(p, 'fizz');
  }

  // A thing that happens, rather than a thing that is said.
  function flash(p, cls) {
    const g = world.querySelector(`.prop[data-prop="${Q.props.indexOf(p)}"]`);
    if (!g) return;
    g.classList.add(cls);
    setTimeout(() => g.classList.remove(cls), 650);
  }

  // -- the world ------------------------------------------------------------
  function build() {
    svg = s('svg', {
      viewBox: `0 0 ${VIEW_W} ${VIEW_H}`,
      class: 'world',
      role: 'img',
      'aria-label': 'a world with a rocket to build in it',
    });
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
    things = s('g', { class: 'things' });
    world.append(things);

    person = window.cutoutGroup(Q.who);
    world.append(person);
    paintProps();
    paintThings();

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
    const mr = Q.moon.r * 14;
    moon.append(s('circle', { cx: 0, cy: 0, r: mr, class: 'moon' }));
    moon.append(s('circle', { cx: -mr * 0.3, cy: -mr * 0.25, r: mr * 0.22, class: 'crater' }));
    moon.append(s('circle', { cx: mr * 0.35, cy: mr * 0.3, r: mr * 0.15, class: 'crater' }));
    app.replaceChildren(svg, winHost, hud);
    measure();
    place();
    addEventListener('resize', () => {
      measure();
      place();
    });
  }

  // **How big a metre is, in pixels.**
  //
  // Holding the width fixed ballooned the sky on a tall phone; holding the
  // height fixed zoomed in until you could see one place and nothing else. So
  // neither is held: the SCALE is.
  function measure() {
    const r = svg.getBoundingClientRect();
    if (!(r.width > 0 && r.height > 0)) return;
    const px = Math.max(34, Math.min(72, Math.min(r.width / 8, r.height / 15)));
    VIEW_W = r.width / px;
    VIEW_H = r.height / px;
  }

  function place() {
    camX = Math.max(0, Math.min(Math.max(0, Q.width - VIEW_W), st.at - VIEW_W / 3));
    const top = -(VIEW_H - DIRT) + camY;
    svg.setAttribute('viewBox', `${camX} ${top} ${VIEW_W} ${VIEW_H}`);
    const k = Q.tall / (Q.who.height || 2.0);
    person.setAttribute('transform', `translate(${st.at},0) scale(${st.face * k},${k})`);
    svg.querySelector('.stars').setAttribute('transform', `translate(${camX * 0.85},${top * 0.12})`);
    svg
      .querySelector('.moonbox')
      .setAttribute('transform', `translate(${camX + Q.moon.x * VIEW_W},${top + Q.moon.y * VIEW_H})`);
  }

  // -- liftoff --------------------------------------------------------------
  const winHost = h('div', { class: 'panelhost' });

  function liftoff() {
    st.flying = true;
    st.going = null;
    parp(2);
    const pad = Q.props[Q.props.length - 1].at;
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
      arrive();
    };
    requestAnimationFrame(climb);
  }

  function arrive() {
    winHost.replaceChildren(
      h(
        'div',
        { class: 'panel win' },
        h('p', { class: 'ask big' }, 'On the Moon! 🌕'),
        h(
          'div',
          { class: 'bigrow' },
          h(
            'button',
            { class: 'bigred', type: 'button', onclick: () => (location.href = '/mission?attempt=' + (attemptOf() + 1)) },
            'again'
          ),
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
    // **Pass the date through.** Every other page takes `?day=` and serves that
    // morning's world. Leaving it out meant `/mission?day=2027-08-21` quietly
    // served today -- invisible in a browser, and it made the play-through gate
    // walk to coordinates from another world.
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
    st.items = Q.items.map((it) => Object.assign({}, it, { gone: false }));
    build();
    paintHud();
    loadNoises();
    // Tap the world to walk there. One control, and it is the whole game.
    svg.addEventListener('click', (e) => {
      const pt = svg.createSVGPoint();
      pt.x = e.clientX;
      pt.y = e.clientY;
      const w = pt.matrixTransform(svg.getScreenCTM().inverse());
      walkTo(w.x);
    });
    requestAnimationFrame(step);
  }

  // Let the play-through gate drive the character without synthesising taps
  // through an SVG transform it would have to invert itself.
  window.__quest = {
    walkTo,
    where: () => st.at,
    state: () => ({ got: Object.keys(st.got).length, tank: st.tank, pocket: Object.assign({}, st.pocket), flying: st.flying }),
    world: () => Q,
  };

  start();
})();
