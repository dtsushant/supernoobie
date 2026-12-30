//! # run — a go at everything, rather than the same thing again
//!
//! A **run** is a lesson made of rounds borrowed from all over the kid shelf:
//! count something, then find a place on a line, then join two columns up, then
//! fill a gap. No lesson twice, and never the same kind of asking twice in a
//! row.
//!
//! ## Why it exists
//!
//! The owner asked, on 2026-12-30, for *"all the different interactive
//! questionnaire for kids that comes up randomized, instead of same question
//! repeating"*, because he wanted his son to sit down and go through them.
//!
//! The site could not do it, and the reason was worse than the request
//! implied. "Practise more" on a lesson re-rolls **the same lesson** with fresh
//! numbers -- [`kid::lesson`] says so in as many words -- so a child who wants
//! another go gets `one_more_one_less` again with 7 and 8 instead of 5 and 6.
//! But underneath that sits the real thing, which is what counting the shelf
//! showed:
//!
//! | what the round asks | rounds on the kid shelf |
//! |---|---|
//! | one of four buttons | **565** |
//! | find the place | 47 |
//! | fill the gap | 27 |
//! | count them | 13 |
//! | join them up | 11 |
//! | take aim | **0** |
//! | build it | **0** |
//!
//! Sixty-one of seventy-seven kid lessons are nothing but four buttons. The
//! three shapes the owner asked for after watching his four-year-old -- count,
//! fill, match -- are the rarest things on the site, and the two most physical
//! kinds have never been handed to a child at all. "The same question
//! repeating" was never about the numbers.
//!
//! So a run is not a shuffle of the day's lessons. It is a deliberate
//! re-weighting towards the rounds that cannot be answered by a lucky finger.
//!
//! ## What a run promises
//!
//! Each of these is a test below, because each is a promise a child would
//! notice being broken:
//!
//! - **No two rounds in a row ask the same thing.** The most visible promise:
//!   two counting rounds back to back feel like one round asked twice.
//! - **No lesson appears twice.** Two rounds from `how_many` are two questions
//!   about the same picture.
//! - **No prompt appears twice**, whatever lesson it came from. Four different
//!   lessons all say "Touch every dot"; a child being asked that four times in
//!   ten has the original complaint back.
//! - **No one kind takes more than its share** of the kinds the shelf can
//!   offer. Stopping two in a row does not stop four in ten.
//! - **At least half of a run is touch, not buttons** -- as much more as the
//!   shelf can manage.
//! - **A run is replayable.** Same day, same level, same attempt, same run,
//!   for the same reason [`crate::day`] has no random number generator in it.
//! - **Every round in a run is a real round**, already proved by
//!   `well_formed` where it was written. A run borrows rounds; it never
//!   invents one.
//!
//! ## Where it does not reach
//!
//! A run can only hand out what the shelf holds, and `Aim` and `Build` are not
//! on it for children. `a_run_cannot_offer_what_the_shelf_does_not_hold`
//! records that as a passing test rather than a silence, so the day the first
//! kid-track aiming round is written the gap closes without anybody
//! remembering to come back here.

use crate::day::{mix, Seed};
use crate::{kid, Ask, Lesson, Round};

/// How many rounds a run holds.
///
/// Ten, because a four-year-old's sitting is about that long and because the
/// shelf can just about fill ten without repeating a lesson. It is not a
/// difficulty knob -- a longer run is not a harder one, only a longer one.
pub const LENGTH: usize = 10;

/// The fewest rounds worth calling a run.
///
/// **The length flexes; the level does not.** A level-1 run cannot quite reach
/// ten from level-1 rounds alone, and the first version therefore reached up a
/// level and handed a four-year-old "going backwards now: 25, 21, 17, 13". Six
/// good rounds pitched at the child in front of you beat ten with two of
/// somebody else's in them, so a run that can fill at least this many from its
/// own level stops there and is honest about being shorter.
pub const FLOOR: usize = 6;

/// One round, and where it came from.
struct Borrowed {
    level: u8,
    slug: String,
    title: String,
    round: Round,
    kind: Ask,
}

/// A run at a level: rounds from all over the shelf, mixed.
///
/// `only` narrows it to a single kind -- "just the matching ones" -- which is
/// the other half of the owner's ask: the kinds grouped, so a child who likes
/// one can be given a dozen of it.
pub fn mixed(day: i64, level: u8, attempt: u32, only: Option<Ask>) -> Lesson {
    let shelf = kid::every(day, attempt);
    let mut pool: Vec<Borrowed> = Vec::new();
    for (at, lesson) in &shelf {
        for round in &lesson.rounds {
            let kind = round.kind();
            if only.is_some_and(|want| kind != want) {
                continue;
            }
            pool.push(Borrowed {
                level: *at,
                slug: lesson.slug.clone(),
                title: lesson.title.clone(),
                round: round.clone(),
                kind,
            });
        }
    }

    // Shuffled first, so nothing below depends on the order the shelf happens
    // to be written in.
    let mut seed = Seed::new(mix(
        (day as u64)
            ^ ((attempt as u64) << 20)
            ^ ((level as u64) << 40)
            ^ only.map_or(0, |a| (a.key().len() as u64 + 1) << 48)
            ^ 0x60_0D_1DEA_0000_0001,
    ));
    let order = seed.order(pool.len());
    let mut pool: Vec<Borrowed> = order.into_iter().map(|i| pool[i].clone()).collect();

    // Nearest to the reader's own level first, and touch before buttons. A
    // stable sort, so the shuffle above still decides everything it does not.
    pool.sort_by_key(|b| {
        let away = (i32::from(b.level) - i32::from(level)).unsigned_abs();
        (u32::from(!b.kind.touch()), away)
    });

    let chosen = gather(&pool, LENGTH, level, only.is_some());
    let touch = chosen.iter().filter(|b| b.kind.touch()).count();

    Lesson {
        slug: slug_for(only),
        title: title_for(only),
        hook: hook_for(only, touch, chosen.len()),
        idea: idea_for(only),
        rounds: chosen.iter().map(|b| dressed(b)).collect(),
        takeaway: takeaway_for(only),
    }
}

/// Pick `want` rounds under the promises, loosening them in a fixed order
/// rather than giving up.
///
/// **A short run is a worse answer than a slightly repetitive one.** At level 2
/// exactly one lesson on the shelf has anything to touch, so a strict pass
/// there can only find two or three rounds, and a child handed three rounds has
/// been told the page is broken. So the constraints come off in the order a
/// child would least notice:
///
/// 1. the share that may be buttons,
/// 2. then one round per lesson,
/// 3. and never the rule against two of a kind in a row, which is the one
///    being asked for in the first place.
fn gather(pool: &[Borrowed], want: usize, level: u8, single: bool) -> Vec<Borrowed> {
    // The order the promises come off. Each row is (how many levels away a
    // round may be borrowed from, how many of one kind, how many buttons,
    // one round per lesson).
    //
    // **Level reach comes off first, and last.** A level-1 run that borrows a
    // place round from level 3 hands a four-year-old who cannot read the
    // words "touch the ten that 48 is nearest", which is not a harder question
    // than he was promised -- it is a different one. It happened: the first
    // version chased an even spread of kinds across the whole shelf and pulled
    // 48 and "the middle of 6 and 16" into a run meant for a four-year-old. So
    // the first pass may only use the reader's own level, and widening is what
    // happens when that genuinely cannot fill a run -- which at level 2, where
    // exactly one lesson has anything to touch, it cannot.
    let stages: [(u8, bool, bool, bool); 5] = [
        //reach, share kinds, cap buttons, one per lesson
        (0, true, true, true),
        (1, true, true, true),
        (1, false, false, true),
        (3, false, false, true),
        (3, false, false, false),
    ];

    let mut kinds: Vec<Ask> = Vec::new();
    for b in pool {
        if !kinds.contains(&b.kind) {
            kinds.push(b.kind);
        }
    }
    let share = if kinds.is_empty() { want } else { (want + kinds.len() - 1) / kinds.len() };
    let mut best: Vec<Borrowed> = Vec::new();

    for (reach, shared, capped, one_each) in stages {
        // No one kind may take over. **Stopping two in a row is not enough.**
        // The first run built here was ten touch rounds with nothing repeated
        // next to each other, and "Touch every dot" was rounds one, three, six
        // and eight of it -- four times in ten, from four different lessons, so
        // every rule then written was satisfied. A child does not measure the
        // gap between them; he notices he has been asked the same thing all
        // morning.
        let per_kind = if single || !shared { want } else { share.max(2) };
        let cap = if single || !capped { want } else { want / 2 };

        let mut out: Vec<Borrowed> = Vec::new();
        let mut used: Vec<String> = Vec::new();
        let mut said: Vec<String> = Vec::new();
        let mut buttons = 0usize;
        while out.len() < want {
            let next = pool.iter().position(|b| {
                let near = (i32::from(b.level) - i32::from(level)).unsigned_abs() <= u32::from(reach);
                let fresh = !one_each || !used.contains(&b.slug);
                // **Except when one kind is the whole point.** "Just the
                // matching ones" is every round the same kind by definition,
                // so the rule against two in a row made a grouped run exactly
                // one round long -- and a one-round lesson is not a lesson,
                // it would not even pass `well_formed`.
                let varied = single || out.last().map_or(true, |l: &Borrowed| l.kind != b.kind);
                let room = b.kind.touch() || buttons < cap;
                let spare = out.iter().filter(|o| o.kind == b.kind).count() < per_kind;
                let unsaid = !said.contains(&fingerprint(b, single));
                near && fresh && varied && room && spare && unsaid
            });
            match next {
                Some(i) => {
                    if !pool[i].kind.touch() {
                        buttons += 1;
                    }
                    used.push(pool[i].slug.clone());
                    said.push(fingerprint(&pool[i], single));
                    out.push(pool[i].clone());
                }
                None => break,
            }
        }
        // **Good enough means mostly touch, not merely long enough.** Both
        // early exits below ask for that, and without it level 3 stopped at
        // the first pass with a run that was five number-line rounds and five
        // sets of four buttons -- full length, own level, every rule obeyed,
        // and half of it the thing a run exists to get away from.
        let good = mostly_touch(&out);

        // A short run at the reader's own level beats a full one borrowed from
        // above, but only while it is a good run. This is what keeps a
        // four-year-old's run at level 1: his own shelf can give six touch
        // rounds out of seven, so nothing is borrowed. A level whose own shelf
        // cannot manage that is better off borrowing, and says so by failing
        // this.
        if reach == 0 && out.len() >= FLOOR && good {
            return out;
        }
        if out.len() == want && good {
            return out;
        }
        if nicer(&out, &best) {
            best = out;
        }
    }
    best
}

/// Two rounds in three done with your hands.
fn mostly_touch(run: &[Borrowed]) -> bool {
    run.iter().filter(|b| b.kind.touch()).count() * 3 >= run.len() * 2
}

/// Which of two runs to keep when neither is good enough to stop at.
///
/// More touch rounds wins, and length only breaks the tie -- because six
/// questions a child has to actually do beat ten where half are guessable.
/// Anything below [`FLOOR`] loses to anything at or above it whatever is in it.
fn nicer(a: &[Borrowed], b: &[Borrowed]) -> bool {
    let score = |r: &[Borrowed]| {
        (r.len() >= FLOOR, r.iter().filter(|x| x.kind.touch()).count(), r.len())
    };
    score(a) > score(b)
}

/// What makes two rounds "the same question", which is not the same test in a
/// mixed run as in a grouped one.
///
/// **In a mixed run it is the words.** Four different lessons all say "Touch
/// every dot", and a child asked that four times in ten has the original
/// complaint back whatever the dots are doing.
///
/// **In a grouped run it is the picture.** Asked for "just the counting ones",
/// the words repeating is the whole point of the kind and the picture is what
/// differs. Judging those by their words was measurably wrong, not a matter of
/// taste: `match-the-jugs` holds four rounds that all say "Match each jug to
/// its cups" over jugs of five, seven, four and six cups, so the word test
/// threw away three real questions and left "just the matching ones" three
/// rounds long -- too short for the page to open at all.
fn fingerprint(b: &Borrowed, single: bool) -> String {
    if single {
        // The whole round, which is exact and stays exact. Fingerprinting
        // `visual` alone was wrong and silently so: a matching round's picture
        // is not in `visual` at all, it is in `pairs`, and a counting round's
        // is in neither -- so the four jugs still collapsed to one. There is
        // no list of "the fields that hold the picture" that will not go out
        // of date the next time a kind is added, so take all of them.
        //
        // Done before `dressed` appends the source lesson to `why`, so two
        // identical rounds from different lessons still compare equal.
        format!("{:?}", b.round)
    } else {
        b.round.prompt.clone()
    }
}

/// The round as a run shows it: itself, plus where it came from.
///
/// The `why` is left exactly as it was written. It is the teaching, and the
/// teaching does not change because the round arrived by a different door --
/// and the page both prints it and reads it aloud, so it is no place to put a
/// footnote.
fn dressed(b: &Borrowed) -> Round {
    let mut r = b.round.clone();
    r.from = Some(b.title.clone());
    r
}

fn slug_for(only: Option<Ask>) -> String {
    only.map_or_else(|| "mixed".to_string(), |a| format!("mixed-{}", a.key()))
}

fn title_for(only: Option<Ask>) -> String {
    match only {
        None => "A bit of everything".to_string(),
        Some(Ask::Count) => "Counting, over and over".to_string(),
        Some(Ask::Place) => "Finding the place".to_string(),
        Some(Ask::Fill) => "Filling the gaps".to_string(),
        Some(Ask::Match) => "Joining them up".to_string(),
        Some(Ask::Aim) => "Taking aim".to_string(),
        Some(Ask::Build) => "Building things".to_string(),
        Some(Ask::Choose) => "Picking the right one".to_string(),
    }
}

fn hook_for(only: Option<Ask>, touch: usize, total: usize) -> String {
    match only {
        Some(a) => format!("{total} goes at one thing: {}.", a.doing()),
        None => format!(
            "{total} questions from all over, and no two the same sort in a row. \
             {touch} of them you do with your hands."
        ),
    }
}

fn idea_for(only: Option<Ask>) -> Vec<String> {
    match only {
        Some(a) => vec![
            format!("Every question here asks you to do the same thing: {}.", a.doing()),
            "They come from different lessons, so the pictures change even though \
             what your hands do does not."
                .to_string(),
        ],
        None => vec![
            "This is not a lesson. It is a go at the things the lessons ask you to do, \
             one after another, mixed up."
                .to_string(),
            "Count some, find a place on a line, join two columns, drop a piece into a \
             gap. Never the same sort of question twice in a row, and never the same \
             lesson twice."
                .to_string(),
        ],
    }
}

fn takeaway_for(only: Option<Ask>) -> String {
    match only {
        Some(a) => format!("Same thing to do every time -- {} -- and a different picture every time.", a.doing()),
        None => "Different questions, different hands. That is the point of it.".to_string(),
    }
}

impl Clone for Borrowed {
    fn clone(&self) -> Self {
        Borrowed {
            level: self.level,
            slug: self.slug.clone(),
            title: self.title.clone(),
            round: self.round.clone(),
            kind: self.kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAYS: [i64; 6] = [20_800, 20_801, 20_815, 20_900, 21_000, 21_123];

    #[test]
    #[ignore = "a look at a real run, not a guarantee"]
    fn show_a_run() {
        for level in 1..=3 {
            let r = mixed(20_900, level, 0, None);
            println!("\n== level {level}: {} ==\n{}", r.title, r.hook);
            for (i, round) in r.rounds.iter().enumerate() {
                let from = round.from.as_deref().unwrap_or("");
                println!("  {}. [{:>6}] {}  <- {from}", i + 1, round.kind().key(), round.prompt);
            }
        }
    }

    #[test]
    fn no_two_rounds_in_a_row_ask_the_same_thing() {
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                for pair in r.rounds.windows(2) {
                    assert_ne!(
                        pair[0].kind(),
                        pair[1].kind(),
                        "day {day} level {level}: two {:?} rounds back to back",
                        pair[0].kind()
                    );
                }
            }
        }
    }

    #[test]
    fn a_run_is_long_enough_to_be_worth_sitting_down_for() {
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                assert!(
                    r.rounds.len() >= FLOOR,
                    "day {day} level {level}: a run of {} is not a run",
                    r.rounds.len()
                );
            }
        }
    }

    #[test]
    fn at_least_half_a_run_is_something_you_do_with_your_hands() {
        // The reason the whole module exists. If this ever fails, a run has
        // become the thing it was built to replace.
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                let touch = r.rounds.iter().filter(|x| x.kind().touch()).count();
                assert!(
                    touch * 2 >= r.rounds.len(),
                    "day {day} level {level}: only {touch} of {} rounds are touch -- \
                     that is a quiz again",
                    r.rounds.len()
                );
            }
        }
    }

    #[test]
    fn no_prompt_appears_twice_in_a_run() {
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                let mut said: Vec<&str> = Vec::new();
                for round in &r.rounds {
                    assert!(
                        !said.contains(&round.prompt.as_str()),
                        "day {day} level {level}: \"{}\" asked twice in one run",
                        round.prompt
                    );
                    said.push(&round.prompt);
                }
            }
        }
    }

    #[test]
    fn no_one_kind_takes_over_a_run() {
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                for kind in Ask::all() {
                    let n = r.rounds.iter().filter(|x| x.kind() == kind).count();
                    assert!(
                        n * 2 <= r.rounds.len(),
                        "day {day} level {level}: {n} of {} rounds are {kind:?}",
                        r.rounds.len()
                    );
                }
            }
        }
    }

    #[test]
    fn a_run_stays_at_the_level_it_was_asked_for_unless_it_cannot() {
        // Level 1 is a four-year-old who cannot read. Its own shelf can fill a
        // run, so nothing should be borrowed from further up -- and when a
        // level genuinely cannot (level 2 has one touch lesson on it), the
        // borrowing has to stay next door rather than reach anywhere.
        for day in DAYS {
            let r = mixed(day, 1, 0, None);
            let shelf = kid::every(day, 0);
            for round in &r.rounds {
                let from = round.from.as_deref().unwrap_or("");
                let at = shelf.iter().find(|(_, l)| l.title == from).map(|(at, _)| *at);
                assert_eq!(
                    at,
                    Some(1),
                    "day {day}: a level-1 run borrowed \"{}\" from level {at:?}",
                    round.prompt
                );
            }
        }
    }

    #[test]
    fn most_of_a_run_is_something_you_do_with_your_hands() {
        // Stronger than half, which is what the first version settled for.
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                let touch = r.rounds.iter().filter(|x| x.kind().touch()).count();
                assert!(
                    touch * 3 >= r.rounds.len() * 2,
                    "day {day} level {level}: only {touch} of {} rounds are touch",
                    r.rounds.len()
                );
            }
        }
    }

    #[test]
    fn every_borrowed_round_says_where_it_came_from() {
        // And an ordinary lesson's rounds say nothing, because they are not
        // from anywhere -- they are from there.
        let r = mixed(20_900, 1, 0, None);
        for round in &r.rounds {
            assert!(round.from.is_some(), "a borrowed round with no home: {}", round.prompt);
        }
        let own = kid::lesson(20_900, 1, 0);
        for round in &own.rounds {
            assert!(round.from.is_none(), "a lesson's own round claims to be borrowed");
        }
    }

    #[test]
    fn a_run_is_the_same_run_every_time() {
        let a = mixed(20_900, 1, 0, None);
        let b = mixed(20_900, 1, 0, None);
        assert_eq!(
            a.rounds.iter().map(|r| r.prompt.clone()).collect::<Vec<_>>(),
            b.rounds.iter().map(|r| r.prompt.clone()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn another_go_is_a_different_run_and_not_the_same_one_renumbered() {
        // The complaint this answers, stated as a test: pressing "again" must
        // not hand back the same questions with different numbers in them.
        let first = mixed(20_900, 1, 0, None);
        let again = mixed(20_900, 1, 1, None);
        let same = first
            .rounds
            .iter()
            .zip(&again.rounds)
            .filter(|(a, b)| a.prompt == b.prompt)
            .count();
        assert!(
            same * 2 < LENGTH,
            "a second go repeated {same} of {LENGTH} prompts in the same places"
        );
    }

    #[test]
    fn a_run_never_asks_twice_about_the_same_picture() {
        for day in DAYS {
            for level in 1..=3 {
                let r = mixed(day, level, 0, None);
                let mut seen: Vec<&str> = Vec::new();
                for round in &r.rounds {
                    let from = round.from.as_deref().unwrap_or("");
                    assert!(
                        !seen.contains(&from),
                        "day {day} level {level}: two rounds from the same lesson ({from})"
                    );
                    seen.push(from);
                }
            }
        }
    }

    #[test]
    fn asking_for_one_kind_gets_that_kind_and_nothing_else() {
        for kind in [Ask::Count, Ask::Place, Ask::Fill, Ask::Match] {
            let r = mixed(20_900, 1, 0, Some(kind));
            // Four at the very least, because that is what the page needs to
            // call something a lesson. One is what the first version gave.
            assert!(
                r.rounds.len() >= 4,
                "{kind:?}: a grouped run of {} rounds is not worth opening",
                r.rounds.len()
            );
            for round in &r.rounds {
                assert_eq!(round.kind(), kind, "{kind:?} run contained a {:?}", round.kind());
            }
            assert_eq!(r.slug, format!("mixed-{}", kind.key()));
        }
    }

    #[test]
    fn a_run_cannot_offer_what_the_shelf_does_not_hold() {
        // **Not a pass disguised as a pass.** Aiming and building exist, work,
        // and have renderers -- and no kid lesson has ever contained one. This
        // test records that, so the day somebody writes the first kid-track
        // aiming round it fails and says to come back here and widen the run.
        for kind in [Ask::Aim, Ask::Build] {
            let r = mixed(20_900, 1, 0, Some(kind));
            assert!(
                r.rounds.is_empty(),
                "the kid shelf now has a {kind:?} round -- the run can offer it, and \
                 this test should become an assertion that it DOES"
            );
        }
    }

    #[test]
    fn every_run_is_a_lesson_the_page_would_accept() {
        // The grouped ones too. They are served through the same door and are
        // the ones that were quietly coming back one round long.
        for day in DAYS {
            for level in 1..=3 {
                crate::tests_support::well_formed(&mixed(day, level, 0, None), day);
                for kind in [Ask::Count, Ask::Place, Ask::Fill, Ask::Match] {
                    let r = mixed(day, level, 0, Some(kind));
                    if !r.rounds.is_empty() {
                        crate::tests_support::well_formed(&r, day);
                    }
                }
            }
        }
    }

    #[test]
    fn the_page_and_the_server_agree_on_what_a_round_is() {
        // `learn.js` works a round's kind out by the same ladder of checks in
        // the same order. If one of them ever gains a kind the other has not,
        // this is where it shows.
        assert_eq!(Ask::all().len(), 7, "a kind was added -- learn.js needs the same one");
        for a in Ask::all() {
            assert_eq!(Ask::from_key(a.key()), Some(a));
        }
    }
}
