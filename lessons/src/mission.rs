//! # mission — ten steps, a rocket on your floor, and numbers that bite
//!
//! A **mission** is not a lesson. A lesson is a pile of independent questions:
//! each one is asked, answered, marked, and forgotten before the next. A
//! mission is a *machine with state*. The fuel you mix at step four is the
//! fuel you burn at step nine, and if you mixed too little at step four then
//! step nine is where you find out.
//!
//! ## Why it exists
//!
//! The owner wrote it himself, on 2026-12-31, as a thing to do at home with
//! his four-year-old: hide the numbered rocket parts around the room, build a
//! paper rocket, mix a baking-soda volcano for fuel, draw a track on the floor
//! and fly along it to the Moon. He asked for feedback and for *"missing math
//! element where possible"*.
//!
//! The feedback that mattered was this: **in nine of his ten steps, the number
//! does not bite.** Count four scoops instead of three and nothing happens —
//! the adult gently corrects it and the morning continues. Pick boosters that
//! make eight instead of seven and you still get handed the body tube, because
//! no parent ends a Saturday over a cardboard tube. The arithmetic was a
//! **toll gate**: pay the right answer and the activity proceeds.
//!
//! Which is the very same flaw this crate measured on its own shelf the day
//! before — 565 of 663 kid rounds are "tap one of four buttons" — wearing a
//! rocket costume. See [`crate::run`] for that count.
//!
//! Exactly one of his ten steps escaped it, and it is worth quoting because
//! every design decision below is an attempt to copy it:
//!
//! > The rocket is at 11 and the Moon is at 15. They must pick the exact
//! > retro-thruster card (+4) to stop right on 15. **The Catch:** if they pick
//! > too high the rocket is lost in space, too low and it drifts short, and
//! > the rocket resets to Checkpoint 2 to try the final burn again.
//!
//! There, the number *is* the thing. Nobody has to mark it. The gap marks it.
//!
//! ## The one rule everything here follows
//!
//! **A number must be the thing, not the ticket to the thing.**
//!
//! So: the fuel you mix is the distance you can travel. The cup you fill is
//! how far the rocket moves. Overshooting is not marked wrong, it is *lost in
//! space*, and the way back is a checkpoint rather than a red cross. No step
//! below has a right answer that somebody has to be told about.
//!
//! ## What the screen is for, and what it must never become
//!
//! The rocket is made of paper and the fuel is in a bottle. If this page grows
//! into a game about a rocket then the bottle is pointless and the morning has
//! been moved onto a screen, which is the opposite of what was asked for.
//!
//! So the console holds **the numbers and nothing else**: how much fuel is
//! aboard, where the rocket is on the track, how many burns are left. What to
//! do with your hands is printed as an instruction for the grown-up to read
//! out, and the screen then waits. It does not draw the rocket. The rocket is
//! on the floor.
//!
//! ## What is guaranteed here, and why it has to be
//!
//! [`crate::build`] already says this better than I can: a puzzle whose target
//! cannot be reached from the parts offered is *"crueller than a round with
//! two right answers — the learner tries, fails, tries differently, fails, and
//! concludes they are stupid"*. So `build` searches for a solution before it
//! ships one.
//!
//! The owner's blueprint can ship an unreachable one, and this is the second
//! piece of feedback that turned into code. His boosts are drawn at random
//! from a deck, but his final burn must be *exact*. Roll 6 then 6 and the
//! rocket sits at 12 needing a 3 — and if the deck holds no 3, the mission
//! cannot be finished and the only way out is a parent quietly cheating,
//! which a four-year-old notices.
//!
//! Two decisions kill that bug rather than patching it:
//!
//! - **A cup you fill, not a card you draw.** Every number from 1 to the cup's
//!   size is always available, because you count it out yourself. There is no
//!   deck to be missing a 3 from.
//! - **A reachability check on every leg**, run as a test over thousands of
//!   days: from the start, and from *every* checkpoint, the Moon must be
//!   reachable within the burns remaining. See [`reachable`].
//!
//! ## What is deliberately not here
//!
//! **The want.** A mission has a beginning, a middle and an end, and this one
//! has all three — but "reach the Moon" is a destination, and nobody wants a
//! coordinate. A want is *my grandad is up there*, or *I left my dog on the
//! Moon*. The owner is writing that sentence; it is the only thing in the
//! whole design that has to come from the person whose child this is. Until it
//! arrives, [`Mission::want`] carries a plain placeholder and the tests check
//! only that something is there to replace.

use crate::day::Seed;

/// How many burns a rocket gets before it has to be back at a checkpoint.
///
/// Three, from the owner's blueprint: the first burn, the mid-course
/// thrusters, and the retro-brake that has to be exact. It is also about as
/// many decisions as a four-year-old will hold in their head at once.
pub const BURNS: u32 = 3;

/// What the console asks for at a step.
///
/// Every one of these is a *gesture*, not a multiple choice. That is the whole
/// point of the module, so there is no variant here that offers four buttons
/// and one right answer — if a step cannot be done with hands it asks for
/// nothing and gets out of the way.
#[derive(Clone, Debug, PartialEq)]
pub enum Wants {
    /// Nothing at all. Do the thing in the room and press on.
    ///
    /// A step that asks for nothing is not a wasted step. Taping the fins on
    /// *is* the step; inventing a sum to go with it would be the toll gate
    /// again.
    Nothing,
    /// Put a finger on a number, somewhere on a track from 0 to `upto`.
    ///
    /// One answer, and it is checkable — but what makes it not a quiz is that
    /// the answer is always something the child has just done or just seen.
    /// "How much fuel is aboard?" is not a sum; he loaded it.
    Point { upto: u32, answer: u32 },
    /// Put a finger on **how much fuel is aboard** — a number this step cannot
    /// know, because it was chosen three steps ago.
    ///
    /// This is the only variant whose answer is not written down here, and it
    /// exists rather than a `Point { answer: 0 }` sentinel because a sentinel
    /// is a bug with a comment next to it. A mission is a machine with state;
    /// a step is allowed to ask the machine.
    Aboard { upto: u32 },
    /// Pick some of the cards offered so they add up to `target`.
    ///
    /// More than one combination works, on purpose. A puzzle with a single
    /// solution teaches you to search; a puzzle with several teaches you that
    /// numbers can be taken apart more than one way, which is the more useful
    /// idea and the one that makes mental arithmetic possible later.
    Sum { cards: Vec<u32>, target: u32 },
    /// Count scoops into the fuel tin. Up to `most`, and the choice is free.
    ///
    /// **This is the step the whole mission turns on.** There is no right
    /// answer displayed anywhere. Mix less than the distance to the Moon and
    /// the rocket runs dry somewhere over the dark, which is discovered five
    /// steps later and is the single most valuable thing on this page.
    Mix { most: u32 },
    /// Fill the measuring cup for one burn: 1 to `most` scoops, one space each.
    ///
    /// Overshooting the Moon is not an error. It is being lost in space.
    Burn { most: u32 },
    /// Set the launch angle for a gap of `gap` metres at `speed` metres a
    /// second.
    ///
    /// The one step that is pure physics and the one the owner asked for
    /// first: *"the player jumps and farts to propel them further based on the
    /// angle they are set"*. A child does not learn that the best angle is 45
    /// degrees. They learn that **steep lands near, flat lands near, and
    /// somewhere in the middle goes furthest** — which is the same fact, in
    /// the only form that can be discovered rather than told.
    Lean { gap: f64, speed: f64 },
}

impl Wants {
    /// A short key, for the page's dispatcher and for the JSON.
    pub fn key(&self) -> &'static str {
        match self {
            Wants::Nothing => "nothing",
            Wants::Point { .. } => "point",
            Wants::Aboard { .. } => "aboard",
            Wants::Sum { .. } => "sum",
            Wants::Mix { .. } => "mix",
            Wants::Burn { .. } => "burn",
            Wants::Lean { .. } => "lean",
        }
    }

    /// Whether this step changes the state of the mission rather than just
    /// being answered. Used by the tests to insist that a mission has a spine
    /// and is not ten unrelated questions with a rocket drawn on them.
    pub fn carries(&self) -> bool {
        matches!(self, Wants::Mix { .. } | Wants::Burn { .. })
    }
}

/// One step of the mission.
#[derive(Clone, Debug)]
pub struct Step {
    /// Which of the owner's five phases this belongs to. Shown as a heading so
    /// a grown-up can see where they are without reading ahead.
    pub phase: String,
    /// What to do in the room, addressed to whoever is reading out loud.
    ///
    /// `None` means there is nothing physical here. Most steps have something,
    /// because a mission where the hands are idle is a worksheet.
    pub hands: Option<String>,
    /// The question, in words a four-year-old hears rather than reads.
    pub say: String,
    pub wants: Wants,
    /// Said afterwards, win or lose. Never "correct" or "wrong" — what
    /// happened, and why it happened.
    pub why: String,
}

// **There is no `back_to` field, and the first draft had one.**
//
// It was meant to carry the owner's best idea -- lost in space sends you to a
// checkpoint, not back to the start -- as an index into `steps`. It was doing
// two jobs and getting both slightly wrong. On a failed burn you always retake
// *that* burn, so the step index is never in question; what moves is the
// **rocket**, back to the last checkpoint it passed. That is a fact about the
// rocket's position and `checks`, not about the step, and with the field there
// the two could disagree. So the console derives it: the largest checkpoint at
// or before where the rocket is. Mechanical, in the sense `crate::build` draws
// the line -- the browser may work it out, because there is no mathematics in
// it to get wrong.
//
// Only a `Burn` can be lost at all. A wrong finger on the ground says why and
// carries on, because a child who miscounts the fins has not failed a mission.

/// A whole mission: the track, the fuel, and the ten steps.
#[derive(Clone, Debug)]
pub struct Mission {
    pub slug: String,
    pub title: String,
    /// Why anybody is going to the Moon. **A placeholder until the owner
    /// writes it** — see the module note.
    pub want: String,
    /// How far away the Moon is, in spaces on the floor.
    pub moon: u32,
    /// The most the measuring cup holds, in scoops, which is the most one burn
    /// can move. Always small enough that the Moon needs three burns.
    pub cup: u32,
    /// The most the fuel tin holds. Always more than `moon`, so that mixing
    /// *enough* is a real choice with a wrong side to it.
    pub tin: u32,
    /// Where the checkpoint stars are drawn, in order.
    pub checks: Vec<u32>,
    /// What to get out and set up before step 1, addressed to the grown-up.
    ///
    /// This was missing from the first draft and it was the most expensive
    /// omission in the file: the console knew the Moon was sixteen spaces away
    /// and never once said "draw sixteen spaces on the floor". A mission you
    /// cannot start is worse than a mission that is too easy, because the
    /// failure lands before anybody has had any fun.
    pub kit: Vec<String>,
    pub steps: Vec<Step>,
}

/// Can a distance be covered in `burns` burns, with a cup that holds `cup`?
///
/// The whole of the solvability guarantee, and it is deliberately this small.
/// Each burn moves between 1 and `cup` spaces, so the reachable distances are
/// exactly `burns..=burns*cup` — and since a burn may be as small as one
/// space, anything from 1 upwards is reachable with *some* number of burns at
/// or below `burns`.
///
/// Zero is not reachable: you are already there, and a mission whose Moon sits
/// at the launch pad is not a mission.
pub fn reachable(distance: u32, burns: u32, cup: u32) -> bool {
    distance >= 1 && burns >= 1 && cup >= 1 && distance <= burns * cup
}

/// The mission for a day.
///
/// The date is the only source of variety, exactly as everywhere else in this
/// crate: no RNG, so the same day is the same mission and a parent who plays
/// it twice gets the same rocket. `attempt` is the "go again" dial.
pub fn mission(day: i64, attempt: u32) -> Mission {
    let mut s = Seed::new(crate::day::mix(
        (day as u64) ^ u64::from(attempt).wrapping_mul(0x9E37_79B9),
    ));

    // The Moon, close enough to count to and far enough to need planning. The
    // floor it is drawn on is somebody's actual floor, so eighteen spaces of
    // masking tape is about the limit of politeness.
    let moon = s.between(12, 18) as u32;

    // The cup, squeezed between two conditions that pull against each other.
    //
    // `2 * cup < moon` forces three burns: if two full cups could reach the
    // Moon there would be no middle to the story, and the owner's step 9 --
    // the exact final burn, the only step of his ten where the number bit --
    // would never happen.
    //
    // `BURNS * cup >= moon` is the other side, and leaving it out was a real
    // bug in the first draft of this file: with the Moon at 18 and a cup of 3,
    // three burns reach 9 and the rocket can never arrive however well it is
    // flown. That is precisely the unreachable-target cruelty `crate::build`
    // refuses to ship, so it is bounded here and checked by
    // `every_mission_can_actually_be_finished` over thousands of days.
    let least = moon.div_ceil(BURNS);
    let most = (moon - 1) / 2;
    debug_assert!(least <= most, "no cup size works for a Moon at {moon}");
    let cup = s.between(least as i64, most as i64) as u32;

    // The tin. Strictly more than the Moon is away, so that mixing too little
    // is possible and mixing plenty is possible, and neither is hinted at.
    //
    // The slack is a whole cup plus a little, not a couple of scoops, and the
    // reason came out of `check-mission.mjs` flying it badly: a child who fills
    // the cup to the brim every time overshoots near the Moon, and an
    // overshoot costs the whole burn. With two or three scoops of slack that
    // stranded them on their first mistake. One full cup of slack means **one
    // wasted burn is affordable**, which is the difference between a setback
    // and a dead end.
    let tin = (moon + cup + s.between(0, 3) as u32).min(28);

    // Two checkpoints, near the thirds. Pulled off exact thirds when the
    // division is ugly, because a star at space 4.67 helps nobody.
    let mut checks: Vec<u32> = vec![moon / 3, (2 * moon) / 3];
    checks.retain(|c| *c > 0 && *c < moon);
    checks.dedup();

    // Chosen out here because both the kit and step 1 need it: the kit says
    // where to hide the nose cone, and step 1 asks where it was found.
    let nth = s.between(3, 9) as u32;
    let steps = build_steps(&mut s, moon, cup, tin, nth);

    Mission {
        slug: "mission".into(),
        title: "The Moon mission".into(),
        want: WANT_PLACEHOLDER.into(),
        moon,
        cup,
        tin,
        kit: kit_for(moon, cup, tin, &checks, nth),
        checks,
        steps,
    }
}

/// What has to exist on the floor before step 1.
fn kit_for(moon: u32, cup: u32, tin: u32, checks: &[u32], nth: u32) -> Vec<String> {
    let stars = checks
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" and ");
    vec![
        format!(
            "A track on the floor: {moon} spaces in masking tape, numbered 0 at the launch pad up \
             to {moon} at the Moon. Draw a star on {stars} — those are the checkpoints, and they \
             are where a rocket that gets lost comes back to."
        ),
        format!(
            "Booster cards: nine bits of paper numbered 1 to 9. Also the rocket parts — a nose \
             cone, a body tube and some fins, in paper or a bottle. Hide the nose cone under the \
             {nth}th thing along a shelf or a row of cushions, somewhere they have to count to \
             get to rather than somewhere they can see."
        ),
        format!(
            "The fuel: baking soda, vinegar, a drop of washing-up liquid, red food colouring if \
             you have it. One measuring spoon, and that spoonful is one scoop. A cup that holds \
             {cup} scoops and no more — that cup is the whole reason this takes three burns. The \
             tin holds {tin}."
        ),
        "A strip of paper taped up the side of the bottle, and a pencil, for marking how high the \
         foam gets."
            .into(),
    ]
}

/// What stands in for the story until the owner writes it.
///
/// Kept as a constant so the test that insists it is still a placeholder, and
/// the page that shows it in a quieter colour, agree about what it is.
pub const WANT_PLACEHOLDER: &str =
    "(your reason goes here — who is on the Moon, or what got left there)";

fn build_steps(s: &mut Seed, moon: u32, cup: u32, tin: u32, nth: u32) -> Vec<Step> {
    // The two cards that make step 2's tube.
    let target = s.between(5, 9) as u32;
    let a = s.between(1, (target - 1) as i64) as u32;
    let b = target - a;
    let mut cards = vec![a, b];
    // Two more cards that are not the pair, so the pair has to be found rather
    // than being the only two things on the table. They may still happen to
    // make the target with each other, which is fine and is the point of
    // `Sum` allowing more than one answer.
    while cards.len() < 5 {
        let c = s.between(1, 9) as u32;
        cards.push(c);
    }
    let orderings = s.order(cards.len());
    let cards: Vec<u32> = orderings.iter().map(|i| cards[*i]).collect();

    // Step 3's fins: some are on, the rest have to be worked out.
    let fins_total = s.pick(&[3u32, 4, 4, 6]);
    let fins_on = s.between(1, (fins_total - 1) as i64) as u32;

    // The launch lean. A gap it cannot clear at a silly angle and can clear
    // comfortably near the middle, which is what makes the knob worth turning.
    let speed = s.between(9, 12) as f64;
    let furthest = speed * speed / crate::GRAVITY;
    let gap = furthest * 0.72;

    vec![
        Step {
            phase: "Build the rocket".into(),
            hands: Some(
                "Send them off to find the nose cone. Let them hunt — the counting is the way \
                 back, not the way there."
                    .into(),
            ),
            say: "You found it. Which one was it under? Count along the row and show me.".into(),
            wants: Wants::Point { upto: 10.max(nth), answer: nth },
            why: format!(
                "Counting along a row to find a thing is where number lines come from. The {nth}th \
                 cushion is not a fact about cushions — it is a position, and a position is what \
                 the whole flight is about."
            ),
        },
        Step {
            phase: "Build the rocket".into(),
            hands: Some(
                "Lay the booster cards face up on the floor. They need two of them for the body \
                 tube."
                    .into(),
            ),
            say: format!("Find two boosters that make {target} together."),
            wants: Wants::Sum { cards, target },
            why: format!(
                "There is more than one pair that makes {target}, and finding a second one after \
                 the first is better than finding the first. A number is not one fact; it is \
                 every way of taking it apart."
            ),
        },
        Step {
            phase: "Build the rocket".into(),
            hands: Some(format!(
                "Tape the fins on. Put {fins_on} of them on yourself, and leave the rest in the \
                 pile."
            )),
            say: format!(
                "It needs {fins_total} fins and {fins_on} are on. How many more go on?"
            ),
            wants: Wants::Point { upto: fins_total, answer: fins_total - fins_on },
            why: "The rocket is the answer. Count the fins when it is done and the number is \
                  sitting there on the floor, which is better than being told."
                .into(),
        },
        Step {
            phase: "Mix the fuel".into(),
            hands: Some(
                "Baking soda in the bottle, vinegar and a drop of washing-up liquid in a cup, \
                 ready to pour. One spoonful of soda is one scoop of fuel."
                    .into(),
            ),
            say: format!(
                "The Moon is {moon} spaces away and one scoop moves you one space. The tin holds \
                 {tin}. How many scoops do you mix?"
            ),
            wants: Wants::Mix { most: tin },
            why: format!(
                "Nobody is going to tell you this one. The Moon is {moon} away, so anything under \
                 {moon} runs dry somewhere over the dark — and you will find that out at the far \
                 end, not now. Mixing plenty is not cheating; it is what engineers do."
            ),
        },
        Step {
            phase: "Mix the fuel".into(),
            hands: Some(
                "Pour the vinegar in and let it fizz. Stick a strip of paper up the side of the \
                 bottle first, and mark where the foam reaches each time you count to five."
                    .into(),
            ),
            say: "Look at your marks. Is each gap bigger or smaller than the one before?".into(),
            wants: Wants::Nothing,
            why: "Every gap is smaller than the last. That shape is how a sound dies away, how a \
                  bounce gets lower, how a hot drink cools — the same curve every time. Those \
                  pencil marks are the first graph anybody here made out of their own data."
                .into(),
        },
        Step {
            phase: "Lock the launch pad".into(),
            hands: None,
            say: "The panel wants to know how much fuel is aboard before it will unlock.".into(),
            wants: Wants::Aboard { upto: tin },
            why: "A lock whose key is something you did is a lock. A lock whose key is a sum is \
                  homework with a rocket drawn on it."
                .into(),
        },
        Step {
            phase: "Liftoff".into(),
            hands: Some(
                "Hold the rocket at the edge of the table and let them set the lean before you \
                 let go."
                    .into(),
            ),
            say: "Lean it over to get across the gap. Try a steep one first.".into(),
            wants: Wants::Lean { gap, speed },
            why: "Steep goes high and lands near. Flat goes fast and lands near. Somewhere in the \
                  middle goes furthest, and finding that out by missing twice is worth more than \
                  being told it is forty-five degrees."
                .into(),
        },
        Step {
            phase: "The burns".into(),
            hands: Some(
                "Count the scoops into the measuring cup out loud, then move the rocket that many \
                 spaces along the track."
                    .into(),
            ),
            say: format!(
                "First burn. The cup holds {cup}. How many scoops?"
            ),
            wants: Wants::Burn { most: cup },
            why: format!(
                "The cup only holds {cup}, so the Moon at {moon} cannot be done in one go however \
                 much fuel is in the tin. That is not a rule somebody made up — it is why the \
                 checkpoints are there."
            ),
        },
        Step {
            phase: "The burns".into(),
            hands: Some(
                "Before you pour, ask them where it will stop. Then move it, and see."
                    .into(),
            ),
            say: format!("Second burn. How many scoops this time?"),
            wants: Wants::Burn { most: cup },
            why: "Saying where it will stop before it moves is the only part of this that teaches \
                  estimating, and it costs one sentence. The gap between what you said and where \
                  it stopped is the interesting number."
                .into(),
        },
        Step {
            phase: "Touchdown".into(),
            hands: Some(
                "Last one. If it sails past the Moon it is lost in space and goes back to the \
                 checkpoint — do that cheerfully, it is not a telling-off."
                    .into(),
            ),
            say: "Last burn. Stop exactly on the Moon.".into(),
            wants: Wants::Burn { most: cup },
            why: "Too far and you are lost in space, too short and you are drifting. Nobody has \
                  to mark this one. The gap marks it, and that is the difference between a game \
                  and a worksheet."
                .into(),
        },
    ]
}


impl Wants {
    fn json(&self, out: &mut String) {
        out.push('{');
        crate::quote("kind", out);
        out.push(':');
        crate::quote(self.key(), out);
        match self {
            Wants::Nothing => {}
            Wants::Point { upto, answer } => {
                out.push_str(&format!(",\"upto\":{upto},\"answer\":{answer}"));
            }
            Wants::Aboard { upto } => {
                out.push_str(&format!(",\"upto\":{upto}"));
            }
            Wants::Sum { cards, target } => {
                out.push_str(",\"cards\":[");
                for (i, c) in cards.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&c.to_string());
                }
                out.push_str(&format!("],\"target\":{target}"));
            }
            Wants::Mix { most } | Wants::Burn { most } => {
                out.push_str(&format!(",\"most\":{most}"));
            }
            Wants::Lean { gap, speed } => {
                out.push_str(",\"gap\":");
                crate::num(*gap, out);
                out.push_str(",\"speed\":");
                crate::num(*speed, out);
                out.push_str(&format!(
                    ",\"low\":{},\"high\":{},\"g\":{}",
                    crate::AIM_LOW,
                    crate::AIM_HIGH,
                    crate::GRAVITY
                ));
            }
        }
        out.push('}');
    }
}

impl Step {
    fn json(&self, out: &mut String) {
        out.push('{');
        // **Every field after the first writes its own leading comma.**
        //
        // `crate::quote` writes `"name"` and nothing else, so the comma is the
        // caller's job -- and on 2026-12-30 a field was added to `Round`
        // without one, which emitted `"why":".."  "from":".."` and would have
        // taken the whole page down with a `JSON.parse` error. Every Rust test
        // passed, because they all inspect structures and never the text the
        // browser actually reads. `the_console_is_json_that_parses` below is
        // the test that would have caught it.
        crate::quote("phase", out);
        out.push(':');
        crate::quote(&self.phase, out);
        out.push(',');
        crate::quote("say", out);
        out.push(':');
        crate::quote(&self.say, out);
        out.push(',');
        crate::quote("why", out);
        out.push(':');
        crate::quote(&self.why, out);
        if let Some(hands) = &self.hands {
            out.push(',');
            crate::quote("hands", out);
            out.push(':');
            crate::quote(hands, out);
        }
        out.push_str(",\"wants\":");
        self.wants.json(out);
        out.push('}');
    }
}

impl Mission {
    /// The whole mission, as the console reads it.
    pub fn json(&self) -> String {
        let mut out = String::with_capacity(4096);
        out.push('{');
        crate::quote("slug", &mut out);
        out.push(':');
        crate::quote(&self.slug, &mut out);
        out.push(',');
        crate::quote("title", &mut out);
        out.push(':');
        crate::quote(&self.title, &mut out);
        out.push(',');
        crate::quote("want", &mut out);
        out.push(':');
        crate::quote(&self.want, &mut out);
        out.push_str(&format!(
            ",\"moon\":{},\"cup\":{},\"tin\":{},\"burns\":{}",
            self.moon, self.cup, self.tin, BURNS
        ));
        out.push_str(",\"placeholder\":");
        out.push_str(if self.want == WANT_PLACEHOLDER { "true" } else { "false" });
        out.push_str(",\"checks\":[");
        for (i, c) in self.checks.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&c.to_string());
        }
        out.push_str("],\"kit\":[");
        for (i, k) in self.kit.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            crate::quote(k, &mut out);
        }
        out.push_str("],\"steps\":[");
        for (i, s) in self.steps.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            s.json(&mut out);
        }
        out.push_str("]}");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Enough days to cover every Moon distance, every cup size and every
    /// shuffle of the booster cards many times over.
    const DAYS: i64 = 4000;

    fn every_mission() -> impl Iterator<Item = Mission> {
        (0..DAYS).flat_map(|d| (0..3).map(move |a| mission(d, a)))
    }

    /// The promise this whole module exists to keep.
    ///
    /// `crate::build` refuses to ship a puzzle whose target cannot be reached
    /// from the parts offered. A mission whose Moon is further than three cups
    /// of fuel can carry is the same cruelty with a longer fuse: the child
    /// flies well, arrives short, and the only honest explanation is that the
    /// adults got it wrong.
    ///
    /// The first draft of `mission()` shipped exactly that -- it picked the
    /// cup only from its upper bound, so a Moon at 18 could draw a cup of 3
    /// and nine spaces of reach.
    #[test]
    fn every_mission_can_actually_be_finished() {
        for m in every_mission() {
            assert!(
                reachable(m.moon, BURNS, m.cup),
                "day mission to {} with a cup of {} cannot be finished in {} burns",
                m.moon,
                m.cup,
                BURNS
            );
            // And from every checkpoint, so that being sent back is a setback
            // rather than a sentence.
            for c in &m.checks {
                assert!(
                    reachable(m.moon - c, BURNS, m.cup),
                    "sent back to {c} on a track to {}, the rest cannot be flown with a cup of {}",
                    m.moon,
                    m.cup
                );
            }
        }
    }

    /// ...but not in one go, or there is no middle to the story.
    ///
    /// Two full cups must fall short of the Moon. This is what makes the
    /// checkpoints necessary rather than decorative, and it is what guarantees
    /// the owner's step 9 -- the exact final burn -- always happens.
    #[test]
    fn the_moon_is_always_out_of_reach_of_two_burns() {
        for m in every_mission() {
            assert!(
                2 * m.cup < m.moon,
                "a Moon at {} is reachable in two cups of {}, so the mission has no middle",
                m.moon,
                m.cup
            );
        }
    }

    /// Mixing too little has to be possible, or step 4 is not a decision.
    ///
    /// The tin must hold more than the journey needs. If it held exactly
    /// enough there would be nothing to decide and the step would be a
    /// reading comprehension question about the number already on the screen.
    #[test]
    fn the_tin_holds_more_than_the_journey_needs() {
        for m in every_mission() {
            assert!(
                m.tin > m.moon,
                "a tin of {} for a Moon at {} leaves nothing to get wrong",
                m.tin,
                m.moon
            );
            let Some(Wants::Mix { most }) =
                m.steps.iter().map(|s| &s.wants).find(|w| w.key() == "mix")
            else {
                panic!("a mission with no fuel to mix");
            };
            assert_eq!(*most, m.tin, "the mixing step offers a different tin");
        }
    }

    /// The booster cards always contain a pair that works.
    ///
    /// Same guarantee as above, one step earlier: a child hunting for two
    /// cards that make seven, among cards where no two make seven, learns
    /// only that they are bad at this.
    #[test]
    fn the_cards_always_hold_a_pair_that_makes_the_target() {
        for m in every_mission() {
            let Some(Wants::Sum { cards, target }) =
                m.steps.iter().map(|s| &s.wants).find(|w| w.key() == "sum")
            else {
                panic!("a mission with nothing to add up");
            };
            let found = cards
                .iter()
                .enumerate()
                .any(|(i, a)| cards.iter().skip(i + 1).any(|b| a + b == *target));
            assert!(found, "no two of {cards:?} make {target}");
        }
    }

    /// The fuel is chosen before it is spent, and spent after it is chosen.
    ///
    /// This is what makes it a mission rather than ten questions with a rocket
    /// drawn on them: a number decided at step four is consumed at steps eight,
    /// nine and ten. If the mixing ever landed after the burning, the only
    /// thing on this page that bites would stop biting.
    #[test]
    fn the_fuel_is_mixed_before_any_of_it_is_burnt() {
        for m in every_mission() {
            let mix = m.steps.iter().position(|s| s.wants.key() == "mix");
            let first_burn = m.steps.iter().position(|s| s.wants.key() == "burn");
            let (mix, first_burn) = (mix.expect("no mixing step"), first_burn.expect("no burn"));
            assert!(
                mix < first_burn,
                "the fuel is burnt at step {} and mixed at step {}",
                first_burn + 1,
                mix + 1
            );
            assert_eq!(
                m.steps.iter().filter(|s| s.wants.key() == "burn").count() as u32,
                BURNS,
                "a mission with the wrong number of burns"
            );
        }
    }

    /// The step that asks what is aboard cannot answer itself.
    ///
    /// `Aboard` exists so that no step carries a made-up right answer for a
    /// number only the machine knows. If it ever became a `Point` again, the
    /// answer written there would be wrong for every child who mixed anything
    /// other than that amount -- and it would be *marked* wrong, which is the
    /// worst failure this page could have.
    #[test]
    fn nothing_claims_to_know_how_much_fuel_was_mixed() {
        for m in every_mission() {
            for s in &m.steps {
                if let Wants::Point { answer, upto } = &s.wants {
                    assert!(
                        *answer >= 1 && answer <= upto,
                        "a step wants {answer} on a track that goes to {upto}"
                    );
                }
            }
            assert_eq!(
                m.steps.iter().filter(|s| s.wants.key() == "aboard").count(),
                1,
                "the fuel reading should be asked exactly once"
            );
        }
    }

    /// Most of a mission happens in the room, not on the screen.
    ///
    /// The point of the whole thing is a paper rocket on a real floor. If the
    /// screen ever carries more of the mission than the room does, the bottle
    /// of vinegar has become decoration and this is a game about a rocket.
    #[test]
    fn most_of_a_mission_is_done_with_your_hands() {
        for m in every_mission() {
            let hands = m.steps.iter().filter(|s| s.hands.is_some()).count();
            assert!(
                hands * 4 >= m.steps.len() * 3,
                "only {hands} of {} steps ask anybody to touch anything",
                m.steps.len()
            );
        }
    }

    /// The launch lean has a band that clears the gap and two ends that do not.
    ///
    /// A knob whose every setting works teaches nothing, and so does a knob
    /// where only one does. The gap is set at 0.72 of the furthest this push
    /// can throw, so `sin(2θ) ≥ 0.72` -- a band from about 23 to 67 degrees,
    /// which is wide enough to be found by a four-year-old waggling a finger
    /// and narrow enough that the ends are visibly hopeless.
    #[test]
    fn the_lean_can_be_got_wrong_at_both_ends_and_right_in_the_middle() {
        let reach = |speed: f64, deg: f64| {
            speed * speed * (2.0 * deg * std::f64::consts::PI / 180.0).sin() / crate::GRAVITY
        };
        for m in every_mission() {
            let Some(Wants::Lean { gap, speed }) =
                m.steps.iter().map(|s| &s.wants).find(|w| w.key() == "lean")
            else {
                panic!("a mission with nothing to lean");
            };
            assert!(reach(*speed, 45.0) > *gap, "the gap cannot be cleared at all");
            assert!(reach(*speed, crate::AIM_LOW) < *gap, "a flat shot clears it, so there is nothing to find");
            assert!(reach(*speed, crate::AIM_HIGH) < *gap, "a steep shot clears it, so there is nothing to find");
        }
    }

    /// Every step says something afterwards, and none of it is a verdict.
    ///
    /// The banned words are the point. "Correct" tells a child about
    /// themselves; what happened and why tells them about the rocket.
    #[test]
    fn every_step_explains_itself_without_passing_judgement() {
        for m in every_mission() {
            for (i, s) in m.steps.iter().enumerate() {
                assert!(!s.say.trim().is_empty(), "step {} asks nothing", i + 1);
                assert!(s.why.len() > 40, "step {} explains nothing", i + 1);
                let low = format!("{} {}", s.say.to_lowercase(), s.why.to_lowercase());
                for banned in ["correct", "incorrect", "well done", "try again"] {
                    assert!(
                        !low.contains(banned),
                        "step {} says '{banned}', which is a verdict",
                        i + 1
                    );
                }
            }
        }
    }

    /// The same day is the same mission, and another go is a different one.
    #[test]
    fn a_mission_is_the_same_mission_every_time() {
        for day in [0, 1, 20_700, 20_819] {
            let a = mission(day, 0);
            let b = mission(day, 0);
            assert_eq!(a.moon, b.moon);
            assert_eq!(a.cup, b.cup);
            assert_eq!(a.tin, b.tin);
            assert_eq!(
                a.steps.iter().map(|s| s.say.clone()).collect::<Vec<_>>(),
                b.steps.iter().map(|s| s.say.clone()).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn another_go_is_a_different_mission() {
        let same = (0..200)
            .filter(|d| {
                let a = mission(*d, 0);
                let b = mission(*d, 1);
                (a.moon, a.cup, a.tin) == (b.moon, b.cup, b.tin)
            })
            .count();
        // Some collisions are inevitable with seven Moons and a handful of
        // cups; most days changing is the promise, not all of them.
        assert!(same < 60, "{same} of 200 second goes were the same mission");
    }

    /// **This test fails the day the owner writes the story, and that is what
    /// it is for.**
    ///
    /// A mission has a beginning, a middle and an end. It does not have a
    /// *want*: "reach the Moon" is a destination, and nobody wants a
    /// coordinate. The sentence that fixes it has to come from the person
    /// whose child this is, so until it arrives this holds the placeholder in
    /// place and makes its absence impossible to forget.
    #[test]
    fn the_want_is_still_waiting_to_be_written() {
        let m = mission(20_819, 0);
        assert_eq!(
            m.want, WANT_PLACEHOLDER,
            "the want has been written -- delete this test, and put the real sentence \
             in front of step 1 where the child will hear it"
        );
    }


    /// Nothing in the console's JSON is missing the comma in front of it.
    ///
    /// This crate has no dependencies, on purpose, so it cannot call a real
    /// parser -- `the_console_is_json_that_parses` in `web` does that, where
    /// `serde_json` already lives. What this catches is the exact bug that got
    /// through on 2026-12-30 and nearly took the whole page down: a field
    /// added without its leading comma, which emits two quoted strings side by
    /// side. No value here is ever empty, so `""` appearing anywhere at all is
    /// that bug and nothing else.
    ///
    /// It is a narrow test with a precise target, which is worth more than a
    /// broad one that would need a parser to be honest.
    #[test]
    fn the_console_json_never_loses_a_comma() {
        for m in every_mission().take(400) {
            let j = m.json();
            assert!(
                !j.contains("\"\""),
                "two strings with nothing between them -- a field is missing its comma:\n{}",
                &j[..j.len().min(400)]
            );
            // And the brackets close, which is the other half of a parse.
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            for c in j.chars() {
                match (in_str, esc, c) {
                    (true, true, _) => esc = false,
                    (true, _, '\\') => esc = true,
                    (true, _, '"') => in_str = false,
                    (true, _, _) => {}
                    (false, _, '"') => in_str = true,
                    (false, _, '{') | (false, _, '[') => depth += 1,
                    (false, _, '}') | (false, _, ']') => depth -= 1,
                    _ => {}
                }
                assert!(depth >= 0, "a bracket closed that was never opened");
            }
            assert_eq!(depth, 0, "the JSON does not close");
            assert!(!in_str, "a string is left open");
        }
    }

    /// Every step the page will be handed names a gesture the page knows.
    ///
    /// The mirror-drift guard. `web` carries the other half of this -- the
    /// console's dispatcher is checked against exactly these keys -- so a new
    /// `Wants` variant cannot reach a page that has no idea what to draw for
    /// it. Same shape as the `Visual::ticks` against `drawLine` pairing that
    /// this repository already needed once.
    #[test]
    fn every_gesture_has_a_name_the_console_knows() {
        const KNOWN: &[&str] = &["nothing", "point", "aboard", "sum", "mix", "burn", "lean"];
        for m in every_mission().take(400) {
            for s in &m.steps {
                assert!(
                    KNOWN.contains(&s.wants.key()),
                    "the console has never heard of a '{}' step",
                    s.wants.key()
                );
            }
        }
        // And nothing in KNOWN has gone stale.
        for k in KNOWN {
            let seen = (0..400)
                .flat_map(|d| mission(d, 0).steps)
                .any(|s| s.wants.key() == *k);
            assert!(seen, "the console can draw a '{k}' that no mission ever asks for");
        }
    }


    /// Read a mission the way a parent would. `cargo test -p lessons
    /// show_a_mission -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn show_a_mission() {
        let m = mission(20_819, 0);
        println!("\n{}  --  Moon at {}, cup {}, tin {}, stars at {:?}", m.title, m.moon, m.cup, m.tin, m.checks);
        println!("why: {}\n", m.want);
        for (i, s) in m.steps.iter().enumerate() {
            println!("{:>2}. [{}]  ({})", i + 1, s.phase, s.wants.key());
            if let Some(h) = &s.hands {
                println!("    hands: {h}");
            }
            println!("    say:   {}", s.say);
            println!("    why:   {}\n", s.why);
        }
    }


    /// The kit says how long a track to draw.
    ///
    /// The console knows the Moon is sixteen spaces away. Nobody else does
    /// until somebody writes it down, and a parent who gets to step 8 with no
    /// track on the floor has already lost the morning.
    #[test]
    fn the_kit_says_what_to_build_before_anybody_starts() {
        for m in every_mission().take(600) {
            assert!(m.kit.len() >= 3, "a kit of {} items is not a kit", m.kit.len());
            let all = m.kit.join(" ");
            assert!(
                all.contains(&format!("{} spaces", m.moon)),
                "the kit never says how long the track is (Moon at {})",
                m.moon
            );
            assert!(
                all.contains(&format!("{} scoops", m.cup)),
                "the kit never says how big the cup is (cup of {})",
                m.cup
            );
            for c in &m.checks {
                assert!(all.contains(&c.to_string()), "checkpoint {c} is never drawn");
            }
        }
    }

    /// Reachability is the one piece of arithmetic here, so it is checked
    /// directly as well as through the missions.
    #[test]
    fn reachable_knows_what_a_cup_can_and_cannot_do() {
        assert!(reachable(15, 3, 5), "5+5+5 is exactly 15");
        assert!(reachable(1, 3, 5), "one space is one small burn");
        assert!(reachable(15, 3, 7), "7+7+1");
        assert!(!reachable(16, 3, 5), "three cups of 5 cannot make 16");
        assert!(!reachable(0, 3, 5), "a Moon on the launch pad is not a mission");
        assert!(!reachable(5, 0, 5), "no burns, no journey");
        assert!(!reachable(5, 3, 0), "no cup, no journey");
    }
}
