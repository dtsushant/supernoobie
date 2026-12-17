//! # day — the date is the only source of variety
//!
//! Nothing here uses a random number generator, and that is deliberate rather
//! than frugal. Three things fall out of it for free:
//!
//! - **Everybody gets the same lesson on the same day.** A father and his kid
//!   on two different phones are doing the same mathematics, which is the only
//!   way "let me show you what I got" works.
//! - **A day can be replayed.** `?day=2026-12-16` returns exactly what that
//!   morning returned, so a bad round can be looked at after the fact instead
//!   of described from memory.
//! - **Nothing has to be stored.** There is no database, no account and no
//!   cron job that generates tomorrow. Tomorrow is a pure function of
//!   tomorrow's date, and the server could be rebuilt from nothing between
//!   two visits without anybody noticing.
//!
//! ## The permutation, and why not a modulus
//!
//! `pool[day % n]` is the obvious thing and it is wrong twice over: the order
//! never changes, so the second cycle is the first cycle again in the same
//! sequence, and two pools of different length drift into lockstep whenever
//! their lengths share a factor.
//!
//! So each **cycle** of `n` days gets its own shuffle of `0..n`, seeded by the
//! cycle number. Within a cycle nothing repeats — every lesson is seen before
//! any is seen twice — and the order is different every time round.

/// A 64-bit mixer. Not cryptography and not trying to be: it exists so that
/// two consecutive days look nothing like each other, which plain arithmetic
/// on a date does not manage.
///
/// This is splitmix64, which is four lines and has no state to carry.
pub fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A stream of numbers from one seed. Drawn from in order, so a lesson that
/// asks for its numbers in a fixed order gets the same ones every time.
#[derive(Clone, Debug)]
pub struct Seed {
    state: u64,
}

impl Seed {
    pub fn new(seed: u64) -> Self {
        Seed { state: mix(seed ^ 0x5EED_0000_0000_0001) }
    }

    fn next(&mut self) -> u64 {
        self.state = mix(self.state);
        self.state
    }

    /// A whole number in `lo..=hi`. Inclusive at both ends, because every
    /// caller here is thinking "a number from 2 to 9" and an exclusive bound
    /// is one more place to be off by one.
    pub fn between(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next() % span) as i64
    }

    /// One of them, by index.
    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.next() % from.len() as u64) as usize]
    }

    /// A number in `lo..=hi` that is not any of `avoid`. Used for wrong
    /// answers: a distractor equal to the right answer is a round with two
    /// right answers, which is worse than a boring round.
    pub fn apart(&mut self, lo: i64, hi: i64, avoid: &[i64]) -> i64 {
        for _ in 0..64 {
            let v = self.between(lo, hi);
            if !avoid.contains(&v) {
                return v;
            }
        }
        // The range was too tight to satisfy. Walk out of it rather than
        // return a duplicate, because a duplicate is a broken question and an
        // unexpected number is merely an odd one.
        let mut v = hi + 1;
        while avoid.contains(&v) {
            v += 1;
        }
        v
    }

    /// `true` about half the time.
    pub fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }

    /// A shuffle of `0..n`, Fisher-Yates, which is the one that is actually
    /// uniform. (The tempting `swap i with a random j` over the whole range is
    /// not, and the bias shows up as some orders never occurring.)
    pub fn order(&mut self, n: usize) -> Vec<usize> {
        let mut v: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
        v
    }

    /// `k` values from `lo..=hi`, all different, in a shuffled order.
    ///
    /// This exists because of a bug that shipped. A lesson's six rounds each
    /// drew their numbers with `between`, independently -- and independent
    /// draws are free to agree with each other, so the kid's sharing lesson
    /// asked "12 stickers between 2" and then "12 grapes between 2", and the
    /// pattern lesson asked for "4, 7, 10, 13" three times in six rounds. Over
    /// two years of dates it was not a rare accident; it was most days.
    ///
    /// Nothing crashed, no figure was wrong, and the only symptom was a lesson
    /// that wasted a third of itself and looked broken. So the fix is a
    /// primitive rather than care at each call site: deal the round's numbers
    /// from one shuffle, and they cannot collide.
    pub fn spread(&mut self, lo: i64, hi: i64, k: usize) -> Vec<i64> {
        let span = (hi - lo + 1).max(1) as usize;
        let order = self.order(span);
        // Asking for more distinct values than the range holds is a caller's
        // mistake, but a panic inside a lesson is worse than a repeat: the page
        // would show nothing at all rather than one duplicated round.
        (0..k).map(|i| lo + order[i % span] as i64).collect()
    }
}

/// Which day this is, counted from 1970-01-01.
///
/// A plain integer rather than a date type: everything here wants to do
/// arithmetic on days, and the only moment a calendar is needed is printing
/// one back out.
pub fn day_index(y: i64, m: u32, d: u32) -> i64 {
    // Howard Hinnant's days-from-civil. The trick is shifting the year to
    // start in March, which puts the leap day at the end where it cannot
    // disturb the month-length arithmetic.
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64; // 0..=399
    let mp = ((m as i64) + 9) % 12; // March = 0
    let doy = (153 * mp + 2) / 5 + d as i64 - 1; // 0..=365
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // 0..=146096
    era * 146_097 + doe - 719_468
}

/// And back, for printing. The inverse of [`day_index`].
pub fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `2026-12-16`, which is what a URL and a heading both want.
pub fn iso(day: i64) -> String {
    let (y, m, d) = civil(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Read `2026-12-16` back. Lenient about nothing — a date that does not parse
/// means "today" to the caller, and silently accepting `2026-13-45` would
/// serve a day nobody can get back to.
pub fn parse_iso(s: &str) -> Option<i64> {
    let b: Vec<&str> = s.trim().split('-').collect();
    if b.len() != 3 {
        return None;
    }
    let y: i64 = b[0].parse().ok()?;
    let m: u32 = b[1].parse().ok()?;
    let d: u32 = b[2].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1970..=4000).contains(&y) {
        return None;
    }
    let idx = day_index(y, m, d);
    // Round-trip, so 31 February is refused by the calendar rather than by a
    // table of month lengths written out here a second time.
    if civil(idx) == (y, m, d) {
        Some(idx)
    } else {
        None
    }
}

/// The extra scramble that makes "practise more" possible.
///
/// A child who finishes a lesson and wants another go needs *fresh numbers*,
/// not the same six questions again -- but the whole site rests on a day being
/// a pure, replayable function of its date (`?day=` returns exactly what that
/// morning returned, for ever). The two are reconciled by an attempt number
/// folded into the seed, with one hard rule: **attempt 0 is the day itself,
/// untouched.** So this returns 0 for attempt 0 -- contributing nothing, so the
/// canonical day is byte-for-byte what it always was -- and a distinct scramble
/// for every later attempt.
///
/// `?day=X&attempt=0` and `?day=X` are therefore the same lesson, which is the
/// property the archive depends on; `attempt=1`, `2`, ... are the same lesson
/// re-rolled, which is the property "practise more" depends on.
pub fn attempt_salt(attempt: u32) -> u64 {
    // A large odd multiplier spreads consecutive attempts apart before
    // `Seed::new` mixes the result further; times zero is zero, which is the
    // replay guarantee stated in arithmetic.
    (attempt as u64).wrapping_mul(0xA24B_AED4_963E_E407)
}

/// Which item of a pool of `n` belongs to `day`.
///
/// See the module note: a fresh shuffle per cycle, so a pool is exhausted
/// before anything repeats and the order differs each time round.
pub fn slot(day: i64, n: usize, salt: u64) -> usize {
    if n == 0 {
        return 0;
    }
    let n_i = n as i64;
    // `rem_euclid`, not `%`: a negative day (a date before 1970, which a URL
    // can ask for) would otherwise index backwards off the front of the pool.
    let cycle = day.div_euclid(n_i);
    let within = day.rem_euclid(n_i) as usize;
    let mut s = Seed::new(mix(cycle as u64 ^ salt.wrapping_mul(0x1000_0000_0000_0001)));
    s.order(n)[within]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        for probe in [
            (1970, 1, 1),
            (2000, 2, 29),
            (2026, 12, 16),
            (2027, 1, 1),
            (2100, 2, 28),
        ] {
            let i = day_index(probe.0, probe.1, probe.2);
            assert_eq!(civil(i), probe, "round trip failed for {probe:?}");
        }
        assert_eq!(day_index(1970, 1, 1), 0);
        assert_eq!(day_index(1970, 1, 2), 1);
    }

    #[test]
    fn iso_both_ways() {
        let d = day_index(2026, 12, 16);
        assert_eq!(iso(d), "2026-12-16");
        assert_eq!(parse_iso("2026-12-16"), Some(d));
        // A date that does not exist is refused, not quietly slid to March.
        assert_eq!(parse_iso("2026-02-31"), None);
        assert_eq!(parse_iso("nonsense"), None);
        assert_eq!(parse_iso("2026-13-01"), None);
    }

    /// The property the whole scheme exists for: within one cycle of `n` days
    /// every lesson is seen exactly once.
    #[test]
    fn a_cycle_covers_the_pool_exactly_once() {
        for n in 1..12usize {
            for cycle in 0..5i64 {
                let mut seen: Vec<usize> = (cycle * n as i64..(cycle + 1) * n as i64)
                    .map(|d| slot(d, n, 7))
                    .collect();
                seen.sort_unstable();
                assert_eq!(seen, (0..n).collect::<Vec<_>>(), "n={n} cycle={cycle}");
            }
        }
    }

    /// Two pools of different length must not march in step. With a plain
    /// modulus, pools of 6 and 8 agree every 24 days in a visible pattern.
    #[test]
    fn two_pools_do_not_lock_together() {
        let same = (0..400).filter(|d| slot(*d, 6, 1) == slot(*d, 8, 2)).count();
        // Chance alone would give about 400/8 = 50. Anything near zero or near
        // 400 would mean the two are correlated.
        assert!((10..200).contains(&same), "suspicious agreement count: {same}");
    }

    #[test]
    fn consecutive_days_differ() {
        // Not guaranteed by anything for a pool of one, but for a pool of ten
        // a repeat on consecutive days should be rare: only at a cycle
        // boundary, and not often there either.
        let repeats = (0..365).filter(|d| slot(*d, 10, 3) == slot(d + 1, 10, 3)).count();
        assert!(repeats < 40, "too many back-to-back repeats: {repeats}");
    }

    #[test]
    fn apart_never_collides() {
        let mut s = Seed::new(99);
        for _ in 0..500 {
            let a = s.between(1, 5);
            let b = s.apart(1, 5, &[a]);
            assert_ne!(a, b);
        }
    }

    #[test]
    fn a_spread_never_repeats_itself() {
        let mut s = Seed::new(7);
        for k in 1..=9usize {
            let v = s.spread(3, 17, k);
            assert_eq!(v.len(), k);
            let mut u = v.clone();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), k, "spread repeated a value: {v:?}");
            assert!(v.iter().all(|&n| (3..=17).contains(&n)), "out of range: {v:?}");
        }
        // Asked for more than exist: it wraps rather than panicking, because a
        // lesson that renders with a repeat beats a lesson that does not
        // render.
        assert_eq!(s.spread(1, 3, 5).len(), 5);
    }

    #[test]
    fn order_is_a_permutation() {
        let mut s = Seed::new(4);
        for n in 0..20 {
            let mut o = s.order(n);
            o.sort_unstable();
            assert_eq!(o, (0..n).collect::<Vec<_>>());
        }
    }

    /// Attempt 0 must disturb nothing: the "practise more" salt is zero there,
    /// so the canonical day is byte-for-byte what it always was. Later attempts
    /// must each differ, or "practise more" would serve the same numbers again.
    #[test]
    fn attempt_zero_changes_nothing_and_the_rest_differ() {
        assert_eq!(attempt_salt(0), 0, "attempt 0 is the day itself");
        let mut seen = std::collections::HashSet::new();
        for a in 0..256u32 {
            assert!(seen.insert(attempt_salt(a)), "two attempts share a salt: {a}");
        }
    }

    /// The same seed twice is the same numbers. This is the replay guarantee,
    /// and it is the one that quietly breaks if anybody reaches for `rand`.
    #[test]
    fn seeds_are_reproducible() {
        let run = || {
            let mut s = Seed::new(2026_12_16);
            (0..20).map(|_| s.between(0, 1000)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}
