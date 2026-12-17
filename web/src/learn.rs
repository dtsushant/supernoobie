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
        lessons::daily_at_attempt(day, q.level.unwrap_or(1).clamp(1, 3), q.attempt.unwrap_or(0))
            .json(),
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
}
