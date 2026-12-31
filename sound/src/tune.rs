//! # A tune you can keep — and a voice turned into numbers
//!
//! The owner asked, on 31 December 2026:
//!
//! > *"will provide my own voice to it the notes can be created and saved as a
//! > json or uploaded at play time with previous sample json or what is a
//! > better file format for this there is already a easel support"*
//!
//! Three questions in one, and they have three different answers.
//!
//! ## 1. The action noises need no file at all
//!
//! A landing, a footstep, a thing picked up — [`crate::kit`] builds every one
//! of them out of a single strength number. There is nothing to save, nothing
//! to upload and nothing to cache, which is why the whole sound design of the
//! game costs a few dozen bytes. **A file for those would be a worse version
//! of a formula.**
//!
//! ## 2. His voice should become numbers, not a recording
//!
//! [`crate::listen`] already goes backwards from samples to parameters: it
//! measures pitch, the glide, the flutter rate, the breath, the decay, and
//! hands back a [`Fart`](crate::kit::Fart). So a recording of him going
//! *brrrp* does not need to ship as a WAV — it ships as **eleven numbers**,
//! and once it is eleven numbers it can be *played with*: pushed harder,
//! stretched longer, pitched down for a bigger character. A WAV can only be
//! played back.
//!
//! That is also the honest version of "my own voice": the thing that makes it
//! *his* is the shape, and the shape is what gets measured.
//!
//! ## 3. The file format is text, not JSON
//!
//! Not JSON, and not MIDI.
//!
//! **Not MIDI**, because it is binary, nobody can open it in an editor and fix
//! a line, and it has nowhere to put `breath` or `flutter` — it would throw
//! away exactly the parameters that make this repo's sounds sound like
//! anything.
//!
//! **Not JSON**, because of how the two fail. A missing comma kills a JSON
//! file; a bad line in a text file kills a line. For something a person is
//! going to hand-edit at half past eleven at night, that difference is the
//! whole argument. [`easel`](../easel/index.html) made the same call and for
//! the same reason: `easel::sheet::to_text` is line-oriented for saving, and
//! `easel::wire` emits JSON only on the wire. This follows it, so the repo has
//! one answer rather than two.
//!
//! A tune looks like this:
//!
//! ```text
//! tune 1
//! name his brrrp song
//! beat 0.40
//! voice brrrp pitch 92.0 to 61.0 slide 0.35 harmonics 14 decay 0.18 attack 0.004 flutter 23.0 depth 0.75 breath 0.33 cut 2200.0 gain 0.80
//! note 0 brrrp 1.00
//! note 2 brrrp 0.70
//! rest 3
//! note 4 brrrp 1.00
//! ```
//!
//! One thing per line, the first word says what the line is, and a line it
//! does not recognise is **skipped rather than fatal** — see [`Tune::from_text`].

use crate::kit::Fart;
use crate::noise::Grain;
use std::fmt::Write as _;

/// Bumped only when an old file would be read wrongly rather than merely
/// incompletely. A reader that skips what it does not know needs this far less
/// often than one that insists.
pub const VERSION: u32 = 1;

/// One sound, named, with its parameters measured or written by hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    /// What the notes call it.
    pub name: String,
    /// The shape itself. [`crate::listen::listen`] produces one of these from
    /// a recording, which is the whole point of the format.
    pub shape: Fart,
}

/// One sound, at one moment, at one loudness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Which beat it lands on. Fractional beats are fine.
    pub beat: f64,
    /// Which [`Voice`] by index.
    pub voice: usize,
    /// How hard, 0 to 1.
    pub push: f64,
}

/// A tune: some voices and when to sound them.
#[derive(Clone, Debug, PartialEq)]
pub struct Tune {
    pub name: String,
    /// Seconds per beat.
    pub beat: f64,
    pub voices: Vec<Voice>,
    pub notes: Vec<Note>,
}

impl Default for Tune {
    fn default() -> Self {
        Tune { name: String::new(), beat: 0.4, voices: Vec::new(), notes: Vec::new() }
    }
}

impl Tune {
    /// How long it runs, in seconds, including the tail of the last note.
    ///
    /// **The tail matters.** A loop cut at the last note's attack clicks; a
    /// loop that runs on until everything has died away does not, and that is
    /// the entire trick to a seamless loop. See
    /// [`long_enough_to_loop_without_a_click`].
    pub fn length(&self) -> f64 {
        self.notes
            .iter()
            .map(|n| {
                let v = self.voices.get(n.voice);
                let tail = v.map_or(0.5, |v| v.shape.decay * 6.0 + v.shape.slide);
                n.beat * self.beat + tail
            })
            .fold(0.0, f64::max)
    }

    /// Turn it into something [`crate::Mixer`] can play.
    pub fn voices_at(&self) -> Vec<(f64, Fart)> {
        self.notes
            .iter()
            .filter_map(|n| {
                let v = self.voices.get(n.voice)?;
                let mut shape = v.shape.clone();
                // `push` scales what the ear actually notices: loudness, and
                // how hard the thing was driven. Scaling only gain gives you a
                // quiet version of the same sound, which reads as further away
                // rather than as gentler.
                shape.gain = (shape.gain * n.push).clamp(0.0, 1.0);
                shape.depth = (shape.depth * (0.55 + 0.45 * n.push)).clamp(0.0, 1.0);
                Some((n.beat * self.beat, shape))
            })
            .collect()
    }

    /// A rough stand-in rendering, for a tune of pitched blips rather than
    /// voices — enough to hear the rhythm before any voice is recorded.
    pub fn grains(&self) -> Vec<Grain> {
        self.notes
            .iter()
            .filter_map(|n| {
                let v = self.voices.get(n.voice)?;
                Some(Grain::note(
                    n.beat * self.beat,
                    v.shape.pitch.max(20.0),
                    v.shape.decay.max(0.02),
                    (v.shape.gain * n.push).clamp(0.0, 1.0),
                ))
            })
            .collect()
    }

    /// Write it out.
    pub fn to_text(&self) -> String {
        let mut out = format!("tune {VERSION}\n");
        if !self.name.is_empty() {
            let _ = writeln!(out, "name {}", one_line(&self.name));
        }
        let _ = writeln!(out, "beat {:.4}", self.beat);
        for v in &self.voices {
            let f = &v.shape;
            let _ = writeln!(
                out,
                "voice {} pitch {:.4} to {:.4} slide {:.4} harmonics {} decay {:.4} \
                 attack {:.4} flutter {:.4} depth {:.4} breath {:.4} cut {:.4} gain {:.4}",
                word(&v.name),
                f.pitch,
                f.to,
                f.slide,
                f.harmonics,
                f.decay,
                f.attack,
                f.flutter,
                f.depth,
                f.breath,
                f.cut,
                f.gain
            );
        }
        for n in &self.notes {
            let name = self.voices.get(n.voice).map_or("?", |v| v.name.as_str());
            let _ = writeln!(out, "note {:.4} {} {:.4}", n.beat, word(name), n.push);
        }
        out
    }

    /// Read one back.
    ///
    /// **A line it does not understand is skipped, not fatal.** That is the
    /// property the whole format choice was for: a typo costs the line it is
    /// on, and a file written by a newer version loses only what is new. A
    /// parser that refuses the file turns a one-character mistake into a
    /// silent game, which is the thing a text format is supposed to prevent.
    ///
    /// The one thing it will not do is invent a voice: a `note` naming a voice
    /// that was never declared is dropped, because a note that plays nothing
    /// is worse than no note — it is a note you will spend an evening looking
    /// for.
    pub fn from_text(text: &str) -> Tune {
        let mut t = Tune::default();
        let mut names: Vec<String> = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut w = line.split_whitespace();
            match w.next() {
                Some("tune") => {}
                Some("name") => t.name = w.collect::<Vec<_>>().join(" "),
                Some("beat") => {
                    if let Some(b) = w.next().and_then(|v| v.parse::<f64>().ok()) {
                        if b > 0.0 && b.is_finite() {
                            t.beat = b;
                        }
                    }
                }
                Some("voice") => {
                    let Some(name) = w.next() else { continue };
                    let mut shape = Fart::of(0.6);
                    // Read the rest as `key value` pairs in any order, so a
                    // hand-written file can leave out whatever it does not
                    // care about and a later version can add a field without
                    // breaking this one.
                    let rest: Vec<&str> = w.collect();
                    for pair in rest.chunks(2) {
                        let [key, value] = pair else { continue };
                        let Ok(v) = value.parse::<f64>() else { continue };
                        if !v.is_finite() {
                            continue;
                        }
                        match *key {
                            "pitch" => shape.pitch = v,
                            "to" => shape.to = v,
                            "slide" => shape.slide = v,
                            "harmonics" => shape.harmonics = (v as usize).clamp(1, 64),
                            "decay" => shape.decay = v,
                            "attack" => shape.attack = v,
                            "flutter" => shape.flutter = v,
                            "depth" => shape.depth = v.clamp(0.0, 1.0),
                            "breath" => shape.breath = v.clamp(0.0, 1.0),
                            "cut" => shape.cut = v,
                            "gain" => shape.gain = v.clamp(0.0, 1.0),
                            _ => {}
                        }
                    }
                    names.push(name.to_string());
                    t.voices.push(Voice { name: name.to_string(), shape });
                }
                Some("note") => {
                    let Some(beat) = w.next().and_then(|v| v.parse::<f64>().ok()) else { continue };
                    let Some(name) = w.next() else { continue };
                    let Some(voice) = names.iter().position(|n| n == name) else { continue };
                    let push = w.next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
                    if beat.is_finite() && beat >= 0.0 {
                        t.notes.push(Note { beat, voice, push: push.clamp(0.0, 1.0) });
                    }
                }
                // `rest` is there so a person can write the silence down. It
                // needs no representation: a beat with no note on it is a rest.
                Some("rest") => {}
                _ => {}
            }
        }
        t
    }
}

/// Collapse a name to one line, because the format is one-thing-per-line and a
/// newline in a name would make two of them.
fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ").trim().to_string()
}

/// A voice name is one word, because `note` finds it by position.
fn word(s: &str) -> String {
    let w: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    if w.is_empty() { "voice".to_string() } else { w }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Tune {
        let mut t = Tune { name: "his brrrp song".into(), beat: 0.4, ..Tune::default() };
        t.voices.push(Voice { name: "brrrp".into(), shape: Fart::of(0.8) });
        t.voices.push(Voice { name: "little".into(), shape: Fart::of(0.25) });
        for (i, (beat, voice, push)) in
            [(0.0, 0, 1.0), (1.0, 1, 0.6), (2.5, 0, 0.8), (4.0, 1, 1.0)].iter().enumerate()
        {
            let _ = i;
            t.notes.push(Note { beat: *beat, voice: *voice, push: *push });
        }
        t
    }

    /// **What goes out comes back.** The only claim a save format really has
    /// to make.
    #[test]
    fn a_tune_survives_being_written_down() {
        let t = sample();
        let back = Tune::from_text(&t.to_text());
        assert_eq!(back.name, t.name);
        assert!((back.beat - t.beat).abs() < 1e-6);
        assert_eq!(back.voices.len(), t.voices.len());
        assert_eq!(back.notes.len(), t.notes.len());
        for (a, b) in t.voices.iter().zip(&back.voices) {
            assert_eq!(a.name, b.name);
            assert!((a.shape.pitch - b.shape.pitch).abs() < 1e-3, "pitch drifted");
            assert!((a.shape.flutter - b.shape.flutter).abs() < 1e-3, "the brrrt drifted");
            assert!((a.shape.breath - b.shape.breath).abs() < 1e-3, "the hiss drifted");
            assert_eq!(a.shape.harmonics, b.shape.harmonics);
        }
        for (a, b) in t.notes.iter().zip(&back.notes) {
            assert!((a.beat - b.beat).abs() < 1e-6);
            assert_eq!(a.voice, b.voice);
            assert!((a.push - b.push).abs() < 1e-3);
        }
        // And again, so the text itself is stable rather than merely
        // round-tripping through the structure once.
        assert_eq!(back.to_text(), t.to_text());
    }

    /// **The whole reason it is not JSON.**
    ///
    /// A missing comma kills a JSON file. A bad line here kills a line, and
    /// everything around it still plays. This is the property, so it is the
    /// test.
    #[test]
    fn a_bad_line_costs_a_line_and_not_the_file() {
        let good = sample().to_text();
        let hurt = good
            .lines()
            .map(|l| if l.starts_with("note 1") { "note one brrrp 0.6" } else { l })
            .collect::<Vec<_>>()
            .join("\n")
            + "\nwhat is this line even\nnote 9 nosuchvoice 1.0\n";
        let t = Tune::from_text(&hurt);
        assert_eq!(t.voices.len(), 2, "the voices survived");
        assert_eq!(t.notes.len(), 3, "one bad note was dropped and the rest played");
        assert_eq!(t.name, "his brrrp song", "the name survived");
        assert!(t.notes.iter().all(|n| n.voice < t.voices.len()), "a note points at nothing");
    }

    /// Order does not matter inside a voice line, and what is left out keeps
    /// its default — so a person can write down only the thing they want to
    /// change.
    #[test]
    fn a_voice_line_can_say_only_what_it_cares_about() {
        let t = Tune::from_text("tune 1\nbeat 0.5\nvoice bip flutter 31.0 pitch 120\nnote 0 bip\n");
        assert_eq!(t.voices.len(), 1);
        let v = &t.voices[0].shape;
        assert!((v.pitch - 120.0).abs() < 1e-9);
        assert!((v.flutter - 31.0).abs() < 1e-9);
        let plain = Fart::of(0.6);
        assert!((v.breath - plain.breath).abs() < 1e-9, "an unmentioned field changed");
        assert_eq!(t.notes.len(), 1);
        assert!((t.notes[0].push - 1.0).abs() < 1e-9, "a note with no push is a full one");
    }

    /// Nothing read out of a file is allowed to reach the synthesiser as a
    /// value that will make it produce silence, a scream, or NaN.
    #[test]
    fn nothing_hostile_in_a_file_reaches_the_speaker() {
        let t = Tune::from_text(
            "tune 1\nbeat -3\nbeat 0\nbeat nonsense\n\
             voice bad gain 9.0 depth -4 breath 11 harmonics 900 pitch inf\n\
             note -5 bad 1.0\nnote 0 bad 40\n",
        );
        assert!(t.beat > 0.0 && t.beat.is_finite(), "beat is {}", t.beat);
        let v = &t.voices[0].shape;
        assert!((0.0..=1.0).contains(&v.gain), "gain is {}", v.gain);
        assert!((0.0..=1.0).contains(&v.depth), "depth is {}", v.depth);
        assert!((0.0..=1.0).contains(&v.breath), "breath is {}", v.breath);
        assert!(v.harmonics <= 64, "harmonics is {}", v.harmonics);
        assert!(v.pitch.is_finite(), "pitch is {}", v.pitch);
        assert_eq!(t.notes.len(), 1, "the negative beat should have gone");
        assert!((0.0..=1.0).contains(&t.notes[0].push));
        for (at, shape) in t.voices_at() {
            assert!(at.is_finite() && at >= 0.0);
            assert!((0.0..=1.0).contains(&shape.gain));
        }
    }

    /// **Long enough to loop without a click.**
    ///
    /// `length` has to run past the last note's attack and out to the end of
    /// its decay, or a loop cut at the buffer's end stops a wave mid-cycle,
    /// and a step is a click.
    #[test]
    fn long_enough_to_loop_without_a_click() {
        let t = sample();
        let last = t.notes.iter().map(|n| n.beat).fold(0.0, f64::max) * t.beat;
        assert!(
            t.length() > last + 0.1,
            "the tune ends {:.3}s after its last note starts",
            t.length() - last
        );
        let quiet = Tune::default();
        assert_eq!(quiet.length(), 0.0, "a tune with no notes takes no time");
    }

    /// A name with a space in it does not become two voices.
    #[test]
    fn a_name_with_a_space_in_it_is_still_one_voice() {
        let mut t = Tune::default();
        t.voices.push(Voice { name: "big brrrp".into(), shape: Fart::of(0.7) });
        t.notes.push(Note { beat: 0.0, voice: 0, push: 1.0 });
        let back = Tune::from_text(&t.to_text());
        assert_eq!(back.voices.len(), 1, "the space split the voice in two");
        assert_eq!(back.notes.len(), 1, "the note lost its voice");
        assert_eq!(back.voices[0].name, "big-brrrp");
    }

    /// The tune can be heard, which is not quite the same as it parsing.
    #[test]
    fn a_tune_makes_a_noise() {
        let t = sample();
        let heard = t.voices_at();
        assert_eq!(heard.len(), 4);
        assert!(heard.windows(2).all(|w| w[0].0 <= w[1].0), "notes came out of order");
        // A gentler note really is gentler, and not merely quieter.
        let full = t.voices_at()[0].1.clone();
        let soft = t.voices_at()[2].1.clone();
        assert!(soft.gain < full.gain, "a softer note is not quieter");
        assert!(soft.depth < full.depth, "a softer note flaps just as hard");
        let g = t.grains();
        assert_eq!(g.len(), 4);
        assert!(g.iter().all(|x| x.freq > 0.0 && x.gain > 0.0));
    }
}
