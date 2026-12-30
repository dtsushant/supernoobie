// ===========================================================================
// noise.js -- the desk.
//
// Every knob on `sound::kit::Fart`, on one page, because the person who has
// to decide whether a fart is funny cannot read Rust and should not have to
// ask somebody to rebuild a server to hear a different one.
//
// No synthesis here. The page sends numbers and gets back a WAV that `sound`
// rendered, so what is tuned here is exactly what the game plays -- the same
// bargain as the shapes and the arcs.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';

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
  function s(name, attrs) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  }

  // name, label, min, max, step, what it does
  const KNOBS = [
    ['pitch', 'starts at', 20, 600, 1, 'Hz', 'where the buzz begins'],
    ['to', 'falls to', 10, 400, 1, 'Hz', 'where it ends up as the pressure drains'],
    ['slide', 'falls over', 0.01, 0.8, 0.005, 's', 'how long the fall takes'],
    ['flutter', 'flaps', 0, 80, 0.5, '/s', 'the brrrt. Flat out at 0 it is a kazoo'],
    ['depth', 'flap shuts', 0, 0.99, 0.01, '', 'how far each flap closes'],
    ['breath', 'breath', 0, 1, 0.01, '', 'turbulence over the top. 0 is an instrument'],
    ['cut', 'breath is', 60, 6000, 20, 'Hz', 'how bright the turbulence is'],
    ['harmonics', 'harmonics', 1, 48, 1, '', 'how sharp the corner on each flap is'],
    ['decay', 'lasts', 0.02, 1.2, 0.01, 's', 'how long before it has gone'],
    ['attack', 'winds up', 0, 0.2, 0.002, 's', 'a hard start clicks; too soft is a sigh'],
    ['gain', 'loudness', 0, 1, 0.01, '', ''],
  ];

  const where = document.getElementById('desk');
  const value = {};
  const readout = {};
  const sliders = {};
  let audio = null;
  let timer = null;

  const pic = s('svg', {
    viewBox: '0 -1.1 420 2.2',
    class: 'wave',
    preserveAspectRatio: 'none',
    role: 'img',
    'aria-label': 'the shape of the sound',
  });
  const bars = s('g', {});
  pic.appendChild(s('line', { x1: 0, y1: 0, x2: 420, y2: 0, class: 'mid' }));
  pic.appendChild(bars);
  const picWrap = h('div', { class: 'sky wavebox' });
  picWrap.appendChild(pic);

  const lasting = h('span', { class: 'word' }, '');
  const numbers = h('pre', { class: 'numbers' }, '');

  function query() {
    return KNOBS.map(([k]) => k + '=' + value[k]).join('&');
  }

  async function play() {
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!audio) audio = new Ctx();
      if (audio.state === 'suspended') await audio.resume();
      const bytes = await (await fetch('/fart.wav?' + query())).arrayBuffer();
      const buf = await audio.decodeAudioData(bytes);
      const src = audio.createBufferSource();
      src.buffer = buf;
      src.connect(audio.destination);
      src.start();
    } catch (e) {
      lasting.textContent = 'no sound on this device';
    }
  }

  async function redraw() {
    const data = await (await fetch('/noise/wave.json?' + query())).json();
    const n = data.bars.length || 1;
    bars.replaceChildren(
      ...data.bars.map((b, i) =>
        s('line', {
          x1: (i * 420) / n,
          x2: (i * 420) / n,
          y1: -Math.max(0.004, b[1]),
          y2: -Math.min(-0.004, b[0]),
          class: 'bar',
        }),
      ),
    );
    lasting.textContent = data.seconds.toFixed(2) + ' s';
    numbers.textContent =
      'Fart {\n' +
      KNOBS.map(([k]) => '    ' + k + ': ' + data.shape[k] + ',').join('\n') +
      '\n}';
  }

  function changed(k) {
    readout[k].textContent = value[k];
    clearTimeout(timer);
    timer = setTimeout(redraw, 120);
  }

  function reset(push) {
    fetch('/noise/wave.json?push=' + push)
      .then((r) => r.json())
      .then((d) => {
        for (const [k] of KNOBS) {
          value[k] = d.shape[k];
          sliders[k].value = d.shape[k];
          readout[k].textContent = d.shape[k];
        }
        redraw();
      });
  }

  const rows = KNOBS.map(([k, label, lo, hi, step, unit, why]) => {
    const out = h('span', { class: 'reading' }, '');
    const input = h('input', {
      type: 'range',
      min: lo,
      max: hi,
      step: step,
      'aria-label': label,
      oninput: (e) => {
        value[k] = Number(e.target.value);
        changed(k);
      },
    });
    readout[k] = out;
    sliders[k] = input;
    return h(
      'div',
      { class: 'dial' },
      h('span', { class: 'word' }, label),
      input,
      h('span', { class: 'num' }, out, h('span', { class: 'unit' }, unit)),
      h('span', { class: 'why' }, why),
    );
  });

  where.append(
    h('h1', {}, 'the noise desk'),
    h(
      'p',
      { class: 'sub' },
      'Every knob on a fart. Nothing here makes a sound \u2014 it asks Rust for one, ' +
        'so what you tune is exactly what the game plays. Turn the flapping to zero ' +
        'and you get the kazoo this started as.',
    ),
    picWrap,
    h(
      'div',
      { class: 'tally' },
      h('button', { type: 'button', class: 'keep', onclick: play }, 'hear it'),
      lasting,
      h('button', { type: 'button', onclick: () => reset(0.25) }, 'a small one'),
      h('button', { type: 'button', onclick: () => reset(0.6) }, 'the default'),
      h('button', { type: 'button', onclick: () => reset(0.95) }, 'a big one'),
    ),
    h('div', { class: 'dials' }, ...rows),
    h('p', { class: 'sub' }, 'The numbers, if you find a good one \u2014 send me these:'),
    numbers,
    h(
      'div',
      { class: 'knobs' },
      h('button', { type: 'button', onclick: () => (location.href = '/listen') }, 'make the noise yourself'),
      h('button', { type: 'button', onclick: () => (location.href = '/flap') }, 'the corridor'),
      h('button', { type: 'button', onclick: () => (location.href = '/learn') }, 'back'),
    ),
  );

  // Arriving from `/listen` with a sound somebody actually made: start from
  // those numbers rather than from the default, so "open on the desk" lands
  // on what they just heard.
  const asked = new URLSearchParams(location.search);
  if (KNOBS.some(([k]) => asked.has(k))) {
    fetch('/noise/wave.json?' + asked.toString())
      .then((r) => r.json())
      .then((d) => {
        for (const [k] of KNOBS) {
          value[k] = d.shape[k];
          sliders[k].value = d.shape[k];
          readout[k].textContent = d.shape[k];
        }
        redraw();
      });
  } else {
    reset(0.6);
  }
})();
