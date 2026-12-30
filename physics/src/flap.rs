//! # flap — a corridor, and whether it can be flown
//!
//! The simplest game there is: you go forward whether you like it or not, you
//! fall, and the only control you have is a push upward. Walls with holes in
//! them arrive. That is the whole of it.
//!
//! ## Why the push is an impulse and not a speed
//!
//! The famous version of this game *sets* your upward speed on every tap: it
//! throws away whatever you were doing and starts you again at the same
//! number. That is easy to tune and it is not true of anything.
//!
//! Here a fart is [`Hop::puff`] -- an **impulse**, `v -> v + p`, the same one
//! the aiming lesson uses -- so it adds to what you already had. Two in quick
//! succession stack and send you at the ceiling; one while already rising is
//! mostly wasted. Nobody is told this. It is simply true, and a player works
//! it out in about four attempts, which is the only kind of teaching this site
//! is trying to do.
//!
//! ## A level you cannot fly is a bug, not a difficulty
//!
//! [`Corridor::flyable`] flies the corridor with a dull, mechanical pilot and
//! says whether it survives. A generated level that this pilot cannot finish
//! is not hard, it is broken, and [`Corridor::make`] is only allowed to
//! produce ones that it can.

use crate::fall::Fall;
use crate::hop::Hop;
use plotkit::Cx;

/// A wall with a hole in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// How far along the corridor it stands.
    pub at: f64,
    /// The bottom of the hole.
    pub low: f64,
    /// The top of the hole.
    pub high: f64,
}

impl Wall {
    /// The middle of the hole -- what a pilot aims at.
    pub fn middle(&self) -> f64 {
        (self.low + self.high) / 2.0
    }
}

/// The corridor itself: how fast you are carried along, what pulls you down,
/// what one fart is worth, and what you have to get through.
#[derive(Clone, Debug)]
pub struct Corridor {
    pub across: f64,
    pub fall: Fall,
    /// What one fart adds to your upward speed.
    pub push: f64,
    pub floor: f64,
    pub ceiling: f64,
    pub walls: Vec<Wall>,
}

/// How often the pilot -- and the page -- looks at the world. A sixtieth,
/// because that is the rate a screen redraws at and a mechanic that only works
/// at a finer step than the player can act on is not the mechanic they are
/// playing.
pub const TICK: f64 = 1.0 / 60.0;

impl Corridor {
    /// Where a flight starts: a third of the way up, going along, going
    /// nowhere vertically.
    pub fn start(&self) -> (Cx, Cx) {
        (Cx::new(0.0, self.floor + (self.ceiling - self.floor) / 3.0), Cx::new(self.across, 0.0))
    }

    /// Fly it with a pilot who has no judgement at all: look a quarter of a
    /// second ahead, and fart if that lands you below what you are aiming at.
    ///
    /// The point is that it is dull. A clever pilot proving a corridor flyable
    /// says only that a clever pilot could fly it; a stupid one proves there is
    /// room to be stupid in, which is what a first level needs.
    ///
    /// Gives back how far it got before something went wrong, and how many
    /// walls it cleared.
    pub fn fly(&self) -> (f64, usize) {
        const LOOK: f64 = 0.25;
        let (from, launch) = self.start();
        let mut hop = Hop::new(self.fall, from, launch);
        let mut t = 0.0;
        let mut cleared = 0;
        let mut last_x = from.re;
        // Never two farts in consecutive ticks: a pilot that may fart sixty
        // times a second is not playing the same game as a thumb.
        let mut rested = 99;

        while cleared < self.walls.len() && t < 600.0 {
            let here = hop.at(t);
            let rise = hop.velocity(t).im;

            if here.im <= self.floor || here.im >= self.ceiling {
                return (here.re, cleared);
            }
            // Did we just pass through a wall?
            if let Some(w) = self.walls.get(cleared) {
                if last_x < w.at && here.re >= w.at {
                    if here.im < w.low || here.im > w.high {
                        return (here.re, cleared);
                    }
                    cleared += 1;
                }
            }

            let aim = self.walls.get(cleared).map_or((self.floor + self.ceiling) / 2.0, Wall::middle);
            let ahead = here.im + rise * LOOK;
            // `rise <= 0` is the whole of the pilot's wisdom, and it is the
            // lesson the game is for. A fart ADDS to what you have, so one let
            // go while already going up stacks on the last one and puts you
            // through the ceiling. Wait until you are falling and each one is
            // worth the same as the first. A player works this out by dying of
            // it; the pilot is simply told.
            if ahead < aim && rise <= 0.0 && rested >= 4 && here.im < self.ceiling - 1.0 {
                hop = hop.puff(t, Cx::new(0.0, self.push));
                rested = 0;
            } else {
                rested += 1;
            }

            last_x = here.re;
            t += TICK;
        }
        (hop.at(t).re, cleared)
    }

    /// Can a dull pilot get all the way through?
    pub fn flyable(&self) -> bool {
        self.fly().1 == self.walls.len()
    }

    /// Build one. Deterministic in `seed`, so a corridor can be named by a
    /// number and sent to somebody else as a link.
    ///
    /// The holes wander up and down but never further than a fart can follow
    /// between one wall and the next, which is what keeps it flyable rather
    /// than hoping.
    pub fn make(seed: u64, walls: usize) -> Corridor {
        let mut r = Shuffle::new(seed);
        let (floor, ceiling) = (0.0, 10.0);
        let push = 4.4;
        let across = 4.0;
        let spacing = 5.2;
        // How tall the hole is. It tightens as you go, but never past what the
        // dull pilot can thread.
        let mut list = Vec::with_capacity(walls);
        let mut middle = (floor + ceiling) / 2.0;
        for k in 0..walls {
            let tight = (k as f64 / 24.0).min(1.0);
            let hole = 4.6 - 1.5 * tight;
            // The next hole is within reach of the last one. A step bigger
            // than this is what makes a level that looks fine and cannot be
            // flown.
            let step = 2.2 * (r.unit() - 0.5) * 2.0;
            middle = (middle + step).clamp(floor + hole / 2.0 + 1.0, ceiling - hole / 2.0 - 1.0);
            list.push(Wall { at: spacing * (k as f64 + 2.0), low: middle - hole / 2.0, high: middle + hole / 2.0 });
        }
        Corridor { across, fall: Fall::vacuum(9.81), push, floor, ceiling, walls: list }
    }
}

/// A plain integer shuffle. Not random, repeatable, and enough for deciding
/// where a hole goes.
struct Shuffle(u64);

impl Shuffle {
    fn new(seed: u64) -> Shuffle {
        Shuffle(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE GUARANTEE. Not "most seeds work".
    #[test]
    fn every_corridor_can_be_flown() {
        for seed in 0..400u64 {
            let c = Corridor::make(seed, 30);
            let (got, cleared) = c.fly();
            assert!(c.flyable(), "corridor {seed} stops at {got:.1} m having cleared {cleared} of 30");
        }
    }

    #[test]
    fn a_corridor_is_the_same_corridor_every_time() {
        assert_eq!(Corridor::make(7, 12).walls, Corridor::make(7, 12).walls);
        assert_ne!(Corridor::make(7, 12).walls, Corridor::make(8, 12).walls);
    }

    /// Every hole has to be reachable from the one before it. A corridor can
    /// be flyable by luck; this is the property that makes it flyable on
    /// purpose.
    #[test]
    fn no_hole_is_further_from_the_last_than_a_fart_can_follow() {
        for seed in 0..200u64 {
            let c = Corridor::make(seed, 30);
            for pair in c.walls.windows(2) {
                let climb = (pair[1].middle() - pair[0].middle()).abs();
                let gap_time = (pair[1].at - pair[0].at) / c.across;
                // What one fart buys in that time, as a ceiling on the ask.
                let reach = c.push * gap_time;
                assert!(climb < reach, "seed {seed}: the hole moves {climb:.2} m with {reach:.2} m of fart to do it in");
            }
        }
    }

    #[test]
    fn every_hole_sits_inside_the_corridor() {
        for seed in 0..200u64 {
            let c = Corridor::make(seed, 40);
            for w in &c.walls {
                assert!(w.low > c.floor, "seed {seed}: a hole opens below the floor");
                assert!(w.high < c.ceiling, "seed {seed}: a hole opens above the ceiling");
                assert!(w.high - w.low > 2.5, "seed {seed}: a hole only {:.2} m tall", w.high - w.low);
            }
        }
    }

    /// A fart ADDS. Two of them are worth two, which is the whole mechanic and
    /// the reason spamming sends you at the ceiling rather than hovering.
    #[test]
    fn two_farts_are_worth_two_farts() {
        let fall = Fall::vacuum(9.81);
        let one = Hop::new(fall, Cx::new(0.0, 0.0), Cx::new(1.0, 0.0)).puff(0.1, Cx::new(0.0, 3.0));
        let two = Hop::new(fall, Cx::new(0.0, 0.0), Cx::new(1.0, 0.0))
            .puff(0.1, Cx::new(0.0, 3.0))
            .puff(0.1, Cx::new(0.0, 3.0));
        let (a, b) = (one.velocity(0.2).im, two.velocity(0.2).im);
        assert!((b - a - 3.0).abs() < 1e-9, "the second fart should add another 3, and it adds {:.3}", b - a);
    }
}
