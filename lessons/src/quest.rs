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
}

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
        stretch(faces.len(), 1.8).max(13.0),
        stretch(fins_about as usize, APART).max(13.0),
        stretch(3, PILE_APART).max(13.0),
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

    for (i, x) in strew(&mut s, start + CLEAR, at[0] - CLEAR, stars as usize)
        .into_iter()
        .enumerate()
    {
        // Low enough for a small person, high enough to be reached up for,
        // and not the same height along the whole row.
        let up = 1.1 + (i % 4) as f64 * 0.4 + s.between(0, 20) as f64 / 100.0;
        // Swept up on contact: there are exactly as many as are wanted, so
        // there is no wrong number of them to end up with.
        items.push(Item { at: x, up, look: Look::Star, worth: 1, pile: false, stop: false });
    }

    for (x, face) in strew(&mut s, at[0] + CLEAR, at[1] - CLEAR, faces.len())
        .into_iter()
        .zip(faces.iter())
    {
        items.push(Item { at: x, up: 0.95, look: Look::Card, worth: *face, pile: false, stop: true });
    }

    for x in strew(&mut s, at[1] + CLEAR, at[2] - CLEAR, fins_about as usize) {
        items.push(Item { at: x, up: 0.18, look: Look::Fin, worth: 1, pile: false, stop: true });
    }

    // The three piles stand together, just before the chamber: a kitchen, not
    // a scavenger hunt. Walking over one takes a scoop, as many times as you
    // like, which is what makes going over possible and recoverable.
    let kitchen = strew(&mut s, at[2] + CLEAR, at[3] - CLEAR, 3);
    for (x, (look, worth)) in kitchen.into_iter().zip([
        (Look::Soda, fuel.soda),
        (Look::Vinegar, fuel.vinegar),
        (Look::Fart, fuel.fart),
    ]) {
        items.push(Item { at: x, up: 0.0, look, worth, pile: true, stop: true });
    }

    items.sort_by(|p, q| p.at.partial_cmp(&q.at).unwrap());

    let props = vec![
        Prop {
            at: at[0],
            kind: Kind::Nose,
            name: "the nose cone".into(),
            say: format!("Bring me {stars} stars!"),
            takes: Carry::Star,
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
                ",\"at\":{:.3},\"wants\":{},\"fitted\":{},\"fills\":{},\"part\":",
                p.at, p.wants, p.fitted, p.fills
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
                ",\"at\":{:.3},\"up\":{:.3},\"worth\":{},\"pile\":{},\"stop\":",
                it.at, it.up, it.worth, it.pile
            ));
            out.push_str(if it.stop { "true" } else { "false" });
            out.push('}');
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
                let forced: u32 = of(&q, p.takes)
                    .iter()
                    .filter(|i| !i.stop && i.at < p.at)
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

    /// A star you can see and cannot have is the cruellest thing in a
    /// children's game.
    #[test]
    fn nothing_is_hung_out_of_reach() {
        for q in every_quest() {
            for it in &q.items {
                assert!(
                    it.up >= 0.0 && it.up <= REACH,
                    "a {} hangs at {:.2}m, and a child reaches {REACH}m",
                    it.look.key(),
                    it.up
                );
                assert!(it.at > 0.0 && it.at < q.width, "a {} is off the world", it.look.key());
                assert!(it.worth >= 1, "a worthless {} is litter", it.look.key());
            }
        }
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
                for w in have.windows(2) {
                    let d = w[1].at - w[0].at;
                    assert!(
                        d >= least,
                        "two {} are {d:.2}m apart, inside one stride",
                        w[0].look.key()
                    );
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
