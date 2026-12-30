//! The play: something to fiddle with, before anything is asked.
//!
//! ## Why this exists
//!
//! Asked for on 2026-12-27, after the owner watched his four-year-old use the
//! site: *"on the subject both grownup and child, it immediately jumps to
//! question, let it be an interactive shell with slider, buttons clicker etc
//! that gives the understanding of the subject and then moves to the
//! question"*.
//!
//! He is right, and the reason is worth stating plainly because this crate's
//! comments have been quietly claiming the opposite. A lesson is a title, a
//! hook, an `idea` of two or more paragraphs, and then six questions; the
//! claim everywhere is that the teaching lives in the `idea` and the `why`,
//! and the questions only check it.
//!
//! **For somebody who cannot read, that claim is false.** The `idea` does not
//! reach them. What reaches them is a picture and a question about it, so the
//! lesson does not teach and then ask -- it only asks. Writing the `idea`
//! better cannot fix that, because the `idea` is addressed to somebody else.
//!
//! So: **the play is the `idea`, for somebody who cannot read the `idea`.** It
//! carries the same load, and it is judged the same way -- does somebody
//! understand something afterwards that they did not before?
//!
//! ## Why it is a table and not a toy
//!
//! The thing that makes this codebase work is that a figure is a DESCRIPTION
//! and a renderer draws it. That is why all one hundred and twenty-four
//! lessons gained animation, a restyle and a gleam in one pass each. A play
//! hand-built per lesson would be the first thing here that does not scale,
//! and the fiftieth would be written badly or not at all.
//!
//! So a play is a HANDLE on one number of a figure: which figure, what the
//! handle moves, between what and what, and one line to say at each setting.
//! One row per lesson, in one table, exactly like `ladder::NEEDS`.
//!
//! ## Why the server sends every setting
//!
//! A play goes to the page as a list of settings, each carrying its own
//! finished `Visual` and its own caption. The obvious alternative -- send the
//! handle and let the page build the figure at each setting -- would put the
//! shape of the figure in two places, and this project has already been bitten
//! by a mirror drifting (`Visual::ticks` against `drawLine`, 2026-12-28, which
//! needed a verifier on both sides to hold).
//!
//! It costs a few kilobytes and buys the thing that matters: **the page cannot
//! disagree with Rust about what any setting looks like**, because it is not
//! asked to have an opinion. Same reason figures are descriptions at all.

use crate::{Mark, Tone, Visual};

/// One position of the handle.
#[derive(Clone, Debug)]
pub struct Step {
    /// The number the handle is showing here. The page displays it large,
    /// because for a non-reader the numeral beside the picture is the entire
    /// lesson: this shape, and this is what it is called.
    pub n: i64,
    pub visual: Visual,
    /// What is true at this setting, in words.
    pub caption: String,
}

/// A figure with a handle on it.
#[derive(Clone, Debug)]
pub struct Play {
    /// The one line of instruction, addressed to whoever is holding the
    /// device -- which for the youngest is a parent reading it out.
    pub says: String,
    /// Which setting it opens on. Rarely the lowest: a ten-frame that opens
    /// empty says nothing, and the first move should be a CHANGE rather than
    /// the first thing that happens.
    pub start: usize,
    pub steps: Vec<Step>,
}

/// What the handle moves.
#[derive(Clone, Copy, Debug)]
enum Handle {
    /// A frame of places. The ten-frame, which is the single most useful
    /// picture in early number.
    ///
    /// `by` is how many places one press adds. Almost always one; two for
    /// counting in twos, and five or ten where the frame is big enough that
    /// one at a time would be a hundred presses. It exists because the first
    /// version did not have it and `count-in-twos` shipped saying "fill a
    /// whole column each time" above a button that filled one dot —
    /// the instruction describing a gesture the handle could not make. Nothing
    /// could have caught that but reading the screen.
    ///
    /// `pair` is the renderer's column-first fill, which is what makes a pair
    /// a PAIR rather than two dots that happen to be next to each other.
    Frame { rows: u32, cols: u32, by: u32, pair: bool },
    /// A circle cut into `total` equal slices, shaded one at a time.
    Slices { total: u32 },
    /// A marker sliding along a number line.
    Slide { from: i64, to: i64 },
}

/// One row per lesson that has a play: the slug, the handle, the instruction,
/// and the caption template.
///
/// `{n}` is the setting, `{t}` the total, `{r}` the rest (`t - n`). A template
/// with none of them would say the same thing at every setting, which
/// `well_handled` refuses -- moving a handle has to change what is SAID as
/// well as what is seen, or the handle is decoration.
const PLAYS: &[(&str, Handle, &str, &str)] = &[
    (
        "how-many",
        Handle::Frame { rows: 2, cols: 5, by: 1, pair: false },
        "Add one. Add another. What do you see?",
        "{n}",
    ),
    (
        "fill-the-frame",
        Handle::Frame { rows: 2, cols: 5, by: 1, pair: false },
        "Fill some in. How many places are left?",
        "{n} filled, {r} empty",
    ),
    (
        "subitise",
        Handle::Frame { rows: 1, cols: 6, by: 1, pair: false },
        "Change it, and look without counting.",
        "{n}",
    ),
    (
        "take-away",
        Handle::Frame { rows: 2, cols: 5, by: 1, pair: false },
        "Take some away. How many are left?",
        "{n} left out of {t}",
    ),
    (
        "bonds-to-ten",
        Handle::Frame { rows: 2, cols: 5, by: 1, pair: false },
        "Move it. The two numbers always add to ten.",
        "{n} and {r} make {t}",
    ),
    (
        "pieces",
        Handle::Slices { total: 4 },
        "Shade the pieces one at a time.",
        "{n} of {t} pieces",
    ),
    (
        "fractions",
        Handle::Slices { total: 6 },
        "Shade some. The bottom number never moves.",
        "{n}/{t} shaded",
    ),
    (
        "number-track",
        Handle::Slide { from: 0, to: 10 },
        "Slide it along. Every number has its own place.",
        "{n}",
    ),
    (
        "counting-on",
        Handle::Slide { from: 0, to: 12 },
        "Move it one step at a time, and count as you go.",
        "{n}",
    ),
    // One more and one less, which is what a single step of the marker IS: nudge
    // it right and the number goes up by one, left and down by one. The lesson a
    // four-year-old found broken on 2026-12-17 was exactly this one, and a handle
    // that lets him DO the step before being asked about it is the play standing
    // in for an idea he cannot read.
    (
        "one-more-one-less",
        Handle::Slide { from: 0, to: 10 },
        "Nudge it one step. One way is one more, the other is one less.",
        "{n}",
    ),
    // Hops along the line: the marker lands on each number in turn, which is the
    // whole picture the lesson is built on. Slide is the right handle because a
    // hop is a move to the next place, not a thing you fill.
    (
        "hops",
        Handle::Slide { from: 0, to: 12 },
        "Hop it along the line, and count where you land.",
        "{n}",
    ),
    // Teens, in a two-row frame of ten: fill the top ten and the teens begin,
    // each one a full ten and some more. `pair: false`, so it fills the top row
    // first -- a teen reads as one whole row plus a few, which is the place-value
    // idea the name "thir-teen" is hiding.
    (
        "teen-numbers",
        Handle::Frame { rows: 2, cols: 10, by: 1, pair: false },
        "Fill past ten. A teen is a full ten and some more.",
        "{n}",
    ),
    // Zero is "all gone": a frame emptied right down to none. Reaching the empty
    // frame and finding it still has a number under it -- 0 -- is the whole
    // lesson, and it is the one thing a picture that never empties cannot show.
    (
        "zero",
        Handle::Frame { rows: 2, cols: 5, by: 1, pair: false },
        "Take them out one at a time, right down to none.",
        "{n}",
    ),
    // Below zero: the marker slides LEFT, past zero, where the line carries on.
    // The lesson's whole claim is "zero is not the end of the line", and a
    // handle that walks across zero into the minus numbers is that claim made
    // movable -- and opens already a step to the left, so the first thing seen
    // is the half of the line the lesson exists to reveal.
    (
        "below-zero",
        Handle::Slide { from: -5, to: 5 },
        "Slide it left, past zero. Left is lower, right is higher.",
        "{n}",
    ),
    // Counting down, as a marker walked back along the line. `count-back` was the
    // one of the number-line family left without a handle, and it is the one that
    // most wants one: counting backwards is the hard direction -- the up-song is
    // learned first and the down-song hardly at all -- so a handle that lets a
    // child DRIVE the step down, watching the number drop as the marker hops
    // left, is the idea made movable before it is ever asked about. The same
    // `Slide` as `hops` and `counting-on`, with the other direction said over it.
    (
        "count-back",
        Handle::Slide { from: 0, to: 12 },
        "Hop it back to the left, and count down as it drops.",
        "{n}",
    ),
    // The grown-up track, because he said BOTH. A play is not a children's
    // feature: an adult reading about percentages has exactly the same
    // problem, which is that a paragraph defining one per cent is not the
    // same as watching a hundred squares fill.
    (
        "percentage",
        Handle::Frame { rows: 10, cols: 10, by: 5, pair: false },
        "A hundred squares, so each one is one per cent. Fill some.",
        "{n} of {t}, which is {n}%",
    ),
    (
        "half-benchmark",
        Handle::Slices { total: 8 },
        "Shade it, and each time ask: is that more than half?",
        "{n} of {t}",
    ),
    (
        "tens-and-ones",
        Handle::Frame { rows: 10, cols: 10, by: 1, pair: false },
        "Add one at a time. Watch what happens at every tenth.",
        "{n}",
    ),
    (
        "count-in-twos",
        Handle::Frame { rows: 2, cols: 6, by: 2, pair: true },
        "Fill a whole column each time, and watch the number.",
        "{n}",
    ),
    // The rest of the skip-count family, each the same move as twos with a
    // bigger group. The group has to be a whole ROW here, not a column: the
    // renderer only fills column-first for a two-row frame with `pair` on (that
    // is what makes a pair a pair), and fills row by row otherwise -- so the
    // clean "fill one group per press" gesture needs the group laid along a row.
    // Each range is the one the lesson's own idea chants: three-six-nine-twelve,
    // five-ten-fifteen-twenty, ten-twenty-thirty-forty. A child can touch the
    // sequence before being asked to read it off a static block of dots.
    (
        "count-in-threes",
        Handle::Frame { rows: 4, cols: 3, by: 3, pair: false },
        "Fill a whole row of three each time: three, six, nine.",
        "{n}",
    ),
    (
        "count-in-fives",
        Handle::Frame { rows: 4, cols: 5, by: 5, pair: false },
        "Fill a whole hand of five each time: five, ten, fifteen.",
        "{n}",
    ),
    // Tens reaches a big number in four presses, which is the whole point of it
    // -- a few steps go a long way -- so the frame is ten wide and each press is
    // a complete ten.
    (
        "count-in-tens",
        Handle::Frame { rows: 4, cols: 10, by: 10, pair: false },
        "Fill a whole ten each time, and watch the number fly up.",
        "{n}",
    ),
    // Odd and even, as a thing the hand makes happen. A two-row `pair` frame
    // filled ONE at a time (not two, as `count-in-twos` does) means each new dot
    // either starts a fresh column standing alone or completes the pair above
    // it -- so stepping the handle makes the leftover appear and vanish, odd,
    // even, odd, even. That alternation IS the lesson `partners` asks about, and
    // here a child can drive it before being asked to read it off a still
    // picture.
    (
        "partners",
        Handle::Frame { rows: 2, cols: 6, by: 1, pair: true },
        "Add one at a time. Is anybody left standing alone?",
        "{n}",
    ),
];

/// The play for a lesson, if it has one.
pub fn play_for(slug: &str) -> Option<Play> {
    let (_, handle, says, template) = PLAYS.iter().find(|(s, ..)| *s == slug)?;
    let steps: Vec<Step> = positions(*handle)
        .into_iter()
        .map(|n| Step {
            n,
            visual: draw(*handle, n),
            caption: fill(template, n, total(*handle)),
        })
        .collect();
    // Opens one in, not at nothing. The first thing a hand does should be a
    // CHANGE -- a frame that starts empty and a frame that starts with one in
    // it teach differently, because only the second makes "take it away" a
    // move you can try first.
    let start = if steps.len() > 2 { 1 } else { 0 };
    Some(Play { says: (*says).into(), start, steps })
}

/// Every lesson that has a play, for the tests and for the page's own index.
pub fn with_a_play() -> Vec<&'static str> {
    PLAYS.iter().map(|(s, ..)| *s).collect()
}

fn total(h: Handle) -> i64 {
    match h {
        Handle::Frame { rows, cols, .. } => (rows * cols) as i64,
        Handle::Slices { total } => total as i64,
        Handle::Slide { from, to } => to - from,
    }
}

fn positions(h: Handle) -> Vec<i64> {
    match h {
        Handle::Frame { by, .. } => (0..=total(h)).step_by(by.max(1) as usize).collect(),
        Handle::Slices { .. } => (0..=total(h)).collect(),
        Handle::Slide { from, to } => (from..=to).collect(),
    }
}

fn draw(h: Handle, n: i64) -> Visual {
    match h {
        Handle::Frame { rows, cols, pair, .. } => Visual::Dots {
            rows,
            cols,
            lit: n.max(0) as u32,
            pair,
            struck: 0,
        },
        Handle::Slices { total } => Visual::Pie { total, shaded: n.max(0) as u32 },
        Handle::Slide { from, to } => Visual::Line {
            from: (from - 1) as f64,
            to: (to + 1) as f64,
            step: 1.0,
            marks: vec![Mark { at: n as f64, label: n.to_string(), tone: Tone::Subject }],
        },
    }
}

fn fill(template: &str, n: i64, t: i64) -> String {
    template
        .replace("{n}", &n.to_string())
        .replace("{t}", &t.to_string())
        .replace("{r}", &(t - n).to_string())
}

/// What every play must satisfy, checked in the tests the same way
/// `well_formed` checks a lesson.
pub fn well_handled(slug: &str, p: &Play) -> Result<(), String> {
    if p.says.trim().is_empty() {
        return Err(format!("{slug}: a play with nothing said over it"));
    }
    if p.steps.len() < 2 {
        return Err(format!("{slug}: a handle that cannot move is not a handle"));
    }
    if p.start >= p.steps.len() {
        return Err(format!("{slug}: opens on a setting it does not have"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for (i, s) in p.steps.iter().enumerate() {
        if let Err(e) = s.visual.well_drawn() {
            return Err(format!("{slug} setting {i}: {e}"));
        }
        if s.caption.trim().is_empty() {
            return Err(format!("{slug} setting {i}: nothing said"));
        }
        // Moving the handle has to change what is SAID, not only what is
        // drawn. A template with no `{n}` in it reads the same at every
        // setting, which turns the handle into something that wobbles rather
        // than something that teaches -- and nothing else here would notice,
        // because the picture really does change.
        if seen.contains(&s.caption.as_str()) {
            return Err(format!(
                "{slug} setting {i}: says \"{}\" and so does another setting -- \
                 moving the handle must change what is said",
                s.caption
            ));
        }
        seen.push(&s.caption);
    }
    Ok(())
}

impl Play {
    pub fn json(&self, out: &mut String) {
        out.push('{');
        crate::field_str("says", &self.says, out);
        out.push_str(&format!(",\"start\":{},\"steps\":[", self.start));
        for (i, s) in self.steps.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("{{\"n\":{},\"visual\":", s.n));
            s.visual.json(out);
            out.push(',');
            crate::field_str("caption", &s.caption, out);
            out.push('}');
        }
        out.push_str("]}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row in the table makes a play, and every play holds.
    #[test]
    fn every_play_in_the_table_is_well_handled() {
        for slug in with_a_play() {
            let p = play_for(slug).unwrap_or_else(|| panic!("{slug} is in the table but makes no play"));
            if let Err(e) = well_handled(slug, &p) {
                panic!("{e}");
            }
        }
    }

    /// And every lesson named really exists, or the table is a list of
    /// promises to nobody.
    #[test]
    fn every_play_names_a_lesson_that_exists() {
        for slug in with_a_play() {
            assert!(
                crate::ladder::rung_of(slug).is_some(),
                "{slug} has a play but is not a lesson"
            );
        }
    }

    /// A caption that says the same thing at two settings is refused. This is
    /// the rule that stops a handle being decoration.
    #[test]
    fn a_handle_that_says_the_same_thing_everywhere_is_refused() {
        let steps: Vec<Step> = (0..3)
            .map(|n| Step {
                n,
                visual: Visual::Pie { total: 3, shaded: n as u32 },
                caption: "some of it".into(),
            })
            .collect();
        let p = Play { says: "Try it.".into(), start: 0, steps };
        let e = well_handled("probe", &p).unwrap_err();
        assert!(e.contains("must change what is said"), "{e}");
    }

    /// A ten-frame handle really walks nought to ten and draws what it says.
    #[test]
    fn a_frame_handle_fills_one_place_at_a_time() {
        let p = play_for("how-many").unwrap();
        assert_eq!(p.steps.len(), 11);
        assert_eq!(p.steps[0].n, 0);
        assert_eq!(p.steps[10].n, 10);
        for s in &p.steps {
            assert_eq!(s.visual.things(), Some(10), "the frame changed size mid-handle");
            match s.visual {
                Visual::Dots { lit, .. } => assert_eq!(lit as i64, s.n),
                _ => panic!("a frame handle drew something that is not a frame"),
            }
        }
    }
}
