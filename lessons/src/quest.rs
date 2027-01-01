//! # quest -- a world to walk about in, with a rocket to build
//!
//! ## Why this replaced a console, and then replaced its own panels
//!
//! The first answer to the owner's rocket blueprint was a launch console: ten
//! sheets of paper, a fuel gauge and a number to tap on each one. He looked at
//! it and said, on 2026-12-31:
//!
//! > *"looking at it i have no idea what you built, i want something my kid can
//! > play like a game moving the character around and solving problems, its a
//! > list of reading long paragraph and clicking on no. on several screen"*
//!
//! So it became a world with a character you walk about it. He looked at that
//! the same day and said:
//!
//! > *"its better looks right, now needs the mechanic correct, instead of
//! > clicking it maybe moves around to get collect the number from the
//! > surroundings"*
//!
//! Right again, and the second miss is subtler than the first. Walking up to a
//! thing and having a panel open **is still clicking a number** -- the world
//! had become a corridor between five worksheets. The number was displayed
//! *near* a place instead of *being* something in it.
//!
//! ## The one mechanic
//!
//! There are no panels here. Every single thing in the world is either
//! something you **gather** by walking over it, or somewhere you **give** what
//! you are carrying by walking into it. That is the whole game, and every
//! piece of mathematics in it falls out of what the loose things are worth:
//!
//! | the thing | what each is worth | so the question is |
//! |---|---|---|
//! | stars strewn along the path | one | how many have I got |
//! | numbered cards on posts | their face | which ones make this |
//! | spare fins on the ground | one | how many **more** does it want |
//! | soda / vinegar / fart piles | 2 / 1 / 3-ish | reach the line, exactly |
//!
//! Nobody is asked a question. A thing wants six; you arrive with four; it
//! does not take them, and the four stay in your pocket. **A child who cannot
//! read can play all of it**, because the instruction is the shape of the
//! world.
//!
//! ### Gathering happens on the way, not at the end
//!
//! Everything a place asks for lies strewn between the *previous* place and
//! that one, which is why [`what_you_need_is_gathered_on_the_way`] exists.
//! The walk is not a corridor between puzzles; the walk **is** the puzzle.
//! Arriving with the wrong number is the interesting moment, and it costs
//! nothing but a stroll back.
//!
//! ## The rules this module exists to keep
//!
//! - **Nothing to read.** Every line a child is shown is one short sentence.
//!   [`a_child_is_never_shown_a_paragraph`] fails the build at 80 characters,
//!   because that is the complaint, and a rule nobody can breach by accident is
//!   the only kind that survives.
//! - **Everything asked for is lying about within reach**, provably:
//!   [`everything_a_place_asks_for_is_lying_in_the_world`].
//! - **Nothing is marked.** There is no right-answer tick anywhere here. A
//!   thing either takes what you brought or it does not.
//! - **No state you cannot get out of.** Piles never run out, and anything a
//!   place refuses stays in your pocket to be dropped.
//!
//! ## What Rust owns and what the page owns
//!
//! Rust owns **where every single thing lies**, **what each one is worth**, and
//! the guarantee that what is lying about can make what is asked for. The page
//! owns walking, drawing and animating, which have no mathematics in them to
//! get wrong.

use crate::day::Seed;

/// A place in the world that wants something brought to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The pointy bit.
    Nose,
    /// The tube.
    Body,
    /// The fins.
    Fins,
    /// The gas chamber: soda, vinegar, and -- because the owner asked for it in
    /// so many words -- a fart.
    Chamber,
    /// The launch pad, where the rocket is assembled and from which it goes.
    Pad,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Nose => "nose",
            Kind::Body => "body",
            Kind::Fins => "fins",
            Kind::Chamber => "chamber",
            Kind::Pad => "pad",
        }
    }

    /// Whether finishing this bolts a part onto the rocket.
    pub fn is_part(self) -> bool {
        matches!(self, Kind::Nose | Kind::Body | Kind::Fins)
    }
}

/// What kind of thing a pocket holds, and a place accepts.
///
/// A place takes only its own kind, so walking through a field of stars on the
/// way to the fins cannot accidentally satisfy the fins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Carry {
    Star,
    Card,
    Fin,
    Fuel,
    /// The launch pad wants nothing carried. It wants a finished rocket.
    Nothing,
}

impl Carry {
    pub fn key(self) -> &'static str {
        match self {
            Carry::Star => "star",
            Carry::Card => "card",
            Carry::Fin => "fin",
            Carry::Fuel => "fuel",
            Carry::Nothing => "nothing",
        }
    }
}

/// What a loose thing lying in the world looks like.
///
/// Appearance only. What it is *worth* is a field on the [`Item`], because the
/// same picture is worth different amounts on different days -- a soda scoop
/// is two on Monday and three on Tuesday, and that is the only thing making
/// the fuel a puzzle rather than a habit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Star,
    Card,
    Fin,
    Soda,
    Vinegar,
    Fart,
}

impl Look {
    pub fn key(self) -> &'static str {
        match self {
            Look::Star => "star",
            Look::Card => "card",
            Look::Fin => "fin",
            Look::Soda => "soda",
            Look::Vinegar => "vinegar",
            Look::Fart => "fart",
        }
    }

    /// Which pocket it goes into.
    pub fn carry(self) -> Carry {
        match self {
            Look::Star => Carry::Star,
            Look::Card => Carry::Card,
            Look::Fin => Carry::Fin,
            Look::Soda | Look::Vinegar | Look::Fart => Carry::Fuel,
        }
    }
}

/// One loose thing, lying somewhere in the world.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    /// How far along the world it lies, in metres.
    pub at: f64,
    /// How far off the ground, in metres. Stars hang in the air to be reached
    /// up for; fins lie flat.
    pub up: f64,
    pub look: Look,
    /// What it adds to the pocket.
    pub worth: u32,
    /// A pile never runs out, so a child cannot strand themselves by emptying
    /// the kitchen. A loose thing is gone once it is picked up -- until a
    /// place refuses a pocket, which puts every one of them back.
    pub pile: bool,
    /// Which lane of depth it lies in.
    pub lane: usize,
    /// Whether it sits on a ledge rather than on the floor.
    ///
    /// A thing on a ledge needs no `stop` flag: **landing on a platform is
    /// already a deliberate act**, so the choice of which card to take became
    /// the choice of which platform to jump to, which is a far better
    /// question than standing still on the right one.
    pub on_ledge: bool,
    /// Whether you have to **stop** on it to take it, rather than sweeping it
    /// up by walking over it.
    ///
    /// **This is not decoration, it is the difference between a game and a
    /// trap.** The cards lie directly on the only path to the body. If they
    /// were swept up on contact, walking to the body would collect all five
    /// whether you wanted them or not, and you would arrive over the target
    /// every single time with no route that avoids it. The same goes for the
    /// spare fins and for the kitchen piles.
    ///
    /// So: anything you are meant to *choose* is taken by standing on it, and
    /// only things you are meant to have **all** of come to you on contact.
    /// Which is the rule, and
    /// [`you_cannot_be_forced_to_pick_up_too_much`] is the proof.
    pub stop: bool,
    /// Which leg of the journey it belongs to -- the index of the place that
    /// wants it. The page dims everything that is not the job in hand, and
    /// guessing that from geometry is how a thing ends up dimmed on the one
    /// screen where it mattered.
    pub stage: usize,
}

// ---------------------------------------------------------------------------
// The ground, which is no longer flat
// ---------------------------------------------------------------------------
//
// *"The game needs up down arrow or wasd to move around space to fart and
// jump, the current is a 2d layout, lets try to bring the 3d aspect, for now
// jump across multiple platform to collect items"* -- the owner, 2026-12-31.
//
// So the world gains two axes it did not have. **Height**: things to collect
// sit on ledges you have to jump to. **Depth**: three lanes, changed with up
// and down, drawn in real perspective rather than faked with a shadow.
//
// Three lanes and not free movement, because a four-year-old steering in two
// dimensions while also jumping is a child who gets stuck in a corner. Three
// is enough for a world to have a behind and a front, and few enough that
// up-and-down is a choice rather than aiming.

/// How many lanes of depth the world has.
pub const LANES: usize = 3;

/// How far apart the lanes are, in metres of depth.
pub const LANE_DEPTH: f64 = 3.2;

/// Gravity here. Not Earth's: a real `g` with a child-sized jump gives a
/// floaty, slow hang that feels like the Moon before you have got to it.
/// Twenty makes a jump quick and definite.
pub const GRAVITY: f64 = 20.0;

/// How fast you leave the ground.
pub const JUMP: f64 = 7.4;

/// What one fart adds to your velocity, straight up.
///
/// **Adds to**, not sets -- which is the whole of [`physics::hop`] and the
/// reason a fart on the way up is worth more than one at the top.
pub const FART_PUSH: f64 = 4.6;

/// How many farts you get before your feet are on something again.
pub const FARTS: u32 = 2;

/// How fast you walk, in metres a second.
pub const WALK: f64 = 5.4;

/// The highest you can get above whatever you jumped from.
///
/// All the farts at the launch, because a push adds to velocity: letting them
/// all off at once while already moving fastest buys `(v0 + p)^2` of height
/// where saving one for the top buys only `v0^2 + p^2`. A child discovers
/// that by mashing the button, which is the right way to find it.
pub fn ceiling() -> f64 {
    let v = JUMP + FARTS as f64 * FART_PUSH;
    v * v / (2.0 * GRAVITY)
}

/// Somewhere to stand that is not the floor.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    /// Left edge, in metres along the world.
    pub at: f64,
    pub wide: f64,
    /// Height of the surface you stand on.
    pub top: f64,
    pub lane: usize,
}

impl Ledge {
    pub fn right(&self) -> f64 {
        self.at + self.wide
    }
    /// A good spot to stand, for working out whether you could jump from here.
    pub fn middle(&self) -> f64 {
        self.at + self.wide * 0.5
    }
}

/// Could somebody standing on `from` land on `to`?
///
/// Closed form, no simulation and no dependencies -- `lessons` has none and
/// never will. Vacuum ballistics, so the page's per-frame arithmetic and this
/// are the same two lines, and `web` cross-checks both against
/// [`physics::hop::Hop`], which is a completely separate implementation.
///
/// Rise to a height `dy` and come back down to it: with every fart spent at
/// the launch the upward speed is `v`, and the airtime to be back at `dy`
/// descending is the larger root of `v t - g t^2 / 2 = dy`. Multiply by
/// walking speed for how far along you got.
///
/// `None` from the floor means the floor, which runs the length of the world.
pub fn can_reach(from: Option<&Ledge>, to: &Ledge) -> bool {
    let (base, lane, left, right) = match from {
        Some(l) => (l.top, l.lane, l.at, l.right()),
        None => (0.0, to.lane, f64::NEG_INFINITY, f64::INFINITY),
    };
    // Lanes are changed by standing and stepping back, never mid-air, so a
    // jump stays in its own lane.
    if lane != to.lane {
        return false;
    }
    let dy = to.top - base;
    let v = JUMP + FARTS as f64 * FART_PUSH;
    let under = v * v - 2.0 * GRAVITY * dy;
    if under < 0.0 {
        return false; // not enough jump in the world to get that high
    }
    let airtime = (v + under.sqrt()) / GRAVITY;
    let span = WALK * airtime;
    gap_between(left, right, to) <= span
}

/// The horizontal distance between two ledges, zero when one is above the
/// other. Split out of [`can_reach`] because [`routes`] needs to compare
/// candidates by it.
fn gap_between(left: f64, right: f64, to: &Ledge) -> f64 {
    if to.at > right {
        to.at - right
    } else if to.right() < left {
        left - to.right()
    } else {
        0.0
    }
}

/// Which ledges can actually be got to, starting from the floor.
///
/// A breadth-first walk over "can you jump from here to there", which is the
/// only honest way to ask the question once ledges can be stepping stones to
/// other ledges. Returns one flag per ledge, in the order given.
pub fn reachable(ledges: &[Ledge]) -> Vec<bool> {
    routes(ledges).iter().map(Option::is_some).collect()
}

/// **The way up to each ledge, not merely whether there is one.**
///
/// The same breadth-first search as [`reachable`], keeping the step it came
/// from instead of throwing it away. `Some(None)` means *from the floor*;
/// `Some(Some(i))` means *by standing on ledge `i` first*; `None` means there
/// is no way up at all, which the tests forbid.
///
/// This exists because the alternative is worse. The play-through gate has to
/// get a child's hands onto every card, and the cards are on ledges -- so
/// something has to know which ledge to stand on to reach which. If that
/// something is the gate, then the rules of jumping live in two places, the
/// gate agrees with its own copy of them, and the day they drift the gate
/// reports a pass. **Whoever owns the rule owns the route.**
///
/// Breadth-first rather than depth-first on purpose: the route it finds is the
/// one with the fewest jumps, which is also the one a person would take.
pub fn routes(ledges: &[Ledge]) -> Vec<Option<Option<usize>>> {
    let mut from: Vec<Option<Option<usize>>> = vec![None; ledges.len()];
    // Everything one hop from the floor.
    let mut frontier: Vec<usize> = Vec::new();
    for (i, l) in ledges.iter().enumerate() {
        if can_reach(None, l) {
            from[i] = Some(None);
            frontier.push(i);
        }
    }
    // Then outwards a hop at a time, and **among the steps that could make
    // this hop, the one standing nearest underneath.**
    //
    // That tie-break is not cosmetic. A stacked shelf is built with a bare
    // step directly below it and nothing on that step, precisely so there is
    // somewhere to stand on the way up. Breaking the tie by array order
    // instead picked a *different* ledge two metres to the left -- one with a
    // card lying on it -- so the route to the high card went over the low
    // card, and landing on a two-metre shelf without touching the thing in
    // the middle of it is a coin toss. The play-through gate found it; it
    // would have been a child arriving at the body with one card too many and
    // no idea why.
    //
    // It is also simply the route a person would take: you jump from the
    // thing underneath, not from the thing across the way.
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for j in 0..ledges.len() {
            if from[j].is_some() {
                continue;
            }
            let mut best: Option<(f64, usize)> = None;
            for &i in &frontier {
                if !can_reach(Some(&ledges[i]), &ledges[j]) {
                    continue;
                }
                let gap = gap_between(ledges[i].at, ledges[i].right(), &ledges[j]);
                if best.is_none_or(|(g, _)| gap < g) {
                    best = Some((gap, i));
                }
            }
            if let Some((_, i)) = best {
                from[j] = Some(Some(i));
                next.push(j);
            }
        }
        frontier = next;
    }
    from
}

/// **A barrier across the road, and the place that opens it.**
///
/// The owner, 1 January 2027:
///
/// > *"its still not on a stage where the kid could understand what to do,
/// > even i have to look around, so lets make it more obvious and also on the
/// > same point lets enable the next path only after the current work is
/// > resolved"*
///
/// He is right, and the two halves of that are one idea. A child who can see
/// seventy metres of world with fifteen things strewn over it has not been
/// given a choice, they have been given a search. Shut the road after each
/// place and the question collapses to *what is in front of me* -- which is
/// the only question a four-year-old can hold.
///
/// It also makes the world teachable rather than merely solvable. A gate is a
/// thing a child already understands: it is shut, something opens it, and the
/// something is the job they are standing in front of.
///
/// The invariant that makes this safe is
/// [`nothing_you_need_is_behind_a_locked_gate`]: everything a place asks for
/// lies on the near side of the gate that place opens. Without it, a shut gate
/// is not a lesson, it is a soft-lock.
#[derive(Clone, Debug)]
pub struct Gate {
    /// Where the barrier stands.
    pub at: f64,
    /// Which place, by index, has to be finished before it lifts.
    pub after: usize,
}

/// How much room the gate needs on the far side of a place, in metres.
///
/// Whatever the next leg wants has to begin past the barrier, or a child can
/// see the next thing to fetch from the wrong side of a shut gate -- which is
/// precisely the "look around and wonder" the gates exist to remove.
pub const PAST_GATE: f64 = 2.0;

/// How far past a place its gate stands, in metres.
///
/// Far enough that the gate is not drawn through the thing it guards, close
/// enough that the two read as one idea: *finish this, pass here*.
pub const GATE_PAST: f64 = 2.6;

/// How close you have to be to pick a thing up, in metres.
///
/// **This belongs here and not in the page**, because it is the number that
/// decides whether a landing spot is clear: a ledge used as a stepping stone
/// to another must have somewhere to stand further than this from anything
/// lying on it, or the route to the high card forces you to take the low one
/// and a level that was proved finishable is not.
/// [`every_step_has_somewhere_clear_to_land`] is that claim, and it is made
/// with this number.
pub const GRAB: f64 = 0.55;

/// How far up a child can reach, in metres.
///
/// Nothing is ever placed above this, which is what
/// [`nothing_is_hung_out_of_reach`] insists on. A star you can see and cannot
/// have is the cruellest thing in a children's game.
pub const REACH: f64 = 2.7;

/// The least space between two loose things of the same pocket, in metres.
///
/// **This is what makes counting countable.** Nine stars crammed into six
/// metres are swept up two at a time by a child who never sees them as nine
/// separate things, and the number is gone. Everything is placed far enough
/// apart that walking over one picks up exactly one, and the stretch a place's
/// things lie along is as long as its count needs it to be -- so a world that
/// wants nine stars is a longer walk than one that wants three.
pub const APART: f64 = 1.25;

/// Piles stand further apart still, because a scoop is a decision.
pub const PILE_APART: f64 = 2.5;

/// Clear ground at each end of a stretch, so nothing sits on top of a place.
pub const CLEAR: f64 = 2.2;

/// How much each place's spot is nudged off the tidy grid, in metres.
pub const WOBBLE: f64 = 1.0;

/// How long a gap has to be to hold `n` things `apart` metres apart.
///
/// Both ends are nudged by up to [`WOBBLE`], and the nudges can go opposite
/// ways, so the gap has to carry `2 * WOBBLE` of slack or the stretch between
/// two places can come out shorter than the things strewn along it need. The
/// first draft left that out and
/// [`loose_things_stay_a_stride_apart`] caught two stars 0.81m apart.
fn stretch(n: usize, apart: f64) -> f64 {
    CLEAR * 2.0 + WOBBLE * 2.0 + apart * n as f64
}

/// How tall a person is drawn, in metres. The same figure `flap.js` uses, so
/// the two games are the same size of world.
pub const TALL: f64 = 1.8;

/// The fuel, and the three things that go into it.
///
/// **Vinegar is always worth one.** Not for flavour: it is what guarantees
/// every target can be reached, from any total below it, without a search.
/// With a 1 in the set there is no arrangement of scoops that can strand a
/// child above zero and below the line, which is the whole of the solvability
/// proof and is why it is a rule rather than a roll of the dice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recipe {
    /// Where the line on the tank is.
    pub target: u32,
    /// A spoon of baking soda.
    pub soda: u32,
    /// A splash of vinegar. Always 1.
    pub vinegar: u32,
    /// A fart. Worth the most, which is the joke and also the trap.
    pub fart: u32,
}

impl Recipe {
    /// The fewest scoops that reach the line exactly.
    ///
    /// Used by the tests to insist a mix is worth doing: a target you can hit
    /// in one scoop is a button, not a puzzle.
    pub fn fewest(&self) -> u32 {
        let mut best = u32::MAX;
        for f in 0..=self.target / self.fart.max(1) {
            for s in 0..=self.target / self.soda.max(1) {
                let got = f * self.fart + s * self.soda;
                if got > self.target {
                    break;
                }
                let v = self.target - got; // vinegar is 1, so this always closes
                best = best.min(f + s + v);
            }
        }
        best
    }
}

/// A place standing in the world, waiting to be brought something.
#[derive(Clone, Debug)]
pub struct Prop {
    /// How far along the world it stands, in metres.
    pub at: f64,
    pub kind: Kind,
    /// What it is, in two or three words. Shown on a label above it.
    pub name: String,
    /// The one line a child is shown. One sentence, on the label.
    pub say: String,
    /// The only pocket it will accept.
    pub takes: Carry,
    /// The total it accepts. Not "at least": exactly, because arriving with
    /// too many is the moment worth having.
    pub wants: u32,
    /// Which lane it stands in. Every place is in the middle lane, so the
    /// spine of the quest is a straight walk and the depth is where the
    /// gathering happens -- a child who never presses up or down can still
    /// see every place there is.
    pub lane: usize,
    /// How many are already fitted, for a place that shows its own progress.
    /// The fins come with some on, so the question is *how many more*.
    pub fitted: u32,
    /// Whether it **accumulates** what it is given instead of wanting the whole
    /// amount in one go.
    ///
    /// Only the gas chamber does. Every other place wants its total carried up
    /// in one armful, because "bring me six" is one idea; the chamber is the
    /// one place where part of an answer means something, and where going over
    /// is the interesting failure. Keeping it a field rather than letting the
    /// page test `takes == "fuel"` means the rule is Rust's, which is the rule
    /// about rules.
    pub fills: bool,
}

/// The Moon, hanging in the sky where it can be seen from anywhere.
#[derive(Clone, Copy, Debug)]
pub struct Moon {
    /// Where across the sky, as a fraction of the screen, so it stays put as
    /// the world scrolls past. A Moon that slid by at walking pace would be a
    /// lamp post.
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// The whole world.
#[derive(Clone, Debug)]
pub struct Quest {
    pub slug: String,
    pub title: String,
    /// How wide the world is, in metres.
    pub width: f64,
    /// Where the character is standing when it opens.
    pub start: f64,
    pub moon: Moon,
    pub props: Vec<Prop>,
    /// Everything loose, in the order it lies along the world.
    pub items: Vec<Item>,
    /// Somewhere to stand that is not the floor.
    pub ledges: Vec<Ledge>,
    /// The barriers, in order along the world. See [`Gate`].
    pub gates: Vec<Gate>,
    pub fuel: Recipe,
    /// The character, ready for `cutoutGroup`. Theirs if they have made one.
    pub who: String,
}

/// Strew `n` things between `lo` and `hi`, spaced out and slightly uneven.
///
/// Evenly spaced would look placed. The wobble is a *twelfth* of a step and
/// not a quarter, which matters: a step is only [`APART`] long in the tightest
/// case, so a bigger wobble could close two things to within a single stride
/// and cost a child the count. At a twelfth the worst gap is still
/// `0.76 * step`, which [`loose_things_stay_a_stride_apart`] checks against
/// every world rather than trusting this arithmetic.
fn strew(s: &mut Seed, lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(n);
    if n == 0 {
        return out;
    }
    let step = (hi - lo) / n as f64;
    for i in 0..n {
        let wobble = s.between(-12, 12) as f64 / 100.0 * step;
        out.push(lo + step * (i as f64 + 0.5) + wobble);
    }
    out
}

/// The world for a day.
pub fn quest(day: i64, attempt: u32, who: String) -> Quest {
    let mut s = Seed::new(crate::day::mix(
        (day as u64) ^ u64::from(attempt).wrapping_mul(0x51_7C_C1_B7),
    ));

    // ---- what each place asks for -------------------------------------
    //
    // Asked for first, because it is what the world has to be long enough to
    // hold. A world that wants nine stars is a longer walk than one that wants
    // three, and that is the right way round: the gathering is the game, so
    // more to gather is more game, not a tighter heap.

    let stars = s.between(3, 9) as u32;

    let target = s.between(5, 9) as u32;
    let a = s.between(1, (target - 1) as i64) as u32;
    let mut faces = vec![a, target - a];
    while faces.len() < 5 {
        // Never a card that is the whole answer by itself: one pickup is not a
        // sum. See `no_single_card_is_the_whole_answer`.
        let f = s.between(1, 9) as u32;
        if f != target {
            faces.push(f);
        }
    }
    let order = s.order(faces.len());
    let faces: Vec<u32> = order.iter().map(|i| faces[*i]).collect();

    let needs = s.pick(&[3u32, 4, 4, 6]);
    let fitted = s.between(1, (needs - 1) as i64) as u32;
    let more = needs - fitted;
    // Spares, so that "how many more" is a question and not a sweep.
    let fins_about = more + s.between(1, 2) as u32;

    let fuel = Recipe {
        target: s.between(7, 14) as u32,
        soda: s.pick(&[2u32, 2, 3]),
        vinegar: 1,
        fart: s.pick(&[3u32, 4, 5]),
    };

    // ---- five places, as far apart as their gathering needs -----------

    let start = 1.0;
    let gaps = [
        // The first leg also carries `start`, because you begin standing on it
        // rather than at zero.
        stretch(stars as usize, APART).max(12.0) + start,
        // Every leg but the first now begins on the far side of a gate, so
        // each needs that much more room -- `stretch` sizes the span things
        // are strewn over, and `PAST_GATE` is taken off the front of it.
        stretch(faces.len(), 1.8).max(13.0) + PAST_GATE,
        stretch(fins_about as usize, APART).max(13.0) + PAST_GATE,
        stretch(3, PILE_APART).max(13.0) + PAST_GATE,
        // Nothing to gather on the last leg: you are carrying a rocket.
        9.0,
    ];
    let mut at = Vec::new();
    let mut x = 0.0;
    for g in gaps {
        let wobble = s.between(-10, 10) as f64 / 10.0 * WOBBLE;
        x += g;
        at.push(x + wobble);
    }
    let width = at[4] + 9.0;

    // ---- and where it all lies ----------------------------------------
    //
    // Between the place before it and the place itself, so it is gathered on
    // the way there.

    let mut items: Vec<Item> = Vec::new();
    let mut ledges: Vec<Ledge> = Vec::new();
    let roof = ceiling();

    // **The stars teach the jump.** They float in the middle lane along the
    // opening walk, at heights that climb past standing reach, so the first
    // one out of arm's way asks for a hop and nothing worse happens than
    // missing it. There are exactly as many as the nose cone wants, so they
    // are swept up on contact and no amount of flailing collects the wrong
    // number.
    for (i, x) in strew(&mut s, start + CLEAR, at[0] - CLEAR, stars as usize)
        .into_iter()
        .enumerate()
    {
        let up = 1.1 + (i % 5) as f64 * 0.75 + s.between(0, 25) as f64 / 100.0;
        items.push(Item {
            at: x,
            up,
            lane: 1,
            on_ledge: false,
            stage: 0,
            look: Look::Star,
            worth: 1,
            pile: false,
            stop: false,
        });
    }

    // **A card on a ledge is a better question than a card on a post.**
    //
    // Standing still on the right one was the old way of choosing, and it was
    // a tap with extra steps. Put each card on its own platform and choosing
    // which two make seven becomes choosing which two platforms to jump to --
    // the arithmetic is the route. Nothing needs a `stop` flag up here,
    // because landing somewhere is already deliberate.
    let card_spots = strew(&mut s, at[0] + CLEAR + PAST_GATE, at[1] - CLEAR, faces.len());
    for (i, (x, face)) in card_spots.into_iter().zip(faces.iter()).enumerate() {
        let lane = [1usize, 0, 1, 2, 1][i % 5];
        // Every third one is stacked above its neighbour and out of reach of
        // the floor, so getting to it means using the lower one as a step.
        // That is the case `reachable` exists to check, and the only reason a
        // breadth-first search is worth writing.
        let high = i % 3 == 2;
        let top = if high {
            roof + 1.0 + s.between(0, 15) as f64 / 10.0
        } else {
            1.9 + s.between(0, 28) as f64 / 10.0
        };
        if high {
            // The step up to it, directly below and inside the jump.
            ledges.push(Ledge { at: x - 1.5, wide: 3.0, top: top - roof * 0.62, lane });
        }
        ledges.push(Ledge { at: x - 1.1, wide: 2.2, top, lane });
        items.push(Item {
            at: x,
            up: top + 0.42,
            lane,
            on_ledge: true,
            stage: 1,
            look: Look::Card,
            worth: *face,
            pile: false,
            // **Taken on purpose, never swept up.** A card is a number you
            // are choosing, and a number that lands in your arms because you
            // walked underneath it is not a choice. The lowest ledges sit
            // around two metres, well inside the 2.7m a child can reach, so
            // without this a walk down the world collects half the deck --
            // which is what the play-through gate found.
            stop: true,
        });
    }

    // The spare fins lie on ledges too, spread across the lanes, so "how many
    // more" is answered by deciding how many platforms to visit.
    for (i, x) in strew(&mut s, at[1] + CLEAR + PAST_GATE, at[2] - CLEAR, fins_about as usize)
        .into_iter()
        .enumerate()
    {
        let lane = [0usize, 1, 2, 1, 0, 2, 1][i % 7];
        let top = 1.8 + (i % 3) as f64 * 1.1 + s.between(0, 20) as f64 / 10.0;
        ledges.push(Ledge { at: x - 1.0, wide: 2.0, top, lane });
        items.push(Item {
            at: x,
            up: top + 0.22,
            lane,
            on_ledge: true,
            stage: 2,
            look: Look::Fin,
            worth: 1,
            pile: false,
            // Taken on purpose, never swept up, for the same reason as the
            // cards. The lowest fin shelves sit around 2.5m and a child
            // reaches [`REACH`] = 2.7m, so without this, walking to the fins
            // to hand over two collects a third on the way and the fins refuse
            // the armful. The play-through gate found exactly that.
            stop: true,
        });
    }

    // The kitchen stays on the floor, in the middle lane. Filling a tank is
    // already a matter of counting trips; making each trip a jump as well
    // would turn arithmetic into an obstacle course.
    let kitchen = strew(&mut s, at[2] + CLEAR + PAST_GATE, at[3] - CLEAR, 3);
    for (x, (look, worth)) in kitchen.into_iter().zip([
        (Look::Soda, fuel.soda),
        (Look::Vinegar, fuel.vinegar),
        (Look::Fart, fuel.fart),
    ]) {
        items.push(Item {
            at: x,
            up: 0.0,
            lane: 1,
            on_ledge: false,
            stage: 3,
            look,
            worth,
            pile: true,
            stop: true,
        });
    }

    items.sort_by(|p, q| p.at.partial_cmp(&q.at).unwrap());
    ledges.sort_by(|p, q| p.at.partial_cmp(&q.at).unwrap());

    // **One barrier after each place, opened by that place.**
    //
    // Not after the launch pad: there is nothing past it but the sky. See
    // [`Gate`] for why the road is shut at all.
    let gates: Vec<Gate> =
        (0..4).map(|k| Gate { at: at[k] + GATE_PAST, after: k }).collect();

    let props = vec![
        Prop {
            at: at[0],
            kind: Kind::Nose,
            name: "the nose cone".into(),
            say: format!("Bring me {stars} stars!"),
            takes: Carry::Star,
            lane: 1,
            wants: stars,
            fitted: 0,
            fills: false,
        },
        Prop {
            at: at[1],
            kind: Kind::Body,
            name: "the body".into(),
            say: format!("Bring me cards that make {target}!"),
            takes: Carry::Card,
            lane: 1,
            wants: target,
            fitted: 0,
            fills: false,
        },
        Prop {
            at: at[2],
            kind: Kind::Fins,
            name: "the fins".into(),
            say: format!("{fitted} on \u{2014} bring {more} more!"),
            takes: Carry::Fin,
            lane: 1,
            wants: more,
            fitted,
            fills: false,
        },
        Prop {
            at: at[3],
            kind: Kind::Chamber,
            name: "the gas chamber".into(),
            say: format!("Fill me to {} \u{2014} do not go over!", fuel.target),
            takes: Carry::Fuel,
            lane: 1,
            wants: fuel.target,
            fitted: 0,
            fills: true,
        },
        Prop {
            at: at[4],
            kind: Kind::Pad,
            name: "the launch pad".into(),
            say: "Everything on \u{2014} press me!".into(),
            takes: Carry::Nothing,
            lane: 1,
            wants: 0,
            fitted: 0,
            fills: false,
        },
    ];

    Quest {
        slug: "mission".into(),
        title: "Get to the Moon".into(),
        width,
        start,
        moon: Moon { x: 0.80, y: 0.17, r: 0.075 },
        props,
        items,
        ledges,
        gates,
        fuel,
        who,
    }
}

// --------------------------------------------------------------------------
// The JSON the page reads.
// --------------------------------------------------------------------------

impl Quest {
    pub fn json(&self) -> String {
        let mut out = String::with_capacity(8192);
        out.push('{');
        crate::quote("slug", &mut out);
        out.push(':');
        crate::quote(&self.slug, &mut out);
        out.push(',');
        crate::quote("title", &mut out);
        out.push(':');
        crate::quote(&self.title, &mut out);
        out.push_str(&format!(
            ",\"width\":{:.3},\"start\":{:.3},\"tall\":{TALL:.3},\"reach\":{REACH:.3}",
            self.width, self.start
        ));
        // The constants the page moves by. Sent rather than copied into the
        // script, because a jump the page computes differently from the jump
        // Rust proved the level against is a level that is provably playable
        // and actually is not.
        out.push_str(&format!(
            ",\"move\":{{\"g\":{GRAVITY:.4},\"jump\":{JUMP:.4},\"fart\":{FART_PUSH:.4},\"farts\":{FARTS},\"walk\":{WALK:.4},\"lanes\":{LANES},\"laneDepth\":{LANE_DEPTH:.4},\"grab\":{GRAB:.4},\"ceiling\":{:.4}}}",
            ceiling()
        ));
        out.push_str(&format!(
            ",\"moon\":{{\"x\":{:.4},\"y\":{:.4},\"r\":{:.4}}}",
            self.moon.x, self.moon.y, self.moon.r
        ));
        out.push_str(&format!(
            ",\"fuel\":{{\"target\":{},\"soda\":{},\"vinegar\":{},\"fart\":{}}}",
            self.fuel.target, self.fuel.soda, self.fuel.vinegar, self.fuel.fart
        ));
        out.push_str(",\"props\":[");
        for (i, p) in self.props.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('{');
            crate::quote("kind", &mut out);
            out.push(':');
            crate::quote(p.kind.key(), &mut out);
            out.push(',');
            crate::quote("name", &mut out);
            out.push(':');
            crate::quote(&p.name, &mut out);
            out.push(',');
            crate::quote("say", &mut out);
            out.push(':');
            crate::quote(&p.say, &mut out);
            out.push(',');
            crate::quote("takes", &mut out);
            out.push(':');
            crate::quote(p.takes.key(), &mut out);
            out.push_str(&format!(
                ",\"at\":{:.3},\"lane\":{},\"wants\":{},\"fitted\":{},\"fills\":{},\"part\":",
                p.at, p.lane, p.wants, p.fitted, p.fills
            ));
            out.push_str(if p.kind.is_part() { "true" } else { "false" });
            out.push('}');
        }
        out.push_str("],\"items\":[");
        for (i, it) in self.items.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('{');
            crate::quote("look", &mut out);
            out.push(':');
            crate::quote(it.look.key(), &mut out);
            out.push(',');
            crate::quote("pocket", &mut out);
            out.push(':');
            crate::quote(it.look.carry().key(), &mut out);
            out.push_str(&format!(
                ",\"at\":{:.3},\"up\":{:.3},\"lane\":{},\"worth\":{},\"pile\":{},\"onLedge\":{},\"stage\":{},\"stop\":",
                it.at, it.up, it.lane, it.worth, it.pile, it.on_ledge, it.stage
            ));
            out.push_str(if it.stop { "true" } else { "false" });
            out.push('}');
        }
        out.push_str("],\"ledges\":[");
        // `from` is the route up: -1 for the floor, else the ledge to stand on
        // first. Computed here rather than in the page, because the rule that
        // decides it is here. See [`routes`].
        let from = routes(&self.ledges);
        for (i, l) in self.ledges.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let step: i64 = match from[i] {
                Some(Some(j)) => j as i64,
                _ => -1,
            };
            out.push_str(&format!(
                "{{\"at\":{:.3},\"wide\":{:.3},\"top\":{:.3},\"lane\":{},\"from\":{step}}}",
                l.at, l.wide, l.top, l.lane
            ));
        }
        out.push_str("],\"gates\":[");
        for (i, g) in self.gates.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("{{\"at\":{:.3},\"after\":{}}}", g.at, g.after));
        }
        out.push_str("],\"who\":");
        out.push_str(&self.who);
        out.push('}');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAYS: i64 = 3000;

    fn every_quest() -> impl Iterator<Item = Quest> {
        (0..DAYS).flat_map(|d| (0..3).map(move |a| quest(d, a, "{}".into())))
    }

    fn of(q: &Quest, c: Carry) -> Vec<Item> {
        q.items.iter().copied().filter(|i| i.look.carry() == c).collect()
    }

    /// **The complaint, as a build failure.**
    ///
    /// *"its a list of reading long paragraph"* -- 2026-12-31. Eighty
    /// characters is about one spoken sentence. The number matters less than
    /// that the rule cannot be breached by accident: the next person to add a
    /// place here, including me next week, cannot quietly write a paragraph
    /// into it.
    #[test]
    fn a_child_is_never_shown_a_paragraph() {
        for q in every_quest() {
            for p in &q.props {
                assert!(
                    p.say.len() <= 80,
                    "{} says {} characters: {:?}",
                    p.name,
                    p.say.len(),
                    p.say
                );
                assert_eq!(
                    p.say.matches(". ").count(),
                    0,
                    "{} says more than one sentence: {:?}",
                    p.name,
                    p.say
                );
                assert!(p.name.len() <= 24, "{:?} is a long name for a label", p.name);
            }
        }
    }

    /// Nothing in the world passes judgement on anybody.
    #[test]
    fn nothing_in_the_world_tells_a_child_they_are_wrong() {
        for q in every_quest().take(300) {
            for p in &q.props {
                let low = p.say.to_lowercase();
                for banned in ["correct", "wrong", "well done", "try again", "answer"] {
                    assert!(!low.contains(banned), "{:?} contains {banned:?}", p.say);
                }
            }
        }
    }

    /// **The solvability proof, and the reason this file can be trusted.**
    ///
    /// For every place, the things actually lying in the world for its pocket
    /// can be made to total exactly what it asks for. Counting and fins are a
    /// matter of having enough; the body needs a genuine subset sum; the
    /// chamber is closed by the vinegar being worth one.
    #[test]
    fn everything_a_place_asks_for_is_lying_in_the_world() {
        for q in every_quest() {
            for p in &q.props {
                let have = of(&q, p.takes);
                match p.takes {
                    Carry::Nothing => assert_eq!(p.wants, 0),
                    Carry::Star | Carry::Fin => {
                        let total: u32 = have.iter().map(|i| i.worth).sum();
                        assert!(
                            total >= p.wants,
                            "{} wants {} and only {total} are lying about",
                            p.name,
                            p.wants
                        );
                    }
                    Carry::Card => {
                        // Can some subset of the faces make the target exactly?
                        let mut reach = vec![false; p.wants as usize + 1];
                        reach[0] = true;
                        for it in &have {
                            for t in (it.worth..=p.wants).rev() {
                                if reach[(t - it.worth) as usize] {
                                    reach[t as usize] = true;
                                }
                            }
                        }
                        assert!(
                            reach[p.wants as usize],
                            "no cards in {:?} make {}",
                            have.iter().map(|i| i.worth).collect::<Vec<_>>(),
                            p.wants
                        );
                    }
                    Carry::Fuel => {
                        assert!(
                            have.iter().any(|i| i.worth == 1 && i.pile),
                            "the chamber can be overshot with no way back down"
                        );
                    }
                }
            }
        }
    }

    /// **The mechanic, as an invariant.**
    ///
    /// *"instead of clicking it maybe moves around to get collect the number
    /// from the surroundings"* -- 2026-12-31. Everything a place asks for lies
    /// between the place before it and that place, so a child gathers while
    /// walking towards it and never has to be sent back for something they
    /// could not have known about.
    #[test]
    fn what_you_need_is_gathered_on_the_way() {
        for q in every_quest() {
            for (n, p) in q.props.iter().enumerate() {
                if p.takes == Carry::Nothing {
                    continue;
                }
                let behind = if n == 0 { q.start } else { q.props[n - 1].at };
                for it in of(&q, p.takes) {
                    assert!(
                        it.at > behind && it.at < p.at,
                        "a {} at {:.1} is not on the way to {} at {:.1} (from {:.1})",
                        it.look.key(),
                        it.at,
                        p.name,
                        p.at,
                        behind
                    );
                }
            }
        }
    }

    /// **No world may force a child into a mistake.**
    ///
    /// The things that come to you on contact lie on the only path there is,
    /// so you cannot decline them. If they add up to more than the place
    /// wants, then every route arrives over the target and the game is a trap
    /// with no winning move -- which is exactly what an earlier draft of this
    /// file was, because the five cards lie directly across the walk to the
    /// body and were all swept up on the way.
    ///
    /// Anything there are spares of therefore has to be taken by standing on
    /// it. This test does not take that on trust: it adds up what is actually
    /// unavoidable in every world and checks it against what is actually
    /// asked.
    #[test]
    fn you_cannot_be_forced_to_pick_up_too_much() {
        for q in every_quest() {
            for p in &q.props {
                if p.takes == Carry::Nothing {
                    continue;
                }
                // **What can be swept up against your will.**
                //
                // This test used to exempt anything on a ledge, on the
                // reasoning that "a jump is a decision". That reasoning was
                // wrong and the gate proved it: the lowest ledges sit around
                // two metres and a child reaches [`REACH`] = 2.7m, so walking
                // along the floor underneath a low ledge takes what is on it
                // without jumping at all. Height is only a decision when it is
                // higher than your arms.
                //
                // So the exemption is now about reach rather than about
                // ledges, which is what it should have said all along.
                let forced: u32 = of(&q, p.takes)
                    .iter()
                    .filter(|i| {
                        !i.stop && i.lane == p.lane && i.at < p.at && i.up <= REACH
                    })
                    .map(|i| i.worth)
                    .sum();
                assert!(
                    forced <= p.wants,
                    "{} wants {} and the walk to it sweeps up {forced} whether you like it or not",
                    p.name,
                    p.wants
                );
            }
        }
    }

    /// **What a place wants can actually be brought to it.**
    ///
    /// [`you_cannot_be_forced_to_pick_up_too_much`] says the unavoidable sweep
    /// does not by itself overshoot. That is necessary and it is not enough:
    /// what matters is whether the sweep can be *topped up* to exactly what is
    /// wanted out of the things you are free to leave alone.
    ///
    /// The distinction is not academic. The fins once wanted two, four lay
    /// about, and one of those four sat at 2.52m -- inside a child's 2.7m
    /// reach -- directly on the path. One forced fin against two wanted passes
    /// the older test. It is still a level you can fail by walking in a
    /// straight line, and whether it is a level you can *win* depends on
    /// whether 2 - 1 = 1 can be made from the remaining three. Here it can;
    /// the point is that nothing was checking.
    ///
    /// Piles are left out: a pile is scooped as many times as you like, so
    /// "which subset" is the wrong question for fuel.
    /// [`the_tank_is_worth_filling_and_can_always_be_closed`] asks the right
    /// one.
    #[test]
    fn what_a_place_wants_can_be_brought_exactly() {
        for q in every_quest() {
            for p in &q.props {
                if p.takes == Carry::Nothing || p.fills {
                    continue;
                }
                let here = of(&q, p.takes);
                // Swept up whether you like it or not: loose, within reach,
                // in the lane you walk down, before you get there.
                let forced: u32 = here
                    .iter()
                    .filter(|i| !i.stop && !i.pile && i.lane == p.lane && i.at < p.at && i.up <= REACH)
                    .map(|i| i.worth)
                    .sum();
                assert!(
                    forced <= p.wants,
                    "{} wants {} and {forced} arrive unasked",
                    p.name,
                    p.wants
                );
                let short = p.wants - forced;
                if short == 0 {
                    continue;
                }
                // Everything you could choose to add.
                let free: Vec<u32> = here
                    .iter()
                    .filter(|i| !(!i.stop && !i.pile && i.lane == p.lane && i.at < p.at && i.up <= REACH))
                    .filter(|i| !i.pile)
                    .map(|i| i.worth)
                    .collect();
                let mut can = vec![false; (short + 1) as usize];
                can[0] = true;
                for w in &free {
                    for t in (*w..=short).rev() {
                        if can[(t - w) as usize] {
                            can[t as usize] = true;
                        }
                    }
                }
                assert!(
                    can[short as usize],
                    "{} wants {}, {forced} arrive unasked, and no choice of {free:?} makes up \\
                     the remaining {short}",
                    p.name,
                    p.wants
                );
            }
        }
    }

    /// **Every stepping stone has somewhere clear to land on it.**
    ///
    /// This is the bug the play-through gate found on its first run with
    /// height in the world, and it is a good one. The route up to the high
    /// card goes via a lower ledge -- and that lower ledge has a card lying on
    /// it. Land in the middle of it and you pick up a card you did not want,
    /// carry it to the body along with the two you did, and the body refuses
    /// the armful. **The level was provably finishable and was not finishable**,
    /// because the proof was about where things are and the problem was about
    /// where you have to stand to get past them.
    ///
    /// The fix is not to move the card; it is to insist there is room beside
    /// it. A ledge you have to cross must have a stretch of at least
    /// [`GRAB`] clear of everything lying on it, so a player -- and the gate --
    /// can land to one side and walk on.
    ///
    /// Note what this does *not* say: it does not say the clear spot is
    /// obvious, or that a child will find it first time. Landing on the card
    /// and watching the body refuse the armful is a perfectly good way to
    /// learn what went wrong. It says only that the game is winnable by
    /// somebody who has worked that out.
    #[test]
    fn every_step_has_somewhere_clear_to_land() {
        for q in every_quest() {
            let from = routes(&q.ledges);
            // Which ledges are crossed on the way to somewhere else.
            let mut stepped = vec![false; q.ledges.len()];
            for r in from.iter().flatten().flatten() {
                stepped[*r] = true;
            }
            for (i, l) in q.ledges.iter().enumerate() {
                if !stepped[i] {
                    continue;
                }
                // Everything sitting on this ledge, by where it is along it.
                let on: Vec<f64> = q
                    .items
                    .iter()
                    .filter(|it| {
                        it.on_ledge
                            && it.lane == l.lane
                            && it.at >= l.at - 0.3
                            && it.at <= l.right() + 0.3
                            && (it.up - l.top).abs() < 1.0
                    })
                    .map(|it| it.at)
                    .collect();
                assert!(
                    on.is_empty(),
                    "ledge {i} at {:.2}m is {:.1}m wide, is crossed on the way up, and has \
                     {} thing(s) lying on it at {on:?} -- landing on a shelf that narrow \
                     without touching what is in the middle of it is a coin toss, and losing \
                     the toss means arriving at a place with one too many and no idea why",
                    l.at,
                    l.wide,
                    on.len()
                );
            }
        }
    }

    /// **Nothing you need is behind a locked gate.**
    ///
    /// This is the one claim that turns a shut road from a lesson into a
    /// soft-lock if it is wrong, and it cannot be checked by looking at the
    /// screen: a child who cannot finish the nose cone because the ninth star
    /// is on the wrong side of a barrier has no way to tell you that, and
    /// neither has anybody testing it who already knows where the stars are.
    ///
    /// So: for every gate, everything belonging to the leg it closes lies on
    /// the near side of it, the place that opens it is on the near side of it,
    /// and everything belonging to a later leg is on the far side. The last
    /// point matters as much as the first -- a thing you can *see* through a
    /// shut gate and cannot reach is exactly the "look around and wonder" the
    /// gates were added to remove.
    #[test]
    fn nothing_you_need_is_behind_a_locked_gate() {
        for q in every_quest() {
            assert_eq!(q.gates.len(), q.props.len() - 1, "one gate after each place but the last");
            for (k, g) in q.gates.iter().enumerate() {
                assert_eq!(g.after, k, "gates are in the order they are passed");
                let place = &q.props[g.after];
                assert!(
                    place.at < g.at,
                    "{} stands at {:.2}m and its own gate is at {:.2}m, in front of it",
                    place.name,
                    place.at,
                    g.at
                );
                for it in &q.items {
                    if it.stage <= g.after {
                        assert!(
                            it.at < g.at,
                            "a {} for {} lies at {:.2}m, past the gate at {:.2}m that it opens",
                            it.look.key(),
                            q.props[it.stage].name,
                            it.at,
                            g.at
                        );
                    } else {
                        assert!(
                            it.at > g.at,
                            "a {} for later lies at {:.2}m, in front of the gate at {:.2}m -- \
                             visible and unreachable is worse than hidden",
                            it.look.key(),
                            it.at,
                            g.at
                        );
                    }
                }
            }
            // The gates march forward, and every one of them is inside the
            // world rather than past the end of it.
            for w in q.gates.windows(2) {
                assert!(w[0].at < w[1].at, "two gates out of order");
            }
            if let Some(last) = q.gates.last() {
                assert!(last.at < q.width, "a gate past the end of the world");
            }
        }
    }

    /// **Every item says which leg it belongs to, and says it truly.**
    ///
    /// The page dims everything that is not the job in hand, which is the
    /// other half of the owner's ask. It reads `stage` to do it. A star that
    /// claims to belong to the fins would be dimmed on the one screen where it
    /// mattered, and a child would walk past the thing they were sent for.
    #[test]
    fn everything_loose_belongs_to_the_place_that_wants_it() {
        for q in every_quest() {
            for it in &q.items {
                assert!(it.stage < q.props.len(), "an item for a place that is not there");
                let place = &q.props[it.stage];
                assert_eq!(
                    place.takes,
                    it.look.carry(),
                    "a {} says it is for {}, which does not take one",
                    it.look.key(),
                    place.name
                );
                assert!(
                    it.at < place.at,
                    "a {} lies at {:.2}m, past the {} at {:.2}m it is meant for",
                    it.look.key(),
                    it.at,
                    place.name,
                    place.at
                );
            }
            // And every place that wants something has something to want.
            for (k, p) in q.props.iter().enumerate() {
                if p.takes == Carry::Nothing {
                    continue;
                }
                assert!(
                    q.items.iter().any(|it| it.stage == k),
                    "{} wants {} and nothing on its leg is one",
                    p.name,
                    p.takes.key()
                );
            }
        }
    }

    /// **The way up is a way up, and it ends at the floor.**
    ///
    /// [`routes`] is believed by the page and by the play-through gate, so a
    /// route that loops would hang both of them, and one that claims a step
    /// you cannot actually make would send the gate jumping at a wall forever
    /// while reporting nothing. So the chain is walked: every step must be a
    /// jump `can_reach` agrees with, and following it far enough must land you
    /// on the floor.
    #[test]
    fn the_way_up_ends_at_the_floor() {
        for q in every_quest() {
            let from = routes(&q.ledges);
            for (i, step) in from.iter().enumerate() {
                let mut here = i;
                let mut seen = 0;
                assert!(step.is_some(), "ledge {i} at {:.2}m has no way up to it", q.ledges[i].at);
                loop {
                    seen += 1;
                    assert!(
                        seen <= q.ledges.len() + 1,
                        "the way up to ledge {i} goes round in a circle"
                    );
                    match from[here] {
                        Some(None) => {
                            // The last step is from the floor, and really is
                            // one.
                            assert!(
                                can_reach(None, &q.ledges[here]),
                                "ledge {here} claims the floor and the floor cannot reach it"
                            );
                            break;
                        }
                        Some(Some(j)) => {
                            assert!(
                                can_reach(Some(&q.ledges[j]), &q.ledges[here]),
                                "the way up says jump from ledge {j} to {here}, and you cannot"
                            );
                            here = j;
                        }
                        None => panic!("the way up to ledge {i} runs out at {here}"),
                    }
                }
            }
        }
    }

    /// Every ledge carrying something is on a route of its own, so the page's
    /// `from` can be followed without the gate guessing.
    #[test]
    fn the_world_json_says_how_to_get_up_to_every_ledge() {
        for q in every_quest() {
            let text = q.json();
            let n = text.matches("\"from\":").count();
            assert_eq!(n, q.ledges.len(), "{n} routes for {} ledges", q.ledges.len());
            assert!(
                !text.contains("\"from\":-1,") || text.contains("\"from\":-1}"),
                "a route field landed in the wrong place"
            );
            // At least one ledge is got to by standing on another, or the
            // route field is decoration.
            assert!(
                text.contains("\"from\":0}")
                    || routes(&q.ledges).iter().any(|r| matches!(r, Some(Some(_)))),
                "no ledge is reached from another -- the world is one hop deep"
            );
        }
    }

    /// **A thing you can see and cannot have is the cruellest thing in a
    /// children's game**, and adding height is how a game acquires them.
    ///
    /// Everything loose is either within standing reach of the floor, or on a
    /// ledge that can actually be got to, or close enough above one to touch
    /// from standing on it. Nothing is merely scenery.
    #[test]
    fn nothing_is_hung_where_it_cannot_be_got() {
        for q in every_quest() {
            let got = reachable(&q.ledges);
            for it in &q.items {
                assert!(it.at > 0.0 && it.at < q.width, "a {} is off the world", it.look.key());
                assert!(it.worth >= 1, "a worthless {} is litter", it.look.key());
                assert!(it.lane < LANES, "a {} is in lane {}", it.look.key(), it.lane);
                assert!(it.up >= 0.0, "a {} is underground", it.look.key());

                if !it.on_ledge {
                    // Floating free: reachable from the floor by jumping.
                    assert!(
                        it.up <= REACH || it.up <= ceiling() - 0.3,
                        "a {} floats at {:.2}m and the jump tops out at {:.2}m",
                        it.look.key(),
                        it.up,
                        ceiling()
                    );
                    continue;
                }
                // On a ledge: find the one it is standing on, and insist that
                // ledge can be got to.
                let under = q
                    .ledges
                    .iter()
                    .enumerate()
                    .find(|(_, l)| {
                        l.lane == it.lane
                            && it.at >= l.at - 0.05
                            && it.at <= l.right() + 0.05
                            && (it.up - l.top).abs() < 1.2
                    })
                    .map(|(i, _)| i);
                let under = under.unwrap_or_else(|| {
                    panic!("a {} at {:.1} sits on no ledge at all", it.look.key(), it.at)
                });
                assert!(
                    got[under],
                    "a {} sits on a ledge at {:.2}m that nothing can jump to",
                    it.look.key(),
                    q.ledges[under].top
                );
            }
        }
    }

    /// ★ **Every ledge in the world can actually be stood on.**
    ///
    /// This is the one the platforms exist for. A level generator that places
    /// a platform out of jumping range has not made a hard level, it has made
    /// a broken one, and the only way to be sure is to ask -- which is what
    /// [`reachable`] does, breadth-first from the floor, because a ledge may
    /// be a step to another ledge rather than a destination.
    #[test]
    fn every_ledge_can_be_jumped_to() {
        let mut stacked = 0usize;
        for q in every_quest() {
            let got = reachable(&q.ledges);
            for (i, l) in q.ledges.iter().enumerate() {
                assert!(l.lane < LANES, "a ledge is in lane {}", l.lane);
                assert!(l.wide >= 1.2, "a ledge {:.2}m wide is a tightrope", l.wide);
                assert!(l.top > 0.6, "a ledge at {:.2}m is the floor", l.top);
                assert!(l.at > 0.0 && l.right() < q.width, "a ledge is off the world");
                assert!(got[i], "a ledge at {:.1}m, {:.2}m up, cannot be reached", l.at, l.top);
                if !can_reach(None, l) {
                    stacked += 1;
                }
            }
        }
        // And some of them really are out of reach of the floor, or the
        // breadth-first search is proving nothing a one-line check would not.
        assert!(stacked > 0, "no ledge in any world needs another ledge to reach it");
    }

    /// The jump has to be worth having: high enough to be fun, not so high
    /// that the whole world is in range from a standing start.
    #[test]
    fn the_jump_is_a_jump_and_not_a_flight() {
        let roof = ceiling();
        assert!(roof > 4.0, "a {roof:.2}m jump cannot clear anything");
        assert!(roof < 9.0, "a {roof:.2}m jump makes platforms pointless");
        // A fart has to be worth letting off.
        let plain = JUMP * JUMP / (2.0 * GRAVITY);
        assert!(roof > plain * 2.0, "farting barely beats jumping: {plain:.2} to {roof:.2}");
        // And the floor is always reachable from anywhere, because you fall.
        assert!(GRAVITY > 0.0);
    }

    /// **What makes counting countable.**
    ///
    /// Nine stars crammed into six metres get swept up two at a time by a child
    /// who never sees them as nine separate things, and the number is gone.
    /// The first draft of this world did exactly that: it fixed the gaps
    /// between places and then squeezed however many things were wanted into
    /// them, so the more there were to count the harder they were to count
    /// one at a time -- precisely backwards.
    ///
    /// A stride is about 0.9m. Nothing of the same pocket may be closer than
    /// that, and the page's pickup radius is set well inside it.
    #[test]
    fn loose_things_stay_a_stride_apart() {
        const STRIDE: f64 = 0.9;
        for q in every_quest() {
            for c in [Carry::Star, Carry::Card, Carry::Fin, Carry::Fuel] {
                let have = of(&q, c);
                let least = if c == Carry::Fuel { 1.6 } else { STRIDE };
                // **Measured in two dimensions now that there is a second
                // one.** Two cards on stacked platforms share an `at` almost
                // exactly and are four metres apart vertically: not remotely
                // confusable, and a test that only looked along the ground
                // would have refused a perfectly good world.
                for i in 0..have.len() {
                    for j in (i + 1)..have.len() {
                        let d = ((have[j].at - have[i].at).powi(2)
                            + (have[j].up - have[i].up).powi(2))
                        .sqrt();
                        // Different lanes are a long way apart by definition.
                        if have[i].lane != have[j].lane {
                            continue;
                        }
                        assert!(
                            d >= least,
                            "two {} are {d:.2}m apart, inside one stride",
                            have[i].look.key()
                        );
                    }
                }
            }
        }
    }

    /// Nothing lies on top of a place, or you would deliver it by accident on
    /// your way past.
    #[test]
    fn nothing_lies_underfoot_of_a_place() {
        for q in every_quest() {
            for p in &q.props {
                for it in &q.items {
                    if it.on_ledge || it.lane != p.lane {
                        continue; // overhead or off to one side is not underfoot
                    }
                    assert!(
                        (it.at - p.at).abs() >= 1.5,
                        "a {} lies {:.2}m from {}",
                        it.look.key(),
                        (it.at - p.at).abs(),
                        p.name
                    );
                }
            }
        }
    }

    /// Only the place that can be overfilled accumulates, and only a place
    /// that accumulates can be overfilled. If anything else ever starts taking
    /// part of an answer, "bring me six" stops being one idea.
    #[test]
    fn only_the_chamber_takes_an_answer_in_pieces() {
        for q in every_quest().take(300) {
            for p in &q.props {
                assert_eq!(
                    p.fills,
                    p.kind == Kind::Chamber,
                    "{} fills: {}",
                    p.name,
                    p.fills
                );
                if p.fills {
                    assert_eq!(p.takes, Carry::Fuel);
                    // The thing that makes overfilling recoverable.
                    assert!(of(&q, Carry::Fuel).iter().all(|i| i.pile));
                }
            }
        }
    }

    /// One pickup is not a sum, so no single card may be the whole answer.
    #[test]
    fn no_single_card_is_the_whole_answer() {
        for q in every_quest() {
            let body = q.props.iter().find(|p| p.kind == Kind::Body).unwrap();
            for it in of(&q, Carry::Card) {
                assert_ne!(it.worth, body.wants, "one card alone makes {}", body.wants);
            }
        }
    }

    /// Carrying too many has to be possible, or "how many more" is a sweep.
    #[test]
    fn there_are_always_spare_fins() {
        for q in every_quest() {
            let fins = q.props.iter().find(|p| p.kind == Kind::Fins).unwrap();
            let about = of(&q, Carry::Fin).len() as u32;
            assert!(
                about > fins.wants,
                "{about} fins about and {} wanted leaves no choice",
                fins.wants
            );
            assert!(fins.fitted >= 1, "none fitted makes it a count, not a difference");
        }
    }

    /// The tank can always be finished from wherever it has got to, and is
    /// never finishable in one scoop.
    #[test]
    fn the_tank_is_worth_filling_and_can_always_be_closed() {
        for q in every_quest() {
            assert_eq!(q.fuel.vinegar, 1, "vinegar is the proof and must stay 1");
            let fewest = q.fuel.fewest();
            assert!(fewest >= 2, "a tank filled in {fewest} scoop is a button");
            assert!(fewest <= 12, "{fewest} scoops is a chore");
        }
    }

    /// The world holds, in order, everything it says it holds.
    #[test]
    fn the_world_holds_everything_it_describes() {
        for q in every_quest() {
            assert_eq!(q.props.len(), 5);
            for w in q.props.windows(2) {
                assert!(w[1].at > w[0].at + 5.0, "two places within walking twitch");
            }
            assert_eq!(q.props[4].kind, Kind::Pad, "the pad is not last");
            assert_eq!(q.props.iter().filter(|p| p.kind.is_part()).count(), 3);
            assert!(q.props[4].at + 4.0 < q.width, "the pad is off the edge");
            assert!(q.start < q.props[0].at, "you start past the first place");
            assert!(q.moon.x > 0.5 && q.moon.y < 0.4, "the Moon is not in the sky");
            assert!(q.items.windows(2).all(|w| w[0].at <= w[1].at), "items are unsorted");
        }
    }

    /// The same day is the same world, so a child can learn their way about it.
    #[test]
    fn a_world_is_the_same_world_every_time() {
        let a = quest(220, 0, "{}".into());
        let b = quest(220, 0, "{}".into());
        assert_eq!(a.json(), b.json());
    }

    /// Another go is a different world, or there is no reason to have one.
    #[test]
    fn another_go_is_a_different_world() {
        let a = quest(220, 0, "{}".into());
        let b = quest(220, 1, "{}".into());
        assert_ne!(a.json(), b.json());
    }

    /// Hand-rolled JSON loses a comma the moment anybody edits it. This cannot
    /// prove it parses -- `lessons` has no parser and never will -- but it can
    /// prove the brackets and commas balance, which is how it breaks.
    #[test]
    fn the_world_json_never_loses_a_comma() {
        for q in every_quest().take(400) {
            let j = q.json();
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            let mut prev = ' ';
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
                    ',' => assert!(
                        !matches!(prev, ',' | '{' | '[' | ':'),
                        "a comma after {prev:?}"
                    ),
                    ':' => assert_ne!(prev, ',', "a colon after a comma"),
                    _ => {}
                }
                assert!(depth >= 0, "closed one bracket too many");
                if !c.is_whitespace() {
                    prev = c;
                }
            }
            assert_eq!(depth, 0, "unbalanced: {j}");
            assert!(!in_str, "unterminated string");
        }
    }

    /// Every name the page switches on is one Rust spells here.
    #[test]
    fn every_name_the_page_switches_on_is_spelled_here() {
        let q = quest(7, 0, "{}".into());
        let kinds = ["nose", "body", "fins", "chamber", "pad"];
        for p in &q.props {
            assert!(kinds.contains(&p.kind.key()), "{} is unknown", p.kind.key());
        }
        let looks = ["star", "card", "fin", "soda", "vinegar", "fart"];
        let pockets = ["star", "card", "fin", "fuel", "nothing"];
        for it in &q.items {
            assert!(looks.contains(&it.look.key()));
            assert!(pockets.contains(&it.look.carry().key()));
        }
        for p in &q.props {
            assert!(pockets.contains(&p.takes.key()));
        }
    }

    /// `fewest` is only trustworthy if it counts what it really takes.
    #[test]
    fn fewest_counts_the_scoops_it_really_takes() {
        // 10 from 3/1/4: 4+3+3 is three, and nothing does it in two.
        let r = Recipe { target: 10, soda: 3, vinegar: 1, fart: 4 };
        assert_eq!(r.fewest(), 3);
        // 7 from 2/1/3: 3+2+2.
        let r = Recipe { target: 7, soda: 2, vinegar: 1, fart: 3 };
        assert_eq!(r.fewest(), 3);
        // A target the fart divides exactly.
        let r = Recipe { target: 9, soda: 2, vinegar: 1, fart: 3 };
        assert_eq!(r.fewest(), 3);
    }

    /// Print a world, to look at it with human eyes.
    ///
    /// `cargo test -p lessons show_a_world -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn show_a_world() {
        let q = quest(20819, 0, "{}".into());
        println!("{} \u{2014} {:.0}m wide", q.title, q.width);
        for p in &q.props {
            println!("  {:>5.1}m  {:<16} {}", p.at, p.name, p.say);
        }
        println!("  --");
        for it in &q.items {
            println!(
                "  {:>5.1}m  {:<8} worth {}{}",
                it.at,
                it.look.key(),
                it.worth,
                if it.pile { " (pile)" } else { "" }
            );
        }
    }
}
