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
fn utc_today() -> i64 {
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
        if let Some(l) = lessons::kid::by_slug(slug, day, attempt) {
            daily.kid = l;
        } else if let Some(l) = lessons::grown::by_slug(slug, day, attempt) {
            daily.grown = l;
        }
    }
    daily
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
