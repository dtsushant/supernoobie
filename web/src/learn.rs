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
                for key in ["title", "width", "start", "tall", "reach", "moon", "props", "items", "who", "fuel"] {
                    assert!(!v[key].is_null(), "day {day}: the page reads `{key}` and it is not there");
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
