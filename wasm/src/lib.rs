//! # wasm — the engine, in the browser
//!
//! Everywhere else on this site Rust works out the answer and the page merely
//! places what it is told. That trade stops working the moment the player can
//! change the answer several times a second: a flap is a decision taken on a
//! frame, and no round trip is fast enough to be invisible.
//!
//! So the physics goes to the browser instead of its answers. **The same
//! [`physics::Hop`] that the aiming round is solved with**, compiled for
//! wasm32 — not a copy of it in JavaScript, which is the thing this repository
//! spends its effort avoiding.
//!
//! ## No bindgen
//!
//! Nothing here links a binding library, for the same reason [`sound`] links no
//! audio library: everything crossing this boundary is already a number, and
//! numbers cross on their own. The exports take `f64` and return `f64`, which
//! is exactly what WebAssembly can carry without help. The build needs one
//! command and no tool that is not already installed:
//!
//! ```text
//!     cargo build -p wasm --target wasm32-unknown-unknown --release
//! ```
//!
//! ## One run at a time
//!
//! The module holds the flight being played. A browser tab is single-threaded,
//! so one slot is the honest shape; a `thread_local` says so without reaching
//! for `unsafe`.

use core::cell::RefCell;
use physics::fall::Fall;
use physics::flap::Corridor;
use physics::hop::Hop;
use plotkit::Cx;

thread_local! {
    static RUN: RefCell<Option<Hop>> = const { RefCell::new(None) };
    static LEVEL: RefCell<Option<Corridor>> = const { RefCell::new(None) };
}

/// Build the corridor numbered `seed`, with `walls` walls in it.
///
/// **The page does not send the walls.** It sends the number, and this builds
/// the identical corridor the server built, because it is the identical
/// function. Two copies of a level that must agree is the kind of thing that
/// agrees until the day it does not; one generator called twice cannot drift.
#[no_mangle]
pub extern "C" fn flap_level(seed: f64, walls: f64) {
    let c = Corridor::make(seed.max(0.0) as u64, (walls.max(4.0) as usize).min(120));
    let (from, launch) = c.start();
    RUN.with(|r| *r.borrow_mut() = Some(Hop::new(c.fall, from, launch)));
    LEVEL.with(|l| *l.borrow_mut() = Some(c));
}

/// What has become of them between `t0` and `t1`.
///
/// ```text
///     0  still flying
///     1  into a wall
///     2  into the floor
///     3  into the ceiling
/// ```
///
/// Here rather than in the page because it is a RULE, and the rules are the
/// part that must not be written twice. `Corridor::fly` -- the pilot that
/// proves a level flyable before it is ever served -- answers the same
/// question with the same comparisons.
#[no_mangle]
pub extern "C" fn flap_fate(t0: f64, t1: f64) -> i32 {
    LEVEL.with(|l| {
        let level = l.borrow();
        let Some(c) = level.as_ref() else { return 0 };
        RUN.with(|r| {
            let run = r.borrow();
            let Some(hop) = run.as_ref() else { return 0 };
            // `Corridor::touching` and nothing else -- the same call the
            // pilot that proved this corridor beatable makes. Two sides
            // answering the same question from two pieces of code is how the
            // page came to let people clip the top block and live.
            //
            // A couple of samples across the step, because at a sixtieth of a
            // second and four metres a second the flier moves under seven
            // centimetres and a wall is over a metre deep: it cannot be
            // tunnelled, but the corner of one can be caught mid-step.
            for k in 0..=4 {
                let t = t0 + (t1 - t0) * f64::from(k) / 4.0;
                let p = hop.at(t);
                let hit = c.touching(p.re, p.im);
                if hit != 0 {
                    return hit;
                }
            }
            0
        })
    })
}

/// How many walls are behind them at time `t`.
#[no_mangle]
pub extern "C" fn flap_score(t: f64) -> i32 {
    LEVEL.with(|l| {
        let level = l.borrow();
        let Some(c) = level.as_ref() else { return 0 };
        let x = RUN.with(|r| r.borrow().as_ref().map_or(0.0, |h| h.at(t).re));
        c.passed(x) as i32
    })
}

/// What one fart is worth here, so the page can ask for a noise that matches.
#[no_mangle]
pub extern "C" fn flap_push() -> f64 {
    LEVEL.with(|l| l.borrow().as_ref().map_or(0.0, |c| c.push))
}

/// How deep a wall is. The page draws with this rather than a number of its
/// own, which is how the two stay the same wall.
#[no_mangle]
pub extern "C" fn flap_thick() -> f64 {
    LEVEL.with(|l| l.borrow().as_ref().map_or(0.0, |c| c.thick))
}

/// Half the flier, up. Drawn `2 * this` tall, so the picture is the rule.
#[no_mangle]
pub extern "C" fn flap_half_h() -> f64 {
    LEVEL.with(|l| l.borrow().as_ref().map_or(0.0, |c| c.half_h))
}

/// Begin a flight: where from, how fast across and up, and how hard gravity
/// pulls. `tau` is how long the air takes to matter; nought means a vacuum.
#[no_mangle]
pub extern "C" fn flap_start(x: f64, y: f64, across: f64, up: f64, g: f64, tau: f64) {
    let fall = if tau > 0.0 { Fall { g, tau: Some(tau) } } else { Fall::vacuum(g) };
    let hop = Hop::new(fall, Cx::new(x, y), Cx::new(across, up));
    RUN.with(|r| *r.borrow_mut() = Some(hop));
}

/// A fart, at a moment, pushing straight up.
///
/// The impulse is an arrow added to the velocity -- `v -> v + p` -- which is
/// the same `puff` the aiming round uses, so a flap and a mid-air fart are not
/// two mechanics that happen to look alike. They are one.
#[no_mangle]
pub extern "C" fn flap_puff(at: f64, push: f64) {
    RUN.with(|r| {
        let mut slot = r.borrow_mut();
        if let Some(hop) = slot.take() {
            *slot = Some(hop.puff(at, Cx::new(0.0, push)));
        }
    });
}

/// How many farts have been let go. The page needs it to know whether a tap
/// was taken, without keeping its own tally that could drift.
#[no_mangle]
pub extern "C" fn flap_puffs() -> i32 {
    RUN.with(|r| r.borrow().as_ref().map_or(0, |h| h.puffs().len() as i32))
}

/// Ask the flight something, and never hand a browser a number it cannot
/// draw with. No flight yet, or a NaN out of a degenerate one, both come back
/// as nought rather than as a blank screen with nothing in the console.
fn ask(pick: impl Fn(&Hop) -> f64) -> f64 {
    RUN.with(|r| {
        r.borrow().as_ref().map_or(0.0, |h| {
            let v = pick(h);
            if v.is_finite() {
                v
            } else {
                0.0
            }
        })
    })
}

/// How far along at time `t`.
#[no_mangle]
pub extern "C" fn flap_x(t: f64) -> f64 {
    ask(|h| h.at(t).re)
}

/// How high at time `t`.
#[no_mangle]
pub extern "C" fn flap_y(t: f64) -> f64 {
    ask(|h| h.at(t).im)
}

/// How fast upward at time `t` -- negative is falling. The page tilts the
/// character by this, which is the whole of what makes a flap read as a flap.
#[no_mangle]
pub extern "C" fn flap_rise(t: f64) -> f64 {
    ask(|h| h.velocity(t).im)
}

// ---------------------------------------------------------------------------
// Reading the corridor back out.
//
// Not for the game -- the page draws walls from the server's JSON. These exist
// so `scripts/check-wasm.mjs` can ask THIS module what corridor it built and
// compare it with what the server built, because `engine.wasm` is a committed
// build artefact and a stale one would have the page and the server quietly
// disagreeing about where the walls are.
// ---------------------------------------------------------------------------

/// How many walls the corridor has.
#[no_mangle]
pub extern "C" fn flap_walls() -> i32 {
    LEVEL.with(|l| l.borrow().as_ref().map_or(0, |c| c.walls.len() as i32))
}

fn wall(i: i32, pick: impl Fn(&physics::flap::Wall) -> f64) -> f64 {
    LEVEL.with(|l| l.borrow().as_ref().and_then(|c| c.walls.get(i.max(0) as usize)).map_or(f64::NAN, |w| pick(w)))
}

/// Where wall `i` stands.
#[no_mangle]
pub extern "C" fn flap_wall_at(i: i32) -> f64 {
    wall(i, |w| w.at)
}

/// The bottom of wall `i`'s hole.
#[no_mangle]
pub extern "C" fn flap_wall_low(i: i32) -> f64 {
    wall(i, |w| w.low)
}

/// The top of wall `i`'s hole.
#[no_mangle]
pub extern "C" fn flap_wall_high(i: i32) -> f64 {
    wall(i, |w| w.high)
}
