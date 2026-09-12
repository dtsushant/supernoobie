//! What actually happened, in order, so a fault can be read instead of guessed.
//!
//! # Why this exists
//!
//! "It got slow", "he could hear me but I could not hear him", "my friend could
//! not roll after me" — three reports, and not one of them can be acted on. Not
//! because they are vague; they are perfectly clear descriptions of what the
//! person saw. They cannot be acted on because *what the person saw is the last
//! link in a chain*, and every earlier link happened somewhere nobody was
//! looking.
//!
//! The usual answer is to add printing until something shows up. That fails
//! here for a specific reason: the fault only appears with four people in four
//! places, and the thing being measured — time — is destroyed by printing it.
//! A `println!` per poll, at twenty polls a second per player, IS the slowness
//! by the time four people are playing.
//!
//! So: a fixed-size ring in memory, written to under a lock that is held for
//! the length of a `push` and no longer, and read out on demand. Nothing is
//! written to disk, nothing is sent anywhere, and when the ring is full the
//! oldest line falls off the end. Cost when nobody is reading it: one `HashMap`
//! update and, for notable events only, one string.
//!
//! # The measurement that matters, and why it is taken outside the lock
//!
//! Every request in this server passes through one mutex — the whole house,
//! every room, one lock. With four players polling twenty times a second that
//! is eighty acquisitions a second, each one building a drawing while the other
//! seventy-nine wait.
//!
//! Which means there are **two** durations, and only one of them is the
//! server's fault:
//!
//! - **work** — how long the handler took once it held the lock.
//! - **wait** — how long it sat outside the lock before that.
//!
//! Work going up means the drawing got more expensive. Wait going up while work
//! stays flat means *contention*: the server is fast and the queue is long, and
//! optimising the drawing further would change nothing at all. Those two have
//! the same symptom and opposite cures, and telling them apart by reasoning
//! about the code has already failed twice in this project.
//!
//! Timing the wait therefore has to happen in the caller, before the lock is
//! taken, which is why [`Watch`] exists rather than a wrapper around the
//! handler body.
//!
//! # Gaps, not rates
//!
//! For "is this browser keeping up" the interesting number is not the average
//! rate — a client that polls sixty times in one second and not at all for the
//! next four averages a healthy twelve a second while being unusable. What is
//! interesting is the **worst gap between two consecutive calls**, which is
//! exactly how long that player's screen was frozen.
//!
//! A phone that has been backgrounded does this constantly, and it is the
//! reason `PATIENCE` in [`crate::talk`] is ninety seconds rather than twelve.
//!
//! # It is off unless somebody turns it on
//!
//! Room codes, chosen names and who is playing with whom are not things to
//! serve to anybody who asks. The endpoint exists only when `STUDIO_TRACE` is
//! set in the environment, and the value is the key that has to be presented.
//! Unset — which is the default, and what a deploy that forgets this gets — the
//! route answers as though it were not there.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// How many lines are kept. Beyond this the oldest falls off.
///
/// Three thousand is about twenty minutes of a four-player game, since polls
/// are counted rather than written down and only notable things take a line.
pub const KEEP: usize = 3000;

/// One thing that happened.
pub struct Line {
    pub at: f64,
    pub room: String,
    pub who: String,
    pub what: String,
}

/// How one person's calls to one route have been going.
#[derive(Default, Clone)]
pub struct Beat {
    pub calls: u64,
    pub first: f64,
    pub last: f64,
    /// The longest a browser went without calling. This is the freeze.
    pub worst_gap: f64,
    /// Totals, so an average can be taken without keeping every sample.
    pub wait_ms: f64,
    pub work_ms: f64,
    /// The worst single one of each, which is what a person actually notices —
    /// an average of twenty milliseconds with one spike to four seconds is a
    /// game that stuttered, and the average says it was fine.
    pub worst_wait: f64,
    pub worst_work: f64,
}

#[derive(Default)]
pub struct Trace {
    lines: VecDeque<Line>,
    beats: HashMap<(String, String, &'static str), Beat>,
    /// Everything dropped because the ring was full, so a truncated read says
    /// so rather than quietly beginning in the middle.
    lost: u64,
}

static TRACE: OnceLock<Mutex<Trace>> = OnceLock::new();
static KEY: OnceLock<String> = OnceLock::new();

fn trace() -> &'static Mutex<Trace> {
    TRACE.get_or_init(|| Mutex::new(Trace::default()))
}

/// Read the key from the environment, once. Empty means the route is not there.
pub fn key() -> &'static str {
    KEY.get_or_init(|| std::env::var("STUDIO_TRACE").unwrap_or_default())
}

/// Whether tracing is on at all.
pub fn on() -> bool {
    !key().is_empty()
}

/// Write down something notable. Cheap, and skipped entirely when off.
pub fn note(at: f64, room: &str, who: &str, what: impl Into<String>) {
    if !on() {
        return;
    }
    let mut t = trace().lock().expect("the trace");
    if t.lines.len() >= KEEP {
        t.lines.pop_front();
        t.lost += 1;
    }
    t.lines.push_back(Line {
        at,
        room: room.to_string(),
        who: who.to_string(),
        what: what.into(),
    });
}

/// Count a call, and fold its two durations in.
///
/// `route` is `&'static str` on purpose: it is one of a handful of literals, and
/// making it a `String` would allocate on every poll — which, at eighty polls a
/// second, is the sort of measurement that changes what it measures.
pub fn beat(at: f64, room: &str, who: &str, route: &'static str, wait_ms: f64, work_ms: f64) {
    if !on() {
        return;
    }
    let mut t = trace().lock().expect("the trace");
    let b = t
        .beats
        .entry((room.to_string(), who.to_string(), route))
        .or_default();
    if b.calls == 0 {
        b.first = at;
        b.last = at;
    }
    let gap = at - b.last;
    if b.calls > 0 && gap > b.worst_gap {
        b.worst_gap = gap;
    }
    b.calls += 1;
    b.last = at;
    b.wait_ms += wait_ms;
    b.work_ms += work_ms;
    if wait_ms > b.worst_wait {
        b.worst_wait = wait_ms;
    }
    if work_ms > b.worst_work {
        b.worst_work = work_ms;
    }
}

/// Times one request, in two halves.
///
/// ```ignore
/// let w = Watch::new();              // outside the lock
/// let mut house = s.lock()...;       //
/// let w = w.got_it();                // the wait is now known
/// ... do the work ...
/// w.done(now, room, me, "/scene");
/// ```
pub struct Watch {
    began: Instant,
    wait_ms: f64,
    holding: Option<Instant>,
}

impl Default for Watch {
    fn default() -> Self {
        Self::new()
    }
}

impl Watch {
    pub fn new() -> Watch {
        Watch { began: Instant::now(), wait_ms: 0.0, holding: None }
    }
    /// Call the moment the lock is held.
    pub fn got_it(mut self) -> Watch {
        self.wait_ms = self.began.elapsed().as_secs_f64() * 1000.0;
        self.holding = Some(Instant::now());
        self
    }
    /// Call when the work is finished.
    pub fn done(self, at: f64, room: &str, who: &str, route: &'static str) {
        if !on() {
            return;
        }
        let work_ms = self.holding.map_or(0.0, |h| h.elapsed().as_secs_f64() * 1000.0);
        beat(at, room, who, route, self.wait_ms, work_ms);
    }
}

/// Everything, as text, newest last.
///
/// Plain text and not JSON because the reader is a person with a terminal, and
/// the first thing anybody does with JSON here is pipe it through something to
/// make it look like this.
pub fn dump(now: f64, room: &str, since: f64) -> String {
    let t = trace().lock().expect("the trace");
    let mut out = String::new();

    out.push_str("== how each browser is keeping up ==\n");
    out.push_str("  the gap is the longest this page went WITHOUT calling: the freeze.\n");
    out.push_str("  wait is time queued outside the lock; work is time spent holding it.\n\n");
    out.push_str(
        "  room     who            route     calls   per sec   worst gap    avg wait  worst wait    avg work  worst work\n",
    );
    let mut beats: Vec<_> = t
        .beats
        .iter()
        .filter(|((r, _, _), _)| room.is_empty() || r == room)
        .collect();
    beats.sort_by(|a, b| a.0.cmp(b.0));
    for ((r, who, route), b) in beats {
        let span = (b.last - b.first).max(0.001);
        let rate = if b.calls > 1 { (b.calls - 1) as f64 / span } else { 0.0 };
        out.push_str(&format!(
            "  {:<8} {:<14} {:<9} {:>5}   {:>7.1}   {:>8.2}s   {:>7.1}ms  {:>8.1}ms   {:>7.1}ms  {:>8.1}ms\n",
            short(r),
            short(who),
            route,
            b.calls,
            rate,
            b.worst_gap,
            b.wait_ms / b.calls as f64,
            b.worst_wait,
            b.work_ms / b.calls as f64,
            b.worst_work,
        ));
    }

    out.push_str("\n== what happened ==\n");
    if t.lost > 0 {
        out.push_str(&format!("  ({} earlier lines fell off the end)\n", t.lost));
    }
    for l in t.lines.iter().filter(|l| l.at >= since) {
        if !room.is_empty() && l.room != room {
            continue;
        }
        out.push_str(&format!(
            "  {:>8.2}  {:<8} {:<14} {}\n",
            l.at - now,
            short(&l.room),
            short(&l.who),
            l.what
        ));
    }
    out
}

/// A name cut to fit a column, because a table that wraps is not a table.
fn short(s: &str) -> String {
    if s.is_empty() {
        return "-".into();
    }
    if s.chars().count() <= 14 {
        return s.into();
    }
    s.chars().take(13).collect::<String>() + "…"
}

/// Forget everything. Used at the start of a session so a read is of this game
/// and not of everything since the server came up.
pub fn clear() {
    let mut t = trace().lock().expect("the trace");
    t.lines.clear();
    t.beats.clear();
    t.lost = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worst gap is the freeze, and it has to survive an otherwise healthy
    /// average. A page that calls sixty times in a second and then stops for
    /// four averages a fine twelve a second and was unusable for four seconds.
    #[test]
    fn a_freeze_is_not_hidden_by_a_good_average() {
        let mut b = Beat::default();
        let mut at = 0.0;
        // sixty in a second
        for _ in 0..60 {
            step(&mut b, at);
            at += 1.0 / 60.0;
        }
        // then nothing for four
        at += 4.0;
        step(&mut b, at);

        let span = b.last - b.first;
        let rate = (b.calls - 1) as f64 / span;
        assert!(rate > 11.0 && rate < 13.0, "average looks healthy: {rate}");
        assert!(b.worst_gap > 3.9, "and the freeze is still visible: {}", b.worst_gap);
    }

    fn step(b: &mut Beat, at: f64) {
        if b.calls == 0 {
            b.first = at;
            b.last = at;
        }
        let gap = at - b.last;
        if b.calls > 0 && gap > b.worst_gap {
            b.worst_gap = gap;
        }
        b.calls += 1;
        b.last = at;
    }
}
