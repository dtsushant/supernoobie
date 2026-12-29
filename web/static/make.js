// ===========================================================================
// make.js -- the character workshop.
//
// The page holds NO copy of anything Rust decides. The knob ranges, the
// papers, the room the character stands in and the position of every piece
// all arrive in `/make/who.json`. Move a knob and it asks Rust again. That
// costs one tiny same-host request per change and buys the thing this project
// keeps paying for in bugs: exactly one place where the geometry lives.
//
// Nothing here is stored on a server. A character IS its ten-character code,
// so "keeping" one means putting it in the address bar and in this browser's
// own storage, and sharing one means sharing a link.
// ===========================================================================
(function () {
  'use strict';

  // Which knob each row drives. The *ranges* are not here -- they come from
  // `tops` -- only the order and the words.
  const SHAPE = [
    [0, 'head'],
    [1, 'eyes'],
    [2, 'eyes apart'],
    [3, 'body'],
    [4, 'legs'],
    [5, 'arms'],
    [6, 'hat'],
  ];
  const PAPER = [
    [7, 'skin', 'skins'],
    [8, 'shirt', 'papers'],
    [9, 'trousers', 'papers'],
  ];

  const KEY = 'supernoobie.who';

  let boot = null; // the last answer from Rust
  let knobs = null; // ten small numbers
  let waiting = null; // debounce handle

  const root = document.getElementById('make');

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

  const code = () => knobs.map((n) => n.toString(36)).join('');

  async function ask(c) {
    const r = await fetch('/make/who.json' + (c ? '?c=' + encodeURIComponent(c) : ''));
    if (!r.ok) throw new Error('who.json said ' + r.status);
    return r.json();
  }

  // Put the character in the address bar and in this browser, so a reload or
  // a shared link opens the same person. Nothing leaves the machine.
  function remember() {
    const c = code();
    try {
      localStorage.setItem(KEY, c);
    } catch (e) {
      /* a locked-down browser is not an error here */
    }
    history.replaceState(null, '', '?c=' + c);
  }

  function set(i, v) {
    const top = boot.tops[i];
    const next = Math.max(0, Math.min(top, v));
    if (next === knobs[i]) return;
    knobs[i] = next;
    drawControls(); // the knob answers at once
    clearTimeout(waiting);
    waiting = setTimeout(refresh, 40); // the picture follows from Rust
  }

  async function refresh() {
    try {
      boot = await ask(code());
      drawStage();
      remember();
      say('');
    } catch (e) {
      say('could not reach the paper cupboard — try again');
    }
  }

  function say(words) {
    const box = document.querySelector('.said');
    if (box) box.textContent = words;
  }

  // ---- the two halves of the page ---------------------------------------

  function drawStage() {
    const stage = document.querySelector('.stage');
    if (!stage) return;
    stage.replaceChildren(
      window.drawCutout(boot.who, {
        ground: true,
        label: 'the character you are making',
      }),
    );
  }

  function dots(value, top) {
    const row = h('div', { class: 'dots' });
    for (let k = 0; k <= top; k++)
      row.append(h('i', { class: k <= value ? 'on' : null }));
    return row;
  }

  function shapeRow(i, word) {
    const top = boot.tops[i];
    const v = knobs[i];
    return h(
      'div',
      { class: 'knob' },
      h('span', { class: 'word' }, word),
      h(
        'button',
        {
          type: 'button',
          'aria-label': 'less ' + word,
          disabled: v <= 0 ? '' : null,
          onclick: () => set(i, v - 1),
        },
        '\u2212',
      ),
      dots(v, top),
      h(
        'button',
        {
          type: 'button',
          'aria-label': 'more ' + word,
          disabled: v >= top ? '' : null,
          onclick: () => set(i, v + 1),
        },
        '+',
      ),
    );
  }

  function paperRow(i, word, which) {
    const list = boot[which];
    return h(
      'div',
      { class: 'knob paperknob' },
      h('span', { class: 'word' }, word),
      h(
        'div',
        { class: 'papers' },
        list.map((colour, k) =>
          h('button', {
            type: 'button',
            style: 'background:' + colour,
            'aria-label': word + ' ' + (k + 1),
            'aria-pressed': knobs[i] === k ? 'true' : 'false',
            onclick: () => set(i, k),
          }),
        ),
      ),
    );
  }

  function drawControls() {
    const box = document.querySelector('.knobs');
    if (!box) return;
    box.replaceChildren(
      ...SHAPE.map(([i, w]) => shapeRow(i, w)),
      ...PAPER.map(([i, w, which]) => paperRow(i, w, which)),
    );
  }

  // A shuffle is the most fun button in any character maker, and it is safe
  // here for the reason the lessons can never use one: a character is not a
  // question, so there is no answer for chance to spoil.
  function shuffle() {
    knobs = boot.tops.map((t) => Math.floor(Math.random() * (t + 1)));
    drawControls();
    refresh();
  }

  function build() {
    root.replaceChildren(
      h('h1', {}, 'make somebody'),
      h(
        'p',
        { class: 'sub' },
        'Ten numbers make a person. Nothing is saved anywhere — they live in the link.',
      ),
      h('div', { class: 'stage' }),
      h('div', { class: 'knobs' }),
      h(
        'div',
        { class: 'doings' },
        h('button', { type: 'button', onclick: shuffle }, 'somebody else'),
        h(
          'button',
          {
            type: 'button',
            class: 'keep',
            onclick: async () => {
              remember();
              const link = location.href;
              try {
                await navigator.clipboard.writeText(link);
                say('copied — that link is them');
              } catch (e) {
                say('they are in the address bar — copy that link');
              }
            },
          },
          'this is me',
        ),
        h('a', { href: '/play' }, 'take them to the gap'),
        h('a', { href: '/' }, 'back'),
      ),
      h('p', { class: 'said' }, ''),
    );
    drawStage();
    drawControls();
  }

  async function start() {
    const fromLink = new URLSearchParams(location.search).get('c');
    let saved = null;
    try {
      saved = localStorage.getItem(KEY);
    } catch (e) {
      /* fine */
    }
    try {
      boot = await ask(fromLink || saved || '');
      knobs = boot.who.code.split('').map((c) => parseInt(c, 36));
      build();
      remember();
    } catch (e) {
      root.replaceChildren(
        h('p', { class: 'waiting' }, 'the paper cupboard is shut — reload to try again'),
      );
    }
  }

  start();
})();
