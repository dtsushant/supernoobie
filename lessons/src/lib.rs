//! # lessons — a day's mathematics, for a kid and for a grown-up
//!
//! Open the page and there are two lessons: one aimed at a child and one aimed
//! at somebody who already knows the arithmetic and wants the idea underneath
//! it. Both change every day. Neither is stored anywhere.
//!
//! ```text
//!     a date  ->  two lessons  ->  JSON  ->  a page you can tap
//! ```
//!
//! ## What a lesson is, and what it is not
//!
//! It is **not** a quiz with a mark at the end. The shape is:
//!
//! ```text
//!     hook       one sentence saying why this is worth a minute
//!     idea       the teaching. short, and before any question is asked
//!     rounds     the game. each round has a WHY, shown however you answered
//!     takeaway   the one sentence to leave with
//! ```
//!
//! The `why` is the part that matters and the part a quiz leaves out. Being
//! told "wrong, 3 of 5" teaches nothing; being told *why seven and three are a
//! pair* teaches the thing the question was about. So every round carries its
//! own explanation and the page always shows it — on a right answer too,
//! because a lucky guess is exactly the moment somebody needs the reason.
//!
//! ## Why the drawing is a description and not a picture
//!
//! A [`Visual`] says `Dots { rows: 3, cols: 4 }`, not a PNG and not an SVG.
//! The same split as everywhere else in this workspace: **Rust says what the
//! figure is, the browser says what it looks like.** Which means the figure
//! scales, reflows on a phone, animates if it wants to, and costs a few dozen
//! bytes over the wire.
//!
//! ## No randomness, anywhere
//!
//! See [`day`]. Everything comes from the date, so the whole site is a pure
//! function and two people comparing notes are comparing the same lesson.

pub mod build;
pub mod day;
pub mod grown;
pub mod kid;
/// What each lesson assumes you already know, and the ladder derived from it.
/// See `THE-LADDER.md`.
pub mod ladder;
/// A mission: ten steps with state carried between them, done on the floor
/// with a paper rocket. Not a lesson -- see the module note.
pub mod mission;
pub mod play;
pub mod run;

pub use day::{civil, day_index, iso, parse_iso, Seed};

/// Who a lesson is for.
///
/// Two tracks, and deliberately not a difficulty slider. "Kid" and "grown-up"
/// are not the same mathematics made easier and harder — they are different
/// questions. A child is learning *that ten is a team*; an adult who already
/// knows that is learning *why the determinant is an area*.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Kid,
    Grown,
}

impl Track {
    pub fn key(self) -> &'static str {
        match self {
            Track::Kid => "kid",
            Track::Grown => "grown",
        }
    }

    pub fn from_key(s: &str) -> Option<Track> {
        match s {
            "kid" => Some(Track::Kid),
            "grown" | "adult" => Some(Track::Grown),
            _ => None,
        }
    }
}

/// A figure, described rather than drawn.
///
/// Six kinds, and that is on purpose: every lesson in both tracks is served by
/// one of these, so the browser has six renderers to keep correct rather than
/// one per lesson. Adding a seventh is a real decision, not a reflex.
#[derive(Clone, Debug)]
pub enum Visual {
    /// A grid of dots. The array model for multiplication, a ten-frame, a
    /// pairing-up for odd and even — all the same figure with different
    /// numbers.
    ///
    /// `lit` dots are coloured in and the rest are outlines, so "three of ten"
    /// and "a full three by four" are the same shape said two ways.
    /// `struck` is how many of the trailing UNLIT dots are drawn crossed out
    /// rather than dashed. A dashed circle at the end of a row reads as one
    /// ARRIVING; a crossed-out one reads as one GONE. Without the
    /// distinction "one more than 5" and "one less than 6" are the same
    /// picture -- six circles with five filled -- asked for two different
    /// answers, which is what a four-year-old hit on 2026-12-17.
    Dots { rows: u32, cols: u32, lit: u32, pair: bool, struck: u32 },
    /// Labelled bars. Comparing two amounts, a natural-frequency breakdown, a
    /// fraction as a length.
    Bars { bars: Vec<Bar> },
    /// A number line with ticks, and markers on some of them.
    Line { from: f64, to: f64, step: f64, marks: Vec<Mark> },
    /// A circle cut into `total` slices with `shaded` filled.
    Pie { total: u32, shaded: u32 },
    /// Squared paper with arrows and points on it. The complex plane, a pair
    /// of vectors, an eigenvector, the parallelogram of a determinant.
    Plane { span: f64, arrows: Vec<Arrow>, dots: Vec<Dot>, fill: Vec<Dot> },
    /// A sampled curve, with straight segments laid over it.
    Graph { pts: Vec<(f64, f64)>, segs: Vec<Seg>, dots: Vec<Dot>, xlabel: String, ylabel: String },
    /// A shape with corners, given as its corners in order.
    ///
    /// The seventh kind, added 2026-12-28. The six before it could draw
    /// quantity, position and change, and not one of them could draw a SHAPE.
    /// That showed: `perimeter` drew a solid block of dots and then asked how
    /// far it is round the EDGE — a figure showing the inside while the
    /// question is about the outline, which is the exact confusion the lesson
    /// then spends a round undoing.
    ///
    /// Corners rather than width and height on purpose. A rectangle's
    /// perimeter has a formula and hides the idea; an L-shaped room has no
    /// formula and you have to actually walk it, which is the lesson. The
    /// renderer draws the edges one at a time, in order, so the figure walks
    /// it too.
    Shape {
        /// The corners in order. The last joins back to the first, so a
        /// triangle is three points and not four.
        pts: Vec<(f64, f64)>,
        /// A label per edge, edge `i` running from `pts[i]` to the next.
        /// Either empty, or exactly as long as `pts`.
        sides: Vec<String>,
        /// Lines drawn across the shape: a fold for symmetry, a cut that
        /// splits it into two pieces whose areas add back up.
        folds: Vec<Seg>,
        /// Unit squares behind it, so area is something you can count rather
        /// than something you are told.
        grid: bool,
        /// What the shape itself means.
        tone: Tone,
    },
    /// A graduated vessel: a container with marks up its side and a level in
    /// it. A measuring jug, a kitchen scale, a thermometer.
    ///
    /// The eighth kind, added 2026-12-28, and the one the recipe needs. Every
    /// figure before it draws an amount as a COUNT (dots, slices, corners) or
    /// as a DISTANCE (a bar, a line, a curve). A vessel draws it as a LEVEL,
    /// which is how every quantity a child meets outside a maths book is
    /// actually read: milk in a jug, flour on a scale, the weather on a
    /// thermometer. Those are not three subjects, they are one gesture
    /// — find the mark, read across — and one renderer serves all of
    /// them, which is the test that this is a kind and not a picture.
    ///
    /// Deliberately NOT a bar rotated ninety degrees. A bar is measured from a
    /// baseline against other bars; a vessel is read against ITS OWN marks,
    /// and the marks are the lesson. That is also why it carries `unit`: this
    /// is the first figure on the site where a number means nothing without
    /// one. Thirty is not an amount of flour; thirty grams is.
    Vessel {
        /// The graduation at the bottom. Usually 0, but a thermometer starts
        /// below it.
        from: f64,
        /// The graduation at the top: how much the vessel HOLDS, which is a
        /// fact about the vessel and not about the question.
        to: f64,
        /// The spacing of the graduations.
        step: f64,
        /// How full it is drawn, or `None` for an empty vessel waiting to be
        /// filled.
        fill: Option<f64>,
        /// `ml`, `g`, `cm`. Written beside the marks.
        unit: String,
        /// What the contents mean.
        tone: Tone,
    },
}

impl Visual {
    /// How many separate things this figure puts on the screen to be counted,
    /// for the figures where that question has an answer.
    ///
    /// The clamps match `figure.js` exactly, and that is the whole point: a
    /// counting round promises that the number asked for is the number drawn,
    /// so this must count what the renderer will actually draw rather than what
    /// the description asked for. A figure of fourteen hundred dots is drawn as
    /// twelve by fourteen, and a round built on it must say 168.
    ///
    /// `None` for the figures where counting is not the question -- a number
    /// line has ticks but they are positions, not objects, and a graph has
    /// samples, which are neither.
    pub fn things(&self) -> Option<u32> {
        match self {
            Visual::Dots { rows, cols, .. } => {
                Some((*rows).clamp(1, 12) * (*cols).clamp(1, 14))
            }
            Visual::Pie { total, .. } => Some((*total).clamp(1, 24)),
            // A shape's corners ARE countable, and "how many corners?" is a
            // real question — but the counting round is built on dots
            // today and says so in `well_formed`. Left `None` deliberately
            // rather than by oversight: widening the counting round to shapes
            // is a change to the round, not to this table.
            _ => None,
        }
    }

    /// The positions this figure actually draws a tick at.
    ///
    /// A mirror of the thinning in `drawLine`, and a mirror on purpose: the
    /// number line does not draw every tick it is given. A step of 1 over a
    /// range of 300 would be a grey smear, so past about two dozen it keeps
    /// every second, every third, every tenth. That is right for reading and
    /// ruinous for TOUCHING, because a placing round whose target was thinned
    /// away is a question with no way to answer it — and it would not
    /// throw, log, or look wrong. It would just be impossible.
    ///
    /// Same contract as `things()`: count what the renderer will actually
    /// draw, never what the description asked for.
    pub fn ticks(&self) -> Option<Vec<f64>> {
        // Two kinds are graduated, and they share every line of this. The
        // vessel was added on 2026-12-28 as a match arm here rather than as a
        // second function, because the ONE thing this method exists to do is
        // agree with the renderer's thinning -- and two copies of a thinning
        // rule is exactly the drift `drawLine` already taught us about. One
        // body, two ways in.
        let (from, to, step) = match self {
            Visual::Line { from, to, step, .. } => (from, to, step),
            Visual::Vessel { from, to, step, .. } => (from, to, step),
            _ => return None,
        };
        let step = if *step == 0.0 { 1.0 } else { *step };
        let span = to - from;
        if !span.is_finite() || !step.is_finite() || span <= 0.0 {
            return None;
        }
        let count = (span / step).round();
        if !(1.0..=100_000.0).contains(&count) {
            return None;
        }
        let count = count as i64;
        let every = (count as f64 / 24.0).ceil().max(1.0) as i64;
        let mut out = Vec::new();
        let mut k = 0;
        while k <= count {
            out.push(from + k as f64 * step);
            k += every;
        }
        Some(out)
    }

    /// The positions of the gaps in this figure -- the marks the renderer
    /// draws as a bare `?`, which a fill round asks to be filled in.
    ///
    /// A gap is a `Line` mark whose label is exactly `?`. That is the one the
    /// renderer already draws for "the missing number" and it carries the
    /// answer with it: the number that belongs in the gap is the number that
    /// lives at the gap's place on the line, so the fill round reads its answer
    /// off the figure rather than taking it on trust. Any other figure has no
    /// gaps today and returns an empty list, which is what makes `well_formed`
    /// refuse a fill round built on one -- there would be nowhere for the tile
    /// to go.
    pub fn gaps(&self) -> Vec<f64> {
        let Visual::Line { marks, .. } = self else {
            return Vec::new();
        };
        marks.iter().filter(|m| m.label == "?").map(|m| m.at).collect()
    }

    /// Whether this figure describes something that can actually be drawn.
    ///
    /// The other six kinds are proved by `scripts/check-figures.mjs`, which
    /// drives the real renderers over every lesson for ninety days and catches
    /// anything that lands off the canvas or as a NaN. That net cannot catch a
    /// bad SHAPE, because a bad shape draws perfectly: a polygon whose edges
    /// cross renders without complaint and simply is not the shape the lesson
    /// says it is. A four-sided figure crossed in the middle has no inside, so
    /// its area is a lie and its perimeter is a different walk from the one
    /// the words describe.
    ///
    /// So this is a property of the DESCRIPTION, checkable here, before a
    /// browser is involved at all. Same rule as the construction round: the
    /// guarantee comes before the toy.
    pub fn well_drawn(&self) -> Result<(), String> {
        // A vessel nobody can read is as silent as a NaN: it draws, it looks
        // like a jug, and the thing it is supposed to measure cannot be found
        // on it.
        if let Visual::Vessel { from, to, step, fill, unit, .. } = self {
            if !from.is_finite() || !to.is_finite() || !step.is_finite() {
                return Err("a vessel's marks are not numbers".into());
            }
            if to <= from {
                return Err(format!("a vessel that holds from {from} up to {to} holds nothing"));
            }
            if *step <= 0.0 {
                return Err("a vessel needs a spacing between its marks".into());
            }
            if unit.trim().is_empty() {
                // The one figure where a bare number is meaningless. Thirty is
                // not an amount of flour.
                return Err("a vessel without a unit measures nothing".into());
            }
            if let Some(f) = fill {
                if !f.is_finite() || f < from || f > to {
                    return Err(format!("filled to {f}, which is not between {from} and {to}"));
                }
            }
            // Drawn marks, not asked-for ones -- the same contract `ticks()`
            // and `things()` hold. A jug of 0..1000 by 1 draws every fortieth
            // mark, and a lesson that believes it drew a thousand is a lesson
            // about to ask for one that is not there.
            match self.ticks() {
                Some(t) if t.len() >= 2 => {}
                _ => return Err("a vessel needs at least two marks to read between".into()),
            }
            return Ok(());
        }
        let Visual::Shape { pts, sides, folds, .. } = self else {
            return Ok(());
        };
        if pts.len() < 3 {
            return Err(format!("a shape needs three corners, got {}", pts.len()));
        }
        if pts.len() > 12 {
            return Err(format!("{} corners is more than the renderer draws", pts.len()));
        }
        if !sides.is_empty() && sides.len() != pts.len() {
            return Err(format!(
                "{} corners but {} side labels: label every edge or none",
                pts.len(),
                sides.len()
            ));
        }
        for (i, p) in pts.iter().enumerate() {
            if !p.0.is_finite() || !p.1.is_finite() {
                return Err(format!("corner {i} is not a number"));
            }
            if p.0.abs() > 100.0 || p.1.abs() > 100.0 {
                return Err(format!("corner {i} is off anybody's paper"));
            }
        }
        for f in folds {
            if !f.from.0.is_finite() || !f.from.1.is_finite() || !f.to.0.is_finite() || !f.to.1.is_finite() {
                return Err("a fold line is not a number".into());
            }
        }
        let n = pts.len();
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            if (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9 {
                return Err(format!("corners {i} and {} are the same point", (i + 1) % n));
            }
        }
        // No two edges that are not neighbours may cross. O(n^2) over at most
        // twelve corners, which is nothing, and it is the check the whole
        // method exists for.
        //
        // **Before the area check, and that ordering is load-bearing.** The
        // first draft had it after, and the test that was supposed to prove it
        // works instead proved the ordering wrong: a bowtie — the four
        // corners of a rectangle with two of them swapped, the single easiest
        // typo to make here — encloses equal area clockwise and
        // anticlockwise, so its signed area is exactly zero. It was being
        // turned away as a shape with no inside, which is true in a useless way
        // and says nothing about what is actually wrong with it.
        for i in 0..n {
            for j in (i + 1)..n {
                let neighbours = j == i + 1 || (i == 0 && j == n - 1);
                if neighbours {
                    continue;
                }
                if crosses(pts[i], pts[(i + 1) % n], pts[j], pts[(j + 1) % n]) {
                    return Err(format!("edges {i} and {j} cross, so this is not one shape"));
                }
            }
        }
        // Twice the signed area. Zero, with nothing crossing, means every
        // corner is on one line: a stick drawn as though it had an inside.
        let mut twice = 0.0f64;
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            twice += a.0 * b.1 - b.0 * a.1;
        }
        if twice.abs() < 1e-9 {
            return Err("every corner is on the same line, so the shape has no inside".into());
        }
        Ok(())
    }
}

/// Whether segment `a`-`b` strictly crosses segment `c`-`d`.
///
/// Strict: two segments that merely touch at a shared endpoint do not count,
/// which is what lets neighbouring edges of a polygon meet at a corner. It
/// also means a pair of edges lying exactly on top of each other is not
/// reported — true, and left alone on purpose: every shape here is
/// authored in Rust a few corners at a time, and a check that tries to be
/// total would be harder to read than the shapes it guards.
fn crosses(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let side = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let (d1, d2) = (side(c, d, a), side(c, d, b));
    let (d3, d4) = (side(a, b, c), side(a, b, d));
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
}

#[derive(Clone, Debug)]
pub struct Bar {
    pub label: String,
    pub value: f64,
    pub tone: Tone,
}

#[derive(Clone, Debug)]
pub struct Mark {
    pub at: f64,
    pub label: String,
    pub tone: Tone,
}

#[derive(Clone, Debug)]
pub struct Arrow {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub label: String,
    pub tone: Tone,
}

#[derive(Clone, Debug)]
pub struct Dot {
    pub at: (f64, f64),
    pub label: String,
    pub tone: Tone,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub label: String,
    pub tone: Tone,
}

/// What a thing means, not what colour it is.
///
/// The page picks the colours. A figure that said `0x6FCF97` would have to be
/// rewritten to change the palette, and would be unreadable to anybody who
/// needs a high-contrast one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    /// The thing being talked about.
    Subject,
    /// Something it is being compared against.
    Other,
    /// The answer, or the part that makes it work.
    Key,
    /// Scaffolding — axes, guides, the parts you are meant to look past.
    Quiet,
}

impl Tone {
    pub fn key(self) -> &'static str {
        match self {
            Tone::Subject => "subject",
            Tone::Other => "other",
            Tone::Key => "key",
            Tone::Quiet => "quiet",
        }
    }
}

/// What a round asks you to DO.
///
/// Not how hard it is and not what it is about — what your hand does. A child
/// who has tapped one of four buttons eleven times has done one thing eleven
/// times however many different numbers were in them, and that is the thing
/// this enum exists to be able to say out loud.
///
/// It was added on 2026-12-30 in order to count, and the count was unpleasant:
/// across the whole kid shelf, **565 rounds of 663 were `Choose`**. Sixty-one
/// of seventy-seven kid lessons were nothing else. `Aim` and `Build` had never
/// once been handed to a child. The owner's complaint that it was "the same
/// question repeating" was not about the numbers being reused; it was about
/// this.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Ask {
    /// One of four buttons.
    Choose,
    /// Touch every thing once and say how many.
    Count,
    /// Put a finger on the number line where it goes.
    Place,
    /// Drop the piece that fits into the gap.
    Fill,
    /// Join each row to the one it belongs with.
    Match,
    /// Set an angle and watch where it lands.
    Aim,
    /// Wire a machine up until it makes what was asked for.
    Build,
}

impl Ask {
    pub fn key(self) -> &'static str {
        match self {
            Ask::Choose => "choose",
            Ask::Count => "count",
            Ask::Place => "place",
            Ask::Fill => "fill",
            Ask::Match => "match",
            Ask::Aim => "aim",
            Ask::Build => "build",
        }
    }

    pub fn from_key(s: &str) -> Option<Ask> {
        [Ask::Choose, Ask::Count, Ask::Place, Ask::Fill, Ask::Match, Ask::Aim, Ask::Build]
            .into_iter()
            .find(|a| a.key() == s)
    }

    /// Everything except four buttons.
    ///
    /// The distinction is the whole point of the enum. A touch round cannot be
    /// answered by elimination, by recognising the shape of the right answer,
    /// or by a lucky finger -- it has to be *done*. Four buttons can be, and a
    /// four-year-old works that out long before anybody tells him.
    pub fn touch(self) -> bool {
        self != Ask::Choose
    }

    /// What a child is being asked to do, in words a child would use.
    pub fn doing(self) -> &'static str {
        match self {
            Ask::Choose => "pick the right one",
            Ask::Count => "count them",
            Ask::Place => "find the place",
            Ask::Fill => "fill the gap",
            Ask::Match => "join them up",
            Ask::Aim => "take aim",
            Ask::Build => "build it",
        }
    }

    /// Every kind there is. Used to prove a run can reach all of them.
    pub fn all() -> [Ask; 7] {
        [Ask::Choose, Ask::Count, Ask::Place, Ask::Fill, Ask::Match, Ask::Aim, Ask::Build]
    }
}

/// One question, with the reason it has that answer.
///
/// A round is one of two shapes. Nearly all are **choice** rounds: a prompt,
/// some `choices`, one of them right. A few are **construction** rounds, where
/// `build` is `Some` and there is nothing to pick -- the learner wires a circuit
/// up and the page checks what they built against a target. The two are a sum
/// type in spirit, kept as one struct so the day/JSON machinery does not fork;
/// `build.is_some()` is the discriminant, and `well_formed` holds each shape to
/// its own rules. See `build.rs` and "A round you build" in `THE-LADDER.md`.
#[derive(Clone, Debug)]
pub struct Round {
    pub prompt: String,
    pub visual: Option<Visual>,
    pub choices: Vec<String>,
    /// Index into `choices`. Meaningless for a construction round, where it is
    /// left at 0 and nothing reads it.
    pub answer: usize,
    /// Shown after answering, right or wrong. This is the teaching.
    pub why: String,
    /// Present only on a construction round. When it is, this is not a question
    /// with buttons but a puzzle with a workbench: the parts offered, and the
    /// output wanted. The page builds a bench; `build.rs` guarantees the bench
    /// can reach the target.
    pub build: Option<build::Build>,
    /// Present only on a counting round: how many things are there to touch.
    ///
    /// Added 2026-12-27, on the owner watching a four-year-old lose interest in
    /// tapping one of four buttons. Counting is not a thing you can be asked
    /// with buttons. One-to-one correspondence -- every thing touched once, and
    /// the last number you say is how many there are -- is the foundation the
    /// whole shelf stands on, and multiple choice cannot test it, because the
    /// answer can be recognised without ever being counted.
    ///
    /// So on a counting round there is nothing to choose. The figure's own
    /// things are the buttons, and the round is answered by having counted
    /// them. `Visual::things` says how many a figure holds, and `well_formed`
    /// refuses to ship a round that asks for a number the picture does not
    /// contain -- the counting equivalent of an unsolvable puzzle.
    pub tally: Option<u32>,
    /// Present only on a placing round: where on the number line the answer
    /// goes.
    ///
    /// Added 2026-12-28. The counting round took "how many?" away from four
    /// buttons; this takes "where?" away from them, for the same reason. Asked
    /// which of 3, 7, 12, 18 goes here, you can often be right by elimination
    /// without locating anything at all. Asked to put a finger ON seven, you
    /// have to find it — and the number line, the one picture in the
    /// whole set where a number has a PLACE rather than an amount, is finally
    /// used as the thing it is.
    ///
    /// The guarantee is `ticks()`: the answer must sit on a tick the renderer
    /// really draws, not merely inside the range.
    pub place: Option<f64>,
    /// Present only on a fill round: the pieces offered, and which one belongs
    /// in the gap.
    ///
    /// Added 2026-12-28, the owner having watched his four-year-old and asked
    /// for the shapes the child actually reaches for -- *"match the following,
    /// fil in the missing part kind of thing"*. "Fill in the missing part" is
    /// first because the child already likes it and `number-track` already asks
    /// it with four buttons, so there is a direct before-and-after: the same
    /// "which number fell out of the row?" becomes a tile you touch and watch
    /// drop into the empty place on the line, rather than an abstract button.
    ///
    /// The gap lives in the FIGURE -- the one mark the renderer labels `?` --
    /// and the piece that fits is the number that lives at the gap's place on
    /// the line. Reading the answer off the figure (`Visual::gaps`) rather than
    /// taking it on trust is the same guarantee the counting and placing rounds
    /// hold: the question cannot ask for something the picture does not contain.
    pub fill: Option<Fill>,
    /// Present only on a matching round: the rows to pair up, and the order
    /// the labels are offered in.
    ///
    /// Added 2026-12-28, the second of the two shapes the owner named watching
    /// his four-year-old — *"he is very akin to match the following, fil
    /// in the missing part kind of thing"*.
    ///
    /// Matching is not a quiz dressed differently. Every other round on this
    /// page asks about ONE picture; this is the only shape that asks what
    /// tells two pictures APART, and that is a different and harder act. A
    /// child who can say "five" looking at a full top row can still fail to
    /// say which of four frames is the five — because answering needs
    /// the quantity read off each one and then held side by side. Reading a
    /// number off a picture is counting; deciding that THIS picture and not
    /// that one carries the number is the beginning of comparing, and
    /// comparing is where arithmetic starts.
    ///
    /// It also fails honestly, which the four-button round cannot. Elimination
    /// is not a cheat here, it IS the method: pairing the three you are sure
    /// of leaves the fourth, and the page ends with every row correctly joined
    /// whatever order they were found in. There is no version of this round
    /// that finishes wrong.
    pub pairs: Option<Match>,
    /// Which lesson this round was borrowed from, when it was borrowed.
    ///
    /// `None` on every round as written -- a lesson's own rounds are not from
    /// anywhere, they are from here. [`crate::run`] sets it, because a run
    /// gathers rounds from all over the shelf and a child who has just done one
    /// should be able to find where it lives.
    ///
    /// It is a field rather than a sentence glued onto `why` because the page
    /// prints `why` as plain text and READS IT ALOUD. The first version wrote
    /// "That one came from *Count the whole lot*." into it, which would have
    /// shown the asterisks on screen and had the voice say them.
    pub from: Option<String>,
    /// Present only on an aiming round: the gap to cross and how hard they are
    /// pushed off.
    ///
    /// Added 2026-12-29, when the site stopped being a worksheet. Every other
    /// gesture here still ends in a verdict -- you counted right, you placed
    /// it right, you matched them right. This one ends in a *landing*. The
    /// page says nothing about whether the angle was good; the gap says it.
    pub aim: Option<Aim>,
}

/// How hard gravity pulls, in metres a second a second.
pub const GRAVITY: f64 = 9.81;
/// The shallowest and steepest a finger is allowed to aim, in degrees. The
/// extremes are left out because nothing happens at 2 degrees and nothing
/// happens at 89 either, and a knob whose ends are both useless is a knob that
/// wastes most of its travel.
pub const AIM_LOW: f64 = 5.0;
pub const AIM_HIGH: f64 = 85.0;

/// An aiming round: a gap, a fixed push, and exactly one knob -- the angle.
///
/// This is the first round that is not answered at all. It is *done*. There
/// is no right choice to recognise and no number to produce; there is a gap,
/// and either you are across it or you are in it. The teaching happens on the
/// way: you try steep, you fall short, you try shallow, you fall short, and
/// somewhere in the middle you find that the answer is a band rather than a
/// point and that the middle of the band is 45 degrees.
///
/// **The push is fixed on purpose.** A round with two knobs teaches neither,
/// because a failure never says which of them was wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Aim {
    /// How far the gap reaches, in metres.
    pub gap: f64,
    /// How hard they are pushed off, in metres a second.
    pub speed: f64,
    /// How much one mid-air puff is worth, in metres a second. `0.0` means
    /// there is no fart on this round.
    ///
    /// It pushes **up**, because that is what a fart aimed downwards does, and
    /// because up is the direction that makes the round interesting: it buys
    /// hang time without touching how fast you are already going across.
    pub puff: f64,
}

impl Aim {
    /// How far a throw at this angle carries, from level ground with no air:
    /// `v^2 sin(2 theta) / g`.
    ///
    /// This is the **only** piece of physics in this crate, and it is written
    /// out here rather than borrowed because `lessons` has no dependencies and
    /// that is the point of it. The copy is made safe the way every other
    /// mirror here is made safe -- by checking it from the other end.
    /// `web` carries `the_lesson_agrees_with_the_engine`, which puts this
    /// against `physics::hop::Hop` across the whole range of angles.
    pub fn reach(&self, degrees: f64) -> f64 {
        let r = degrees * std::f64::consts::PI / 180.0;
        self.speed * self.speed * (2.0 * r).sin() / GRAVITY
    }

    /// The furthest this push can carry with no fart, which is at 45 degrees.
    pub fn furthest(&self) -> f64 {
        self.reach(45.0)
    }

    /// How far it carries if the puff is spent at the top of the arc.
    ///
    /// At the top you are not moving up or down, so a puff of `p` straight up
    /// becomes the whole of your new vertical speed -- and you are already
    /// `h = (v sin t)^2 / 2g` above the ground. You rise a little more and
    /// then fall **all the way down**, which is further than you rose, so the
    /// time it buys is
    ///
    /// ```text
    ///     ( p + sqrt( p^2 + v^2 sin^2 t ) ) / g
    /// ```
    ///
    /// rather than the `2p/g` you would get if the ground were at the height
    /// you puffed from. Across the page nothing has happened at all -- you are
    /// still going `v cos t` and always were -- so the whole throw is that
    /// unchanged speed times the total time:
    ///
    /// ```text
    ///     v cos t  *  ( v sin t  +  p  +  sqrt( p^2 + v^2 sin^2 t ) )  /  g
    /// ```
    ///
    /// which collapses to `v^2 sin(2t) / g` when `p` is nought, as it must.
    ///
    /// That the two directions never interfere is the whole of the lesson this
    /// round opens, which is why the fart is in THIS lesson and not a funnier
    /// one. And the `2p/g` version above was what this function said until
    /// `the_puffed_formula_matches_a_fart_the_engine_actually_flies` put it
    /// against a throw the engine really flew, and it was out by 8% at a
    /// shallow angle. That test is the only reason this is right.
    pub fn reach_puffed(&self, degrees: f64) -> f64 {
        let t = degrees * std::f64::consts::PI / 180.0;
        let (up, across) = (self.speed * t.sin(), self.speed * t.cos());
        let p = self.puff;
        across * (up + p + (p * p + up * up).sqrt()) / GRAVITY
    }

    /// Whether this round gives you a fart at all.
    pub fn has_puff(&self) -> bool {
        self.puff > 0.0
    }

    /// The best angle when the puff is used, searched rather than solved.
    ///
    /// The turning point satisfies `v cos(2t) = p sin(t)`, which has a closed
    /// form nobody would thank you for. What matters is the consequence, and
    /// it is worth saying out loud: **with a puff the best angle is below 45**,
    /// because a flatter throw keeps more speed across the page for the extra
    /// hang time to spend. Finding that out is the entire round.
    pub fn best_puffed(&self) -> f64 {
        let mut best = (AIM_LOW, f64::NEG_INFINITY);
        let mut d = AIM_LOW;
        while d <= AIM_HIGH {
            let r = self.reach_puffed(d);
            if r > best.1 {
                best = (d, r);
            }
            d += 0.25;
        }
        best.0
    }

    /// Whether this angle gets across when the puff is spent well.
    pub fn clears_puffed(&self, degrees: f64) -> bool {
        self.reach_puffed(degrees) > self.gap
    }

    /// Whether this angle gets across.
    pub fn clears(&self, degrees: f64) -> bool {
        self.reach(degrees) > self.gap
    }

    /// The band of angles that get across, in degrees.
    ///
    /// `sin(2 theta) > gap g / v^2` is an interval, and it is symmetric about
    /// 45 -- which is the whole lesson, arrived at by playing rather than by
    /// being told. `None` when nothing clears it, which `well_formed` refuses
    /// to ship.
    pub fn window(&self) -> Option<(f64, f64)> {
        let want = self.gap * GRAVITY / (self.speed * self.speed);
        if !(want < 1.0) {
            return None;
        }
        let half = want.asin() * 180.0 / std::f64::consts::PI / 2.0;
        Some((half, 90.0 - half))
    }

    fn json(&self, out: &mut String) {
        out.push_str("{\"gap\":");
        num(self.gap, out);
        out.push_str(",\"speed\":");
        num(self.speed, out);
        out.push_str(",\"puff\":");
        num(self.puff, out);
        out.push_str(&format!(
            ",\"low\":{AIM_LOW},\"high\":{AIM_HIGH},\"g\":{GRAVITY}"
        ));
        out.push('}');
    }
}

/// A fill-in-the-missing-part round: tiles offered, and the one that belongs.
///
/// There is no `answer` index into choices, because a fill round has no
/// choices -- the tiles are its own thing, and the figure's gap is where they
/// go. `well_formed` holds it to two promises, which are the whole reason the
/// shape is distinct from a four-button question: the figure has exactly one
/// gap to fill, and exactly one offered tile fits it (the tiles are distinct,
/// so a "wrong" tile can never secretly be a second right answer).
#[derive(Clone, Debug)]
pub struct Fill {
    /// The tiles offered, as labels, in the order they are shown.
    pub pieces: Vec<String>,
    /// Which tile belongs in the gap.
    pub fits: usize,
}

/// One row of a matching round: a picture, and the label that belongs to it.
#[derive(Clone, Debug)]
pub struct Pair {
    /// The picture, drawn small. Any of the seven kinds.
    pub shows: Visual,
    /// What it is called. Shown in the other column, shuffled.
    pub label: String,
}

/// A match-the-following round: rows to pair up, and the order the labels come
/// in.
///
/// The pictures are shown in the order given and the LABELS are shuffled, so
/// `shown[k]` is the index of the row whose label sits in slot `k`. Shuffling
/// one column is enough to scramble the pairing and it keeps the pictures in
/// the order the author chose, which for a ladder of frames (three, five,
/// seven, nine) is worth keeping: the pictures read as a sequence and the
/// labels are the puzzle.
///
/// `well_formed` holds it to the promise that makes it a round shape rather
/// than four questions stacked up: THE PAIRING IS THE ONLY ONE THAT WORKS.
/// Two rows that could swap labels without anybody being able to tell would
/// mark a correct answer wrong, and that is the one failure a child cannot
/// argue with and cannot learn from.
#[derive(Clone, Debug)]
pub struct Match {
    /// The rows, in the order the pictures are shown.
    pub pairs: Vec<Pair>,
    /// `shown[k]` is the index into `pairs` of the label offered in slot `k`.
    pub shown: Vec<usize>,
}

impl Round {
    /// Build a round whose choices are numbers, shuffled, with the index of
    /// the right one worked out afterwards.
    ///
    /// Doing it by hand is how a lesson ends up always having its answer third,
    /// which a child spots in about four rounds and an adult in two.
    /// What this round asks you to do.
    ///
    /// The order of the checks matters and is the same order the page uses:
    /// a round carries at most one of these, and the first one present wins.
    /// If the two ever disagree the page and the server are describing
    /// different rounds, so `the_page_and_the_server_agree_on_what_a_round_is`
    /// holds them together.
    pub fn kind(&self) -> Ask {
        if self.build.is_some() {
            Ask::Build
        } else if self.tally.is_some() {
            Ask::Count
        } else if self.place.is_some() {
            Ask::Place
        } else if self.fill.is_some() {
            Ask::Fill
        } else if self.pairs.is_some() {
            Ask::Match
        } else if self.aim.is_some() {
            Ask::Aim
        } else {
            Ask::Choose
        }
    }

    pub fn numeric(
        seed: &mut Seed,
        prompt: impl Into<String>,
        visual: Option<Visual>,
        right: i64,
        wrong: &[i64],
        why: impl Into<String>,
    ) -> Round {
        // **Distractors are deduplicated here, not by the caller.**
        //
        // A wrong answer that happens to equal the right one -- or another
        // wrong one -- gives a round with two identical buttons, one of which
        // is marked wrong. It is a real bug and it was found by a test, and
        // the lesson from it is that sixteen call sites each choosing offsets
        // carefully is sixteen chances to get it wrong. `3*4 + 4` and
        // `3*4 + 3 + 1` are both 16, and nobody notices while writing them.
        //
        // So the collision is resolved once, where the choices are built.
        let mut all = vec![right];
        for &w in wrong {
            if !all.contains(&w) {
                all.push(w);
            }
        }
        // If every distractor collided there is nothing to choose between.
        // Walk outwards from the answer rather than serve a one-button round.
        let mut pad = right + 1;
        while all.len() < 3 {
            if !all.contains(&pad) {
                all.push(pad);
            }
            pad += 1;
        }
        let order = seed.order(all.len());
        let choices: Vec<String> = order.iter().map(|&i| all[i].to_string()).collect();
        let answer = order.iter().position(|&i| i == 0).unwrap_or(0);
        Round { prompt: prompt.into(), visual, choices, answer, why: why.into(), build: None, tally: None, place: None, fill: None, pairs: None, aim: None, from: None }
    }

    /// A construction round: a puzzle to WIRE UP rather than an answer to pick.
    ///
    /// There are no choices and no `answer` index -- the page gives the learner
    /// a bench of the parts in `build`, and "correct" means the circuit they
    /// assemble produces `build.target`. The `why` is shown once they solve it,
    /// the same teaching role it plays on a choice round. The one thing a
    /// construction round must never do is offer an impossible puzzle, which is
    /// why `build.rs` searches for a solution and `well_formed` refuses to ship
    /// a round whose `build` has none.
    pub fn construct(prompt: impl Into<String>, build: build::Build, why: impl Into<String>) -> Round {
        Round {
            prompt: prompt.into(),
            visual: None,
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: Some(build),
            tally: None,
            place: None,
            fill: None,
            pairs: None,
            aim: None,
            from: None,
        }
    }

    /// A counting round: a picture of things, and the asking to count them.
    ///
    /// There are no choices. The page makes the figure's own things tappable
    /// and keeps the running count; the round is done when all of them have
    /// been touched, once each. A wrong tap is not possible by construction,
    /// which is deliberate -- the skill being practised is the correspondence
    /// itself, and there is nothing to be wrong about until you have finished.
    pub fn count(
        prompt: impl Into<String>,
        visual: Visual,
        why: impl Into<String>,
    ) -> Round {
        // The figure decides how many, not the caller. A caller passing a
        // number of its own is how a round comes to ask for seven while showing
        // six, so the number is simply read off the picture.
        let want = visual.things().unwrap_or(0);
        Round {
            prompt: prompt.into(),
            visual: Some(visual),
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: None,
            tally: Some(want),
            place: None,
            fill: None,
            pairs: None,
            aim: None,
            from: None,
        }
    }

    /// A round answered by putting a finger on the number line.
    ///
    /// No choices: the line IS the answer space. `well_formed` refuses a target
    /// the line draws no tick for, which is the placing equivalent of a puzzle
    /// with no solution.
    pub fn place(
        prompt: impl Into<String>,
        visual: Visual,
        at: f64,
        why: impl Into<String>,
    ) -> Round {
        Round {
            prompt: prompt.into(),
            visual: Some(visual),
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: None,
            tally: None,
            place: Some(at),
            fill: None,
            pairs: None,
            aim: None,
            from: None,
        }
    }

    /// A fill-in-the-missing-part round: a figure with a gap, and tiles to drop
    /// into it.
    ///
    /// The gap is the `?` mark already in `visual`, and the tile that belongs
    /// is read off the figure -- it is the number living at the gap's place on
    /// the line, so the caller cannot offer a set of tiles that disagrees with
    /// the picture. The pieces are shuffled from the date like a choice round's
    /// so the fitting tile is not always in the same spot; distractors are
    /// deduplicated here for the same reason `numeric` does it, because two
    /// tiles bearing the answer would be two tiles that fit.
    pub fn fill(
        seed: &mut Seed,
        prompt: impl Into<String>,
        visual: Visual,
        pieces: &[i64],
        why: impl Into<String>,
    ) -> Round {
        // The number that belongs in the gap, read off the figure. If the
        // figure has no single gap this is left for `well_formed` to refuse --
        // a NaN here cannot reach the page, and `fits` simply falls to 0 and is
        // then caught by the grounding check, so the constructor never panics.
        let want = visual.gaps().first().copied().unwrap_or(f64::NAN);
        let mut all: Vec<i64> = Vec::new();
        for &p in pieces {
            if !all.contains(&p) {
                all.push(p);
            }
        }
        let order = seed.order(all.len());
        let labels: Vec<String> = order.iter().map(|&i| all[i].to_string()).collect();
        let want_label = (want as i64).to_string();
        let fits = labels.iter().position(|l| *l == want_label).unwrap_or(0);
        Round {
            prompt: prompt.into(),
            visual: Some(visual),
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: None,
            tally: None,
            place: None,
            fill: Some(Fill { pieces: labels, fits }),
            pairs: None,
            aim: None,
            from: None,
        }
    }

    /// A match-the-following round: rows of picture-and-label, to be joined up.
    ///
    /// The pictures stay in the order given and the labels are shuffled from
    /// the date, so the pairing changes day to day while the pictures still
    /// read as whatever sequence the author laid out. Nothing here is checked
    /// against the figures, because a label is the author's word for a picture
    /// and no two kinds agree on what their number means — a pie's is
    /// its shaded part, a frame's is its lit dots. What IS checked, in
    /// `well_formed`, is that no two rows can swap.
    pub fn matching(
        seed: &mut Seed,
        prompt: impl Into<String>,
        rows: &[(Visual, &str)],
        why: impl Into<String>,
    ) -> Round {
        let pairs: Vec<Pair> = rows
            .iter()
            .map(|(v, l)| Pair { shows: v.clone(), label: (*l).to_string() })
            .collect();
        let shown = seed.order(pairs.len());
        Round {
            prompt: prompt.into(),
            visual: None,
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: None,
            tally: None,
            place: None,
            fill: None,
            pairs: Some(Match { pairs, shown }),
            aim: None,
            from: None,
        }
    }

    /// The same, for choices that are words rather than numbers.
    pub fn worded(
        seed: &mut Seed,
        prompt: impl Into<String>,
        visual: Option<Visual>,
        right: impl Into<String>,
        wrong: &[&str],
        why: impl Into<String>,
    ) -> Round {
        // Deduplicated for the same reason as `numeric` -- a worded choice can
        // collide too, e.g. "1/2" arriving twice from two different routes.
        let mut all = vec![right.into()];
        for w in wrong {
            let w = w.to_string();
            if !all.contains(&w) {
                all.push(w);
            }
        }
        let order = seed.order(all.len());
        let choices: Vec<String> = order.iter().map(|&i| all[i].clone()).collect();
        let answer = order.iter().position(|&i| i == 0).unwrap_or(0);
        Round { prompt: prompt.into(), visual, choices, answer, why: why.into(), build: None, tally: None, place: None, fill: None, pairs: None, aim: None, from: None }
    }
}

/// A day's teaching for one track.
#[derive(Clone, Debug)]
pub struct Lesson {
    /// Stable across days — the same lesson on a later date keeps its slug, so
    /// a link to "the one about eigenvectors" means something.
    pub slug: String,
    pub title: String,
    /// The one sentence that says why this is worth a minute.
    pub hook: String,
    /// Short paragraphs. Read before the first question, not after the last.
    pub idea: Vec<String>,
    pub rounds: Vec<Round>,
    pub takeaway: String,
}

/// What the page is given: a date, and the two lessons for it.
#[derive(Clone, Debug)]
pub struct Daily {
    pub day: i64,
    pub kid: Lesson,
    /// Which level the kid lesson was drawn at. The page keeps the reader's
    /// level in `localStorage` and asks for it; this says what it actually
    /// got, which is not the same thing when the level is out of range.
    pub kid_level: u8,
    pub grown: Lesson,
    /// One odd true thing, so there is something to say at breakfast that is
    /// not a question.
    pub curio: Curio,
    /// Every lesson each track can offer today, as a picture to tap. This is
    /// "explore by topic": the random day is the front door, but somebody who
    /// liked one idea — or a child who finished and wants more — can follow it
    /// now instead of waiting for the date to come round again. The kid menu is
    /// the level's lessons; the grown menu is the whole pool.
    pub kid_menu: Vec<Topic>,
    pub grown_menu: Vec<Topic>,
    /// The WHOLE kid shelf, every level, each entry carrying its level.
    ///
    /// `kid_menu` is one level's worth, which is right for the lesson page: a
    /// reader working at level 1 should not be offered level 3. The front door
    /// is a different question -- "what is there?" -- asked by a parent
    /// deciding, or a child browsing pictures, and there the honest answer is
    /// everything. The grown-up pool has no levels, so `grown_menu` already
    /// serves both pages and is not repeated here; the extra bytes are only
    /// the kid lessons the level filter dropped.
    pub kid_shelf: Vec<Topic>,
}

#[derive(Clone, Debug)]
pub struct Curio {
    pub text: String,
    pub because: String,
}

/// One entry in the "explore by topic" menu: a lesson you can choose on purpose
/// rather than wait for the date to bring round.
///
/// The `icon` is that lesson's first figure, for the day it is being shown. It
/// is what makes the kid menu a *picture* menu — a four-year-old who cannot read
/// "Hopping along the line" can still recognise the number line and tap it. The
/// picture is the lesson's own first round, so the menu promises exactly what
/// the lesson delivers and there is no second drawing to keep in step.
#[derive(Clone, Debug)]
pub struct Topic {
    pub slug: String,
    pub title: String,
    pub track: Track,
    pub icon: Option<Visual>,
    /// For a kid topic, the shelf level it sits at (1, 2 or 3); `0` for a
    /// grown-up one, which has no levels.
    ///
    /// It exists for the FRONT DOOR, which shows the whole kid shelf at once
    /// and has to group it -- "first numbers", "next steps", "going further" --
    /// because thirty-one unlabelled pictures is not a menu, it is a wall. The
    /// lesson page does not need it: there the menu is already one level's
    /// worth.
    pub level: u8,
}

/// Every strange fact the site knows. Picked by the day like everything else.
///
/// The rule for this list: it must be **true**, it must be **checkable**, and
/// the `because` must be the actual reason rather than a restatement. A fact
/// whose explanation is "because mathematics" does not go in.
const CURIOS: &[(&str, &str)] = &[
    (
        "Fold a piece of paper 42 times and it reaches the Moon.",
        "Each fold doubles the thickness, and doubling 42 times is 2^42 — about four \
         thousand billion. A sheet is a tenth of a millimetre, so that is 440,000 km. \
         Doubling beats intuition every time; this is just the clearest case.",
    ),
    (
        "In any group of 23 people, it is more likely than not that two share a birthday.",
        "You are not asking about YOUR birthday — you are asking about all 253 pairs \
         of people. Each pair misses with probability 364/365, and 0.99726^253 is 0.49. \
         The count of pairs grows as n², which is why the answer feels far too small.",
    ),
    (
        "You cannot comb a hairy ball flat without leaving a parting.",
        "Every continuous field of arrows on a sphere has a point where the arrow \
         vanishes. On a doughnut you can — the difference is a single whole number \
         belonging to the shape itself. It is also why there is always somewhere on \
         Earth with no wind.",
    ),
    (
        "Turn an object through a full circle and it is not quite back where it was.",
        "A quaternion q and −q describe the same rotation, so a 360° turn leaves the \
         quaternion at −1 and it takes 720° to come home. Hold a glass, rotate your \
         arm twice the same way, and the twist comes out. Try it — it genuinely works.",
    ),
    (
        "Add up 1 + 2 + 3 + ... + 100 in one second, aged nine.",
        "Gauss wrote the sum forwards and backwards under itself: every column is 101, \
         and there are 100 of them, so twice the answer is 10,100. Pairing from the \
         outside in is the whole trick, and it still works for any n: n(n+1)/2.",
    ),
    (
        "A 1% test error on a 1-in-1000 disease means a positive result is probably wrong.",
        "Out of 100,000 people, 100 have it and test positive; 99,900 do not, and 1% \
         of those — 999 people — test positive anyway. So 999 of the 1,099 positives \
         are false. Doctors get this wrong too, until the question is asked in counts \
         rather than percentages.",
    ),
    (
        "There are exactly as many even numbers as there are numbers.",
        "Pair each number n with 2n: nothing is left over on either side, so the two \
         sets are the same size. 'Half as many' is intuition from finite bags, and \
         infinity is where that intuition stops being a guide and starts being wrong.",
    ),
    (
        "A shuffled deck of cards has almost certainly never existed before.",
        "52! is about 8 × 10^67 — more orderings than there are atoms in the galaxy. \
         Every properly shuffled deck in history is, with overwhelming probability, \
         brand new. Factorials outrun everything.",
    ),
    (
        "Pi turns up in a problem with no circle in it at all.",
        "Drop a needle of length L on floorboards L apart; the chance it crosses a \
         line is 2/π. Buffon, 1777. The circle is hiding in the needle's angle — \
         every question about 'all directions equally' has a circle inside it.",
    ),
    (
        "Three gear wheels, and the middle one does not matter.",
        "A bigger chainring goes faster and pushes less hard, in exact proportion, so \
         speed × force does not depend on the chainring at all. A gear chooses how to \
         spend power; it cannot make any. That is conservation of energy, visible in \
         a bicycle.",
    ),
    (
        "A 70% chance of rain, every day, means a dry fortnight is nearly impossible.",
        "0.3 to the power of 14 is about two in ten million. Independent small chances \
         multiply, and multiplying numbers below one collapses them fast — the same \
         arithmetic that makes a 99% reliable part useless in a chain of 500.",
    ),
    (
        "Measure Britain's coast with a shorter ruler and it gets longer.",
        "Each smaller ruler fits into bays the last one stepped over, and the total \
         keeps climbing instead of settling. The coast has no length — it has a \
         dimension, about 1.25. Mandelbrot asked the question in 1967 and got a new \
         kind of geometry out of it.",
    ),
];

/// The day's lessons. The whole public interface, and it takes one number.
pub fn daily(day: i64) -> Daily {
    // Level 1 by default, and that is a decision rather than a placeholder: the
    // child this track exists for is four to six and cannot read, so the
    // easiest level is the RIGHT one until somebody has shown otherwise. A
    // reader who finds it trivial steps up within one lesson; a four-year-old
    // handed level 2 cannot step anywhere and simply stops opening it.
    daily_at(day, 1)
}

/// The same day, with the kid track pitched at a chosen level.
pub fn daily_at(day: i64, kid_level: u8) -> Daily {
    daily_at_attempt(day, kid_level, 0)
}

/// The same day, on a given *attempt* -- this is "practise more".
///
/// Attempt 0 is the day as it is served every morning, and is what `?day=`
/// replays for ever. A higher attempt keeps both the same two lessons and
/// re-rolls their numbers, so a child (or an adult) who finishes and wants to
/// keep going gets fresh questions on the same idea rather than a dead end or a
/// jump to another topic. The curio does not move with the attempt: it is one
/// true thing to say at breakfast, not practice material.
pub fn daily_at_attempt(day: i64, kid_level: u8, attempt: u32) -> Daily {
    Daily {
        day,
        kid: kid::lesson(day, kid_level, attempt),
        kid_level,
        grown: grown::lesson(day, attempt),
        curio: {
            // A salt per pool so the curio does not change on exactly the days
            // the lessons do -- three things turning over together reads as
            // one thing turning over.
            let (text, because) = CURIOS[day::slot(day, CURIOS.len(), 0xC0_FFEE)];
            Curio { text: text.into(), because: because.into() }
        },
        // The menu is the day's canonical lessons (attempt 0), not the attempt
        // in hand: a child practising attempt 3 of one topic still wants to see
        // every topic's own first picture, not a re-rolled one. The kid menu
        // follows the level so a non-reader is never offered a lesson built for
        // a reader.
        kid_menu: kid::menu(day, kid_level),
        grown_menu: grown::menu(day),
        kid_shelf: kid::shelf(day),
    }
}

// ---------------------------------------------------------------------------
// JSON, by hand
//
// Forty lines against a dependency that would sit under a crate whose whole
// claim is that it rests on arithmetic. `easel::wire` made the same call for
// the same reason, and the escaping is the only part with any risk in it, so
// that is the part with a test.
// ---------------------------------------------------------------------------

/// Quote and escape a string for JSON.
///
/// Control characters are the ones people forget: a raw newline inside a JSON
/// string is a parse error, not a long line, and an explanation written across
/// two lines is exactly where one appears.
pub fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A number, with no `NaN` and no `1e300` reaching the page.
///
/// `JSON.parse` rejects `NaN` and `Infinity` outright, so one bad division in
/// a figure would take the whole day's lesson down rather than one drawing.
pub(crate) fn num(v: f64, out: &mut String) {
    if !v.is_finite() {
        out.push('0');
        return;
    }
    let r = (v * 10_000.0).round() / 10_000.0;
    if r == r.trunc() && r.abs() < 1e15 {
        out.push_str(&format!("{}", r as i64));
    } else {
        out.push_str(&format!("{r}"));
    }
}

fn pair(p: (f64, f64), out: &mut String) {
    out.push('[');
    num(p.0, out);
    out.push(',');
    num(p.1, out);
    out.push(']');
}

fn field_str(name: &str, v: &str, out: &mut String) {
    quote(name, out);
    out.push(':');
    quote(v, out);
}

impl Visual {
    fn json(&self, out: &mut String) {
        out.push('{');
        match self {
            Visual::Dots { rows, cols, lit, pair, struck } => {
                field_str("kind", "dots", out);
                out.push_str(&format!(
                    ",\"rows\":{rows},\"cols\":{cols},\"lit\":{lit},\"pair\":{pair},\"struck\":{struck}"
                ));
            }
            Visual::Bars { bars } => {
                field_str("kind", "bars", out);
                out.push_str(",\"bars\":[");
                for (i, b) in bars.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push('{');
                    field_str("label", &b.label, out);
                    out.push_str(",\"value\":");
                    num(b.value, out);
                    out.push(',');
                    field_str("tone", b.tone.key(), out);
                    out.push('}');
                }
                out.push(']');
            }
            Visual::Line { from, to, step, marks } => {
                field_str("kind", "line", out);
                out.push_str(",\"from\":");
                num(*from, out);
                out.push_str(",\"to\":");
                num(*to, out);
                out.push_str(",\"step\":");
                num(*step, out);
                out.push_str(",\"marks\":[");
                for (i, m) in marks.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"at\":");
                    num(m.at, out);
                    out.push(',');
                    field_str("label", &m.label, out);
                    out.push(',');
                    field_str("tone", m.tone.key(), out);
                    out.push('}');
                }
                out.push(']');
            }
            Visual::Pie { total, shaded } => {
                field_str("kind", "pie", out);
                out.push_str(&format!(",\"total\":{total},\"shaded\":{shaded}"));
            }
            Visual::Plane { span, arrows, dots, fill } => {
                field_str("kind", "plane", out);
                out.push_str(",\"span\":");
                num(*span, out);
                out.push_str(",\"arrows\":[");
                for (i, a) in arrows.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"from\":");
                    pair(a.from, out);
                    out.push_str(",\"to\":");
                    pair(a.to, out);
                    out.push(',');
                    field_str("label", &a.label, out);
                    out.push(',');
                    field_str("tone", a.tone.key(), out);
                    out.push('}');
                }
                out.push_str("],\"dots\":[");
                for (i, d) in dots.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    dot_json(d, out);
                }
                out.push_str("],\"fill\":[");
                for (i, d) in fill.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    dot_json(d, out);
                }
                out.push(']');
            }
            Visual::Graph { pts, segs, dots, xlabel, ylabel } => {
                field_str("kind", "graph", out);
                out.push_str(",\"pts\":[");
                for (i, p) in pts.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pair(*p, out);
                }
                out.push_str("],\"segs\":[");
                for (i, s) in segs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"from\":");
                    pair(s.from, out);
                    out.push_str(",\"to\":");
                    pair(s.to, out);
                    out.push(',');
                    field_str("label", &s.label, out);
                    out.push(',');
                    field_str("tone", s.tone.key(), out);
                    out.push('}');
                }
                out.push_str("],\"dots\":[");
                for (i, d) in dots.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    dot_json(d, out);
                }
                out.push_str("],");
                field_str("xlabel", xlabel, out);
                out.push(',');
                field_str("ylabel", ylabel, out);
            }
            Visual::Shape { pts, sides, folds, grid, tone } => {
                field_str("kind", "shape", out);
                out.push_str(",\"pts\":[");
                for (i, p) in pts.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pair(*p, out);
                }
                out.push_str("],\"sides\":[");
                for (i, t) in sides.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    quote(t, out);
                }
                out.push_str("],\"folds\":[");
                for (i, f) in folds.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"from\":");
                    pair(f.from, out);
                    out.push_str(",\"to\":");
                    pair(f.to, out);
                    out.push(',');
                    field_str("label", &f.label, out);
                    out.push(',');
                    field_str("tone", f.tone.key(), out);
                    out.push('}');
                }
                out.push_str("],\"grid\":");
                out.push_str(if *grid { "true" } else { "false" });
                out.push(',');
                field_str("tone", tone.key(), out);
            }
            Visual::Vessel { from, to, step, fill, unit, tone } => {
                field_str("kind", "vessel", out);
                out.push_str(",\"from\":");
                num(*from, out);
                out.push_str(",\"to\":");
                num(*to, out);
                out.push_str(",\"step\":");
                num(*step, out);
                out.push_str(",\"fill\":");
                match fill {
                    Some(f) => num(*f, out),
                    None => out.push_str("null"),
                }
                out.push(',');
                field_str("unit", unit, out);
                out.push(',');
                field_str("tone", tone.key(), out);
            }
        }
        out.push('}');
    }
}

impl Fill {
    fn json(&self, out: &mut String) {
        out.push_str("{\"pieces\":[");
        for (i, p) in self.pieces.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            quote(p, out);
        }
        out.push_str(&format!("],\"fits\":{}}}", self.fits));
    }
}

impl Round {
    /// A round you cross rather than answer.
    pub fn aiming(prompt: impl Into<String>, aim: Aim, why: impl Into<String>) -> Round {
        Round {
            prompt: prompt.into(),
            visual: None,
            choices: Vec::new(),
            answer: 0,
            why: why.into(),
            build: None,
            tally: None,
            place: None,
            fill: None,
            pairs: None,
            aim: Some(aim),
            from: None,
        }
    }
}

impl Match {
    fn json(&self, out: &mut String) {
        out.push_str("{\"rows\":[");
        for (i, r) in self.pairs.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("{\"shows\":");
            r.shows.json(out);
            out.push(',');
            field_str("label", &r.label, out);
            out.push('}');
        }
        out.push_str("],\"shown\":[");
        for (i, k) in self.shown.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&k.to_string());
        }
        out.push_str("]}");
    }
}

fn dot_json(d: &Dot, out: &mut String) {
    out.push_str("{\"at\":");
    pair(d.at, out);
    out.push(',');
    field_str("label", &d.label, out);
    out.push(',');
    field_str("tone", d.tone.key(), out);
    out.push('}');
}

impl Lesson {
    fn json(&self, track: Track, out: &mut String) {
        out.push('{');
        field_str("track", track.key(), out);
        out.push(',');
        field_str("slug", &self.slug, out);
        out.push(',');
        field_str("title", &self.title, out);
        out.push(',');
        field_str("hook", &self.hook, out);
        out.push_str(",\"idea\":[");
        for (i, p) in self.idea.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            quote(p, out);
        }
        out.push_str("],\"rounds\":[");
        for (i, r) in self.rounds.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('{');
            field_str("prompt", &r.prompt, out);
            out.push_str(",\"visual\":");
            match &r.visual {
                Some(v) => v.json(out),
                None => out.push_str("null"),
            }
            out.push_str(",\"choices\":[");
            for (j, c) in r.choices.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                quote(c, out);
            }
            out.push_str(&format!("],\"answer\":{}", r.answer));
            out.push_str(",\"build\":");
            match &r.build {
                Some(b) => b.json(out),
                None => out.push_str("null"),
            }
            out.push_str(&match r.tally {
                Some(n) => format!(",\"tally\":{n}"),
                None => ",\"tally\":null".to_string(),
            });
            out.push_str(",\"place\":");
            match r.place {
                // Through `num`, like every other number that reaches the page:
                // a placing round whose target arrived as `NaN` would take the
                // whole day's lesson down, since `JSON.parse` refuses it.
                Some(at) => num(at, out),
                None => out.push_str("null"),
            }
            out.push_str(",\"fill\":");
            match &r.fill {
                Some(f) => f.json(out),
                None => out.push_str("null"),
            }
            out.push_str(",\"pairs\":");
            match &r.pairs {
                Some(m) => m.json(out),
                None => out.push_str("null"),
            }
            out.push_str(",\"aim\":");
            match &r.aim {
                Some(a) => a.json(out),
                None => out.push_str("null"),
            }
            out.push(',');
            field_str("why", &r.why, out);
            if let Some(from) = &r.from {
                // The comma belongs to the caller here -- `field_str` writes
                // only `"name":"value"`. Leaving it out emitted
                // `"why":"..."​"from":"..."` and took the whole page down with a
                // parse error, which is why `the_whole_day_is_json_that_parses`
                // now exists.
                out.push(',');
                field_str("from", from, out);
            }
            out.push('}');
        }
        out.push_str("],");
        field_str("takeaway", &self.takeaway, out);
        // The play, derived from the slug rather than stored on the lesson.
        // One table in `play.rs` holds every one of them, for the same reason
        // the ladder keeps its prerequisites in one table: a field on `Lesson`
        // would have to be written into a hundred and twenty-six struct
        // literals, and a hundred and twenty-six places to forget something is
        // not a design.
        out.push_str(",\"play\":");
        match crate::play::play_for(&self.slug) {
            Some(pl) => pl.json(out),
            None => out.push_str("null"),
        }
        out.push('}');
    }
}

impl Topic {
    fn json(&self, out: &mut String) {
        out.push('{');
        field_str("track", self.track.key(), out);
        out.push(',');
        field_str("slug", &self.slug, out);
        out.push(',');
        field_str("title", &self.title, out);
        out.push_str(&format!(",\"level\":{}", self.level));
        out.push_str(",\"icon\":");
        match &self.icon {
            Some(v) => v.json(out),
            None => out.push_str("null"),
        }
        out.push('}');
    }
}

fn topics_json(name: &str, topics: &[Topic], out: &mut String) {
    quote(name, out);
    out.push_str(":[");
    for (i, t) in topics.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        t.json(out);
    }
    out.push(']');
}

/// The day the experiment began: the brief's own first commit.
///
/// Everything about this project is derived from a date rather than stored,
/// and the run counter is no exception -- there is no file anywhere saying
/// which day it is. See [`Daily::run_day`].
pub const BEGAN: (i64, u32, u32) = (2026, 12, 17);

/// How many days the experiment is meant to run: five years.
pub const RUNS_FOR: i64 = 1826;

impl Daily {
    /// Which day of the five-year experiment this is, counting the first as 1.
    ///
    /// Asked for by the owner on 2026-12-29, in these words: *"there should be
    /// some line somewhere that says its 2 hr of learning everyday to build a
    /// proper gaming engine knowledge over the period of 5 years kind of line"*.
    /// A number that counts itself up is the only honest way to say that, and
    /// it costs nothing because the date already decides everything here.
    pub fn run_day(&self) -> i64 {
        self.day - day_index(BEGAN.0, BEGAN.1, BEGAN.2) + 1
    }

    /// The whole day as one JSON object.
    pub fn json(&self) -> String {
        let mut out = String::with_capacity(8192);
        out.push('{');
        field_str("day", &iso(self.day), &mut out);
        out.push_str(&format!(",\"index\":{}", self.day));
        // The experiment's own clock, so the front door can say what this is.
        out.push_str(&format!(
            ",\"run\":{{\"day\":{},\"of\":{}}}",
            self.run_day(),
            RUNS_FOR
        ));
        out.push_str(&format!(",\"kidLevel\":{}", self.kid_level));
        out.push_str(",\"kid\":");
        self.kid.json(Track::Kid, &mut out);
        out.push_str(",\"grown\":");
        self.grown.json(Track::Grown, &mut out);
        out.push_str(",\"curio\":{");
        field_str("text", &self.curio.text, &mut out);
        out.push(',');
        field_str("because", &self.curio.because, &mut out);
        out.push_str("},");
        topics_json("kidMenu", &self.kid_menu, &mut out);
        out.push(',');
        topics_json("grownMenu", &self.grown_menu, &mut out);
        out.push(',');
        topics_json("kidShelf", &self.kid_shelf, &mut out);
        out.push('}');
        out
    }
}

/// The bar every lesson, in either track, has to clear before it is served.
///
/// Kept here rather than duplicated in both tracks, because the day a third
/// track appears the standard must not quietly fork.
#[cfg(test)]
pub(crate) mod tests_support {
    use super::{Lesson, Visual};

    /// A figure as the renderer will draw it, with the tones taken out.
    ///
    /// Used by the matching round to decide whether two rows show the same
    /// picture. Built from the real serialiser rather than from a second
    /// description of a figure, so it cannot fall out of step with what the page
    /// actually receives; a figure kind added later is covered the day it is
    /// added, without anybody remembering to come back here.
    ///
    /// Tones go because a tone says what a thing MEANS, not what it looks like
    /// to somebody being asked to match it. Two identical pies, one marked as the
    /// subject and one as the other, are one picture shown twice.
    fn bare(v: &Visual) -> String {
        let mut full = String::new();
        v.json(&mut full);
        let mut out = String::with_capacity(full.len());
        let mut rest = full.as_str();
        while let Some(k) = rest.find("\"tone\":\"") {
            out.push_str(&rest[..k]);
            rest = &rest[k + 8..];
            // Tone keys are plain lowercase words, so the next quote ends it. If a
            // tone key ever gains a quote in it this stops being true, which is
            // why `Tone::key` returns a fixed `&'static str` from a match and not
            // anything a lesson can set.
            match rest.find('"') {
                Some(e) => rest = &rest[e + 1..],
                None => break,
            }
        }
        out.push_str(rest);
        out
    }

    pub fn well_formed(l: &Lesson, day: i64) {
        assert!(!l.title.is_empty(), "no title on {}", l.slug);
        assert!(!l.hook.is_empty(), "no hook on {}", l.slug);
        assert!(l.idea.len() >= 2, "{} teaches too little", l.slug);
        assert!(!l.takeaway.is_empty(), "no takeaway on {}", l.slug);
        assert!(l.rounds.len() >= 4, "{} has too few rounds", l.slug);
        for (i, r) in l.rounds.iter().enumerate() {
            assert!(!r.prompt.is_empty(), "{} round {i}: no prompt", l.slug);
            // A thin `why` is the failure mode this whole crate exists to
            // avoid: it turns the lesson back into a quiz. It is the one rule
            // both shapes of round obey, because the teaching is the point of
            // either.
            assert!(
                r.why.len() > 60,
                "{} round {i} on day {day}: the explanation is too thin ({} chars)",
                l.slug,
                r.why.len()
            );
            // Every figure is asked whether it can be drawn at all. Today only
            // `Shape` has an answer that can be no — the other six are
            // proved by `scripts/check-figures.mjs` driving the real renderers
            // over ninety days. A bad shape is the one kind of bad figure that
            // DRAWS fine: edges that cross render without complaint and simply
            // are not the shape the words describe.
            if let Some(v) = &r.visual {
                if let Err(e) = v.well_drawn() {
                    panic!("{} round {i} on day {day}: {e}", l.slug);
                }
            }
            // Checked before either branch, because the build branch ends in a
            // `continue` and would otherwise hide a round that is both. The
            // first draft of this put the check inside the counting branch,
            // where it was unreachable -- the should_panic test caught that by
            // not panicking.
            let gestures = [
                r.build.is_some(),
                r.tally.is_some(),
                r.place.is_some(),
                r.fill.is_some(),
                r.pairs.is_some(),
                r.aim.is_some(),
            ];
            assert!(
                gestures.iter().filter(|x| **x).count() <= 1,
                "{} round {i}: a round is a choice, a build, a count, a placing, a fill, a \
                 matching or an aiming, not two of them",
                l.slug
            );
            if let Some(a) = &r.aim {
                // An aiming round makes two promises, and they pull in
                // opposite directions. Breaking either makes it worthless in
                // a different way, so both are checked here rather than left
                // to whoever writes the next lesson.
                assert!(
                    a.gap.is_finite() && a.speed.is_finite(),
                    "{} round {i}: an aiming round with a number that is not a number",
                    l.slug
                );
                assert!(
                    a.gap > 0.0 && a.speed > 0.0,
                    "{} round {i}: a gap of {} at a push of {} is not a jump",
                    l.slug,
                    a.gap,
                    a.speed
                );
                assert!(
                    a.puff.is_finite() && a.puff >= 0.0,
                    "{} round {i}: a puff of {} is not a puff",
                    l.slug,
                    a.puff
                );
                if a.has_puff() {
                    // A ROUND WITH A FART MAKES A DIFFERENT PROMISE, and it is
                    // the stricter one: the fart has to be NEEDED. A gap you
                    // could already clear by aiming turns the fart into
                    // decoration, and a mechanic that changes nothing is worse
                    // than no mechanic -- it teaches that the new button does
                    // not matter.
                    assert!(
                        a.furthest() < a.gap,
                        "{} round {i}: {:.2} m can be crossed by aiming alone \
                         (best throw {:.2} m), so the fart is decoration",
                        l.slug,
                        a.gap,
                        a.furthest()
                    );
                    // And it must be enough, with room to spare.
                    let best = a.best_puffed();
                    assert!(
                        a.reach_puffed(best) >= a.gap * 1.12,
                        "{} round {i}: even the best angle with the fart ({best:.1} deg) \
                         reaches only {:.2} m against a {:.2} m gap",
                        l.slug,
                        a.reach_puffed(best),
                        a.gap
                    );
                    // Aiming still has to matter, and "flat out" must not be
                    // the answer either. Both ends of the dial have to fail,
                    // so what wins is a BAND in the middle -- otherwise the
                    // round is won by shoving the knob to a stop, which is
                    // not aiming and teaches nothing.
                    assert!(
                        !a.clears_puffed(crate::AIM_LOW),
                        "{} round {i}: the flattest angle on the dial ({:.0} deg) already \
                         gets across with the fart, so winning needs no aim",
                        l.slug,
                        crate::AIM_LOW
                    );
                    assert!(
                        !a.clears_puffed(crate::AIM_HIGH),
                        "{} round {i}: the steepest angle on the dial ({:.0} deg) gets \
                         across with the fart",
                        l.slug,
                        crate::AIM_HIGH
                    );
                    // THE DISCOVERY. If the best angle were still 45 the round
                    // would teach the opposite of what it is for.
                    assert!(
                        best < 44.0,
                        "{} round {i}: with the fart the best angle came out at {best:.1}, \
                         which is not below 45 -- the round has nothing to find",
                        l.slug
                    );
                    continue;
                }
                // ONE. There must be an angle that gets across, with room to
                // spare. A gap nobody can clear is the projectile version of
                // a puzzle with no solution, and it teaches a child the one
                // thing this site must never teach them -- that they are the
                // reason it did not work.
                assert!(
                    a.gap <= a.furthest() * 0.85,
                    "{} round {i}: the gap is {:.2} m but the best possible throw at {:.1} m/s                      reaches only {:.2} m, so no angle gets across",
                    l.slug,
                    a.gap,
                    a.speed,
                    a.furthest()
                );
                // TWO. There must be an angle that does NOT get across. A gap
                // you clear however you aim is not a question, it is a
                // cutscene -- and worse, it quietly teaches that the angle
                // does not matter, which is the exact opposite of the lesson.
                assert!(
                    !a.clears(crate::AIM_LOW),
                    "{} round {i}: even the shallowest angle allowed ({:.0} degrees) \
                     clears this gap, so it can be won without aiming at all",
                    l.slug,
                    crate::AIM_LOW
                );
                // And the band of winning angles has to be findable by a
                // finger, but not so wide that stumbling into it proves
                // nothing.
                let (lo, hi) = a.window().expect("checked above that something clears it");
                let width = hi - lo;
                assert!(
                    (6.0..=78.0).contains(&width),
                    "{} round {i}: the angles that work run from {lo:.0} to {hi:.0} degrees, a                      band {width:.0} wide -- too narrow to find or too wide to mean anything",
                    l.slug
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: an aiming round is crossed, not chosen, so it has no choices",
                    l.slug
                );
                continue;
            }
            if let Some(at) = r.place {
                // The placing equivalent of an unsolvable puzzle, and it is a
                // quieter failure than either of the others. A target the line
                // draws no tick for is not a wrong answer or a missing one: it
                // is a question whose answer cannot be touched. Nothing throws,
                // nothing logs, the figure looks exactly right, and a child
                // taps all along the line and is never told they found it.
                //
                // `ticks()` mirrors the renderer's thinning, so this catches
                // the real trap: asking for 7 on a line from 0 to 300, where
                // the renderer keeps only every thirteenth tick and 7 is simply
                // not drawn.
                let ticks = r.visual.as_ref().and_then(|v| v.ticks()).unwrap_or_else(|| {
                    panic!(
                        "{} round {i} on day {day}: a placing round needs a graduated figure \
                         -- a number line or a vessel",
                        l.slug
                    )
                });
                assert!(
                    ticks.iter().any(|t| (t - at).abs() < 1e-6),
                    "{} round {i} on day {day}: asks for {at} to be placed, but the figure draws \
                     no mark there -- a question with no way to answer it",
                    l.slug
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: a placing round must not also carry choices",
                    l.slug
                );
                continue;
            }
            if let Some(m) = &r.pairs {
                // Three rows is the floor. With two, pairing either one leaves
                // the other forced, so the whole round is a single coin toss
                // wearing four cards; with three there is a genuine middle
                // step. Five is the ceiling because six rows of picture and
                // label do not fit a phone held upright, and a matching grid
                // you have to scroll is one you cannot hold in your head —
                // which is the only reason the round is worth anything.
                assert!(
                    (3..=5).contains(&m.pairs.len()),
                    "{} round {i}: a matching round has {} rows, which wants to be 3 to 5",
                    l.slug,
                    m.pairs.len()
                );
                // The shuffle must be a permutation. A `shown` that repeats an
                // index offers one row's label twice and another's not at all,
                // so one row becomes unpairable: the page would simply never
                // finish, and it would not throw while failing.
                let mut seen = m.shown.clone();
                seen.sort();
                seen.dedup();
                assert!(
                    seen.len() == m.pairs.len() && m.shown.len() == m.pairs.len(),
                    "{} round {i}: the label order {:?} is not a permutation of {} rows",
                    l.slug,
                    m.shown,
                    m.pairs.len()
                );
                for (k, row) in m.pairs.iter().enumerate() {
                    if let Err(e) = row.shows.well_drawn() {
                        panic!("{} round {i} row {k} on day {day}: {e}", l.slug);
                    }
                    assert!(
                        !row.label.trim().is_empty(),
                        "{} round {i} row {k}: a row with no label cannot be matched to \
                         anything",
                        l.slug
                    );
                }
                // The promise, in two halves, and the reason this shape needs
                // guarding at all.
                //
                // Two rows carrying the SAME LABEL means two labels fit one
                // picture: whichever the child joins, one of them is marked
                // wrong for being right. Same bug as a choice round with its
                // answer twice among the distractors.
                let mut labels: Vec<&str> = m.pairs.iter().map(|r| r.label.as_str()).collect();
                labels.sort();
                let before = labels.len();
                labels.dedup();
                assert_eq!(
                    labels.len(),
                    before,
                    "{} round {i} on day {day} shows the same label on two rows, so two \
                     pairings are both right and one of them will be marked wrong",
                    l.slug
                );
                // And two rows showing the SAME PICTURE means the two labels
                // are interchangeable, which is the same failure from the
                // other end. Compared on the real serialiser's output with the
                // tones taken out, because tone is what a thing MEANS and not
                // what it shows: two pies both three-quarters shaded are the
                // same picture to somebody matching them, however differently
                // they are coloured. Using the serialiser rather than a second
                // hand-written comparison is deliberate — a copy of a
                // description is a copy that drifts, which is the lesson
                // `ticks()` against `drawLine` already taught here.
                let mut shapes: Vec<String> = m.pairs.iter().map(|r| bare(&r.shows)).collect();
                shapes.sort();
                let before = shapes.len();
                shapes.dedup();
                assert_eq!(
                    shapes.len(),
                    before,
                    "{} round {i} on day {day} draws the same picture on two rows, so their \
                     labels could swap and nobody could tell",
                    l.slug
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: a matching round must not also carry choices",
                    l.slug
                );
                continue;
            }
            if let Some(f) = &r.fill {
                // A fill round's two promises, and they are the whole reason it
                // is a round shape and not a four-button question dressed up.
                //
                // First: the figure has exactly one gap. No gap and the tile
                // has nowhere to go -- a question with no answer slot, as silent
                // as a placing round whose tick was thinned away. Two gaps and
                // one tile cannot say which it fills.
                let gaps = r.visual.as_ref().map(|v| v.gaps()).unwrap_or_default();
                assert_eq!(
                    gaps.len(),
                    1,
                    "{} round {i} on day {day}: a fill round needs exactly one gap in its \
                     figure (a mark labelled '?'), found {}",
                    l.slug,
                    gaps.len()
                );
                assert!(
                    f.pieces.len() >= 2,
                    "{} round {i}: a fill round with fewer than two tiles has nothing to choose",
                    l.slug
                );
                assert!(
                    f.fits < f.pieces.len(),
                    "{} round {i}: the fitting tile is out of range",
                    l.slug
                );
                // Second: exactly one tile fits. Two tiles bearing the same
                // label would be two tiles that fit the gap, one of them marked
                // wrong -- the same two-right-answers bug a choice round's
                // dedup guards against.
                let mut seen = f.pieces.clone();
                seen.sort();
                seen.dedup();
                assert_eq!(
                    seen.len(),
                    f.pieces.len(),
                    "{} round {i} on day {day} offers the same tile twice: {:?}",
                    l.slug,
                    f.pieces
                );
                // And the tile that fits is the number living at the gap, read
                // off the figure -- so the question cannot offer a set of tiles
                // that disagrees with its own picture. This is the fill round's
                // version of a counting round reading its tally off its dots.
                let want = (gaps[0] as i64).to_string();
                assert_eq!(
                    f.pieces[f.fits], want,
                    "{} round {i} on day {day}: the tile marked as fitting is '{}', but the gap on \
                     the line sits at {} -- the answer disagrees with the picture",
                    l.slug, f.pieces[f.fits], want
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: a fill round must not also carry choices",
                    l.slug
                );
                continue;
            }
            if let Some(b) = &r.build {
                // A construction round has no choices. The thing it must not do
                // -- the one failure crueller than two right answers -- is offer
                // a puzzle that cannot be solved at all, so the bar it clears is
                // that a solution exists. `build.rs` proves this for the XOR
                // puzzle in isolation; here it is held to for every build round
                // the day machinery can actually serve.
                assert!(
                    b.solve().is_some(),
                    "{} round {i} on day {day}: the construction puzzle cannot be solved with \
                     the parts it offers -- a child who tries, fails, and tries again would \
                     conclude they are stupid, which is the one thing a build round must never do",
                    l.slug
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: a construction round must not also carry choices",
                    l.slug
                );
                continue;
            }
            if let Some(want) = r.tally {
                // The counting equivalent of an unsolvable puzzle is a round
                // that asks for a number the picture does not hold. Counting
                // seven things out of six drawn cannot be done, and the only
                // conclusion available to somebody who tries is about
                // themselves rather than about the picture.
                let drawn = r.visual.as_ref().and_then(|v| v.things());
                assert_eq!(
                    drawn,
                    Some(want),
                    "{} round {i} on day {day}: asks to count {want} but the figure holds {drawn:?}",
                    l.slug
                );
                assert!(want >= 1, "{} round {i}: nothing to count", l.slug);
                // A counting round must be DOTS, and this is a constraint about
                // the page rather than about the mathematics. `countBench` finds
                // its tap targets with `querySelectorAll('circle')`, so a pie --
                // which `things()` can honestly count, and which is drawn as
                // paths -- would render a round with nothing tappable on it: a
                // dead end that throws nothing, logs nothing and simply cannot
                // be finished. If a pie is ever wanted here, the renderer needs
                // tappable slices first and this line is what will say so.
                // A crossed-out dot is one that is GONE. It is drawn, so
                // `things()` counts it and the page would hand it over to be
                // touched, which asks a child to count something the same
                // picture is telling them is not there. Either the round means
                // "count what is left", in which case the figure should hold
                // only what is left, or it does not mean anything.
                if let Some(Visual::Dots { struck, .. }) = r.visual {
                    assert_eq!(
                        struck, 0,
                        "{} round {i}: a counting round cannot have crossed-out dots in it",
                        l.slug
                    );
                }
                assert!(
                    matches!(r.visual, Some(Visual::Dots { .. })),
                    "{} round {i}: a counting round needs a dots figure -- nothing else \
                     draws things the page can hand over to a finger",
                    l.slug
                );
                assert!(
                    r.choices.is_empty(),
                    "{} round {i}: a counting round must not also carry choices",
                    l.slug
                );
                continue;
            }
            assert!(r.choices.len() >= 2, "{} round {i}: nothing to choose", l.slug);
            assert!(r.answer < r.choices.len(), "{} round {i}: answer out of range", l.slug);
            // Two identical choices means two right answers, and the page would
            // mark one of them wrong. This has caught real bugs.
            let mut seen = r.choices.clone();
            seen.sort();
            seen.dedup();
            assert_eq!(
                seen.len(),
                r.choices.len(),
                "{} round {i} on day {day} has a duplicate choice: {:?}",
                l.slug,
                r.choices
            );
            // An empty choice is a button with nothing on it.
            for c in &r.choices {
                assert!(!c.trim().is_empty(), "{} round {i}: blank choice", l.slug);
            }
        }
        // The same question twice in one lesson.
        //
        // It is not a crash and no test caught it for a week: on 2026-12-17 the
        // kid's sharing lesson asked "12 stickers between 2" and then "12
        // grapes between 2", because each round drew its numbers independently
        // and the dice agreed with themselves. A repeated round costs a sixth
        // of the lesson and reads as a fault. The fix in each lesson is to
        // shuffle a pool of cases once and deal from it, the way `bonds_to_ten`
        // already did -- and this assertion is what makes that a rule rather
        // than a habit.
        //
        // The key is the numbers asked, the answer, and the numbers offered --
        // and all three earn their place, each having been added after the key
        // without it got something wrong.
        //
        //   digits alone  called `compare`'s six "Which is more?" rounds
        //                 duplicates, when it keeps its numbers in the figure.
        //   choices alone merged two different questions sharing an answer set.
        //   the two together still called one-more-of-4 and one-less-of-5 a
        //                 duplicate: neither prompt holds a digit and both
        //                 offer {3,4,5,6}. They are not remotely the same
        //                 question, and the ANSWER is what says so -- 5 against
        //                 4. Two rounds that really are the same round cannot
        //                 disagree about their own answer.
        let mut asked: Vec<String> = l
            .rounds
            .iter()
            // Construction, counting, placing and fill rounds have no choices
            // and no numeric answer, so they have no key of this shape and two
            // of them are not "the same question" in this sense -- the puzzle,
            // the picture, the spot on the line, or the gap being filled is
            // what distinguishes them rather than the digits. Leave them out
            // rather than collapse them all to one empty key that would read as
            // duplicates. (A fill round's figures are kept distinct by the
            // level-1 reading test, which checks that no two share a picture.)
            .filter(|r| {
                r.build.is_none()
                    && r.tally.is_none()
                    && r.place.is_none()
                    && r.fill.is_none()
                    && r.pairs.is_none()
            })
            .map(|r| {
                let digits: String = r.prompt.chars().filter(|c| c.is_ascii_digit()).collect();
                let answer = r.choices.get(r.answer).cloned().unwrap_or_default();
                let mut cs = r.choices.clone();
                cs.sort();
                format!("{digits}|{answer}|{}", cs.join(","))
            })
            .collect();
        let before = asked.len();
        asked.sort();
        asked.dedup();
        assert_eq!(
            before,
            asked.len(),
            "{} on day {day} asks the same question twice: {:?}",
            l.slug,
            l.rounds.iter().map(|r| &r.prompt).collect::<Vec<_>>()
        );

        // A note on what is deliberately NOT asserted here: that two rounds
        // never draw the same figure. They legitimately may. `bell_curve` asks
        // which coin count is likeliest (three heads) and then how many ways it
        // can happen (twenty) over one chart, and both answers are honestly
        // readable from it; `tens_and_ones` asks "how many dots" (seventy) and
        // "how many tens" (seven) of one array. A reader who can read the
        // prompt is being pointed at a different part of the same picture,
        // which is good teaching rather than a bug.
        //
        // Where it IS a bug is level 1, because there nothing may depend on
        // reading -- so the figure is the entire question and two rounds that
        // share one cannot have two answers. That assertion lives in
        // `kid::tests::level_one_never_asks_anybody_to_read`, where it is true,
        // instead of here, where it is not.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The property "practise more" is not allowed to break: attempt 0 is the
    /// day itself, byte for byte, so the archive and "let me show you what I
    /// got" keep working. And a later attempt must be the same lesson with
    /// different numbers -- same slug (not a jump to another topic), different
    /// JSON (actually re-rolled, not the same six questions again).
    #[test]
    fn attempt_zero_is_the_day_and_later_attempts_re_roll_it() {
        let d = day_index(2026, 12, 20);
        // Attempt 0 == the plain day, for both the level-defaulted and explicit
        // entry points.
        assert_eq!(daily_at_attempt(d, 1, 0).json(), daily(d).json());
        assert_eq!(daily_at_attempt(d, 2, 0).json(), daily_at(d, 2).json());

        let a0 = daily_at_attempt(d, 1, 0);
        let a1 = daily_at_attempt(d, 1, 1);
        // Same lessons, so practising stays on the idea just read.
        assert_eq!(a0.kid.slug, a1.kid.slug);
        assert_eq!(a0.grown.slug, a1.grown.slug);
        // ...but genuinely re-rolled, across a run of days so a coincidence on
        // one date cannot pass it.
        let mut moved = 0;
        for d in d..d + 30 {
            if daily_at_attempt(d, 1, 1).json() != daily_at_attempt(d, 1, 0).json() {
                moved += 1;
            }
        }
        assert!(moved > 25, "attempt 1 barely changed anything: {moved}/30 days");
    }

    #[test]
    fn escaping_survives_the_awkward_characters() {
        let mut s = String::new();
        quote("a \"quoted\" \\ thing\nand a tab\there", &mut s);
        assert_eq!(s, "\"a \\\"quoted\\\" \\\\ thing\\nand a tab\\there\"");
    }

    #[test]
    fn numbers_never_emit_nan() {
        let mut s = String::new();
        num(f64::NAN, &mut s);
        num(f64::INFINITY, &mut s);
        assert_eq!(s, "00");
        let mut s = String::new();
        num(2.0, &mut s);
        assert_eq!(s, "2");
    }

    /// Nothing checks JSON for us, so the shape is checked by counting
    /// brackets. Crude, and it has caught a missing one.
    #[test]
    fn a_year_of_days_is_balanced_json() {
        let start = day_index(2026, 1, 1);
        for d in start..start + 400 {
            let j = daily(d).json();
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            for c in j.chars() {
                if in_str {
                    if esc {
                        esc = false;
                    } else if c == '\\' {
                        esc = true;
                    } else if c == '"' {
                        in_str = false;
                    }
                    continue;
                }
                match c {
                    '"' => in_str = true,
                    '{' | '[' => depth += 1,
                    '}' | ']' => depth -= 1,
                    _ => {}
                }
                assert!(depth >= 0, "closed too much on day {d}");
            }
            assert_eq!(depth, 0, "unbalanced on day {}", iso(d));
            assert!(!in_str, "unterminated string on day {}", iso(d));
        }
    }

    /// "Explore by topic" rests on two promises, and this checks both.
    ///
    /// First, the menu is complete: every lesson a track can serve today is in
    /// it, so nothing is unreachable from the menu that the date could reach.
    /// Second, a menu entry is honest: tapping its slug serves *that* lesson,
    /// byte for byte the one the date would have served -- the archive
    /// guarantee, now held to for a chosen topic as well as for a day.
    #[test]
    fn every_menu_topic_is_reachable_and_honest() {
        let same = |a: &Lesson, b: &Lesson| format!("{a:?}") == format!("{b:?}");
        for d in [day_index(2026, 12, 18), day_index(2027, 3, 1), day_index(2025, 7, 9)] {
            // Kid: the menu equals the level's pool, and every icon is a real
            // picture -- a picture menu with a blank tile is a tile a
            // non-reader cannot use.
            for &lv in kid::LEVELS {
                let menu = kid::menu(d, lv);
                assert_eq!(menu.len(), kid::pool(lv), "kid level {lv} menu is not the whole pool");
                for t in &menu {
                    assert_eq!(t.track, Track::Kid);
                    assert!(t.icon.is_some(), "kid topic {} has no picture to tap", t.slug);
                    let served = kid::by_slug(&t.slug, d, 0).expect("menu slug must serve");
                    assert!(same(&served, &kid::by_slug(&t.slug, d, 0).unwrap()));
                }
            }
            // The day's own kid lesson is exactly what its slug serves.
            let today = kid::lesson(d, 1, 0);
            assert!(same(&today, &kid::by_slug(&today.slug, d, 0).unwrap()));

            // Grown: the menu is the whole pool, and the day's grown lesson is
            // reachable by its slug and re-rolls like the day does.
            let gmenu = grown::menu(d);
            assert_eq!(gmenu.len(), grown::POOL);
            let gtoday = grown::lesson(d, 0);
            assert!(same(&gtoday, &grown::by_slug(&gtoday.slug, d, 0).unwrap()));
            assert!(same(&grown::lesson(d, 2), &grown::by_slug(&gtoday.slug, d, 2).unwrap()));

            // A slug no pool owns finds nothing rather than panicking or
            // serving the wrong lesson.
            assert!(kid::by_slug("no-such-lesson", d, 0).is_none());
            assert!(grown::by_slug("no-such-lesson", d, 0).is_none());
        }
    }

    /// The front door shows the WHOLE shelf, so the shelf has to be whole.
    ///
    /// The failure this guards against is the one the page was built to end: a
    /// lesson that exists, that the date will one day serve, and that nobody
    /// can choose. It is invisible -- the site looks complete, and the missing
    /// lesson is simply never offered. So: every level's menu is contained in
    /// the shelf, the shelf is contained in no more than the levels, every
    /// entry carries a level the front door has a name for, and every entry's
    /// slug serves exactly that lesson.
    #[test]
    fn the_shelf_is_the_whole_shelf() {
        for d in [day_index(2026, 12, 21), day_index(2027, 6, 30), day_index(2025, 1, 1)] {
            let shelf = kid::shelf(d);

            // As many tiles as there are lessons, across all the levels.
            let want: usize = kid::LEVELS.iter().map(|&lv| kid::pool(lv)).sum();
            assert_eq!(shelf.len(), want, "the shelf is not every kid lesson");

            let mut seen: Vec<&str> = Vec::new();
            for t in &shelf {
                assert_eq!(t.track, Track::Kid);
                assert!(t.icon.is_some(), "shelf tile {} has no picture to tap", t.slug);
                assert!(
                    kid::LEVELS.contains(&t.level),
                    "shelf tile {} sits at level {}, which the front door has no name for                      -- it would be shown under 'More for a child' rather than where it belongs",
                    t.slug,
                    t.level
                );
                assert!(!seen.contains(&t.slug.as_str()), "{} is on the shelf twice", t.slug);
                seen.push(&t.slug);

                // The tile is honest: its slug serves the lesson whose picture
                // it is showing.
                let served = kid::by_slug(&t.slug, d, 0).expect("every shelf slug must serve");
                assert_eq!(served.title, t.title, "{} shows the wrong title", t.slug);
                assert_eq!(
                    served.rounds.first().and_then(|r| r.visual.clone()).map(|v| {
                        let mut o = String::new();
                        v.json(&mut o);
                        o
                    }),
                    t.icon.as_ref().map(|v| {
                        let mut o = String::new();
                        v.json(&mut o);
                        o
                    }),
                    "{} shows a picture its lesson does not open with",
                    t.slug
                );
            }

            // Nothing a level offers is missing from the shelf.
            for &lv in kid::LEVELS {
                for t in kid::menu(d, lv) {
                    assert!(
                        seen.contains(&t.slug.as_str()),
                        "{} is offered at level {lv} but is not on the shelf",
                        t.slug
                    );
                }
            }

            // And the grown-up pool, which has no levels, says so -- the front
            // door groups on that field and 0 is what tells it "not a band".
            for t in grown::menu(d) {
                assert_eq!(t.level, 0, "grown topic {} claims a kid level", t.slug);
            }
        }
    }
    fn six_dots() -> Visual {
        Visual::Dots { rows: 2, cols: 3, lit: 0, pair: false, struck: 0 }
    }

    /// Four copies of one round with distinct prompts -- `well_formed` requires
    /// four rounds and refuses a repeated question, so a probe lesson has to
    /// clear both bars before it can test anything else.
    fn one_round_lesson(r: Round) -> Lesson {
        let rounds = (0..4)
            .map(|k| {
                let mut c = r.clone();
                c.prompt = format!("{} ({k})", r.prompt);
                c
            })
            .collect();
        Lesson {
            slug: "probe".into(),
            title: "Probe".into(),
            hook: "A lesson made only to be checked.".into(),
            idea: vec!["One.".into(), "Two.".into()],
            rounds,
            takeaway: "Checked.".into(),
        }
    }

    /// The line does not draw every tick it is given, and a placing round has
    /// to know which ones survived. Twenty steps are all drawn; three hundred
    /// are thinned to every thirteenth.
    #[test]
    fn a_line_knows_which_ticks_it_really_draws() {
        let short = Visual::Line { from: 0.0, to: 20.0, step: 1.0, marks: Vec::new() };
        let t = short.ticks().unwrap();
        assert_eq!(t.len(), 21);
        assert!(t.contains(&7.0));

        let long = Visual::Line { from: 0.0, to: 300.0, step: 1.0, marks: Vec::new() };
        let t = long.ticks().unwrap();
        assert!(t.len() <= 25, "{} ticks is a grey smear", t.len());
        assert!(!t.contains(&7.0), "7 survived a thinning that should have dropped it");

        assert!(six_dots().ticks().is_none());
    }

    /// And the round is refused when its target is one of the thinned-away
    /// ticks. This is the trap the method exists for: the figure looks
    /// perfect, nothing throws, and the answer simply cannot be touched.
    #[test]
    #[should_panic(expected = "no way to answer it")]
    fn a_placing_round_cannot_ask_for_a_tick_the_line_does_not_draw() {
        let l = one_round_lesson(Round::place(
            "Put your finger on 7.",
            Visual::Line { from: 0.0, to: 300.0, step: 1.0, marks: Vec::new() },
            7.0,
            "Seven is near the very start of this line, just past where it begins.",
        ));
        tests_support::well_formed(&l, day_index(2026, 12, 28));
    }

    /// On a line that draws every tick, the same round is fine.
    #[test]
    fn a_placing_round_on_a_line_that_draws_its_ticks_is_fine() {
        let l = one_round_lesson(Round::place(
            "Put your finger on 7.",
            Visual::Line { from: 0.0, to: 20.0, step: 1.0, marks: Vec::new() },
            7.0,
            "Seven is seven steps along from nought, a little before the middle of this line.",
        ));
        tests_support::well_formed(&l, day_index(2026, 12, 28));
    }

    /// A square, a triangle and an L all draw. The L is the one that matters:
    /// it is the shape a rectangle's perimeter formula cannot help with, which
    /// is the reason the kind exists.
    #[test]
    fn a_shape_with_an_inside_can_be_drawn() {
        for pts in [
            vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)],
            vec![(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
            vec![(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0), (2.0, 4.0), (0.0, 4.0)],
        ] {
            let v = Visual::Shape { pts, sides: Vec::new(), folds: Vec::new(), grid: true, tone: Tone::Subject };
            assert!(v.well_drawn().is_ok(), "{v:?}");
        }
    }

    /// The check the whole method exists for. These four corners are a perfectly
    /// good list of points and a perfectly good drawing; what they are not is
    /// one shape. Swapping two corners of a rectangle is the easiest typo in
    /// the world to make and the hardest to see, because the picture that comes
    /// back looks deliberate.
    #[test]
    fn a_shape_whose_edges_cross_is_not_one_shape() {
        let v = Visual::Shape {
            pts: vec![(0.0, 0.0), (4.0, 0.0), (0.0, 3.0), (4.0, 3.0)],
            sides: Vec::new(),
            folds: Vec::new(),
            grid: false,
            tone: Tone::Subject,
        };
        let e = v.well_drawn().unwrap_err();
        assert!(e.contains("cross"), "{e}");
    }

    /// Three corners on one line draw a stick. Asking for its area, or filling
    /// it in, is asking about an inside it does not have.
    #[test]
    fn a_shape_flat_on_one_line_has_no_inside() {
        let v = Visual::Shape {
            pts: vec![(0.0, 0.0), (2.0, 1.0), (4.0, 2.0)],
            sides: Vec::new(),
            folds: Vec::new(),
            grid: false,
            tone: Tone::Subject,
        };
        assert!(v.well_drawn().unwrap_err().contains("no inside"));
    }

    /// Label every edge or none. Three labels on a four-sided shape is a figure
    /// where one side's length is silently missing, and the reader cannot tell
    /// whether that was the point.
    #[test]
    fn a_shape_labels_every_edge_or_none() {
        let v = Visual::Shape {
            pts: vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)],
            sides: vec!["4".into(), "3".into(), "4".into()],
            folds: Vec::new(),
            grid: false,
            tone: Tone::Subject,
        };
        assert!(v.well_drawn().unwrap_err().contains("label every edge or none"));
    }

    /// And `well_formed` actually asks. A guarantee nothing calls is a comment.
    #[test]
    #[should_panic(expected = "cross")]
    fn a_lesson_cannot_carry_a_shape_that_crosses_itself() {
        let bad = Visual::Shape {
            pts: vec![(0.0, 0.0), (4.0, 0.0), (0.0, 3.0), (4.0, 3.0)],
            sides: Vec::new(),
            folds: Vec::new(),
            grid: false,
            tone: Tone::Subject,
        };
        let l = one_round_lesson(Round::numeric(
            &mut crate::day::Seed::new(1),
            "How far round?",
            Some(bad),
            14,
            &[10, 12, 16],
            "Fourteen steps, because you walk every edge and add them up as you go round.",
        ));
        tests_support::well_formed(&l, day_index(2026, 12, 28));
    }

    /// A figure says how many things it draws, counting the clamps the renderer
    /// applies rather than what the description asked for.
    #[test]
    fn a_figure_knows_how_many_things_it_draws() {
        assert_eq!(six_dots().things(), Some(6));
        // The renderer caps a figure at twelve by fourteen, so that is what is
        // on the screen and that is what may be asked for.
        assert_eq!(
            Visual::Dots { rows: 99, cols: 99, lit: 0, pair: false, struck: 0 }.things(),
            Some(12 * 14)
        );
        assert_eq!(Visual::Pie { total: 4, shaded: 3 }.things(), Some(4));
        // Positions and samples are not objects.
        assert_eq!(
            Visual::Line { from: 0.0, to: 10.0, step: 1.0, marks: vec![] }.things(),
            None
        );
    }

    /// A counting round reads its number off its own picture, so it cannot ask
    /// for a number that is not there.
    #[test]
    fn a_counting_round_asks_for_what_is_drawn() {
        let r = Round::count("Count them.", six_dots(), &"x".repeat(70));
        assert_eq!(r.tally, Some(6));
        assert!(r.choices.is_empty(), "a counting round has nothing to choose");
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 27));
    }

    /// And a hand-made one that asks for more than it draws is refused.
    ///
    /// `Round::count` cannot produce this, but a future constructor or a hand
    /// edit could, and the bar has to live where it is enforced rather than
    /// where it happens to be satisfied.
    #[test]
    #[should_panic(expected = "asks to count 7")]
    fn a_counting_round_cannot_ask_for_what_is_not_there() {
        let mut r = Round::count("Count them.", six_dots(), &"x".repeat(70));
        r.tally = Some(7);
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 27));
    }

    /// A round is one shape or another, never two.
    #[test]
    #[should_panic(expected = "not two of them")]
    fn a_round_cannot_be_a_count_and_a_build_at_once() {
        let mut r = Round::count("Count them.", six_dots(), &"x".repeat(70));
        r.build = Some(build::xor_from_basics());
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 27));
    }

    /// A short run of numbers with one place left as a `?` -- the figure a fill
    /// round is built on.
    fn line_with_gap(lo: i64, hi: i64, gap: i64) -> Visual {
        Visual::Line {
            from: (lo - 1) as f64,
            to: (hi + 1) as f64,
            step: 1.0,
            marks: (lo..=hi)
                .map(|x| Mark {
                    at: x as f64,
                    label: if x == gap { "?".into() } else { x.to_string() },
                    tone: Tone::Subject,
                })
                .collect(),
        }
    }

    /// A fill round reads its fitting tile off the gap, offers distinct tiles,
    /// and keeps no choices.
    #[test]
    fn a_fill_round_fits_the_number_that_lives_at_the_gap() {
        let r = Round::fill(
            &mut Seed::new(7),
            "Which number is missing?",
            line_with_gap(3, 7, 5),
            &[4, 5, 6],
            &"x".repeat(70),
        );
        let f = r.fill.as_ref().unwrap();
        assert_eq!(f.pieces[f.fits], "5", "the gap at 5 is filled by the 5 tile");
        assert_eq!(f.pieces.len(), 3);
        assert!(r.choices.is_empty(), "a fill round has nothing to choose");
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// A fill round built on a figure with no gap is refused -- the tile would
    /// have nowhere to go, and nothing on the page or in an SVG would say so.
    #[test]
    #[should_panic(expected = "needs exactly one gap")]
    fn a_fill_round_needs_a_gap_to_fill() {
        let no_gap = Visual::Line {
            from: 0.0,
            to: 6.0,
            step: 1.0,
            marks: (1..=5).map(|x| Mark { at: x as f64, label: x.to_string(), tone: Tone::Subject }).collect(),
        };
        // `Round::fill` cannot find a gap, so `fits` falls to 0; `well_formed`
        // is where the missing gap is caught.
        let r = Round::fill(&mut Seed::new(1), "Fill it.", no_gap, &[3, 4, 5], &"x".repeat(70));
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// And a hand-made one whose fitting tile disagrees with the gap is refused:
    /// the answer must match the picture, not merely be plausible.
    #[test]
    #[should_panic(expected = "disagrees with the picture")]
    fn a_fill_round_tile_must_match_the_gap() {
        let mut r = Round::fill(
            &mut Seed::new(2),
            "Which number is missing?",
            line_with_gap(3, 7, 5),
            &[4, 5, 6],
            &"x".repeat(70),
        );
        // Point `fits` at a tile that is not the number at the gap. A hand edit
        // could do this even though the constructor never would.
        let f = r.fill.as_mut().unwrap();
        f.fits = f.pieces.iter().position(|p| p != "5").unwrap();
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// Two tiles bearing the same number are two tiles that fit, one marked
    /// wrong -- the two-right-answers bug, refused.
    #[test]
    #[should_panic(expected = "the same tile twice")]
    fn a_fill_round_cannot_offer_the_same_tile_twice() {
        let mut r = Round::fill(
            &mut Seed::new(3),
            "Which number is missing?",
            line_with_gap(3, 7, 5),
            &[4, 5, 6],
            &"x".repeat(70),
        );
        // Force a duplicate past the constructor's own dedup.
        let f = r.fill.as_mut().unwrap();
        f.pieces[0] = f.pieces[1].clone();
        if f.fits == 0 {
            f.fits = 1;
        }
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    // -- matching ------------------------------------------------------------

    /// Four ten-frames of different sizes, joined to four numerals.
    fn frames(ns: &[u32]) -> Vec<(Visual, String)> {
        ns.iter()
            .map(|&n| {
                (
                    Visual::Dots { rows: 2, cols: 5, lit: n, pair: false, struck: 0 },
                    n.to_string(),
                )
            })
            .collect()
    }

    fn matching_of(rows: &[(Visual, String)], seed: u64) -> Round {
        let borrowed: Vec<(Visual, &str)> =
            rows.iter().map(|(v, l)| (v.clone(), l.as_str())).collect();
        Round::matching(&mut Seed::new(seed), "Join them up.", &borrowed, &"x".repeat(70))
    }

    /// The happy path, and the thing the page relies on: every row's label is
    /// offered exactly once, so pairing them all is always possible.
    #[test]
    fn a_matching_round_offers_every_label_exactly_once() {
        let rows = frames(&[5, 6, 8, 9]);
        let r = matching_of(&rows, 11);
        let m = r.pairs.as_ref().unwrap();
        assert_eq!(m.pairs.len(), 4);
        let mut order = m.shown.clone();
        order.sort();
        assert_eq!(order, vec![0, 1, 2, 3], "every row's label is offered once");
        assert!(r.choices.is_empty(), "a matching round has nothing to choose");
        // The pictures stay in the order the lesson laid them out; only the
        // labels move.
        let drawn: Vec<&str> = m.pairs.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(drawn, vec!["5", "6", "8", "9"]);
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// Two rows carrying the same label means two pairings are both right and
    /// one of them gets marked wrong. Refused.
    #[test]
    #[should_panic(expected = "the same label on two rows")]
    fn a_matching_round_cannot_label_two_rows_the_same() {
        let rows = frames(&[5, 6, 8, 9]);
        let mut r = matching_of(&rows, 12);
        r.pairs.as_mut().unwrap().pairs[1].label = "5".into();
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// The other half of the same failure: two rows showing the same picture,
    /// whose labels could swap without anybody being able to tell.
    ///
    /// Drawn in DIFFERENT TONES on purpose. The two figures serialise
    /// differently, so a plain comparison of the descriptions would call them
    /// distinct and let the round ship — and a child looking at two
    /// bars of three would be told one of them is the four. Tone is what a
    /// figure means, not what it shows.
    #[test]
    #[should_panic(expected = "the same picture on two rows")]
    fn a_matching_round_cannot_draw_one_picture_twice_in_two_colours() {
        let bar = |tone| Visual::Bars {
            bars: vec![Bar { label: "3".into(), value: 3.0, tone }],
        };
        let rows = vec![
            (bar(Tone::Subject), "three".to_string()),
            (bar(Tone::Other), "four".to_string()),
            (frames(&[7])[0].0.clone(), "seven".to_string()),
        ];
        tests_support::well_formed(
            &one_round_lesson(matching_of(&rows, 13)),
            day_index(2026, 12, 28),
        );
    }

    /// A label order that repeats an index offers one row's label twice and
    /// another's never, so a row becomes unpairable and the page never
    /// finishes. It would not throw while failing, which is why this is checked
    /// rather than trusted.
    #[test]
    #[should_panic(expected = "not a permutation")]
    fn a_matching_round_label_order_must_be_a_permutation() {
        let rows = frames(&[5, 6, 8, 9]);
        let mut r = matching_of(&rows, 14);
        r.pairs.as_mut().unwrap().shown = vec![0, 0, 1, 2];
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    // -- the vessel ---------------------------------------------------------

    fn jug(to: f64, step: f64, unit: &str) -> Visual {
        Visual::Vessel { from: 0.0, to, step, fill: None, unit: unit.into(), tone: Tone::Subject }
    }

    /// The whole reason the vessel can carry a placing round: it answers
    /// `ticks()`, with the same thinning the number line uses, so the existing
    /// guarantee works on it unchanged.
    #[test]
    fn a_vessel_is_graduated_like_a_number_line() {
        let t = jug(100.0, 10.0, "ml").ticks().expect("a vessel has marks");
        assert_eq!(t.len(), 11, "0 to 100 by tens is eleven marks");
        assert!(t.iter().any(|x| (x - 60.0).abs() < 1e-9), "60 is one of them");
        // And the thinning really is shared: a jug graduated in single
        // millilitres up to 1000 cannot draw a thousand marks, so it must
        // report what it WILL draw -- the same promise `things()` makes.
        let fine = jug(1000.0, 1.0, "ml").ticks().expect("still graduated");
        assert!(fine.len() <= 25, "thinned to {} marks, not 1001", fine.len());
    }

    /// A vessel the placing round could not be answered on.
    #[test]
    fn a_vessel_with_no_unit_measures_nothing() {
        assert!(jug(100.0, 10.0, "").well_drawn().is_err(), "thirty is not an amount of flour");
        assert!(jug(0.0, 10.0, "ml").well_drawn().is_err(), "a jug holding nothing");
        assert!(jug(100.0, 0.0, "ml").well_drawn().is_err(), "marks with no spacing");
        assert!(jug(100.0, 10.0, "ml").well_drawn().is_ok());
    }

    /// Filled past the brim is a picture of nothing.
    #[test]
    fn a_vessel_cannot_be_filled_past_what_it_holds() {
        let over = Visual::Vessel {
            from: 0.0, to: 100.0, step: 10.0,
            fill: Some(140.0), unit: "ml".into(), tone: Tone::Subject,
        };
        assert!(over.well_drawn().is_err());
    }

    /// The failure this whole arrangement exists to prevent: a question whose
    /// answer is not on the instrument. 60 is not a mark on a jug graduated in
    /// twenty-fives, so the round cannot be touched at all -- and nothing
    /// about it looks wrong.
    #[test]
    #[should_panic(expected = "draws no mark there")]
    fn a_pour_to_a_mark_the_jug_does_not_have_is_refused() {
        let r = Round::place("Pour to 60 ml.", jug(100.0, 25.0, "ml"), 60.0, &"x".repeat(70));
        tests_support::well_formed(&one_round_lesson(r), day_index(2026, 12, 28));
    }

    /// Two rows is a coin toss wearing four cards: pairing either one forces
    /// the other, so there is no middle step to think through.
    #[test]
    #[should_panic(expected = "wants to be 3 to 5")]
    fn a_matching_round_of_two_rows_is_refused() {
        let rows = frames(&[5, 9]);
        tests_support::well_formed(
            &one_round_lesson(matching_of(&rows, 15)),
            day_index(2026, 12, 28),
        );
    }

}

// ===========================================================================
#[cfg(test)]
mod run_clock {
    use super::*;

    /// Day one is the day the brief was written, and it counts from one
    /// rather than zero because it is shown to a person.
    #[test]
    fn the_first_day_of_the_experiment_is_day_one() {
        let d = daily_at_attempt(day_index(2026, 12, 17), 1, 0);
        assert_eq!(d.run_day(), 1);
    }

    /// The day the owner reviews properly is day 15, which is the number the
    /// whole fortnight's plan was built around.
    #[test]
    fn the_thirty_first_of_december_is_day_fifteen() {
        let d = daily_at_attempt(day_index(2026, 12, 31), 1, 0);
        assert_eq!(d.run_day(), 15);
    }

    /// Five years is 1826 days because one of them is a leap year.
    #[test]
    fn five_years_is_one_thousand_eight_hundred_and_twenty_six_days() {
        let start = day_index(BEGAN.0, BEGAN.1, BEGAN.2);
        let end = day_index(2031, 12, 17);
        assert_eq!(end - start, RUNS_FOR, "five years is not {RUNS_FOR} days");
    }

    /// The counter travels in the JSON, because the page must not work out
    /// a date for itself.
    #[test]
    fn the_run_counter_is_in_the_json() {
        let d = daily_at_attempt(day_index(2026, 12, 29), 1, 0);
        let j = d.json();
        assert!(
            j.contains("\"run\":{\"day\":13,\"of\":1826}"),
            "the json did not carry the run counter"
        );
    }
}

// ===========================================================================
#[cfg(test)]
mod aiming {
    use super::*;

    fn gap_of(gap: f64, speed: f64) -> Aim {
        Aim { gap, speed, puff: 0.0 }
    }

    /// ★ The result the round exists to let somebody find: the band of
    /// winning angles is symmetric about 45, so the middle of what works is
    /// the best there is.
    #[test]
    fn the_angles_that_work_sit_symmetrically_about_forty_five() {
        for (gap, speed) in [(4.0, 9.0), (10.0, 13.0), (2.0, 6.0)] {
            let a = gap_of(gap, speed);
            let (lo, hi) = a.window().expect("this gap is clearable");
            assert!(
                ((lo + hi) / 2.0 - 45.0).abs() < 1e-9,
                "the band {lo:.2}..{hi:.2} is not centred on 45"
            );
            // And the edges really are the edges.
            assert!(a.clears(lo + 0.5) && a.clears(hi - 0.5));
            assert!(!a.clears(lo - 0.5) && !a.clears(hi + 0.5));
        }
    }

    /// Complementary angles carry the same distance, which is what makes the
    /// band symmetric and is worth testing in its own right.
    #[test]
    fn two_angles_adding_to_ninety_land_together() {
        let a = gap_of(4.0, 9.0);
        for d in [10.0, 25.0, 33.0, 44.0] {
            assert!((a.reach(d) - a.reach(90.0 - d)).abs() < 1e-9, "{d} degrees");
        }
    }

    /// Nothing beats 45.
    #[test]
    fn forty_five_is_the_furthest_there_is() {
        let a = gap_of(4.0, 9.0);
        for d in 1..90 {
            assert!(a.reach(d as f64) <= a.furthest() + 1e-12, "{d} beat 45");
        }
    }

    /// ★ The claim the fart round exists to let somebody find: a puff buys
    /// TIME, time is spent at whatever speed you already had across the page,
    /// so a flatter throw spends it better. The best angle drops below 45.
    #[test]
    fn with_a_fart_the_best_angle_is_below_forty_five() {
        for speed in [7.0, 9.0, 12.0] {
            let plain = Aim { gap: 1.0, speed, puff: 0.0 };
            assert!(
                (plain.best_puffed() - 45.0).abs() <= 0.5,
                "with no puff the best angle should still be 45, not {}",
                plain.best_puffed()
            );
            for puff in [3.0, 5.0, 8.0] {
                let a = Aim { gap: 1.0, speed, puff };
                assert!(
                    a.best_puffed() < 44.0,
                    "at {speed} m/s with a {puff} puff the best angle is {}",
                    a.best_puffed()
                );
            }
        }
    }

    /// And the bigger the fart, the flatter you want to be -- which is the
    /// same fact said as a trend, and the one a player actually feels.
    #[test]
    fn a_bigger_fart_wants_a_flatter_throw() {
        let mut last = 90.0;
        for puff in [0.0, 2.0, 4.0, 6.0, 9.0] {
            let a = Aim { gap: 1.0, speed: 9.0, puff };
            let best = a.best_puffed();
            assert!(best <= last + 1e-9, "a {puff} puff wanted {best}, steeper than {last}");
            last = best;
        }
        assert!(last < 40.0, "the biggest fart still wanted {last} degrees");
    }

    /// The puff only adds; it never takes away. A round that gave you a fart
    /// and then went shorter would be a cruel joke.
    #[test]
    fn a_fart_never_makes_you_land_sooner() {
        let a = Aim { gap: 1.0, speed: 9.0, puff: 5.0 };
        let mut d = AIM_LOW;
        while d <= AIM_HIGH {
            assert!(a.reach_puffed(d) >= a.reach(d), "at {d} degrees the fart cost distance");
            d += 1.0;
        }
    }

    /// A gap wider than the best throw has no window at all, and that is the
    /// case `well_formed` refuses to ship.
    #[test]
    fn a_gap_nobody_can_clear_has_no_window() {
        let a = gap_of(100.0, 9.0);
        assert!(a.window().is_none());
        assert!(!a.clears(45.0));
    }

    /// Real lessons must satisfy both promises. This is the same sweep
    /// `well_formed` does, stated once on its own so a failure says "aiming"
    /// rather than being buried in the whole-shelf check.
    #[test]
    fn every_aiming_round_on_the_shelf_can_be_won_and_can_be_lost() {
        let mut seen = 0;
        let mut puffed = 0;
        // A fixed 30-day window used to be enough, but it was brittle: adding a
        // grown lesson bumps `POOL`, which reshuffles the day->lesson map, and a
        // 30-day window then happens to miss the one aiming lesson
        // (`adding-vectors`) -- a green test turning red on an unrelated add.
        // Scan a few whole cycles instead, the same `4 * POOL` idiom the kid
        // reachability test uses, so every grown lesson is certainly served and
        // the aiming round is certainly seen whatever `POOL` becomes.
        for day in 20_800..20_800 + 4 * crate::grown::POOL as i64 {
            for level in 1..=3u8 {
                let d = daily_at_attempt(day, level, 0);
                for l in [&d.kid, &d.grown] {
                    for r in &l.rounds {
                        if let Some(a) = &r.aim {
                            seen += 1;
                            if a.has_puff() {
                                // A fart round promises the opposite about
                                // aiming alone: it must NOT be enough.
                                puffed += 1;
                                assert!(
                                    a.furthest() < a.gap,
                                    "{}: a {:.2} m gap at {:.1} m/s can be crossed by aiming \
                                     alone, so the fart is decoration",
                                    l.slug,
                                    a.gap,
                                    a.speed
                                );
                                let best = a.best_puffed();
                                assert!(
                                    a.reach_puffed(best) > a.gap,
                                    "{}: the fart does not get across either",
                                    l.slug
                                );
                                assert!(
                                    best < 44.0,
                                    "{}: with the fart the best angle is {best:.1}, so there \
                                     is nothing to discover",
                                    l.slug
                                );
                                continue;
                            }
                            assert!(
                                a.gap <= a.furthest() * 0.85,
                                "{}: nothing clears a {:.2} m gap at {:.1} m/s",
                                l.slug,
                                a.gap,
                                a.speed
                            );
                            assert!(
                                !a.clears(AIM_LOW),
                                "{}: {AIM_LOW} degrees already clears it",
                                l.slug
                            );
                        }
                    }
                }
            }
        }
        assert!(seen > 0, "no aiming round was served in a month of lessons");
        assert!(puffed > 0, "no FART round was served in a month of lessons");
    }
}
