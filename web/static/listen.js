// ===========================================================================
// listen.js -- make the noise yourself.
//
// You can make a fart with your mouth far more easily than you can describe
// one. So: make it, and let the machine work out the numbers.
//
// The browser's whole job here is to get hold of the samples and hand them
// over. Every measurement -- the pitch, the harmonics, the flapping, the
// decay -- happens in `sound::listen`, because that is where the synthesiser
// lives and the two have to agree about what a pitch IS.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  const RATE = 22050; // what we send, and what the analysis assumes
  const MOST = 4; // seconds; longer is all tail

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

  const where = document.getElementById('ear');
  let audio = null;
  let recorder = null;
  let chunks = [];
  let mine = null; // the AudioBuffer they made
  let shape = null;

  const say = h('p', { class: 'saying' }, 'Press and hold, and make the noise.');
  const bars = s('g', {});
  const spectrum = s('svg', {
    viewBox: '0 0 25 1.08',
    class: 'wave',
    preserveAspectRatio: 'none',
    role: 'img',
    'aria-label': 'how much of each harmonic is in the sound',
  });
  spectrum.appendChild(bars);

  const trackLine = s('polyline', { class: 'bar', points: '' });
  const track = s('svg', {
    viewBox: '0 0 100 100',
    class: 'wave',
    preserveAspectRatio: 'none',
    role: 'img',
    'aria-label': 'where the pitch went',
  });
  track.appendChild(trackLine);

  const numbers = h('pre', { class: 'numbers' }, '');
  const found = h('div', { class: 'dials' });

  function picture(box, label) {
    return h('div', {}, h('p', { class: 'sub tight' }, label), h('div', { class: 'sky wavebox' }, box));
  }

  // -- getting the samples --------------------------------------------------

  async function start() {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      chunks = [];
      recorder = new MediaRecorder(stream);
      recorder.ondataavailable = (e) => chunks.push(e.data);
      recorder.onstop = () => {
        stream.getTracks().forEach((t) => t.stop());
        done();
      };
      recorder.start();
      say.textContent = 'listening\u2026';
      setTimeout(() => recorder && recorder.state === 'recording' && recorder.stop(), MOST * 1000);
    } catch (e) {
      say.textContent = 'no microphone, or permission refused. Nothing is sent anywhere but here.';
    }
  }

  function stop() {
    if (recorder && recorder.state === 'recording') recorder.stop();
  }

  async function done() {
    say.textContent = 'taking it apart\u2026';
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!audio) audio = new Ctx();
      const raw = await new Blob(chunks).arrayBuffer();
      const decoded = await audio.decodeAudioData(raw);
      // Resample to one fixed rate so the analysis is the same analysis on
      // every machine. An OfflineAudioContext does the resampling properly;
      // picking every Nth sample does not, it folds the top of the sound back
      // down as a lower one -- the aliasing the sound crate keeps warning of.
      const off = new OfflineAudioContext(1, Math.ceil((decoded.duration * RATE) | 0), RATE);
      const src = off.createBufferSource();
      src.buffer = decoded;
      src.connect(off.destination);
      src.start();
      mine = await off.startRendering();

      const pcm = mine.getChannelData(0);
      const out = new Int16Array(pcm.length);
      for (let i = 0; i < pcm.length; i++) {
        out[i] = Math.max(-1, Math.min(1, pcm[i])) * 32767;
      }
      const res = await fetch('/listen/analyse?rate=' + RATE, {
        method: 'POST',
        headers: { 'Content-Type': 'application/octet-stream' },
        body: out.buffer,
      });
      const data = await res.json();
      if (!data.heard) {
        say.textContent = data.why || 'could not make anything of that';
        return;
      }
      show(data);
    } catch (e) {
      say.textContent = 'that did not record properly \u2014 try again';
    }
  }

  // -- showing what it found ------------------------------------------------

  function show(data) {
    shape = data.shape;
    bars.replaceChildren(
      ...data.harmonics.map((a, i) =>
        s('rect', { x: i + 0.6, y: 1.04 - Math.max(a, 0.004), width: 0.8, height: Math.max(a, 0.004), class: 'harm' }),
      ),
    );
    const pts = data.pitchTrack
      .map((p, i) => [i, p])
      .filter(([, p]) => p > 0)
      .map(([i, p]) => `${(i * 100) / data.pitchTrack.length},${100 - Math.min(100, (p / 400) * 100)}`);
    trackLine.setAttribute('points', pts.join(' '));

    const rows = [
      ['starts at', shape.pitch.toFixed(0) + ' Hz'],
      ['falls to', shape.to.toFixed(0) + ' Hz'],
      ['flaps', shape.flutter.toFixed(1) + ' a second'],
      ['each flap shuts', (shape.depth * 100).toFixed(0) + '%'],
      ['harmonics', String(shape.harmonics)],
      ['lasts', shape.decay.toFixed(2) + ' s'],
      ['breath', (shape.breath * 100).toFixed(0) + '%'],
    ];
    found.replaceChildren(
      ...rows.map(([k, v]) =>
        h('div', { class: 'dial flat' }, h('span', { class: 'word' }, k), h('span', { class: 'num' }, v)),
      ),
    );
    numbers.textContent =
      'Fart {\n' +
      Object.keys(shape)
        .map((k) => '    ' + k + ': ' + shape[k] + ',')
        .join('\n') +
      '\n}';
    say.textContent =
      shape.flutter > 4
        ? 'It flaps ' + shape.flutter.toFixed(0) + ' times a second. That is the brrrt.'
        : 'No flapping in that one \u2014 which is why a steady buzz sounds like a kazoo.';
  }

  function query() {
    return Object.keys(shape || {})
      .map((k) => k + '=' + shape[k])
      .join('&');
  }

  async function hearMine() {
    if (!mine || !audio) return;
    const src = audio.createBufferSource();
    src.buffer = mine;
    src.connect(audio.destination);
    src.start();
  }

  async function hearCopy() {
    if (!shape) return;
    const Ctx = window.AudioContext || window.webkitAudioContext;
    if (!audio) audio = new Ctx();
    const bytes = await (await fetch('/fart.wav?' + query())).arrayBuffer();
    const buf = await audio.decodeAudioData(bytes);
    const src = audio.createBufferSource();
    src.buffer = buf;
    src.connect(audio.destination);
    src.start();
  }

  const hold = h(
    'button',
    {
      type: 'button',
      class: 'keep big',
      onpointerdown: (e) => {
        e.preventDefault();
        start();
      },
      onpointerup: stop,
      onpointerleave: stop,
    },
    'hold and make the noise',
  );

  where.append(
    h('h1', {}, 'make the noise'),
    h(
      'p',
      { class: 'sub' },
      'You can make a fart with your mouth far more easily than you can describe one. ' +
        'So make it, and the machine will work out the numbers \u2014 what pitch it started ' +
        'at, where it fell to, how fast it flapped, and which harmonics are in it. ' +
        'Nothing leaves this page except the samples, and nothing is kept.',
    ),
    hold,
    say,
    picture(spectrum, 'the harmonics \u2014 how much of each circle is in it'),
    picture(track, 'where the pitch went'),
    found,
    h(
      'div',
      { class: 'tally' },
      h('button', { type: 'button', onclick: hearMine }, 'hear mine'),
      h('button', { type: 'button', onclick: hearCopy }, 'hear the copy'),
      h(
        'button',
        { type: 'button', onclick: () => shape && (location.href = '/noise?' + query()) },
        'open on the desk',
      ),
    ),
    numbers,
    h(
      'div',
      { class: 'knobs' },
      h('button', { type: 'button', onclick: () => (location.href = '/noise') }, 'the noise desk'),
      h('button', { type: 'button', onclick: () => (location.href = '/learn') }, 'back'),
    ),
  );
})();
