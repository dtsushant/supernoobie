//! # learn — the day's mathematics, served
//!
//! Two routes and no state:
//!
//! ```text
//!     GET /learn                 the page
//!     GET /learn/day.json?day=   the day's two lessons, as data
//! ```
//!
//! ## Nothing is stored, here either
//!
//! The same rule as the rooms: no accounts, no database, nothing written down.
//! A day's lesson is a pure function of its date ([`lessons`]), so the server
//! holds no record of what anybody has done and there is nothing to lose, leak
//! or migrate. A streak lives in the visitor's own browser and belongs to them.
//!
//! ## Whose "today"?
//!
//! **The browser's**, not the server's. The page works out its own local date
//! and asks for it by name; the server only falls back to UTC when no date is
//! given at all.
//!
//! The alternative — a timezone configured on the server — was considered and
//! rejected. It would put one city into a repository that deliberately knows
//! the name of no particular machine, and it would still be wrong for anybody
//! who travelled. Letting the client name the day costs one query parameter
//! and is right everywhere.
//!
//! It also makes the archive free: `?day=2026-12-16` serves that morning's
//! lesson exactly, for ever, because there was never a stored copy that could
//! have drifted.

use axum::{
    extract::Query,
    http::header,
    response::IntoResponse,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Which {
    /// `2026-12-16`. Absent means "whatever the server thinks today is", which
    /// is only used by something calling this by hand -- the page always says.
    day: Option<String>,
    /// How hard the kid lesson should be: 1 for a four- to six-year-old who
    /// cannot read, 2 for a reader learning tables, 3 for the harder end of
    /// primary. Absent means 1, which is a decision and not a placeholder --
    /// the child this track exists for is four, and somebody who finds level 1
    /// trivial steps up within a lesson while a four-year-old handed level 2
    /// cannot step anywhere at all.
    ///
    /// Out of range is clamped rather than refused. This is the difficulty of
    /// a children's maths question; a 400 would be a strange way to answer it.
    level: Option<u8>,
    /// Which go at the day this is -- "practise more". Absent or 0 is the day
    /// as served every morning, and is what the archive replays. A higher
    /// number keeps the same two lessons and re-rolls their numbers, so a
    /// reader who finishes and wants to keep going gets fresh questions on the
    /// same idea. Still a pure function of `(day, attempt)`, so still nothing to
    /// store and still cacheable for ever once a day is named.
    attempt: Option<u32>,
    /// A lesson chosen by name rather than by the date -- this is "explore by
    /// topic". Absent is the day as served. Present replaces that track's lesson
    /// with the named one (and leaves the other track alone), so somebody who
    /// liked one idea, or a child who finished and wants another, can follow it
    /// now instead of waiting for the date to bring it round. A slug no lesson
    /// owns is ignored rather than refused: the day's lessons are a better
    /// answer to a stale link than an error is. Still a pure function, so the
    /// result is as cacheable and replayable as any other day.
    topic: Option<String>,
}

/// Today, as the server sees it: whole days since 1970-01-01, UTC.
pub(crate) fn utc_today() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        // A clock before 1970 means the machine has no clock worth trusting.
        // Serving day zero is strange but harmless; refusing to serve anything
        // would be worse.
        .unwrap_or(0)
}

/// The day's two lessons, with one optionally replaced by a chosen topic.
///
/// Pulled out of the handler so it can be tested without a server: the only
/// interesting behaviour here is the topic swap, and a test is a better way to
/// pin it than a running port. The kid pool is tried first and the grown-up one
/// second; a slug neither owns leaves the day untouched.
fn resolve(day: i64, level: u8, attempt: u32, topic: Option<&str>) -> lessons::Daily {
    let mut daily = lessons::daily_at_attempt(day, level, attempt);
    if let Some(slug) = topic {
        // A run is served as the kid lesson, because that is exactly what it
        // is: a lesson, with rounds in it, which the page already knows how to
        // draw. Nothing on the page had to learn a new word for this -- the
        // renderers, the benches, the scoring and the hoard all work because
        // the thing handed to them is the same shape as always. See
        // `lessons::run`.
        if let Some(run) = as_run(slug, day, level, attempt) {
            daily.kid = run;
        } else if let Some(l) = lessons::kid::by_slug(slug, day, attempt) {
            daily.kid = l;
        } else if let Some(l) = lessons::grown::by_slug(slug, day, attempt) {
            daily.grown = l;
        }
    }
    daily
}

/// `mixed`, or `mixed-count` and friends: a run rather than a lesson.
fn as_run(slug: &str, day: i64, level: u8, attempt: u32) -> Option<lessons::Lesson> {
    if slug == "mixed" {
        return Some(lessons::run::mixed(day, level, attempt, None));
    }
    let kind = slug.strip_prefix("mixed-").and_then(lessons::Ask::from_key)?;
    let run = lessons::run::mixed(day, level, attempt, Some(kind));
    // A grouped run with nothing in it is not a lesson, and serving an empty
    // one would show a child a page with no questions on it. Aiming and
    // building are in this position today: real kinds, no kid rounds.
    (!run.rounds.is_empty()).then_some(run)
}

/// The day's lessons as JSON.
pub async fn day_json(Query(q): Query<Which>) -> impl IntoResponse {
    let day = q
        .day
        .as_deref()
        .and_then(lessons::parse_iso)
        // A date that does not parse falls back to today rather than erroring.
        // A visitor with a mangled bookmark should get this morning's lesson,
        // not a stack trace.
        .unwrap_or_else(utc_today);
    let level = q.level.unwrap_or(1).clamp(1, 3);
    let attempt = q.attempt.unwrap_or(0);
    let daily = resolve(day, level, attempt, q.topic.as_deref());
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            // A given date is the same for ever, so it may be cached hard.
            // Without a date the answer changes at midnight somewhere, so it
            // may not be cached at all.
            (
                header::CACHE_CONTROL,
                if q.day.is_some() {
                    "public, max-age=86400"
                } else {
                    "no-store"
                },
            ),
        ],
        daily.json(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The day's JSON parses, every day, at every level, for every run.
    ///
    /// **This is not paranoia, it is the lesson from an hour ago.** The JSON
    /// here is built by pushing strings onto a buffer, one field at a time,
    /// with each caller responsible for the comma in front of its own field.
    /// Adding one field and forgetting that convention emitted
    /// `"why":"..."​"from":"..."` -- valid Rust, a valid-looking string, and a
    /// page that cannot start, because `JSON.parse` refuses it and every one of
    /// these surfaces is rendered from it.
    ///
    /// Nothing in the crate noticed. Every Rust test passed, because they all
    /// inspect structures rather than the text sent down the wire, and the
    /// renderers were never reached.

    /// The world's JSON parses, and holds what the page indexes into.
    ///
    /// Same guard as below and for the same reason: `lessons::quest` hand-rolls
    /// its JSON, so a field added without its leading comma is a page that will
    /// not start. `lessons` has no dependencies, so the real parser has to be
    /// called from here.
    ///
    /// It also checks the handful of fields `quest.js` genuinely reaches for,
    /// because a rename on one side and not the other is the other way this
    /// breaks: `undefined` renders as nothing at all rather than as an error,
    /// so a missing field looks like an empty screen.
    #[test]
    fn the_world_is_json_that_parses() {
        use shapes::cutout::Character;
        for day in [0, 1, 19_000, 20_800, 20_819, 20_999] {
            for attempt in 0..3 {
                let w = lessons::quest::quest(day, attempt, Character::starter().json());
                let text = w.json();
                let v: serde_json::Value = serde_json::from_str(&text)
                    .unwrap_or_else(|e| panic!("day {day} attempt {attempt} is not JSON: {e}"));
                for key in [
                    "title", "width", "start", "tall", "reach", "moon", "props", "items", "who",
                    "fuel", "move", "ledges", "gates",
                ] {
                    assert!(!v[key].is_null(), "day {day}: the page reads `{key}` and it is not there");
                }
                // **The physics the page runs on arrives from Rust.** Not
                // because the page could not hold six numbers, but because
                // `lessons::quest` used these exact six to prove every ledge
                // reachable, and a page with its own copy could drift from the
                // proof while every test still passed.
                for key in ["g", "jump", "fart", "farts", "walk", "lanes", "laneDepth", "ceiling"] {
                    let n = v["move"][key].as_f64();
                    assert!(
                        n.is_some_and(|n| n > 0.0),
                        "day {day}: the page runs on `move.{key}` and it is {:?}",
                        v["move"][key]
                    );
                }
                // Every ledge the page draws, and every lane it sorts by.
                let lanes = v["move"]["lanes"].as_u64().unwrap();
                let ledges = v["ledges"].as_array().expect("ledges is a list");
                assert!(!ledges.is_empty(), "day {day}: a platformer with no platforms");
                for l in ledges {
                    for key in ["at", "wide", "top"] {
                        assert!(l[key].as_f64().is_some(), "day {day}: a ledge with no `{key}`");
                    }
                    let lane = l["lane"].as_u64().expect("a ledge is in a lane");
                    assert!(lane < lanes, "day {day}: a ledge in lane {lane} of {lanes}");
                }
                // Everything that stands in a lane says which. `paintLanes`
                // sorts on it, and `undefined` sorts into lane zero in
                // silence -- a prop drawn in the wrong lane is a prop the
                // player can never reach, with nothing on screen to say so.
                for p in v["props"].as_array().unwrap() {
                    let lane = p["lane"].as_u64().unwrap_or(99);
                    assert!(lane < lanes, "day {day}: prop {} is in lane {lane}", p["name"]);
                }
                for it in v["items"].as_array().unwrap() {
                    let lane = it["lane"].as_u64().unwrap_or(99);
                    assert!(lane < lanes, "day {day}: an item is in lane {lane} of {lanes}");
                    assert!(it["onLedge"].is_boolean(), "day {day}: an item without `onLedge`");
                    let stage = it["stage"].as_u64().unwrap_or(99);
                    assert!(
                        stage < v["props"].as_array().unwrap().len() as u64,
                        "day {day}: an item for leg {stage}, and there is no such leg"
                    );
                }
                // **The road is shut until the job is done**, and the page
                // reads these to know where to stop you. A gate with no `at`
                // is a gate at zero, which is a game you cannot leave the
                // first step of.
                let gates = v["gates"].as_array().expect("gates is a list");
                assert_eq!(
                    gates.len(),
                    v["props"].as_array().unwrap().len() - 1,
                    "day {day}: one gate after each place but the last"
                );
                let mut last = 0.0;
                for (k, g) in gates.iter().enumerate() {
                    let at = g["at"].as_f64().unwrap_or(0.0);
                    assert!(at > last, "day {day}: gate {k} at {at} is not past the one before");
                    last = at;
                    assert_eq!(g["after"].as_u64(), Some(k as u64), "day {day}: gates out of order");
                    // Nothing the page needs on this leg may sit past it.
                    for it in v["items"].as_array().unwrap() {
                        let stage = it["stage"].as_u64().unwrap();
                        let x = it["at"].as_f64().unwrap();
                        if stage <= k as u64 {
                            assert!(x < at, "day {day}: a leg-{stage} item at {x} is past its own gate at {at}");
                        } else {
                            assert!(x > at, "day {day}: a leg-{stage} item at {x} is visible through a shut gate at {at}");
                        }
                    }
                }
                // The character has to be a real one or nothing is drawn at all.
                assert!(
                    v["who"]["parts"].as_array().map(|p| p.len()).unwrap_or(0) > 3,
                    "the world holds no character to walk about in it"
                );
                assert!(v["who"]["height"].is_number(), "a character with no height cannot be scaled");
                let props = v["props"].as_array().expect("props is not a list");
                assert_eq!(props.len(), 5, "a world with the wrong number of places");
                for (i, p) in props.iter().enumerate() {
                    for key in ["kind", "name", "say", "at", "takes", "wants", "fitted", "fills"] {
                        assert!(!p[key].is_null(), "prop {i} has no `{key}`");
                    }
                    assert!(p["at"].is_number(), "prop {i} does not stand anywhere");
                    assert!(p["takes"].is_string(), "prop {i} does not say what it accepts");
                    assert!(p["fills"].is_boolean(), "prop {i} does not say how it accepts it");
                }
                // **The things lying about are the whole mechanic.** A world
                // that serves five places and no items is five signposts in an
                // empty field, and it would look fine in every other check
                // here, so this is the one that would catch it.
                let items = v["items"].as_array().expect("items is not a list");
                assert!(items.len() >= 8, "day {day}: only {} things lie about", items.len());
                for (i, it) in items.iter().enumerate() {
                    for key in ["look", "pocket", "at", "up", "worth", "pile"] {
                        assert!(!it[key].is_null(), "item {i} has no `{key}`");
                    }
                    assert!(it["at"].is_number() && it["up"].is_number(), "item {i} lies nowhere");
                    assert!(it["worth"].as_u64().unwrap_or(0) >= 1, "item {i} is worth nothing");
                    assert!(it["pile"].is_boolean(), "item {i} does not say if it runs out");
                }
                // Every pocket a place accepts is one some item goes into, or
                // the place is asking for something that does not exist.
                for p in props {
                    let takes = p["takes"].as_str().unwrap_or("");
                    if takes == "nothing" {
                        continue;
                    }
                    assert!(
                        items.iter().any(|it| it["pocket"].as_str() == Some(takes)),
                        "day {day}: a place wants {takes:?} and nothing in the world is one"
                    );
                }
                for key in ["x", "y", "r"] {
                    assert!(v["moon"][key].is_number(), "the Moon has no `{key}`");
                }
            }
        }
    }

    #[test]
    fn the_whole_day_is_json_that_parses() {
        for day in [20_800_i64, 20_817, 20_900, 21_123] {
            for level in 1..=3u8 {
                for topic in
                    [None, Some("mixed"), Some("mixed-count"), Some("mixed-place"), Some("mixed-fill"), Some("mixed-match")]
                {
                    let daily = resolve(day, level, 0, topic);
                    let text = daily.json();
                    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&text);
                    assert!(
                        parsed.is_ok(),
                        "day {day} level {level} topic {topic:?} is not JSON: {}",
                        parsed.unwrap_err()
                    );
                    // And the rounds really are in there, so a silently empty
                    // lesson cannot pass by being valid JSON.
                    let v = parsed.unwrap();
                    assert!(
                        v["kid"]["rounds"].as_array().is_some_and(|r| r.len() >= 4),
                        "day {day} level {level} topic {topic:?}: too few kid rounds"
                    );
                }
            }
        }
    }

    #[test]
    fn a_named_day_beats_the_clock() {
        // The guarantee the archive rests on: naming a date does not consult
        // the clock at all.
        let d = lessons::parse_iso("2026-12-16").unwrap();
        assert_eq!(lessons::iso(d), "2026-12-16");
        assert_ne!(d, 0);
    }

    #[test]
    fn the_clock_gives_a_sane_day() {
        let t = utc_today();
        // Between 2020 and 2100. A machine whose clock is outside that is
        // broken in a way worth noticing in a test rather than in a visit.
        assert!(t > 18_262 && t < 47_482, "day index out of range: {t}");
    }

    /// "Explore by topic" rests on the server swapping exactly the chosen
    /// lesson in and leaving everything else alone.
    #[test]
    fn a_topic_replaces_only_its_own_track() {
        let d = lessons::parse_iso("2026-12-18").unwrap();
        let plain = resolve(d, 1, 0, None);

        // A kid topic replaces the kid lesson and leaves the grown-up one.
        let k = resolve(d, 1, 0, Some("hops"));
        assert_eq!(k.kid.slug, "hops");
        assert_eq!(k.grown.slug, plain.grown.slug);

        // A grown topic replaces the grown lesson and leaves the kid one.
        let g = resolve(d, 1, 0, Some("determinant"));
        assert_eq!(g.grown.slug, "determinant");
        assert_eq!(g.kid.slug, plain.kid.slug);

        // A slug nobody owns is a no-op: a stale link gets the day, not an error.
        let none = resolve(d, 1, 0, Some("not-a-lesson"));
        assert_eq!(none.kid.slug, plain.kid.slug);
        assert_eq!(none.grown.slug, plain.grown.slug);

        // The menu is present whichever lesson is open, so the page can always
        // offer the whole shelf.
        assert_eq!(k.kid_menu.len(), lessons::kid::pool(1));
        assert_eq!(k.grown_menu.len(), lessons::grown::POOL);
    }
}

// ===========================================================================
/// The one place the two halves of this repository are checked against each
/// other.
///
/// `lessons` has no dependencies, deliberately, so it carries its own two
/// lines of projectile arithmetic rather than borrowing `physics`. That is a
/// mirror, and every mirror in this project has eventually drifted -- which is
/// why none of them is left unchecked. These tests are the other end of that
/// one.
#[cfg(test)]
mod the_lesson_agrees_with_the_engine {
    use lessons::{Aim, AIM_HIGH, AIM_LOW};
    use physics::fall::{gravity::EARTH, Fall};
    use physics::hop::Hop;
    use plotkit::Cx;

    /// ★ **The platform world's jump, against the engine that flies it.**
    ///
    /// `lessons::quest` works out which ledges can be reached with four lines
    /// of its own arithmetic, because that crate has no dependencies and will
    /// never have any. `physics::hop::Hop` is a completely separate piece of
    /// code that stitches closed-form legs together and knows nothing about
    /// levels. If the two disagree, every world in the archive is *provably*
    /// playable and actually is not — the worst kind of green test.
    ///
    /// Vacuum, deliberately: with no drag the page's per-frame arithmetic,
    /// this crate's check and `lessons`' closed form are all the same two
    /// lines, so there is one physics in the game instead of three that agree
    /// on a good day.
    #[test]
    fn the_levels_jump_arithmetic_matches_the_engine() {
        use lessons::quest::{can_reach, ceiling, Ledge, FARTS, FART_PUSH, GRAVITY, JUMP, WALK};

        let fall = Fall::vacuum(GRAVITY);
        // Every fart spent at the launch, which is what buys the most height.
        let mut hop = Hop::new(fall, Cx::new(0.0, 0.0), Cx::new(WALK, JUMP));
        for _ in 0..FARTS {
            hop = hop.puff(0.0, Cx::new(0.0, FART_PUSH));
        }

        // 1. The ceiling the level generator trusts is the height the engine
        //    actually gets to.
        let (_, top) = hop.apex(0.0);
        assert!(
            (top.im - ceiling()).abs() < 1e-3,
            "lessons promises a {:.4}m jump and the engine manages {:.4}m",
            ceiling(),
            top.im
        );

        // 2. At every height on the way, the airtime and the distance covered
        //    are the ones `can_reach` is betting on.
        let v = JUMP + FARTS as f64 * FART_PUSH;
        let steps = (ceiling() * 20.0) as i64;
        for k in 0..=steps {
            let dy = ceiling() * k as f64 / steps as f64;
            let under = (v * v - 2.0 * GRAVITY * dy).max(0.0);
            let airtime = (v + under.sqrt()) / GRAVITY;
            let p = hop.at(airtime);
            assert!(
                (p.im - dy).abs() < 1e-6,
                "lessons says it is back at {dy:.4}m after {airtime:.4}s; the engine has it at {:.4}m",
                p.im
            );
            assert!(
                (p.re - WALK * airtime).abs() < 1e-6,
                "lessons says it has gone {:.4}m across by then; the engine says {:.4}m",
                WALK * airtime,
                p.re
            );
        }

        // 3. And the decision itself, at the edges where it changes its mind.
        let under = |top: f64, gap: f64| Ledge { at: gap, wide: 2.0, top, lane: 1 };
        assert!(can_reach(None, &under(ceiling() - 0.01, 0.0)), "the ceiling is out of reach");
        assert!(!can_reach(None, &under(ceiling() + 0.01, 0.0)), "above the ceiling is reachable");
        // From the FLOOR, horizontal distance deliberately does not come into
        // it: the floor runs the length of the world, so you can always walk
        // to directly underneath first. The gap only binds between ledges.
        assert!(
            can_reach(None, &under(1.0, 500.0)),
            "the floor is supposed to reach the whole world"
        );
        let flat_airtime = 2.0 * v / GRAVITY;
        let here = Ledge { at: 0.0, wide: 2.0, top: 2.0, lane: 1 };
        let over = |gap: f64| Ledge { at: here.right() + gap, wide: 2.0, top: 2.0, lane: 1 };
        assert!(
            can_reach(Some(&here), &over(WALK * flat_airtime - 0.05)),
            "a gap just inside the jump cannot be crossed"
        );
        assert!(
            !can_reach(Some(&here), &over(WALK * flat_airtime + 0.05)),
            "a gap wider than the jump can be crossed"
        );
        // And the engine agrees about where that limit is: launched from the
        // edge, the character is past the near lip and short of the far one.
        let edge = Hop::new(fall, Cx::new(here.right(), here.top), Cx::new(WALK, JUMP));
        let edge = (0..FARTS).fold(edge, |h, _| h.puff(0.0, Cx::new(0.0, FART_PUSH)));
        let landed = edge.at(flat_airtime);
        assert!(
            (landed.im - here.top).abs() < 1e-6,
            "the engine lands at {:.4}m from a {:.4}m ledge",
            landed.im,
            here.top
        );
        assert!(
            (landed.re - here.right() - WALK * flat_airtime).abs() < 1e-6,
            "the engine crosses {:.4}m where lessons expects {:.4}m",
            landed.re - here.right(),
            WALK * flat_airtime
        );
        // **Lanes are changed on foot, never in mid-air** -- so a jump that
        // would be easy in one lane is impossible across two. The floor is
        // the exception and has to be: it runs through every lane, so you can
        // always step across before jumping.
        let across = Ledge { at: here.at, wide: here.wide, top: here.top + 1.0, lane: 2 };
        assert!(!can_reach(Some(&here), &across), "a jump crossed a lane");
        let alongside = Ledge { lane: here.lane, ..across };
        assert!(can_reach(Some(&here), &alongside), "the same jump failed within one lane");
        assert!(can_reach(None, &across), "the floor cannot reach lane 2");
    }

    /// ★ Every angle a finger can set, against the engine that actually flies
    /// the character. A disagreement here means a lesson could promise a jump
    /// the game will not make.
    #[test]
    fn the_lessons_formula_matches_the_engine_at_every_angle() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        for speed in [6.0, 8.0, 9.0, 11.0, 13.0] {
            let aim = Aim { gap: 1.0, speed, puff: 0.0 };
            let mut d = AIM_LOW;
            while d <= AIM_HIGH {
                let lesson = aim.reach(d);
                let engine = Hop::aimed(f, from, speed, d.to_radians())
                    .range(0.0)
                    .expect("it has to land");
                assert!(
                    (lesson - engine).abs() < 2e-3,
                    "at {speed} m/s and {d} degrees the lesson says {lesson:.4} \
                     and the engine flies {engine:.4}"
                );
                d += 1.0;
            }
        }
    }

    /// And they agree about which angle is best, which is the actual claim
    /// every aiming round makes to a reader.
    #[test]
    fn both_halves_agree_that_forty_five_is_furthest() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        for speed in [7.0, 10.0, 12.0] {
            let (best, reach) = Hop::furthest(f, from, speed, 0.0);
            let aim = Aim { gap: 1.0, speed, puff: 0.0 };
            assert!(
                (best.to_degrees() - 45.0).abs() <= 1.0,
                "the engine's best angle is {}",
                best.to_degrees()
            );
            assert!(
                (aim.furthest() - reach).abs() < 2e-3,
                "the lesson's furthest is {} and the engine's is {reach}",
                aim.furthest()
            );
        }
    }

    /// ★ The fart, checked from both ends.
    ///
    /// `lessons` works the puffed throw out in closed form -- a puff at the
    /// top adds `2 p v cos(theta) / g`, because at the top you are not moving
    /// vertically and across the page nothing has happened at all. The engine
    /// just flies it. If those disagree, a lesson promises a jump the game
    /// will not make.
    #[test]
    fn the_puffed_formula_matches_a_fart_the_engine_actually_flies() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        for speed in [7.0, 9.0, 12.0] {
            for puff in [3.0, 5.0, 8.0] {
                let aim = Aim { gap: 1.0, speed, puff };
                let mut d = AIM_LOW;
                while d <= AIM_HIGH {
                    let plain = Hop::aimed(f, from, speed, d.to_radians());
                    // The top of the arc is where the lesson says to spend it.
                    let (apex_t, _) = plain.apex(0.0);
                    let flown = plain
                        .puff(apex_t, Cx::new(0.0, puff))
                        .range(0.0)
                        .expect("it has to land");
                    let said = aim.reach_puffed(d);
                    assert!(
                        (said - flown).abs() < 5e-3,
                        "at {speed} m/s, {d} degrees, a {puff} puff: the lesson says \
                         {said:.4} and the engine flies {flown:.4}"
                    );
                    d += 1.0;
                }
            }
        }
    }

    /// And both halves agree that a fart makes you want to be flatter, which
    /// is the only thing the round actually claims.
    #[test]
    fn both_halves_agree_a_fart_wants_a_flatter_throw() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        let speed = 9.0;
        let puff = 5.0;
        let aim = Aim { gap: 1.0, speed, puff };
        // What the engine thinks, found by flying every angle.
        let mut best = (0.0, f64::NEG_INFINITY);
        let mut d = AIM_LOW;
        while d <= AIM_HIGH {
            let plain = Hop::aimed(f, from, speed, d.to_radians());
            let (apex_t, _) = plain.apex(0.0);
            let r = plain.puff(apex_t, Cx::new(0.0, puff)).range(0.0).unwrap();
            if r > best.1 {
                best = (d, r);
            }
            d += 0.25;
        }
        assert!(best.0 < 44.0, "the engine's best puffed angle is {}", best.0);
        assert!(
            (best.0 - aim.best_puffed()).abs() <= 1.0,
            "the engine says {} and the lesson says {}",
            best.0,
            aim.best_puffed()
        );
    }

    /// A gap the lesson promises is clearable must be clearable in the game,
    /// which is the promise `well_formed` is actually making.
    #[test]
    fn a_gap_the_lesson_allows_is_one_the_game_can_cross() {
        let f = Fall::vacuum(EARTH);
        let from = Cx::new(0.0, 0.0);
        for speed in [6.0, 9.0, 13.0] {
            let aim = Aim {
                speed,
                puff: 0.0,
                // The widest `well_formed` will ever pass.
                gap: Aim { gap: 0.0, speed, puff: 0.0 }.furthest() * 0.85,
            };
            let (lo, hi) = aim.window().expect("the lesson says this is crossable");
            let mid = (lo + hi) / 2.0;
            let flown = Hop::aimed(f, from, speed, mid.to_radians())
                .range(0.0)
                .unwrap();
            assert!(
                flown > aim.gap,
                "the lesson offers a {:.3} m gap at {speed} m/s but the best \
                 angle only flies {flown:.3}",
                aim.gap
            );
        }
    }
}

/// **Every colour the pages are painted in is a colour.**
///
/// Twice now a stylesheet has shipped with a hex colour that was not hex --
/// `#3b4striking`, where a word landed in the middle of one -- and the browser
/// does exactly what the standard says: it throws the whole declaration away
/// silently. No build step complains, no test fails, and the only symptom is
/// that one border is invisible on a dark background. That is a bug a person
/// finds by noticing nothing, which is the hardest kind to notice.
///
/// So it is checked. A `#` in a **value** position -- anywhere after the `:`
/// of a declaration -- must be 3, 4, 6 or 8 hex digits and nothing else. A `#`
/// in a selector is an id and is left alone.
#[cfg(test)]
mod every_colour_is_a_colour {
    /// Blank out every `url( ... )`. A `#` inside one points at something in
    /// the document -- a gradient, a clip path, a filter -- and is not a
    /// colour. Done by hand rather than with a regex because the `web` crate
    /// has no regex and one check is not a reason to grow a dependency.
    fn without_url_refs(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        let mut rest = value;
        while let Some(i) = rest.find("url(") {
            out.push_str(&rest[..i]);
            rest = &rest[i + 4..];
            match rest.find(')') {
                Some(j) => rest = &rest[j + 1..],
                // An unclosed `url(` is not our problem to diagnose.
                None => return out,
            }
        }
        out.push_str(rest);
        out
    }

    /// The static stylesheets, read at compile time so a missing file is a
    /// build error rather than a test that quietly checks nothing.
    const SHEETS: [(&str, &str); 6] = [
        ("app.css", include_str!("../static/app.css")),
        ("learn.css", include_str!("../static/learn.css")),
        ("home.css", include_str!("../static/home.css")),
        ("make.css", include_str!("../static/make.css")),
        ("flap.css", include_str!("../static/flap.css")),
        ("quest.css", include_str!("../static/quest.css")),
    ];

    #[test]
    fn no_stylesheet_hides_a_colour_that_is_not_one() {
        let mut checked = 0usize;
        for (name, css) in SHEETS {
            for (n, line) in css.lines().enumerate() {
                // Only a value can hold a colour. Before the colon is a
                // selector, where `#` means an id.
                let Some((_, value)) = line.split_once(':') else { continue };
                let value = value.split("/*").next().unwrap_or(value);
                // `url(#name)` points at something in the document -- a
                // gradient, a clip path, a filter -- and is not a colour.
                // (Whether the thing it points at exists is a different
                // question, and one `check-quest.mjs` asks of the live page.)
                let value = without_url_refs(value);
                let mut rest: &str = &value;
                while let Some(i) = rest.find('#') {
                    rest = &rest[i + 1..];
                    let digits: String =
                        rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                    // A CSS variable's fallback, a url fragment and so on can
                    // hold a bare `#`; only something that looks like it was
                    // meant to be a colour is judged.
                    if digits.is_empty() {
                        continue;
                    }
                    checked += 1;
                    let ok = matches!(digits.len(), 3 | 4 | 6 | 8)
                        && digits.chars().all(|c| c.is_ascii_hexdigit());
                    assert!(
                        ok,
                        "{name} line {} paints something `#{digits}`, which no browser will \
                         read as a colour -- it will drop the whole declaration and say \
                         nothing:\n    {}",
                        n + 1,
                        line.trim()
                    );
                    rest = &rest[digits.len()..];
                }
            }
        }
        // A check that checks nothing passes, which is worse than failing.
        assert!(checked > 100, "only {checked} colours found -- is the check looking at anything?");
    }
}
