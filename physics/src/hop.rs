//! # hop — a jump, and what a well-aimed fart does to it
//!
//! ## The formula
//!
//! ```text
//!     v  ->  v + p
//! ```
//!
//! That is the whole of it. A **puff** does not set your speed and does not
//! add to your speed: it adds to your *velocity*, which is an arrow, so the
//! result depends on which way you were already going. Fart straight down
//! while rising and you rise faster. Fart straight down while falling and you
//! barely change. Fart sideways and you keep every bit of the height you had.
//!
//! Between puffs nothing is happening but [`Fall`](crate::fall::Fall), which
//! Galileo already settled. So a hop is a small number of closed-form legs
//! stitched together, and it is never simulated — ask for the position at a
//! time and you get the answer, not the thousandth step of a loop.
//!
//! ## Sideways is the same equation with gravity switched off
//!
//! With the air in the way, the two directions separate: drag proportional to
//! speed pulls on each component independently. So the across-the-page motion
//! is `Fall` with `g = 0`, and there is no second set of equations to keep in
//! step with the first. Switch gravity off and `distance` becomes
//!
//! ```text
//!     x(t)  =  v tau ( 1 - e^{-t/tau} )        and in a vacuum, just  v t
//! ```
//!
//! which is exactly the drift you want.
//!
//! ## The result worth finding by playing
//!
//! From level ground, in a vacuum, **45 degrees goes furthest**, and any two
//! angles that add to 90 go exactly the same distance — 30 and 60 land on the
//! same spot. Nobody should be told either of those. They are what a player
//! finds in about ten throws, and `a_level_hop_goes_furthest_at_forty_five_degrees`
//! is the test that keeps the game honest enough for them to find it.
//!
//! Put air in the way and the best angle drops below 45, because height
//! bought at the top is paid for in drag all the way along. That is also a
//! test, and it is the reason the vacuum is worth meeting first.

use crate::fall::Fall;
use plotkit::{Cx, Shape};
use std::f64::consts::TAU;

/// A push delivered at an instant: a change in velocity, not a speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    /// When, measured from the launch.
    pub at: f64,
    /// How much velocity it adds, and in which direction.
    pub push: Cx,
}

/// A jump from somewhere, with puffs along the way.
///
/// Up is positive `im`, which is the opposite of [`Fall`]'s downward `v0`;
/// the conversion happens in one place, in [`Hop::leg`], so nothing else has
/// to remember it.
#[derive(Clone, Debug)]
pub struct Hop {
    /// Gravity, and whether there is any air.
    pub fall: Fall,
    /// Where the jump starts.
    pub from: Cx,
    /// The velocity it starts with.
    pub launch: Cx,
    /// Kept in launch order by [`Hop::puff`], so [`Hop::state`] can walk them
    /// without sorting on every frame.
    puffs: Vec<Puff>,
}

impl Hop {
    /// A jump with a speed and an angle, which is how a player aims.
    ///
    /// `angle` is in radians from the ground, so `TAU / 8` is 45 degrees.
    pub fn aimed(fall: Fall, from: Cx, speed: f64, angle: f64) -> Hop {
        Hop {
            fall,
            from,
            launch: Cx::polar(speed, angle),
            puffs: Vec::new(),
        }
    }

    /// A jump with the velocity given outright.
    pub fn new(fall: Fall, from: Cx, launch: Cx) -> Hop {
        Hop {
            fall,
            from,
            launch,
            puffs: Vec::new(),
        }
    }

    /// Add a puff, keeping the list in time order.
    ///
    /// A puff at or before the launch is folded straight into the launch
    /// velocity rather than stored, because "a push at t = 0" and "launched
    /// harder" are the same jump and should not be two code paths.
    pub fn puff(mut self, at: f64, push: Cx) -> Hop {
        if at <= 0.0 {
            self.launch = self.launch + push;
            return self;
        }
        let k = self
            .puffs
            .iter()
            .position(|p| p.at > at)
            .unwrap_or(self.puffs.len());
        self.puffs.insert(k, Puff { at, push });
        self
    }

    /// The puffs, in time order.
    pub fn puffs(&self) -> &[Puff] {
        &self.puffs
    }

    /// Across the page: the same fall with gravity switched off.
    fn sideways(&self) -> Fall {
        Fall {
            g: 0.0,
            tau: self.fall.tau,
        }
    }

    /// One closed-form leg: where it gets to, and how fast it is going there.
    fn leg(&self, from: Cx, v: Cx, dt: f64) -> (Cx, Cx) {
        if dt <= 0.0 {
            return (from, v);
        }
        let across = self.sideways().distance(v.re, dt);
        let down = self.fall.distance(-v.im, dt);
        let vx = self.sideways().speed(v.re, dt);
        let vy = -self.fall.speed(-v.im, dt);
        (Cx::new(from.re + across, from.im - down), Cx::new(vx, vy))
    }

    /// Where it is and how fast it is going, `t` after the launch.
    pub fn state(&self, t: f64) -> (Cx, Cx) {
        let mut p = self.from;
        let mut v = self.launch;
        let mut clock = 0.0;
        for puff in &self.puffs {
            if puff.at > t {
                break;
            }
            let (np, nv) = self.leg(p, v, puff.at - clock);
            p = np;
            v = nv + puff.push;
            clock = puff.at;
        }
        self.leg(p, v, t - clock)
    }

    /// Where it is, `t` after the launch.
    pub fn at(&self, t: f64) -> Cx {
        self.state(t).0
    }

    /// How fast it is going, `t` after the launch.
    pub fn velocity(&self, t: f64) -> Cx {
        self.state(t).1
    }

    /// When it comes down to `floor`, or `None` if it never does.
    ///
    /// A puff can send it back up, so the height is **not** one rise and one
    /// fall and a plain bisection would find the wrong crossing. This walks
    /// forward until it is first below the floor and only then bisects, so the
    /// answer is always the *first* landing.
    pub fn lands(&self, floor: f64) -> Option<f64> {
        if self.from.im <= floor && self.launch.im <= 0.0 && self.puffs.is_empty() {
            return Some(0.0);
        }
        let step = 1.0 / 240.0;
        let mut t = 0.0;
        let mut prev = self.from.im;
        // Start the walk after the launch so a jump that begins exactly on the
        // floor is not reported as landing at once.
        while t < 600.0 {
            let next = t + step;
            let h = self.at(next).im;
            if h <= floor && next > 0.0 && (prev > floor || t > 0.0) && h < prev {
                let (mut lo, mut hi) = (t, next);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if self.at(mid).im > floor {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                return Some(0.5 * (lo + hi));
            }
            prev = h;
            t = next;
        }
        None
    }

    /// How far across it gets before landing.
    pub fn range(&self, floor: f64) -> Option<f64> {
        self.lands(floor).map(|t| self.at(t).re - self.from.re)
    }

    /// The highest it gets before landing, as `(when, where)`.
    pub fn apex(&self, floor: f64) -> (f64, Cx) {
        let until = self.lands(floor).unwrap_or(10.0);
        let n = 2000;
        let mut best = (0.0, self.from);
        for k in 0..=n {
            let t = until * k as f64 / n as f64;
            let p = self.at(t);
            if p.im > best.1.im {
                best = (t, p);
            }
        }
        best
    }

    /// The best angle at this speed, and how far it carries — found by
    /// looking, because with air in the way there is no formula for it.
    ///
    /// This is the function a level designer needs and a player must never
    /// see. A gap set beyond what `furthest` returns cannot be crossed, and a
    /// level that cannot be beaten teaches a child the wrong lesson about
    /// themselves — the same reason `every_puzzle_has_an_answer` was built
    /// before the gate toy it guards.
    pub fn furthest(fall: Fall, from: Cx, speed: f64, floor: f64) -> (f64, f64) {
        let mut best = (0.0, f64::NEG_INFINITY);
        // One degree is finer than any angle a finger can set.
        for d in 1..90 {
            let a = d as f64 * TAU / 360.0;
            let hop = Hop::aimed(fall, from, speed, a);
            if let Some(r) = hop.range(floor) {
                if r > best.1 {
                    best = (a, r);
                }
            }
        }
        best
    }

    /// Whether a gap from `near` to `far` can be crossed at this speed.
    ///
    /// Deliberately asks for a margin: a gap you clear only at exactly the
    /// perfect angle is a gap nobody clears.
    pub fn clearable(fall: Fall, from: Cx, speed: f64, far: f64, floor: f64) -> bool {
        let (_, reach) = Hop::furthest(fall, from, speed, floor);
        from.re + reach > far + 0.15 * reach
    }

    /// The arc it flies, as a curve.
    pub fn path(&self, floor: f64) -> Shape {
        let until = self.lands(floor).unwrap_or(10.0).max(1e-6);
        let me = self.clone();
        Shape::param(move |t| me.at(t), 0.0, until, 160)
    }
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::fall::gravity::EARTH;


    fn deg(d: f64) -> f64 {
        d * TAU / 360.0
    }

    fn level(speed: f64, angle_deg: f64) -> Hop {
        Hop::aimed(
            Fall::vacuum(EARTH),
            Cx::new(0.0, 0.0),
            speed,
            deg(angle_deg),
        )
    }

    /// Step the real differential equation in tiny pieces and see whether the
    /// closed form agrees. This is the only test here that would catch an
    /// algebra slip in [`Hop::leg`]; the rest would all pass a consistently
    /// wrong formula.
    fn integrated(hop: &Hop, until: f64, steps: usize) -> Cx {
        let dt = until / steps as f64;
        let mut p = hop.from;
        let mut v = hop.launch;
        let acc = |v: Cx| match hop.fall.tau {
            None => Cx::new(0.0, -hop.fall.g),
            Some(tau) => Cx::new(-v.re / tau, -hop.fall.g - v.im / tau),
        };
        for k in 0..steps {
            let t = k as f64 * dt;
            for puff in hop.puffs() {
                if puff.at > t && puff.at <= t + dt {
                    v = v + puff.push;
                }
            }
            // Midpoint, which is enough at this step size and short enough to
            // be obviously right.
            let vm = v + acc(v) * Cx::new(0.5 * dt, 0.0);
            let pm = p + v * Cx::new(0.5 * dt, 0.0);
            let _ = pm;
            p = p + vm * Cx::new(dt, 0.0);
            v = v + acc(vm) * Cx::new(dt, 0.0);
        }
        p
    }

    /// ★ The result the game exists to let somebody find for themselves.
    #[test]
    fn a_level_hop_goes_furthest_at_forty_five_degrees() {
        let mut best = (0.0, -1.0);
        for d in 1..90 {
            let r = level(10.0, d as f64).range(0.0).expect("it must land");
            if r > best.1 {
                best = (d as f64, r);
            }
        }
        assert!(
            (best.0 - 45.0).abs() <= 1.0,
            "the furthest angle came out at {} degrees, not 45 -- if this \
             moved, the game is quietly teaching the wrong thing",
            best.0
        );
    }

    /// ★ Two angles that add to ninety land on the same spot.
    #[test]
    fn complementary_angles_carry_the_same_distance() {
        for (a, b) in [(20.0, 70.0), (30.0, 60.0), (10.0, 80.0)] {
            let ra = level(12.0, a).range(0.0).unwrap();
            let rb = level(12.0, b).range(0.0).unwrap();
            assert!(
                (ra - rb).abs() < 1e-3,
                "{a} degrees reached {ra} but {b} degrees reached {rb}"
            );
        }
    }

    /// Range goes as the square of the speed, which is why a small extra bean
    /// is worth so much.
    #[test]
    fn twice_the_speed_is_four_times_the_distance() {
        let one = level(6.0, 45.0).range(0.0).unwrap();
        let two = level(12.0, 45.0).range(0.0).unwrap();
        assert!(
            (two / one - 4.0).abs() < 1e-3,
            "doubling the speed multiplied the range by {}",
            two / one
        );
    }

    /// ★ The whole point of a puff: it adds as an arrow. Launched at 45 and
    /// puffed straight up, the new speed is NOT the two speeds added.
    #[test]
    fn a_puff_adds_to_the_velocity_as_an_arrow_not_as_a_number() {
        let hop = level(10.0, 45.0).puff(0.3, Cx::new(0.0, 4.0));
        let before = hop.velocity(0.3 - 1e-6);
        let after = hop.velocity(0.3 + 1e-6);
        let sum = before + Cx::new(0.0, 4.0);
        assert!(
            (after - sum).abs() < 1e-3,
            "a puff of 4 straight up turned {before} into {after}, not {sum}"
        );
        assert!(
            (after.abs() - (before.abs() + 4.0)).abs() > 0.1,
            "the speeds happened to add, so this test is not watching anything"
        );
    }

    /// A puff in the direction of travel buys distance.
    #[test]
    fn a_puff_mid_flight_carries_it_further() {
        let plain = level(10.0, 45.0);
        let puffed = level(10.0, 45.0).puff(0.4, Cx::new(3.0, 0.0));
        let a = plain.range(0.0).unwrap();
        let b = puffed.range(0.0).unwrap();
        assert!(b > a + 0.5, "a forward puff took it from {a} to only {b}");
    }

    /// A puff backwards costs distance, and a big enough one brings it home.
    #[test]
    fn a_puff_the_wrong_way_costs_you() {
        let plain = level(10.0, 45.0).range(0.0).unwrap();
        let back = level(10.0, 45.0)
            .puff(0.4, Cx::new(-4.0, 0.0))
            .range(0.0)
            .unwrap();
        assert!(back < plain, "{back} should be less than {plain}");
    }

    /// ★ The closed form against the differential equation it claims to solve,
    /// in a vacuum and with the air in the way, with and without a puff.
    #[test]
    fn the_closed_form_agrees_with_stepping_it_out() {
        let cases = [
            Hop::aimed(Fall::vacuum(EARTH), Cx::new(0.0, 0.0), 11.0, deg(37.0)),
            Hop::aimed(Fall::in_air(EARTH, 0.8), Cx::new(0.0, 0.0), 11.0, deg(37.0)),
            Hop::aimed(Fall::in_air(EARTH, 2.5), Cx::new(1.0, 3.0), 9.0, deg(62.0))
                .puff(0.5, Cx::new(2.0, 3.0)),
        ];
        for (k, hop) in cases.iter().enumerate() {
            let exact = hop.at(1.2);
            let stepped = integrated(hop, 1.2, 400_000);
            assert!(
                (exact - stepped).abs() < 2e-3,
                "case {k}: the formula says {exact} and stepping it out says \
                 {stepped}"
            );
        }
    }

    /// With air in the way the best angle drops below 45, because height
    /// costs drag all the way along.
    #[test]
    fn with_air_in_the_way_the_best_angle_is_lower_than_forty_five() {
        let mut best = (0.0, -1.0);
        for d in 1..90 {
            let hop = Hop::aimed(
                Fall::in_air(EARTH, 0.6),
                Cx::new(0.0, 0.0),
                14.0,
                deg(d as f64),
            );
            let r = hop.range(0.0).unwrap();
            if r > best.1 {
                best = (d as f64, r);
            }
        }
        assert!(
            best.0 < 44.0,
            "with drag the best angle came out at {} degrees, which should be \
             below 45",
            best.0
        );
    }

    /// A puff at or before the launch is the same thing as launching harder.
    #[test]
    fn a_puff_at_the_launch_is_just_a_bigger_launch() {
        let folded = level(10.0, 45.0).puff(0.0, Cx::new(2.0, 0.0));
        let direct = Hop::new(
            Fall::vacuum(EARTH),
            Cx::new(0.0, 0.0),
            Cx::polar(10.0, deg(45.0)) + Cx::new(2.0, 0.0),
        );
        assert!(folded.puffs().is_empty(), "it should not have been stored");
        assert!((folded.at(0.7) - direct.at(0.7)).abs() < 1e-12);
    }

    /// Puffs come back in time order however they were added.
    #[test]
    fn puffs_are_kept_in_time_order() {
        let hop = level(10.0, 45.0)
            .puff(0.9, Cx::new(1.0, 0.0))
            .puff(0.2, Cx::new(1.0, 0.0))
            .puff(0.5, Cx::new(1.0, 0.0));
        let times: Vec<f64> = hop.puffs().iter().map(|p| p.at).collect();
        assert_eq!(times, vec![0.2, 0.5, 0.9]);
    }

    /// A puff that sends it back up must not be read as having landed early.
    #[test]
    fn a_puff_can_save_you_from_the_first_fall() {
        let saved = Hop::aimed(Fall::vacuum(EARTH), Cx::new(0.0, 5.0), 8.0, deg(10.0))
            .puff(0.9, Cx::new(0.0, 9.0));
        let plain = Hop::aimed(Fall::vacuum(EARTH), Cx::new(0.0, 5.0), 8.0, deg(10.0));
        let (ta, _) = (saved.lands(0.0).unwrap(), 0);
        let tb = plain.lands(0.0).unwrap();
        assert!(
            ta > tb + 0.3,
            "the rescued hop landed at {ta} and the plain one at {tb}"
        );
        assert!(saved.apex(0.0).1.im > plain.apex(0.0).1.im);
    }

    /// Dropped with no launch at all, it is exactly a fall.
    #[test]
    fn with_no_launch_it_is_just_galileo() {
        let hop = Hop::new(Fall::vacuum(EARTH), Cx::new(0.0, 10.0), Cx::new(0.0, 0.0));
        let drop = Fall::vacuum(EARTH);
        for t in [0.1, 0.5, 1.0, 1.3] {
            let a = hop.at(t);
            let b = drop.at(Cx::new(0.0, 10.0), 0.0, t);
            assert!((a - b).abs() < 1e-12, "at {t}: {a} against {b}");
        }
    }

    /// ★ The guarantee every level must be built through. A gap set past
    /// what `furthest` reaches cannot be crossed at any angle, so no level
    /// may ever be allowed to set one.
    #[test]
    fn a_gap_past_the_furthest_throw_cannot_be_crossed_at_any_angle() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        for speed in [6.0, 9.0, 12.0, 15.0] {
            let (_, reach) = Hop::furthest(f, from, speed, 0.0);
            // Nothing beats the best, by definition -- but check it, because
            // this is the sentence the whole level design rests on.
            for d in 1..90 {
                let r = Hop::aimed(f, from, speed, d as f64 * TAU / 360.0)
                    .range(0.0)
                    .unwrap();
                assert!(
                    r <= reach + 1e-9,
                    "at speed {speed}, {d} degrees reached {r} but furthest \
                     claimed only {reach}"
                );
            }
            assert!(!Hop::clearable(f, from, speed, reach, 0.0));
            assert!(Hop::clearable(f, from, speed, reach * 0.5, 0.0));
        }
    }

    /// In a vacuum the best angle `furthest` finds is the one everybody knows.
    #[test]
    fn the_furthest_angle_in_a_vacuum_is_forty_five() {
        let (a, _) = Hop::furthest(Fall::vacuum(EARTH), Cx::new(0.0, 0.0), 10.0, 0.0);
        let deg = a * 360.0 / TAU;
        assert!((deg - 45.0).abs() <= 1.0, "it found {deg} degrees");
    }

    /// Thrown from up high, the best angle is below 45 -- you are already
    /// being given the height, so you spend less buying it.
    #[test]
    fn from_a_ledge_the_best_angle_is_lower() {
        let f = Fall::vacuum(EARTH);
        let (level, _) = Hop::furthest(f, Cx::new(0.0, 0.0), 10.0, 0.0);
        let (ledge, _) = Hop::furthest(f, Cx::new(0.0, 4.0), 10.0, 0.0);
        assert!(
            ledge < level,
            "from a ledge it chose {} and from the ground {}",
            ledge * 360.0 / TAU,
            level * 360.0 / TAU
        );
    }

    /// The apex of a level 45-degree hop sits halfway along it.
    #[test]
    fn the_top_of_the_arc_is_halfway_across() {
        let hop = level(10.0, 45.0);
        let r = hop.range(0.0).unwrap();
        let (_, top) = hop.apex(0.0);
        assert!(
            (top.re - r / 2.0).abs() < 0.05,
            "the top was at {} and the landing at {r}",
            top.re
        );
    }
}
