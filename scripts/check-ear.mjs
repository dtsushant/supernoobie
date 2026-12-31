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

// -- a tune somebody wrote ------------------------------------------------
//
// The `.tune` format exists so the owner's own voice can live in the game as
// eleven numbers he can edit rather than as a WAV he cannot. `sound::tune` has
// the parser tests; this one asks the *served* endpoint the two questions a
// file format has to answer out loud:
//
//   1. does a tune turn into the noise it describes, with the notes where the
//      file put them?
//   2. does one bad line cost a line, rather than the file? That is the whole
//      reason it is text and not JSON, so it is checked where a person would
//      actually hit it.
const TUNE = [
  'tune 1',
  'name a check',
  'beat 0.40',
  'voice brrrp pitch 96.0 to 62.0 slide 0.34 harmonics 16 decay 0.20 attack 0.004 flutter 22.0 depth 0.78 breath 0.34 cut 2300.0 gain 0.90',
  'note 0.0 brrrp 1.00',
  'note 2.0 brrrp 0.95',
  'note 4.0 brrrp 0.95',
].join('\n');

const playTune = async (text) => {
  const r = await fetch(`${BASE}/sfx/tune.wav`, {
    method: 'POST',
    headers: { 'Content-Type': 'text/plain' },
    body: text,
  });
  if (!r.ok) return { status: r.status, pcm: null };
  return { status: r.status, pcm: samplesOf(pcmOf(await r.arrayBuffer())) };
};

// `pcmOf` hands back the raw bytes of the data chunk, which is what
// `/listen/analyse` wants. To *measure* the sound here it has to be decoded:
// signed 16-bit little-endian, scaled to -1..1. Reading the bytes as if they
// were samples gives a peak of 255 and no attacks anywhere, which is exactly
// what it did the first time.
const samplesOf = (bytes) => {
  const out = new Float64Array(Math.floor(bytes.length / 2));
  for (let i = 0; i < out.length; i += 1) out[i] = bytes.readInt16LE(i * 2) / 32768;
  return out;
};

const attacksIn = (pcm) => {
  const win = Math.round(0.02 * RATE);
  const loud = [];
  for (let i = 0; i + win < pcm.length; i += win) {
    let m = 0;
    for (let k = i; k < i + win; k += 1) m = Math.max(m, Math.abs(pcm[k]));
    loud.push(m);
  }
  const out = [];
  for (let i = 1; i < loud.length; i += 1) {
    if (loud[i] > 0.15 && loud[i] > loud[i - 1] * 1.8) out.push(i * 0.02);
  }
  return out;
};

{
  const { status, pcm } = await playTune(TUNE);
  if (!pcm) {
    bad++;
    console.error(`  a good tune came back ${status}`);
  } else {
    // Beats 0, 2 and 4 at 0.4s a beat: 0.0s, 0.8s, 1.6s.
    const want = [0.0, 0.8, 1.6];
    const got = attacksIn(pcm);
    for (const t of want) {
      if (!got.some((g) => Math.abs(g - t) < 0.12)) {
        bad++;
        console.error(`  the tune has a note at ${t}s and nothing was heard there (heard ${got.map((x) => x.toFixed(2)).join(', ')})`);
      }
    }
    const peak = pcm.reduce((a, s) => Math.max(a, Math.abs(s)), 0);
    if (peak < 0.1) {
      bad++;
      console.error(`  the tune came back near silent (peak ${peak.toFixed(3)})`);
    }
    if (peak > 0.99) {
      bad++;
      console.error(`  the tune came back clipped (peak ${peak.toFixed(3)})`);
    }
  }
}

{
  // One line mangled and one line of nonsense. Everything else must still
  // play -- and the notes that survive must still be where they were.
  const hurt = TUNE.replace('note 2.0 brrrp 0.95', 'note two brrrp 0.95') + '\nwhat even is this';
  const { status, pcm } = await playTune(hurt);
  if (!pcm) {
    bad++;
    console.error(`  a tune with one bad line came back ${status} -- a bad line should cost a line, not the file`);
  } else {
    const got = attacksIn(pcm);
    if (!got.some((g) => Math.abs(g - 1.6) < 0.12)) {
      bad++;
      console.error('  the note after the bad line went missing too');
    }
    if (got.some((g) => Math.abs(g - 0.8) < 0.12)) {
      bad++;
      console.error('  the mangled note played anyway, so nothing was actually validated');
    }
  }
}

{
  // A tune with nothing in it is refused out loud rather than served as
  // silence, because silence is indistinguishable from a broken speaker.
  const { status } = await playTune('tune 1\nbeat 0.4\n');
  if (status !== 400) {
    bad++;
    console.error(`  an empty tune came back ${status}, not 400`);
  }
}

if (bad) {
  console.error(`\nthe ear is not hearing straight: ${bad} problem(s)`);
  process.exit(1);
}
console.log(`the ear hears what the mouth says (${CASES.length} sounds and a written tune, round-tripped over HTTP)`);
