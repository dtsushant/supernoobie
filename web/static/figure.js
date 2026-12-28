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

// A short, stable name derived from a string. Used only where SVG forces an
// id on us, which is a problem worth naming: ids are global to the PAGE, and
// the picture menu puts twenty-odd figures on one page at once. Deriving the
// id from the figure's own description keeps the renderer pure -- same figure,
// same id, every time -- and two copies of one shape sharing a definition is
// harmless, because the definition they share is the one they both want.
function fnv(str) {
  let x = 0x811c9dc5;
  for (let i = 0; i < str.length; i++) {
    x ^= str.charCodeAt(i);
    x = (x * 0x01000193) >>> 0;
  }
  return x.toString(36);
}

// A meaning, turned into the colour the stylesheet chose for it. One function,
// so the mapping exists once.
const toneOf = (t) => `var(--${t || 'quiet'})`;

// The same meaning, drawn as an EDGE. A filled shape with a rim a shade darker
// than its fill reads as an object sitting on the page; the same shape with no
// rim reads as a stain on it. Darkened toward warm brown rather than black, so
// a rim never looks like soot on this warm ground.
//
// This is not a fifth meaning. There are still four, `--subject` and the rest
// still decide what each one IS, and a repaint that changes them changes this
// with no line of its own. `edgeOf` only says how one of them is drawn.
const edgeOf = (t) => `color-mix(in srgb, var(--${t || 'quiet'}) 74%, #3b2a14)`;

// The same meaning, drawn as GROUND: present, but not competing with what sits
// on top of it. An empty place on a ten-frame is a place -- "nothing here yet"
// -- and leaving it as bare paper makes it a hole in the figure instead of the
// other half of what the figure is saying.
const washOf = (t, pct) => `color-mix(in srgb, var(--${t || 'quiet'}) ${pct}%, transparent)`;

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
          // A lit dot is a BEAD: its own tone, rimmed a shade darker so it has
          // an edge, and gleamed just below so it has a curve. A child reaches
          // for a thing, and a flat disc is not a thing. An empty dot is a
          // PLACE rather than a hole -- faintly washed, so "four of ten" shows
          // both the four and the ten.
          fill: on ? toneOf('subject') : washOf(gone ? 'other' : 'quiet', gone ? 13 : 15),
          // A struck circle gets a SOLID outline so the cross has something to
          // sit on; an ordinary empty one stays dashed.
          stroke: on ? edgeOf('subject') : toneOf(gone ? 'other' : 'quiet'),
          'stroke-width': on ? 1.5 : 2,
          'stroke-dasharray': on || gone ? null : '3 3',
        })
      );
      // The gleam, emitted immediately after its own circle so the stylesheet
      // can reach it with `circle.lit + ellipse.gleam` and the renderer needs
      // no second signal. An `ellipse` rather than a `circle` on purpose: the
      // counting round makes every `circle` in the figure a tap target, and a
      // gleam is not a thing anybody should be asked to count. The sibling
      // rule is also why a dot the LEARNER fills gets the same gleam as a dot
      // the page fills, without the counting bench knowing a gleam exists.
      g.append(
        s('ellipse', {
          cx: cx - r * 0.3,
          cy: cy - r * 0.34,
          rx: r * 0.4,
          ry: r * 0.28,
          class: 'gleam',
          style: `--i:${beat}`,
          fill: '#fff',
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
    const full = W - labelW - 24;
    const w = Math.max(3, (full * Math.abs(b.value)) / max);
    g.append(s('text', { x: 0, y: y + rowH / 2 + 5 }, b.label));
    // The track the bar runs in. Without it a short bar is just a short bar;
    // with it a short bar is visibly a small SHARE of the longest one, which is
    // the whole reason to draw bars instead of printing the numbers.
    g.append(
      s('rect', {
        x: labelW, y: y + 7, width: full, height: rowH - 22,
        rx: 7, fill: washOf('quiet', 13),
      })
    );
    g.append(
      s('rect', {
        x: labelW, y: y + 7, width: w, height: rowH - 22,
        rx: 7, fill: toneOf(b.tone),
        stroke: edgeOf(b.tone), 'stroke-width': 1,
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
  // A rail, not a hairline. The number line is the thing every mark on it is
  // measured against, so it is drawn like something a marker could land ON.
  g.append(
    s('line', {
      x1: pad, y1: axis, x2: W - pad, y2: axis,
      stroke: edgeOf('quiet'), 'stroke-width': 3, 'stroke-linecap': 'round',
    })
  );

  // Ticks, but never more than will fit. A step of 1 over a range of 300 would
  // be a grey smear; thinning it keeps the line readable and costs nothing,
  // since the marks carry the meaning.
  const count = Math.round(span / (v.step || 1));
  const every = Math.max(1, Math.ceil(count / 24));
  for (let k = 0; k <= count; k += every) {
    const at = from + k * (v.step || 1);
    const x = X(at);
    // Every fifth tick stands taller. Fives are how anybody actually reads a
    // ruler -- you find the long mark and count on from it -- and a row of
    // identical ticks hides them, which makes the line harder to read the more
    // carefully it is drawn.
    const tall = k % (every * 5) === 0;
    g.append(
      s('line', {
        x1: x, y1: axis - (tall ? 11 : 6), x2: x, y2: axis + (tall ? 11 : 6),
        stroke: tall ? edgeOf('quiet') : toneOf('quiet'),
        'stroke-width': tall ? 2.5 : 2,
        'stroke-linecap': 'round',
      })
    );
    // A tap target on every tick the line ACTUALLY draws, carrying the number
    // it stands for. Inert until a placing round switches it on, and invisible
    // always: it is a finger-sized hit area over a two-pixel tick, because a
    // tick drawn at the size a four-year-old can hit would be a tick nobody
    // could read past.
    //
    // Emitted by the renderer rather than worked out by the bench, so the
    // mapping from a number to a position on the screen exists in exactly one
    // place. A bench that recomputed it would agree today and drift the first
    // time the padding changes, and would drift silently.
    g.append(
      s('circle', {
        cx: x, cy: axis, r: 16,
        fill: 'transparent', class: 'tick', 'data-at': at.toFixed(4),
      })
    );
  }

  (v.marks || []).forEach((m, i) => {
    const x = X(m.at);
    // Markers land in the order they were listed, which is the order the
    // lesson means them to be read -- a hop from one number to the next lands
    // after the number it hopped from.
    // A ring arriving with the marker: the PLACE it landed on, not a dot that
    // happens to be sitting there.
    g.append(
      s('circle', {
        cx: x, cy: axis, r: 15, fill: 'none',
        stroke: washOf(m.tone, 34), 'stroke-width': 3,
        class: 'mark', style: `--i:${i}`,
      })
    );
    g.append(
      s('circle', {
        cx: x, cy: axis, r: 9,
        fill: toneOf(m.tone), stroke: edgeOf(m.tone), 'stroke-width': 1.5,
        class: 'mark', style: `--i:${i}`,
      })
    );
    if (m.label) {
      // A gap -- a mark drawn as a bare `?` -- is tagged so a fill round can
      // find the one place a tile is meant to drop into. Tagged by an
      // attribute rather than by reading the text back out, because the figure
      // checker's DOM matches on tag and attribute, never on text content, and
      // a seam the checker cannot cross is a seam no test can cross. `data-at`
      // carries the number that belongs there, the same way a tick does, so
      // the bench never has to recompute a position the renderer already knows.
      const gap = m.label === '?';
      g.append(
        s('text', {
          x, y: axis - 20, 'text-anchor': 'middle',
          class: 'big mark' + (gap ? ' gap' : ''),
          'data-gap': gap ? m.at.toFixed(4) : null,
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
        fill: k < shaded ? toneOf('subject') : washOf('quiet', 13),
        stroke: k < shaded ? edgeOf('subject') : toneOf('quiet'),
        'stroke-width': k < shaded ? 1.5 : 2,
        // Three quarters shaded is three slices arriving, not a shape that was
        // always three-quarters full.
        class: k < shaded ? 'slice' : null,
        style: k < shaded ? `--i:${k}` : null,
      })
    );
  }
  // The crust, drawn last and over everything. Twelve slice edges meeting bare
  // background look like a broken plate; one ring closes it into a cake.
  g.append(
    s('circle', {
      cx: C, cy: C, r: R, fill: 'none',
      stroke: edgeOf('quiet'), 'stroke-width': 2,
    })
  );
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
    // The two axes are drawn as axes and the rest as paper. Before, all
    // twenty-one lines were the same line at two opacities, and the eye had to
    // hunt for the origin.
    const ink = on0 ? edgeOf('quiet') : toneOf('quiet');
    g.append(s('line', { x1: X(i), y1: 0, x2: X(i), y2: W, stroke: ink, 'stroke-width': on0 ? 2.5 : 1, opacity: on0 ? 0.95 : 0.28 }));
    g.append(s('line', { x1: 0, y1: Y(i), x2: W, y2: Y(i), stroke: ink, 'stroke-width': on0 ? 2.5 : 1, opacity: on0 ? 0.95 : 0.28 }));
  }
  // Where the two of them cross, said once. Every arrow on this plane starts
  // from here unless it says otherwise, so it is worth a mark.
  g.append(s('circle', { cx: X(0), cy: Y(0), r: 3.5, fill: edgeOf('quiet') }));

  if ((v.fill || []).length >= 3) {
    g.append(
      s('polygon', {
        points: v.fill.map((d) => `${X(d.at[0])},${Y(d.at[1])}`).join(' '),
        fill: washOf('key', 22),
        stroke: toneOf('key'),
        'stroke-width': 2,
        'stroke-linejoin': 'round',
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
        stroke: toneOf(a.tone), 'stroke-width': 3.5, 'stroke-linecap': 'round',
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
        stroke: edgeOf(a.tone),
        'stroke-width': 1,
        'stroke-linejoin': 'round',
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
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 7, fill: toneOf(d.tone), stroke: edgeOf(d.tone), 'stroke-width': 1.5 }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 11, y: Y(d.at[1]) - 11 }, d.label));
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
  g.append(s('line', { x1: pad, y1: ay, x2: W - pad, y2: ay, stroke: edgeOf('quiet'), 'stroke-width': 2, opacity: 0.55, 'stroke-linecap': 'round' }));
  g.append(s('line', { x1: ax, y1: pad, x2: ax, y2: H - pad, stroke: edgeOf('quiet'), 'stroke-width': 2, opacity: 0.55, 'stroke-linecap': 'round' }));
  if (v.xlabel) g.append(s('text', { x: W - pad, y: ay + 18, 'text-anchor': 'end' }, v.xlabel));
  if (v.ylabel) g.append(s('text', { x: ax + 6, y: pad - 8 }, v.ylabel));

  const path = pts.filter((p) => Number.isFinite(p[1])).map((p) => `${X(p[0])},${Y(p[1])}`).join(' ');
  // The curve's own shadow, two and a half pixels under it. A line drawn
  // straight onto the axes belongs to the axes; a line with something beneath
  // it sits above the page, and the eye follows the curve instead of the
  // furniture. Same points, so it cannot drift out of step with the curve.
  g.append(
    s('polyline', {
      points: path,
      fill: 'none',
      stroke: washOf('quiet', 50),
      'stroke-width': 4,
      'stroke-linejoin': 'round',
      'stroke-linecap': 'round',
      transform: 'translate(0 2.5)',
    })
  );
  g.append(
    s('polyline', {
      points: path,
      fill: 'none',
      stroke: toneOf('subject'),
      'stroke-width': 3.2,
      'stroke-linejoin': 'round',
      'stroke-linecap': 'round',
    })
  );

  for (const seg of v.segs || []) {
    g.append(
      s('line', {
        x1: X(seg.from[0]), y1: Y(seg.from[1]),
        x2: X(seg.to[0]), y2: Y(seg.to[1]),
        stroke: toneOf(seg.tone), 'stroke-width': 2.5, 'stroke-dasharray': '7 5',
        'stroke-linecap': 'round',
      })
    );
  }

  for (const d of v.dots || []) {
    g.append(s('circle', { cx: X(d.at[0]), cy: Y(d.at[1]), r: 7, fill: toneOf(d.tone), stroke: edgeOf(d.tone), 'stroke-width': 1.5 }));
    if (d.label) g.append(s('text', { x: X(d.at[0]) + 12, y: Y(d.at[1]) - 12, fill: toneOf(d.tone) }, d.label));
  }
  return g;
}

// A shape with corners. The seventh kind, added 2026-12-28.
//
// The six before it drew quantity, position and change, and not one of them
// drew a SHAPE, so `perimeter` drew a solid block of dots and then asked how
// far it is round the edge -- a figure showing the inside while the question
// is about the outline.
//
// The edges are drawn as separate lines on purpose, each marked with its place
// in the walk AND its own length in pixels. The stylesheet uses the length to
// draw each edge on from its start, so the figure walks the outline in order
// instead of presenting a finished shape. That is the lesson: a perimeter is a
// trip you take, and the one thing a still picture of a rectangle cannot say
// is that you have to come back to where you started.
function drawShape(v) {
  const pts = (v.pts || []).slice(0, 12).filter((p) => Number.isFinite(p[0]) && Number.isFinite(p[1]));
  if (pts.length < 3) return svgBox(10, 10);
  const tone = v.tone || 'subject';
  const xs = pts.map((p) => p[0]);
  const ys = pts.map((p) => p[1]);
  const x0 = Math.min(...xs);
  const x1 = Math.max(...xs);
  const y0 = Math.min(...ys);
  const y1 = Math.max(...ys);
  const across = Math.max(1e-6, x1 - x0);
  const down = Math.max(1e-6, y1 - y0);
  // ONE scale for both directions, never two. A square that arrives as a
  // square has to leave as one, and a shape stretched to fill its box is a
  // figure quietly lying about every length in the lesson beside it.
  const BOX = 360;
  const pad = 44;
  const k = Math.min((BOX - pad * 2) / across, (BOX - pad * 2) / down);
  const W = across * k + pad * 2;
  const H = down * k + pad * 2;
  const X = (x) => pad + (x - x0) * k;
  const Y = (y) => H - pad - (y - y0) * k; // y counts UP, as it does on paper
  const g = svgBox(W, H);
  g.setAttribute('aria-label', `a shape with ${pts.length} corners`);

  const poly = pts.map((p) => `${X(p[0])},${Y(p[1])}`).join(' ');

  // Unit squares behind it, when the lesson wants the area countable rather
  // than told. Thinned the same way the number line thins its ticks: past
  // about sixteen a side they stop being squares you could count and become a
  // texture.
  //
  // **Clipped to the shape, which the first draft was not.** Drawn across the
  // bounding box instead, an L-shaped room came out with a neat grid of
  // squares filling the corner that is not part of the room -- a figure
  // inviting you to count squares that are not there, in the one lesson whose
  // whole point is which squares are inside and which are not. Obvious in the
  // first screenshot, invisible to every test.
  if (v.grid) {
    const id = `sh${fnv(poly)}`;
    const keep = s('clipPath', { id });
    keep.append(s('polygon', { points: poly }));
    g.append(s('defs', {}, keep));
    const inside = s('g', { 'clip-path': `url(#${id})` });
    const every = Math.max(1, Math.ceil(Math.max(across, down) / 16));
    for (let x = Math.ceil(x0); x <= x1 + 1e-9; x += every) {
      inside.append(s('line', { x1: X(x), y1: Y(y0), x2: X(x), y2: Y(y1), stroke: toneOf('quiet'), 'stroke-width': 1, opacity: 0.45 }));
    }
    for (let y = Math.ceil(y0); y <= y1 + 1e-9; y += every) {
      inside.append(s('line', { x1: X(x0), y1: Y(y), x2: X(x1), y2: Y(y), stroke: toneOf('quiet'), 'stroke-width': 1, opacity: 0.45 }));
    }
    g.append(inside);
  }

  // The inside, drawn before the outline so the outline sits on top of it.
  g.append(s('polygon', { points: poly, fill: washOf(tone, 20), stroke: 'none' }));

  for (const f of v.folds || []) {
    g.append(
      s('line', {
        x1: X(f.from[0]), y1: Y(f.from[1]), x2: X(f.to[0]), y2: Y(f.to[1]),
        stroke: toneOf(f.tone), 'stroke-width': 2.5,
        'stroke-dasharray': '8 6', 'stroke-linecap': 'round',
      })
    );
  }

  // Where the middle is, in screen terms, so a side label can be pushed to the
  // OUTSIDE of the edge it belongs to rather than landing on the shape.
  const cx = pts.reduce((t, p) => t + X(p[0]), 0) / pts.length;
  const cy = pts.reduce((t, p) => t + Y(p[1]), 0) / pts.length;

  pts.forEach((p, i) => {
    const q = pts[(i + 1) % pts.length];
    const ax = X(p[0]);
    const ay = Y(p[1]);
    const bx = X(q[0]);
    const by = Y(q[1]);
    const len = Math.hypot(bx - ax, by - ay) || 1;
    g.append(
      s('line', {
        x1: ax, y1: ay, x2: bx, y2: by,
        stroke: toneOf(tone), 'stroke-width': 4, 'stroke-linecap': 'round',
        class: 'edge',
        // `--len` is this edge's length in pixels, which only the renderer
        // knows. The stylesheet cannot measure an SVG line, so without it the
        // walk is impossible to animate honestly.
        style: `--i:${i};--len:${len.toFixed(1)}`,
      })
    );
    const label = (v.sides || [])[i];
    if (label) {
      const nx = -(by - ay) / len;
      const ny = (bx - ax) / len;
      const mx = (ax + bx) / 2;
      const my = (ay + by) / 2;
      const out = (mx - cx) * nx + (my - cy) * ny >= 0 ? 1 : -1;
      g.append(
        s('text', {
          x: mx + nx * out * 18,
          y: my + ny * out * 18 + 5,
          'text-anchor': 'middle',
          class: 'big mark',
          style: `--i:${i}`,
          fill: edgeOf(tone),
        }, label)
      );
    }
  });

  // The corners last, so each one sits over the two edge-ends meeting there.
  pts.forEach((p, i) => {
    g.append(
      s('circle', {
        cx: X(p[0]), cy: Y(p[1]), r: 5,
        fill: edgeOf(tone), class: 'mark', style: `--i:${i}`,
      })
    );
  });

  return g;
}

// ---------------------------------------------------------------------------
// the vessel -- a measuring jug, a kitchen scale, a thermometer
//
// The eighth kind, 2026-12-28, and the one the recipe needs. Every figure
// before it draws an amount as a COUNT or as a DISTANCE. This draws it as a
// LEVEL, which is how every quantity a child meets outside a maths book is
// actually read: milk in a jug, flour on a scale, the weather on a
// thermometer. One renderer for all three, because they are one gesture —
// find the mark, read across.
//
// **The thinning is copied from `drawLine` deliberately and must stay
// identical to it.** `Visual::ticks` in Rust mirrors this arithmetic to
// promise that a placing round's target is a mark that actually gets drawn;
// if these two ever disagree, the failure is a jug a child taps all over
// while the one mark they need was thinned away. Nothing throws. It just
// cannot be answered. That is why `ticks()` has one body and two match arms,
// and why this loop is the same three lines as the line's.
function drawVessel(v) {
  const from = v.from;
  const to = v.to;
  const span = Math.max(1e-9, to - from);
  const W = 300;
  const H = 300;
  // Room above the top mark for the unit, which must not land on the
  // top number -- at a step of ten the highest mark is both the tallest and
  // the one carrying "100", and the unit written level with it reads as
  // "mol".
  const top = 48;
  const bottom = 268;
  const left = 58;
  const right = 196;
  const mid = (left + right) / 2;
  // A value's height in the vessel. The single place a number becomes a
  // position here, for the same reason `drawLine` keeps `X` to itself.
  const Y = (val) => bottom - ((val - from) / span) * (bottom - top);
  const g = svgBox(W, H);
  const tone = v.tone || 'subject';

  // The contents, drawn first so the glass and its marks sit over them.
  if (v.fill !== null && v.fill !== undefined) {
    const y = Y(v.fill);
    g.append(
      s('rect', {
        x: left + 2, y, width: right - left - 4, height: Math.max(0, bottom - y),
        fill: washOf(tone, 58), stroke: 'none', rx: 3, class: 'pour',
      })
    );
    // A surface line, because a liquid has a top and a block of colour does
    // not. It is also the thing the eye reads the level off.
    g.append(
      s('line', {
        x1: left + 2, y1: y, x2: right - 2, y2: y,
        stroke: edgeOf(tone), 'stroke-width': 2.5, 'stroke-linecap': 'round',
      })
    );
  }

  // The glass: three sides, open at the top, because a measuring jug you
  // cannot pour into is a tank.
  g.append(
    s('path', {
      d: `M ${left} ${top} L ${left} ${bottom - 10} Q ${left} ${bottom} ${left + 10} ${bottom} ` +
         `L ${right - 10} ${bottom} Q ${right} ${bottom} ${right} ${bottom - 10} L ${right} ${top}`,
      fill: 'none', stroke: edgeOf('quiet'), 'stroke-width': 3.5,
      'stroke-linecap': 'round', 'stroke-linejoin': 'round',
    })
  );

  // Marks up the right-hand wall, thinned exactly as the number line thins.
  const count = Math.round(span / (v.step || 1));
  const every = Math.max(1, Math.ceil(count / 24));
  for (let k = 0; k <= count; k += every) {
    const at = from + k * (v.step || 1);
    const y = Y(at);
    // Every fifth mark runs further and carries its number, the same habit a
    // ruler teaches: find the long mark, count on from it.
    const tall = k % (every * 5) === 0;
    g.append(
      s('line', {
        x1: right - (tall ? 34 : 18), y1: y, x2: right, y2: y,
        stroke: tall ? edgeOf('quiet') : toneOf('quiet'),
        'stroke-width': tall ? 2.5 : 2, 'stroke-linecap': 'round',
      })
    );
    if (tall) {
      g.append(
        s('text', {
          x: right + 9, y: y + 5, 'font-size': 15, fill: toneOf('quiet'),
          'text-anchor': 'start',
        }, String(Math.round(at * 100) / 100))
      );
    }
    // The tap target, carrying the number it stands for. Identical in shape to
    // the number line's, which is the whole point: `placeBench` and
    // `verifyPlace` find their targets by `data-at` on a circle, so a vessel
    // becomes touchable without one line of new bench code.
    g.append(
      s('circle', {
        cx: mid, cy: y, r: 14,
        fill: 'transparent', class: 'tick', 'data-at': at.toFixed(4),
      })
    );
    // And the water that WOULD be here, ready and hidden.
    //
    // A placing round on a number line answers with a dot on the line, which
    // is right: a position is a point. On a jug it is wrong, and a screenshot
    // said so immediately — a green dot floating in the middle of an
    // empty jug answers a question nobody asked. The answer to "pour it to
    // sixty" is the jug being filled to sixty.
    //
    // Prepared HERE rather than computed by the bench when it is needed,
    // because that is the rule this file already follows for tap targets: the
    // mapping from a number to a position on the screen exists in exactly one
    // place. A bench that worked out the level itself would agree today and
    // drift the first time this padding changes, silently. Twenty-five hidden
    // rects cost nothing; a second copy of the geometry costs correctness.
    g.append(
      s('rect', {
        x: left + 2, y, width: right - left - 4, height: Math.max(0, bottom - y),
        fill: washOf(tone, 58), stroke: 'none', rx: 3,
        class: 'pourfill', 'data-at': at.toFixed(4),
      })
    );
  }

  // The unit, once, ABOVE the top mark rather than level with it. This is the
  // first figure here where a bare number means nothing — thirty is not
  // an amount of flour — so it has to be legible, and legible means not
  // printed on top of the hundred.
  g.append(
    s('text', {
      x: right + 9, y: top - 14, 'font-size': 15, 'font-weight': 600,
      fill: toneOf('quiet'), 'text-anchor': 'start',
    }, v.unit || '')
  );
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
    shape: drawShape,
    vessel: drawVessel,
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
