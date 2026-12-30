// ===========================================================================
// gap.js -- the ledges, the pit and the arc.
//
// ONE renderer, used by the sandbox at /play and by the aiming round inside a
// lesson. The first draft of the lesson bench drew its own and that is exactly
// the duplication this project keeps paying for, so the drawing moved here
// before the second caller existed rather than after.
//
// It knows no physics. `shot` is whatever `/play/hop.json` returned: the arc
// already solved, the gap, and how far this push could possibly go.
// ===========================================================================
(function () {
  'use strict';

  const NS = 'http://www.w3.org/2000/svg';
  const STAND = 1.8; // how tall a character is drawn, in metres

  function s(name, attrs) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  }

  // World y is up; SVG y is down.
  const Y = (y) => -y;

  // Where they are at time `at`, read off the arc rather than worked out.
  function gapPlace(shot, at) {
    if (!shot.path || !shot.path.length) return [0, 0];
    const n = shot.path.length - 1;
    const u = shot.lands > 0 ? Math.max(0, Math.min(1, at / shot.lands)) : 0;
    const x = u * n;
    const i = Math.min(n, Math.floor(x));
    const j = Math.min(n, i + 1);
    const f = x - i;
    const a = shot.path[i];
    const b = shot.path[j];
    return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
  }

  function drawGap(shot, at) {
    // Framed by how far this push COULD go, never by how far this throw did.
    // Sizing it to the current range would widen the view whenever the angle
    // got better -- a tell, handing over the very thing the player is there to
    // find -- and would move the frame between attempts, which is exactly
    // when comparing two angles is hardest.
    const right = Math.max(shot.furthest, shot.gap) + 2;
    // `shot.apex` is where their FEET get to, and a character is drawn STAND
    // tall above their feet, so a frame that stops 1.2 above the apex cuts the
    // head off the best jump in the round -- the one moment that most wants
    // looking at. Room for the whole person, plus a little air.
    const feet = Math.max(shot.apex ? shot.apex[1] : 0, 0);
    const top = feet + STAND + 0.6;
    const svg = s('svg', {
      viewBox: `-2.5 ${Y(top)} ${right + 2.5} ${top + 1.2}`,
      class: 'cutout world',
      role: 'img',
      'aria-label': 'the gap, and the arc across it',
    });

    svg.appendChild(
      s('rect', { x: -2.5, y: Y(0), width: 2.5, height: 1.2, class: 'ledge' }),
    );
    svg.appendChild(
      s('rect', {
        x: shot.gap,
        y: Y(0),
        width: right - shot.gap + 0.5,
        height: 1.2,
        class: 'ledge',
      }),
    );

    // The arc appears only once they are in the air. Showing it beforehand
    // would hand over the answer the round exists to let them find.
    if (at > 0 && shot.path && shot.path.length > 1) {
      const n = shot.path.length - 1;
      const upto = shot.path.filter((_, i) => i / n <= at / shot.lands);
      if (upto.length > 1) {
        svg.appendChild(
          s('polyline', {
            points: upto.map((p) => `${p[0]},${Y(p[1])}`).join(' '),
            class: 'arc',
          }),
        );
      }
    }

    const p = gapPlace(shot, at);
    const g = window.cutoutGroup(shot.who);
    g.setAttribute(
      'transform',
      `translate(${p[0]},${Y(p[1])}) scale(${STAND / shot.who.height})`,
    );
    svg.appendChild(g);
    return svg;
  }

  window.drawGap = drawGap;
  window.gapPlace = gapPlace;
})();
