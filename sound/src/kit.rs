//! # kit — the sounds themselves
//!
//! [`mixer`](super::mixer) is the machinery; this is the vocabulary. One
//! function per thing that can happen in the animation, each taking **how
//! hard** and giving back a [`Voice`] to strike.
//!
//! ```text
//!     trigger fires with a strength   ->   kit::bounce(strength)   ->   mixer.strike(..)
//! ```
//!
//! ## Why every one of these takes a strength
//!
//! Because a sound that is always the same sound stops being information. A
//! ball dropped from a table and one nudged off a step make the same *event*
//! and must not make the same *noise*, or the ear learns to ignore both. So
//! hardness changes three things at once, which is what changes in life:
//!
//! ```text
//!     louder      the obvious one, and the least of the three
//!     brighter    a hard knock has high harmonics a soft one does not
//!     shorter     energy that went in fast comes out fast
//! ```
//!
//! The second is the one people miss. Turning a quiet knock up does not make
//! it a hard knock; it makes a loud quiet knock, and the ear is not fooled for
//! a moment. Brightness is the tell.
//!
//! ## And why they are all made of things already in the repository
//!
//! Nothing here is a recording or a wavetable. A bounce is
//! [`Tone`](crate::Tone) — harmonics from
//! [`fourier`](../../shapes/fourier/index.html), an envelope from
//! [`Oscillator`](physics::Oscillator) — and wind is noise through the same
//! `e^{−t/τ}` filter as everything else that approaches a target. If you can
//! read the maths you can predict the sound, which is the entire point.

use crate::mixer::Voice;
use crate::tone::{Timbre, Tone};

/// The name the wind is held under. Wind is one continuous sound whose level
/// is pushed at it every frame, not a series of events.
pub const WIND: u32 = 1;

/// A ball landing.
///
/// `hardness` is the speed it arrived with, which is exactly what
/// [`Trigger::turning`](physics::Trigger::turning) hands back — so a bounce is
/// one line: `mixer.strike(kit::bounce(speed))`.
///
/// Low and short. **The pitch does not move with hardness** — it is the same
/// ball, and a ball does not change size when you drop it from higher. What
/// changes is how much of it rings: hit harder, the high harmonics come alive.
/// (Pitch is set by what the thing *is*, so a beach ball thuds and a marble
/// ticks — that belongs to the object, not to the landing.)
pub fn bounce(hardness: f64) -> Voice {
    let h = hardness.clamp(0.0, 1.0);
    Voice::note(
        Tone::pluck(110.0)
            // Brighter when it is hit harder. The part that makes it *sound*
            // harder rather than merely louder.
            .with_timbre(Timbre::triangle(3 + (h * 9.0) as usize))
            // And shorter: energy in fast is energy out fast.
            .with_decay(0.18 - 0.10 * h)
            .with_attack(0.001),
    )
    .at(0.25 + 0.6 * h)
}

/// Wood under strain — a branch bending past where it wants to be.
///
/// Not a note: a creak is wood slipping against itself in fits, so it is noise
/// with a bit of pitch rather than pitch with a bit of noise. Made here as a
/// low, very short clarinet-ish tone, which has only odd harmonics and so
/// sounds hollow rather than musical.
pub fn creak(strain: f64) -> Voice {
    let s = strain.clamp(0.0, 1.0);
    Voice::note(
        // Higher when it is bent further, because a stiffer, more loaded
        // member has a higher note — the same reason a tightened string does.
        Tone::pluck(90.0 + 160.0 * s)
            .with_timbre(Timbre::clarinet(4 + (s * 6.0) as usize))
            .with_decay(0.05 + 0.15 * s)
            .with_attack(0.004),
    )
    .at(0.15 + 0.35 * s)
}

/// A branch or trunk giving way. One heavier, lower, longer creak.
pub fn crack(strain: f64) -> Voice {
    let s = strain.clamp(0.0, 1.0);
    Voice::note(Tone::pluck(55.0 + 45.0 * s).with_timbre(Timbre::saw(12)).with_decay(0.35).with_attack(0.0005))
        .at(0.4 + 0.5 * s)
}

/// Every knob on a fart.
///
/// Spelled out as a struct rather than buried in one function because the
/// first one sounded like a kazoo and the person who has to find out why
/// cannot read Rust at two in the morning -- `/noise` puts these on screen as
/// sliders. Nothing is tuned by taste here that cannot be re-tuned there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fart {
    /// Where the buzz starts, in hertz.
    pub pitch: f64,
    /// Where it slides to as the pressure drains.
    pub to: f64,
    /// How long the slide takes.
    pub slide: f64,
    /// How many harmonics. A flap has a corner in it, so: a lot.
    pub harmonics: usize,
    pub decay: f64,
    pub attack: f64,
    /// Flaps a second -- the "brrrt". **The thing the first version missed.**
    pub flutter: f64,
    /// How far each flap shuts, 0 to 1.
    pub depth: f64,
    /// How much turbulence is mixed in, 0 to 1. **The other thing it missed.**
    /// Gas escaping is not a tidy harmonic stack; without some hiss over the
    /// top it is a musical instrument, and a musical instrument is not funny.
    pub breath: f64,
    /// How bright that turbulence is, in hertz.
    pub cut: f64,
    pub gain: f64,
}

impl Fart {
    /// The default shape, sized by how hard it is, 0 to 1.
    ///
    /// Harder is louder, brighter, longer, starts higher and falls further --
    /// the pressure signature -- and flaps a little SLOWER, because more gas
    /// moving means a heavier flap.
    pub fn of(push: f64) -> Fart {
        let p = push.clamp(0.0, 1.0);
        Fart {
            pitch: 90.0 + 110.0 * p,
            to: 38.0 + 16.0 * p,
            slide: 0.10 + 0.12 * p,
            harmonics: 16 + (p * 10.0) as usize,
            decay: 0.09 + 0.15 * p,
            attack: 0.010,
            flutter: 34.0 - 10.0 * p,
            depth: 0.75,
            breath: 0.35,
            cut: 1600.0,
            gain: 0.3 + 0.6 * p,
        }
    }

    /// The note, and the breath over it.
    ///
    /// Two voices, not one, because they are two different things: a pitched
    /// flapping and an unpitched rush of gas. Faking the second with more
    /// harmonics on the first only ever sounds like a brighter kazoo.
    pub fn voices(&self) -> Vec<Voice> {
        let mut out = vec![Voice::note(
            Tone::pluck(self.pitch.max(1.0))
                .with_timbre(Timbre::saw(self.harmonics.clamp(1, 64)))
                .with_decay(self.decay.max(1e-3))
                .with_attack(self.attack.max(0.0))
                .sliding_to(self.to.max(1.0), self.slide.max(1e-3))
                .fluttering(self.flutter.max(0.0), self.depth),
        )
        .at(self.gain.clamp(0.0, 1.0) * (1.0 - 0.35 * self.breath.clamp(0.0, 1.0)))];
        if self.breath > 0.0 {
            out.push(
                // 0.08, and the number is small for two compounding reasons
                // that both push the same way:
                //
                //   - a `Timbre` is divided by the sum of its parts so a note
                //     can never clip, so a saw with two dozen harmonics comes
                //     out about four times quieter than its gain suggests;
                //   - `Voice::hiss` puts back what its filter took out, and
                //     for a knock that make-up is `back^2 * 0.55`, which at a
                //     1.6 kHz corner is about SIXTEEN. A knock has no divisor
                //     and a large multiplier.
                //
                // At 0.8 the breath measured twice the buzz: the fart was a
                // hiss with a hum underneath, which is much of why it did not
                // sound like one. Do not tune this by eye -- the balance is
                // held by `the_buzz_leads_and_the_breath_sits_on_top`.
                Voice::knock(self.cut.clamp(60.0, 8000.0), (self.decay * 1.3).max(1e-3))
                    .at(self.gain.clamp(0.0, 1.0) * self.breath.clamp(0.0, 1.0) * 0.08),
            );
        }
        out
    }
}

/// Wind, let go.
///
/// A fart is not a note and not a knock: it is a **relaxation oscillation**,
/// soft tissue flapping open and shut because the pressure behind it keeps
/// building and keeps escaping. Four things, and leaving any of them out
/// produces a sound nobody laughs at:
///
/// ```text
///     buzzy     a flap is a near-square corner, so the harmonics run high
///     falling   the pressure driving it drains, so the pitch SLIDES DOWN
///     flapping  it sputters rather than holding a note -- the "brrrt"
///     breathy   gas escaping is turbulence, not a harmonic stack
/// ```
///
/// The first version had the first two and sounded like a kazoo, which is
/// what the last two are for. See [`Fart`] for every knob, and `/noise` for
/// them as sliders.
pub fn fart(push: f64) -> Vec<Voice> {
    Fart::of(push).voices()
}

/// A click for anything the person did — a key, a tap on a shape.
///
/// Short and high on purpose. Feedback for your own action should be over
/// before you have finished noticing it, or it feels like lag.
pub fn tap() -> Voice {
    Voice::note(Tone::pluck(880.0).with_timbre(Timbre::pure()).with_decay(0.04).with_attack(0.0005)).at(0.3)
}

/// The wind itself, to be **held** rather than struck.
///
/// ```text
///     mixer.hold(kit::WIND, kit::wind(0.0));       once
///     mixer.level(kit::WIND, ..);                  every frame
///     mixer.colour(kit::WIND, kit::gustiness(v));  every frame
/// ```
pub fn wind(level: f64) -> Voice {
    Voice::rustle(gustiness(level)).at(level.clamp(0.0, 1.0))
}

/// How bright the wind should be at a given strength, in Hz.
///
/// The ear reads brightness as speed more than it reads volume — a gale
/// recorded quietly still sounds like a gale, and a breeze turned up still
/// sounds like a breeze. So this is the more important of the two numbers
/// pushed at the wind each frame.
pub fn gustiness(level: f64) -> f64 {
    200.0 + 3_000.0 * level.clamp(0.0, 1.0)
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::mixer::Mixer;

    /// Render one struck voice on its own and measure it.
    fn take(v: Voice, seconds: f64, rate: u32) -> Vec<f32> {
        let mut m = Mixer::new();
        m.strike(v);
        let mut out = vec![0.0f32; (seconds * f64::from(rate)) as usize];
        m.fill(&mut out, 1, rate);
        out
    }

    fn peak(b: &[f32]) -> f64 {
        b.iter().fold(0.0f64, |a, s| a.max(f64::from(s.abs())))
    }

    /// How bright a sound is, as a number.
    ///
    /// The energy of the **difference** between one sample and the next,
    /// against the energy of the samples themselves. Differencing is a crude
    /// high-pass — it barely touches a slow wave and doubles a fast one — so
    /// the ratio rises with harmonic content and is blind to volume.
    ///
    /// Counting zero crossings would be simpler and is wrong twice over here:
    /// a shorter note crosses fewer times in a fixed window merely for being
    /// shorter, and a triangle's harmonics fall off as 1/n², far too weakly to
    /// push the signal back across zero at all. It would read "brighter" as
    /// "longer and lower", which is the opposite of the claim.
    ///
    /// Measured over the first `LOOK` samples, while both sounds are still
    /// sounding — after one has died the comparison is against silence.
    fn brightness(b: &[f32]) -> f64 {
        const LOOK: usize = 800;
        let b = &b[..b.len().min(LOOK)];
        let energy: f64 = b.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
        let change: f64 = b.windows(2).map(|w| f64::from(w[1] - w[0]).powi(2)).sum();
        change / energy.max(1e-12)
    }

    /// How long until it has all but stopped.
    fn length(b: &[f32]) -> usize {
        b.iter().rposition(|s| s.abs() > 0.01).unwrap_or(0)
    }

    /// ★ A hard landing is not a loud soft landing. It is louder **and
    /// brighter and shorter**, and the middle one is what the ear actually
    /// reads as force — turn a gentle knock up and it stays a gentle knock.
    #[test]
    fn a_hard_landing_differs_from_a_soft_one_in_more_than_volume() {
        let soft = take(bounce(0.1), 0.5, 16_000);
        let hard = take(bounce(1.0), 0.5, 16_000);

        assert!(peak(&hard) > peak(&soft), "louder");
        // At a FIXED pitch, which is why `bounce` keeps one — move the
        // fundamental as well and this measure is reading two things at once.
        assert!(brightness(&hard) > brightness(&soft), "and brighter, which is the one that matters");
        assert!(length(&hard) < length(&soft), "and shorter, because it went in fast");
    }

    /// A bounce is low — it is a thud, not a ping. If this creeps up the whole
    /// thing sounds like a table-tennis ball whatever it is drawn as.
    #[test]
    fn a_bounce_is_low_and_a_tap_is_high() {
        let thud = take(bounce(0.5), 0.3, 16_000);
        let click = take(tap(), 0.3, 16_000);
        assert!(brightness(&click) > brightness(&thud) * 2.0, "a tap should be far higher");
    }

    /// Feedback for your own action must be over before you notice it, or it
    /// feels like the program is lagging behind your hand.
    #[test]
    fn a_tap_is_over_almost_at_once() {
        let click = take(tap(), 1.0, 16_000);
        assert!(length(&click) < 16_000 / 4, "a tap should not ring for a quarter of a second");
    }

    /// ★ Wood under more strain sounds higher, for the same reason a tightened
    /// string does: it is stiffer.
    #[test]
    fn wood_under_more_strain_sounds_tighter() {
        let easy = take(creak(0.05), 0.4, 16_000);
        let strained = take(creak(1.0), 0.4, 16_000);
        assert!(brightness(&strained) > brightness(&easy), "a bent branch should sound tighter");
        assert!(peak(&strained) > peak(&easy));
    }

    /// A crack is heavier than a creak — lower, longer, louder. Otherwise a
    /// tree going over sounds like a twig.
    #[test]
    fn a_crack_is_heavier_than_a_creak() {
        let c = take(creak(1.0), 1.0, 16_000);
        let big = take(crack(1.0), 1.0, 16_000);
        assert!(peak(&big) > peak(&c), "louder");
        assert!(length(&big) > length(&c), "and it lasts");
    }

    /// ★ Wind rising is heard as brightness more than as volume — a gale
    /// recorded quietly still sounds like a gale.
    #[test]
    fn wind_rising_is_heard_as_brightness() {
        assert!(gustiness(1.0) > gustiness(0.0) * 5.0, "it should hiss a great deal more when it is up");

        let hiss = |level: f64| {
            let mut m = Mixer::new();
            m.hold(WIND, wind(level));
            let mut b = vec![0.0f32; 8_000];
            m.fill(&mut b, 1, 16_000);
            brightness(&b)
        };
        assert!(hiss(1.0) > hiss(0.05) * 2.0, "a gale should hiss and a breeze should not");
    }

    /// Still wind is silence. A background sound held at zero must actually be
    /// nothing, or every quiet moment has a hiss under it.
    #[test]
    fn no_wind_is_silence() {
        let mut m = Mixer::new();
        m.hold(WIND, wind(0.0));
        let mut b = vec![0.0f32; 2_000];
        m.fill(&mut b, 1, 16_000);
        assert!(b.iter().all(|s| *s == 0.0), "calm should be silent");
    }

    /// Every sound in the kit stays inside the limit on its own, so the mixer's
    /// squashing is a safety net for a busy moment rather than something the
    /// sounds rely on.
    #[test]
    fn nothing_in_the_kit_clips_by_itself() {
        for (name, v) in [
            ("bounce", bounce(1.0)),
            ("creak", creak(1.0)),
            ("crack", crack(1.0)),
            ("tap", tap()),
            ("wind", wind(1.0)),
        ] {
            assert!(peak(&take(v, 0.5, 16_000)) <= 1.0, "{name} clipped");
        }
    }

    /// A strength outside 0..1 is clamped rather than rejected. These are fed
    /// straight from physics, where a number is occasionally larger than
    /// anybody expected, and a panic in the middle of an animation is a worse
    /// answer than a loud bounce.
    #[test]
    fn an_unreasonable_strength_is_clamped_not_a_panic() {
        for v in [bounce(50.0), creak(-3.0), crack(f64::MAX), wind(9.0)] {
            let b = take(v, 0.2, 16_000);
            assert!(b.iter().all(|s| s.is_finite()), "it should still be a sound");
            assert!(peak(&b) <= 1.0);
        }
    }

    /// Render a whole sound -- which may be several voices at once.
    fn take_all(vs: Vec<Voice>, seconds: f64, rate: u32) -> Vec<f32> {
        let mut m = Mixer::new();
        for v in vs {
            m.strike(v);
        }
        let mut out = vec![0.0f32; (seconds * f64::from(rate)) as usize];
        m.fill(&mut out, 1, rate);
        out
    }

    /// The pitched part of a sound, for asking about its pitch.
    fn tone_of(vs: &[Voice]) -> Tone {
        vs.iter()
            .find_map(|v| match &v.source {
                crate::mixer::Source::Note(t) => Some(t.clone()),
                _ => None,
            })
            .expect("a fart has a note in it")
    }

    #[test]
    fn a_bigger_fart_is_louder() {
        let small = peak(&take_all(fart(0.15), 0.8, 44_100));
        let big = peak(&take_all(fart(0.95), 0.8, 44_100));
        assert!(big > small * 1.5, "a big one measures {big:.3} and a small one {small:.3}");
    }

    #[test]
    fn a_bigger_fart_goes_on_longer() {
        let lasts = |p: f64| {
            let b = take_all(fart(p), 1.6, 44_100);
            let top = peak(&b).max(1e-9);
            b.iter().rposition(|s| f64::from(s.abs()) > top * 0.05).unwrap_or(0) as f64 / 44_100.0
        };
        let (small, big) = (lasts(0.15), lasts(0.95));
        assert!(big > small * 1.4, "a big one runs {big:.3}s and a small one {small:.3}s");
    }

    /// The joke, as an assertion -- and for EVERY size, not just the one that
    /// happened to get listened to.
    #[test]
    fn every_fart_falls_in_pitch() {
        for k in 0..=20 {
            let p = k as f64 / 20.0;
            let t = tone_of(&fart(p));
            let (start, end) = (t.frequency_at(0.0), t.frequency_at(0.35));
            assert!(end < start * 0.75, "a fart of {p:.2} starts at {start:.0} Hz and is still at {end:.0} Hz");
        }
    }

    #[test]
    fn a_harder_fart_starts_higher_and_falls_further() {
        let (small, big) = (tone_of(&fart(0.15)), tone_of(&fart(0.95)));
        assert!(big.frequency_at(0.0) > small.frequency_at(0.0), "harder starts higher");
        let drop = |t: &Tone| t.frequency_at(0.0) - t.frequency_at(0.4);
        assert!(drop(&big) > drop(&small), "harder has further to fall");
    }

    /// Buzz is the other half. A fart has a corner in it and a bounce does
    /// not, so it must measure brighter.
    #[test]
    fn a_fart_is_buzzier_than_a_bounce() {
        let f = brightness(&take_all(fart(0.6), 0.5, 44_100));
        let b = brightness(&take(bounce(0.6), 0.5, 44_100));
        assert!(f > b, "fart measures {f:.4} and bounce {b:.4}; the fart should have the harder edge");
    }

    /// The "brrrt". A fart that holds a steady note is a kazoo, and that is
    /// precisely what the first one sounded like.
    #[test]
    fn a_fart_sputters() {
        let t = tone_of(&fart(0.6));
        let f = t.flutter.expect("a fart has to flap");
        assert!(f.rate > 8.0 && f.rate < 60.0, "flapping at {:.1} Hz is not a flap", f.rate);
        // Full at the start, nearly shut half a flap later, open again a flap
        // later still.
        assert!((t.wobble(0.0) - 1.0).abs() < 1e-9, "it must start open, or it clicks");
        let shut = t.wobble(0.5 / f.rate);
        assert!((shut - (1.0 - f.depth)).abs() < 1e-9, "halfway through a flap it should be at {:.2}", 1.0 - f.depth);
        assert!((t.wobble(1.0 / f.rate) - 1.0).abs() < 1e-9, "and open again after a whole one");
        assert!(shut > 0.0, "a flap that shuts completely is two sounds, not one shaking");
    }

    /// The flap has to survive into the SOUND, not merely into `wobble`.
    ///
    /// This is the test that was missing: `a_fart_sputters` checks the
    /// envelope maths and passed happily while the rendered default had no
    /// audible flap in it at all, because the breath was loud enough to fill
    /// in every dip.
    #[test]
    fn the_flap_is_audible_in_the_rendered_sound() {
        let dip = |flutter: f64| {
            // A steady, fairly high pitch on purpose. The envelope has to be
            // measured over whole cycles of the WAVE, or what gets measured is
            // the wave itself; at 200 Hz a cycle is 5 ms and a flap is 40, so
            // the two come apart. A sliding note down to 48 Hz does not.
            // 400 Hz and a 5 ms window: two whole cycles of wave, an eighth
            // of a flap.
            let shape = Fart {
                pitch: 400.0,
                to: 400.0,
                slide: 0.01,
                breath: 0.0,
                decay: 0.9,
                flutter,
                depth: 0.95,
                gain: 1.0,
                ..Fart::of(0.6)
            };
            let b = take_all(shape.voices(), 0.5, 44_100);
            // The envelope, as the loudest sample in each 5 ms.
            let per = 220;
            let env: Vec<f64> =
                b.chunks(per).map(|c| c.iter().fold(0.0f64, |a, s| a.max(f64::from(s.abs())))).collect();
            let look = &env[2..env.len() / 2];
            let hi = look.iter().fold(0.0f64, |a, &b| a.max(b)).max(1e-9);
            let lo = look.iter().fold(f64::INFINITY, |a, &b| a.min(b));
            lo / hi
        };
        let steady = dip(0.0);
        let flapping = dip(25.0);
        assert!(steady > 0.2, "a note with no flap should not dip much, and it dips to {steady:.3}");
        assert!(flapping < steady / 3.0, "a flapping one should nearly shut; it only reaches {flapping:.3}");
    }

    /// And the buzz has to be the thing you hear, with the breath over it.
    /// At the wrong balance a fart is a hiss, which is not funny.
    #[test]
    fn the_buzz_leads_and_the_breath_sits_on_top() {
        let shape = Fart::of(0.6);
        let buzz = peak(&take_all(vec![shape.voices().remove(0)], 0.5, 44_100));
        let all = shape.voices();
        let breath = peak(&take_all(vec![all[1].clone()], 0.5, 44_100));
        assert!(buzz > breath * 1.5, "the buzz measures {buzz:.3} against {breath:.3} of breath");
        assert!(breath > buzz * 0.08, "but it still needs breath; only {breath:.3} against {buzz:.3}");
    }

    /// The other half of why it was a kazoo: escaping gas is turbulence, and
    /// turbulence is not a harmonic stack.
    #[test]
    fn a_fart_has_breath_in_it() {
        let voices = fart(0.6);
        assert_eq!(voices.len(), 2, "a note and a breath");
        assert!(
            voices.iter().any(|v| matches!(v.source, crate::mixer::Source::Knock { .. })),
            "one of them has to be unpitched"
        );
        let dry = Fart { breath: 0.0, ..Fart::of(0.6) };
        assert_eq!(dry.voices().len(), 1, "turning the breath off should leave the note alone");
    }

    /// And it must MEASURE breathier, not just contain a voice labelled so.
    #[test]
    fn a_fart_is_less_tonal_than_a_plain_note() {
        let f = crate::noise::tonality(&take_all(fart(0.6), 0.5, 44_100));
        let b = crate::noise::tonality(&take_all(vec![bounce(0.6)], 0.5, 44_100));
        assert!(f < b, "fart measures {f:.4} and a bounce {b:.4}; the fart should be the less tonal of the two");
    }

    /// Nyquist. A saw with two dozen terms starting high is exactly how to
    /// fall off the edge of the sample rate, and what comes back is a
    /// DIFFERENT, lower sound that nothing afterwards can undo.
    #[test]
    fn no_fart_aliases_at_the_rate_it_will_be_played_at() {
        for k in 0..=20 {
            let p = k as f64 / 20.0;
            let top = tone_of(&fart(p)).top_frequency();
            // Half of 22050, the rate it is actually served at.
            assert!(top < 11_025.0, "a fart of {p:.2} reaches {top:.0} Hz, past half of 22050");
        }
    }

}

// ===========================================================================
// The game noises. Written as [`crate::noise::Grain`]s rather than as voices,
// because a grain is numbers and numbers are what a test can measure, a file
// can hold, and a browser can be told.

use crate::noise::Grain;

/// **A die thrown.** Not one hit — a die tumbling is a *series* of them, one
/// each time it goes over an edge, and the gaps between them grow as it slows.
///
/// The times are the same curve the die is drawn with. `plotkit::dice` turns
/// through `flips(t) = n·ease(t)` where `ease` is the scaled `1 − e^{−t/τ}`, so
/// the k-th contact is where `flips(t) = k`:
///
/// ```text
///     t_k = −τ · ln(1 − (k/n)·(1 − e^{−OVER/τ}))
/// ```
///
/// That is the same equation read backwards, and it is why the sound and the
/// picture cannot drift apart: they are one function, inverted.
///
/// Each contact is a **knock** and not a note. A tone with a decay is a pitched
/// thing being struck — a bell, a bar, a spoon on a saucepan — and it rings. A
/// die on card is broadband and the board swallows it, so `cut` is low and
/// there is no pitch at all. Getting that wrong is what made it sound metallic.
pub fn roll(flips: usize) -> Vec<Grain> {
    let n = flips.clamp(3, 24) as f64;
    let tau = plotkit::dice::REST;
    let span = 1.0 - (-plotkit::dice::OVER / tau).exp();
    (1..=flips.clamp(3, 24))
        .map(|k| {
            let part = k as f64 / n;
            let at = -tau * (1.0 - part * span).max(1e-6).ln();
            // Quieter as it settles, and duller: the last few are the die
            // rocking to a stop rather than bouncing.
            let left = 1.0 - part;
            // Low, because a die lands on a board and a board is wood. The
            // cut is the whole of the difference: above about a kilohertz what
            // comes through is hiss, and hiss is what the ear reads as metal.
            let knock = Grain::knock(at, 240.0 + 380.0 * left, 0.016 + 0.014 * left, 0.07 + 0.15 * left);
            // And a thump of the board itself under it. Wood has a body: a low
            // resonance that does not last long enough to be a pitch but
            // without which the contact is a click and not a knock.
            //
            // Short on purpose -- long enough and it starts to ring, which is
            // the fault being fixed. `tonality` is what says whether it has.
            let body = Grain::note(at, 132.0, 0.009 + 0.006 * left, 0.025 + 0.040 * left);
            [knock, body]
        })
        .flatten()
        .collect()
}

/// **A token on a square.** Short, soft, and quiet enough to hear ten of in a
/// row without it becoming a drum roll.
pub fn step() -> Vec<Grain> {
    // Measured rather than guessed: at a gain of 0.16 this came out at 0.39
    // peak, which is louder than a capture. A step has to sit UNDER everything
    // else in the game -- four of them go past in a second.
    //
    // And low, like everything else that touches this board. At 2400 it was a
    // tick on glass.
    vec![Grain::knock(0.0, 900.0, 0.007, 0.06)]
}

/// **A capture.** Low and with a bite on it: a knock for the contact and a
/// short low note under it, because something has been hit hard enough to make
/// the board itself sound.
pub fn cut() -> Vec<Grain> {
    vec![Grain::knock(0.0, 380.0, 0.035, 0.24), Grain::note(0.004, 88.0, 0.030, 0.07)]
}

/// **A token home.** Two notes going up a fifth — the one place a *note* is
/// right, because this is meant to sound like an announcement rather than like
/// something being hit.
pub fn home() -> Vec<Grain> {
    vec![Grain::note(0.0, 523.25, 0.10, 0.20), Grain::note(0.09, 783.99, 0.16, 0.20)]
}
