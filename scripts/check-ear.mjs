// ===========================================================================
// check-ear.mjs -- does the running server hear what it just played?
//
// The round trip, over HTTP, against the real endpoints: ask `/fart.wav` for a
// fart built from known numbers, hand the samples straight back to
// `/listen/analyse`, and insist the numbers come back.
//
// `sound` already has this test in Rust. This one exists because the browser's
// path is not the Rust path -- a wrong sample rate, a mangled WAV header, a
// body read as text, or an endpoint quietly returning a default would all pass
// the unit tests and fail a person at the microphone. It is the same gate as
// check-wasm.mjs: the thing that is served has to behave like the thing that
// was tested.
// ===========================================================================

const BASE = process.env.BASE || 'http://127.0.0.1:8088';
const RATE = 22050;

function pcmOf(wav) {
  const b = Buffer.from(wav);
  const at = b.indexOf('data');
  if (at < 0) throw new Error('that is not a WAV file');
  return b.subarray(at + 8);
}

async function hear(query) {
  const wav = await (await fetch(`${BASE}/fart.wav?${query}`)).arrayBuffer();
  const res = await fetch(`${BASE}/listen/analyse?rate=${RATE}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/octet-stream' },
    body: pcmOf(wav),
  });
  if (!res.ok) throw new Error(`analyse answered ${res.status}`);
  return res.json();
}

const CASES = [
  {
    name: 'a hard one',
    q: 'pitch=200&to=70&slide=0.2&harmonics=18&decay=0.5&flutter=30&depth=0.9&breath=0&gain=0.9',
    pitch: 200,
    to: 70,
    flutter: 30,
    decay: 0.5,
  },
  {
    name: 'a soft one',
    q: 'pitch=110&to=45&slide=0.15&harmonics=10&decay=0.2&flutter=14&depth=0.8&breath=0&gain=0.5',
    pitch: 110,
    to: 45,
    flutter: 14,
    decay: 0.2,
  },
  {
    name: 'nothing flapping',
    q: 'pitch=160&to=60&slide=0.2&harmonics=14&decay=0.4&flutter=0&depth=0&breath=0&gain=0.8',
    pitch: 160,
    to: 60,
    flutter: 0,
    decay: 0.4,
  },
  {
    name: 'nothing sliding',
    q: 'pitch=150&to=150&slide=0.2&harmonics=12&decay=0.4&flutter=20&depth=0.8&breath=0&gain=0.8',
    pitch: 150,
    to: 150,
    flutter: 20,
    decay: 0.4,
  },
];

let bad = 0;
const near = (got, want, share, floor = 0) => Math.abs(got - want) <= Math.max(want * share, floor);

for (const c of CASES) {
  const d = await hear(c.q);
  if (!d.heard) {
    console.error(`  ${c.name}: the server could not make anything of its own sound`);
    bad++;
    continue;
  }
  const s = d.shape;
  const checks = [
    ['starts at', s.pitch, c.pitch, 0.15],
    ['falls to', s.to, c.to, 0.2],
    ['flaps', s.flutter, c.flutter, 0.25, 2],
    ['decay', s.decay, c.decay, 0.3],
  ];
  const wrong = checks.filter(([, got, want, share, floor]) => !near(got, want, share, floor));
  if (wrong.length) {
    bad++;
    console.error(`  ${c.name}:`);
    for (const [what, got, want] of wrong) {
      console.error(`    ${what}: built ${want}, heard ${Number(got).toFixed(2)}`);
    }
  }
  if (d.harmonics.length !== 24 || d.harmonics[0] !== 1) {
    bad++;
    console.error(`  ${c.name}: the spectrum should be 24 bars with the fundamental at 1`);
  }
  if (!d.pitchTrack.some((p) => p > 0)) {
    bad++;
    console.error(`  ${c.name}: no pitch found anywhere in it`);
  }
}

// And a sound that is not a sound.
const quiet = await (
  await fetch(`${BASE}/listen/analyse?rate=${RATE}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/octet-stream' },
    body: Buffer.alloc(64),
  })
).json();
if (quiet.heard !== false) {
  bad++;
  console.error('  a few bytes of silence should be refused, not analysed');
}

if (bad) {
  console.error(`\nthe ear is not hearing straight: ${bad} problem(s)`);
  process.exit(1);
}
console.log(`the ear hears what the mouth says (${CASES.length} sounds, round-tripped over HTTP)`);
