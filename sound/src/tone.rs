//! # tone — a note, and why two instruments playing it sound different
//!
//! ## A note is three things
//!
//! ```text
//!     s(t)  =  envelope(t)  ·  Σ  aₙ sin(2π n f t + φₙ)
//!              ^^^^^^^^^^^      ^^^^^^^^^^^^^^^^^^^^^^^
//!              how loud,        what it is made of:
//!              over time        the fundamental and its harmonics
//! ```
//!
//! * **Pitch** — `f`, which note it is. See [`crate::pitch`].
//! * **Timbre** — the `aₙ`, why a violin and a flute playing the same note are
//!   not the same sound.
//! * **Envelope** — how it starts and stops. A plucked string and a bowed one
//!   can have identical harmonics and still be unmistakable.
//!
//! ## Timbre is Fourier, exactly
//!
//! A note from a real instrument is not one sine. It is the **fundamental**
//! `f` plus **harmonics** at `2f, 3f, 4f…`, and the recipe of how loud each
//! one is *is* the instrument's voice. That is the same decomposition as
//! [`shapes::fourier`](../../shapes/fourier/index.html) — a periodic thing as a
//! sum of sines — pointed at the ear instead of the eye.
//!
//! Some recipes worth knowing:
//!
//! ```text
//!     only the fundamental      a flute, or a tuning fork. pure, hollow
//!     odd harmonics, 1/n        a clarinet, or a square wave. woody
//!     all harmonics, 1/n        a sawtooth. bright, buzzy — strings, brass
//!     all harmonics, 1/n²       a triangle. soft
//! ```
//!
//! **`1/n` is the sound of a corner.** A waveform with a jump or a kink needs
//! its coefficients to fall off that slowly — which is the same fact as the
//! square wave in [`shapes::wave`](../../shapes/wave/index.html) needing `1/n`
//! to have a vertical edge. Bright sounds and sharp corners are the same thing.
//!
//! ## The envelope is Laplace, exactly
//!
//! Pluck a string and it dies away as `e^{−t/τ}`. That is a damped oscillator
//! — [`physics::Oscillator`] — and its damping decides everything about the
//! character:
//!
//! ```text
//!     lightly damped     rings a long time      a bell, a plucked string
//!     heavily damped     stops almost at once   a thud, a woodblock
//! ```
//!
//! So the two halves of this crate are the two halves of the repository:
//! **Fourier makes the timbre, Laplace makes the envelope.**
//!
//! ## Sampling, and the limit nobody can get round
//!
//! A computer cannot store a curve, only numbers off it, `1/rate` apart. How
//! often is enough?
//!
//! **Harry Nyquist** (1928) and **Claude Shannon** (1948) settled it: you need
//! **more than two samples per cycle**. Fewer and the wave is not merely rough,
//! it is *wrong* — it comes back as a different, lower frequency, and once
//! that has happened nothing can undo it. That is **aliasing**, the same effect
//! as a wagon wheel appearing to turn backwards in a film.
//!
//! Which is why CDs sample at 44100 a second. Human hearing stops around
//! 20 000 Hz, twice that is 40 000, and the rest is room to put a filter in.

use physics::Oscillator;
use plotkit::{Cx, Shape};
use shapes::Wave;
use std::f64::consts::TAU;

/// Samples a second. 44100 is the CD rate, and the reason is Nyquist: a little
/// over twice the top of human hearing.
pub const RATE: u32 = 44_100;

/// The recipe of harmonics that gives an instrument its voice.
///
/// Entry `n` is how loud the `(n+1)`th harmonic is, relative to the
/// fundamental at entry 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Timbre(pub Vec<f64>);

impl Timbre {
    /// One sine and nothing else. Pure and a bit hollow — a tuning fork, or a
    /// flute played gently.
    pub fn pure() -> Timbre {
        Timbre(vec![1.0])
    }

    /// Odd harmonics falling as `1/n` — a square wave, which is roughly a
    /// clarinet. The missing even harmonics are what make it sound woody
    /// rather than bright.
    pub fn clarinet(n: usize) -> Timbre {
        Timbre((1..=n).map(|k| if k % 2 == 1 { 1.0 / k as f64 } else { 0.0 }).collect())
    }

    /// Every harmonic falling as `1/n` — a sawtooth. The brightest of the
    /// simple shapes, because it has the sharpest corner: bowed strings and
    /// brass live near here.
    pub fn saw(n: usize) -> Timbre {
        Timbre((1..=n).map(|k| 1.0 / k as f64).collect())
    }

    /// Odd harmonics falling as `1/n²` — a triangle. Soft, close to pure,
    /// because the faster fall-off means less of the sharp corner.
    pub fn triangle(n: usize) -> Timbre {
        Timbre((1..=n).map(|k| if k % 2 == 1 { 1.0 / (k * k) as f64 } else { 0.0 }).collect())
    }

    /// The sum of the parts, so a note can be normalised and never clip.
    pub fn total(&self) -> f64 {
        self.0.iter().map(|a| a.abs()).sum::<f64>().max(1e-12)
    }
}

/// A pitch on its way somewhere else.
///
/// Real sounds rarely hold still. A fart drops as the pressure behind it
/// falls, a kick drum snaps down in a twentieth of a second, a slide whistle
/// does nothing else. All three are the same shape as everything else in this
/// repository that approaches a target:
///
/// ```text
///     f(t) = to + (from - to) e^{-t/tau}
/// ```
///
/// **The frequency is not what goes into the sine.** Writing
/// `sin(2 pi f(t) t)` looks right and is wrong: differentiate the inside and
/// the note's actual frequency comes out as `f(t) + t f'(t)`, which is not
/// what was asked for and drifts further from it every second. What goes in
/// is the **phase**, and phase is the integral of frequency:
///
/// ```text
///     phi(t) = INTEGRAL f = to*t + (from - to)*tau*(1 - e^{-t/tau})
/// ```
///
/// This is the same statement as `e^{i phi}` turning at a rate you choose --
/// the complex exponential underneath the whole crate -- only with the rate
/// allowed to change as it turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    /// The frequency it is heading for, in hertz.
    pub to: f64,
    /// How long it takes to get most of the way there. `tau` seconds to close
    /// all but a thirty-seventh of the gap.
    pub tau: f64,
}

/// A wobble in the loudness -- tremolo.
///
/// A steady note is a note nobody is playing. Real sources shake: a singer's
/// vibrato, a Leslie cabinet, and -- the reason this is here -- the flapping
/// that makes a fart, which does not open and shut smoothly but SPUTTERS. A
/// harmonic stack without it is a kazoo, and that is exactly what the first
/// attempt sounded like.
///
/// ```text
///     wobble(t) = 1 - depth * (1 - cos(2 pi rate t)) / 2
/// ```
///
/// It starts at one, so nothing clicks, and never reaches zero while
/// `depth < 1`, so the note never fully disappears and comes back -- which
/// would be two notes, not one shaking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flutter {
    /// How many times a second it shakes.
    pub rate: f64,
    /// How far, 0 to 1. At 0.9 it nearly shuts between flaps.
    pub depth: f64,
}

/// A note: what pitch, what it is made of, and how it dies away.
#[derive(Clone, Debug)]
pub struct Tone {
    /// The fundamental, in hertz.
    pub freq: f64,
    pub timbre: Timbre,
    /// How the loudness decays. `τ` seconds to fall to `1/e`.
    pub decay: f64,
    /// How long the note takes to get going. Zero is a pluck; longer is a bow.
    ///
    /// Without it every note begins with a step, and a step is a corner — so
    /// it clicks.
    pub attack: f64,
    /// Where the pitch is sliding to, if it is sliding. `None` is a note that
    /// holds still, which is every note that was here before this existed.
    pub glide: Option<Glide>,
    /// A shake in the loudness. `None` is a note held perfectly steady, which
    /// is every note that was here before this existed.
    pub flutter: Option<Flutter>,
}

impl Tone {
    /// A plucked note: no attack to speak of, dying away.
    pub fn pluck(freq: f64) -> Tone {
        Tone { freq, timbre: Timbre::saw(12), decay: 1.2, attack: 0.004, glide: None, flutter: None }
    }

    /// A bowed or blown note: eased in, and held.
    pub fn bowed(freq: f64) -> Tone {
        Tone { freq, timbre: Timbre::clarinet(11), decay: 6.0, attack: 0.08, glide: None, flutter: None }
    }

    pub fn with_timbre(mut self, t: Timbre) -> Tone {
        self.timbre = t;
        self
    }

    pub fn with_decay(mut self, tau: f64) -> Tone {
        self.decay = tau;
        self
    }

    /// Let the pitch slide towards `to`, closing most of the gap in `tau`
    /// seconds. A short `tau` is a snap; a long one is a swoop.
    /// Make it sputter: `rate` shakes a second, `depth` of the way down.
    pub fn fluttering(mut self, rate: f64, depth: f64) -> Tone {
        self.flutter = Some(Flutter { rate: rate.max(0.0), depth: depth.clamp(0.0, 1.0) });
        self
    }

    pub fn sliding_to(mut self, to: f64, tau: f64) -> Tone {
        self.glide = Some(Glide { to: to.max(0.0), tau: tau.max(1e-4) });
        self
    }

    /// The frequency right now, in hertz. Without a glide this is just
    /// [`Tone::freq`].
    pub fn frequency_at(&self, t: f64) -> f64 {
        match self.glide {
            None => self.freq,
            Some(g) => g.to + (self.freq - g.to) * (-t.max(0.0) / g.tau).exp(),
        }
    }

    /// How far round the fundamental has turned by time `t`, in cycles.
    ///
    /// The integral of [`Tone::frequency_at`], and the thing that actually
    /// goes into the sine. See [`Glide`] for why it is not `f(t) * t`.
    pub fn phase(&self, t: f64) -> f64 {
        match self.glide {
            None => self.freq * t,
            Some(g) => {
                let t = t.max(0.0);
                g.to * t + (self.freq - g.to) * g.tau * (1.0 - (-t / g.tau).exp())
            }
        }
    }

    pub fn with_attack(mut self, seconds: f64) -> Tone {
        self.attack = seconds;
        self
    }

    /// How loud it is at time `t`: eased in, then dying away.
    ///
    /// The decay is `e^{−t/τ}`, which is a damped oscillator seen from the
    /// side — the same exponential as a branch settling or a raindrop reaching
    /// terminal velocity.
    pub fn envelope(&self, t: f64) -> f64 {
        if t < 0.0 {
            return 0.0;
        }
        let rise = if self.attack <= 0.0 { 1.0 } else { (t / self.attack).min(1.0) };
        rise * (-t / self.decay.max(1e-6)).exp() * self.wobble(t)
    }

    /// How much of its loudness the shake is letting through at time `t`.
    /// One throughout when there is no shake.
    pub fn wobble(&self, t: f64) -> f64 {
        match self.flutter {
            None => 1.0,
            Some(f) => {
                let d = f.depth.clamp(0.0, 1.0);
                1.0 - d * (1.0 - (TAU * f.rate * t.max(0.0)).cos()) / 2.0
            }
        }
    }

    /// The sound itself at time `t`, between −1 and 1.
    pub fn at(&self, t: f64) -> f64 {
        let mut sum = 0.0;
        for (k, a) in self.timbre.0.iter().enumerate() {
            let n = (k + 1) as f64;
            // `phase`, not `freq * t`. They are the same number for a note
            // that holds still, and not the same number for one that slides.
            sum += a * (TAU * n * self.phase(t)).sin();
        }
        self.envelope(t) * sum / self.timbre.total()
    }

    /// The note, sampled — the numbers that actually get played.
    pub fn samples(&self, seconds: f64, rate: u32) -> Vec<f64> {
        let n = (seconds.max(0.0) * f64::from(rate)) as usize;
        (0..n).map(|k| self.at(k as f64 / f64::from(rate))).collect()
    }

    /// The highest harmonic this note actually contains.
    ///
    /// Worth asking before playing it: anything above half the sample rate
    /// will not be recorded, it will come back as a **different, lower**
    /// frequency. See [`Tone::aliases_at`].
    pub fn top_frequency(&self) -> f64 {
        let top = self.timbre.0.iter().rposition(|a| a.abs() > 1e-9).map_or(0, |k| k + 1);
        // A sliding note is at its highest somewhere -- at one end or the
        // other, since the slide is monotonic -- and Nyquist cares about the
        // highest it ever reaches, not the one it starts on.
        let highest = self.glide.map_or(self.freq, |g| self.freq.max(g.to));
        highest * top as f64
    }

    /// Does this note contain anything too high to be sampled at this rate?
    ///
    /// **Nyquist**: you need more than two samples per cycle. A high note with
    /// a bright timbre is the usual way to trip over it — the fundamental is
    /// fine and the twelfth harmonic is not.
    pub fn aliases_at(&self, rate: u32) -> bool {
        self.top_frequency() >= f64::from(rate) / 2.0
    }

    // ---- the same recipe, drawn ------------------------------------------

    /// The harmonics as [`Wave`]s, in an `x` where **one unit is one period**
    /// of the fundamental.
    ///
    /// The bridge between hearing and seeing: a timbre *is* a list of waves,
    /// so the very recipe that makes the sound can be drawn. Normalised by
    /// period rather than by hertz, so the picture is legible whether the note
    /// is a low A or a high one.
    pub fn waves(&self) -> Vec<Wave> {
        let total = self.timbre.total();
        self.timbre
            .0
            .iter()
            .enumerate()
            .filter(|(_, a)| a.abs() > 1e-12)
            .map(|(k, a)| Wave::sine().amplitude(a / total).frequency(TAU * (k + 1) as f64))
            .collect()
    }

    /// The waveform: what the sound actually looks like, `cycles` periods of
    /// it, about one unit tall.
    ///
    /// A curve with ends rather than a `graph`, because this is a *picture of
    /// a sound* — a thing of a definite length that goes somewhere on the page
    /// — not a wave stretching across the window.
    ///
    /// **The steady shape, without the envelope.** What one cycle looks like
    /// once the note is going, rather than a note fading as you look at it.
    /// The envelope is a separate thing and belongs on its own axis; mixing
    /// the two would show a waveform that shrinks along its own length, which
    /// is a picture of nothing.
    pub fn waveform(&self, cycles: f64) -> Shape {
        let ws = self.waves();
        Shape::param(move |x| Cx::new(x, shapes::wave::total(&ws, x)), 0.0, cycles.max(0.01), 600)
    }

    /// The recipe itself: one upright per harmonic, as tall as that harmonic
    /// is loud.
    ///
    /// This is the thing that differs between a clarinet and a sawtooth. The
    /// waveform above is what you get when you add these up, and the sound is
    /// the same addition again — one recipe, three views.
    pub fn spectrum(&self) -> Shape {
        let total = self.timbre.total();
        Shape::group(
            self.timbre
                .0
                .iter()
                .enumerate()
                .map(|(k, a)| {
                    let x = (k + 1) as f64;
                    Shape::path(vec![Cx::new(x, 0.0), Cx::new(x, a.abs() / total)])
                })
                .collect::<Vec<_>>(),
        )
    }

    /// The envelope as the damped oscillator it is, if you would rather think
    /// of it that way — `τ` becomes `1/ζω`.
    pub fn as_oscillator(&self) -> Oscillator {
        let omega = TAU * self.freq;
        Oscillator::new(omega, 1.0 / (self.decay.max(1e-6) * omega))
    }
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    /// The frequency a rendered note ACTUALLY has over a window, found by
    /// counting the times it crosses zero.
    ///
    /// The envelope is never negative, so it cannot move a zero -- which is
    /// what makes this an honest measurement of pitch rather than of loudness.
    /// Only meaningful for `Timbre::pure`, where there is one wave to cross.
    fn measured(tone: &Tone, from: f64, to: f64, rate: u32) -> f64 {
        let (a, b) = ((from * f64::from(rate)) as usize, (to * f64::from(rate)) as usize);
        let mut crossings = 0;
        let mut last = tone.at(a as f64 / f64::from(rate));
        for k in a + 1..b {
            let now = tone.at(k as f64 / f64::from(rate));
            if (last < 0.0) != (now < 0.0) {
                crossings += 1;
            }
            last = now;
        }
        crossings as f64 / (2.0 * (to - from))
    }

    /// THE ONE THAT MATTERS. A sliding note must be at the frequency it claims
    /// at every moment, not just at the ends.
    ///
    /// `sin(2 pi f(t) t)` passes at t = 0 and looks plausible everywhere else,
    /// and it is wrong: its real frequency is `f(t) + t f'(t)`. Measuring the
    /// wave instead of re-deriving it is the only way to tell the two apart.
    #[test]
    fn a_sliding_note_is_at_the_pitch_it_claims_at_every_moment() {
        let rate = 48_000;
        let tone = Tone::pluck(400.0)
            .with_timbre(Timbre::pure())
            .with_decay(100.0)
            .with_attack(0.0)
            .sliding_to(100.0, 0.30);
        for &(from, to) in &[(0.00, 0.05), (0.15, 0.20), (0.40, 0.45), (0.80, 0.85)] {
            let want = tone.frequency_at((from + to) / 2.0);
            let got = measured(&tone, from, to, rate);
            assert!(
                (got - want).abs() < want * 0.06,
                "between {from}s and {to}s the note should be near {want:.1} Hz and it measures {got:.1} Hz"
            );
        }
    }

    #[test]
    fn a_note_that_does_not_slide_is_exactly_what_it_always_was() {
        let plain = Tone::pluck(220.0);
        assert_eq!(plain.glide, None);
        for k in 0..200 {
            let t = k as f64 / 1000.0;
            assert_eq!(plain.phase(t), 220.0 * t, "phase must still be freq * t");
            assert_eq!(plain.frequency_at(t), 220.0);
        }
    }

    #[test]
    fn a_slide_arrives_where_it_was_going() {
        let tone = Tone::pluck(500.0).with_timbre(Timbre::pure()).sliding_to(80.0, 0.1);
        assert!((tone.frequency_at(0.0) - 500.0).abs() < 1e-9, "it starts where it starts");
        assert!((tone.frequency_at(1.0) - 80.0).abs() < 0.1, "and ends where it was headed");
        // Monotonic on the way: a slide is an approach, not a wobble.
        let mut last = f64::INFINITY;
        for k in 0..400 {
            let f = tone.frequency_at(k as f64 / 400.0);
            assert!(f <= last + 1e-9, "a slide must not turn back on itself");
            last = f;
        }
    }

    /// A phase discontinuity is a step, and a step is a click. Nothing in the
    /// wave may move further between two samples than the fastest pitch it
    /// ever reaches could carry it.
    #[test]
    fn a_slide_never_clicks() {
        let rate = 48_000.0;
        let tone =
            Tone::pluck(600.0).with_timbre(Timbre::pure()).with_decay(100.0).with_attack(0.0).sliding_to(90.0, 0.05);
        let most = std::f64::consts::TAU * 600.0 / rate * 1.2;
        let mut worst: f64 = 0.0;
        let mut last = tone.at(0.0);
        for k in 1..(rate as usize) {
            let now = tone.at(k as f64 / rate);
            worst = worst.max((now - last).abs());
            last = now;
        }
        assert!(worst < most, "the wave jumps {worst:.4} between samples; a 600 Hz wave can only move {most:.4}");
    }

    #[test]
    fn the_highest_harmonic_counts_where_the_pitch_has_been() {
        let up = Tone::pluck(100.0).with_timbre(Timbre::pure()).sliding_to(900.0, 0.1);
        assert!((up.top_frequency() - 900.0).abs() < 1e-9, "it reaches 900 Hz, so Nyquist must hear about 900");
        let down = Tone::pluck(900.0).with_timbre(Timbre::pure()).sliding_to(100.0, 0.1);
        assert!((down.top_frequency() - 900.0).abs() < 1e-9, "it starts at 900 Hz, which is just as high");
    }


    /// ★ A note stays inside the range that can be played. Anything past ±1
    /// clips, which is a nasty crunch and the most common way a synthesiser
    /// sounds broken.
    #[test]
    fn a_note_never_clips() {
        for t in [Tone::pluck(440.0), Tone::bowed(220.0), Tone::pluck(110.0).with_timbre(Timbre::saw(30))] {
            for s in t.samples(2.0, 8_000) {
                assert!(s.abs() <= 1.0 + 1e-9, "sample out of range: {s}");
            }
        }
    }

    /// ★ Timbre is Fourier: the same pitch, different recipes, genuinely
    /// different sounds. If two timbres produced the same samples, there would
    /// be no such thing as an instrument.
    #[test]
    fn the_same_note_on_two_timbres_is_two_sounds() {
        let flute = Tone::pluck(440.0).with_timbre(Timbre::pure());
        let reed = Tone::pluck(440.0).with_timbre(Timbre::clarinet(9));
        let differ = (1..500).filter(|k| {
            let t = *k as f64 / 8_000.0;
            (flute.at(t) - reed.at(t)).abs() > 0.05
        });
        assert!(differ.count() > 100, "the two timbres are barely distinguishable");
    }

    /// A clarinet has no even harmonics. That absence is what makes it woody
    /// rather than bright, and it is the whole difference from a sawtooth.
    #[test]
    fn a_clarinet_is_missing_its_even_harmonics() {
        let Timbre(parts) = Timbre::clarinet(10);
        for (k, a) in parts.iter().enumerate() {
            let harmonic = k + 1;
            if harmonic % 2 == 0 {
                assert_eq!(*a, 0.0, "harmonic {harmonic} should be absent");
            } else {
                assert!(*a > 0.0, "harmonic {harmonic} should be there");
            }
        }
        assert!(Timbre::saw(10).0.iter().all(|a| *a > 0.0), "a saw keeps all of them");
    }

    /// ★ `1/n` is the sound of a corner. A sawtooth falls off as `1/n` and a
    /// triangle as `1/n²`, and that is exactly why one is bright and the other
    /// soft — the same fact as a square wave needing `1/n` to have a vertical
    /// edge.
    #[test]
    fn brightness_is_how_slowly_the_harmonics_fall_off() {
        let energy_up_high = |t: Timbre| {
            let all: f64 = t.0.iter().map(|a| a.abs()).sum();
            let high: f64 = t.0.iter().skip(4).map(|a| a.abs()).sum();
            high / all
        };
        assert!(energy_up_high(Timbre::saw(16)) > energy_up_high(Timbre::triangle(16)));
        assert!(energy_up_high(Timbre::triangle(16)) > energy_up_high(Timbre::pure()));
        assert_eq!(energy_up_high(Timbre::pure()), 0.0, "one sine has nothing up high at all");
    }

    /// ★ The envelope is `e^{−t/τ}`: after one time constant it is down to
    /// `1/e`. The same exponential as a branch settling — that is not an
    /// analogy, it is the same equation.
    #[test]
    fn the_envelope_dies_away_exponentially() {
        let t = Tone::pluck(440.0).with_decay(0.5);
        let peak = t.envelope(t.attack);
        assert!((t.envelope(0.5) / peak - (-1.0f64).exp() / (-t.attack / 0.5f64).exp()).abs() < 0.02);
        assert!(t.envelope(5.0) < 0.001, "it should be all but gone");
        assert_eq!(t.envelope(-1.0), 0.0, "and silent before it starts");
    }

    /// A note eases in rather than starting with a step. A step is a corner,
    /// and a corner is a click.
    #[test]
    fn a_note_starts_from_silence() {
        let t = Tone::bowed(440.0);
        assert_eq!(t.envelope(0.0), 0.0);
        assert!(t.envelope(t.attack / 2.0) < t.envelope(t.attack));
        assert!(t.at(0.0).abs() < 1e-12, "the first sample must be silence");
    }

    /// ★ Nyquist. A bright note played high runs out of room: the fundamental
    /// fits and the twelfth harmonic does not, and what does not fit does not
    /// simply vanish — it comes back as a lower frequency that was never
    /// played.
    #[test]
    fn a_bright_high_note_asks_for_more_than_the_rate_can_give() {
        let low = Tone::pluck(220.0).with_timbre(Timbre::saw(12));
        assert!(!low.aliases_at(RATE), "220 Hz with 12 harmonics is only 2.6 kHz");

        let high = Tone::pluck(4_000.0).with_timbre(Timbre::saw(12));
        assert!(high.top_frequency() >= 48_000.0, "4 kHz times twelve harmonics is exactly 48 kHz");
        assert!(high.aliases_at(RATE), "4 kHz with 12 harmonics needs 96 kHz to record");

        // And the rule really is HALF the rate, not the rate.
        let edge = Tone::pluck(11_000.0).with_timbre(Timbre::pure());
        assert!(!edge.aliases_at(RATE), "11 kHz fits in 44.1 kHz");
        assert!(edge.aliases_at(20_000), "but not in 20 kHz");
    }

    /// And here is aliasing actually happening: sampled too slowly, a high
    /// note is indistinguishable from a low one it never contained.
    #[test]
    fn too_few_samples_turns_a_high_note_into_a_low_one() {
        let rate = 1_000;
        // 1100 Hz sampled at 1000 comes back as 100 Hz. Nothing can undo it.
        let high = Tone::pluck(1_100.0).with_timbre(Timbre::pure()).with_decay(1e6);
        let ghost = Tone::pluck(100.0).with_timbre(Timbre::pure()).with_decay(1e6);
        let (a, b) = (high.samples(0.05, rate), ghost.samples(0.05, rate));
        let worst = a.iter().zip(&b).skip(10).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max);
        assert!(worst < 0.02, "they should be indistinguishable, but differ by {worst}");
    }

    #[test]
    fn sampling_gives_the_number_of_samples_it_says() {
        assert_eq!(Tone::pluck(440.0).samples(1.0, 8_000).len(), 8_000);
        assert_eq!(Tone::pluck(440.0).samples(0.0, 8_000).len(), 0);
    }

    /// ★ The recipe, the picture and the sound are one thing. The waveform
    /// drawn from `waves()` has to be the same curve the samples trace, or the
    /// picture would be illustrating something other than what you hear.
    ///
    /// With the envelope flat, since `waveform` shows the steady shape and
    /// `at` includes the envelope — a difference worth having and worth
    /// stating.
    #[test]
    fn what_is_drawn_is_what_is_heard() {
        // No attack and effectively no decay, so the envelope is flat at 1 and
        // the two views are comparable. `waveform` is deliberately the STEADY
        // shape; `at` includes the envelope.
        let t = Tone::pluck(1.0).with_timbre(Timbre::clarinet(9)).with_decay(1e9).with_attack(0.0);
        let drawn = t.waveform(2.0).polylines(Cx::new(-9.0, -9.0), Cx::new(9.0, 9.0), 600);
        // At a fundamental of 1 Hz, one unit of x is one second, so the two
        // are directly comparable.
        for p in drawn.into_iter().flatten() {
            assert!((p.im - t.at(p.re)).abs() < 1e-6, "at x = {}: drew {} but plays {}", p.re, p.im, t.at(p.re));
        }
    }

    /// One upright per harmonic, as tall as it is loud — and a clarinet's
    /// missing even harmonics are missing from the picture too.
    #[test]
    fn the_spectrum_shows_which_harmonics_are_there() {
        let bars = |t: Timbre| {
            Tone::pluck(440.0)
                .with_timbre(t)
                .spectrum()
                .polylines(Cx::new(-99.0, -99.0), Cx::new(99.0, 99.0), 200)
                .into_iter()
                .map(|r| (r[0].re, r[1].im))
                .collect::<Vec<_>>()
        };
        let reed = bars(Timbre::clarinet(6));
        assert_eq!(reed.len(), 6, "one upright per harmonic, present or not");
        for (x, h) in &reed {
            let harmonic = *x as usize;
            assert_eq!(*h == 0.0, harmonic % 2 == 0, "harmonic {harmonic} should be {} tall", if harmonic % 2 == 0 { "not" } else { "" });
        }
        // And the fundamental is the tallest, in every timbre here.
        for t in [Timbre::saw(8), Timbre::triangle(8), Timbre::clarinet(8)] {
            let b = bars(t);
            assert!(b[0].1 >= b.iter().map(|(_, h)| *h).fold(0.0, f64::max) - 1e-12);
        }
    }

    /// The envelope really is a damped oscillator, so the two views agree.
    #[test]
    fn the_envelope_and_the_oscillator_are_the_same_thing() {
        let t = Tone::pluck(440.0).with_decay(0.75);
        let o = t.as_oscillator();
        // zeta*omega is 1/tau: the rate the envelope decays at.
        assert!((o.zeta * o.omega - 1.0 / 0.75).abs() < 1e-9);
    }
}
