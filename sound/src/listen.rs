//! # listen — taking a sound apart
//!
//! The other direction. [`kit`](crate::kit) builds a sound from numbers; this
//! takes a recording and works out what numbers would have built it.
//!
//! It exists because a person can make a noise with their mouth far more
//! easily than they can describe it, and because the thing that makes a sound
//! *that* sound is not obvious even when you wrote the synthesiser.
//!
//! ## Nothing new, again
//!
//! | to find | ask | which is |
//! |---|---|---|
//! | the pitch | when does it look like itself again? | autocorrelation |
//! | the harmonics | how much of it turns at `n` times that? | a Fourier sum |
//! | the flapping | the same question, asked of the LOUDNESS | autocorrelation |
//! | how it dies | the slope of `ln(loudness)` | `e^{-t/tau}` |
//!
//! The second row is the whole of the foundation: a sound is a sum of circles
//! turning at whole-number multiples of one speed, and asking "how much of
//! this one?" is multiplying by `e^{-i omega t}` and adding up. The same
//! question [`shapes::fourier`] asks of a drawing, asked of the air.
//!
//! ## Goertzel, not a full transform
//!
//! A whole FFT would give every frequency, and all but a couple of dozen of
//! them would be thrown away. Goertzel's method asks about ONE frequency for
//! the cost of one multiply and two adds per sample, so asking about thirty
//! harmonics costs thirty cheap passes rather than one expensive one. It is
//! also about ten lines, which matters more here than speed: this file is
//! meant to be read.

use crate::kit::Fart;
use std::f64::consts::TAU;

/// How much of `samples` is turning at `freq`, as an amplitude.
///
/// Goertzel's method. The recurrence
///
/// ```text
///     s[k] = x[k] + 2 cos(w) s[k-1] - s[k-2]
/// ```
///
/// is a resonator tuned to `w`: feed it the signal and whatever was at that
/// frequency piles up in its last two values. What comes out is the size of
/// one bin of a Fourier transform, got without computing the others.
pub fn at_frequency(samples: &[f64], rate: f64, freq: f64) -> f64 {
    if samples.is_empty() || freq <= 0.0 || freq >= rate / 2.0 {
        return 0.0;
    }
    let w = TAU * freq / rate;
    let coeff = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for &x in samples {
        let s0 = x + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - coeff * s1 * s2;
    2.0 * power.max(0.0).sqrt() / samples.len() as f64
}

/// How much of `samples` is turning at `n` times a pitch that is SLIDING.
///
/// **A sliding sound has no spectrum, and this is the way round that.**
///
/// Ask [`at_frequency`] about a note whose pitch is falling and it answers
/// about a frequency the sound only passed through. Over the quarter second
/// worth looking at, a fart falls from 160 Hz to 70, so the fourth harmonic
/// sweeps from 640 down to 280 -- straight through where the second, third and
/// fourth all live. Every bin is smeared into its neighbours and the answer is
/// mush. A fart built with 23 harmonics came back claiming 48.
///
/// So slide with it. [`crate::tone::Tone::phase`] knows where a gliding note's
/// phase has got to at any moment -- **phase is the integral of frequency**,
/// the one piece of calculus this crate cannot do without -- and the same
/// formula read backwards gives a reference to compare against:
///
/// ```text
///     phase(t) = to.t + (from - to).tau.(1 - e^(-t/tau))
/// ```
///
/// Correlate against `e^(-i.n.phase(t))` instead of `e^(-i.2.pi.f.t)` and the
/// harmonic sits still in the reference frame of the glide. It is the same
/// Fourier question -- how much of this circle is in that? -- asked from a
/// turning chair.
pub fn along_glide(samples: &[f64], rate: f64, from: f64, to: f64, tau: f64, n: f64) -> f64 {
    if samples.is_empty() || n <= 0.0 || from <= 0.0 {
        return 0.0;
    }
    let tau = tau.max(1e-4);
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (k, &x) in samples.iter().enumerate() {
        let t = k as f64 / rate;
        // The phase the synthesiser would have been at, times n.
        let ph = TAU * n * (to * t + (from - to) * tau * (1.0 - (-t / tau).exp()));
        re += x * ph.cos();
        im += x * ph.sin();
    }
    2.0 * (re * re + im * im).sqrt() / samples.len() as f64
}

/// Where the pitch started, where it ended, and how long it took: `(from, to,
/// tau)`.
///
/// `tau` is measured, not assumed -- the moment the pitch has closed `1 - 1/e`
/// of the gap, which is what a time constant MEANS. Before this it was a
/// third of the clip's length, which is a guess dressed as a number.
pub fn glide_of(samples: &[f64], rate: f64) -> (f64, f64, f64) {
    let steps = 24usize;
    let window = ((rate / 40.0) * 3.0) as usize;
    let track = pitch_track(samples, rate, steps);
    let span = samples.len().saturating_sub(window) as f64 / rate;
    let heard: Vec<(f64, f64)> = track
        .iter()
        .enumerate()
        .filter(|(_, p)| **p > 0.0)
        .map(|(k, p)| (span * k as f64 / steps as f64 + window as f64 / (2.0 * rate), *p))
        .collect();
    if heard.is_empty() {
        return (0.0, 0.0, 0.1);
    }
    // The highest near the start and the lowest near the end.
    //
    // **Because a fart only ever falls** -- the pressure driving it is
    // draining the whole time -- so the extreme at each end is the right
    // estimate, and taking a median over the first third instead reports the
    // middle of the slide as its beginning. It did: 180 Hz came back as 109.
    // Three readings at each end, so one bad window cannot decide it alone.
    let take = heard.len().min(3).max(1);
    let mut from = heard[..take].iter().fold(0.0f64, |a, &(_, p)| a.max(p));
    let to = heard[heard.len() - take..].iter().fold(f64::INFINITY, |a, &(_, p)| a.min(p)).min(from);

    // A second look at the beginning, now that we know roughly where to look.
    // The first pass has to use a window long enough for the lowest note worth
    // finding -- 75 ms -- and a fart has already fallen a long way in 75 ms,
    // so it reports the middle of the slide as the start.
    //
    // **And it has to happen HERE, before tau.** Refining the start afterwards
    // leaves `from` and `tau` describing different sounds, and the glide path
    // built from the pair fits neither -- which quietly wrecked the harmonic
    // count, because every harmonic is measured against that path. The same
    // fart read 6 harmonics and 31 on two runs that differed by nothing.
    if from > 40.0 {
        let short = ((rate / from) * 4.0) as usize;
        if short < samples.len() {
            let again = pitch(&samples[..short], rate);
            if again > from {
                from = again.min(900.0);
            }
        }
    }

    let start = heard[0].0;
    let mark = to + (from - to) / std::f64::consts::E;
    let tau = heard
        .iter()
        .find(|(_, p)| *p <= mark)
        .map_or(0.15, |(t, _)| (t - start).max(0.005));
    (from, to, tau.clamp(0.005, 1.5))
}

/// The pitch of a stretch of sound, in hertz, or nought if it has none.
///
/// **When does it look like itself again?** Slide a copy of the sound along
/// itself and see how well it matches: at a lag of exactly one period it
/// matches almost perfectly, and that lag is the pitch. This is how the ear
/// does low notes too -- it is not a Fourier transform, it is a stopwatch.
///
/// Normalised by the energy in both windows, so a sound getting quieter does
/// not read as a sound losing its pitch.
pub fn pitch(samples: &[f64], rate: f64) -> f64 {
    let n = samples.len();
    if n < 64 {
        return 0.0;
    }
    // 40 Hz to 1 kHz covers every voice and every rude noise.
    let lo = (rate / 1000.0).max(2.0) as usize;
    let hi = ((rate / 40.0) as usize).min(n / 2);
    if hi <= lo {
        return 0.0;
    }
    let score = correlate(samples, lo, hi);
    match first_strong_peak(&score, 0.35) {
        Some(k) => rate / (lo + k) as f64,
        None => 0.0,
    }
}

/// How well the sound matches itself at each lag from `lo` to `hi`.
fn correlate(samples: &[f64], lo: usize, hi: usize) -> Vec<f64> {
    let n = samples.len();
    (lo..hi)
        .map(|lag| {
            let m = n - lag;
            let (mut top, mut a, mut b) = (0.0, 0.0, 0.0);
            for k in 0..m {
                top += samples[k] * samples[k + lag];
                a += samples[k] * samples[k];
                b += samples[k + lag] * samples[k + lag];
            }
            if a * b > 1e-12 {
                top / (a * b).sqrt()
            } else {
                0.0
            }
        })
        .collect()
}

/// The FIRST lag that matches well, not the best one.
///
/// **This is the whole of the octave problem.** A sound also looks like
/// itself after two periods, and three, and for anything that decays those
/// later matches can score very slightly higher -- so taking the best answer
/// reports a note an octave down, or a flap a quarter of its real rate. Both
/// happened here. Walk up instead, and take the first peak that clears a
/// share of the best: the shortest period that explains the sound is the
/// period.
fn first_strong_peak(score: &[f64], floor: f64) -> Option<usize> {
    let best = score.iter().fold(0.0f64, |a, &b| a.max(b));
    if best < floor {
        return None;
    }
    let bar = best * 0.88;
    for k in 1..score.len() - 1 {
        if score[k] >= bar && score[k] >= score[k - 1] && score[k] >= score[k + 1] {
            return Some(k);
        }
    }
    score.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(k, _)| k)
}

/// The pitch at each of `steps` moments through the sound.
///
/// A fart's whole joke is in this list: it starts high and ends low. Zeros
/// mean that stretch had no pitch to find.
pub fn pitch_track(samples: &[f64], rate: f64, steps: usize) -> Vec<f64> {
    let steps = steps.max(1);
    // Long enough to hold three cycles of the lowest note worth finding.
    let window = ((rate / 40.0) * 3.0) as usize;
    let loudest = samples.iter().fold(0.0f64, |a, &b| a.max(b.abs())).max(1e-9);
    (0..steps)
        .map(|k| {
            let start = (samples.len().saturating_sub(window)) * k / steps;
            let end = (start + window).min(samples.len());
            if end <= start {
                return 0.0;
            }
            let piece = &samples[start..end];
            // Too quiet to have a pitch worth trusting. The tail of a sound
            // is mostly room, and asking it for a note gets you a number --
            // which is how a falling fart once came back as RISING to 900 Hz.
            if piece.iter().fold(0.0f64, |a, &b| a.max(b.abs())) < loudest * 0.08 {
                return 0.0;
            }
            pitch(piece, rate)
        })
        .collect()
}

/// How loud it is, measured every `per` seconds.
///
/// The peak in each window. Good enough for seeing the shape of a sound, and
/// **not** good enough for measuring a flap -- see [`loudness`].
pub fn envelope(samples: &[f64], rate: f64, per: f64) -> Vec<f64> {
    let step = ((per * rate) as usize).max(1);
    samples.chunks(step).map(|c| c.iter().fold(0.0f64, |a, &b| a.max(b.abs()))).collect()
}

/// How loud it is, smoothed over exactly one cycle of `pitch`, four readings a
/// cycle. Returns the readings and the seconds between them.
///
/// **This exists because the obvious thing is wrong.** Chop a sound into
/// windows and take the peak of each, and if the windows are not a whole
/// number of cycles long the peaks rise and fall all by themselves -- the wave
/// drifting in and out of step with the measuring. The result looks exactly
/// like a flap and is nothing but the ruler. Three farts, one of them with the
/// flapping turned off entirely, all came back "flapping 28 times a second":
/// the pitch beating against a 6 ms window.
///
/// Averaging `|x|` over one whole cycle fixes it outright, because the mean of
/// one cycle of anything periodic is the same wherever the cycle starts. The
/// carrier vanishes and only a real change in loudness survives. It is a
/// low-pass filter, built by hand, and the same aliasing the rest of this
/// crate keeps warning about -- arriving this time in the measurement instead
/// of the sound.
pub fn loudness(samples: &[f64], rate: f64, pitch: f64) -> (Vec<f64>, f64) {
    let pitch = pitch.clamp(20.0, 2000.0);
    let window = ((rate / pitch).round() as usize).clamp(4, samples.len().max(4));
    let step = (window / 4).max(1);
    let per = step as f64 / rate;
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + window <= samples.len() {
        let sum: f64 = samples[at..at + window].iter().map(|v| v.abs()).sum();
        out.push(sum / window as f64);
        at += step;
    }
    (out, per)
}

/// How many times a second the loudness shakes, or nought if it is steady.
///
/// The pitch question, asked of the envelope instead of the wave. A fart
/// flaps; a kazoo does not; and that difference is audible long before it is
/// describable.
pub fn flap_rate(env: &[f64], per: f64) -> f64 {
    if env.len() < 12 {
        return 0.0;
    }
    // Take the trend out first, or the decay swamps the shake. A single mean
    // is not enough: subtract one from a sound that is merely dying away and
    // what is left is a straight slope, which correlates with itself at every
    // small lag. So subtract a RUNNING mean, over a span longer than the
    // slowest flap we would believe -- that removes the decay and leaves
    // everything faster than 6 a second alone.
    let span = ((1.0 / (6.0 * per)) as usize).max(3);
    let flat: Vec<f64> = (0..env.len())
        .map(|k| {
            let lo = k.saturating_sub(span / 2);
            let hi = (k + span / 2 + 1).min(env.len());
            env[k] - env[lo..hi].iter().sum::<f64>() / (hi - lo) as f64
        })
        .collect();

    // **A shake goes up and down; a ramp goes down once.** Count the crossings
    // before believing any lag at all.
    let crossings = flat.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
    if crossings < 4 {
        return 0.0;
    }

    // **And a flap is DEEP.** Smoothing over one cycle cannot cancel the
    // carrier exactly, because a cycle is rarely a whole number of samples --
    // at 22050 a note of 60 Hz is 367.5 of them, and the half sample left over
    // leaves a faint ripple at exactly the pitch. It is perfectly periodic, so
    // correlation adores it, and a steady note came back as flapping 59.9
    // times a second. What tells the two apart is size, not regularity: a real
    // flap shuts the sound most of the way, and the leftover of a rounded
    // window is a fraction of a percent.
    let mean = env.iter().sum::<f64>() / env.len() as f64;
    let wobble = (flat.iter().map(|v| v * v).sum::<f64>() / flat.len() as f64).sqrt();
    if wobble < mean * 0.04 {
        return 0.0;
    }

    let lo = 1usize.max((1.0 / (120.0 * per)) as usize);
    let hi = (span + 1).min(flat.len() / 2);
    if hi <= lo + 2 {
        return 0.0;
    }
    let score = correlate(&flat, lo, hi);
    match first_strong_peak(&score, 0.3) {
        Some(k) => 1.0 / ((lo + k) as f64 * per),
        None => 0.0,
    }
}

/// How long it takes to fall to a thirty-seventh, in seconds.
///
/// The slope of `ln(loudness)` against time, by least squares. An exponential
/// is a straight line once you take its logarithm, which is the only reason
/// anybody fits one this way.
pub fn decay(env: &[f64], per: f64) -> f64 {
    let top = env.iter().fold(0.0f64, |a, &b| a.max(b)).max(1e-9);
    let peak_at = env.iter().position(|&v| v >= top * 0.99).unwrap_or(0);
    let pts: Vec<(f64, f64)> = env
        .iter()
        .enumerate()
        .skip(peak_at)
        .filter(|(_, &v)| v > top / 400.0)
        .map(|(i, &v)| ((i - peak_at) as f64 * per, (v / top).ln()))
        .collect();
    if pts.len() < 4 {
        return 0.2;
    }
    let n = pts.len() as f64;
    let (sx, sy): (f64, f64) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    let (sxx, sxy): (f64, f64) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x * x, b + x * y));
    let denom = n * sxx - sx * sx;
    if denom.abs() < 1e-12 {
        return 0.2;
    }
    let slope = (n * sxy - sx * sy) / denom;
    if slope >= -1e-6 {
        2.0
    } else {
        (-1.0 / slope).clamp(0.01, 2.0)
    }
}

/// What this recording looks like as a [`Fart`].
///
/// Not a transcription -- a *best guess at the knobs*, which is what somebody
/// tuning the desk actually wants. Every number here is measured, and the ones
/// that cannot be measured from a short clip keep the default.
pub fn listen(samples: &[f64], rate: f64) -> Fart {
    let mut base = Fart::of(0.6);
    if samples.len() < 256 {
        return base;
    }
    let top = samples.iter().fold(0.0f64, |a, &b| a.max(b.abs())).max(1e-9);
    // Trim the silence either end, or every measurement is of the room.
    let first = samples.iter().position(|v| v.abs() > top * 0.05).unwrap_or(0);
    let last = samples.iter().rposition(|v| v.abs() > top * 0.02).unwrap_or(samples.len() - 1);
    let s = &samples[first..=last.max(first)];
    if s.len() < 256 {
        return base;
    }

    // One coherent triple for the whole of the rest: the harmonics are all
    // measured against the glide path these three describe, so they have to
    // describe the same sound as each other.
    let (from, down_to, tau) = glide_of(s, rate);
    if from > 0.0 {
        base.pitch = from.clamp(20.0, 900.0);
        base.to = down_to.clamp(10.0, 900.0).min(base.pitch);
        base.slide = tau;
    }

    // Loudness, smoothed over one cycle of the LOWEST pitch the sound reaches
    // -- the longest window, so the most smoothing, so the least chance of the
    // carrier leaking into the measurement.
    let (env, per) = loudness(s, rate, base.to.max(40.0));
    base.decay = decay(&env, per);
    base.attack = {
        let hi = env.iter().fold(0.0f64, |a, &b| a.max(b)).max(1e-9);
        (env.iter().position(|&v| v >= hi * 0.9).unwrap_or(0) as f64 * per).clamp(0.0, 0.5)
    };

    // Nothing above half the pitch can be a flap. Amplitude moving that fast
    // is not a sound being interrupted, it IS the sound.
    //
    // Measured against where the sound STARTS, not where it ends. Against the
    // ending it was too strict and threw away a real fart: by the finish the
    // flapping and the pitch are genuinely close -- 26 flaps a second against
    // 50 Hz -- and that closing-in is a lot of why a fart sounds like a fart
    // rather than like a note.
    let ceiling = base.pitch.max(60.0) / 2.0;
    let flap = flap_rate(&env, per);
    let flap = if flap > ceiling { 0.0 } else { flap };
    base.flutter = flap.clamp(0.0, 120.0);
    if flap > 0.0 {
        let mean = env.iter().sum::<f64>() / env.len() as f64;
        let swing = env.iter().fold(0.0f64, |a, &b| a.max((b - mean).abs()));
        base.depth = (swing / mean.max(1e-9)).clamp(0.0, 0.99);
    } else {
        base.depth = 0.0;
    }

    // How many harmonics are actually there: climb until they die away.
    if base.pitch > 20.0 {
        let look = &s[..s.len().min((rate * (base.slide * 3.0).clamp(0.08, 0.6)) as usize)];
        let (a, b, t) = (base.pitch, base.to, base.slide);
        let most = (((rate / 2.0) / base.pitch) as usize).min(48).max(2);
        let amps: Vec<f64> = (1..=most).map(|n| along_glide(look, rate, a, b, t, n as f64)).collect();
        let first_amp = amps[0].max(1e-9);

        // **What counts as a harmonic is what stands above the hiss.**
        //
        // Breath is energy at every frequency, so measuring each harmonic
        // against the fundamental alone counts hiss all the way up: the same
        // fart read 13 harmonics dry and 38 with breath in it. The usual
        // answer -- is this a peak between two quiet gaps? -- does not work
        // here either, because the flapping fills the gaps with sidebands.
        //
        // What is left is the floor. Up at the top of the range there is
        // nothing BUT noise, so whatever is up there is what noise looks like,
        // and a harmonic has to beat it. A dry sound has no floor to speak of
        // and nothing changes; a breathy one stops being counted where it
        // stops being tonal, which is the honest place to stop.
        let mut high: Vec<f64> = amps[amps.len() * 2 / 3..].to_vec();
        high.sort_by(f64::total_cmp);
        let floor = high.get(high.len() / 2).copied().unwrap_or(0.0);
        let bar = (first_amp * 0.02).max(floor * 1.8);

        let mut highest = 1usize;
        // The stack ends where the harmonics stop, not where noise last got
        // lucky: take the first run that ends, not the highest `n` that ever
        // cleared the bar.
        let mut missed = 0usize;
        for (k, &here) in amps.iter().enumerate().skip(1) {
            if here > bar {
                highest = k + 1;
                missed = 0;
            } else {
                missed += 1;
                if missed >= 2 {
                    break;
                }
            }
        }
        base.harmonics = highest.clamp(1, 48);
        // Whatever is not sitting on a harmonic is breath.
        let tonal = crate::noise::tonality(&s.iter().map(|&v| v as f32).collect::<Vec<f32>>());
        base.breath = (1.0 - tonal).clamp(0.0, 1.0);
    }
    base.gain = top.clamp(0.0, 1.0);
    base
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mixer::Mixer;
    use crate::tone::{Timbre, Tone};

    fn render(voices: Vec<crate::Voice>, seconds: f64, rate: u32) -> Vec<f64> {
        let mut m = Mixer::new();
        for v in voices {
            m.strike(v);
        }
        let mut out = vec![0.0f32; (seconds * f64::from(rate)) as usize];
        m.fill(&mut out, 1, rate);
        out.iter().map(|&v| f64::from(v)).collect()
    }

    #[test]
    fn it_finds_the_pitch_of_a_note_it_was_told_nothing_about() {
        for want in [80.0, 147.0, 220.0, 440.0] {
            let s = render(
                vec![crate::Voice::note(
                    Tone::pluck(want).with_timbre(Timbre::saw(8)).with_decay(5.0).with_attack(0.0),
                )],
                0.3,
                44_100,
            );
            let got = pitch(&s, 44_100.0);
            assert!((got - want).abs() < want * 0.03, "a {want} Hz note measured as {got:.1} Hz");
        }
    }

    #[test]
    fn silence_has_no_pitch_and_says_so() {
        assert_eq!(pitch(&vec![0.0; 4096], 44_100.0), 0.0);
    }

    #[test]
    fn it_hears_which_harmonics_are_there() {
        // Odd harmonics only -- a clarinet. The even ones must come back near
        // nothing, which is the whole difference between woody and bright.
        let s = render(
            vec![crate::Voice::note(
                Tone::pluck(200.0).with_timbre(Timbre::clarinet(9)).with_decay(5.0).with_attack(0.0),
            )],
            0.3,
            44_100,
        );
        let one = at_frequency(&s, 44_100.0, 200.0);
        let two = at_frequency(&s, 44_100.0, 400.0);
        let three = at_frequency(&s, 44_100.0, 600.0);
        assert!(two < one * 0.1, "the second harmonic should be missing, and it is {:.3} of the first", two / one);
        assert!(three > one * 0.15, "the third should be there, and it is {:.3} of the first", three / one);
    }

    #[test]
    fn it_hears_a_slide_going_down() {
        let s = render(
            vec![crate::Voice::note(
                Tone::pluck(400.0)
                    .with_timbre(Timbre::saw(6))
                    .with_decay(5.0)
                    .with_attack(0.0)
                    .sliding_to(120.0, 0.2),
            )],
            0.8,
            44_100,
        );
        let track: Vec<f64> = pitch_track(&s, 44_100.0, 7).into_iter().filter(|p| *p > 0.0).collect();
        assert!(track.len() >= 4, "it should find a pitch most of the way through, and found {}", track.len());
        assert!(track[0] > track[track.len() - 1] * 1.8, "it has to hear the fall: {track:?}");
    }

    #[test]
    fn it_hears_the_flapping() {
        for want in [12.0, 25.0, 40.0] {
            let s = render(
                vec![crate::Voice::note(
                    Tone::pluck(300.0)
                        .with_timbre(Timbre::saw(6))
                        .with_decay(9.0)
                        .with_attack(0.0)
                        .fluttering(want, 0.9),
                )],
                0.9,
                44_100,
            );
            let env = envelope(&s, 44_100.0, 0.004);
            let got = flap_rate(&env, 0.004);
            assert!((got - want).abs() < want * 0.2, "flapping at {want}/s measured as {got:.1}/s");
        }
    }

    #[test]
    fn a_steady_note_is_not_reported_as_flapping() {
        let s = render(
            vec![crate::Voice::note(Tone::pluck(300.0).with_timbre(Timbre::saw(6)).with_decay(9.0))],
            0.9,
            44_100,
        );
        let env = envelope(&s, 44_100.0, 0.004);
        assert_eq!(flap_rate(&env, 0.004), 0.0, "there is nothing to hear and it must say so");
    }

    #[test]
    fn it_hears_how_fast_a_sound_dies() {
        for want in [0.08, 0.25, 0.7] {
            let s = render(
                vec![crate::Voice::note(
                    Tone::pluck(220.0).with_timbre(Timbre::saw(6)).with_decay(want).with_attack(0.001),
                )],
                3.0,
                44_100,
            );
            let got = decay(&envelope(&s, 44_100.0, 0.004), 0.004);
            assert!((got - want).abs() < want * 0.35, "a decay of {want}s measured as {got:.3}s");
        }
    }

    #[test]
    fn the_ruler_does_not_invent_a_flap() {
        // A note with nothing shaking about it, at a pitch low enough that a
        // careless window would beat against it. This is the exact failure the
        // three farts showed: all of them "flapping 28 a second".
        for note in [60.0, 90.0, 147.0, 200.0] {
            let s = render(
                vec![crate::Voice::note(Tone::pluck(note).with_timbre(Timbre::saw(14)).with_decay(0.5))],
                1.5,
                22_050,
            );
            let (loud, per) = loudness(&s, 22_050.0, note);
            let got = flap_rate(&loud, per);
            assert_eq!(got, 0.0, "a steady {note} Hz note is not flapping, and it reported {got:.1}/s");
        }
    }

    #[test]
    fn a_fart_with_the_flapping_turned_off_reads_as_not_flapping() {
        let flat = Fart { pitch: 160.0, to: 60.0, slide: 0.2, harmonics: 14, decay: 0.4, flutter: 0.0, depth: 0.0, breath: 0.0, gain: 0.8, ..Fart::of(0.6) };
        let s = render(flat.voices(), 2.0, 22_050);
        let got = listen(&s, 22_050.0);
        assert_eq!(got.flutter, 0.0, "nothing is flapping and it reported {:.1}/s", got.flutter);
    }

    #[test]
    fn one_cycle_of_smoothing_leaves_a_steady_note_steady() {
        let s = render(
            vec![crate::Voice::note(
                Tone::pluck(100.0).with_timbre(Timbre::saw(12)).with_decay(20.0).with_attack(0.0),
            )],
            0.6,
            22_050,
        );
        let (loud, _) = loudness(&s, 22_050.0, 100.0);
        let look = &loud[4..loud.len() - 4];
        let hi = look.iter().fold(0.0f64, |a, &b| a.max(b));
        let lo = look.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        assert!((hi - lo) / hi < 0.06, "a steady note should measure steady, and it wobbles by {:.1}%", 100.0 * (hi - lo) / hi);
    }

    #[test]
    fn sliding_with_the_sound_finds_a_harmonic_that_standing_still_cannot() {
        // One note, falling fast, with a strong tenth harmonic in it. Standing
        // still the tenth is smeared across three or four bins; sliding with
        // it, it stands up.
        let s = render(
            vec![crate::Voice::note(
                Tone::pluck(300.0).with_timbre(Timbre::saw(12)).with_decay(4.0).with_attack(0.0).sliding_to(100.0, 0.12),
            )],
            0.5,
            22_050,
        );
        let still = at_frequency(&s, 22_050.0, 3000.0);
        let moving = along_glide(&s, 22_050.0, 300.0, 100.0, 0.12, 10.0);
        assert!(moving > still * 4.0, "sliding with it should find far more: standing still {still:.5}, sliding {moving:.5}");
    }

    #[test]
    fn the_time_constant_of_a_slide_is_measured_not_guessed() {
        for want in [0.06, 0.15, 0.3] {
            let s = render(
                vec![crate::Voice::note(
                    Tone::pluck(400.0).with_timbre(Timbre::saw(8)).with_decay(6.0).with_attack(0.0).sliding_to(90.0, want),
                )],
                1.4,
                22_050,
            );
            let (_, _, tau) = glide_of(&s, 22_050.0);
            assert!((tau - want).abs() < want * 0.75 + 0.02, "a slide of {want}s measured as {tau:.3}s");
        }
    }

    #[test]
    fn hiss_is_not_counted_as_harmonics() {
        // The same fart twice, once dry and once with breath in it. Breath is
        // at every frequency, so a careless count finds "harmonics" all the
        // way up; the real stack should barely move.
        let dry = Fart { breath: 0.0, ..Fart::of(0.75) };
        let wet = Fart { breath: 0.6, ..Fart::of(0.75) };
        let a = listen(&render(dry.voices(), 2.0, 22_050), 22_050.0).harmonics;
        let b = listen(&render(wet.voices(), 2.0, 22_050), 22_050.0).harmonics;
        assert!(
            b <= a + 4,
            "breath should not add harmonics: dry heard {a}, breathy heard {b}"
        );
    }

    #[test]
    fn the_fart_the_game_actually_plays_is_heard_as_a_fart() {
        // Not a tidy test shape -- the exact thing the corridor fires, breath
        // and all. It must come back falling and flapping.
        for push in [0.25, 0.6, 0.9] {
            let real = Fart::of(push);
            let got = listen(&render(real.voices(), 2.2, 22_050), 22_050.0);
            assert!(got.to < got.pitch * 0.8, "push {push}: it has to fall, and went {:.0} -> {:.0}", got.pitch, got.to);
            assert!(got.flutter > 8.0, "push {push}: it has to flap, and reported {:.1}/s", got.flutter);
            // The stack has to be roughly the stack it was built with -- not
            // exact, since breath makes the question fuzzy, but not a wild
            // swing either. This number used to read 6 on one fart and 31 on
            // another built almost the same.
            let built = real.harmonics as i64;
            let heard = got.harmonics as i64;
            assert!(
                (heard - built).abs() <= 8,
                "push {push}: built with {built} harmonics and heard {heard}"
            );
        }
    }

    /// THE ROUND TRIP. Build a fart from known numbers, play it, listen to it,
    /// and get the numbers back. This is the claim the whole page rests on.
    #[test]
    fn a_fart_can_be_heard_back_into_its_own_knobs() {
        let want = Fart { pitch: 180.0, to: 60.0, slide: 0.2, harmonics: 14, decay: 0.45, flutter: 22.0, depth: 0.85, breath: 0.0, gain: 0.9, ..Fart::of(0.6) };
        let s = render(want.voices(), 1.6, 44_100);
        let got = listen(&s, 44_100.0);
        assert!((got.pitch - want.pitch).abs() < want.pitch * 0.2, "pitch: wanted {} and heard {:.0}", want.pitch, got.pitch);
        assert!(got.to < got.pitch * 0.75, "it has to hear that it fell: {:.0} -> {:.0}", got.pitch, got.to);
        assert!((got.flutter - want.flutter).abs() < want.flutter * 0.3, "flapping: wanted {} and heard {:.1}", want.flutter, got.flutter);
        assert!((got.decay - want.decay).abs() < want.decay * 0.5, "decay: wanted {} and heard {:.3}", want.decay, got.decay);
        assert!(got.harmonics >= 6, "it should hear a stack of harmonics, and heard {}", got.harmonics);
    }
}
