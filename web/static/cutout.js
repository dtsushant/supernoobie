// ===========================================================================
// cutout.js -- lay out the pieces of paper a character is cut from.
//
// THERE IS NO GEOMETRY IN THIS FILE, and that is the point. `shapes::cutout`
// in Rust works out where every piece goes and how big it is; this reads the
// list and places it. The three cuts map one-to-one onto SVG primitives:
//
//      round  ->  <circle>
//      oval   ->  <ellipse>
//      slab   ->  <rect rx=>
//
// so there is no path arithmetic here to drift out of step with the Rust that
// guarantees it. Every earlier figure kind on this site needed a mirror rule
// (`Visual::ticks` exists only to agree with `drawLine`'s thinning); this one
// needs none, because it does no sums.
//
// Wrapped in a function so nothing leaks into the page's own names -- a
// top-level `const app` in a scratch page once collided with learn.js and
// produced a blank screen with no error at all, twice.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';

  // The room a character is allowed arrives WITH the character, in `room`, so
  // this file keeps no copy of a Rust constant. That is deliberate: the one
  // mirror on the older figures (`Visual::ticks` existing only to agree with
  // `drawLine`) is the bug source this whole design is avoiding. These are
  // only the fallback for a caller who hand-built a character in a test.
  const ROOM = [1.6, 0.0, 4.0];

  function el(name, attrs) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  }

  // Paper has a cut edge. A slightly darker outline of a part's own colour
  // reads as one, and costs nothing -- no filters, no second render pass.
  function cutEdge(hex) {
    const n = parseInt(hex.slice(1), 16);
    const mix = (c) => Math.max(0, Math.round(c * 0.74));
    const r = mix((n >> 16) & 255);
    const g = mix((n >> 8) & 255);
    const b = mix(n & 255);
    return '#' + [r, g, b].map((c) => c.toString(16).padStart(2, '0')).join('');
  }

  function piece(p, Y) {
    const [cx, cy] = p.at;
    const fill = p.paper;
    const common = { fill: fill, stroke: cutEdge(fill), 'stroke-width': 0.012 };
    if (p.cut === 'round') {
      return el('circle', Object.assign({ cx: cx, cy: Y(cy), r: p.r }, common));
    }
    if (p.cut === 'oval') {
      return el(
        'ellipse',
        Object.assign({ cx: cx, cy: Y(cy), rx: p.across, ry: p.up }, common),
      );
    }
    // slab
    return el(
      'rect',
      Object.assign(
        {
          x: cx - p.across,
          y: Y(cy + p.up),
          width: 2 * p.across,
          height: 2 * p.up,
          rx: p.round,
          ry: p.round,
        },
        common,
      ),
    );
  }

  // Build the character. `who` is exactly what `Character::json` emits.
  //
  // `opts.ground` draws the line they stand on. `opts.vent` shows where a puff
  // leaves from, which is only ever wanted while explaining it.
  function drawCutout(who, opts) {
    const o = opts || {};
    const [WALL, FLOOR, CEILING] = who.room || ROOM;
    // The room reaches 4.0 so that the very tallest character the knobs can
    // reach still fits. Framing every character against all of it leaves a
    // third of the picture empty, so the frame is cropped to 3.2 and grows
    // only for somebody taller than that. Size still reads -- a bigger head
    // IS a bigger character -- right up until they need the extra room.
    const top = Math.min(CEILING, Math.max(3.2, (who.height || 0) + 0.25));
    // Character space has up as positive; SVG has it as down.
    const Y = (y) => top - y;
    const svg = el('svg', {
      viewBox: `${-WALL} 0 ${2 * WALL} ${top - FLOOR}`,
      class: 'cutout',
      role: 'img',
      'aria-label': o.label || 'a character made of paper',
    });

    if (o.ground) {
      svg.appendChild(
        el('line', {
          x1: -WALL,
          y1: Y(FLOOR),
          x2: WALL,
          y2: Y(FLOOR),
          class: 'ground',
        }),
      );
    }

    // Back to front, in the order Rust laid them down. Reordering here would
    // bury the face, which `the_face_is_laid_down_after_the_head` exists to
    // stop happening on the Rust side.
    for (const p of who.parts) svg.appendChild(piece(p, Y));

    if (o.vent && who.vent) {
      svg.appendChild(
        el('circle', {
          cx: who.vent[0],
          cy: Y(who.vent[1]),
          r: 0.05,
          class: 'vent',
        }),
      );
    }
    return svg;
  }

  // The same character as a <g> you can put somewhere, for the game, where
  // they are one object in a world rather than the whole picture. Drawn in
  // character units with the feet at the group's own origin, so the caller
  // only has to translate and scale.
  function cutoutGroup(who) {
    const g = el('g', { class: 'who' });
    for (const p of who.parts) g.appendChild(piece(p, (y) => -y));
    return g;
  }

  window.drawCutout = drawCutout;
  window.cutoutGroup = cutoutGroup;
})();
