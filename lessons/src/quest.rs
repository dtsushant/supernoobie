//! # quest — a world to walk about in, with a rocket to build
//!
//! ## Why this replaced a console
//!
//! The first answer to the owner's rocket blueprint was a launch console: ten
//! sheets of paper, a fuel gauge and a number to tap on each one. He looked at
//! it and said, on 2026-12-31:
//!
//! > *"looking at it i have no idea what you built, i want something my kid can
//! > play like a game moving the character around and solving problems, its a
//! > list of reading long paragraph and clicking on no. on several screen, i
//! > was expecting something to load on a canvas where a character finds items
//! > to build a rocket, a distant moon seen somewhere calculate the baking soda
//! > and acetic acid solution (or fart on a gas chamber because kids find it
//! > funny) and load of to the fuel tank and do a lift up with every problem
//! > solved"*
//!
//! He is right, and the mistake is worth naming because this codebase keeps
//! making it: **a worksheet with a theme painted on it is still a worksheet.**
//! The console was honest about the mathematics and completely wrong about what
//! a four-year-old does with a screen. He does not read a phase heading and
//! consider his fuel budget. He drags a person about and pokes things.
//!
//! So the unit here is not a step. It is a **place**. There is one world, you
//! walk a character through it, and the things lying about in it are the
//! lesson. Solving something changes the world visibly -- a part leaves the
//! ground and appears on the rocket, the tank fills up, the rocket goes.
//!
//! ## The rules this module exists to keep
//!
//! - **Nothing to read.** Every line a child is shown is one short sentence.
//!   [`a_child_is_never_shown_a_paragraph`] fails the build at 80 characters,
//!   because that is the complaint, and a rule nobody can breach by accident is
//!   the only kind that survives.
//! - **Every puzzle is solvable from what is on the screen.** The same
//!   guarantee [`crate::build`] makes, for the same reason.
//! - **Nothing is marked.** There is no right-answer tick anywhere here. The
//!   tank either reaches the line or fizzes over the top, and the rocket either
//!   goes or does not.
//!
//! ## What Rust owns and what the page owns
//!
//! Rust owns **where everything is** and **what everything asks**: the width of
//! the world, the spot each prop stands on, the Moon's place in the sky, the
//! recipe, and the guarantee that the recipe can be made. The page owns walking,
//! drawing and animating, which have no mathematics in them to get wrong.

use crate::day::Seed;

/// What a thing lying about in the world is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The pointy bit. Lying on the ground, waiting to be counted.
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

    /// Whether finding this bolts a part onto the rocket.
    pub fn is_part(self) -> bool {
        matches!(self, Kind::Nose | Kind::Body | Kind::Fins)
    }
}

/// What you have to do to pick a thing up.
///
/// Every one is a gesture. None of them is four buttons with one right answer,
/// and none of them has anything to read.
#[derive(Clone, Debug, PartialEq)]
pub enum Puzzle {
    /// Touch each one, and the counting happens out loud.
    Count { things: u32 },
    /// Two of the numbers on the ground add up to this one.
    Pair { cards: Vec<u32>, target: u32 },
    /// Some are already on. Put the rest on.
    More { has: u32, needs: u32 },
    /// Fill the tank to the line out of three taps, and do not go over.
    Mix(Recipe),
    /// Nothing. Walk up and press it.
    Press,
}

impl Puzzle {
    pub fn key(&self) -> &'static str {
        match self {
            Puzzle::Count { .. } => "count",
            Puzzle::Pair { .. } => "pair",
            Puzzle::More { .. } => "more",
            Puzzle::Mix(_) => "mix",
            Puzzle::Press => "press",
        }
    }
}

/// The fuel, and the three things that go into it.
///
/// **Vinegar is always worth one.** Not for flavour: it is what guarantees
/// every target can be reached, from any total below it, without a search.
/// With a 1 in the set there is no arrangement of taps that can strand a
/// child above zero and below the line, which is the whole of the solvability
/// proof and is why it is a rule rather than a roll of the dice.
#[derive(Clone, Debug, PartialEq)]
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
    /// The fewest taps that reach the line exactly.
    ///
    /// Used by the tests to insist a mix is worth doing: a target you can hit
    /// in one tap is a button, not a puzzle.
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

/// A thing standing in the world.
#[derive(Clone, Debug)]
pub struct Prop {
    /// How far along the world it stands, in metres.
    pub at: f64,
    pub kind: Kind,
    /// What it is, in two or three words. Shown on a label above it.
    pub name: String,
    /// The one line a child is shown when they walk up to it. One sentence.
    pub say: String,
    pub puzzle: Puzzle,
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
    /// The character, ready for `cutoutGroup`. Theirs if they have made one.
    pub who: String,
}

/// How tall a person is drawn, in metres. The same figure `flap.js` uses, so
/// the two games are the same size of world.
pub const TALL: f64 = 1.8;

/// The world for a day.
pub fn quest(day: i64, attempt: u32, who: String) -> Quest {
    let mut s = Seed::new(crate::day::mix(
        (day as u64) ^ u64::from(attempt).wrapping_mul(0x51_7C_C1_B7),
    ));

    // Five places, evenly spread with a bit of wobble, far enough apart that
    // walking between them is a journey rather than a twitch.
    let gap = 11.0;
    let first = 9.0;
    let mut at = Vec::new();
    for i in 0..5 {
        let wobble = s.between(-12, 12) as f64 / 10.0;
        at.push(first + gap * i as f64 + wobble);
    }
    let width = at[4] + 9.0;

    let things = s.between(3, 9) as u32;

    let target = s.between(5, 9) as u32;
    let a = s.between(1, (target - 1) as i64) as u32;
    let mut cards = vec![a, target - a];
    while cards.len() < 5 {
        cards.push(s.between(1, 9) as u32);
    }
    let order = s.order(cards.len());
    let cards: Vec<u32> = order.iter().map(|i| cards[*i]).collect();

    let needs = s.pick(&[3u32, 4, 4, 6]);
    let has = s.between(1, (needs - 1) as i64) as u32;

    let soda = s.pick(&[2u32, 2, 3]);
    let fart = s.pick(&[3u32, 4, 5]);
    let fuel = Recipe {
        target: s.between(7, 14) as u32,
        soda,
        vinegar: 1,
        fart,
    };

    let props = vec![
        Prop {
            at: at[0],
            kind: Kind::Nose,
            name: "the nose cone".into(),
            say: format!("Touch all {things} stars to pick it up."),
            puzzle: Puzzle::Count { things },
        },
        Prop {
            at: at[1],
            kind: Kind::Body,
            name: "the body".into(),
            say: format!("Tap two that make {target}."),
            puzzle: Puzzle::Pair { cards, target },
        },
        Prop {
            at: at[2],
            kind: Kind::Fins,
            name: "the fins".into(),
            say: format!("It wants {needs} \u{2014} put the rest on."),
            puzzle: Puzzle::More { has, needs },
        },
        Prop {
            at: at[3],
            kind: Kind::Chamber,
            name: "the gas chamber".into(),
            say: format!("Fill it to {} \u{2014} and do not go over!", fuel.target),
            puzzle: Puzzle::Mix(fuel),
        },
        Prop {
            at: at[4],
            kind: Kind::Pad,
            name: "the launch pad".into(),
            say: "Everything is on \u{2014} press it!".into(),
            puzzle: Puzzle::Press,
        },
    ];

    Quest {
        slug: "mission".into(),
        title: "Get to the Moon".into(),
        width,
        start: 1.0,
        moon: Moon { x: 0.80, y: 0.17, r: 0.075 },
        props,
        who,
    }
}

// --------------------------------------------------------------------------
// The JSON the page reads.
// --------------------------------------------------------------------------

impl Puzzle {
    fn json(&self, out: &mut String) {
        out.push('{');
        crate::quote("kind", out);
        out.push(':');
        crate::quote(self.key(), out);
        match self {
            Puzzle::Count { things } => out.push_str(&format!(",\"things\":{things}")),
            Puzzle::Pair { cards, target } => {
                out.push_str(",\"cards\":[");
                for (i, c) in cards.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&c.to_string());
                }
                out.push_str(&format!("],\"target\":{target}"));
            }
            Puzzle::More { has, needs } => out.push_str(&format!(",\"has\":{has},\"needs\":{needs}")),
            Puzzle::Mix(r) => out.push_str(&format!(
                ",\"target\":{},\"soda\":{},\"vinegar\":{},\"fart\":{}",
                r.target, r.soda, r.vinegar, r.fart
            )),
            Puzzle::Press => {}
        }
        out.push('}');
    }
}

impl Quest {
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
        out.push_str(&format!(
            ",\"width\":{:.3},\"start\":{:.3},\"tall\":{TALL:.3}",
            self.width, self.start
        ));
        out.push_str(&format!(
            ",\"moon\":{{\"x\":{:.4},\"y\":{:.4},\"r\":{:.4}}}",
            self.moon.x, self.moon.y, self.moon.r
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
            out.push_str(&format!(",\"at\":{:.3},\"part\":", p.at));
            out.push_str(if p.kind.is_part() { "true" } else { "false" });
            out.push_str(",\"puzzle\":");
            p.puzzle.json(&mut out);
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

    /// **The complaint, as a build failure.**
    ///
    /// *"its a list of reading long paragraph"* -- 2026-12-31. The console this
    /// replaced showed a phase heading, a paragraph of what to do in the room,
    /// a question, and then a paragraph of why, to somebody who cannot read.
    ///
    /// Eighty characters is about one spoken sentence. The number matters less
    /// than that the rule cannot be breached by accident: the next person to
    /// add a prop here, including me next week, cannot quietly write a
    /// paragraph into it.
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

    /// Every puzzle can be solved from what is on the screen.
    ///
    /// The same promise `crate::build` makes. A pair that is not there, or a
    /// tank line that cannot be reached, is a child concluding they are stupid.
    #[test]
    fn every_puzzle_can_be_solved() {
        for q in every_quest() {
            for p in &q.props {
                match &p.puzzle {
                    Puzzle::Count { things } => assert!(*things >= 1, "nothing to count"),
                    Puzzle::Pair { cards, target } => {
                        let found = cards
                            .iter()
                            .enumerate()
                            .any(|(i, a)| cards.iter().skip(i + 1).any(|b| a + b == *target));
                        assert!(found, "no two of {cards:?} make {target}");
                    }
                    Puzzle::More { has, needs } => {
                        assert!(has < needs, "{has} of {needs} leaves nothing to add");
                        assert!(*has >= 1, "none on at all is not 'some are on'");
                    }
                    Puzzle::Mix(r) => {
                        assert_eq!(r.vinegar, 1, "without a 1 the tank can strand somebody");
                        assert!(r.fewest() < u32::MAX, "the line cannot be reached");
                        assert!(
                            r.target > r.soda.max(r.fart),
                            "a line of {} is one tap away",
                            r.target
                        );
                        assert!(r.fewest() >= 2, "the tank fills in one tap");
                    }
                    Puzzle::Press => {}
                }
            }
        }
    }

    /// **The tank can always be rescued, from anywhere below the line.**
    ///
    /// This is why vinegar is nailed to 1 rather than rolled. From any total
    /// under the target there is a tap that does not overshoot, so a child can
    /// never be stuck staring at a tank they cannot finish and cannot empty.
    #[test]
    fn the_tank_can_be_finished_from_wherever_it_has_got_to() {
        for q in every_quest().take(500) {
            for p in &q.props {
                if let Puzzle::Mix(r) = &p.puzzle {
                    for got in 0..r.target {
                        let left = r.target - got;
                        assert!(
                            left >= r.vinegar,
                            "stuck at {got} of {} with nothing small enough",
                            r.target
                        );
                    }
                }
            }
        }
    }

    /// The world is walkable, in order, and everything is standing in it.
    #[test]
    fn the_world_holds_everything_it_describes() {
        for q in every_quest() {
            assert_eq!(q.props.len(), 5, "a world with the wrong number of places");
            assert!(
                q.start >= 0.0 && q.start < q.props[0].at,
                "the walk starts past the first thing"
            );
            let mut last = q.start;
            for p in &q.props {
                assert!(p.at > last, "{} stands behind the one before it", p.name);
                assert!(
                    p.at - last >= 5.0,
                    "{} is {:.1}m from the last -- too close to be a journey",
                    p.name,
                    p.at - last
                );
                assert!(p.at + 2.0 < q.width, "{} is off the end of the world", p.name);
                last = p.at;
            }
            assert_eq!(q.props[4].kind, Kind::Pad, "the launch pad is not last");
            assert_eq!(
                q.props.iter().filter(|p| p.kind.is_part()).count(),
                3,
                "a rocket needs three parts"
            );
            assert!(q.moon.x > 0.5 && q.moon.x < 1.0, "the Moon is not in the far sky");
            assert!(q.moon.y > 0.0 && q.moon.y < 0.4, "the Moon is not high up");
        }
    }

    /// The same day is the same world; another go is a different one.
    #[test]
    fn a_world_is_the_same_world_every_time() {
        for day in [0, 1, 20_819] {
            assert_eq!(quest(day, 0, "{}".into()).json(), quest(day, 0, "{}".into()).json());
        }
    }

    #[test]
    fn another_go_is_a_different_world() {
        let same = (0..300)
            .filter(|d| quest(*d, 0, "{}".into()).json() == quest(*d, 1, "{}".into()).json())
            .count();
        assert_eq!(same, 0, "{same} of 300 second goes were the same world");
    }

    /// The JSON never loses a comma.
    ///
    /// `crate::quote` writes `"name"` and nothing else, so the comma is the
    /// caller's job. One was missed on 2026-12-30 and emitted two strings side
    /// by side, which `JSON.parse` refuses -- a page that cannot start, with
    /// every Rust test passing. No value here is ever empty, so `""` appearing
    /// at all is that bug. `web` carries the real parser.
    #[test]
    fn the_world_json_never_loses_a_comma() {
        for q in every_quest().take(400) {
            let j = q.json();
            assert!(
                !j.contains("\"\""),
                "a field is missing its comma:\n{}",
                &j[..j.len().min(300)]
            );
            let mut depth = 0i32;
            let (mut in_str, mut esc) = (false, false);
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
        }
    }

    /// Every puzzle names a gesture the page knows how to draw.
    #[test]
    fn every_puzzle_has_a_name_the_page_knows() {
        const KNOWN: &[&str] = &["count", "pair", "more", "mix", "press"];
        for q in every_quest().take(200) {
            for p in &q.props {
                assert!(KNOWN.contains(&p.puzzle.key()), "no drawing for {:?}", p.puzzle.key());
            }
        }
        for k in KNOWN {
            assert!(
                (0..50)
                    .flat_map(|d| quest(d, 0, "{}".into()).props)
                    .any(|p| p.puzzle.key() == *k),
                "the page can draw a {k:?} nothing ever asks for"
            );
        }
    }

    #[test]
    fn fewest_counts_the_taps_it_really_takes() {
        // 10 from 3s, 2s and 1s: 3+3+3+1 is four taps and nothing is shorter.
        let r = Recipe { target: 10, soda: 2, vinegar: 1, fart: 3 };
        assert_eq!(r.fewest(), 4);
        // 9 from 5s and 2s: 5+2+2 is three.
        let r = Recipe { target: 9, soda: 2, vinegar: 1, fart: 5 };
        assert_eq!(r.fewest(), 3);
        // A line one fart away is one tap -- which the solvability test bans.
        let r = Recipe { target: 5, soda: 2, vinegar: 1, fart: 5 };
        assert_eq!(r.fewest(), 1);
    }

    /// Read a world the way a child meets it: `cargo test -p lessons
    /// show_a_world -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn show_a_world() {
        let q = quest(20_819, 0, "{}".into());
        println!("\n{} -- {:.0}m wide, you start at {:.0}", q.title, q.width, q.start);
        for p in &q.props {
            println!("  {:>5.1}m  {:<16} {:<8} {}", p.at, p.name, p.puzzle.key(), p.say);
            if let Puzzle::Mix(r) = &p.puzzle {
                println!(
                    "            soda {} - vinegar {} - fart {} -> line at {} in {} taps",
                    r.soda, r.vinegar, r.fart, r.target, r.fewest()
                );
            }
        }
    }
}
