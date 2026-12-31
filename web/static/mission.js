// ===========================================================================
// mission.js -- the launch console.
//
// Ten steps, with state carried between them. The fuel mixed at step 4 is the
// fuel burnt at steps 8, 9 and 10, and if too little was mixed then step 10 is
// where that is discovered -- which is the single most valuable thing on this
// page and the reason it exists.
//
// ## What this file is allowed to decide
//
// Almost nothing. `lessons::mission` owns the Moon's distance, the cup, the
// tin, the checkpoints and every word. This file owns three mechanical
// things, in the sense `lessons::build` draws that line -- things that are
// `a && b` in any language and have no mathematics in them to get wrong:
//
//   - adding the scoops in the cup to where the rocket is;
//   - noticing that the total is past the Moon;
//   - and finding the largest checkpoint at or before a position.
//
// If a fourth ever appears, it belongs in Rust.
//
// ## Why the rocket is not drawn
//
// It is made of paper and it is on the floor. A console that drew it would be
// a game about a rocket, and the vinegar would be pointless.
// ===========================================================================
(function () {
  'use strict';

  const app = document.getElementById('mission');

  // -- the little DOM helper, same shape as learn.js's ------------------------
  function h(tag, attrs, ...kids) {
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
  }

  const NS = 'http://www.w3.org/2000/svg';
  function s(tag, attrs, ...kids) {
    const n = document.createElementNS(NS, tag);
    for (const k in attrs || {}) if (attrs[k] !== null && attrs[k] !== undefined) n.setAttribute(k, attrs[k]);
    for (const kid of kids.flat()) if (kid) n.append(kid);
    return n;
  }

  // -- the mission, and where we are in it ------------------------------------
  let M = null;
  const st = {
    i: 0, // which step
    fuel: 0, // scoops in the tin
    at: 0, // where the rocket is on the track
    burnsLeft: 0, // burns before it has to be back at a checkpoint
    done: false, // this step has been answered
    lost: 0, // times lost in space, for the ending
    landed: false,
    remixFrom: null, // the burn step a top-up has to come back to
  };

  // The three mechanical facts, and nothing else.
  const past = (at, n) => at + n > M.moon;
  const backTo = (at) => {
    let best = 0;
    for (const c of M.checks) if (c <= at && c > best) best = c;
    return best;
  };

  // -- the gauges --------------------------------------------------------------
  function dial(label, value, sub) {
    return h('div', { class: 'gauge' }, h('span', { class: 'gl' }, label), h('strong', {}, value), sub ? h('span', { class: 'gs' }, sub) : null);
  }

  function gauges() {
    return h(
      'div',
      { class: 'gauges' },
      dial('fuel aboard', st.fuel, 'of ' + M.tin),
      dial('rocket at', st.at, 'Moon at ' + M.moon),
      dial('burns left', st.burnsLeft, 'then a checkpoint')
    );
  }

  // The track. Ticks, checkpoint stars, the Moon, and a marker for the rocket.
  function track() {
    const n = M.moon;
    const W = 100;
    const step = W / n;
    const bits = [s('line', { x1: 0, y1: 10, x2: W, y2: 10, class: 'rail' })];
    for (let k = 0; k <= n; k++) {
      const x = k * step;
      const star = M.checks.includes(k);
      bits.push(s('line', { x1: x, y1: star ? 5 : 7, x2: x, y2: 13, class: star ? 'tick star' : 'tick' }));
      if (k === 0 || k === n || star || n <= 18) {
        bits.push(s('text', { x: x, y: 20, class: 'num' + (k === n ? ' moon' : '') }, document.createTextNode(String(k))));
      }
    }
    bits.push(s('circle', { cx: n * step, cy: 10, r: 2.6, class: 'moonmark' }));
    bits.push(s('polygon', { points: '-2.4,4 2.4,4 0,-1.2', class: 'ship', transform: 'translate(' + st.at * step + ',4)' }));
    return s('svg', { class: 'track', viewBox: '0 0 100 24', preserveAspectRatio: 'xMidYMid meet' }, bits);
  }

  // -- the gestures -------------------------------------------------------------
  //
  // One per `Wants` variant in Rust. `every_gesture_has_a_name_the_console_knows`
  // over there checks this list against the variants, from the other side, so a
  // new kind of asking cannot reach a page that has no idea what to draw.
  const GESTURES = {};

  // Nothing to do but look at what just happened in the room.
  GESTURES.nothing = (w, done) => h('div', { class: 'row' }, h('button', { class: 'btn primary', onclick: () => done(true) }, 'we looked →'));

  // A row of numbers; put a finger on one.
  function numbers(upto, onPick, from) {
    const row = h('div', { class: 'numrow' });
    for (let k = from === undefined ? 1 : from; k <= upto; k++) {
      row.append(h('button', { class: 'num', type: 'button', onclick: () => onPick(k, row) }, String(k)));
    }
    return row;
  }

  GESTURES.point = (w, done) =>
    numbers(w.upto, (k, row) => {
      if (st.done) return;
      const right = k === w.answer;
      for (const b of row.children) {
        if (Number(b.textContent) === w.answer) b.classList.add('isit');
        if (Number(b.textContent) === k && !right) b.classList.add('nope');
      }
      done(right);
    });

  // The one number this step cannot know, because it was chosen at step 4.
  GESTURES.aboard = (w, done) =>
    numbers(w.upto, (k, row) => {
      if (st.done) return;
      const right = k === st.fuel;
      for (const b of row.children) {
        if (Number(b.textContent) === st.fuel) b.classList.add('isit');
        if (Number(b.textContent) === k && !right) b.classList.add('nope');
      }
      done(right);
    }, 0);

  // Pick cards that add up. More than one pair works, on purpose.
  GESTURES.sum = (w, done) => {
    const picked = new Set();
    const total = h('strong', { class: 'tot' }, '0');
    const row = h('div', { class: 'cards' });
    const refresh = () => {
      let t = 0;
      for (const i of picked) t += w.cards[i];
      total.textContent = String(t);
      total.className = 'tot' + (t === w.target ? ' hit' : t > w.target ? ' over' : '');
      if (t === w.target && picked.size >= 2 && !st.done) done(true);
    };
    w.cards.forEach((c, i) => {
      const b = h(
        'button',
        {
          class: 'card',
          type: 'button',
          onclick: () => {
            if (st.done) return;
            if (picked.has(i)) picked.delete(i);
            else picked.add(i);
            b.classList.toggle('on', picked.has(i));
            refresh();
          },
        },
        String(c)
      );
      row.append(b);
    });
    return h(
      'div',
      {},
      row,
      h('p', { class: 'runtot' }, 'that makes ', total, ' — you want ', h('strong', {}, String(w.target))),
      h('div', { class: 'row' }, h('button', { class: 'btn ghost', onclick: () => done(false) }, 'show me a pair'))
    );
  };

  // A counter you fill, not a number you pick. Used for the tin and the cup.
  function scoops(most, least, verb, onCommit) {
    let n = least;
    const read = h('strong', { class: 'count' }, String(n));
    const cups = h('div', { class: 'scoops' });
    const redraw = () => {
      read.textContent = String(n);
      cups.replaceChildren(
        ...Array.from({ length: most }, (_, k) =>
          h('span', { class: 'scoop' + (k < n ? ' in' : ''), onclick: () => { n = k + 1; redraw(); } })
        )
      );
    };
    redraw();
    return h(
      'div',
      {},
      cups,
      h(
        'div',
        { class: 'counter' },
        h('button', { class: 'bump', type: 'button', onclick: () => { if (n > least) { n -= 1; redraw(); } } }, '−'),
        read,
        h('button', { class: 'bump', type: 'button', onclick: () => { if (n < most) { n += 1; redraw(); } } }, '+')
      ),
      h('div', { class: 'row' }, h('button', { class: 'btn primary', onclick: () => { if (!st.done) onCommit(n); } }, verb))
    );
  }

  GESTURES.mix = (w, done) =>
    scoops(Math.max(0, w.most - st.fuel), 0, st.fuel > 0 ? 'mix that many more' : 'mix that many', (n) => {
      // `+=`, not `=`. A remix is a top-up: the child has gone back to the
      // kitchen with scoops already in the tin, and replacing the figure would
      // quietly throw away fuel they still had.
      st.fuel += n;
      done(true);
    });

  GESTURES.burn = (w, done) => {
    // An empty tin offers nothing to pour. `Math.max(1, st.fuel)` used to let a
    // burn happen anyway, which took the fuel to minus one and put it on the
    // gauge.
    if (st.fuel <= 0) {
      return h(
        'div',
        {},
        h('p', { class: 'said' }, 'The tin is empty. There is nothing to pour.'),
        h('div', { class: 'row' }, h('button', { class: 'btn primary', onclick: () => remix() }, 'go and mix more →'))
      );
    }
    return scoops(Math.min(w.most, st.fuel), 1, 'burn it', (n) => {
      st.burnsLeft -= 1;
      if (past(st.at, n)) {
        // **Lost in space costs the position, not the tin.**
        //
        // The first draft spent the fuel here too, on the grounds that the
        // rocket really did go. `check-mission.mjs` flew a mission with a
        // child burning random amounts and measured what that rule costs:
        // 141 scoops spent to travel 15 spaces, 94 of them wasted, and five
        // trips to the kitchen. The pattern was a child sitting on a
        // checkpoint overshooting again and again, paying a full cup each
        // time and learning nothing, because the punishment arrived twice.
        //
        // The owner's blueprint never had a fuel penalty: too far and you go
        // back to the checkpoint and try the burn again, with everything you
        // had. That is the rule, so the launch aborts and the fuel stays in
        // the tin. Undershooting still costs -- the scoops that moved the
        // rocket are gone even if a checkpoint later takes the ground back --
        // so mixing too little is still the mistake step 4 is about.
        st.lost += 1;
        st.at = backTo(st.at);
        st.burnsLeft = M.burns;
        done(false, 'lost');
      } else {
        st.fuel -= n;
        st.at += n;
        if (st.at === M.moon) {
          st.landed = true;
          done(true, 'landed');
        } else if (st.burnsLeft <= 0) {
          st.lost += 1;
          st.at = backTo(st.at);
          st.burnsLeft = M.burns;
          done(false, 'outofburns');
        } else {
          done(true);
        }
      }
    });
  };

  // The angle. The physics is /play/hop.json's, the picture is gap.js's, and
  // this file has no opinion about either.
  GESTURES.lean = (w, done) => {
    let angle = 45;
    let shot = null;
    const stage = h('div', { class: 'stage aimstage' });
    const reading = h('span', { class: 'reading' }, '45°');
    const note = h('p', { class: 'said' }, 'steep, or flat? try both.');

    const ask = async () => {
      const q = new URLSearchParams({ angle: angle, speed: w.speed, gap: w.gap });
      const res = await fetch('/play/hop.json?' + q.toString());
      if (!res.ok) throw new Error('hop.json said ' + res.status);
      return res.json();
    };
    const set = async (v) => {
      angle = Math.max(w.low, Math.min(w.high, v));
      reading.textContent = angle.toFixed(0) + '\u00b0';
      try {
        shot = await ask();
        stage.replaceChildren(window.drawGap(shot, 0));
        note.textContent = shot.clears ? 'that gets across — let go!' : 'short of the far side';
      } catch (e) {
        note.textContent = 'could not work out the arc';
      }
    };
    const slider = h('input', {
      type: 'range',
      min: w.low,
      max: w.high,
      step: 1,
      value: 45,
      class: 'lean',
      oninput: (e) => set(Number(e.target.value)),
    });
    set(45);
    return h(
      'div',
      {},
      stage,
      h('div', { class: 'leanrow' }, h('span', { class: 'gl' }, 'lean'), slider, reading),
      note,
      h('div', { class: 'row' }, h('button', { class: 'btn primary', onclick: () => { if (!st.done) done(!!(shot && shot.clears)); } }, 'let it go →'))
    );
  };

  // -- the step ------------------------------------------------------------------
  function paint() {
    const step = M.steps[st.i];
    const last = st.i >= M.steps.length - 1;
    const isBurn = step.wants.kind === 'burn';
    const isMix = step.wants.kind === 'mix';

    const pips = h(
      'div',
      { class: 'pips' },
      M.steps.map((_, k) => h('div', { class: 'pip' + (k < st.i ? ' good' : k === st.i ? ' at' : '') }))
    );

    // **The gauges and the track are refreshed in place, not re-rendered.**
    //
    // The first draft called `render()` from `done()` so the fuel and the
    // rocket would move. `render()` rebuilds the whole sheet from `paint()`,
    // which builds a *fresh* `why` -- so the explanation was appended and then
    // thrown away in the same tick, and the page looked like it had ignored
    // the answer. Keeping handles on the two things that change is the whole
    // fix.
    const gbox = h('div', {}, gauges());
    const tbox = h('div', {}, track());
    const why = h('div', {});
    const refresh = () => {
      gbox.replaceChildren(gauges());
      tbox.replaceChildren(track());
    };

    const onwards = (what) => {
      if (st.landed) {
        return h('button', { class: 'btn primary', onclick: finish }, 'land it 🎉');
      }
      if (what === 'lost' || what === 'outofburns') {
        return h('button', { class: 'btn primary', onclick: again }, 'back to space ' + st.at + ' — go again');
      }
      // Out of fuel, wherever it happens. The first draft excluded the last
      // step, which is the one step where running dry is most likely and the
      // only one where it matters.
      if (isBurn && st.fuel <= 0) {
        return h('button', { class: 'btn primary', onclick: remix }, 'the tin is empty — go and mix more');
      }
      // A top-up goes back to the rocket, not forward through the fizz and the
      // lock again.
      if (isMix && st.remixFrom !== null) {
        return h('button', { class: 'btn primary', onclick: resume }, 'back to the rocket →');
      }
      // **The last step is a loop, not an exit.** Three burns is a leg, not the
      // whole flight: a third burn that lands short has not finished anything.
      // Advancing here walked off the end of `steps` and `paint()` threw on an
      // undefined step, which is a blank page with an error in the console.
      if (isBurn && last) {
        return h('button', { class: 'btn primary', onclick: again }, 'burn again →');
      }
      if (last) {
        return h('button', { class: 'btn primary', onclick: finish }, 'finish');
      }
      return h('button', { class: 'btn primary', onclick: next }, 'next step →');
    };

    const done = (ok, what) => {
      if (st.done) return;
      st.done = true;
      refresh();
      const lead =
        what === 'landed'
          ? 'touchdown.'
          : what === 'lost'
            ? 'too far — the launch aborted, and the fuel is still in the tin'
            : what === 'outofburns'
              ? 'out of burns — back to the checkpoint'
              : ok
                ? 'that is it — and here is why'
                : 'here is what happened';
      why.append(
        h(
          'div',
          { class: 'why' },
          h('span', { class: 'lead' }, lead),
          h('p', {}, step.why),
          h('div', { class: 'row', style: 'margin-top:.9rem' }, onwards(what))
        )
      );
      why.scrollIntoView({ behavior: 'smooth', block: 'end' });
    };

    const gesture = (GESTURES[step.wants.kind] || GESTURES.nothing)(step.wants, done);

    return h(
      'div',
      { class: 'sheet console' },
      pips,
      h('p', { class: 'phase' }, step.phase),
      gbox,
      tbox,
      step.hands
        ? h('div', { class: 'hands' }, h('span', { class: 'hl' }, 'in the room'), h('p', {}, step.hands))
        : null,
      h('p', { class: 'prompt' }, step.say),
      gesture,
      why
    );
  }

  const next = () => {
    if (st.i + 1 >= M.steps.length) return finish();
    st.i += 1;
    st.done = false;
    if (M.steps[st.i].wants.kind === 'burn' && st.burnsLeft <= 0) st.burnsLeft = M.burns;
    render();
  };
  const again = () => {
    st.done = false;
    render();
  };
  const remix = () => {
    // Back to the kitchen. The recovery is physical on purpose: running dry is
    // the consequence of step 4, so the fix is to go and do step 4 again, with
    // a real spoon.
    st.remixFrom = st.i;
    st.i = M.steps.findIndex((s2) => s2.wants.kind === 'mix');
    st.done = false;
    render();
  };
  const resume = () => {
    st.i = st.remixFrom === null ? st.i : st.remixFrom;
    st.remixFrom = null;
    st.burnsLeft = M.burns;
    st.done = false;
    render();
  };

  function finish() {
    app.replaceChildren(
      h(
        'div',
        { class: 'sheet console' },
        h('h2', {}, st.landed ? 'On the Moon.' : 'Back on the ground.'),
        h(
          'p',
          { class: 'hk' },
          st.landed
            ? 'Leave the rocket where it landed. It should still be there tomorrow.'
            : 'The rocket is still in one piece, which is most of it.'
        ),
        h(
          'p',
          {},
          st.lost === 0
            ? 'Straight there, first go.'
            : st.lost === 1
              ? 'Lost in space once, and found the way back.'
              : 'Lost in space ' + st.lost + ' times, and kept going, which is the harder thing.'
        ),
        h('p', { class: 'quiet' }, 'Fuel left in the tin: ' + st.fuel + ' of ' + M.tin + '.'),
        h(
          'div',
          { class: 'row', style: 'margin-top:1rem' },
          h('a', { class: 'btn primary', href: '/mission?attempt=' + (attemptOf() + 1) }, 'another mission'),
          h('a', { class: 'btn ghost', href: '/learn' }, 'today\u2019s lessons')
        )
      )
    );
  }

  function render() {
    app.replaceChildren(paint());
  }

  // -- the setup sheet, shown before step 1 ---------------------------------------
  function briefing() {
    return h(
      'div',
      { class: 'sheet console' },
      h('h2', {}, M.title),
      M.placeholder
        ? h('p', { class: 'want waiting' }, M.want)
        : h('p', { class: 'want' }, M.want),
      h('p', { class: 'hk' }, 'Ten steps. The screen holds the numbers; everything else happens on your floor.'),
      h('h3', { class: 'kith' }, 'before you start'),
      h('ul', { class: 'kit' }, M.kit.map((k) => h('li', {}, k))),
      h(
        'div',
        { class: 'row', style: 'margin-top:1.1rem' },
        h('button', { class: 'btn primary', onclick: () => { st.burnsLeft = M.burns; render(); } }, 'everything is ready →')
      )
    );
  }

  const attemptOf = () => Number(new URLSearchParams(location.search).get('attempt') || 0) || 0;

  async function start() {
    const q = new URLSearchParams();
    const a = attemptOf();
    if (a) q.set('attempt', a);
    try {
      const res = await fetch('/mission/today.json' + (q.toString() ? '?' + q : ''));
      if (!res.ok) throw new Error('today.json said ' + res.status);
      M = await res.json();
    } catch (e) {
      app.replaceChildren(h('div', { class: 'sheet' }, h('h2', {}, 'No mission today'), h('p', { class: 'hk' }, String(e.message || e))));
      return;
    }
    app.replaceChildren(briefing());
  }

  start();
})();
