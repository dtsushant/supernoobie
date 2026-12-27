// figure.js — the six figures, and the two helpers that build them.
//
// ## Why this is its own file
//
// Because two pages now draw the same pictures. `/learn` draws them inside a
// round and as the tiles of its picture menu; the front door draws them as the
// tiles of the whole shelf, so a child can pick a lesson off the first page
// without anybody reading them a list. The renderers were written for the
// first page and are unchanged by the second -- which is the test of whether
// they were the right shape: a figure describes a MEANING (subject / other /
// key / quiet) and the stylesheet says what that looks like, so the same SVG
// drops onto a warm front door and a warm lesson sheet with no argument.
//
// Loaded before the page's own script, as a plain script rather than a module,
// so `h`, `s`, `toneOf` and `drawFigure` are simply there. Both pages want all
// four, and a build step to say so would be the only build step in the
// project.
//
// Everything here is a pure function of its argument. No fetching, no state,
// no knowledge of which page it is on.

'use strict';

// ---------------------------------------------------------------------------
// DOM helpers
// ---------------------------------------------------------------------------

function h(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const k in attrs || {}) {
    if (k === 'class') e.className = attrs[k];
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), attrs[k]);
    else if (attrs[k] !== null && attrs[k] !== undefined) e.setAttribute(k, attrs[k]);
  }
  for (const c of kids.flat()) {
    if (c === null || c === undefined || c === false) continue;
    // **Always a text node, never innerHTML.** Lesson text comes from the
    // server and is ours, but "ours today" is a poor reason to build a page by
    // string concatenation, and `textContent` costs nothing.
    e.append(typeof c === 'string' || typeof c === 'number' ? document.createTextNode(String(c)) : c);
  }
  return e;
}

const NS = 'http://www.w3.org/2000/svg';

function s(tag, attrs, ...kids) {
  const e = document.createElementNS(NS, tag);
  for (const k in attrs || {}) {
    if (attrs[k] !== null && attrs[k] !== undefined) e.setAttribute(k, attrs[k]);
  }
  for (const c of kids.flat()) {
    if (c === null || c === undefined || c === false) continue;
    e.append(typeof c === 'string' || typeof c === 'number' ? document.createTextNode(String(c)) : c);
  }
  return e;
}

// A meaning, turned into the colour the stylesheet chose for it. One function,
// so the mapping exists once.
const toneOf = (t) => `var(--${t || 'quiet'})`;

// ---------------------------------------------------------------------------
// the six figures
// ---------------------------------------------------------------------------

function svgBox(w, hh) {
  return s('svg', {
    viewBox: `0 0 ${w} ${hh}`,
    role: 'img',
    preserveAspectRatio: 'xMidYMid meet',
  });
}

// Dots. `pair` fills COLUMN by column so that pairs form and a leftover dot
// stands on its own — which is what makes odd and even visible rather than
// stated. Without it, filling runs along each row in reading order.
function drawDots(v) {
  const rows = Math.max(1, Math.min(12, v.rows | 0));
  const cols = Math.max(1, Math.min(14, v.cols | 0));
  const lit = Math.max(0, Math.min(rows * cols, v.lit | 0));
  // How many of the trailing EMPTY circles are crossed out rather than dashed.
  // Clamped to the empty ones: striking a filled circle would say two opposite
  // things at once, and a lesson that asked for it has a bug, not a figure.
  const struck = Math.max(0, Math.min(rows * cols - lit, v.struck | 0));
  const firstStruck = rows * cols - struck;
  const gap = 34;
  const r = 12;
  const pad = 22;
  const W = cols * gap + pad * 2;
  const H = rows * gap + pad * 2;
  const g = svgBox(W, H);
  g.setAttribute(
    'aria-label',
    struck
      ? `${lit} of ${rows * cols} dots, ${struck} crossed out`
      : `${lit} of ${rows * cols} dots`
  );

  // Pairing lines go behind the dots.
  if (v.pair && rows === 2) {
    for (let c = 0; c < cols; c++) {
      const bothLit = (c + 1) * 2 <= lit;
      if (!bothLit) continue;
      const x = pad + c * gap + gap / 2;
      g.append(
        s('line', {
          x1: x, y1: pad + gap / 2, x2: x, y2: pad + gap + gap / 2,
          stroke: toneOf('key'), 'stroke-width': 3, opacity: 0.45,
        })
      );
    }
  }

  for (let c = 0; c < cols; c++) {
    for (let row = 0; row < rows; row++) {
      const index = v.pair && rows === 2 ? c * rows + row : row * cols + c;
      // What arrives as ONE thing. On a ten-frame the unit is the dot, because
      // the lesson is counting; on a seven-by-eight array it is the ROW,
      // because the lesson is that eight sevens are seven rows of eight. Not a
      // speed fix -- a figure of sixty dots arriving one by one would also be
      // teaching the wrong thing about what is in front of you.
      const beat = rows * cols <= 20 ? index : row;
      const on = index < lit;
      const gone = index >= firstStruck;
      const cx = pad + c * gap + gap / 2;
      const cy = pad + row * gap + gap / 2;
      g.append(
        s('circle', {
          cx,
          cy,
          r,
          // The order the figure is MEANT to be read in, handed to the
          // stylesheet as `--i` so it can stagger. A counting figure that
          // counts ITSELF in is the lesson, not decoration: a four-year-old
          // watching six dots arrive one at a time is being shown what six
          // means. Empty circles that are merely empty stay still -- only the
          // lit ones (arriving) and the struck ones (leaving) are events.
          class: on ? 'lit' : gone ? 'gone' : null,
          style: on ? `--i:${beat}` : gone ? `--i:${lit + (index - firstStruck)}` : null,
          fill: on ? toneOf('subject') : 'none',
          // A struck circle gets a SOLID outline so the cross has something to
          // sit on; an ordinary empty one stays dashed.
          stroke: on ? 'none' : toneOf(gone ? 'other' : 'quiet'),
          'stroke-width': 2,
          'stroke-dasharray': on || gone ? null : '3 3',
        })
      );
      // The cross. Two strokes, drawn over the circle, meaning "this one is
      // not here any more" -- which a four-year-old reads without a word of
      // English, and which is the entire point of the field.
      if (gone) {
        const d = r * 0.78;
        for (const [x1, y1, x2, y2] of [
          [cx - d, cy - d, cx + d, cy + d],
          [cx - d, cy + d, cx + d, cy - d],
        ]) {
          g.append(
            s('line', {
              x1, y1, x2, y2,
              class: 'gone',
              style: `--i:${lit + (index - firstStruck)}`,
              stroke: toneOf('other'),
              'stroke-width': 3,
              'stroke-linecap': 'round',
            })
          );
        }
      }
    }
  }
  return g;
}

function drawBars(v) {
  const bars = (v.bars || []).slice(0, 8);
  if (!bars.length) return svgBox(10, 10);
  const max = Math.max(...bars.map((b) => Math.abs(b.value)), 1e-9);
  const rowH = 44;
  const W = 520;
  const labelW = 190;
  const H = bars.length * rowH + 16;
  const g = svgBox(W, H);
  bars.forEach((b, i) => {
    const y = 8 + i * rowH;
    const w = Math.max(3, ((W - labelW - 24) * Math.abs(b.value)) / max);
    g.append(s('text', { x: 0, y: y + rowH / 2 + 5 }, b.label));
    g.append(
      s('rect', {
        x: labelW, y: y + 7, width: w, height: rowH - 22,
        rx: 6, fill: toneOf(b.tone),
        // A bar that grows out of its label says "this much" in a way a bar
        // that is simply there does not.
        class: 'bar', style: `--i:${i}`,
      })
    );
  });
  return g;
}

function drawLine(v) {
  const from = v.from;
  const to = v.to;
  const span = Math.max(1e-9, to - from);
  const W = 560;
  const H = 110;
  const pad = 30;
  const X = (x) => pad + ((x - from) / span) * (W - pad * 2);
  const axis = 72;
  const g = svgBox(W, H);
  g.append(s('line', { x1: pad, y1: axis, x2: W - pad, y2: axis, stroke: toneOf('quiet'), 'stroke-width': 2 }));

  // Ticks, but never more than will fit. A step of 1 over a range of 300 would
  // be a grey smear; thinning it keeps the line readable and costs nothing,
  // since the marks carry the meaning.
  const count = Math.round(span / (v.step || 1));
  const every = Math.max(1, Math.ceil(count / 24));
  for (let k = 0; k <= count; k += every) {
    const x = X(from + k * (v.step || 1));
    g.append(s('line', { x1: x, y1: axis - 6, x2: x, y2: axis + 6, stroke: toneOf('quiet'), 'stroke-width': 2 }));
  }

  (v.marks || []).forEach((m, i) => {
    const x = X(m.at);
    // Markers land in the order they were listed, which is the order the
    // lesson means them to be read -- a hop from one number to the next lands
    // after the number it hopped from.
    g.append(s('circle', { cx: x, cy: axis, r: 9, fill: toneOf(m.tone), class: 'mark', style: `--i:${i}` }));
    if (m.label) {
      g.append(
        s('text', {
          x, y: axis - 20, 'text-anchor': 'middle', class: 'big mark',
          style: `--i:${i}`, fill: toneOf(m.tone),
        }, m.label)
      );
    }
  });
  return g;
}

function drawPie(v) {
  const total = Math.max(1, Math.min(24, v.total | 0));
  const shaded = Math.max(0, Math.min(total, v.shaded | 0));
  const R = 85;
  const C = 100;
  const g = svgBox(200, 200);
  g.setAttribute('aria-label', `${shaded} of ${total} shaded`);
  for (let k = 0; k < total; k++) {
    // Start at twelve o'clock and go clockwise, which is how anybody cuts a
    // cake and how everybody reads one.
    const a0 = (k / total) * Math.PI * 2 - Math.PI / 2;
    const a1 = ((k + 1) / total) * Math.PI * 2 - Math.PI / 2;
    const x0 = C + R * Math.cos(a0);
    const y0 = C + R * Math.sin(a0);
    const x1 = C + R * Math.cos(a1);
    const y1 = C + R * Math.sin(a1);
    const big = a1 - a0 > Math.PI ? 1 : 0;
    g.append(
      s('path', {
        d: total === 1
          ? `M ${C - R} ${C} A ${R} ${R} 0 1 1 ${C + R} ${C} A ${R} ${R} 0 1 1 ${C - R} ${C} Z`
          : `M ${C} ${C} L ${x0} ${y0} A ${R} ${R} 0 ${big} 1 ${x1} ${y1} Z`,
        fill: k < shaded ? toneOf('subject') : 'none',
        stroke: toneOf('quiet'),
        'stroke-width': 2,
        // Three quarters shaded is three slices arriving, not a shape that was
        // always three-quarters full.
        class: k < shaded ? 'slice' : null,
        style: k < shaded ? `--i:${k}` : null,
      })
    );
  }
  return g;
}

// Squared paper with arrows on it. The complex plane, a pair of vectors, an
// eigenvector and its image, the parallelogram of a determinant.
function drawPlane(v) {
  const span = Math.max(2, v.span || 5);
  const W = 420;
  const C = W / 2;
  const k = (W / 2 - 24) / span;
  const X = (x) => C + x * k;
  const Y = (y) => C - y * k; // y counts UP, as mathematics does and screens do not
  const g = svgBox(W, W);

  for (let i = -Math.floor(span); i <= Math.floor(span); i++) {
    const on0 = i === 0;
    g.append(s('line', { x1: X(i), y1: 0, x2: X(i), y2: W, stroke: toneOf('quiet'), 'stroke-width': on0 ? 2 : 1, opacity: on0 ? 0.9 : 0.3 }));
    g.append(s('line', { x1: 0, y1: Y(i), x2: W, y2: Y(i), stroke: toneOf('quiet'), 'stroke-width': on0 ? 2 : 1, opacity: on0 ? 0.9 : 0.3 }));
  }

  if ((v.fill || []).length >= 3) {
    g.append(
      s('polygon', {
        points: v.fill.map((d) => `${X(d.at[0])},${Y(d.at[1])}`).join(' '),
        fill: toneOf('key'),
        opacity: 0.18,
        stroke: toneOf('key'),
        'stroke-width': 2,
      })
    );
  }

  for (const a of v.arrows || []) {
    const [x0, y0] = a.from;
    const [x1, y1] = a.to;
    const dx = X(x1) - X(x0);
    const dy = Y(y1) - Y(y0);
    const len = Math.hypot(dx, dy) || 1;
    const head = Math.min(13, len * 0.35);
    const ux = dx / len;
    const uy = dy / len;
    // Stop the shaft short of the point so the head is a head and not a blob.
    g.append(
      s('line', {
        x1: X(x0), y1: Y(y0),
        x2: X(x1) - ux * head * 0.8, y2: Y(y1) - uy * head * 0.8,
        stroke: toneOf(a.tone), 'stroke-width': 3, 'stroke-linecap': 'round',
      })
    );
    g.append(
      s('polygon', {
        points: [
          `${X(x1)},${Y(y1)}`,
          `${X(x1) - ux * head + uy * head * 0.5},${Y(y1) - uy * head - ux * head * 0.5}`,
          `${X(x1) - ux * head - uy * head * 0.5},${Y(y1) - uy * head + ux * head * 0.5}`,
        ].join(' '),
        fill: toneOf(a.tone),
      })
    );
    if (a.label) {
      g.append(
        s('text', {
          x: X(x1) + ux * 16, y: Y(y1) + uy * 16 + 5,
          'text-anchor': ux < -0.3 ? 'end' : ux > 0.3 ? 'start' : 'middle',
          class: 'big', fill: toneOf(a.tone),
        }, a.label)
      );
    }
  }

  for (const d of v.dots || []) {
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 6, fill: toneOf(d.tone) }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 10, y: Y(d.at[1]) - 10 }, d.label));
  }
  return g;
}

function drawGraph(v) {
  const pts = v.pts || [];
  if (!pts.length) return svgBox(10, 10);
  const W = 480;
  const H = 320;
  const pad = 36;
  const xs = pts.map((p) => p[0]);
  // The curve decides the x range; the y range is clipped to something a
  // person can read. An exponential sampled over four doubling periods goes to
  // 16, and letting it set the scale would flatten everything else to the axis.
  const ys = pts.map((p) => p[1]).filter((y) => Number.isFinite(y));
  const x0 = Math.min(...xs);
  const x1 = Math.max(...xs);
  let y0 = Math.min(...ys, 0);
  let y1 = Math.max(...ys, 1);
  const extra = (y1 - y0) * 0.08 || 1;
  y0 -= extra;
  y1 += extra;
  const X = (x) => pad + ((x - x0) / (x1 - x0 || 1)) * (W - pad * 2);
  const Y = (y) => H - pad - ((y - y0) / (y1 - y0 || 1)) * (H - pad * 2);
  const g = svgBox(W, H);

  // Axes, drawn at zero if zero is on screen and at the edge if it is not.
  const ax = Math.min(Math.max(X(0), pad), W - pad);
  const ay = Math.min(Math.max(Y(0), pad), H - pad);
  g.append(s('line', { x1: pad, y1: ay, x2: W - pad, y2: ay, stroke: toneOf('quiet'), 'stroke-width': 1.5, opacity: 0.7 }));
  g.append(s('line', { x1: ax, y1: pad, x2: ax, y2: H - pad, stroke: toneOf('quiet'), 'stroke-width': 1.5, opacity: 0.7 }));
  if (v.xlabel) g.append(s('text', { x: W - pad, y: ay + 18, 'text-anchor': 'end' }, v.xlabel));
  if (v.ylabel) g.append(s('text', { x: ax + 6, y: pad - 8 }, v.ylabel));

  g.append(
    s('polyline', {
      points: pts.filter((p) => Number.isFinite(p[1])).map((p) => `${X(p[0])},${Y(p[1])}`).join(' '),
      fill: 'none',
      stroke: toneOf('subject'),
      'stroke-width': 3,
      'stroke-linejoin': 'round',
    })
  );

  for (const seg of v.segs || []) {
    g.append(
      s('line', {
        x1: X(seg.from[0]), y1: Y(seg.from[1]),
        x2: X(seg.to[0]), y2: Y(seg.to[1]),
        stroke: toneOf(seg.tone), 'stroke-width': 2.5, 'stroke-dasharray': '7 5',
      })
    );
  }

  for (const d of v.dots || []) {
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 6, fill: toneOf(d.tone) }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 9, y: Y(d.at[1]) - 9, fill: toneOf(d.tone) }, d.label));
  }
  return g;
}

function drawFigure(v) {
  if (!v) return null;
  const by = {
    dots: drawDots,
    bars: drawBars,
    line: drawLine,
    pie: drawPie,
    plane: drawPlane,
    graph: drawGraph,
  };
  const fn = by[v.kind];
  // An unknown kind means the server knows a figure this page does not. Draw
  // nothing rather than break the round — the question and its explanation are
  // still worth having, and a page that fell over would lose them too.
  if (!fn) return null;
  try {
    return h('figure', { class: 'fig' }, fn(v));
  } catch (e) {
    return null;
  }
}
