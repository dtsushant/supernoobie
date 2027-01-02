//! # kid — mathematics for somebody who is still counting on their fingers
//!
//! ## The rule every lesson here follows
//!
//! **Show the thing before asking about the thing.** Every round carries a
//! figure, and the figure is not decoration — the answer is *visible in it*.
//! Three rows of four dots has twelve dots whether or not you know your three
//! times table, so a child who cannot answer can always count, and counting is
//! how the table gets learned in the first place.
//!
//! That is the difference between a worksheet and this. A worksheet asks
//! `3 × 4 = ?` and the only route to the answer is already knowing it, so a
//! child who does not know gets nothing out of the question except the feeling
//! of not knowing.
//!
//! ## The second rule
//!
//! **No timers and no lives.** Pressure is good for recall and bad for
//! understanding, and nothing here is about recall yet. A wrong answer costs
//! the streak and nothing else, and the explanation appears either way.
//!
//! ## Words
//!
//! Short ones, and written to be read aloud by a parent who is also half
//! reading it for the first time. "A pair" rather than "a two-element subset".

use crate::day::{attempt_salt, slot, Seed};
use crate::{Arrow, Bar, Dot, Lesson, Mark, Round, Tone, Topic, Track, Visual};

/// Every lesson the kid track knows, each with the level it is written for.
///
/// **Level 1 is for a four- to six-year-old who cannot read**, and that is not
/// the same thing as smaller numbers: see the block comment above `how_many`
/// for what actually changes. Level 2 is for somebody who can read a prompt and
/// is learning tables and fractions. Level 3 is the harder end of primary --
/// place value, rounding, negatives.
///
/// One list rather than a `match`, because the list is also the ANSWER to "what
/// can this level offer?" -- and a level with nothing in it is a page with
/// nothing on it, which is a thing a test should be able to notice.
const SHELF: &[(u8, fn(&mut Seed) -> Lesson)] = &[
    (1, how_many),
    (1, zero),
    (1, subitise),
    (1, shapes),
    (1, more_or_fewer),
    (1, biggest),
    (1, one_more_one_less),
    (1, fill_the_frame),
    (1, partners),
    (1, take_away),
    (1, altogether),
    (1, pieces),
    (1, hops),
    (1, count_in_twos),
    (1, count_in_threes),
    (1, count_in_fives),
    (1, count_in_tens),
    (1, count_back),
    (1, teen_numbers),
    (1, matching),
    (1, how_many_pairs),
    (1, number_track),
    (1, nearer),
    (1, count_the_lot),
    (1, which_place),
    (2, bonds_to_ten),
    (2, fact_families),
    (2, doubles),
    (2, halving),
    (2, arrays),
    (2, odd_and_even),
    (2, halves),
    (2, patterns),
    (2, compare),
    (2, sharing),
    (2, money),
    (2, balance),
    (2, difference),
    (2, grouping),
    (2, make_ten),
    (2, equal_fractions),
    (2, compare_fractions),
    (2, add_in_any_order),
    (2, double_to_multiply),
    (2, near_doubles),
    (2, multiples),
    (2, digits_and_numbers),
    (3, tens_and_ones),
    (3, borrowing),
    (3, nearest_ten),
    (3, below_zero),
    (3, negatives),
    (3, multiply_by_ten),
    (3, reading_a_chart),
    (3, remainders),
    (3, measuring),
    (3, carrying),
    (3, last_digit),
    (3, counting_on),
    (3, middle),
    (3, adding_nine),
    (3, fraction_of),
    (3, hundreds),
    (3, area),
    (3, perimeter),
    (3, square_numbers),
    (3, add_and_take_ten),
    (2, more_or_less_than_half),
    (3, doubling_grows),
    (3, coordinates),
    (3, a_letter_for_a_number),
    (3, place_value),
    (3, square_root),
    (3, average),
    (3, tenths),
    (3, factors),
    (2, double_and_halve),
    (2, bonds_to_100),
    (2, add_three),
    (2, take_through_ten),
    (2, ordinals),
    (2, bonds_to_twenty),
    // Appended at the END of the shelf on purpose. A lesson's seed is keyed on
    // its SHELF index (see `build`), so inserting in the middle would shift
    // every later index and re-roll every lesson after it -- which can surface
    // a latent repeat in an unrelated lesson (it has before). Appending shifts
    // nothing: only level 1's rotation grows by one, and every existing
    // lesson's numbers are byte-for-byte what they were.
    (1, how_many_cups),
    (1, match_the_jugs),
    (1, the_same_number),
    (1, still_the_same),
    (1, count_on_in_twos),
    (1, count_in_fours),
    (1, count_back_in_twos),
    (1, on_the_line),
    (1, the_last_number),
    (2, hopping_back),
    (1, start_anywhere),
];

/// The levels the kid track knows about, lowest first.
pub const LEVELS: &[u8] = &[1, 2, 3];

/// How many lessons this level can offer. The no-repeat cycle is this long,
/// not the length of the whole shelf.
pub fn pool(level: u8) -> usize {
    SHELF.iter().filter(|(l, _)| *l == level).count()
}

/// The kid lesson for a day, at a level, on a given attempt.
///
/// An unknown level falls back to the whole shelf rather than to nothing. A
/// page that shows no lesson is worse than one that shows a lesson pitched
/// wrongly, and the only way to reach this is a hand-edited URL.
///
/// `attempt` is "practise more": attempt 0 is the day itself, and every later
/// attempt is the *same lesson* re-rolled with fresh numbers. It changes the
/// numbers, never which lesson -- a child who finishes `one_more_one_less` and
/// asks to keep going wants more of that, not a jump to a different topic -- so
/// it is folded into the number seed and kept out of the `slot` that picks the
/// lesson.
pub fn lesson(day: i64, level: u8, attempt: u32) -> Lesson {
    let arms = arms_for(level);
    // A salt distinct from the grown-up pool's, so the two tracks turn over on
    // different days -- and distinct PER LEVEL, so stepping up does not land on
    // the same position in a different pool.
    let which = arms[slot(day, arms.len(), 0x4B1D_0001 ^ (level as u64) << 32)];
    build(which, day, attempt)
}

/// The SHELF indices a level can draw from, falling back to the whole shelf for
/// a level nobody wrote lessons for (reachable only by a hand-edited URL).
fn arms_for(level: u8) -> Vec<usize> {
    let arms: Vec<usize> = SHELF
        .iter()
        .enumerate()
        .filter(|(_, (l, _))| *l == level)
        .map(|(i, _)| i)
        .collect();
    if arms.is_empty() { (0..SHELF.len()).collect() } else { arms }
}

/// Build the lesson at a given SHELF index, on a day, on an attempt.
///
/// The seed is keyed on the SHELF index rather than the level, so a lesson
/// served by name (`by_slug`, for "explore by topic") is byte-for-byte the one
/// the date would have served when it came round -- the archive guarantee, held
/// to for a chosen topic as well as the day's.
fn build(which: usize, day: i64, attempt: u32) -> Lesson {
    let mut s =
        Seed::new((day as u64).wrapping_mul(0x9E37_79B9) ^ which as u64 ^ attempt_salt(attempt));
    SHELF[which].1(&mut s)
}

/// Every topic a level can offer today, each carrying its own first picture so
/// a non-reader can recognise it. This is the kid half of "explore by topic".
pub fn menu(day: i64, level: u8) -> Vec<Topic> {
    arms_for(level).into_iter().map(|which| tile(which, day)).collect()
}

/// Every kid lesson there is, each with the level it sits at.
///
/// `shelf` answers "what is there to tap?" and returns pictures; this returns
/// the lessons themselves, because `run` needs to look INSIDE them -- at what
/// each round asks a child to do -- and a tile cannot say that.
pub fn every(day: i64, attempt: u32) -> Vec<(u8, Lesson)> {
    (0..SHELF.len()).map(|which| (SHELF[which].0, build(which, day, attempt))).collect()
}

/// The whole shelf, every level, for the front door.
///
/// `menu` answers "what may this reader have next?"; this answers "what is
/// there?" -- the question a parent asks on the first page, and the one a child
/// browsing pictures asks without words. Built from the same `tile`, so a
/// topic cannot look like one thing on the front door and another inside.
pub fn shelf(day: i64) -> Vec<Topic> {
    (0..SHELF.len()).map(|which| tile(which, day)).collect()
}

/// One lesson, as something to tap.
fn tile(which: usize, day: i64) -> Topic {
    let l = build(which, day, 0);
    Topic {
        slug: l.slug.clone(),
        title: l.title.clone(),
        track: Track::Kid,
        level: SHELF[which].0,
        // The first round's figure. It is the picture the child taps, and it is
        // the lesson's own, so the menu never promises a drawing the lesson
        // does not then show.
        icon: l.rounds.first().and_then(|r| r.visual.clone()),
    }
}

/// Serve one topic by its slug, so a reader (or a parent) who picked it from the
/// menu gets that lesson rather than the day's. `None` for a slug no kid lesson
/// owns, which lets the caller try the other track. The level is not needed:
/// a slug names exactly one lesson, and `build` does not depend on the level.
pub fn by_slug(slug: &str, day: i64, attempt: u32) -> Option<Lesson> {
    (0..SHELF.len()).find_map(|which| {
        (build(which, day, 0).slug == slug).then(|| build(which, day, attempt))
    })
}

// ---------------------------------------------------------------------------

/// Number bonds to ten. The single most useful fact in primary arithmetic,
/// because every "add nine" becomes "add ten, take one" once you have it.
fn bonds_to_ten(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Every bond except 0 and 10, each asked once, in a shuffled order. Asking
    // the same bond twice in six rounds wastes a round, and nine bonds in six
    // is already a choice about which to leave out.
    let order = s.order(9);
    for &k in order.iter().take(6) {
        let a = (k + 1) as i64; // 1..=9
        let b = 10 - a;
        rounds.push(Round::numeric(
            s,
            format!("{a} dots are coloured in. How many more to fill all ten?"),
            Some(Visual::Dots { rows: 2, cols: 5, lit: a as u32, pair: false, struck: 0 }),
            b,
            &[b + 1, b + 2, b + 3],
            format!(
                "{a} and {b} make 10 — count the empty circles and there are {b}. \
                 Say it both ways: {a} + {b} = 10, and {b} + {a} = 10. Those are the \
                 same fact, so learning one learns two."
            ),
        ));
    }
    Lesson {
        slug: "bonds-to-ten".into(),
        title: "Ten is a team".into(),
        hook: "Learn the pairs that make ten and half of arithmetic gets easier.".into(),
        idea: vec![
            "Ten circles. Some are coloured in, the rest are empty. The two numbers \
             always add up to ten, because there are only ever ten circles."
                .into(),
            "There are only nine of these pairs to learn: 1 and 9, 2 and 8, 3 and 7, \
             4 and 6, 5 and 5 — and then the same ones backwards. Nine facts."
                .into(),
            "Here is what they buy you. 8 + 7 looks hard. But 8 needs 2 to reach ten, \
             so take 2 from the 7: that is 10 and 5 left over, which is 15. Every \
             tricky addition turns into an easy one by going through ten."
                .into(),
        ],
        rounds,
        takeaway: "Pairs that make ten are the stepping stones. Everything crosses by \
                   stepping on ten first."
            .into(),
    }
}

/// Fact families -- that one split of a whole is really four facts at once:
/// `a` and `b` make the whole, `b` and `a` make it too, and taking either part
/// away leaves the other. The thing a child is missing when they can add but
/// get stuck taking away is that subtraction is not a separate skill -- it is
/// finding the part of a split you cannot see. Distinct from `bonds_to_ten`,
/// which drills the nine specific pairs that make ten; this is the general
/// relationship between a whole and its two parts, and the inverse that falls
/// out of it, for any whole.
///
/// The figure: a row of `whole` circles, `a` of them filled. The filled ones
/// are one part, the empty ones the other, and the whole row is the whole -- so
/// all four facts are readable off the one picture by counting the filled, the
/// empty, or the lot.
fn fact_families(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct (whole, a) splits dealt from one shuffle, so no two rounds show
    // the same picture or ask the same thing. Each part is at least two, so
    // neither the filled nor the empty group is ever a single lonely circle.
    // See `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (6..=12).flat_map(|w| (2..=w - 2).map(move |a| (w, a))).collect();
    let deal = s.order(cases.len());
    for i in 0..5 {
        let (whole, a) = cases[deal[i]];
        let b = whole - a;
        let fig =
            Visual::Dots { rows: 1, cols: whole as u32, lit: a as u32, pair: false, struck: 0 };
        if i == 0 {
            // Open by counting the WHOLE pile, before it is split (new
            // 2026-12-31). The four facts the lesson reads off one split all rest
            // on knowing the whole the parts make, so the child builds that whole
            // with a finger first -- a full row, every circle a bead, nothing
            // empty yet -- and the rounds below then split this same size two
            // ways. Level 2 gains another lesson with something to touch.
            rounds.push(Round::count(
                "Touch every circle. How many in the whole pile?",
                Visual::Dots { rows: 1, cols: whole as u32, lit: whole as u32, pair: false, struck: 0 },
                format!(
                    "{whole}. You counted the whole pile. In a moment it gets split into two parts \
                     \u{2014} some filled, the rest empty \u{2014} and every fact in this lesson is just \
                     those two parts and this {whole} read a different way round: part and part make \
                     {whole}, and {whole} take a part leaves the other. Knowing the whole is what \
                     makes all four facts one picture instead of four things to learn."
                ),
            ));
        } else if i == 3 {
            // The inverse, said as taking away.
            rounds.push(Round::numeric(
                s,
                format!("{whole} take away {a}. How many left?"),
                Some(fig),
                b,
                &[a, whole, b + 1],
                format!(
                    "{b}. The {a} filled circles are one part; cover them and the {b} empty ones \
                     are what is left. Taking a part from the whole always leaves the OTHER part \u{2014} \
                     so {whole} take away {a} is {b}, which is the very same picture as {a} and {b} \
                     make {whole}, just read with one part hidden."
                ),
            ));
        } else if i == 4 {
            // Swapping the two parts round.
            rounds.push(Round::numeric(
                s,
                format!("{a} and {b} make {whole}. What do {b} and {a} make?"),
                Some(fig),
                whole,
                &[whole + 1, whole - 1, a],
                format!(
                    "{whole}, the same. Swapping the two parts round changes nothing about how \
                     many there are altogether \u{2014} the filled and empty circles are the same \
                     circles whichever you count first. So {a} and {b}, and {b} and {a}, are one \
                     fact and not two."
                ),
            ));
        } else {
            // The missing part -- subtraction before the word.
            rounds.push(Round::numeric(
                s,
                format!("{whole} is {a} and how many more?"),
                Some(fig),
                b,
                &[a, whole, b + 1],
                format!(
                    "{b}. Count the empty circles. The whole row is {whole}, {a} are filled, so \
                     the rest must be {b} \u{2014} and finding a missing part like this IS taking \
                     away: {whole} take away {a} is {b}. A child who can see the other part can \
                     already subtract, before a minus sign means anything."
                ),
            ));
        }
    }
    Lesson {
        slug: "fact-families".into(),
        title: "One picture, four facts".into(),
        hook: "Split a pile into two and you have not learned one fact but four.".into(),
        idea: vec![
            "A row of circles, some filled and some empty. The filled ones are one part, the \
             empty ones the other, and the whole row is the whole. That is a split, and every \
             split carries four facts at once."
                .into(),
            "Say the whole is seven, with three filled and four empty. Then three and four make \
             seven, and four and three make seven, and seven take away three leaves four, and \
             seven take away four leaves three. Four facts, one picture \u{2014} and the two \
             take-aways are not new, they are the adding read with one part hidden."
                .into(),
            "This is the thing a child is missing when they can add but get stuck taking away: \
             subtraction is not a separate skill, it is finding the part you cannot see. Learn \
             the split and the taking-away comes with it."
                .into(),
        ],
        rounds,
        takeaway: "A whole split into two parts is four facts at once \u{2014} two ways to add \
                   and two to take away \u{2014} and taking away is just finding the part you hid."
            .into(),
    }
}

/// Doubles, and the near-doubles that ride on them.
fn doubles(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let order = s.order(9);
    for (i, &k) in order.iter().take(6).enumerate() {
        let n = (k + 1) as i64; // 1..=9
        // The last two rounds take the near-double, which is the whole reason
        // doubles are worth memorising.
        if i >= 4 {
            let right = 2 * n + 1;
            rounds.push(Round::numeric(
                s,
                format!("You know double {n} is {}. So what is {n} + {}?", 2 * n, n + 1),
                // Column-major fill, so `2n + 1` lit in a 2-by-(n+1) grid is
                // n complete pairs and one dot standing on its own -- which is
                // exactly the picture the sentence describes.
                Some(Visual::Dots {
                    rows: 2,
                    cols: (n + 1) as u32,
                    lit: (2 * n + 1) as u32,
                    pair: true, struck: 0,
                }),
                right,
                &[2 * n, 2 * n + 2, 2 * n + 3],
                format!(
                    "{n} + {} is just double {n} with one spare: {} + 1 = {right}. \
                     Look at the picture — the top row has {n}, the bottom has {}, and \
                     only the last one has no partner.",
                    n + 1,
                    2 * n,
                    n + 1
                ),
            ));
        } else if i == 0 {
            // A COUNTING round opens the lesson (added 2026-12-31): before you
            // are asked to KNOW a double you touch one out, so the fact starts
            // as something you did with your own finger rather than a button you
            // guessed. Two rows of `n` are the gentlest big count there is --
            // top row then bottom, nothing to lose your place in -- and the
            // number you land on IS double `n`. The figure is the same two rows
            // the recall rounds below draw; here they are the buttons.
            rounds.push(Round::count(
                format!("Double {n} is two rows of {n}. Touch every dot."),
                Visual::Dots { rows: 2, cols: n as u32, lit: (2 * n) as u32, pair: true, struck: 0 },
                format!(
                    "{}. Two rows of {n}, so {n} and {n} is {} \u{2014} you just counted it rather \
                     than remembering it. Doubling is the easiest kind of adding because both \
                     numbers are the same, so there is only one to remember, and now you have \
                     seen where the answer comes from.",
                    2 * n, 2 * n
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is double {n}?"),
                Some(Visual::Dots { rows: 2, cols: n as u32, lit: (2 * n) as u32, pair: true, struck: 0 }),
                2 * n,
                &[2 * n + 1, 2 * n + 2, 2 * n + 3],
                format!(
                    "Two rows of {n}. Count one row, then the other: {n} and {n} is {}. \
                     Doubling is the easiest kind of adding because both numbers are \
                     the same, so there is only one to remember.",
                    2 * n
                ),
            ));
        }
    }
    Lesson {
        slug: "doubles".into(),
        title: "Double it".into(),
        hook: "Ten facts you can learn in a week, and they unlock a hundred sums.".into(),
        idea: vec![
            "Doubling means the same number twice. Two rows, the same length. You can \
             see it, so you do not have to work it out."
                .into(),
            "Learn these ten and stop: double 1 is 2, double 2 is 4, double 3 is 6, \
             double 4 is 8, double 5 is 10, double 6 is 12, double 7 is 14, double 8 \
             is 16, double 9 is 18, double 10 is 20."
                .into(),
            "Now the clever part. 7 + 8 is not a new fact — it is double 7 with one \
             extra, so 14 + 1 = 15. Any two numbers next to each other work this way. \
             One fact doing the work of two."
                .into(),
        ],
        rounds,
        takeaway: "Learn the doubles, and every pair of neighbours comes free.".into(),
    }
}

/// Halving a number -- splitting it into two equal groups -- as the exact
/// undoing of `doubles`. A child who knows double 6 is 12 is one short step from
/// knowing half of 12 is 6, and the point of the lesson is to make that one step
/// rather than treat halving as a separate fact to learn from scratch.
///
/// Distinct from `halves`, which is about fractions of a single whole (one slice
/// out of three, and why 1/8 is smaller than 1/3). This is halving an AMOUNT of
/// separate things -- share the pile fairly between two -- which is where
/// doubling, sharing and even numbers all meet.
///
/// The figure makes the answer visible: the number split into two equal rows, so
/// the answer is simply the length of one row and a child who cannot yet recall
/// the fact can count along a row and be right. Only even numbers, because half
/// of an odd number is not a whole thing to count -- the lesson that odd numbers
/// will not split evenly lives in `partners` and `odd_and_even`.
fn halving(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Seven distinct half-values from one shuffle, so every round halves a
    // different number: `h` is the answer and `n = 2h` the number halved, both
    // distinct across rounds, which makes every prompt, figure and answer
    // distinct. Seven rather than six because the first round is now a counting
    // one and consumes a value of its own. See `Seed::spread`.
    let hs = s.spread(2, 10, 7);
    // The opening round is a COUNTING one, like `sharing` and `grouping` before
    // it: before a child is asked for HALF, they touch the whole pile out. You
    // cannot split a pile fairly into two until you know how big it is -- halving
    // is division by two, and no division can begin before the whole is counted.
    // The smallest pile is pulled to the front so the very first count is the
    // gentlest, and the other six keep their dealt order so the doubling-link
    // round still lands last. Level 2 was the thinnest track for anything to
    // touch, and `halving` had only four-button rounds before this.
    let smallest = (0..7).min_by_key(|&k| hs[k]).unwrap();
    let mut order: Vec<usize> = (0..7).collect();
    order.swap(0, smallest);
    for (i, &idx) in order.iter().enumerate() {
        let h = hs[idx];
        let n = 2 * h;
        // Two equal rows of `h`, so halving is visibly "split into two fair
        // rows" and the answer is the length of one row.
        let fig = Visual::Dots { rows: 2, cols: h as u32, lit: n as u32, pair: false, struck: 0 };
        if i == 0 {
            // Count the whole pile out before splitting it. The figure is those
            // two equal rows already full, so the number counted is `n` (what
            // `things()` reads off a fully-lit 2-by-`h` grid), and the very next
            // rounds split that same shape down the middle.
            rounds.push(Round::count(
                "Touch every one. In a moment we will split these fairly into two rows.".to_string(),
                fig,
                format!(
                    "{n}. Count the whole pile first, because halving is splitting a pile fairly \
                     into two \u{2014} and you cannot share fairly until you know how many there \
                     are to share. These {n} are about to become two equal rows; for now the job \
                     is only to know the pile is {n}."
                ),
            ));
        } else if i == 6 {
            // The link that is the whole point: halving is doubling backwards.
            rounds.push(Round::numeric(
                s,
                format!("Double {h} is {n}. So what is half of {n}?"),
                Some(fig),
                h,
                &[n, h + 1, (h - 1).max(1)],
                format!(
                    "{h}. Halving undoes doubling: you just told yourself double {h} is {n}, so \
                     half of {n} must be {h} \u{2014} the two rows in the picture are the two \
                     equal halves. Every doubling fact you know is a halving fact read \
                     backwards, so learning one learns both."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is half of {n}?"),
                Some(fig),
                h,
                &[n, h + 1, (h - 1).max(1)],
                format!(
                    "{h}. Half means split fairly into two equal groups \u{2014} the picture \
                     shows {n} as two rows of {h}, so one half is {h}. Count along a single row \
                     if you are not sure. Halving is sharing between two, and it is doubling \
                     run backwards: double {h} is {n}, so half of {n} is {h}."
                ),
            ));
        }
    }
    Lesson {
        slug: "halving".into(),
        title: "Half of it".into(),
        hook: "Split it fairly into two. Halving is doubling run backwards.".into(),
        idea: vec![
            "Halving a number means splitting it into two equal groups. The picture shows the \
             number as two rows the same length, so half of it is the length of one row \u{2014} \
             count along a single row and that is your answer."
                .into(),
            "The useful part: halving is doubling backwards. If you know double 6 is 12, then \
             you already know half of 12 is 6 \u{2014} it is the same fact read the other way. So \
             every double you have learned is a halving you get for free, and the other way \
             round."
                .into(),
            "And it only comes out whole for even numbers. Half of an odd number leaves \
             somebody holding a spare, which is exactly what makes a number odd \u{2014} so \
             halving and odd-and-even are the same idea seen from two sides."
                .into(),
        ],
        rounds,
        takeaway: "Half is a fair split into two equal rows \u{2014} and it is just doubling \
                   backwards, so every double you know is a halving too."
            .into(),
    }
}

/// Multiplication as a rectangle, which is what it actually is.
fn arrays(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Every rectangle worth drawing, shuffled once and dealt from. Drawing the
    // sides independently each round gave "3 rows of 2" twice in one lesson.
    let cases: Vec<(i64, i64)> = (2..=6).flat_map(|r| (2..=7).map(move |c| (r, c))).collect();
    let mut deal = s.order(cases.len());
    // The opening round is a COUNTING one (added 2026-12-31): before a child is
    // asked to KNOW `r` × `c` they touch the whole rectangle out, dot by dot, so
    // the product starts as something done with a finger rather than a button
    // guessed -- which is exactly the move this lesson's own `why` already tells
    // them to make ("count one row, then count it `r` times"). The smallest of
    // the six dealt rectangles is pulled to the front so the count is the
    // gentlest on offer; the other five keep their dealt order, so every figure
    // and answer stays distinct and the commutative round at position 4 is
    // untouched. Level 2 had only `patterns`, then `multiples` (fill) and
    // `doubles` (count) before this made a fourth with something to touch.
    let smallest = (0..6)
        .min_by_key(|&k| {
            let (r, c) = cases[deal[k]];
            r * c
        })
        .unwrap();
    deal.swap(0, smallest);
    for i in 0..6 {
        let (r, c) = cases[deal[i]];
        let right = r * c;
        if i == 0 {
            rounds.push(Round::count(
                format!("Touch every dot. {r} rows of {c}."),
                Visual::Dots {
                    rows: r as u32,
                    cols: c as u32,
                    lit: right as u32,
                    pair: false, struck: 0,
                },
                format!(
                    "{right}. You counted it rather than knowing it, and that is the whole \
                     point: {r} rows of {c} is {r} × {c} = {right}. A times table is just a \
                     rectangle of dots you can always count if you forget the answer. Count \
                     one row -- that is {c} -- then count it {r} times and you land on the \
                     same {right}."
                ),
            ));
        } else if i == 4 {
            // The commutative round. The point of drawing it as a rectangle is
            // that turning the page is the proof.
            rounds.push(Round::numeric(
                s,
                format!("{r} rows of {c} is {right}. What is {c} rows of {r}?"),
                Some(Visual::Dots {
                    rows: c as u32,
                    cols: r as u32,
                    lit: right as u32,
                    pair: false, struck: 0,
                }),
                right,
                &[right + r + 1, right + c + 2, right + 1],
                format!(
                    "Still {right}. It is the same rectangle, turned sideways — no dot \
                     was added or taken away. That is why you only have to learn half a \
                     times table: {r} × {c} and {c} × {r} are one fact wearing two hats."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("How many dots? {r} rows of {c}."),
                Some(Visual::Dots {
                    rows: r as u32,
                    cols: c as u32,
                    lit: right as u32,
                    pair: false, struck: 0,
                }),
                right,
                &[right + c, right + r + 1, right + 1],
                format!(
                    "{r} × {c} = {right}. Count one row — that is {c} — and then count \
                     it {r} times. Or count down a column instead; you get the same \
                     answer, which is the hint for the next round."
                ),
            ));
        }
    }
    Lesson {
        slug: "arrays".into(),
        title: "Times tables are rectangles".into(),
        hook: "Stop memorising and start counting dots. The rectangle does the work.".into(),
        idea: vec![
            "3 × 4 is not a spell. It is three rows of four dots, and if you forget the \
             answer you can count them. Twelve."
                .into(),
            "Drawn this way, two things you were told become obvious. Turning the \
             rectangle on its side does not change how many dots there are — so 3 × 4 \
             and 4 × 3 are the same number, and you only ever learn half a times table."
                .into(),
            "And multiplying by zero gives zero because a rectangle with no rows has no \
             dots in it. Not a rule. Just what the picture looks like."
                .into(),
        ],
        rounds,
        takeaway: "If you forget a times table, draw the rectangle. The answer is sitting \
                   in it."
            .into(),
    }
}

/// Odd and even, defined by pairing rather than by a list of endings.
fn odd_and_even(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let ns = s.spread(3, 17, 6);
    for i in 0..6 {
        let n = ns[i];
        let even = n % 2 == 0;
        if i == 5 {
            // The one that is worth more than the rest: odd + odd.
            let a = 2 * s.between(1, 5) + 1;
            let b = 2 * s.between(1, 5) + 1;
            rounds.push(Round::worded(
                s,
                format!("{a} is odd and {b} is odd. Is {a} + {b} odd or even?"),
                Some(Visual::Dots {
                    rows: 2,
                    cols: ((a + b + 1) / 2) as u32,
                    lit: (a + b) as u32,
                    pair: true, struck: 0,
                }),
                "even",
                &["odd", "it depends"],
                format!(
                    "Even — always. Each odd number has exactly one dot with no partner. \
                     Put two odd numbers together and those two lonely dots find each \
                     other. {a} + {b} = {}, and it pairs up perfectly.",
                    a + b
                ),
            ));
        } else if i == 0 {
            // A COUNTING round opens the lesson (added 2026-12-31): before you
            // are asked to JUDGE odd or even you count the pile out with your own
            // finger, so the thing being judged starts as something you made
            // rather than a word you picked. The dots are laid in twos, so while
            // you count you also see whether the last one found a partner -- which
            // IS the answer the rounds below ask for in words. Same figure those
            // rounds draw; here the dots are the buttons.
            rounds.push(Round::count(
                format!("Touch every dot. Count the {n}."),
                Visual::Dots {
                    rows: 2,
                    cols: ((n + 1) / 2) as u32,
                    lit: n as u32,
                    pair: true, struck: 0,
                },
                if even {
                    format!(
                        "{n}. Laid out in twos, every dot found a partner and none is left \
                         standing \u{2014} that is what EVEN means, and it is why {n} shares \
                         fairly between two with {} each. You counted it rather than being told.",
                        n / 2
                    )
                } else {
                    format!(
                        "{n}. Laid out in twos, one dot is left standing with nobody to pair \
                         with \u{2014} that is what ODD means: {} pairs and one spare. You found \
                         it by counting rather than being told, and the rounds below ask the \
                         same question in words.",
                        n / 2
                    )
                },
            ));
        } else {
            rounds.push(Round::worded(
                s,
                format!("Pair up {n} dots. Odd or even?"),
                Some(Visual::Dots {
                    rows: 2,
                    cols: ((n + 1) / 2) as u32,
                    lit: n as u32,
                    pair: true, struck: 0,
                }),
                if even { "even" } else { "odd" },
                if even { &["odd"] } else { &["even"] },
                if even {
                    format!(
                        "Even. Every dot found a partner and nothing is left over, so \
                         {n} splits into two equal halves of {}.",
                        n / 2
                    )
                } else {
                    format!(
                        "Odd. One dot is left standing with nobody to pair with — that \
                         is the whole meaning of odd. {n} is {} pairs and one spare.",
                        n / 2
                    )
                },
            ));
        }
    }
    Lesson {
        slug: "odd-even".into(),
        title: "The one left over".into(),
        hook: "Odd and even is not about the last digit. It is about whether everybody \
               gets a partner."
            .into(),
        idea: vec![
            "Line the dots up in twos. If everybody has a partner, the number is even. \
             If one dot is left standing on its own, it is odd. That is the definition — \
             the rule about numbers ending in 0, 2, 4, 6 or 8 is just a shortcut."
                .into(),
            "Even means you can share it fairly between two people. Odd means somebody \
             is holding the extra sweet, which is why it matters at a birthday party."
                .into(),
            "And here is something you can check all day and never find an exception: \
             two odds added together always make an even. The two lonely dots pair up \
             with each other."
                .into(),
        ],
        rounds,
        takeaway: "Pair them up. Nothing left over is even; one left over is odd.".into(),
    }
}

/// Fractions, as a thing cut up, with the trap about bigger bottom numbers.
fn halves(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let sizes = [2i64, 3, 4, 5, 6, 8];
    // Every (slices, shaded) worth drawing, dealt from a shuffled pool. Two
    // rounds with the same pie are one round.
    let cases: Vec<(i64, i64)> =
        sizes.iter().flat_map(|&t| (1..t).map(move |sh| (t, sh))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (total, shaded) = cases[deal[i]];
        if i == 3 {
            // The trap: a bigger bottom number means smaller pieces.
            let a = s.pick(&[2i64, 3, 4]);
            let b = a + s.between(2, 4);
            rounds.push(Round::worded(
                s,
                format!("Which is the bigger slice — one piece out of {a}, or one out of {b}?"),
                Some(Visual::Bars {
                    bars: vec![
                        Bar {
                            label: format!("1/{a}"),
                            value: 1.0 / a as f64,
                            tone: Tone::Subject,
                        },
                        Bar { label: format!("1/{b}"), value: 1.0 / b as f64, tone: Tone::Other },
                    ],
                }),
                format!("one out of {a}"),
                &[&format!("one out of {b}"), "they are the same"],
                format!(
                    "One out of {a} is bigger. This is the thing fractions trip \
                     everybody up with: {b} is a bigger number than {a}, but cutting a \
                     cake into {b} pieces makes each piece SMALLER. More cuts, less cake \
                     per person."
                ),
            ));
        } else if i == 5 {
            // The complement.
            rounds.push(Round::numeric(
                s,
                format!(
                    "{shaded} {} out of {total} shaded. How many are NOT shaded?",
                    if shaded == 1 { "slice is" } else { "slices are" }
                ),
                Some(Visual::Pie { total: total as u32, shaded: shaded as u32 }),
                total - shaded,
                &[total, total + 1, total + 2],
                format!(
                    "{} are left. The shaded and the plain always add up to the whole \
                     thing, because there is nowhere else for a slice to be: \
                     {shaded} + {} = {total}.",
                    total - shaded,
                    total - shaded
                ),
            ));
        } else {
            rounds.push(Round::worded(
                s,
                "How much of the circle is shaded?".to_string(),
                Some(Visual::Pie { total: total as u32, shaded: shaded as u32 }),
                format!("{shaded}/{total}"),
                &[
                    &format!("{total}/{shaded}"),
                    &format!("{shaded}/{}", total + 1),
                    &format!("{}/{}", shaded + 1, total + 2),
                ],
                format!(
                    "{shaded}/{total}. The bottom number says how many equal pieces the \
                     whole thing was cut into — {total}. The top number says how many \
                     you have got — {shaded}. Bottom: how many pieces. Top: how many \
                     yours."
                ),
            ));
        }
    }
    Lesson {
        slug: "fractions".into(),
        title: "Cutting things up fairly".into(),
        hook: "Why 1/8 is smaller than 1/3, even though 8 is bigger than 3.".into(),
        idea: vec![
            "A fraction is a thing cut into equal pieces. The bottom number says how \
             many pieces the whole thing was cut into. The top number says how many of \
             them you have."
                .into(),
            "Equal is the important word. Three pieces of a cake are only thirds if they \
             are the same size — otherwise somebody has been cheated and it is not a \
             fraction at all."
                .into(),
            "Now the one that catches people. Cut a cake into 8 and each piece is \
             smaller than if you had cut it into 3. The bigger the bottom number, the \
             more people are sharing, so the less each person gets."
                .into(),
        ],
        rounds,
        takeaway: "Bottom number: how many ways it was shared. More sharing, smaller \
                   share."
            .into(),
    }
}

/// Pairs that make 100. Bonds to ten, grown up a size — the mental-maths
/// trick behind giving change from a pound and adding in your head.
fn bonds_to_100(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Every amount worth asking its partner to 100, shuffled once and dealt
    // from. Tens first (the clean case), then the multiples of five that make
    // a child think. Two rounds with the same number are one round.
    let amounts = [10i64, 20, 30, 40, 60, 70, 80, 90, 25, 75, 45, 55, 35, 65];
    let deal = s.order(amounts.len());
    for i in 0..6 {
        let have = amounts[deal[i]];
        let need = 100 - have;
        if i == 4 {
            // The inverse relationship — what the partner does when the amount
            // changes. This is the idea, not the arithmetic.
            rounds.push(Round::worded(
                s,
                "Two numbers make 100 together. If one of them gets BIGGER, what must the other do?",
                None,
                "get smaller",
                &["get bigger", "stay the same"],
                "It must get smaller. The two always have to add up to 100, and there is only so much \
                 room: if one takes more of the 100, there is less left for the other. That is why \
                 every pair that makes 100 comes in a seesaw — push one up and the other goes down by \
                 exactly as much.",
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("You have {have}. How many MORE to make 100?"),
                Some(Visual::Bars {
                    bars: vec![
                        Bar { label: format!("have {have}"), value: have as f64, tone: Tone::Subject },
                        Bar { label: "want 100".into(), value: 100.0, tone: Tone::Quiet },
                    ],
                }),
                need,
                // Counted the wrong way (to ten not a hundred), overshot, undershot.
                &[need + 10, need - 10, have],
                format!(
                    "{need}. Look at how far the short bar is from 100 — that gap is the answer. \
                     {have} and {need} make 100, because {have} + {need} = 100. The quick way: count \
                     on in tens from {have} up to 100, and the jumps you make are the {need} you \
                     needed."
                ),
            ));
        }
    }
    Lesson {
        slug: "bonds-to-100".into(),
        title: "Making a hundred".into(),
        hook: "The pairs that make 100 are the bonds to ten wearing a bigger coat — and the trick behind giving change from a pound.".into(),
        idea: vec![
            "Two numbers that add up to 100 are called a bond to 100. 40 and 60. 30 and 70. 25 and \
             75. Once you know a pair, you know it both ways round — 60 needs 40, and 40 needs 60."
                .into(),
            "They are the bonds to ten grown a size. You already know 4 and 6 make 10; stick a zero \
             on each and 40 and 60 make 100. So you do not have to learn them all again — you count \
             on in tens, or lean on the ten-bond you already have."
                .into(),
            "This is the trick behind change. If something costs 70p and you pay with a pound, the \
             change is the partner of 70 — 30p. Shopkeepers do not take 70 from 100 in their head; \
             they count UP from 70 to 100, which is faster and is exactly a bond to 100."
                .into(),
        ],
        rounds,
        takeaway: "Pairs that make 100 are bonds to ten with a zero on the end. Count up to fill the \
                   gap — that is how you give change."
            .into(),
    }
}

/// Patterns on a number line — the first step towards algebra.
fn patterns(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Every (start, step) worth asking, shuffled once and dealt from -- not
    // drawn fresh each round. Independent draws agreed with themselves and gave
    // "4, 7, 10, 13" three times in one lesson, which costs half the lesson and
    // reads as a fault. `well_formed` now refuses it.
    let cases: Vec<(i64, i64)> =
        [2i64, 3, 4, 5, 10].iter().flat_map(|&st| (0..=5).map(move |b| (b, st))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (start, step) = cases[deal[i]];
        let terms: Vec<i64> = (0..4).map(|k| start + k * step).collect();
        if i == 5 {
            // Backwards, because a pattern that only ever goes up is half a
            // pattern, and counting back is where subtraction lives.
            let hi = start + 5 * step;
            let back: Vec<i64> = (0..4).map(|k| hi - k * step).collect();
            let shown = back.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
            let right = hi - 4 * step;
            rounds.push(Round::fill(
                s,
                format!("Going backwards now: {shown}, ... what comes next?"),
                Visual::Line {
                    from: (right - step) as f64,
                    to: (hi + step) as f64,
                    step: step as f64,
                    marks: back
                        .iter()
                        .map(|&t| Mark { at: t as f64, label: t.to_string(), tone: Tone::Subject })
                        .chain(std::iter::once(Mark {
                            at: right as f64,
                            label: "?".into(),
                            tone: Tone::Key,
                        }))
                        .collect(),
                },
                &[right, right - step, right + step],
                format!(
                    "{right}. Each step goes DOWN by {step} this time. A pattern has a \
                     step size and a direction, and taking {step} away over and over is \
                     what subtraction looks like on the line."
                ),
            ));
        } else {
            let shown = terms.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
            let right = start + 4 * step;
            let marks: Vec<Mark> = terms
                .iter()
                .map(|&t| Mark { at: t as f64, label: t.to_string(), tone: Tone::Subject })
                .chain(std::iter::once(Mark {
                    at: right as f64,
                    label: "?".into(),
                    tone: Tone::Key,
                }))
                .collect();
            rounds.push(Round::fill(
                s,
                format!("{shown}, ... what comes next?"),
                Visual::Line {
                    from: (start - step) as f64,
                    to: (right + step) as f64,
                    step: step as f64,
                    marks,
                },
                &[right, right + step, right + 1],
                format!(
                    "{right}. The jumps are all the same size — {step} each time — so \
                     the next one is {} + {step}. Notice you never had to add up from \
                     the start; you only had to know the size of one jump.",
                    terms[3]
                ),
            ));
        }
    }
    Lesson {
        slug: "patterns".into(),
        title: "What comes next".into(),
        hook: "Spotting the jump is the first thing algebra ever asks you to do.".into(),
        idea: vec![
            "A pattern is numbers with the same jump between them. 3, 6, 9, 12 jumps by \
             three every time. Find the jump and you can carry on for ever."
                .into(),
            "Look at the number line, not the list. The dots are evenly spaced, and \
             that even spacing IS the pattern. Once you see the spacing you do not have \
             to add anything up."
                .into(),
            "This is skip counting, and skip counting is the times tables arriving by \
             the back door: 3, 6, 9, 12 is the three times table, written as a walk."
                .into(),
        ],
        rounds,
        takeaway: "Find the jump. Then the next number is just one more jump.".into(),
    }
}

/// Comparing amounts, where the figure is the argument.
fn compare(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Twelve distinct numbers, paired off. BOTH sides have to be dealt from the
    // one shuffle, not just the left: this lesson keeps its numbers in the
    // figure and the choices, so "7 against 12" and "12 against 7" are the same
    // round with the bars swapped, and distinct left-hand sides alone did not
    // stop it. See `Seed::spread`.
    let picked = s.spread(4, 40, 12);
    for i in 0..6 {
        let a = picked[2 * i];
        let b = picked[2 * i + 1];
        let bars = vec![
            Bar { label: a.to_string(), value: a as f64, tone: Tone::Subject },
            Bar { label: b.to_string(), value: b as f64, tone: Tone::Other },
        ];
        if i == 4 {
            rounds.push(Round::numeric(
                s,
                "How many MORE does the bigger pile have?".to_string(),
                Some(Visual::Bars { bars }),
                (a - b).abs(),
                &[a + b, (a - b).abs() + 1, (a - b).abs() + 2],
                format!(
                    "{}. 'How many more' is the gap between the two bars, and finding a \
                     gap is subtraction: {} − {} = {}. The word 'more' is doing the \
                     subtracting.",
                    (a - b).abs(),
                    a.max(b),
                    a.min(b),
                    (a - b).abs()
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                "Which is more?".to_string(),
                Some(Visual::Bars { bars }),
                a.max(b),
                &[a.min(b)],
                format!(
                    "{} is more. You can see it without counting — the taller bar wins. \
                     That is what a picture of numbers is FOR: it turns 'work it out' \
                     into 'look at it'.",
                    a.max(b)
                ),
            ));
        }
    }
    Lesson {
        slug: "compare".into(),
        title: "Which is more".into(),
        hook: "Turn numbers into heights and comparing stops being work.".into(),
        idea: vec![
            "Two numbers, drawn as two bars. The taller bar is the bigger number. You \
             do not have to count anything."
                .into(),
            "This is the oldest trick in mathematics and it never stops being useful: if \
             a question is hard as numbers, draw it. Grown-ups call the drawings graphs \
             and put them in newspapers."
                .into(),
            "When somebody asks how many MORE, they are asking about the gap between \
             the tops of the bars — and measuring a gap means taking the smaller away \
             from the bigger."
                .into(),
        ],
        rounds,
        takeaway: "Draw the numbers as heights. Bigger is taller; 'how many more' is the \
                   gap."
            .into(),
    }
}

/// Place value, which is the actual reason big numbers are manageable.
fn tens_and_ones(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let ns = s.spread(11, 99, 6);
    for i in 0..6 {
        let n = ns[i];
        let tens = n / 10;
        let ones = n % 10;
        if i == 2 {
            rounds.push(Round::numeric(
                s,
                format!("{tens} bundles of ten and {ones} loose ones. What number is that?"),
                Some(Visual::Dots {
                    rows: tens as u32,
                    cols: 10,
                    lit: (tens * 10) as u32,
                    pair: false, struck: 0,
                }),
                n,
                &[n + 10, n + 1, n + 11],
                format!(
                    "{n}. The {tens} in '{n}' does not mean {tens} — it means {}, \
                     because of where it is sitting. That is the whole idea of place \
                     value, and it is why we can write any number at all with ten \
                     symbols.",
                    tens * 10
                ),
            ));
        } else if i == 4 {
            let add = s.between(2, 9);
            // A FILL round (2026-12-31): the sum is the bright `?` gap already
            // drawn on the line, so the child drops the tile that belongs there
            // rather than picking a button -- the same gesture `number_track` and
            // `multiples` use. The two other tiles are the next stones up the
            // line (the answer plus one or two), the slip of counting the start
            // stone or over-hopping, and both sit on ticks the figure really
            // draws. Level 3 had only `negatives` with anything to touch; this
            // gives it a second.
            rounds.push(Round::fill(
                s,
                format!("What is {n} + {add}?"),
                Visual::Line {
                    from: (n - 2) as f64,
                    to: (n + add + 2) as f64,
                    step: 1.0,
                    marks: vec![
                        Mark { at: n as f64, label: n.to_string(), tone: Tone::Subject },
                        Mark { at: (n + add) as f64, label: "?".into(), tone: Tone::Key },
                    ],
                },
                &[n + add, n + add + 1, n + add + 2],
                format!(
                    "{}. Only the ones changed: {ones} + {add} = {}. {}",
                    n + add,
                    ones + add,
                    if ones + add >= 10 {
                        format!(
                            "That spilled past ten, so one new bundle of ten is made and \
                             {} ones are left — that is what 'carrying' is.",
                            (ones + add) % 10
                        )
                    } else {
                        "The tens were not touched at all, which is why adding a small \
                         number to a big one is easy."
                            .to_string()
                    }
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("In the number {n}, how many tens are there?"),
                Some(Visual::Dots {
                    rows: tens as u32,
                    cols: 10,
                    lit: (tens * 10) as u32,
                    pair: false, struck: 0,
                }),
                tens,
                &[tens + 1, tens + 2, tens * 10 + 1],
                format!(
                    "{tens} tens, and {ones} left over. {n} is {} + {ones}. Each row in \
                     the picture is one full bundle of ten.",
                    tens * 10
                ),
            ));
        }
    }
    Lesson {
        slug: "tens-and-ones".into(),
        title: "Bundles of ten".into(),
        hook: "Why 47 means forty-seven and not four-seven.".into(),
        idea: vec![
            "We only have ten number symbols: 0 to 9. So how do we write forty-seven? By \
             letting the POSITION of a digit mean something."
                .into(),
            "47 means four bundles of ten, and seven loose ones. The 4 is worth forty \
             because of where it sits. Move it and it means something else entirely."
                .into(),
            "Once you see numbers as bundles and loose ones, adding gets easy: deal with \
             the loose ones, and if you end up with ten of them, tie them into a new \
             bundle. That tying-up is the thing called carrying."
                .into(),
        ],
        rounds,
        takeaway: "A digit's value comes from where it stands. Ten loose ones become one \
                   bundle."
            .into(),
    }
}

/// Subtraction that needs borrowing -- the thing children find hardest in
/// column take-away, and the exact inverse of the carrying that `tens_and_ones`
/// teaches. There, ten loose ones are TIED into a new bundle; here one bundle is
/// BROKEN OPEN into ten loose ones, so there are enough to take from. It is the
/// same bundling idea run backwards, and once a child sees that "borrowing" is
/// just untying a bundle, the trick stops being a rule and becomes a thing they
/// can watch happen.
///
/// The figure is the starting number drawn in base ten: full rows of ten are the
/// bundles, and the part-filled last row is the loose ones. A reader can read
/// the prompt (this is level 3, not level 1), so the picture is there to make
/// the unbundling visible rather than to carry the whole question. The two
/// distractors are the two mistakes children actually make: taking the smaller
/// digit from the larger in the ones column regardless of which is on top, and
/// unbundling the ten but forgetting to drop the tens by one.
fn borrowing(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct (tens, ones) pairs dealt from one shuffle, so every round starts
    // from a different number -- which makes every prompt, every figure and
    // every answer distinct. The ones digit is small (1..=4) so a take-away of
    // more than it always forces a borrow, which is the whole lesson. See
    // `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (2..=5).flat_map(|t| (1..=4).map(move |o| (t, o))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (t, o) = cases[deal[i]];
        let n = 10 * t + o;
        // Take away more than the loose ones, so a bundle has to be broken.
        // Bounded at nine, so it stays a single-digit take-away and the borrow
        // is of exactly one ten.
        let k = o + s.between(1, 9 - o);
        let r = n - k;
        rounds.push(Round::numeric(
            s,
            format!("What is {n} take away {k}?"),
            // `t + 1` rows of ten: `t` full rows are the bundles, and the last
            // row holds the `o` loose ones with room beside them. `lit = n`, so
            // the picture is exactly `t` tens and `o` ones.
            Some(Visual::Dots {
                rows: (t + 1) as u32,
                cols: 10,
                lit: n as u32,
                pair: false,
                struck: 0,
            }),
            r,
            // `10*t + (k - o)` -- took the smaller ones digit from the larger
            // without borrowing (the classic column-subtraction bug). `r + 10`
            // -- broke the bundle open but forgot to drop the tens by one.
            &[10 * t + (k - o), r + 10],
            format!(
                "{r}. You cannot take {k} from only {o} loose ones, so break one of the {t} \
                 tens open into ten ones: now there are {} tens and {} ones. Take {k} from \
                 {} to leave {}, and {} tens is {}, so {r}. Borrowing is nothing more than \
                 untying one bundle \u{2014} {n} is still {n}, only rearranged so there is \
                 enough to take from.",
                t - 1,
                10 + o,
                10 + o,
                10 + o - k,
                t - 1,
                10 * (t - 1)
            ),
        ));
    }
    Lesson {
        slug: "borrowing".into(),
        title: "Breaking a ten open".into(),
        hook: "When there are not enough ones, untie a bundle. That is all borrowing is.".into(),
        idea: vec![
            "The starting number is drawn in tens: each full row of ten is a bundle, and the \
             loose ones sit in the last row. To take some away, you take them from the loose \
             ones \u{2014} but what if there are not enough?"
                .into(),
            "Then you break one bundle open. A ten untied becomes ten loose ones, so a number \
             like forty-two can be seen as three tens and twelve ones instead of four tens and \
             two \u{2014} the very same amount, just rearranged. Now there are plenty of ones \
             to take from."
                .into(),
            "This is exactly carrying run backwards. Carrying ties ten loose ones INTO a bundle; \
             borrowing breaks a bundle back into ten loose ones. Same idea, opposite direction \
             \u{2014} and seeing them as one thing is what turns both tricks into something you \
             can picture instead of a rule you hope you remembered."
                .into(),
        ],
        rounds,
        takeaway: "Not enough ones? Break a ten into ten ones \u{2014} one fewer ten, ten more \
                   ones, the same number. Borrowing is carrying undone."
            .into(),
    }
}

/// Addition that needs carrying -- the exact inverse of `borrowing`, and the
/// other half of what `tens_and_ones` sets up. When the loose ones add up to ten
/// or more, ten of them are TIED into a new bundle, which moves up to the tens
/// column and leaves the leftover ones behind. Borrowing breaks a bundle open;
/// carrying ties one shut. They are one idea run in opposite directions, and a
/// child who sees that stops meeting "carry the one" as a rule to memorise and
/// starts watching a bundle get made.
///
/// The figure is the starting number drawn in base ten: full rows of ten are the
/// bundles, the part-filled last row is the loose ones. A reader can read the
/// prompt (this is level 3, not level 1), so the picture is there to make the
/// new bundle visible rather than to carry the whole question. The ones digit is
/// large (5..=8) and the amount added always pushes the loose ones past ten, so
/// a carry is forced every round -- that is the whole lesson.
fn carrying(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct (tens, ones) pairs dealt from one shuffle, so every round starts
    // from a different number -- which makes every prompt, every figure and
    // every answer distinct. The ones digit is big (5..=8) so a single-digit
    // add easily tips it past ten and forces a carry. See `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (2..=5).flat_map(|t| (5..=8).map(move |o| (t, o))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (t, o) = cases[deal[i]];
        let n = 10 * t + o;
        // Add enough loose ones to overflow ten, but keep it a single-digit
        // add, so exactly one new ten is tied. `10 - o` is the least that tips
        // past ten; up to nine is as big as a single digit goes.
        let k = s.between(10 - o, 9);
        let r = n + k;
        let extra = o + k - 10;
        rounds.push(Round::numeric(
            s,
            format!("What is {n} add {k}?"),
            // `t + 1` rows of ten: `t` full rows are the bundles, and the last
            // row holds the `o` loose ones with room beside them. `lit = n`, so
            // the picture is exactly `t` tens and `o` ones, before the carry.
            Some(Visual::Dots {
                rows: (t + 1) as u32,
                cols: 10,
                lit: n as u32,
                pair: false,
                struck: 0,
            }),
            r,
            // `r - 10` -- added the ones right but forgot to carry the new ten
            // up (the classic carrying slip). `r + 10` -- carried, but also left
            // a whole ten behind in the ones. Both are off by exactly one
            // bundle, the thing the lesson is about.
            &[r - 10, r + 10],
            format!(
                "{r}. {o} loose ones and {k} more makes {}, which is too many to be loose \
                 \u{2014} so tie ten of them into a new bundle and keep {extra} left over. \
                 That new ten joins the {t} already there: {} tens and {extra} ones is {r}. \
                 Carrying is nothing more than tying a bundle \u{2014} the exact opposite of \
                 breaking one open to borrow.",
                o + k,
                t + 1
            ),
        ));
    }
    Lesson {
        slug: "carrying".into(),
        title: "Tying a new ten".into(),
        hook: "When the ones spill past ten, tie ten of them into a bundle. That is carrying."
            .into(),
        idea: vec![
            "The starting number is drawn in tens: each full row of ten is a bundle, and the \
             loose ones sit in the last row. To add some more, you drop them in with the loose \
             ones \u{2014} but what if that makes ten or more?"
                .into(),
            "Then you tie a new bundle. Ten loose ones become one ten, which moves up to join \
             the other tens, and only the leftover ones stay loose. A sum like twenty-seven and \
             five is seen as three whole tens and two ones, the very same amount, just \
             rearranged so nothing loose is left sitting at ten or more."
                .into(),
            "This is exactly borrowing run forwards. Borrowing breaks one bundle back into ten \
             loose ones; carrying ties ten loose ones INTO a bundle. Same idea, opposite \
             direction \u{2014} and seeing them as one thing is what turns both tricks into \
             something you can picture instead of a rule you hope you remembered."
                .into(),
        ],
        rounds,
        takeaway: "Ten or more loose ones? Tie ten into a new ten and carry it up \u{2014} one \
                   more ten, ten fewer ones, the same number. Carrying is borrowing undone."
            .into(),
    }
}

/// WHY the last digit alone decides odd or even. The level-2 `odd_and_even`
/// lesson defines odd and even by pairing and calls the last-digit rule "just a
/// shortcut"; this is the shortcut earned, and it is a place-value idea, which is
/// why it sits at level 3 beside `tens_and_ones`. Every full ten splits cleanly
/// into two fives, so no bundle of ten can ever leave a dot without a partner --
/// only the loose ones can. So you never have to look past the last digit: the
/// tens have already paired themselves up and cannot change the answer.
fn last_digit(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct (tens, ones) pairs dealt from one shuffle, so every round asks a
    // different number -- which makes every prompt, figure and answer distinct.
    // The ones digit ranges over both parities, so the lesson shows the last
    // digit swinging the answer while the tens never do. See `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (2..=5).flat_map(|t| (1..=8).map(move |o| (t, o))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (t, o) = cases[deal[i]];
        let n = 10 * t + o;
        let even = o % 2 == 0;
        rounds.push(Round::worded(
            s,
            format!("Is {n} odd or even?"),
            // `t + 1` rows of ten: `t` full rows are the bundles that always
            // pair up, and the last row holds the `o` loose ones that actually
            // decide it. `lit = n`, so the picture is exactly `t` tens and `o`
            // ones -- the same base-ten layout `tens_and_ones` draws.
            Some(Visual::Dots {
                rows: (t + 1) as u32,
                cols: 10,
                lit: n as u32,
                pair: false,
                struck: 0,
            }),
            if even { "even" } else { "odd" },
            if even { &["odd"] } else { &["even"] },
            format!(
                "{}. Each of the {t} full tens splits into two fives, so no bundle of ten \
                 ever leaves a dot without a partner \u{2014} only the {o} loose ones can. {o} \
                 is {}, so {n} is too. That is why you never look past the last digit: the \
                 tens have already paired themselves up.",
                if even { "Even" } else { "Odd" },
                if even { "even" } else { "odd" }
            ),
        ));
    }
    Lesson {
        slug: "last-digit".into(),
        title: "Only the last digit".into(),
        hook: "To tell odd from even you ignore every digit but the last. Here is why that \
               is allowed."
            .into(),
        idea: vec![
            "Pairing up dots tells you odd or even: everybody has a partner, it is even; one \
             is left over, it is odd. But you were also told a shortcut \u{2014} just look at \
             the last digit \u{2014} and this is where that shortcut comes from."
                .into(),
            "A number drawn in tens is full rows of ten with the loose ones in the last row. \
             Every full ten splits straight down the middle into two fives, so a bundle of ten \
             can never be the odd one out: both halves match. The only dots that can be left \
             without a partner are the loose ones."
                .into(),
            "So however many tens a number has \u{2014} ten, forty, nine hundred \u{2014} they \
             pair themselves up and cannot change the answer. Only the ones digit can, which is \
             exactly why 34 and 4 and 1,234 are all even, and 35 and 5 and 1,235 are all odd. \
             The shortcut is not a trick; it is place value doing the work."
                .into(),
        ],
        rounds,
        takeaway: "Every ten pairs up by itself, so only the last digit can leave one over \
                   \u{2014} that is why you ignore all the other digits."
            .into(),
    }
}


/// Sharing a pile out fairly, which is what division is before it is an
/// operation with a symbol.
///
/// Drawn as rows: one row per person. The answer is the length of a row, so a
/// child who cannot divide can count along one row and be right.
fn sharing(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let things = ["sweets", "stickers", "grapes", "marbles", "cards", "biscuits"];
    // Dealt from a shuffled pool rather than drawn per round, so no two rounds
    // share it out the same way. The pairs are unequal on purpose: the last
    // round shares the SAME pile a second way, by swapping the two, and that
    // swap is only a different question when they differ.
    let cases: Vec<(i64, i64)> = (2..=5)
        .flat_map(|p| (2..=6).map(move |e| (p, e)))
        .filter(|(p, e)| p != e)
        .collect();
    let mut deal = s.order(cases.len());
    // The opening round is a COUNTING one: before a child is asked how many
    // each child GETS, they touch the whole pile out, because sharing always
    // starts from a pile you have counted -- you cannot give out fairly what
    // you have not counted. The smallest pile is pulled to the front so that
    // first count is the gentlest on offer; the other five keep their dealt
    // order, so every later figure and answer stays distinct and the backwards
    // round at 4 and the re-split at 5 are untouched. Level 2 was the thinnest
    // for things to touch, and `sharing` had nothing before this.
    let smallest = (0..6)
        .min_by_key(|&k| {
            let (p, e) = cases[deal[k]];
            p * e
        })
        .unwrap();
    deal.swap(0, smallest);
    for i in 0..6 {
        let (people, each) = cases[deal[i]];
        let total = people * each;
        let thing = things[i % things.len()];
        if i == 0 {
            rounds.push(Round::count(
                format!("Touch every one. {people} children are going to share these {thing}."),
                Visual::Dots {
                    rows: people as u32,
                    cols: each as u32,
                    lit: total as u32,
                    pair: false, struck: 0,
                },
                format!(
                    "{total}. You counted the whole pile before sharing a single one, which is \
                     where sharing always begins: you cannot give out fairly what you have not \
                     counted. The dots are drawn in {people} rows because there are {people} \
                     children, and in the rounds to come you will see that every row ends up the \
                     same length -- and that length is what each child gets."
                ),
            ));
        } else if i == 4 {
            // Backwards. Division and multiplication are one picture read two
            // ways, and the way to show that is to ask the same picture twice.
            rounds.push(Round::numeric(
                s,
                format!("{people} children each got {each} {thing}. How many were there to share?"),
                Some(Visual::Dots {
                    rows: people as u32,
                    cols: each as u32,
                    lit: total as u32,
                    pair: false, struck: 0,
                }),
                total,
                &[people + each, total - each, each],
                format!(
                    "{total}. Sharing and timesing are the same picture read two ways: \
                     {total} shared between {people} is {each} each, and {people} lots of \
                     {each} is {total}. If you know one you already know the other."
                ),
            ));
        } else if i == 5 {
            // The same total, split a different way -- so "shared out" is seen
            // to depend on how many are sharing, not just on the pile.
            //
            // Swapping the two is what keeps the second share exact, and it
            // is why the pool excludes equal pairs: with p == e there is no
            // second whole-number way to split the pile, and the figure would
            // be a grid asked to hold more dots than it has cells.
            let other = each;
            let answer = people;
            rounds.push(Round::numeric(
                s,
                format!(
                    "{total} {thing} between {people} children is {each} each. \
                     Now share the same {total} between {other} children."
                ),
                Some(Visual::Dots {
                    rows: other as u32,
                    cols: answer as u32,
                    lit: total as u32,
                    pair: false, struck: 0,
                }),
                answer,
                &[each, total - other, answer + 1],
                format!(
                    "{answer} each. Same pile, more hands, smaller share — and the rows in \
                     the picture got shorter to prove it. The pile did not change; the \
                     number of rows did."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("{total} {thing} shared fairly between {people} children. How many each?"),
                Some(Visual::Dots {
                    rows: people as u32,
                    cols: each as u32,
                    lit: total as u32,
                    pair: false, struck: 0,
                }),
                each,
                &[people, total - people, each + 1],
                format!(
                    "{each} each. There is one row for each child, so count along a single \
                     row: {each}. Fair means every row is the same length — that is the \
                     whole of it."
                ),
            ));
        }
    }
    Lesson {
        slug: "sharing".into(),
        title: "Share it out".into(),
        hook: "One row each. The answer is how long a row is.".into(),
        idea: vec![
            "Sharing fairly means everybody ends up with the same. Give out one at a \
             time, round and round, until the pile is gone — then look at what one \
             person has."
                .into(),
            "Draw it as rows: one row per person. Now you do not have to remember \
             anything. The answer is sitting there as the length of a row."
                .into(),
            "And here is the useful bit: sharing is timesing backwards. If 12 between 3 \
             is 4, then 3 lots of 4 is 12. Every sharing fact you learn comes with a \
             times fact free, and the other way round."
                .into(),
        ],
        rounds,
        takeaway: "One row per person. How long is a row? That is the answer — and it is \
                   a times table fact wearing a different hat."
            .into(),
    }
}

/// Money: counting a handful of coins, and working out change.
///
/// Money is the first place a child meets numbers that are not all worth the
/// same. Three dots are three. Three coins could be 3p or 150p. So the figure
/// here draws each coin as a LENGTH, which is the honest picture: a 20p is
/// twice as long as a 10p because it is worth twice as much.
///
/// The change rounds deliberately teach counting UP rather than taking away.
/// That is what a shopkeeper does, it is easier, and it is the same idea as the
/// number bonds lesson: get to the next ten first.
fn money(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    const COINS: [i64; 6] = [1, 2, 5, 10, 20, 50];
    let order = s.order(COINS.len());
    for i in 0..6 {
        if i < 3 {
            // A handful of coins. Three of them, so adding is real work but
            // not a chore.
            // One shuffle for the lesson, then a sliding window of three. The
            // position-triples {0,1,2}, {1,2,3} and {2,3,4} differ and the
            // shuffle is a permutation, so the three handfuls cannot coincide
            // -- which reshuffling per round did not guarantee and so did not
            // deliver.
            let mut picked: Vec<i64> =
                (0..3).map(|k| COINS[order[(i + k) % COINS.len()]]).collect();
            picked.sort_unstable_by(|a, b| b.cmp(a));
            let total: i64 = picked.iter().sum();
            let bars: Vec<Bar> = picked
                .iter()
                .map(|&c| Bar { label: format!("{c}p"), value: c as f64, tone: Tone::Subject })
                .collect();
            let said = picked.iter().map(|c| format!("{c}p")).collect::<Vec<_>>().join(", a ");
            rounds.push(Round::numeric(
                s,
                format!("You have a {said}. How much is that altogether?"),
                Some(Visual::Bars { bars }),
                total,
                &[total - picked[2], total + picked[2], 3],
                format!(
                    "{total}p. Start with the biggest and add the rest on: \
                     {} and {} is {}, and {} more is {total}. Three coins, but {total}p — \
                     the number of coins in your hand is not the answer to anything.",
                    picked[0],
                    picked[1],
                    picked[0] + picked[1],
                    picked[2]
                ),
            ));
        } else if i == 3 {
            // Which pile is worth more. The bars answer it by length, so this
            // round is winnable by looking even if the arithmetic is not there
            // yet -- and that is the point of drawing worth as length.
            let few = s.pick(&[20i64, 50]);
            let many = if few == 20 { 5 } else { 10 };
            let count = few / many + 1;
            let bars = vec![
                Bar { label: format!("one {few}p"), value: few as f64, tone: Tone::Subject },
                Bar {
                    label: format!("{count} x {many}p"),
                    value: (count * many) as f64,
                    tone: Tone::Other,
                },
            ];
            rounds.push(Round::worded(
                s,
                format!("Which is worth more: one {few}p coin, or {count} coins of {many}p?"),
                Some(Visual::Bars { bars }),
                format!("the {count} coins of {many}p"),
                &["the one coin", "they are the same", "you cannot tell"],
                format!(
                    "{count} lots of {many}p is {}p, which beats {few}p. Notice the trap: \
                     the bigger PILE won here, but it does not always — one {few}p coin \
                     beats {} coins of 1p, and that is {} coins. How much a coin is worth \
                     has nothing to do with how big the heap is.",
                    count * many,
                    few - 1,
                    few - 1
                ),
            ));
        } else {
            // Change. The awkward one last, because the method is the lesson.
            let have = if i == 4 { 50 } else { 100 };
            let cost = if i == 4 { s.between(1, 4) * 10 } else { s.between(3, 8) * 10 + 5 };
            let change = have - cost;
            // Ticks every 10 either way. A cost of 65 then lands BETWEEN two
            // ticks, which is the useful picture: you can see it is not on a
            // ten, which is exactly why the two-hop method is needed.
            let step = 10;
            let to_next_ten = (10 - cost % 10) % 10;
            let marks = vec![
                Mark { at: cost as f64, label: format!("{cost}p spent"), tone: Tone::Subject },
                Mark { at: have as f64, label: format!("{have}p"), tone: Tone::Other },
            ];
            rounds.push(Round::numeric(
                s,
                format!("You pay with {have}p for something costing {cost}p. What change?"),
                Some(Visual::Line { from: 0.0, to: have as f64, step: step as f64, marks }),
                change,
                &[cost, change + 10, have],
                if to_next_ten == 0 {
                    format!(
                        "{change}p. Do not take away — count UP from {cost} to {have}, the \
                         way the shop does. That is {} hops of ten, so {change}p — count \
                         the ticks between the two marks in the picture.",
                        change / 10
                    )
                } else {
                    format!(
                        "{change}p, and here is the trick. Hop to the next ten first: \
                         {cost} and {to_next_ten} is {}. Then {} more gets you to {have}. \
                         So the change is {to_next_ten} + {} = {change}. Two easy hops \
                         instead of one hard take-away.",
                        cost + to_next_ten,
                        have - cost - to_next_ten,
                        have - cost - to_next_ten
                    )
                },
            ));
        }
    }
    Lesson {
        slug: "money".into(),
        title: "Coins and change".into(),
        hook: "Three coins, three different worths. And change without taking away.".into(),
        idea: vec![
            "Money is the first time numbers stop being fair. Three dots are three. \
             Three coins might be 3p or might be 150p, because each coin carries its own \
             worth written on it."
                .into(),
            "So in the pictures here each coin is drawn as a LENGTH. A 20p is twice as \
             long as a 10p, because it is worth twice as much. The heap tells you \
             nothing; the lengths tell you everything."
                .into(),
            "Change is the other half. Nobody in a shop does 100 take away 65. They count \
             UP: 65, then 5 gets you to 70, then 30 more gets you to 100 — so 35. Get to \
             the next ten, then go in tens. That is the ten bonds doing work again."
                .into(),
        ],
        rounds,
        takeaway: "Each coin carries its own worth, so count worth and not coins. And for \
                   change, count up — never take away."
            .into(),
    }
}

/// Which ten is it nearest? The first piece of estimating, and the reason
/// anybody can check their own arithmetic.
///
/// A child who can say "38 + 41 is about 80" catches the answer 790 without
/// doing a single sum. That is the whole value of this, and it is worth more
/// than another ten minutes of exact practice.
fn nearest_ten(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let los = s.spread(1, 8, 6);
    for i in 0..6 {
        if i == 4 {
            // Exactly halfway. There is no nearer ten, so the answer is a rule
            // somebody agreed rather than a fact anybody found -- and saying so
            // is more honest than pretending 35 is closer to 40.
            let lo = los[i].max(2) * 10;
            let n = lo + 5;
            let marks = vec![
                Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Other },
                Mark { at: n as f64, label: format!("{n}?"), tone: Tone::Subject },
                Mark { at: (lo + 10) as f64, label: (lo + 10).to_string(), tone: Tone::Other },
            ];
            rounds.push(Round::numeric(
                s,
                format!("{n} is exactly halfway. Which ten do we round it to?"),
                Some(Visual::Line {
                    from: (lo - 2) as f64,
                    to: (lo + 12) as f64,
                    step: 1.0,
                    marks,
                }),
                lo + 10,
                &[lo, n, lo + 20],
                format!(
                    "{}. And this one is not a fact \u{2014} it is a rule. {n} really is the \
                     same distance from {lo} as from {}, so nobody could find the answer by \
                     looking. Everyone agreed to go UP so that two people rounding the same \
                     number always get the same thing.",
                    lo + 10,
                    lo + 10
                ),
            ));
        } else if i == 5 {
            // Estimating a sum, which is what rounding was FOR.
            let a = s.between(2, 4) * 10 + s.between(6, 9);
            let b = s.between(3, 5) * 10 + s.between(1, 3);
            let est = ((a + 5) / 10) * 10 + ((b + 5) / 10) * 10;
            let bars = vec![
                Bar { label: a.to_string(), value: a as f64, tone: Tone::Subject },
                Bar { label: b.to_string(), value: b as f64, tone: Tone::Other },
            ];
            rounds.push(Round::numeric(
                s,
                format!("Roughly how much is {a} + {b}? Round each one first."),
                Some(Visual::Bars { bars }),
                est,
                &[est + 10, est - 10, est * 10],
                format!(
                    "About {est}. {a} is nearly {}, {b} is nearly {} \u{2014} so the answer is \
                     near {est}. The real answer is {}, which is close. This is how you \
                     catch a silly mistake: if your sum says {}, you know something went \
                     wrong without having to find out what.",
                    ((a + 5) / 10) * 10,
                    ((b + 5) / 10) * 10,
                    a + b,
                    est * 10
                ),
            ));
        } else {
            let lo = los[i] * 10;
            let off = s.pick(&[1i64, 2, 3, 4, 6, 7, 8, 9]);
            let n = lo + off;
            let near = if off < 5 { lo } else { lo + 10 };
            let marks = vec![
                Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Other },
                Mark { at: n as f64, label: format!("{n}"), tone: Tone::Subject },
                Mark { at: (lo + 10) as f64, label: (lo + 10).to_string(), tone: Tone::Other },
            ];
            // A PLACING round since 2026-12-29. Both tens are drawn; the child
            // decides which {n} is nearer and puts a finger ON it, rather than
            // picking one of four buttons where two of the four were never tens
            // at all. The judgement -- which of the two is closer -- is the
            // whole lesson, and placing makes the child make it on the line
            // instead of by elimination. The target is one of the two labelled
            // ten-ticks, so `Round::place`'s guarantee that it sits on a drawn
            // mark holds by construction.
            rounds.push(Round::place(
                format!("Touch the ten that {n} is nearest."),
                Visual::Line {
                    from: (lo - 2) as f64,
                    to: (lo + 12) as f64,
                    step: 1.0,
                    marks,
                },
                near as f64,
                format!(
                    "{near}. Count the hops in the picture: {n} is {} away from {lo} and {} \
                     away from {}. You never have to remember a rule for this \u{2014} the \
                     line shows you, and the last digit tells you: under 5 go down, 5 or \
                     more go up.",
                    off,
                    10 - off,
                    lo + 10
                ),
            ));
        }
    }
    Lesson {
        slug: "nearest-ten".into(),
        title: "Near enough".into(),
        hook: "Guess well on purpose, and you can check every sum you ever do.".into(),
        idea: vec![
            "Every number sits between two tens. 47 is between 40 and 50. Rounding just \
             means saying which of the two it is closer to."
                .into(),
            "The last digit decides it, every time. Under 5 and it is nearer the ten \
             below; 5 or more and it is nearer the ten above. You can also just look at \
             the line and count the hops, which is where the rule came from."
                .into(),
            "Now the reason this matters. If you can say \"38 + 41 is about 80\" before \
             you start, then an answer of 790 is obviously wrong and you have caught \
             yourself without checking anything. Estimating is not sloppy maths. It is \
             how careful people stay careful."
                .into(),
        ],
        rounds,
        takeaway: "Round first, and you know roughly what the answer should be. Then a \
                   wrong answer cannot hide."
            .into(),
    }
}

/// Numbers below zero, met the only way they make sense to a child: as places
/// on a line you can walk along.
///
/// Note that the prompts say "degrees" and "floors" in words and never use a
/// degree sign. The page reads these aloud, and a symbol a voice cannot say is
/// a symbol a five-year-old cannot hear.
fn below_zero(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let starts = s.spread(1, 4, 6);
    for i in 0..6 {
        match i {
            // Falling past zero. The classic.
            0 | 1 => {
                let start = starts[i];
                let fall = start + s.between(1, 5);
                let end = start - fall;
                // A PLACING round since 2026-12-29. Falling past zero is a WALK
                // along the line, so the child now walks it with a finger and
                // stops where the morning temperature is -- zero a quiet
                // landmark in the middle, the morning mark left blank because
                // finding it is the exercise. `Round::place` guarantees the end
                // sits on a drawn tick (a whole number inside the window, step
                // one).
                let marks = vec![
                    Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
                    Mark { at: start as f64, label: format!("{start} now"), tone: Tone::Other },
                ];
                rounds.push(Round::place(
                    format!(
                        "It is {start} degrees. Overnight it falls {fall} degrees. \
                         Put your finger on the morning temperature."
                    ),
                    Visual::Line {
                        from: (end - 2) as f64,
                        to: (start + 2) as f64,
                        step: 1.0,
                        marks,
                    },
                    end as f64,
                    format!(
                        "{end} degrees. Walk LEFT along the line {fall} steps from {start}. \
                         You pass zero after {start} of them, and keep going for {} more \u{2014} \
                         so you end up {} below zero. Zero is not the end of the line; it is \
                         just a place on it.",
                        fall - start,
                        fall - start
                    ),
                ));
            }
            // Which is colder. The trap that -5 "looks bigger".
            2 => {
                let a = -s.between(2, 8);
                let b = s.apart(-9, -1, &[a]);
                let colder = a.min(b);
                let marks = vec![
                    Mark { at: a as f64, label: a.to_string(), tone: Tone::Subject },
                    Mark { at: b as f64, label: b.to_string(), tone: Tone::Other },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!("Which is colder: {a} degrees or {b} degrees?"),
                    Some(Visual::Line { from: -11.0, to: 2.0, step: 1.0, marks }),
                    colder,
                    &[a.max(b), 0, -colder],
                    format!(
                        "{colder} degrees is colder, because it is further LEFT on the line. \
                         This is the one that catches everybody: {colder} has the BIGGER \
                         digit, so it sounds like the bigger number — but below zero the \
                         digit grows as the number shrinks, because it is counting how far \
                         left you have gone."
                    ),
                ));
            }
            // Climbing back up through zero.
            3 => {
                let start = -s.between(2, 6);
                let rise = -start + s.between(1, 4);
                let end = start + rise;
                // A PLACING round since 2026-12-29: rising is the same walk
                // turned around, so the child walks RIGHT from the morning
                // temperature and stops where lunchtime is. Zero stays a quiet
                // landmark so the crossing is visible; the answer is left blank.
                let marks = vec![
                    Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
                    Mark { at: start as f64, label: format!("{start} now"), tone: Tone::Other },
                ];
                rounds.push(Round::place(
                    format!(
                        "It is {start} degrees. By lunchtime it has risen {rise} degrees. \
                         Put your finger on how warm it is."
                    ),
                    Visual::Line {
                        from: (start - 2) as f64,
                        to: (end + 2) as f64,
                        step: 1.0,
                        marks,
                    },
                    end as f64,
                    format!(
                        "{end} degrees. Going up means walking RIGHT. From {start} it takes \
                         {} steps just to reach zero, and there are {end} left over after \
                         that. Rising is the same walk as falling, turned around.",
                        -start
                    ),
                ));
            }
            // A lift, because a building makes the line vertical and obvious.
            4 => {
                let start = s.between(1, 3);
                let down = start + s.between(1, 3);
                let end = start - down;
                // A PLACING round since 2026-12-29: a lift is the most literal
                // number line there is, so the child moves a finger down to the
                // floor it stops on. Ground is the zero in the middle, the floor
                // it started on is marked, and where it ends is left blank.
                let marks = vec![
                    Mark { at: start as f64, label: format!("floor {start}"), tone: Tone::Other },
                    Mark { at: 0.0, label: "ground".into(), tone: Tone::Quiet },
                ];
                rounds.push(Round::place(
                    format!(
                        "A lift is on floor {start} and goes down {down} floors. \
                         Put your finger on where it stops."
                    ),
                    Visual::Line {
                        from: (end - 1) as f64,
                        to: (start + 1) as f64,
                        step: 1.0,
                        marks,
                    },
                    end as f64,
                    format!(
                        "Floor {end} \u{2014} {} floors down in the car park. A lift is the \
                         clearest negative number there is, because the button is really \
                         there and you can really press it. Ground is zero, and it is in the \
                         middle, not at the bottom.",
                        -end
                    ),
                ));
            }
            // How far apart. The one that needs counting THROUGH zero, which is
            // where the whole idea either lands or does not.
            _ => {
                let lo = -s.between(1, 5);
                let hi = s.between(1, 5);
                let gap = hi - lo;
                let marks = vec![
                    Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Subject },
                    Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
                    Mark { at: hi as f64, label: hi.to_string(), tone: Tone::Other },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!("How many steps from {lo} up to {hi}?"),
                    Some(Visual::Line {
                        from: (lo - 2) as f64,
                        to: (hi + 2) as f64,
                        step: 1.0,
                        marks,
                    }),
                    gap,
                    &[hi + lo, gap - 1, -lo],
                    format!(
                        "{gap} steps. Do it in two halves and it is easy: {} steps to get up \
                         to zero, then {hi} more. {} + {hi} = {gap}. Counting across zero in \
                         one go is hard; counting TO zero and then on from it is not.",
                        -lo,
                        -lo
                    ),
                ));
            }
        }
    }
    Lesson {
        slug: "below-zero".into(),
        title: "Below zero".into(),
        hook: "Zero is not the end of the line. There is more line on the other side.".into(),
        idea: vec![
            "Counting usually starts at zero and goes up. But a thermometer keeps going \
             down past zero on a cold night, and a lift keeps going down past the ground \
             into the car park. Those places need numbers too."
                .into(),
            "So the number line carries on to the left: 3, 2, 1, 0, and then minus 1, \
             minus 2, minus 3. Left is colder, lower, less. Right is warmer, higher, \
             more. That never changes, and it is the only thing you have to hold on to."
                .into(),
            "The one that catches people: minus 5 is SMALLER than minus 2, even though 5 \
             is bigger than 2. Look at the line — minus 5 is further left, so it is \
             colder. The digit gets bigger as the number gets smaller, and that feels \
             wrong until you stop reading the digit and start looking at the place."
                .into(),
        ],
        rounds,
        takeaway: "Left is less, right is more, zero is just a place in the middle. To \
                   cross it, count to zero first and then carry on."
            .into(),
    }
}


// ===========================================================================
// LEVEL 1 — four to six years old, and cannot read a word of this.
// ===========================================================================
//
// Everything above this line assumes a reader. The level-1 lessons do not, and
// the difference is not a matter of easier numbers:
//
//   * The prompt is three or four words, so the voice can say the whole thing
//     before a four-year-old's attention has moved on. "How many?" is the
//     entire question; the figure is the rest of it.
//   * The answer is always countable in the picture. Not derivable -- COUNTABLE,
//     by putting a finger on each dot in turn, which is how a child of four
//     does arithmetic and how they will keep doing it for a year.
//   * Three choices, never four, and they are always numbers. A worded choice
//     at this level is a reading test wearing a maths hat.
//   * Five rounds, not six. Attention runs out first and a lesson that ends
//     while somebody is still enjoying it is the one they come back to.
//
// The `why` on each round is written for the PARENT, not the child -- it is
// what to say next, out loud, while pointing. That is the only part of these
// lessons a four-year-old will not get from the page itself, and it is
// probably the part that does the teaching.

/// How many pairs -- counting a pile in twos, which is the other way to read a
/// group and the first taste of division. `partners` asks the same two-row
/// picture how many are left ALONE, a question about odd and even; this asks how
/// many PAIRS there are, a question about grouping. A child who can count 2, 4,
/// 6, 8 up has not yet met the reverse question -- how many twos is eight? -- and
/// that reverse is where sharing and the times tables are both heading.
///
/// The figure stacks the dots two to a column, so a pair is a column and the
/// answer is how many columns there are: countable by running a finger along
/// the top row. Only even piles, so every dot has a partner and no column is
/// half-empty. The tempting wrong answer is the whole count -- all the dots
/// rather than the stacks -- which is the exact confusion the lesson is for, so
/// it is always on offer.
fn how_many_pairs(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct pair-counts 2..=6 in a shuffled order, so every round shows a
    // different number of columns and asks for a different answer -- no two
    // rounds the same, and every figure different because the width is the
    // answer. Two is the fewest pairs worth grouping; six keeps the pile under
    // a dozen dots.
    for &k in s.order(5).iter() {
        let pairs = k as i64 + 2; // 2..=6
        let n = 2 * pairs;
        rounds.push(Round::numeric(
            s,
            "How many pairs?",
            // Two rows, filled column by column, so each column is one pair and
            // counting the columns is counting the pairs.
            Some(Visual::Dots { rows: 2, cols: pairs as u32, lit: n as u32, pair: true, struck: 0 }),
            pairs,
            // The whole count (`n`) is the "counted every dot, not the stacks"
            // slip; one column too many is the other.
            &[n, pairs + 1],
            format!(
                "{pairs}. Count the STACKS, not the dots \u{2014} run a finger along the top \
                 and there are {pairs} columns, each one a pair. So {pairs} twos make {n}, and \
                 that is the same as counting 2, 4, 6 up to {n}, only read backwards: not \
                 'what do the twos add to' but 'how many twos is {n}'. That backwards question \
                 is what sharing and the two times table both grow out of."
            ),
        ));
    }
    Lesson {
        slug: "how-many-pairs".into(),
        title: "How many pairs?".into(),
        hook: "Stack them in twos and count the stacks, not the dots.".into(),
        idea: vec![
            "The dots stand in twos, one above the other. Count the columns, not the dots: \
             each column is one pair."
                .into(),
            "This is counting in twos read backwards. Going up is easy \u{2014} 2, 4, 6, 8 \u{2014} \
             but the useful question is the other one: how many twos is eight? Four, because \
             there are four stacks. A child who can only count the twos UP has only half of it."
                .into(),
            "And this is where division starts, long before the sign. 'How many twos in \
             eight' is eight shared into twos, and it is also what the two times table \
             answers from the other end. Grouping a pile into equal stacks and counting the \
             stacks is one idea standing behind all three."
                .into(),
        ],
        rounds,
        takeaway: "A pile counted in twos is a row of stacks. How many stacks is how many \
                   pairs \u{2014} and that is counting in twos, asked backwards."
            .into(),
    }
}

/// How many. The first question in mathematics, and the one everything else
/// is built on.
fn how_many(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let ns = s.spread(1, 10, 5);
    // **The first round is counted, not chosen.** This lesson's own
    // explanation has always said "touch each one as you say the number", and
    // until 2026-12-27 the page gave no way to do it -- the round asked for the
    // answer with four buttons, which can be got right by recognising six
    // without ever counting anything. So the opening round hands over the
    // dots: touch them, they fill, the count says itself. Recognition is then
    // what the remaining rounds check, which is the right order -- do it
    // first, name it second.
    {
        let n = ns[0].max(3);
        rounds.push(Round::count(
            "Touch every dot.",
            Visual::Dots { rows: 1, cols: n as u32, lit: 0, pair: false, struck: 0 },
            format!(
                "{n}. Every dot got touched once, and the last number you said \u{2014} {n} \u{2014} \
                 is how many there are. That last bit is the whole idea and it is not obvious: \
                 the numbers are not labels stuck on the dots, they are a running total, so the \
                 one you finish on counts the lot. A child who can say 'one two three four five' \
                 perfectly and still cannot answer 'how many' has the song but not the counting, \
                 and touching each dot once is what turns the one into the other."
            ),
        ));
    }
    for &n in ns.iter() {
        rounds.push(Round::numeric(
            s,
            "How many?",
            // One row, so counting is a single sweep left to right. A grid
            // would ask a four-year-old to keep track of where they were,
            // which is a different and much harder skill.
            Some(Visual::Dots { rows: 1, cols: n as u32, lit: n as u32, pair: false, struck: 0 }),
            n,
            &[n + 1, (n - 1).max(1)],
            format!(
                "{n}. Touch each one as you say the number \u{2014} one, two, three \u{2014} and \
                 stop on the last. Touching matters: saying the numbers in order is a \
                 song until each one is attached to a thing, and then it is counting."
            ),
        ));
    }
    Lesson {
        slug: "how-many".into(),
        title: "How many?".into(),
        hook: "Count them. Touch each one as you say it.".into(),
        idea: vec![
            "The question reads itself aloud when you open the lesson. Count the dots out \
             loud together, touching each one, and tap the speaker to hear it again."
                .into(),
            "The last number you say is the answer. That sounds obvious and it is the \
             whole of counting \u{2014} a child who recites \"one two three four five\" \
             perfectly may still not know that five was the answer."
                .into(),
        ],
        rounds,
        takeaway: "The last number you say when you touch the last thing is how many there \
                   are."
            .into(),
    }
}

/// Counting a big group by organising it -- the counting strategy itself, which
/// `how_many` could not teach because it deliberately keeps to a single row.
///
/// `how_many` says in its own comments that a grid "would ask a four-year-old to
/// keep track of where they were, which is a different and much harder skill",
/// and leaves it there. This is that harder skill, taught as the thing grown-ups
/// actually do: when there are too many to count in one line, lay them in equal
/// rows and do one row at a time, a finger holding your place at the start of
/// each. It is the bridge from counting a handful to counting a lot, and the
/// first step towards an array, where equal rows quietly become multiplication.
///
/// Every round is a COUNTING round -- the dots are the buttons, there is no
/// wrong tap, and the round finishes by having been counted -- which is the
/// shape the four-year-old actually likes (he "had to touch the screen"). So it
/// is level 1 honestly: nothing to read, the answer is in the hand, and no round
/// can trap anybody. The figures are fixed rather than dealt, because the
/// teaching is the arrangement itself -- a line, then two rows, then three --
/// and each one is a distinct shape, so no two rounds share a figure.
fn count_the_lot(_s: &mut Seed) -> Lesson {
    // A line first, then rows that keep coming. Every total is distinct and so
    // is every arrangement, so the level-1 rule that no two rounds share a
    // figure holds by construction, and the escalation -- 6, 8, 10, 9, 12 -- is
    // the lesson: the method does not change as the pile grows.
    let frame = |rows: u32, cols: u32| Visual::Dots {
        rows,
        cols,
        lit: 0,
        pair: false,
        struck: 0,
    };
    let rounds = vec![
        Round::count(
            "Touch every dot.",
            frame(1, 6),
            "Six. One straight line, so your finger just runs along it left to right, one \
             touch per dot. A line is the easy case -- there is nothing to lose your place in \
             -- and it is where counting lives until there are simply too many to fit in one \
             row.",
        ),
        Round::count(
            "Touch every dot.",
            frame(2, 4),
            "Eight. Too many for one tidy line, so they sit in two rows of four. Do the whole \
             top row, then drop to the next -- a finger at the start of each row stops you \
             counting one twice or skipping one. That is the whole trick for a lot: break it \
             into rows and take one row at a time.",
        ),
        Round::count(
            "Touch every dot.",
            frame(2, 5),
            "Ten. Two rows of five -- the very ten-frame from subitising. The top row is a \
             full five the moment you see it, so you need only count on the five below: six, \
             seven, eight, nine, ten. Ten is the number the whole counting system is built \
             on, and this is its picture.",
        ),
        Round::count(
            "Touch every dot.",
            frame(3, 3),
            "Nine. Three rows of three now, and the rows can keep on coming -- top, middle, \
             bottom, a finger holding your place at the start of each. The method does not \
             change however many rows there are, which is exactly why organising a count into \
             rows is worth the bother.",
        ),
        Round::count(
            "Touch every dot.",
            frame(3, 4),
            "Twelve. Three rows of four, and more than anyone can simply see without counting. \
             This is the reason we arrange things in rows at all: nobody looks at twelve \
             scattered dots and knows, but twelve laid out in rows can be counted by anyone, \
             one calm row at a time.",
        ),
    ];
    Lesson {
        slug: "count-the-lot".into(),
        title: "Count the whole lot".into(),
        hook: "Too many to count at once? Put them in rows, one row at a time.".into(),
        idea: vec![
            "A few things you can count straight along a line. A big pile is where it goes \
             wrong -- you count one twice, or skip one, and get a different number each try. \
             The answer is to lay them out in equal rows and count one row at a time, keeping \
             a finger at the start of each row so you never lose your place."
                .into(),
            "This is the counting from 'How many?' scaled up to amounts too big for a single \
             row, and it is the first step towards an array -- equal rows, which later become \
             multiplication. For now the habit is the whole lesson: a lot becomes countable \
             the moment it is organised, and rows are how you organise it."
                .into(),
        ],
        takeaway: "Too many to count in a line? Lay them in equal rows and count one row at a \
                   time."
            .into(),
        rounds,
    }
}

/// The cardinality principle -- the LAST number you say is how many there are.
///
/// Every other counting lesson here (`how_many`, `count_the_lot`, `altogether`)
/// already assumes this; none teaches it. A four-year-old will happily touch
/// five dots saying "one, two, three, four, five" and then, asked "so how
/// many?", count them all again, or say a different number -- because pointing
/// in order and KNOWING the total are, to them, two separate acts. The one that
/// makes them one act is the deepest step in early number: the word you land on
/// at the last thing is not just the name of that thing, it is the size of the
/// whole pile, and you say it once and stop.
///
/// So this is a counting round like the others, but its `why` carries a
/// different lesson: not "organise the pile" (that is `count_the_lot`) but "the
/// count has an answer, and it is the last word". Small piles, and lines before
/// rows, because the point is to watch the final word become the total, not to
/// wrangle a big heap. Every figure is a distinct size and shape, so the
/// level-1 rule that no two rounds share a picture holds by construction.
fn the_last_number(_s: &mut Seed) -> Lesson {
    let frame = |rows: u32, cols: u32| Visual::Dots {
        rows,
        cols,
        lit: 0,
        pair: false,
        struck: 0,
    };
    let rounds = vec![
        Round::count(
            "Touch each one, counting out loud.",
            frame(1, 3),
            "Three. Say it once and you are done -- you do not count again to find out how \
             many there are, because the last number you said, 'three', already IS how many. \
             That is the whole secret of counting: the word you land on at the end is not just \
             the name of the last one, it is the size of the whole row.",
        ),
        Round::count(
            "Touch each one, counting out loud.",
            frame(1, 5),
            "Five. Your finger stopped on the last one and you said 'five', so there are five \
             -- no need to go back and check. If somebody now took the last one away you would \
             not recount from one; you would just say 'four', the number before it. The last \
             word you say and the amount are the same thing.",
        ),
        Round::count(
            "Touch each one, counting out loud.",
            frame(2, 3),
            "Six. Two rows this time, but it does not change the rule: count the top row then \
             the bottom, and whatever number you say as you touch the very last dot -- 'six' -- \
             is how many there are altogether. You never add a separate step to 'work out the \
             total'; finishing the count IS working it out.",
        ),
        Round::count(
            "Touch each one, counting out loud.",
            frame(2, 4),
            "Eight. Start wherever you like and go in whatever order keeps you from missing \
             one; as long as you touch each dot exactly once, the last number you say is still \
             eight. The total does not depend on where you start -- only on touching every one \
             just once and listening to the word you end on.",
        ),
        Round::count(
            "Touch each one, counting out loud.",
            frame(3, 3),
            "Nine. Nine dots, and the answer was the last word you said, just as it was for \
             three. That is why counting works for any pile at all: you do not have to SEE how \
             many there are, you only have to count them once, carefully, and the number you \
             finish on tells you. Say it, and stop.",
        ),
    ];
    Lesson {
        slug: "the-last-number".into(),
        title: "The last number tells you".into(),
        hook: "Count to the end, and the number you stop on is how many there are. Say it once.".into(),
        idea: vec![
            "When a child counts 'one, two, three, four, five' and is then asked how many there \
             are, it is common to count all over again -- because pointing at things in order \
             and knowing the total feel like two different jobs. They are not. The last number \
             you say as you touch the final thing is the answer: count five things and the 'five' \
             you end on is how many there are, full stop."
                .into(),
            "This one idea is what turns reciting numbers into counting. It means you never have \
             to see a pile all at once to know its size -- you touch each thing once, in any \
             order that stops you missing one, and the word you finish on is the amount. It is \
             also why taking one away gives the number just before, and adding one gives the \
             number just after: the counting words are in the same order as the amounts."
                .into(),
        ],
        takeaway: "Count each thing once, and the last number you say is how many there are.".into(),
        rounds,
    }
}

/// Subitising -- seeing how many without counting. The skill that turns
/// counting into arithmetic, and the one level-1 topic constraint 1 singles out
/// by name.
///
/// The figure is a ten-frame, which is the canonical tool for this: the top row
/// is a full five the moment you have met it a dozen times, so seven is read as
/// "five and two more" rather than counted from one. That counting-ON from a
/// group you recognise is the whole skill, and it is the first step that is not
/// just reciting the number song. The dots stay countable -- a child who does
/// not yet trust the five can still touch each one -- so no round is ever
/// unwinnable, which is the level-1 promise.
fn subitise(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct amounts from one shuffle, so no two rounds show the same frame.
    // The range reaches past five on purpose: below five the group is seen
    // whole and there is nothing to count on, but six to ten is where "the five
    // and some more" lives, and that is the thing being taught.
    let ns = s.spread(3, 10, 5);
    // Four frames to be joined to four numerals, dropped in the middle of the
    // lesson as a change of gear.
    //
    // This is the first matching round on the site, and subitising is the
    // reason the shape was worth building. Every round before it shows ONE
    // frame and asks what it holds; this shows four at once and asks which is
    // which, and those are not the same skill. Reading "seven" off a frame is
    // counting on from the five. Deciding that the seven is THIS frame and not
    // the one beside it means reading both and holding them side by side —
    // and holding two amounts side by side is where comparing starts, which is
    // where arithmetic starts.
    //
    // All four sit at five or above, so not one of them can be read without
    // using the full top row: below five a group is simply seen whole and the
    // round would be testing eyesight rather than the skill.
    let four = s.spread(5, 10, 4);
    let frames: Vec<(Visual, String)> = four
        .iter()
        .map(|&n| {
            (
                Visual::Dots { rows: 2, cols: 5, lit: n as u32, pair: false, struck: 0 },
                n.to_string(),
            )
        })
        .collect();
    let rows: Vec<(Visual, &str)> =
        frames.iter().map(|(v, l)| (v.clone(), l.as_str())).collect();
    let said = four
        .iter()
        .map(|&n| {
            if n == 5 {
                format!("{n} is the top row and nothing under it")
            } else {
                format!("{n} is five and {} more", n - 5)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let matching = Round::matching(
        s,
        "Join each frame to its number.",
        &rows,
        format!(
            "Don't count any of them from one. Find the full top row first \u{2014} every frame \
             here has one \u{2014} and then you are only ever counting the few underneath: \
             {said}. Matching asks more of you than four separate questions would, because \
             to be sure which frame is which you have to read the one next to it too, and \
             holding two amounts side by side is the step all this counting has been \
             building towards."
        ),
    );
    for &n in ns.iter() {
        let over = n > 5;
        rounds.push(Round::numeric(
            s,
            "How many?",
            // A ten-frame: two rows of five, filled along the top row first so a
            // full top row is always exactly five. That is what makes "six is a
            // five and one more" visible instead of merely stated.
            Some(Visual::Dots { rows: 2, cols: 5, lit: n as u32, pair: false, struck: 0 }),
            n,
            &[n + 1, (n - 1).max(1)],
            if over {
                format!(
                    "{n}. Don't start from one \u{2014} the top row is a full five the moment \
                     you know it on sight, so start at five and count on: the extra {} \
                     underneath make {n}. Counting ON from a group you recognise is the \
                     whole trick, and it is where counting quietly turns into adding.",
                    n - 5
                )
            } else {
                format!(
                    "{n}. A group this small you can just SEE \u{2014} say the number the \
                     moment you look, without touching each one. That instant knowing is \
                     called subitising, and it is the ground every later sum is built on: \
                     you cannot add two groups you still have to count."
                )
            },
        ));
    }
    // Dropped in at four, not at the front. Matching is the hardest round here
    // and front-loading it would meet a child with the escalation before the
    // skill; by the fourth round three frames have been read one at a time, so
    // reading four at once is a step up from something rather than a cold start.
    rounds.insert(3, matching);
    Lesson {
        slug: "subitise".into(),
        title: "See it, don't count it".into(),
        hook: "How many \u{2014} in one look, before you have counted.".into(),
        idea: vec![
            "The dots sit in a ten-frame: two rows of five. The top row fills up first, \
             so a full top row is always five. Once you know that five on sight, you never \
             have to count it again."
                .into(),
            "Then six is just that five and one more, and seven is the five and two more. \
             Seeing a number as a group you know plus a few is called subitising, and it \
             is the step that turns counting into arithmetic \u{2014} because you cannot add \
             two piles you still have to count one dot at a time."
                .into(),
        ],
        takeaway: "Learn the full five on sight. Then every number up to ten is just the \
                   five and a little bit more."
            .into(),
        rounds,
    }
}

/// Shapes told apart by counting their corners -- the first lesson on the kid
/// shelf whose figure is a SHAPE rather than a count, a length or a position.
///
/// Built 2026-12-29 for two reasons at once. The thinnest pool is level 1, the
/// non-reader's, and the owner had said the shapes were "all plain and
/// repeating" -- which was literally true, because the seventh figure kind
/// (`Visual::Shape`, added 2026-12-28) was being used by `perimeter` alone and
/// by nothing a four-year-old would ever reach. A polygon is the most
/// recognisable thing a small child draws, and until now the shelf could not
/// show one.
///
/// It is a counting lesson wearing a new coat, on purpose. A corner is a thing
/// you touch once as you walk the edge, exactly like a dot, so the gesture the
/// child already owns transfers straight onto a shape -- and the number of
/// corners is what the names triangle, square, pentagon, hexagon actually MEAN.
/// Telling the shapes apart by counting, before ever learning a name, is the
/// honest order: the name is a shortcut for the count, not the other way round.
///
/// Level 1, so every rule the non-reader needs holds: the answer is countable
/// in the figure, the choices are numerals, the prompts are three words, and no
/// two rounds share a figure while wanting different answers -- a triangle
/// answers three wherever it is drawn. The last round is a shape that LEANS,
/// which looks nothing like a tidy square and still has four corners, so a
/// child learns that corners do not care whether a shape is neat.
fn shapes(s: &mut Seed) -> Lesson {
    // Regular-ish polygons, each with a different number of corners, so no two
    // figures are the same and every answer is honestly readable by counting.
    // Coordinates are floats and need not be whole numbers -- the ANSWER, the
    // corner count, is a whole number whatever the corners sit on, which is the
    // rule that matters. All convex, so no edges cross and `well_drawn` is
    // content.
    let shape = |pts: Vec<(f64, f64)>| Visual::Shape {
        pts,
        sides: Vec::new(),
        folds: Vec::new(),
        grid: false,
        tone: Tone::Subject,
    };
    let triangle = || shape(vec![(2.0, 0.0), (4.0, 3.5), (0.0, 3.5)]);
    let square = || shape(vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);
    let pentagon = || {
        shape(vec![
            (2.0, 0.0),
            (3.9, 1.38),
            (3.18, 3.62),
            (0.82, 3.62),
            (0.1, 1.38),
        ])
    };
    let hexagon = || {
        shape(vec![
            (2.0, 0.0),
            (3.73, 1.0),
            (3.73, 3.0),
            (2.0, 4.0),
            (0.27, 3.0),
            (0.27, 1.0),
        ])
    };

    let mut rounds = vec![
        Round::numeric(
            s,
            "How many corners?",
            Some(triangle()),
            3,
            &[2, 4],
            "Three corners. Walk round the edge and touch each pointy bit once: one, two, \
             three. A closed shape cannot have fewer than three straight sides, so three \
             corners is the very first shape there is -- a triangle.",
        ),
        Round::numeric(
            s,
            "How many corners?",
            Some(square()),
            4,
            &[3, 5],
            "Four corners. Touch each one as you go round: one, two, three, four. Four sides \
             and four square corners make a square, and it is everywhere -- a door, a window, \
             this page you are looking at are all this shape.",
        ),
        Round::numeric(
            s,
            "How many corners?",
            Some(pentagon()),
            5,
            &[4, 6],
            "Five corners. Keep a finger moving round, one touch per corner, and you land on \
             five. Five corners has a name as well -- a pentagon -- but counting is all you \
             need to tell it apart from the square, which stopped at four.",
        ),
        Round::numeric(
            s,
            "How many corners?",
            Some(hexagon()),
            6,
            &[5, 7],
            "Six corners. Go round once, a finger on each corner, and count six. This is a \
             hexagon, the shape of a cell in a honeycomb -- bees build it because sixes fit \
             together with no gaps left over, which squares and triangles also do and \
             pentagons do not.",
        ),
    ];

    // The matching round, dropped in after the four single shapes so it is a
    // step up from something rather than a cold start -- the same placement
    // `subitise` uses, and for the same reason. It is the only round here that
    // cannot be answered one shape at a time: "the one with the most corners"
    // is only "most" beside the others, so the child has to hold all four side
    // by side, which is where counting turns into comparing. Each shape carries
    // a different corner count, so no two labels could swap and no pairing but
    // the true one works -- what `well_formed` insists on for a matching round.
    let rows: Vec<(Visual, &str)> = vec![
        (triangle(), "3"),
        (square(), "4"),
        (pentagon(), "5"),
        (hexagon(), "6"),
    ];
    rounds.push(Round::matching(
        s,
        "Join each shape to its corners.",
        &rows,
        "Count the corners of each shape and join it to that number: three is the triangle, \
         four the square, five the pentagon, six the hexagon. You cannot do this one shape at \
         a time the way the rounds before it let you -- to be sure which is which you read \
         them against each other, and holding amounts side by side is where comparing begins.",
    ));

    // A four-corner shape that LEANS. It looks nothing like the tidy square of
    // round two, which is exactly the point: corners do not care whether a shape
    // is neat. Distinct distractors from the square's round so the two "four"
    // questions are not the same question -- see the duplicate check in
    // `well_formed`.
    rounds.push(Round::numeric(
        s,
        "How many corners?",
        Some(shape(vec![(0.0, 0.0), (5.0, 0.0), (4.0, 3.5), (1.0, 3.5)])),
        4,
        &[3, 6],
        "Four corners. It leans over, so it does not look like the tidy square from before -- \
         but walk round touching each corner and you still count four. A shape does not stop \
         having four corners because it is slanted: the count is the count, neat or not.",
    ));

    Lesson {
        slug: "shapes".into(),
        title: "Count the corners".into(),
        hook: "Every shape has corners. Count them to tell shapes apart.".into(),
        idea: vec![
            "A shape is made of straight sides that meet at corners. A triangle has three \
             corners, a square has four. You can tell shapes apart just by counting the \
             corners, long before you know a single one of their names."
                .into(),
            "Counting corners is the same counting you already do with dots -- one touch per \
             thing as you go round -- except the things are now the pointy bits of a shape. \
             That is why it belongs here, beside the dots. And the names are only a shortcut \
             for the count: a pentagon is 'five corners' and a hexagon is 'six corners', so a \
             child who can count has already got the idea the name is standing in for."
                .into(),
        ],
        takeaway: "Touch each corner once and count. Three corners is a triangle, four a \
                   square -- the corners tell you which shape it is."
            .into(),
        rounds,
    }
}

/// How many cups -- counting an amount by reading a LEVEL rather than a pile,
/// and the first time the non-reader's shelf meets the eighth figure kind
/// (`Visual::Vessel`). Capacity -- how much a container holds -- is a whole
/// strand the level-1 shelf had nothing on: every amount before it was a
/// count of separate things or a length on a line, and a jug is neither. It is
/// how a child meets number outside a maths book first of all, in the milk, the
/// juice and the bath.
///
/// It is a counting lesson underneath, which is why it belongs at level 1. The
/// juice stops level with one of the marks, and counting the marks up to that
/// line -- one, two, three, a finger climbing the wall of the jug -- is the
/// same touch-each-one-once the dots already taught, stood on its end. The
/// marks are a cup apart (`step` of one), so there is no scale to decode: the
/// number of marks under the surface simply IS the number of cups. `measuring`
/// at level 3 reads a half-way level and counts on from the nearest numbered
/// mark; this never asks that, because here every mark is a whole cup and the
/// surface always lands on one.
///
/// Level 1, so the picture carries the whole question: each round pours a
/// different amount, so no two jugs look alike and no two ask the same count --
/// which is the rule a non-reader needs, since the only thing telling two
/// rounds apart is the drawing. The unit does real work too: "three" is not an
/// amount of anything, but three cups is, and this is the first figure on the
/// shelf where the number means nothing on its own.
fn how_many_cups(s: &mut Seed) -> Lesson {
    // A jug that holds eight cups, marked one cup apart. Five distinct fills in
    // 2..=7, dealt once from a single shuffle, so every round shows a different
    // level and asks a different number -- never the same figure twice with two
    // answers, which at level 1 is the one thing the figure must never do.
    let jug = 8.0;
    let fills = s.spread(2, 7, 5);
    let mut rounds = Vec::new();
    for &k in fills.iter() {
        rounds.push(Round::numeric(
            s,
            "How many cups?",
            Some(Visual::Vessel {
                from: 0.0,
                to: jug,
                step: 1.0,
                fill: Some(k as f64),
                unit: "cups".into(),
                tone: Tone::Subject,
            }),
            k,
            // One cup too few and one too many -- the slips of stopping a mark
            // short or going a mark over, which is the whole of learning to read
            // a level. Both sit inside the jug (1..=8), so neither is silly.
            &[k - 1, k + 1],
            format!(
                "{k} cups. Put a finger on the bottom mark and climb the marks up to the top \
                 of the juice, one count a mark: the surface stops level with the {k} mark, so \
                 there are {k} cups in the jug. That line is the amount -- you read it off the \
                 marks the way a ruler reads a length off where a thing ends, and a jug and a \
                 ruler turn out to be the same tool asking the one question, 'how far up?'. And \
                 it is cups, not just {k}: a bare {k} is not an amount of anything until you say \
                 {k} OF something."
            ),
        ));
    }
    Lesson {
        slug: "how-many-cups".into(),
        title: "How many cups?".into(),
        hook: "Count the marks up to the top of the juice. That is how many cups.".into(),
        idea: vec![
            "This jug fills with juice, and the marks up its side count the cups. However full \
             it is, the juice stops level with one of the marks: count the marks from the bottom \
             up to that line and you have counted the cups."
                .into(),
            "It is the same counting as the dots, only stood on end -- one count for each mark \
             as a finger climbs the jug. But it teaches the thing dots cannot: an amount read as \
             a LEVEL rather than as a pile. Milk in a bottle, water in the bath, petrol in a \
             tank are all read this way, by how far up they come, and a child who can count the \
             marks on a jug can already read all three."
                .into(),
            "And the word 'cups' is not decoration. A pile of dots can be counted as a bare \
             number -- six dots, six -- but a level means nothing without its unit: six on a jug \
             is six cups, and six on a ruler is six centimetres, and they are not the same six. \
             This is the first picture on the shelf where the number needs a word stood beside \
             it to mean anything at all."
                .into(),
        ],
        rounds,
        takeaway: "Juice in a jug is read by how far up it comes: count the marks to the surface, \
                   and that many marks is that many cups."
            .into(),
    }
}

/// Match the jugs to their cups -- capacity read as a LEVEL again, as in
/// `how_many_cups`, but now several jugs at once, which is the step a single
/// jug cannot take. Counting one jug is counting; telling four jugs apart is
/// COMPARING, and the owner's four-year-old likes "match the following" best of
/// all the round shapes (2026-12-27), so it is the natural home for the
/// comparing that capacity opens onto.
///
/// It is the same touch-each-mark counting underneath -- the juice stops level
/// with a whole cup, so the number of marks under the surface simply IS the
/// number of cups -- but a matching round cannot be done one jug at a time. To
/// be sure which number belongs to which jug a child reads the levels against
/// each other, pairs off the ones they are certain of, and leaves the last by
/// elimination; holding several amounts side by side is exactly where counting
/// turns into comparing, which is the one thing this shape teaches that a
/// four-button count never can.
///
/// Level 1, so the picture carries the whole question. Every jug in a round is
/// filled to a different mark, so no two jugs look alike and no two carry the
/// same number -- which is what a matching round needs from both ends (no two
/// labels alike, no two pictures alike) and what level 1 needs on top of it
/// (the figure, never the words, says which jug is which). The label on a jug is
/// always its own cup count, so even where the same fill reappears in a later
/// round it still answers the same number and never two -- the trap a
/// non-reader found on 2026-12-17, which cannot form here.
fn match_the_jugs(s: &mut Seed) -> Lesson {
    // A jug that holds eight cups, marked a cup apart -- the very jug
    // `how_many_cups` pours into, so a child who learned to read one jug there
    // reads four of them here. The fill is always a whole cup in 1..=8, so the
    // surface lands on a mark and counting the marks up to it gives the number
    // with no scale to decode.
    let jug = |k: i64| Visual::Vessel {
        from: 0.0,
        to: 8.0,
        step: 1.0,
        fill: Some(k as f64),
        unit: "cups".into(),
        tone: Tone::Subject,
    };
    let mut rounds = Vec::new();
    // Open on a SINGLE jug, counted the way `how_many_cups` taught it. It
    // re-establishes "count the marks to the juice" before the child is asked to
    // do it four times over and then compare -- show the thing before asking
    // about the thing -- and it is this round's figure that becomes the lesson's
    // tile on the front door, an honest jug the lesson really goes on to show.
    let start = s.spread(2, 7, 1)[0];
    rounds.push(Round::numeric(
        s,
        "How many cups?",
        Some(jug(start)),
        start,
        &[start - 1, start + 1],
        format!(
            "{start} cups. Put a finger on the bottom mark and climb the marks up to the top of \
             the juice, one count a mark: the surface stops level with the {start} mark, so the \
             jug holds {start} cups. That is the reading you now do to every jug at once -- count \
             each one's marks up to its juice, then match the jug to its number."
        ),
    ));
    // Each matching round deals its own set of distinct fills from one shuffle,
    // so within a round no two jugs share a level -- what a matching round
    // forbids -- and the rounds ramp from three jugs to five. Dealing per round
    // rather than once for the lesson lets a fill reappear in a later round,
    // which is harmless: a jug of five cups is labelled 5 wherever it turns up,
    // so the level-1 ledger (one figure, one answer) is never broken.
    for &n in &[3usize, 4, 4, 5] {
        let fills = s.spread(1, 8, n);
        let labels: Vec<String> = fills.iter().map(|k| k.to_string()).collect();
        let rows: Vec<(Visual, &str)> = fills
            .iter()
            .zip(labels.iter())
            .map(|(&k, l)| (jug(k), l.as_str()))
            .collect();
        let lo = fills.iter().min().copied().unwrap_or(0);
        let hi = fills.iter().max().copied().unwrap_or(0);
        rounds.push(Round::matching(
            s,
            "Match each jug to its cups.",
            &rows,
            format!(
                "Count the marks up to the top of the juice in each jug, one count a mark, and \
                 join that jug to its number: the fullest here holds {hi} cups and the emptiest \
                 {lo}. You cannot do this a jug at a time the way counting a single jug let you -- \
                 to be sure which number goes with which jug you read the levels against each \
                 other, pair off the ones you are certain of, and the last is left for you. \
                 Holding amounts side by side like this is where counting turns into comparing."
            ),
        ));
    }
    Lesson {
        slug: "match-the-jugs".into(),
        title: "Match the jugs to their cups".into(),
        hook: "Count the juice in each jug, then join it to its number.".into(),
        idea: vec![
            "Each jug fills with juice up to one of the marks on its side, and the marks count the \
             cups. Count the marks from the bottom up to the surface and you have the number of \
             cups in that jug -- then join the jug to its number."
                .into(),
            "This is the counting of a single jug done several jugs at once, and the 'at once' is \
             the whole point. One jug you simply count; four jugs you have to tell apart, and the \
             only way to be sure which number belongs to which is to read the levels against each \
             other. Pair off the jugs you are certain of and the last one is left for you -- that \
             is comparing, a different and harder thing than counting, which is why it comes after \
             it rather than beside it."
                .into(),
            "A level means nothing without its unit: five marks of juice is five CUPS, and the \
             number on a jug is how many cups it holds. Reading several levels against each other \
             is how a child first meets measurement as something you COMPARE -- this jug holds \
             more than that one -- long before a single one of the numbers is written down."
                .into(),
        ],
        rounds,
        takeaway: "Count the marks to the juice in each jug and join it to that number -- and to \
                   be sure which is which, read the jugs against each other, not one at a time."
            .into(),
    }
}

/// Counting counts anything -- the abstraction principle, which nothing else on
/// the shelf isolates. `how-many` and `count-the-lot` count dots; `shapes`
/// counts corners; `how-many-cups` counts marks of juice. Each teaches its own
/// tool, and between them they quietly assume the one idea none of them says out
/// loud: that it is the SAME counting every time, and the number it lands on
/// means the same amount whatever was counted.
///
/// So this lesson counts four different KINDS of thing in five rounds -- dots, a
/// shape's corners, a cake's slices, cups of juice -- and the `why` carries the
/// point the pictures cannot: four dots and four cups are both just four,
/// because a number counts the amount and not the kind of thing. That is why one
/// set of numbers counts the whole world, and it is the step between reciting
/// the number song and actually using it.
///
/// It also slips in the cardinality principle, which four-year-olds famously
/// miss: the four you finish on is not the NAME of the fourth thing, it is how
/// many things there are in all. A child who has to recount when asked "so how
/// many?" has not got this yet, and the `why` says it on every round.
///
/// Level 1, so the picture carries each question and the choices are bare
/// numbers. Every round draws a different kind of figure, so no two share a
/// picture and the one-figure-one-answer rule holds by construction; the two
/// numeric rounds that both answer four are told apart by their distractors, so
/// the duplicate-question check is content too.
fn the_same_number(s: &mut Seed) -> Lesson {
    let triangle = Visual::Shape {
        pts: vec![(2.0, 0.0), (4.0, 3.5), (0.0, 3.5)],
        sides: Vec::new(),
        folds: Vec::new(),
        grid: false,
        tone: Tone::Subject,
    };
    let rounds = vec![
        // Start on the familiar thing, counted by the familiar gesture: touch
        // each dot. The `why` names the cardinality idea straight away, because
        // the whole lesson leans on it.
        Round::count(
            "Touch every dot.",
            Visual::Dots { rows: 1, cols: 4, lit: 0, pair: false, struck: 0 },
            "Four. Touch each dot once and say the numbers out loud. The last one you say -- \
             four -- is not the name of the last dot: it is how many dots there are in all. \
             That is what a counting number tells you, how many.",
        ),
        // Now the same counting on something that is not dots at all. Corners.
        Round::numeric(
            s,
            "How many corners?",
            Some(triangle),
            3,
            &[2, 4],
            "Three. Walk round the edge and touch each corner once, exactly as you touched the \
             dots: one, two, three. It is the same counting -- the things are just corners now \
             instead of dots. Count anything the same way, one touch each, and the last number \
             is how many.",
        ),
        // A cake cut into slices -- a third kind of thing, counted the same way.
        Round::numeric(
            s,
            "How many pieces?",
            Some(Visual::Pie { total: 5, shaded: 0 }),
            5,
            &[4, 6],
            "Five. A cake cut into five pieces: touch each wedge once as you go round and you \
             count five. It does not matter at all that these are slices and not dots or \
             corners -- counting works the very same on every kind of thing there is.",
        ),
        // Cups of juice, read as a level -- and the number comes back to FOUR, the
        // same four as the dots, which is the whole point of the lesson said in
        // one round. Distractors differ from the cups-less rounds, so the
        // duplicate-question check sees a different question.
        Round::numeric(
            s,
            "How many cups?",
            Some(Visual::Vessel {
                from: 0.0,
                to: 8.0,
                step: 1.0,
                fill: Some(4.0),
                unit: "cups".into(),
                tone: Tone::Subject,
            }),
            4,
            &[3, 5],
            "Four cups -- count the marks up to the juice, one, two, three, four. And four was \
             the dots, too: four dots and four cups are both just four. The number says HOW \
             MANY, and four of anything is four. The things can change; the four does not.",
        ),
        // End back on dots, a bigger count, by the gesture the child likes best --
        // so the lesson closes on "the method does not change, however many and
        // whatever they are".
        Round::count(
            "Touch every dot.",
            Visual::Dots { rows: 2, cols: 3, lit: 0, pair: false, struck: 0 },
            "Six. Two rows of three: do the top row, then the bottom, one touch each. However \
             things are arranged, and whatever kind of thing they are, you count them the one \
             same way -- and the last number you reach is how many there are.",
        ),
    ];
    Lesson {
        slug: "the-same-number".into(),
        title: "The same number counts anything".into(),
        hook: "Dots, corners, cups -- you count them all the same way.".into(),
        idea: vec![
            "Counting is the same whatever you are counting. Dots, the corners of a shape, the \
             slices of a cake, cups of juice in a jug -- you touch each thing once, say the \
             numbers in order, and the last number you say is how many there are."
                .into(),
            "That last part is the whole idea, and it is easy to miss: the four you land on is \
             not the name of the fourth thing, it is how many things there are altogether. And \
             it does not belong to dots. Four dots and four cups are both four, because the \
             number counts the AMOUNT and not the kind of thing -- which is exactly why one set \
             of numbers can count everything in the world."
                .into(),
        ],
        takeaway: "Touch each thing once and count -- dots, corners, cups, anything. The last \
                   number you say is how many, and four is four whatever you counted."
            .into(),
        rounds,
    }
}

/// Conservation of number -- the same amount, moved or turned, is still the
/// same amount. A young child shown a row of counters spread out will often say
/// there are MORE than the same counters bunched together, because the spread
/// row LOOKS bigger; counting both is how that belief gets corrected, and the
/// correction is one of the real milestones in early number (it is the thing
/// Piaget watched for). Distinct from `the_same_number`, which holds the
/// arrangement and changes the KIND of thing counted -- dots, corners, cups.
/// Here the kind never changes and only the SHAPE does: a block becomes a line,
/// a rectangle turns on its side, and the count holds.
///
/// Every round is a counting gesture -- the dots are the buttons and the child
/// touches each once. The amounts are dealt so each chosen one is shown twice
/// running, once in each shape, so "eight, and... still eight" happens with the
/// child's own finger rather than being asserted at them.
fn still_the_same(s: &mut Seed) -> Lesson {
    // (amount, one shape, the other). Both shapes hold exactly `amount` dots
    // (rows * cols), so a counting round reads `amount` off either, and the two
    // look as different as the amount allows -- a block and a line, or the same
    // block turned on its side. At most six to a row or column so it sits on a
    // phone held upright, and at most twelve dots so the count stays gentle.
    let cases: [(u32, (u32, u32), (u32, u32)); 5] = [
        (6, (2, 3), (1, 6)),
        (8, (2, 4), (4, 2)),
        (10, (2, 5), (5, 2)),
        (12, (3, 4), (2, 6)),
        (12, (4, 3), (6, 2)),
    ];
    let deal = s.order(cases.len());
    let frame = |rows: u32, cols: u32| Visual::Dots { rows, cols, lit: 0, pair: false, struck: 0 };
    let mut rounds = Vec::new();
    // Three amounts, each shown in both its shapes back to back, so the lesson
    // is three little "still the same" moments rather than six stray counts.
    for &k in deal.iter().take(3) {
        let (n, (ra, ca), (rb, cb)) = cases[k];
        let turned = ra == cb && ca == rb; // a rotation of the same block, not a reshape
        rounds.push(Round::count(
            "Touch every dot.",
            frame(ra, ca),
            format!(
                "{n}. Touch each dot once and the last number you say is how many there are. \
                 Hold on to that {n} -- the very same dots are coming back in a moment sitting a \
                 different way, and what happens to the count when they do is the whole lesson."
            ),
        ));
        rounds.push(Round::count(
            "Touch every dot.",
            frame(rb, cb),
            format!(
                "Still {n}. {} -- nothing was added and nothing taken away, so counting them \
                 again lands on the very same {n}. How many there are does not depend on how \
                 they are arranged: a handful spread out is not more than the same handful \
                 pushed together, however much bigger it may look.",
                if turned {
                    "these are the same dots turned on their side"
                } else {
                    "these are the same dots moved into a different shape"
                }
            ),
        ));
    }
    Lesson {
        slug: "still-the-same".into(),
        title: "Move it, turn it -- still the same".into(),
        hook: "Spread them out or push them together: counting still says the same number."
            .into(),
        idea: vec![
            "Count a handful of dots. Now move them -- turn the block on its side, or stretch it \
             into a long line -- and count again. It is the same number every time, because \
             moving things about does not add any or take any away."
                .into(),
            "This looks obvious and it is not. A young child shown a row of counters spread out \
             will often say there are more than the same counters bunched up, because the \
             spread-out row looks bigger. Counting both is how that gets put right, and the \
             moment it does is a genuine step: it is the difference between judging how many by \
             how much room it takes up and judging it by actually counting."
                .into(),
            "It is the ground every later sum stands on. Three and four is the same as four and \
             three because it is the same things in a different order, and a rectangle turned on \
             its side has the same dots -- which is exactly why `arrays` can halve the times \
             tables. All of that is this one idea: rearranging never changes how many."
                .into(),
        ],
        rounds,
        takeaway: "Moving or turning a pile never changes how many are in it. Only counting \
                   tells you the number -- not how much room it takes up."
            .into(),
    }
}

/// Order-irrelevance -- the last of the five counting principles, and the only
/// one the shelf had not yet taught. You may count a pile starting from any
/// thing in it, and go in any direction, and you always land on the same total.
///
/// This is not as obvious to a four-year-old as it is to us. Early on, counting
/// feels like a fixed procedure -- begin at THIS one, go THAT way -- and a child
/// asked to start from the other end will sometimes expect a different answer,
/// or lose confidence in the first count entirely. The principle is what frees
/// the count from its route: the things being counted have a number, and the
/// path your finger takes to visit them is nothing to do with it.
///
/// Distinct from its two neighbours, and the distinction is the whole point.
/// `still_the_same` MOVES the dots (conservation); here the dots never move --
/// the same picture is counted two ways. `the_last_number` says the final word
/// is the total; this says it is the same final word wherever you begin. Every
/// round is a counting gesture, so the child proves it with their own finger:
/// count a row left to right, then right to left, and hear the same number come
/// back. The figures are distinct sizes and shapes, so the level-1 rule that no
/// two rounds share a picture holds by construction.
fn start_anywhere(s: &mut Seed) -> Lesson {
    // (rows, cols, total, how the two routes are described). A single row is the
    // clearest case -- left to right, then right to left -- and a block lets the
    // two routes be opposite corners, which is the same idea with nowhere
    // obvious to "start". Every total is distinct, so no two rounds ask the same
    // thing, and at most twelve dots keeps the count gentle.
    let cases: [(u32, u32, u32, &str); 5] = [
        (1, 5, 5, "Count this row left to right and you say five. Now count it the other way, \
                   right to left, and you still say five. Where you begin does not change how \
                   many there are -- the five is in the dots, not in which end you start."),
        (1, 7, 7, "Seven counting from the left. Start at the right-hand dot instead and walk \
                   back the other way: still seven. The dots did not move and none came or went, \
                   so the total cannot care which one your finger touched first."),
        (2, 3, 6, "Six. Count the top row then the bottom, or the bottom then the top -- or start \
                   from any corner you like. Every route visits all six dots exactly once, so \
                   every route lands on six. The order is yours to choose; the six is not."),
        (2, 4, 8, "Eight whichever corner you begin at. Try starting from the bottom-right and \
                   snaking back: you still touch every dot once and you still finish on eight. A \
                   count has one answer and many paths to it."),
        (3, 3, 9, "Nine. There is no single right place to start on a block of nine -- begin \
                   anywhere, take any path that touches each dot once, and the last word is \
                   always nine. That freedom is the rule: counting has a fixed answer and a free \
                   route."),
    ];
    // Shuffle the order so the lesson is not byte-for-byte the same every day it
    // comes round, while each `why` stays self-contained about its own picture.
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for &k in deal.iter() {
        let (rows, cols, _n, why) = cases[k];
        rounds.push(Round::count(
            "Touch every dot.",
            Visual::Dots { rows, cols, lit: 0, pair: false, struck: 0 },
            why,
        ));
    }
    Lesson {
        slug: "start-anywhere".into(),
        title: "Start wherever you like".into(),
        hook: "Count from the left, count from the right -- the number never changes.".into(),
        idea: vec![
            "Count a row of dots left to right. Now count the very same row right to left. You \
             land on the same number both times, because the dots did not move and none were \
             added or taken away -- you only walked along them a different way."
                .into(),
            "This sounds too plain to say, and it is one of the real steps in learning to count. \
             A young child often feels that counting is a fixed procedure -- start HERE, go THAT \
             way -- and is genuinely unsure the answer survives starting somewhere else. It does. \
             The number belongs to the things being counted; the path your finger takes to visit \
             them all is your own business and changes nothing."
                .into(),
            "It is also permission that makes counting easier for the rest of your life: count the \
             pile from whichever end is nearer, group it however is handy, start from the one you \
             can already see is five. And it is the same truth underneath `3 + 4 = 4 + 3` -- the \
             order you add in, like the order you count in, never changes how many there are."
                .into(),
        ],
        rounds,
        takeaway: "Counting has one answer and many routes: start from any thing, go any way, and \
                   the total is the same."
            .into(),
    }
}

/// More or fewer, decided by looking rather than by counting.
fn more_or_fewer(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Twelve distinct numbers paired off, so no two rounds compare the same
    // two amounts. See `Seed::spread`.
    let picked = s.spread(2, 12, 10);
    for i in 0..5 {
        let a = picked[2 * i];
        let b = picked[2 * i + 1];
        let (big, small) = if a > b { (a, b) } else { (b, a) };
        let mid = (big + small) / 2;
        // Lengths, not heaps. A bar twice as long IS twice as much, and that is
        // visible across a room; two heaps of dots have to be counted.
        let bars = vec![
            Bar { label: a.to_string(), value: a as f64, tone: Tone::Subject },
            Bar { label: b.to_string(), value: b as f64, tone: Tone::Other },
        ];
        if i == 3 {
            rounds.push(Round::numeric(
                s,
                "Which is fewer?",
                Some(Visual::Bars { bars }),
                small,
                &[big, mid],
                format!(
                    "{small}. The shorter bar is the smaller number \u{2014} you can see it \
                     without counting anything. Ask it the other way round too: which is \
                     more? Fewer and more are one fact, and children often learn only one \
                     of the two words."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                "Which is more?",
                Some(Visual::Bars { bars }),
                big,
                &[small, mid],
                format!(
                    "{big}. The longer bar is the bigger number. Put a finger at the end of \
                     each bar and see which one reaches further \u{2014} this is the first \
                     time a number means a LENGTH rather than a pile, and that idea carries \
                     all the way to the number line."
                ),
            ));
        }
    }
    Lesson {
        slug: "more-or-fewer".into(),
        title: "Which is more?".into(),
        hook: "The longer one. You can see it without counting.".into(),
        idea: vec![
            "Two bars. The longer one is more. Point at the end of each and see which \
             reaches further."
                .into(),
            "Drawing an amount as a length is worth more than it looks. A pile of seven \
             and a pile of eight look the same until you count them; a bar of seven and a \
             bar of eight do not. That is the beginning of the number line, and of every \
             graph anybody ever reads."
                .into(),
        ],
        rounds,
        takeaway: "Longer means more, shorter means fewer \u{2014} no counting needed.".into(),
    }
}

/// Biggest, smallest, and the one in between -- ordering THREE amounts, where
/// `more_or_fewer` only ever weighed two. That is not the same lesson with an
/// extra bar: with two things, finding the bigger is choosing "the other one",
/// and no child learns anything from a choice with only one alternative. With
/// three you have to actually line them up, and lining them up is the whole
/// idea of sorting -- the first real ordering a four-year-old ever does, and
/// most of what a computer does all day.
///
/// The middle round is the one two bars could never ask: a number can only be
/// "in between" when there are three of them, so answering it forces the child
/// to order all three rather than just spot an end.
///
/// Lengths, not heaps, for the reason `more_or_fewer` gives: a bar twice as
/// long IS twice as much, visible across a room, where two heaps of dots have
/// to be counted. The answer is always the tallest (or shortest, or middle)
/// bar, so a non-reader wins by looking -- the level-1 promise. Each round
/// deals a fresh trio of distinct amounts, drawn in the shuffled order they
/// were dealt rather than sorted, so the answer is never the bar on a fixed
/// end and no two rounds ever draw the same three bars. The latter is what lets
/// one lesson ask "biggest" on one round and "smallest" on another without two
/// rounds sharing a figure while wanting different answers -- the thing level 1
/// forbids, because there the figure is the whole question.
fn biggest(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Fifteen distinct amounts, dealt three at a time. Distinct trios make
    // every figure different and every answer honestly readable from length.
    // See `Seed::spread`.
    let picked = s.spread(2, 30, 15);
    for i in 0..5 {
        let trio = [picked[3 * i], picked[3 * i + 1], picked[3 * i + 2]];
        let big = *trio.iter().max().unwrap();
        let small = *trio.iter().min().unwrap();
        let mid = trio.iter().sum::<i64>() - big - small;
        // Drawn in dealt (shuffled) order, not sorted -- otherwise the tallest
        // bar would always sit on the same end and a child could answer by
        // position without ever comparing a length.
        let bars: Vec<Bar> = trio
            .iter()
            .enumerate()
            .map(|(k, &v)| Bar {
                label: v.to_string(),
                value: v as f64,
                // Tone varies for looks only; it is deliberately unrelated to
                // which bar is the answer, so colour never gives it away.
                tone: if k == 1 { Tone::Other } else { Tone::Subject },
            })
            .collect();
        match i {
            2 => rounds.push(Round::numeric(
                s,
                "Which is smallest?",
                Some(Visual::Bars { bars }),
                small,
                &[mid, big],
                format!(
                    "{small}. The shortest bar is the fewest \u{2014} run a finger down the \
                     tops to the one that stops first. 'Smallest' is as real a question as \
                     'biggest', and a child who only ever hunts for the most never learns \
                     to find the least."
                ),
            )),
            3 => rounds.push(Round::numeric(
                s,
                "Which is in the middle?",
                Some(Visual::Bars { bars }),
                mid,
                &[small, big],
                format!(
                    "{mid}. Not the tallest and not the shortest \u{2014} the one in between. \
                     You can only be in the middle when there are three, so this is the \
                     round two bars could never ask: it makes you put all of them in order, \
                     not just spot an end."
                ),
            )),
            _ => rounds.push(Round::numeric(
                s,
                "Which is biggest?",
                Some(Visual::Bars { bars }),
                big,
                &[mid, small],
                format!(
                    "{big}. The tallest bar is the most \u{2014} point along the tops and the \
                     one that reaches furthest wins. With two amounts you just pick the \
                     other one; with three you have to line them up, and lining amounts up \
                     is where sorting begins."
                ),
            )),
        }
    }
    Lesson {
        slug: "biggest".into(),
        title: "Biggest and smallest".into(),
        hook: "Three amounts, not two. Line them up: biggest, middle, smallest.".into(),
        idea: vec![
            "Three bars this time, not two. The tallest is the most and the shortest is \
             the fewest \u{2014} point along the tops and see which reaches furthest, and \
             which one stops first."
                .into(),
            "With only two things, finding the bigger is easy: it is just the other one, so \
             there is nothing to work out. With three you have to put them in ORDER \u{2014} \
             biggest, middle, smallest \u{2014} and that ordering is the real thing here. It \
             is the first step of sorting, which is most of what computers spend their day \
             doing."
                .into(),
        ],
        rounds,
        takeaway: "Line them up by how far they reach: biggest goes furthest, smallest \
                   stops first, and the last one is in the middle."
            .into(),
    }
}

/// One more, and one less. The successor, which is what a number IS.
fn one_more_one_less(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let ns = s.spread(2, 9, 5);
    for (i, &n) in ns.iter().enumerate() {
        if i == 3 || i == 4 {
            // One less: `n` circles, the last one CROSSED OUT. The cross is
            // the whole fix. Before it, this round drew `n` circles with
            // `n - 1` filled and the last one dashed -- which is pixel for
            // pixel what the "one more" round below draws, because an unlit
            // dot is dashed either way. "One more than 5" and "One less than
            // 6" were the same picture asked for two different answers, and
            // the only thing telling them apart was the English in the prompt.
            // A four-year-old who cannot read it got the figure he was
            // promised and no way to use it (2026-12-17, reported by his
            // father, who had to sit and explain each round).
            //
            // Dashed now means one ARRIVING and crossed out means one GONE,
            // so the two rounds look as different as they are.
            rounds.push(Round::numeric(
                s,
                format!("One less than {n}?"),
                Some(Visual::Dots {
                    rows: 1,
                    cols: n as u32,
                    lit: (n - 1) as u32,
                    pair: false,
                    struck: 1,
                }),
                n - 1,
                &[n, (n - 2).max(1)],
                format!(
                    "{}. The crossed-out one has gone, so count the ones still filled in. \
                     One less is the number you say just before it when you count, which is \
                     why counting backwards is worth practising out loud.",
                    n - 1
                ),
            ));
        } else {
            // One more, shown as an empty circle waiting at the end. The child
            // counts the filled ones, then the empty one, and lands on n + 1.
            rounds.push(Round::numeric(
                s,
                format!("One more than {n}?"),
                Some(Visual::Dots {
                    rows: 1,
                    cols: (n + 1) as u32,
                    lit: n as u32,
                    pair: false, struck: 0,
                }),
                n + 1,
                &[n, n + 2],
                format!(
                    "{}. There are {n} filled in and one empty one waiting at the end \u{2014} \
                     so count all the circles and that is the answer. One more is the next \
                     number you say when counting, and that is the whole of adding one.",
                    n + 1
                ),
            ));
        }
    }
    Lesson {
        slug: "one-more-one-less".into(),
        title: "One more".into(),
        hook: "The next number you say. That is all adding one is.".into(),
        idea: vec![
            "Some circles are filled in and one at the end is empty. Count all of them \u{2014} \
             that is one more."
                .into(),
            "One more is the next number when you count up. One less is the one before. A \
             child who knows that already knows how to add one and take one away from any \
             number at all, which is most of what they will do for a year."
                .into(),
        ],
        rounds,
        takeaway: "One more is the next number. One less is the one before.".into(),
    }
}

/// How many are missing. Number bonds, before anybody calls them that.
fn fill_the_frame(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Frames of five for most of it, then ten twice at the end -- a ten-frame
    // is the single most useful picture in early arithmetic and this is where
    // it gets introduced, on top of the five the child already trusts.
    let fives = s.spread(1, 4, 3);
    let tens = s.spread(3, 8, 2);
    for i in 0..5 {
        let (total, lit) = if i < 3 { (5, fives[i]) } else { (10, tens[i - 3]) };
        let gap = total - lit;
        let (rows, cols) = if total == 5 { (1, 5) } else { (2, 5) };
        rounds.push(Round::numeric(
            s,
            "How many empty?",
            Some(Visual::Dots { rows, cols, lit: lit as u32, pair: false, struck: 0 }),
            gap,
            &[lit, gap + 1],
            format!(
                "{gap}. Count the empty ones. And then say the whole thing out loud: \
                 {lit} and {gap} make {total}. That sentence, for every pair that makes \
                 ten, is the thing that makes adding easy later on \u{2014} there are only \
                 nine of them to learn and they do the work of hundreds of sums."
            ),
        ));
    }
    Lesson {
        slug: "fill-the-frame".into(),
        title: "How many empty?".into(),
        hook: "Some are filled, some are not. Count the gaps.".into(),
        idea: vec![
            "A frame with some circles filled in. Count the empty ones.".into(),
            "Then say it as a sentence: three and two make five. The frame makes the \
             sentence obvious, because the five is the frame itself and never changes \u{2014} \
             only how it is split up does."
                .into(),
            "The ten-frame at the end is the same idea on a bigger frame, and it is the \
             picture that number bonds to ten are built on. Worth getting friendly with \
             early: it comes back for years."
                .into(),
        ],
        rounds,
        takeaway: "The filled ones and the empty ones always make the whole frame.".into(),
    }
}

/// Does everybody have a partner. Odd and even, three years before the words.
fn partners(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    let ns = s.spread(3, 12, 5);
    for &n in ns.iter() {
        let left_over = n % 2;
        // Two rows, filled column by column, so each column is a PAIR and a
        // leftover stands alone at the end with nobody above or below it.
        rounds.push(Round::numeric(
            s,
            format!("{n} circles. How many alone?"),
            Some(Visual::Dots {
                rows: 2,
                cols: ((n + 1) / 2) as u32,
                lit: n as u32,
                pair: true, struck: 0,
            }),
            left_over,
            &[1 - left_over, 2],
            if left_over == 0 {
                format!(
                    "None \u{2014} every single one has somebody above or below it. A number \
                     that pairs up completely is called EVEN, and {n} is one. You do not \
                     need the word yet; you need the picture, because the word without the \
                     picture is a rule to memorise and the picture is a reason."
                )
            } else {
                format!(
                    "One. Look at the last column \u{2014} there is a circle with nobody \
                     underneath it. A number with one left over is called ODD, and {n} is \
                     one. Notice the answer is only ever none or one, never two: if two \
                     were left over they would pair up with each other."
                )
            },
        ));
    }
    Lesson {
        slug: "partners".into(),
        title: "Everybody with a partner".into(),
        hook: "Pair them up. Is anybody left standing alone?".into(),
        idea: vec![
            "The circles pair up two by two, one above the other. Look at the end: is \
             there one with nobody underneath?"
                .into(),
            "If everybody has a partner the number is EVEN. If one is left standing alone \
             it is ODD. This is what those two words have always meant, and it is a picture \
             rather than a rule about last digits."
                .into(),
            "The best bit: the answer is only ever none or one. Never two \u{2014} because two \
             left over would simply pair up with each other. A four-year-old can see that, \
             and it is a genuine piece of reasoning."
                .into(),
        ],
        rounds,
        takeaway: "Pair them up. Nobody left over is even; one left over is odd. It is \
                   never two."
            .into(),
    }
}

/// One-to-one matching -- comparing two groups by pairing them off, without
/// counting either one. Give every cup a saucer: if some cups are left with no
/// saucer, there are more cups, and the number left standing is exactly how many
/// more. This is the root of both "the same" and "how many more", and a
/// four-year-old can do it a year before they can subtract -- it is the
/// one-to-one correspondence Piaget watched for, the step that makes the word
/// "equal" mean something you can check rather than a thing you are told.
///
/// The figure is a top row, solid, and a bottom row of its partners. The grid
/// fills row by row, so the top row is always full and the bottom runs out
/// partway: the rightmost columns end up with a solid top and an empty, dashed
/// bottom -- a top with nobody underneath. Count the empty circles and that is
/// the answer, which a non-reader gets by touching each gap. One round of the
/// five matches exactly, nothing left over, so the lesson also shows what "the
/// same" looks like: two rows with every column full.
fn matching(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct gaps, 0 through 4, in a shuffled order so the matched round
    // is not always in the same place. Distinct gaps make every answer
    // different -- which keeps any two rounds from being the same question --
    // and make every figure different too: two rows can only coincide if they
    // share both their width and their filled count, and a different gap forces
    // one or the other to move.
    let gaps = s.order(5); // the values 0..=4, shuffled
    for &g in gaps.iter() {
        let gap = g as i64;
        // The smaller group is at least two, so neither row is a single lonely
        // circle, and the "counted the whole top row" wrong answer (`big`) stays
        // clear of the real one -- big is small + gap, which with small >= 2 is
        // always at least two past the gap itself.
        let small = s.between(2, 4);
        let big = small + gap;
        // Top row full (`big`); bottom row `small` filled and the rest dashed,
        // the missing partners. Row-major fill, so the gaps sit at the end of
        // the bottom row, directly under the unpartnered tops.
        let fig = Visual::Dots {
            rows: 2,
            cols: big as u32,
            lit: (big + small) as u32,
            pair: false,
            struck: 0,
        };
        if gap == 0 {
            rounds.push(Round::numeric(
                s,
                "How many have no partner?",
                Some(fig),
                0,
                &[1, big],
                format!(
                    "None \u{2014} every top circle has one underneath it, so the two rows \
                     are the SAME number: {big} and {big}. That is what matching is for. \
                     When nothing is left over the two groups are equal, and you knew it \
                     without counting either row, only by checking that every one found a \
                     partner."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                "How many have no partner?",
                Some(fig),
                gap,
                &[gap + 1, big],
                format!(
                    "{gap}. Count the empty circles at the end \u{2014} those top ones found \
                     nobody. So the top row has {gap} MORE than the bottom, and you can see \
                     it by matching instead of counting: {big} against {small} leaves {gap} \
                     standing alone. Matching is how you compare two piles a whole year \
                     before you can take one number away from another."
                ),
            ));
        }
    }
    Lesson {
        slug: "matching".into(),
        title: "One each".into(),
        hook: "Give everyone a partner. Who is left with nobody?".into(),
        idea: vec![
            "Two rows of circles, one above the other. Each one on top wants a partner \
             underneath. Go along the columns together: top, bottom, top, bottom."
                .into(),
            "If everybody finds a partner, the two rows are the SAME number \u{2014} and you \
             knew that without counting either of them. If some on top are left with nobody \
             below, there are more on top, and the number left standing is exactly how many \
             more."
                .into(),
            "This is matching, and it comes a whole year before taking away. A child who \
             cannot yet work out eight take five can still line two rows up and SEE that \
             three are left over. Same answer, found by looking instead of by sums \u{2014} \
             and it is where 'equal', 'more' and 'fewer' first mean something real."
                .into(),
        ],
        rounds,
        takeaway: "Pair two groups off. All partnered means the same number; any left over \
                   means that side has more, by exactly the number left standing."
            .into(),
    }
}

/// Adding, as joining two groups and counting them all. The first real
/// addition, and the natural big brother to `one_more_one_less` -- that lesson
/// adds the next single number, this one joins a whole second group.
///
/// The figure is the whole question and needs no reading: a row of circles,
/// some SOLID (the ones already here) and some DASHED (the ones arriving). The
/// dashed circle already means "one on its way" in `one_more_one_less`, so a
/// child who has met that lesson reads this one without a word of English --
/// several dashed circles are simply several on their way. The answer is every
/// circle counted, solid and dashed alike, which a non-reader gets by touching
/// each one. The tempting wrong answer is the count of the solid ones only,
/// stopping before the arriving group -- which is the exact mistake the lesson
/// exists to catch, so it is always offered as a choice.
fn altogether(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct totals, so no two rounds answer the same number -- and
    // because the total is just how many circles there are, two rounds can only
    // draw the same figure if they share a total, which they never do.
    let totals = s.spread(3, 9, 5);
    for &n in totals.iter() {
        // How many are arriving (the dashed ones). Kept to the smaller half so
        // the group already here is the bigger one, which reads as "some, and a
        // few more" rather than the other way about. At least one must arrive,
        // or there is nothing being added.
        let coming = s.between(1, (n / 2).max(1));
        let here = n - coming;
        rounds.push(Round::numeric(
            s,
            "How many altogether?",
            Some(Visual::Dots {
                rows: 1,
                cols: n as u32,
                lit: here as u32,
                pair: false,
                struck: 0,
            }),
            n,
            // `here` is the "I forgot the ones arriving" error; `n + 1` is a
            // plain miscount. Both are always distinct from the answer.
            &[here, n + 1],
            format!(
                "{n}. {here} are already here \u{2014} the solid ones \u{2014} and {coming} \
                 more are on the way, the dashed ones. Count every circle, solid and dashed \
                 together, and you have {n}. That is all adding is: put two groups side by \
                 side and count them all. The slip to watch for is stopping at {here} and \
                 forgetting the ones still coming."
            ),
        ));
    }
    // A last round that is counted rather than chosen. This lesson's claim is
    // that adding IS counting two groups as one, and the honest way to show
    // that is to let the whole row be counted in one sweep -- every circle,
    // no solid-and-dashed distinction, because once they are together there
    // is no distinction left. Chosen for this lesson because counting the lot
    // is literally the move being taught, not because a counting round is
    // generally nicer than a question.
    {
        let n = *totals.last().unwrap_or(&6) + 1;
        rounds.push(Round::count(
            "Now touch every one.",
            Visual::Dots { rows: 1, cols: n as u32, lit: 0, pair: false, struck: 0 },
            format!(
                "{n}. Once the two groups are side by side there is no 'here' and \
                 'coming' any more \u{2014} there is one row, and counting it is the \
                 answer. That is the whole of adding at this stage, and it is why \
                 counting on from the bigger group is a shortcut rather than a \
                 different method: it is this same sweep, started part way along."
            ),
        ));
    }
    Lesson {
        slug: "altogether".into(),
        title: "How many altogether?".into(),
        hook: "Some are here, some are coming. Count them all.".into(),
        idea: vec![
            "Some circles are solid and some are dashed. The solid ones are here already; \
             the dashed ones are on their way. Count every circle \u{2014} both kinds \u{2014} \
             and that is how many there will be altogether."
                .into(),
            "This is the first real adding. Not the next number after one, which is \"one \
             more\", but two whole groups joined into a single pile and counted. A child who \
             can count all the circles is adding, long before they meet the plus sign \u{2014} \
             and the one mistake to head off is stopping at the group that is already there."
                .into(),
        ],
        rounds,
        takeaway: "Adding is putting two groups together and counting them all \u{2014} the \
                   ones here and the ones arriving."
            .into(),
    }
}

/// Taking away, shown as crossing out. Subtraction before the minus sign, and
/// the natural partner to `one_more_one_less` -- that lesson crosses out one,
/// this one crosses out a handful.
///
/// The figure is the whole question: a row of circles, some filled and some
/// crossed out. The crossed-out ones have gone, so the answer is the count of
/// the filled ones -- which a four-year-old who cannot read the prompt can get
/// by touching and counting, exactly the level-1 promise. The cross is the same
/// mark `one_more_one_less` uses for "one gone", so a child who has met that
/// lesson already knows what a crossed-out circle means, without a word of
/// English.
fn take_away(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct amounts LEFT, dealt from one shuffle, so no two rounds leave the
    // same number behind -- which keeps every round a different question (the
    // answer is the count left) and every figure a different picture (the number
    // of filled circles is what changes). The amount TAKEN may repeat; it does
    // not need to be distinct, because a different number left is already a
    // different round. See `Seed::spread`.
    let left = s.spread(2, 6, 5);
    let gone = s.spread(1, 3, 5);
    for i in 0..5 {
        let remaining = left[i];
        let taken = gone[i];
        let total = remaining + taken;
        rounds.push(Round::numeric(
            s,
            "How many are left?",
            // `lit` filled circles come first, then `struck` crossed-out ones
            // fill the rest of the row -- so the row reads left to right as
            // "these are still here, these are gone". One row, so counting the
            // filled ones is a single sweep.
            Some(Visual::Dots {
                rows: 1,
                cols: total as u32,
                lit: remaining as u32,
                pair: false,
                struck: taken as u32,
            }),
            remaining,
            // `total` -- counted everybody, including the gone ones. `taken` --
            // counted the crossed-out ones instead of the filled ones. Both are
            // the mistakes a child actually makes, which is what a distractor is
            // for.
            &[total, taken],
            format!(
                "{remaining}. There were {total}, then {taken} got crossed out and went away \u{2014} \
                 so count only the ones still filled in, and that is {remaining}. Taking away is \
                 just crossing out and counting what is left; the crossed-out ones do not come \
                 back into the count."
            ),
        ));
    }
    Lesson {
        slug: "take-away".into(),
        title: "What is left".into(),
        hook: "Some are crossed out and gone. Count what is left.".into(),
        idea: vec![
            "Some circles are filled in and some are crossed out. The crossed-out ones have \
             been taken away \u{2014} they are gone \u{2014} so just count the ones still filled in."
                .into(),
            "That is the whole of taking away: start with a group, cross some out, and see what \
             is left. A child who can count the filled circles is already subtracting, long \
             before a minus sign means anything \u{2014} and the counting is what teaches it."
                .into(),
        ],
        rounds,
        takeaway: "Cross some out, then count what is still filled in. That is taking away.".into(),
    }
}

/// A whole thing cut into equal pieces, with some coloured. The first fraction,
/// years before the word -- and the first time an amount is "some of one thing"
/// rather than a heap of separate things.
///
/// The figure is the whole question: a circle cut into `total` fair pieces with
/// `shaded` of them coloured in, so the answer is the count of the coloured
/// pieces -- which a four-year-old who cannot read the prompt gets by touching
/// each coloured slice in turn, exactly the level-1 promise. The pie is the only
/// figure here that is one thing divided rather than many things gathered, which
/// is the whole point: it is where "part of a whole" starts, and where sharing a
/// cake and `three quarters` both come from later.
fn pieces(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct coloured-counts, dealt from one shuffle, so no two rounds
    // colour the same number of pieces -- which makes every answer distinct and,
    // since the coloured count is what the figure shows, every figure distinct
    // too. The whole (`total`) is grown a little past the coloured count so there
    // is always at least one empty piece to see the colouring against, and it is
    // varied round to round so the child sees the whole itself can change. See
    // `Seed::spread`.
    let shadeds = s.spread(1, 5, 5);
    for (i, &shaded) in shadeds.iter().enumerate() {
        // One or two empty pieces, alternating, so the circle is never all
        // coloured (which would hide that it is cut up at all) and the number of
        // pieces visibly changes between rounds.
        let gap = 1 + (i % 2) as i64;
        let total = shaded + gap;
        rounds.push(Round::numeric(
            s,
            "How many are coloured?",
            Some(Visual::Pie { total: total as u32, shaded: shaded as u32 }),
            shaded,
            // `total` -- counted every piece, not only the coloured ones. One
            // more -- the off-by-one of counting round a circle. Both are the
            // real mistakes.
            &[total, shaded + 1],
            format!(
                "{shaded}. Touch each coloured piece as you count it. The circle is one whole \
                 thing cut into {total} fair, equal pieces and {shaded} of them are coloured \u{2014} \
                 that is what a fraction is, long before the word: some of a thing that has been \
                 cut into equal parts. It is the same idea as sharing a cake so everyone gets a \
                 fair slice."
            ),
        ));
    }
    Lesson {
        slug: "pieces".into(),
        title: "Count the pieces".into(),
        hook: "A cake cut into fair pieces. Count the coloured ones.".into(),
        idea: vec![
            "A circle cut into equal pieces, like a cake. Count only the coloured ones, \
             touching each as you go, and say the number you land on."
                .into(),
            "This is the first fraction, years before the word. Every other picture here \
             gathers separate things \u{2014} dots, bars; this one takes a single whole and cuts \
             it into fair, equal parts. Counting the coloured pieces now is what makes \
             'three quarters' mean something real later, and it is exactly the idea of \
             sharing a cake so everybody gets a fair slice."
                .into(),
        ],
        rounds,
        takeaway: "A whole thing cut into equal pieces \u{2014} count the coloured ones.".into(),
    }
}

/// Numbers live on a line, and a number is how far along you have hopped from
/// zero. The first time an amount is a DISTANCE rather than a pile, and the only
/// level-1 lesson that uses the number line \u{2014} the picture that `below_zero`,
/// the ruler and the thermometer all grow out of later.
///
/// The figure is the whole question: a line of evenly spaced stones with a grey
/// dot sitting on zero and a bright dot further along, and the answer is the
/// number of HOPS between them \u{2014} which a four-year-old who cannot read gets
/// by putting a finger on zero and jumping stone to stone, counting each jump.
/// The tempting wrong answer is the number of STONES, which is always one more
/// than the hops because zero is a stone you start on but never jump to; that
/// off-by-one is the whole reason the number line is worth drawing, so it is
/// always offered as a choice.
fn hops(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct landing places from one shuffle, so no two rounds put the
    // bright dot on the same stone -- which keeps every figure different and
    // every answer (the hop count, which is just that place) distinct. See
    // `Seed::spread`.
    let places = s.spread(2, 8, 5);
    for &n in places.iter() {
        // The line runs one stone past the landing place, so the bright dot is
        // never jammed against the end and there is always a stone beyond it to
        // not hop to.
        let top = n + 1;
        let marks = vec![
            Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
            Mark { at: n as f64, label: "?".into(), tone: Tone::Key },
        ];
        // A FILL round since 2027-01-02, where it used to be four buttons. The
        // bright dot is ALREADY a "?" gap on the line -- the figure was drawn
        // for this -- so instead of reading the number off and picking an
        // abstract button, the child drops the numeral tile straight onto the
        // dot, naming the place. That is "fill in the missing part", the gesture
        // the owner's four-year-old reaches for, and the teaching is unchanged:
        // you still count the hops to the dot, you just say the answer by
        // putting it where it belongs. Placing cannot serve this lesson the way
        // it serves `counting_on` -- there the landing is hidden and found, here
        // the dot is drawn and NAMED -- which is why the gesture is fill.
        // `Round::fill` reads the answer off the gap's position (`n`), so the
        // tile that fits is the number the dot sits on and the offered tiles
        // cannot disagree with the picture. `n + 1` counted the stones instead
        // of the hops -- zero is a stone too, so there is always one more stone
        // than hop -- and `(n - 1).max(1)` is a plain miscount; both stay clear
        // of the answer, and all three are distinct for every `n` in range.
        rounds.push(Round::fill(
            s,
            "How many hops?",
            Visual::Line { from: 0.0, to: top as f64, step: 1.0, marks },
            &[n, n + 1, (n - 1).max(1)],
            format!(
                "{n}. Put a finger on the grey zero and hop along to the bright dot, \
                 counting each JUMP \u{2014} not each stone. There is always one more stone \
                 than hop, because zero is a stone you start on but never jump to. And \
                 where the bright dot lands IS its number: {n} is simply {n} hops from \
                 zero. That is the whole of a number line \u{2014} a number is how far along \
                 it sits."
            ),
        ));
    }
    Lesson {
        slug: "hops".into(),
        title: "Hopping along the line".into(),
        hook: "A number is how far along the line it sits. Count the hops.".into(),
        idea: vec![
            "A line of stones. A grey dot sits on zero and a bright dot sits further \
             along. Put a finger on zero and hop stone to stone until you reach the \
             bright one, counting each jump out loud."
                .into(),
            "This is a new idea, and a big one: a number as a PLACE, not a pile. Every \
             number so far has been a heap of things to count. Here it is a spot on a \
             line, and the number tells you how far from zero that spot is. Count the \
             hops, not the stones \u{2014} zero is a stone you start on, so there is always \
             one more stone than hop. The number line is the picture hiding inside a \
             ruler, a thermometer and every measurement there will ever be."
                .into(),
        ],
        rounds,
        takeaway: "A number is how far along the line it sits \u{2014} count the hops from \
                   zero, not the stones."
            .into(),
    }
}

/// Numbers come in a fixed order, and every one has its own place in it -- so a
/// number is known by its NEIGHBOURS, not only by counting all the way up to it
/// from one. This is the first step past reciting the count song: a child can
/// sing "one two three four five" in order and still not know, shown 3 4 _ 6 7,
/// that the gap can only be five.
///
/// Distinct from `one_more_one_less`, which asks the successor of a single
/// number drawn as dots; here the whole run sits on the line and the question is
/// which number the empty place belongs to -- ordinal position, the idea the
/// level-2 `patterns` lesson later generalises to jumps bigger than one. And
/// distinct from `hops`, which reads the line as DISTANCE from zero; this reads
/// it as ORDER, which number comes where.
///
/// The figure is the whole question and needs no reading: a short run of
/// counting numbers sits along the line, each on its own tick, and one place is
/// a bright "?" rather than a number. A non-reader runs a finger along the run
/// -- "three, four, ...?" -- and the order itself says the answer. The two
/// distractors are the numbers either side of the gap, both already drawn on the
/// line, so a child who grabs a neighbour instead of the missing one is gently
/// caught.
fn number_track(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct missing numbers from one shuffle, so no two rounds hide the
    // same number -- which makes every answer distinct and, since the hidden
    // number is the one drawn as "?", every figure distinct too. The range keeps
    // a neighbour on each side inside one to ten, so both distractors are real
    // numbers. See `Seed::spread`.
    let missing = s.spread(3, 8, 5);
    // A gap position per round, shuffled, so the empty place is sometimes in the
    // middle (which number goes BETWEEN) and sometimes at an end (which comes
    // NEXT, or BEFORE) -- the same ordering asked from both sides.
    let spots = s.order(5);
    for i in 0..5 {
        let m = missing[i];
        // A window of five consecutive numbers with `m` at position `spots[i]`,
        // slid back inside one to ten so the run never leaves the line.
        let lo = (m - spots[i] as i64).clamp(1, 6);
        let hi = lo + 4;
        let marks: Vec<Mark> = (lo..=hi)
            .map(|x| Mark {
                at: x as f64,
                label: if x == m { "?".into() } else { x.to_string() },
                tone: if x == m { Tone::Key } else { Tone::Subject },
            })
            .collect();
        rounds.push(Round::fill(
            s,
            "Which number is missing?",
            // A fill round (2026-12-28), where it used to be four buttons. The
            // owner asked for the shapes his four-year-old actually reaches for
            // -- *"fil in the missing part kind of thing"* -- and named this
            // lesson's own before-and-after: the row of numbers has one empty
            // place, and instead of picking an abstract button you touch a tile
            // and watch it drop into the hole. The figure is unchanged; the gap
            // is still the `?` mark, so `Round::fill` reads the answer straight
            // off it and cannot ask for a number the line does not hold.
            Visual::Line { from: (lo - 1) as f64, to: (hi + 1) as f64, step: 1.0, marks },
            // The gap's own number and its two neighbours, both already on the
            // line -- the mistake a child actually makes (grabbing the number
            // next to the hole) rather than an arbitrary wrong one.
            &[m - 1, m, m + 1],
            format!(
                "{m}. The counting numbers go in one fixed order along the line, and each has \
                 its own place: {} comes just before {m} and {} just after, so the empty spot \
                 can only be {m}. Knowing a number by the ones either side of it \u{2014} not by \
                 counting all the way up from one \u{2014} is what the count song turns into.",
                m - 1,
                m + 1
            ),
        ));
    }
    // A sixth round, and the first placing round on the site (2026-12-28). The
    // other five ask which number is missing and offer three to pick from, so
    // a child who cannot read a numeral can still be right by elimination --
    // which is exactly the hole in asking an ordering question with buttons.
    // Here the whole line is labelled and there is nothing to eliminate: you
    // have to FIND it. That is the lesson's own claim ("each number has its
    // own place") asked in the only way that can actually test it.
    //
    // The target is one the five rounds have not already hidden, so the figure
    // and the asking are both new, and it is kept off the ends where it could
    // be found by "the last one" rather than by reading it.
    let target = (3..=8).find(|t| !missing.contains(t)).unwrap_or(5);
    rounds.push(Round::place(
        format!("Put your finger on {target}."),
        Visual::Line {
            from: 0.0,
            to: 11.0,
            step: 1.0,
            // EVERY number in the same tone, and the first draft had the
            // target in `Subject` against `Quiet` for the rest. It looked
            // handsome and it gave the answer away: the one blue bead on a
            // line of grey ones can be found by a child who cannot read a
            // single numeral, which is precisely the shortcut this round
            // exists to close. A placing round must make the reader read.
            marks: (1..=10)
                .map(|x| Mark { at: x as f64, label: x.to_string(), tone: Tone::Subject })
                .collect(),
        },
        target as f64,
        format!(
            "{target} sits between {} and {} \u{2014} always, on every number line there has \
             ever been. That is what the line is for: it does not just say which numbers exist, \
             it says where each one LIVES. Once you can find a number without counting up to it \
             from one, you can start jumping about on the line, and that is how adding and \
             taking away get quick.",
            target - 1,
            target + 1
        ),
    ));
    Lesson {
        slug: "number-track".into(),
        title: "The missing number".into(),
        hook: "The counting numbers go in order. Which one fell out?".into(),
        idea: vec![
            "A row of counting numbers sits along the line, in order, and one place is an \
             empty question mark. Run a finger along them \u{2014} three, four, and then? \u{2014} \
             and the order itself tells you which number belongs in the gap."
                .into(),
            "This is a real step past reciting \"one two three four five\". A child can sing the \
             numbers in order and still not know, shown 3 4 _ 6 7, that only five fits the gap. \
             Knowing a number by its NEIGHBOURS \u{2014} what comes just before and just after, \
             without counting up from one every time \u{2014} is where the count song finally \
             becomes counting, and it is what a ruler, a clock face and every number line lean \
             on."
                .into(),
        ],
        rounds,
        takeaway: "Every counting number has a fixed place in the order \u{2014} known by the \
                   one just before it and the one just after, not by starting again from one."
            .into(),
    }
}

/// Finding where a number lives on the line -- number sense, not numeral
/// reading. `number_track` draws a numeral on every stone and asks which one
/// fell out, and even its placing round labels all eleven, so a reader finds
/// the answer by reading it off a tick. Here the line is labelled only at its
/// LANDMARKS -- nought, the halfway ten, the fives, the end -- and the stones
/// between carry no numerals at all. So the answer cannot be read; it has to be
/// COUNTED to, from zero or from the nearest landmark, which is the whole of
/// early number sense: a number is not a word, it is a distance from the start.
/// The gesture is placing, which says "I think it is HERE" in the one way a
/// non-reader can, and `Round::place` refuses any target the line does not draw
/// a stone for -- so a question can never ask for a place that is not there.
fn on_the_line(s: &mut Seed) -> Lesson {
    // Six lines, each a different length or a different set of landmarks, so
    // every figure differs and the level-1 rule that no two rounds may share a
    // picture holds BY CONSTRUCTION: the target is drawn fresh each day (and
    // each practise attempt), but it never changes which line is drawn, so the
    // figures cannot collide however the dice fall. The landmarks grow from just
    // the two ends, to the ends plus a middle, to every five -- which is the
    // order a child actually learns to lean on them.
    let cfgs: [(i64, i64, &[i64]); 6] = [
        (0, 10, &[0, 10]),
        (0, 10, &[0, 5, 10]),
        (0, 12, &[0, 12]),
        (0, 12, &[0, 6, 12]),
        (0, 15, &[0, 5, 10, 15]),
        (0, 20, &[0, 10, 20]),
    ];
    let mut rounds = Vec::new();
    for (from, to, landmarks) in cfgs.iter() {
        // Interior stones only, and never a landmark -- otherwise the answer
        // would be written in plain numerals beside the very stone the child is
        // meant to find, which is the giveaway the labelled line has and this
        // one exists to remove.
        let candidates: Vec<i64> =
            ((from + 1)..*to).filter(|x| !landmarks.contains(x)).collect();
        let target = s.pick(&candidates);
        let marks: Vec<Mark> = landmarks
            .iter()
            .map(|&m| Mark { at: m as f64, label: m.to_string(), tone: Tone::Other })
            .collect();
        // The nearest landmark at or below the target, so the explanation can
        // tell the child where to count FROM rather than always from zero --
        // which is the skill the landmarks are there to teach.
        let base = landmarks.iter().copied().filter(|&m| m <= target).max().unwrap();
        let why = if base == 0 {
            format!(
                "Count the stones from the start: one, two, and on until you reach {target}. \
                 The numbers are left off the middle stones on purpose \u{2014} a number is \
                 really just how far along you have walked from nought, and counting those \
                 steps is how you find where it lives."
            )
        } else {
            format!(
                "You need not count all the way from nought. {base} is marked, so begin there \
                 and count on: from {base}, {} more {} lands you on {target}. Leaning on a \
                 landmark you already know \u{2014} the halfway ten, the fives \u{2014} is what \
                 turns counting on the line from a slow walk into a quick hop.",
                target - base,
                if target - base == 1 { "stone" } else { "stones" }
            )
        };
        rounds.push(Round::place(
            format!("Put your finger on {target}."),
            Visual::Line { from: *from as f64, to: *to as f64, step: 1.0, marks },
            target as f64,
            why,
        ));
    }
    Lesson {
        slug: "on-the-line".into(),
        title: "Where does it go?".into(),
        hook: "A number is a place on the line. Find it by counting the stones up to it.".into(),
        idea: vec![
            "Every counting number has its own place along the line, a fixed number of steps \
             from the start. Finding that place \u{2014} with no numeral written on the stone to \
             read \u{2014} is what it means to really know how big a number is, rather than just \
             to say its name in the right order."
                .into(),
            "The marked numbers are landmarks. Nought is the start, the ten sits halfway to \
             twenty, and the fives break the walk into easy hops. Once a child counts on from \
             the nearest landmark instead of starting again from one every single time, the \
             line stops being a row to recite and becomes a place they can find their way \
             around \u{2014} which, underneath, is all a ruler, a thermometer and a clock face \
             really are."
                .into(),
        ],
        rounds,
        takeaway: "A number is a distance from nought. Count the stones up to it, leaning on \
                   the landmarks you know \u{2014} nought, five, ten \u{2014} so you need not \
                   start from one each time."
            .into(),
    }
}

/// Counting in twos -- the first time counting speeds up, and the step the two
/// times table, even numbers and counting by fives and tens all grow out of.
/// Distinct from `partners`, which uses the same paired picture to ask who is
/// left ALONE (odd and even); here nobody is left over, and the question is how
/// many there are ALTOGETHER when you count the pairs two at a time.
///
/// The figure is the whole question: `k` pairs of dots, one above the other,
/// each pair joined by a line -- so a non-reader counts "two, four, six" along
/// the columns, and a child who does not yet trust that can still touch every
/// dot and count by ones, landing on the same answer. That fallback is the
/// level-1 promise: no round is ever unwinnable.
fn count_in_twos(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct pair-counts from one shuffle, so no two rounds show the same
    // number of columns -- which makes every figure different and every answer
    // (twice the columns) distinct. See `Seed::spread`.
    let pairs = s.spread(2, 7, 5);
    for &k in pairs.iter() {
        let total = 2 * k;
        rounds.push(Round::numeric(
            s,
            "Count in twos. How many?",
            // Two rows of `k`, filled column by column so every column is a
            // complete pair joined by a line -- the picture of "two, four, six".
            Some(Visual::Dots { rows: 2, cols: k as u32, lit: total as u32, pair: true, struck: 0 }),
            total,
            // `k` counted the PAIRS and forgot each is two; `total - 2` lost a
            // pair along the way. Both are the real slips, and both stay clear
            // of the answer.
            &[k, total - 2],
            format!(
                "{total}. Go along the columns saying two, four, six \u{2014} each column is a \
                 pair, so each one adds two, not one. There are {k} pairs, and {k} twos make \
                 {total}. If you lose your place, touch every dot and count by ones instead; \
                 you land on {total} either way, and that is the whole point \u{2014} counting \
                 in twos is a faster way to do the same sum, not a different one."
            ),
        ));
    }
    Lesson {
        slug: "count-in-twos".into(),
        title: "Count in twos".into(),
        hook: "Two, four, six. Counting gets faster when you count in pairs.".into(),
        idea: vec![
            "The dots come in pairs, one above the other, joined by a line. Instead of \
             counting them one by one, go along the pairs: two, four, six, eight."
                .into(),
            "This is the first time counting speeds up. Each pair is two, so each step adds \
             two instead of one, and the number of pairs doubled is the total. It is the \
             ground the two times table stands on, and the same move behind even numbers and \
             counting by fives and tens later. If you ever lose track, touch every dot and \
             count by ones \u{2014} you get the same answer, which is exactly why twos is a \
             shortcut and not a new thing to learn."
                .into(),
        ],
        rounds,
        takeaway: "Each pair is two, so count two, four, six \u{2014} a faster way to reach \
                   the same total."
            .into(),
    }
}

/// Counting in twos, laid out on the number line (new 2026-12-31). `count-in-twos`
/// does the twos as a picture -- pairs of dots you count along -- and this does
/// the same count as POSITIONS, one of them hidden, to be filled in.
///
/// It is its own lesson rather than a round inside `count-in-twos` because the
/// idea is a different one: not "how many dots are there" but "where does the
/// twos count LAND". Each hop is two, so the count only ever stops on the even
/// numbers and jumps straight over the odd ones in between -- which is why the
/// wrong tiles are `m - 1` and `m + 1`, the two odds the hop skips. That is the
/// first glimpse of a scale that does not print every number (a clock's
/// five-minute marks, a ruler's centimetres), and it is read by knowing the
/// step, not by counting up from one.
///
/// A fill round, not four buttons: the owner watched his four-year-old tap one
/// of four whatever the lesson was and asked for the gesture he actually reaches
/// for -- "fil in the missing part". Same machinery `number-track` and
/// `multiples` use, so the tiles are the right size for a small finger; no new
/// figure kind. The level-1 promise holds -- a child who does not trust the
/// pattern can count the stops along the line from the start and land on the
/// empty one.
fn count_on_in_twos(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct step-counts `k`, so every hidden even `2k` -- and so every
    // figure and every answer -- is different. See `Seed::spread`.
    let steps = s.spread(2, 9, 5);
    // Where in the window the hidden stop sits, shuffled, so the gap is
    // sometimes in the middle (which stop is BETWEEN) and sometimes at an end
    // (which comes NEXT) -- the same count asked from both sides.
    let spots = s.order(5);
    for i in 0..5 {
        let k = steps[i];
        let m = 2 * k; // the hidden even number
        // A window of five consecutive stops of the twos count, with `k` at
        // position `spots[i]`, slid so the stops stay a sensible size. The clamp
        // can only move the gap, never push `k` outside the window.
        let lo_k = (k - spots[i] as i64).clamp(1, 5);
        let hi_k = lo_k + 4;
        let marks: Vec<Mark> = (lo_k..=hi_k)
            .map(|idx| {
                let v = 2 * idx;
                Mark {
                    at: v as f64,
                    label: if idx == k { "?".into() } else { v.to_string() },
                    tone: if idx == k { Tone::Key } else { Tone::Subject },
                }
            })
            .collect();
        rounds.push(Round::fill(
            s,
            "Which number is missing?",
            // A line stepping by two, one stop below and one above the window so
            // the row is not cut off at the ends. The hidden stop is the `?`
            // mark, so `Round::fill` reads the answer straight off the figure.
            Visual::Line { from: (2 * lo_k - 2) as f64, to: (2 * hi_k + 2) as f64, step: 2.0, marks },
            // The hidden even, and the two ODD numbers either side of it -- the
            // ones the twos count hops over. Grabbing the number next door is the
            // mistake a child actually makes, and the `why` sends them to see it
            // is a number this count never lands on.
            &[m, m - 1, m + 1],
            format!(
                "{m}. Counting in twos hops two at a time, so after {} it lands on {m}, never on \
                 {} or {} \u{2014} those are the odd numbers in between that the twos count jumps \
                 straight over. If you lose your place, say it along the line from the start: \
                 two, four, six, and the empty stop can only be {m}.",
                m - 2,
                m - 1,
                m + 1
            ),
        ));
    }
    Lesson {
        slug: "count-on-in-twos".into(),
        title: "The twos on the line".into(),
        hook: "Two, four, six \u{2014} which stop did the count hop over?".into(),
        idea: vec![
            "The numbers on this line go up in twos: 2, 4, 6, 8. One stop is covered up. Say \
             the twos out loud along the line and the missing one is the next number you reach."
                .into(),
            "This is counting in twos from the dots lesson, now drawn as places on the line. \
             Each hop is two, so the count only ever lands on the even numbers \u{2014} the odd \
             ones in between are the stops it jumps straight over. Reading a line by its step, \
             instead of counting up from one every time, is exactly how a clock's five-minute \
             marks and a ruler's centimetres get read later: a scale does not have to show \
             every number to be read."
                .into(),
        ],
        rounds,
        takeaway: "Counting in twos hops two along the line each time, landing only on the even \
                   numbers and skipping the odd ones between."
            .into(),
    }
}

/// Counting BACK in twos, laid out on the number line (new 2026-12-31). The
/// downward twin of `count-on-in-twos`, and a separate skill rather than the same
/// one read right-to-left: nearly every child can sing the twos going up long
/// before they can say them coming down, exactly as `count-back` is its own
/// lesson beside counting on by ones. This is the pair of that pair -- twos, not
/// ones -- and it is the counting that every "take two away" and every even
/// subtraction is really made of.
///
/// The known stops are the three HIGHEST numbers and the gap is the next one
/// DOWN, so the figure reads as a descent (unlike `count-on-in-twos`, whose gap
/// floats anywhere in the window). Each hop down is two, so the count lands only
/// on the even numbers and steps over the odd ones -- which is why `next + 1`,
/// the odd number just above the gap, is offered as a tile that does not fit.
///
/// A fill round, not four buttons: the gesture the owner's four-year-old actually
/// reaches for. Same machinery `number-track`, `count-back` and `count-on-in-twos`
/// use, so no new figure kind and the tiles are sized for a small finger. The
/// level-1 promise holds -- a child who does not trust the pattern can count the
/// stops along the line and land on the empty one.
fn count_back_in_twos(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct step-counts `k`, so every top `2k` -- and so every figure and
    // every answer -- is different. `k` starts at 4 so the gap (`2k - 6`) never
    // falls below 2: a four-year-old meets no negative here, that waits for
    // `below_zero` at level 3. See `Seed::spread`.
    let steps = s.spread(4, 9, 5);
    for &k in steps.iter() {
        let top = 2 * k;
        let next = top - 6; // three hops of two below the top -- the bright gap
        // The three highest stops written in, the next one down left blank, so
        // the eye runs downward into the gap.
        let marks = vec![
            Mark { at: top as f64, label: top.to_string(), tone: Tone::Quiet },
            Mark { at: (top - 2) as f64, label: (top - 2).to_string(), tone: Tone::Subject },
            Mark { at: (top - 4) as f64, label: (top - 4).to_string(), tone: Tone::Subject },
            Mark { at: next as f64, label: "?".into(), tone: Tone::Key },
        ];
        rounds.push(Round::fill(
            s,
            "Count back in twos. Next?",
            // A line stepping by two, one stop below the gap and one above the top
            // so the row is not cut off at its ends. The hidden stop is the `?`
            // mark, so `Round::fill` reads the answer straight off the figure.
            Visual::Line { from: (next - 2) as f64, to: (top + 2) as f64, step: 2.0, marks },
            // `next + 1` is the odd number the twos count hops over on the way
            // down; `next - 2` took one hop too many. Both are the real slips, and
            // both stay clear of the answer.
            &[next, next + 1, next - 2],
            format!(
                "{next}. Going down, each hop takes away two, so after {} the count lands on \
                 {next}, never on {} -- that odd number is one the twos jump straight over. If \
                 you lose your place, put a finger on {} and hop two stones to the left; where it \
                 lands is the answer. Counting down in twos is what taking two away again and \
                 again really is.",
                top - 4,
                next + 1,
                top - 4
            ),
        ));
    }
    Lesson {
        slug: "count-back-in-twos".into(),
        title: "The twos, going down".into(),
        hook: "Eight, six, four... which stop comes next going down?".into(),
        idea: vec![
            "The numbers on this line go DOWN in twos: 8, 6, 4. One stop is covered up. Say the \
             twos backwards along the line and the missing one is the next number you reach."
                .into(),
            "Counting down in twos is its own skill, and a harder one than counting up -- the \
             up-song is the one every child learns first. It is worth practising out loud, \
             because every 'take two away' and every even number counted backwards is made of \
             it. Each hop is two, so the count only ever lands on the even numbers and skips the \
             odd ones in between, just as counting UP in twos did; this is the same ladder, \
             climbed down instead of up."
                .into(),
        ],
        rounds,
        takeaway: "Going down in twos, each hop takes away two and lands on the next even number \
                   -- one hop of two to the left on the line."
            .into(),
    }
}

/// Counting in threes -- three, six, nine -- the awkward middle child of the
/// skip-count family, and worth its own lesson precisely because it is awkward.
///
/// Twos have a pair and fives have a hand: the body does the counting, and a
/// child can lean on fingers without ever really trusting the group. Threes
/// have no such crutch -- three is the first step that does not line up with a
/// hand or a pair -- so this is the lesson where a child has to count the GROUPS
/// themselves, which is the thing skip-counting is actually for. It is also the
/// counting under the three times table and under sharing into threes.
///
/// The figure is the whole question: `k` columns of three, a solid block, so a
/// non-reader counts "three, six, nine" along the columns. A child who does not
/// yet trust the three can still touch every dot and count by ones, landing on
/// the same total -- the level-1 promise that no round is ever unwinnable.
fn count_in_threes(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct column-counts from one shuffle, so no two rounds show the same
    // number of columns -- every figure different, every answer (three times
    // the columns) distinct. See `Seed::spread`.
    let groups = s.spread(2, 7, 5);
    for &k in groups.iter() {
        let total = 3 * k;
        rounds.push(Round::numeric(
            s,
            "Count in threes. How many?",
            // Three rows of `k`: the grid fills solid, so every column is a
            // complete three and counting the columns is counting in threes.
            Some(Visual::Dots { rows: 3, cols: k as u32, lit: total as u32, pair: false, struck: 0 }),
            total,
            // `k` counted the COLUMNS and forgot each is three; `total - 3` lost
            // a whole column along the way. Both are the real slips, and both
            // stay clear of the answer.
            &[k, total - 3],
            format!(
                "{total}. Go along the columns saying three, six, nine \u{2014} each column is \
                 three dots, so each one adds three, not one. There are {k} columns, and {k} \
                 threes make {total}. Threes are trickier than twos or fives because there is \
                 no pair and no hand to lean on, so you really do have to count the groups \u{2014} \
                 but if you lose your place, touch every dot and count by ones, and you land \
                 on {total} either way."
            ),
        ));
    }
    Lesson {
        slug: "count-in-threes".into(),
        title: "Count in threes".into(),
        hook: "Three, six, nine. The first count with no fingers to lean on.".into(),
        idea: vec![
            "The dots stand in columns of three. Instead of counting them one by one, go \
             along the columns: three, six, nine, twelve."
                .into(),
            "Threes are the hard one, and that is the point of meeting them. Twos come in \
             pairs and fives come as a hand, so the body half-counts for you; three fits \
             neither, so you have to trust the group and count the columns yourself. That is \
             the real skill hiding in all skip-counting \u{2014} and it is the counting under \
             the three times table and under sharing a pile into threes. If you ever lose \
             track, touch every dot and count by ones; threes is only a faster road to the \
             same total, never a different one."
                .into(),
        ],
        rounds,
        takeaway: "Each column is three, so count three, six, nine \u{2014} and with threes you \
                   really must count the groups, because there is no pair or hand to help."
            .into(),
    }
}

/// Counting in fives -- five, ten, fifteen -- the skip-count behind telling the
/// time, counting coins and tally marks, and the natural big brother to
/// `count_in_twos`. Distinct from it in both the step and the picture: there
/// each column was a PAIR worth two; here each ROW is a hand of five fingers
/// worth five, so a non-reader counts "five, ten, fifteen" down the hands.
///
/// The figure is the whole question: `k` rows of five dots, every row a full
/// hand, filled row by row. A child who does not yet trust fives can still
/// touch every dot and count by ones, landing on the same total -- the level-1
/// promise that no round is ever unwinnable.
fn count_in_fives(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct hand-counts from one shuffle, so no two rounds show the same
    // number of rows -- which makes every figure different and every answer
    // (five times the rows) distinct. See `Seed::spread`.
    let hands = s.spread(2, 6, 5);
    for &k in hands.iter() {
        let total = 5 * k;
        rounds.push(Round::numeric(
            s,
            "Count in fives. How many?",
            // `k` rows of five, filled row by row so every row is a complete
            // hand of five -- the picture of "five, ten, fifteen".
            Some(Visual::Dots { rows: k as u32, cols: 5, lit: total as u32, pair: false, struck: 0 }),
            total,
            // `k` counted the HANDS and forgot each is five; `total - 5` lost a
            // whole hand along the way. Both are the real slips, and both stay
            // clear of the answer.
            &[k, total - 5],
            format!(
                "{total}. Go down the rows saying five, ten, fifteen \u{2014} each row is a \
                 hand of five fingers, so each one adds five, not one. There are {k} hands, \
                 and {k} fives make {total}. If you lose your place, touch every dot and \
                 count by ones instead; you land on {total} either way, and that is the \
                 whole point \u{2014} counting in fives is a faster way to do the same sum, \
                 not a different one."
            ),
        ));
    }
    Lesson {
        slug: "count-in-fives".into(),
        title: "Count in fives".into(),
        hook: "Five, ten, fifteen. A hand at a time, counting gets faster still.".into(),
        idea: vec![
            "The dots come in rows of five, each row a whole hand of fingers. Instead of \
             counting them one by one, go down the hands: five, ten, fifteen, twenty."
                .into(),
            "This is counting in fives, the big brother of counting in twos. Each hand is \
             five, so each step adds five instead of one, and the number of hands counted \
             in fives is the total. It is the counting hiding inside a clock face, a \
             handful of coins and a row of tally marks \u{2014} and if you ever lose track, \
             touch every dot and count by ones, because fives is only a shortcut to the \
             same answer, never a different one."
                .into(),
        ],
        rounds,
        takeaway: "Each hand is five, so count five, ten, fifteen \u{2014} a faster way to \
                   reach the same total."
            .into(),
    }
}

/// Counting in fours -- four, eight, twelve -- the step the skip-count family
/// was missing, and the one that matters most for what comes next. Twos, threes,
/// fives and tens were all here; fours were the hole, which is odd, because a
/// four is the first group a child meets that is itself made of groups: a four
/// is two twos. That is exactly the move `double_to_multiply` and `near_doubles`
/// lean on at level 2 (4 x c is 2 x c counted twice), so the counting under
/// those facts was being asked for before it had ever been taught on its own.
///
/// Distinct from its siblings in step and picture: each COLUMN is a four, drawn
/// as a pair of pairs so the "two twos" is visible, and a non-reader counts
/// "four, eight, twelve" along the columns. It OPENS by counting (new 2026-12-31,
/// the house move now): touch every dot in the smallest block and the number
/// landed on IS four times the columns, so the fact starts as something done
/// with a finger. A child who does not yet trust the four can always fall back
/// to touching every dot and counting by ones, landing on the same total -- the
/// level-1 promise that no round is ever unwinnable.
fn count_in_fours(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct column-counts from one shuffle, so no two rounds show the same
    // number of columns -- every figure different, every answer (four times the
    // columns) distinct. See `Seed::spread`.
    let mut groups = s.spread(2, 6, 5);
    // The smallest column-count is pulled to the front so the OPENING count is
    // the gentlest (two columns is eight dots); the rest keep their order, so
    // every figure and answer stays distinct.
    let smallest = (0..5).min_by_key(|&k| groups[k]).unwrap();
    groups.swap(0, smallest);
    for (i, &k) in groups.iter().enumerate() {
        let total = 4 * k;
        // Four rows of `k`: the grid fills solid, so every column is a complete
        // four -- a pair of pairs -- and counting the columns is counting in
        // fours.
        let fig = Visual::Dots { rows: 4, cols: k as u32, lit: total as u32, pair: false, struck: 0 };
        if i == 0 {
            rounds.push(Round::count(
                "Touch every dot. Count them all.",
                fig,
                format!(
                    "{total}. Four rows, {k} in each, so {k} columns of four: four, eight, twelve \
                     along the columns. Each column is a four, and a four is two twos stacked -- \
                     count the top pair and the bottom pair and you have doubled a double. You \
                     touched every one here; the rounds below ask you to count the columns in \
                     fours instead, which lands on the very same total by a shorter road."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                "Count in fours. How many?",
                Some(fig),
                total,
                // `k` counted the COLUMNS and forgot each is four; `total - 4`
                // lost a whole column along the way. Both are the real slips, and
                // both stay clear of the answer.
                &[k, total - 4],
                format!(
                    "{total}. Go along the columns saying four, eight, twelve \u{2014} each column \
                     is four dots, so each one adds four, not one. There are {k} columns, and {k} \
                     fours make {total}. A four is two twos, so if fours feel hard, count the \
                     column in twos first (two, four) and then along: it is the same total either \
                     way, which is the whole point of a shortcut."
                ),
            ));
        }
    }
    Lesson {
        slug: "count-in-fours".into(),
        title: "Count in fours".into(),
        hook: "Four, eight, twelve. A four is two twos \u{2014} so this is doubling a double.".into(),
        idea: vec![
            "The dots stand in columns of four. Instead of counting them one by one, go along \
             the columns: four, eight, twelve, sixteen."
                .into(),
            "Fours are the step hiding under the four times table, and they are special because \
             a four is itself two twos. So counting in fours is doubling a double: a column is a \
             pair on top of a pair, and each step adds that whole four. This is the counting that \
             the harder times-table tricks lean on \u{2014} knowing 2 \u{00D7} 6 is 12 and then that \
             4 \u{00D7} 6 is just that again, 24. If you ever lose track, touch every dot and count \
             by ones; fours is only a faster road to the same total, never a different one."
                .into(),
        ],
        rounds,
        takeaway: "Each column is four, and a four is two twos \u{2014} so count four, eight, \
                   twelve, the same as doubling your twos."
            .into(),
    }
}

/// Counting in tens -- ten, twenty, thirty -- the last and biggest step of the
/// skip-count family, and the one that reaches all the way to a hundred without
/// ever counting past ten. `count_in_twos` joined dots in pairs and
/// `count_in_fives` gathered them into hands; here each ROW is a full ten, so a
/// non-reader counts "ten, twenty, thirty" down the rows and lands on a big
/// number by taking only a few steps.
///
/// Distinct from both its little brothers in step and picture, and distinct from
/// `teen_numbers` -- which trusts ONE ten and counts the ones on top of it --
/// and from `multiply_by_ten` at level 3, which needs reading and names the
/// place-value rule. Here there is no notation and no rule: only whole tens you
/// can see, counted. It is the counting that place value will later stand on,
/// met years before the digits that write it down.
///
/// The figure is the whole question: `k` rows of ten dots, every row a complete
/// ten, filled row by row. A child who does not yet trust the ten can still
/// touch every dot and count by ones, landing on the same total -- the level-1
/// promise that no round is ever unwinnable.
fn count_in_tens(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct ten-counts from one shuffle, so no two rounds show the same
    // number of rows -- which makes every figure different and every answer
    // (ten times the rows) distinct. See `Seed::spread`.
    let tens = s.spread(2, 6, 5);
    for &k in tens.iter() {
        let total = 10 * k;
        rounds.push(Round::numeric(
            s,
            "Count in tens. How many?",
            // `k` rows of ten, filled row by row so every row is a complete
            // ten -- the picture of "ten, twenty, thirty".
            Some(Visual::Dots { rows: k as u32, cols: 10, lit: total as u32, pair: false, struck: 0 }),
            total,
            // `k` counted the ROWS and forgot each is ten; `total - 10` lost a
            // whole ten along the way. Both are the real slips, and both stay
            // clear of the answer.
            &[k, total - 10],
            format!(
                "{total}. Go down the rows saying ten, twenty, thirty \u{2014} each row is a \
                 full ten, so each one adds ten, not one. There are {k} rows, and {k} tens \
                 make {total}. If you lose your place, touch every dot and count by ones \
                 instead; you land on {total} either way, and that is the whole point \u{2014} \
                 counting in tens is a faster way to do the same sum, not a different one."
            ),
        ));
    }
    Lesson {
        slug: "count-in-tens".into(),
        title: "Count in tens".into(),
        hook: "Ten, twenty, thirty. A whole row at a time, counting flies.".into(),
        idea: vec![
            "The dots come in rows of ten, each row a complete ten. Instead of counting \
             them one by one, go down the rows: ten, twenty, thirty, forty."
                .into(),
            "This is counting in tens, the biggest brother of counting in twos and fives. \
             Each row is ten, so each step adds ten instead of one, and a few steps reach a \
             big number \u{2014} counting in tens is how you get all the way to a hundred \
             without ever counting past ten. It is the counting that place value is built \
             on later, and if you ever lose track, touch every dot and count by ones, \
             because tens is only a shortcut to the same answer, never a different one."
                .into(),
        ],
        rounds,
        takeaway: "Each row is ten, so count ten, twenty, thirty \u{2014} a few steps reach a \
                   long way."
            .into(),
    }
}

/// Multiples -- the numbers you land on counting in steps, now given their
/// NAME and seen as a set rather than a chant. The skip-counting lessons teach
/// the walk (two, four, six); this teaches that those landing places are a
/// thing you can point at -- "the multiples of three" -- and asks which number
/// belongs to the set and which falls between.
///
/// Why it earns a lesson of its own rather than being more skip-counting: the
/// idea that matters is that ONE number can be a multiple of several -- twelve
/// is a multiple of two, three, four and six -- and that is the first step onto
/// the number system's spine. Factors, prime factors and the whole of "what
/// divides what" grow straight out of "which steps land on this number", which
/// is why the owner asked to lean hard on it.
///
/// The figure is a number line with the multiples of one step lit as a set and
/// one of them hidden behind a bright "?", so a reader counts the lit sequence
/// and fills the blank; the distractors sit either side of a lit mark, off the
/// rhythm, so grabbing a near-miss is gently caught.
fn multiples(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct step sizes from one shuffle, so no two rounds light the same
    // set of multiples and every figure differs. See `Seed::spread`.
    let steps = s.spread(2, 6, 5);
    for (i, &n) in steps.iter().enumerate() {
        // Hide the k-th multiple, with k varying 2..=6 across the rounds so the
        // blank is not always in the same place and the answers differ.
        let k = (i as i64) + 2;
        let answer = k * n;
        // Light every multiple from n to 6n; the hidden one wears a bright "?",
        // the rest carry their value so the sequence 3, 6, 9, ... is there to
        // read.
        let marks: Vec<Mark> = std::iter::once(Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet })
            .chain((1..=6).map(|j| {
                let at = (j * n) as f64;
                if j == k {
                    Mark { at, label: "?".into(), tone: Tone::Key }
                } else {
                    Mark { at, label: (j * n).to_string(), tone: Tone::Subject }
                }
            }))
            .collect();
        // A FILL round since 2026-12-31: the hidden multiple is the bright `?`
        // gap already drawn on the line, so instead of picking one of four
        // buttons the child drops the tile that belongs onto the empty stone.
        // The owner watched his four-year-old tap buttons whatever the lesson
        // was and asked for the gesture he actually likes -- "fil in the missing
        // part" -- and this figure was already built for it. Step n, so every
        // tick is a step and the lit multiples sit on them; the two distractor
        // tiles (answer +/- 1) are numbers you never land on counting in n, which
        // is exactly what the `why` sends the child back to the line to see.
        rounds.push(Round::fill(
            s,
            format!("These are the multiples of {n}. Which number is hidden?"),
            Visual::Line { from: 0.0, to: (6 * n) as f64, step: n as f64, marks },
            &[answer, answer - 1, answer + 1],
            format!(
                "{answer}. Read the lit numbers as a chant -- {n}, {}, {} -- and the hidden one \
                 keeps the step of {n} going, so it is {answer} ({k} lots of {n}). The numbers \
                 either side, {} and {}, are NOT multiples of {n}: you never land on them \
                 counting in {n}s, which is exactly what 'a multiple of {n}' means. And {answer} \
                 is not only a multiple of {n} -- every number is a multiple of several at once, \
                 which is where factors begin.",
                2 * n,
                3 * n,
                answer - 1,
                answer + 1
            ),
        ));
    }
    Lesson {
        slug: "multiples".into(),
        title: "Multiples: the numbers you land on".into(),
        hook: "Count in threes and you land on 3, 6, 9, 12. Those are the multiples of three.".into(),
        idea: vec![
            "A multiple of a number is any number you reach by counting in steps of it. The \
             multiples of 3 are 3, 6, 9, 12, 15 and on for ever; the multiples of 5 are 5, 10, \
             15, 20. On the line they are the places you land on and the gaps are the numbers \
             you skip over."
                .into(),
            "The idea worth keeping is that one number can be a multiple of several at once. \
             12 is a multiple of 2, of 3, of 4 and of 6 -- you can reach it counting in any of \
             them. 15 is a multiple of 3 and of 5. Asking which steps land on a number is the \
             same as asking what divides it evenly, and that question -- the factors of a \
             number, and the primes underneath them -- is the backbone of the whole number \
             system. Multiples are where it starts."
                .into(),
        ],
        rounds,
        takeaway: "The multiples of a number are the places you land counting in it -- and a \
                   number like 12 is a multiple of many, which is where factors begin."
            .into(),
    }
}

/// Counting backwards -- saying the numbers in reverse, five four three two one.
/// The count song runs one way for most children long before it runs the other,
/// and counting DOWN is the skill a rocket countdown, a take-away and every "one
/// less" quietly stand on. Distinct from `one_more_one_less`, which takes a
/// single step back and names the one neighbour; this walks the whole way down,
/// which is the harder thing -- reciting the sequence in reverse rather than
/// naming a single number before.
///
/// The figure is the whole question: a short run of the number line with the
/// last three numbers written in and the next step down left blank. A non-reader
/// puts a finger on the smallest number written and hops one stone to the LEFT,
/// landing on the answer -- so the round is winnable by looking and counting,
/// the level-1 promise. Each round starts from a different top number, so no two
/// rounds share a figure or an answer.
fn count_back(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct tops from one shuffle, so every figure and every answer
    // differ. Kept clear of zero -- the answer is three below the top, so the
    // smallest answer is 2 -- because a four-year-old meets no negative here;
    // that waits for `below_zero` at level 3. See `Seed::spread`.
    let tops = s.spread(5, 12, 5);
    for &top in tops.iter() {
        let next = top - 3;
        // Three numbers written in (top, top-1, top-2) and the next step down
        // left as the bright gap. Position on the line is the number, so the
        // blank sits one stone left of the smallest written number.
        let marks = vec![
            Mark { at: top as f64, label: top.to_string(), tone: Tone::Quiet },
            Mark { at: (top - 1) as f64, label: (top - 1).to_string(), tone: Tone::Subject },
            Mark { at: (top - 2) as f64, label: (top - 2).to_string(), tone: Tone::Subject },
            Mark { at: next as f64, label: "?".into(), tone: Tone::Key },
        ];
        // A FILL round since 2026-12-29 -- "fill in the missing part", the shape
        // the owner's four-year-old likes, and the one this lesson was already
        // drawn for: the next number down is the bright `?` gap, so the child
        // now drops the tile that belongs there instead of picking from buttons.
        // Level 1, like `number_track`'s fill rounds, so the tiles are numerals
        // and the answer is read off the gap on the line. `top - 2` (stood still
        // instead of stepping down) and `next - 1` (took two steps) are the real
        // slips, offered as the tiles that do not fit.
        rounds.push(Round::fill(
            s,
            "Count back. What is next?",
            Visual::Line {
                from: (next - 1) as f64,
                to: (top + 1) as f64,
                step: 1.0,
                marks,
            },
            &[next, top - 2, next - 1],
            format!(
                "{next}. Going down, the next number is the one just before {} when you \
                 count -- hop one stone to the left on the line. Counting backwards is \
                 harder than counting up, because the up-song is the one every child \
                 learns first; practise it out loud and taking away stops being \
                 frightening.",
                top - 2
            ),
        ));
    }
    Lesson {
        slug: "count-back".into(),
        title: "Counting down".into(),
        hook: "Five, four, three... say the numbers going down.".into(),
        idea: vec![
            "The last few numbers are written on the line and the next one down is left \
             blank. Put a finger on the smallest number you can see and hop one stone to \
             the left -- where it lands is the answer."
                .into(),
            "Counting backwards is its own skill, and a harder one. Nearly every child can \
             sing one-two-three long before they can say five-four-three the other way. It \
             is worth practising out loud, because counting down is what a rocket \
             countdown, a take-away and every 'one less' are really made of."
                .into(),
        ],
        rounds,
        takeaway: "Going down, each number is the one just before it -- one hop to the \
                   left on the line."
            .into(),
    }
}

/// Taking away, met as a walk backwards along the same line that counting on
/// walks forwards. This is the mirror of `counting_on`, on purpose and down to
/// the gesture: there the finger starts on a number and hops forward to add,
/// here it starts on a number and hops BACK to subtract, and stops on the
/// landing. One line, walked both ways, is the whole idea -- addition and
/// subtraction are the same road travelled in opposite directions, which is why
/// they undo each other.
///
/// Distinct from `count_back` at level 1, which hops a single stone to find the
/// next number down; here the hop is several stones and names a take-away sum,
/// so the child reads `9 - 4` off the line rather than just "what comes before".
/// A placing round rather than four buttons, because the landing is exactly the
/// kind of answer a finger can find and elimination cannot fake: count one hop
/// too many or count the stone you start on, and you stop on the wrong tick and
/// slide back. Level 2, sitting between the single step of `count_back` and the
/// abstract `difference`.
fn hopping_back(s: &mut Seed) -> Lesson {
    // Five distinct landings from one shuffle, so every answer differs, and five
    // distinct hops, so no two rounds take away the same amount. Sorting both
    // the same way and pairing them keeps every start (land + hop) distinct too,
    // so every figure is drawn to a different length -- no two rounds can share
    // a picture. See `Seed::spread`.
    let mut lands = s.spread(3, 10, 5);
    let mut hops = s.spread(2, 6, 5);
    lands.sort_unstable_by(|a, b| b.cmp(a));
    hops.sort_unstable_by(|a, b| b.cmp(a));
    let mut rounds = Vec::new();
    for i in 0..5 {
        let land = lands[i];
        let hop = hops[i];
        let start = land + hop;
        let marks = vec![
            // Nought anchors the left end so the walk has somewhere to count
            // from if the child loses the hops; the bright stone is where the
            // finger starts, and the landing is left unmarked because finding it
            // is the whole exercise.
            Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
            Mark { at: start as f64, label: start.to_string(), tone: Tone::Key },
        ];
        rounds.push(Round::place(
            format!("Start on {start}, hop back {hop} \u{2014} where?"),
            // One tick past the start on the right, so the bright stone is never
            // the last one on the line; the landing is always a whole number
            // inside the window on a line that steps by one, so the placing
            // guarantee (`Visual::ticks`) draws a mark there.
            Visual::Line { from: 0.0, to: (start + 1) as f64, step: 1.0, marks },
            land as f64,
            format!(
                "{land}. Do not count all the way up from nought \u{2014} your finger is \
                 already on {start}, so hop {hop} stones to the LEFT and count the jumps: \
                 {start}, back {hop}, lands on {land}. Taking away is walking backwards along \
                 the very same line you walk forwards to add, so {start} take away {hop} is \
                 {land}. Count the hops you make, not the stone you start on, or you will be \
                 one out \u{2014} and if you lose your place, start on nought and count up to \
                 where you stopped to check."
            ),
        ));
    }
    Lesson {
        slug: "hopping-back".into(),
        title: "Hopping back".into(),
        hook: "Taking away is hopping backwards. Start on the number and step to the left."
            .into(),
        idea: vec![
            "Counting on adds by walking forwards along the line; taking away does the very \
             same walk the other way. To work out nine take away four, put a finger on nine \
             and hop four stones to the LEFT \u{2014} eight, seven, six, five \u{2014} and you \
             land on the answer. You do not go back to nought and start again: you start where \
             the bigger number already is and step down from there."
                .into(),
            "This is why addition and subtraction undo each other \u{2014} they are one road \
             travelled in opposite directions. Hop four forward from five and you are back on \
             nine; hop four back from nine and you are back on five. Count the JUMPS you make, \
             not the stone you begin on, or you will be one out every time. The hardest part \
             is that the counting-down words come less easily than counting up, so it is worth \
             saying them out loud until 'nine, eight, seven' is as sure as 'seven, eight, \
             nine'."
                .into(),
        ],
        rounds,
        takeaway: "To take away, start your finger on the first number and hop back along the \
                   line \u{2014} where you land is the answer, and it undoes the forward hop \
                   that would bring you home."
            .into(),
    }
}

/// Teen numbers, met as what they actually are: a whole ten and a few more.
///
/// The jump from counting a heap to counting a teen quantity is the first time a
/// child stops starting from one every single time and begins to trust a ten as
/// one lump -- "ten ... eleven, twelve, thirteen" instead of "one, two, three"
/// all the way up. It is the ground every later big number stands on, and it
/// comes years before the place-value notation of `tens_and_ones`: here no digit
/// secretly means ten, there is only a full ten you can see and count on from.
///
/// The figure is the whole question and needs no reading: a double ten-frame
/// whose top two rows are always a solid, full ten, with the extra ones filled
/// in below. A non-reader who does not yet trust the ten can still touch every
/// dot and count by ones, landing on the same answer -- the level-1 promise that
/// no round is ever unwinnable. Each round fills a different number of dots, so
/// no two rounds share a figure or an answer.
fn teen_numbers(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct extras from one shuffle, so no two rounds show the same
    // number of dots -- which keeps every figure different and every answer (ten
    // plus the extras) distinct. See `Seed::spread`.
    let extras = s.spread(1, 9, 5);
    for &e in extras.iter() {
        let n = 10 + e;
        rounds.push(Round::numeric(
            s,
            "How many?",
            // A 4-by-5 grid: the top two rows are always a full ten, and the `e`
            // extras fill in below. Row-major fill, so the ten is complete before
            // a single extra appears -- the picture of "a ten, and some more".
            Some(Visual::Dots { rows: 4, cols: 5, lit: n as u32, pair: false, struck: 0 }),
            n,
            // `e` -- counted only the loose extras and forgot the ten underneath
            // them. `n + 1` -- a plain miscount, one too many. Both are the real
            // slips a child makes, and both stay clear of the answer.
            &[e, n + 1],
            format!(
                "{n}. The top two rows are a full ten -- do not count them one by one, just \
                 say \"ten\" and carry straight on with the few below: ten ... {n}. That is \
                 what every teen number is, a whole ten and some ones left over, and seeing \
                 the ten as a single lump instead of ten separate dots is the very skill \
                 that counting big numbers is built on."
            ),
        ));
    }
    Lesson {
        slug: "teen-numbers".into(),
        title: "Ten and some more".into(),
        hook: "Eleven is ten and one. Every teen number is a ten and a few more.".into(),
        idea: vec![
            "The top two rows make a full ten. Count that as \"ten\" in one go, without \
             counting every dot, and then carry on with the extra ones below it."
                .into(),
            "This is the first time counting speeds up by trusting a ten: \"ten ... eleven, \
             twelve, thirteen\", instead of starting again from one every single time. Every \
             teen number is built the same way -- a whole ten and some ones left over -- and \
             seeing the ten as one lump, rather than ten separate dots, is the ground that \
             counting really big numbers, and place value later on, is all built on."
                .into(),
        ],
        rounds,
        takeaway: "A teen number is a full ten and some more -- count the ten as one lump, \
                   then count on."
            .into(),
    }
}

/// Multiplying by ten, as a place-value shift rather than a rule. The sequel to
/// `tens_and_ones`: there a digit's column gave it its worth; here multiplying
/// by ten is exactly the act of moving every digit up one column.
///
/// The figure is `n` rows of ten, so `n \u{d7} 10` is `n` bundles of ten laid out
/// \u{2014} the same bundle-of-ten picture `tens_and_ones` uses, which is the point:
/// four becomes forty because four TENS is forty, not because a zero was tacked
/// on by decree. The zero is the consequence, not the reason, and a child who
/// has that straight will not later believe the same trick works for adding ten.
fn multiply_by_ten(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Six distinct multipliers, dealt from one shuffle so no two rounds ask the
    // same product. Distinct `n` also makes every figure distinct (a different
    // number of rows) and every answer distinct (a different multiple of ten),
    // which is what keeps the rounds from repeating. See `Seed::spread`.
    let ns = s.spread(2, 9, 6);
    for i in 0..6 {
        let n = ns[i];
        let ten_n = n * 10;
        if i == 3 {
            // The round that runs it backwards: given the forty, find the four.
            // Same picture, read the other way, so the shift is seen to undo
            // itself rather than being a second rule to learn.
            rounds.push(Round::numeric(
                s,
                format!("{ten_n} is how many tens?"),
                Some(Visual::Dots { rows: n as u32, cols: 10, lit: ten_n as u32, pair: false, struck: 0 }),
                n,
                &[ten_n, n + 1, n * 10 + 1],
                format!(
                    "{n}. Each row is one ten, and there are {n} of them \u{2014} so {ten_n} is \
                     {n} tens. Dividing by ten is the same shift in reverse: every digit \
                     moves DOWN a column, which is why it strips a zero back off."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is {n} \u{d7} 10?"),
                // `n` rows of ten dots: n whole bundles of ten.
                Some(Visual::Dots { rows: n as u32, cols: 10, lit: ten_n as u32, pair: false, struck: 0 }),
                ten_n,
                // `n` itself (the zero forgotten); one ten too many and one too
                // few (counted the rows wrong). All the real mistakes.
                &[n, ten_n + 10, ten_n - 10],
                format!(
                    "{ten_n}. Count the rows: {n} bundles of ten is {ten_n}. Multiplying by \
                     ten moves every digit up one column \u{2014} the {n} slides from the ones \
                     place into the tens place, and a 0 fills the ones place it left behind. \
                     The zero is what is LEFT OVER, not a trick: {n} tens really is {ten_n}."
                ),
            ));
        }
    }
    Lesson {
        slug: "multiply-by-ten".into(),
        title: "Times ten".into(),
        hook: "Four becomes forty. Not by adding a zero \u{2014} by sliding up a column.".into(),
        idea: vec![
            "Ten of anything is one of the next size up: ten ones is one ten, ten tens is \
             one hundred. So multiplying by ten slides every digit up one column, and a \
             zero drops into the empty ones place behind it. Four ones become four tens, \
             which is forty."
                .into(),
            "The picture is four rows of ten dots \u{2014} four bundles of ten, which is the same \
             way `tens_and_ones` drew a number. Count them and there really are forty; the \
             zero in '40' is the ones place sitting empty, not a decoration. Knowing WHY \
             means you will not fall for the same move on ten PLUS four, which is nothing \
             like ten TIMES four."
                .into(),
        ],
        rounds,
        takeaway: "Times ten slides every digit up a column. The new zero just marks the \
                   ones place left empty."
            .into(),
    }
}

/// Reading a chart -- the first data handling, and the one lesson here that runs
/// the whole idea backwards. Every other figure draws a number as a picture;
/// this one reads a picture back as numbers. A bar chart turns "how many" into
/// "how tall", and a child who can pull the counts, the biggest, the gap and the
/// total off one is doing exactly what every newspaper graph and every science
/// result will ask of them for the rest of their life.
///
/// One chart, several questions -- which is how a chart is actually read, and
/// allowed here because level 3 can read the prompt that says which question
/// this round is asking. (At level 1 that would be forbidden: the figure alone
/// would have to say which question it is.) The four counts are dealt from one
/// shuffle so every bar is a different height -- then "which is most" always has
/// a single answer, and the gap and the total are never ambiguous.
fn reading_a_chart(s: &mut Seed) -> Lesson {
    let kinds = ["cats", "dogs", "fish", "birds"];
    let counts = s.spread(2, 9, 4);
    // The chart, with one bar optionally picked out in the answer colour so a
    // read-off question can point at the bar it means. `hi` out of range (the
    // usual case) highlights nothing, which is right for "which is most".
    let chart = |hi: usize| Visual::Bars {
        bars: kinds
            .iter()
            .zip(counts.iter())
            .enumerate()
            .map(|(i, (k, &c))| Bar {
                label: (*k).into(),
                value: c as f64,
                tone: if i == hi { Tone::Key } else { Tone::Subject },
            })
            .collect(),
    };
    // Rank the bars by height, so "most" and "fewest" come from the numbers, not
    // from where a bar happens to sit.
    let mut rank: Vec<usize> = (0..4).collect();
    rank.sort_by_key(|&i| counts[i]);
    let (fewest, most) = (rank[0], rank[3]);
    let total: i64 = counts.iter().sum();
    let gap = counts[most] - counts[fewest];

    let rounds = vec![
        // Which is tallest -- read straight off the heights, no counting.
        Round::worded(
            s,
            "Which pet has the most?".to_string(),
            Some(chart(usize::MAX)),
            kinds[most],
            &[kinds[rank[0]], kinds[rank[1]]],
            format!(
                "The {} -- its bar is the tallest, so you can see it is the most without \
                 counting a thing. That is the whole point of a chart: it turns 'which is \
                 biggest' from a sum into a glance.",
                kinds[most]
            ),
        ),
        // And which is shortest -- the same reading, the other way.
        Round::worded(
            s,
            "Which pet has the fewest?".to_string(),
            Some(chart(usize::MAX)),
            kinds[fewest],
            &[kinds[rank[3]], kinds[rank[2]]],
            format!(
                "The {} -- the shortest bar is the smallest number, every time. Tallest is \
                 most and shortest is fewest: once you trust that, a chart answers 'biggest' \
                 and 'smallest' with no arithmetic at all.",
                kinds[fewest]
            ),
        ),
        // Read one exact value off the chart -- the bar is picked out to say
        // which one to read.
        Round::numeric(
            s,
            format!("How many {} are there?", kinds[0]),
            Some(chart(0)),
            counts[0],
            &[counts[1], counts[2]],
            format!(
                "{}. Follow the highlighted bar up to its top and read the number across -- \
                 a chart does not just show which is bigger, it holds the exact count of \
                 every single thing in it. The other bars are the easy misread: read the \
                 one you were asked about.",
                counts[0]
            ),
        ),
        // The gap -- which is a subtraction hiding inside a picture.
        Round::numeric(
            s,
            format!("How many more {} than {}?", kinds[most], kinds[fewest]),
            Some(chart(usize::MAX)),
            gap,
            &[total, counts[most]],
            format!(
                "{gap}. 'How many more' is the difference in height between the two bars, and \
                 measuring that gap is a subtraction: {} - {} = {gap}. The chart lets you \
                 almost see the answer as the bit of the tall bar that sticks up past the \
                 short one.",
                counts[most], counts[fewest]
            ),
        ),
        // The total -- every bar added up, the one question that needs all of it.
        Round::numeric(
            s,
            "How many pets are there altogether?".to_string(),
            Some(chart(usize::MAX)),
            total,
            &[total - counts[fewest], total - counts[most]],
            format!(
                "{total}. This is the one question that needs every bar at once: add the four \
                 heights together, {} + {} + {} + {} = {total}. The wrong answers are what \
                 you get by forgetting one bar -- the slip a chart makes easy, so count them \
                 off one by one.",
                counts[0], counts[1], counts[2], counts[3]
            ),
        ),
    ];
    Lesson {
        slug: "reading-a-chart".into(),
        title: "Reading a chart".into(),
        hook: "A bar chart turns 'how many' into 'how tall'. Read the numbers back off it.".into(),
        idea: vec![
            "A bar chart draws each amount as a bar, and the taller the bar the bigger the \
             number. So the tallest bar is the most and the shortest is the fewest -- you \
             can answer those two just by looking, with no counting at all."
                .into(),
            "But a chart holds more than 'which is biggest'. Follow any bar up to its top and \
             read the number across, and you have its exact count. The gap between two bars \
             is how many more one has than the other -- a subtraction you can nearly see. And \
             adding every bar gives the total. This reading-numbers-off-a-picture is the \
             opposite of every other lesson here, where a number was drawn AS a picture, and \
             it is the skill behind every graph in every newspaper and science book there is."
                .into(),
        ],
        rounds,
        takeaway: "Taller means more. Read a bar's top for its count, the gap between two for \
                   the difference, and all of them added for the total."
            .into(),
    }
}

/// Measuring with a ruler -- length is the GAP between two positions, not the
/// number you stop on. The commonest measuring mistake a child makes is reading
/// the end mark: it works only because most of the time the thing starts at
/// zero, and the moment it starts anywhere else the habit gives the wrong
/// answer. So this teaches measuring as the difference between two positions,
/// end minus start, which is the honest definition and the one that keeps
/// working. It fills the "measuring and units" gap the plan names, and leans on
/// the number line `hops` already drew -- there a number was how far a point sat
/// from zero; here a length is how far two points sit from each other.
///
/// The figure is a ruler (a `Line`) with the two ends of the thing marked. The
/// answer is the gap between them, which a reader can count tick by tick, so no
/// round is unwinnable. Reading the end mark instead of the gap is the mistake
/// the lesson exists to catch, so on the rounds where the thing does not start
/// at zero that end value is always offered as a wrong choice.
fn measuring(s: &mut Seed) -> Lesson {
    // One distinct length per round, so no two rounds measure the same size --
    // which keeps every answer distinct. See `Seed::spread`.
    let lens = s.spread(2, 9, 6);
    let mut rounds = Vec::new();
    for i in 0..6 {
        let len = lens[i];
        // The first two things start at 0 (length happens to equal the end mark
        // -- the easy case, and the reason the end-reading habit forms); the
        // rest start partway along, where that habit fails.
        let start = if i < 2 { 0 } else { s.between(1, 3) };
        let end = start + len;
        let zero_mark =
            Mark { at: start as f64, label: start.to_string(), tone: if start == 0 { Tone::Quiet } else { Tone::Other } };
        let end_mark = Mark { at: end as f64, label: end.to_string(), tone: Tone::Subject };
        let fig = Some(Visual::Line {
            from: 0.0,
            to: (end + 1) as f64,
            step: 1.0,
            marks: vec![zero_mark, end_mark],
        });
        if i == 5 {
            // Slide the thing to start at 0: its length cannot change. Length
            // belongs to the object, not to where it sits -- which is why the
            // end-reading shortcut is allowed, once you move the start to zero.
            rounds.push(Round::numeric(
                s,
                format!("It lies from {start} to {end}. Slide it to start at 0 -- where does it end?"),
                fig,
                len,
                &[end, start, (len - 1).max(1)],
                format!(
                    "{len}. Sliding it along does not change how long it is: it was {end} - \
                     {start} = {len} before, so starting at 0 it must end at {len}. Length belongs \
                     to the thing, not to where it lies on the ruler -- which is exactly why you \
                     may always shift something to 0 and then just read the end."
                ),
            ));
        } else if start == 0 {
            rounds.push(Round::numeric(
                s,
                format!("A pencil lies from 0 to {end}. How many units long?"),
                fig,
                len,
                &[end + 1, (len - 1).max(1), end + 2],
                format!(
                    "{len}. It starts at 0, so the end mark lands right on {end} and the length is \
                     {end}. This is the easy case -- and it is exactly why the next kind catches \
                     people: they learn to read the end number and forget that it only works when \
                     the thing starts from zero."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("A ribbon lies from {start} to {end}. How many units long?"),
                fig,
                len,
                &[end, start, (len + 1)],
                format!(
                    "{len}. Do not read the end -- it starts at {start}, not 0. The length is the \
                     GAP from {start} to {end}, and measuring a gap is a subtraction: {end} - \
                     {start} = {len}. A ruler measures the distance between two marks, and that \
                     distance is the same wherever along the ruler you lay the thing."
                ),
            ));
        }
    }
    // Pour it to the mark. The ruler's own skill, on the instrument a child
    // meets first.
    //
    // The eighth figure kind, used for the first time. Everything above this
    // reads a length off a line; this reads a LEVEL off a jug, and they are
    // the same act \u{2014} find the mark, read across. Putting them in one
    // lesson is the point: a ruler and a measuring jug look nothing alike and
    // are the same tool, and nobody is ever told that.
    //
    // The target is never one of the numbered marks. At a step of 10 the
    // renderer labels every fifth, so 0, 50 and 100 carry numbers and the rest
    // are bare \u{2014} which means the only way to find 60 is to start at the
    // 50 and count on one. That is exactly the habit the rest of this lesson
    // is built to teach, and here it cannot be skipped: there is no end of the
    // object to read instead.
    let want = s.between(2, 9) * 10;
    rounds.push(Round::place(
        format!("Pour the water up to {want} ml."),
        Visual::Vessel {
            from: 0.0,
            to: 100.0,
            step: 10.0,
            fill: None,
            unit: "ml".into(),
            tone: Tone::Subject,
        },
        want as f64,
        format!(
            "{want} ml. Only 0, 50 and 100 carry a number, so you cannot just read it off \u{2014} \
             find the nearest numbered mark and count on from it: {}. That is the same thing a \
             ruler asks of you, and a jug and a ruler turn out to be the same tool, one standing \
             up and one lying down. Both answer the question 'how much?' by counting equal steps \
             from a mark you already know. And ml is doing real work in that sentence: {want} on \
             its own is not an amount of anything.",
            if want > 50 {
                format!("the 50, then {} more marks up", (want - 50) / 10)
            } else if want == 50 {
                "the 50 itself".to_string()
            } else {
                format!("the 0, then {} marks up", want / 10)
            }
        ),
    ));
    Lesson {
        slug: "measuring".into(),
        title: "Measuring with a ruler".into(),
        hook: "Lay it on the ruler. Its length is the gap between its ends -- not the number it \
               stops on."
            .into(),
        idea: vec![
            "A ruler measures length by counting equal units from one mark to the next. Lay a \
             pencil along it and its length is how many of those units it covers."
                .into(),
            "Here is the trap. Length is the GAP between where a thing starts and where it ends, \
             not the number at the end. Start it at 0 and the end number happens to be the length \
             -- but start it at 3 and end it at 8, and the length is 8 - 3 = 5, not 8. Measuring \
             is really subtracting two positions."
                .into(),
            "And length belongs to the object, not to the ruler: slide it along and it stays the \
             same size. That is why you can always shift a thing to start at 0 and simply read the \
             end -- a fair shortcut, once you know why it works."
                .into(),
        ],
        rounds,
        takeaway: "Length is the gap between the two ends -- end minus start -- not the number you \
                   stop on. Slide a thing to 0 and the end mark is its length."
            .into(),
    }
}

/// The equals sign means BALANCE, not "the answer goes here" -- the single most
/// misread mark in primary mathematics, and the one that quietly breaks algebra
/// years later. A child drilled only on `3 + 4 = ?` comes to read `=` as an
/// instruction to write the total on the right, and then `3 + 4 = 5 + 2` looks
/// wrong to them, and `do the same to both sides` never makes sense.
///
/// The figure is a see-saw drawn as two bars: the two sides of the sentence, as
/// two lengths that have to match. When they are the same length the sentence is
/// true; a missing number is whatever makes the short side reach the long one,
/// which is visible as the gap between the bar tops rather than something to
/// compute. The neighbour this leans on is `compare`, where a length already
/// stood in for an amount; here two lengths standing equal stands in for `=`.
fn balance(s: &mut Seed) -> Lesson {
    // One distinct target total per round, so no two rounds balance to the same
    // amount -- which keeps the figures and the questions apart. See `Seed::spread`.
    let targets = s.spread(6, 14, 6);
    let mut rounds = Vec::new();
    for i in 0..6 {
        let t = targets[i];
        let a = s.between(1, t - 1);
        let b = t - a;
        if i == 3 {
            // The round that confronts the misconception head on: a true-or-not
            // check, where reading `=` as "the answer" gives the wrong verdict.
            // Deciding balance from the seed keeps it deterministic.
            let off = if s.coin() { 0 } else { s.pick(&[-2i64, -1, 1, 2]) };
            let r = (t + off).max(2);
            let c = s.between(1, r - 1);
            let d = r - c;
            let balanced = r == t;
            rounds.push(Round::worded(
                s,
                format!("Is {a} + {b} the same as {c} + {d}?"),
                Some(Visual::Bars {
                    bars: vec![
                        Bar { label: format!("{a} + {b}"), value: t as f64, tone: Tone::Subject },
                        Bar { label: format!("{c} + {d}"), value: r as f64, tone: Tone::Other },
                    ],
                }),
                if balanced { "yes" } else { "no" },
                if balanced { &["no"] } else { &["yes"] },
                if balanced {
                    format!(
                        "Yes. Both sides come to {t}, so the see-saw balances -- {a} + {b} = {t} \
                         and {c} + {d} = {t}, the same amount split two ways. That is the whole \
                         meaning of the equals sign: the two sides match. Neither one is 'the \
                         answer' to the other."
                    )
                } else {
                    format!(
                        "No. The left side is {t} and the right side is {r}, so they are not the \
                         same and the see-saw tips to the heavier end. You are only allowed to \
                         write the equals sign when both sides really are the same, which is a \
                         promise, not a full stop."
                    )
                },
            ));
        } else {
            // Make the short side reach the long one: the missing addend that
            // balances. The known part of the right side is `c`; the box is the
            // gap up to `t`, which is the difference between the two bar tops.
            let c = s.between(1, t - 1);
            let box_ = t - c;
            rounds.push(Round::numeric(
                s,
                format!("{a} + {b} is the same as {c} and how many more?"),
                Some(Visual::Bars {
                    bars: vec![
                        Bar { label: format!("{a} + {b}"), value: t as f64, tone: Tone::Subject },
                        Bar { label: format!("{c} + ?"), value: c as f64, tone: Tone::Other },
                    ],
                }),
                box_,
                &[c, t, box_ + 1],
                format!(
                    "{box_}. The left side is {a} + {b} = {t}, so the right side has to reach {t} \
                     too. It is only at {c} so far, and the gap up to {t} is {box_}: {c} + {box_} \
                     = {t}. Look at the bars -- the missing number is exactly how far the short \
                     one falls behind the long one."
                ),
            ));
        }
    }
    Lesson {
        slug: "balance".into(),
        title: "Both sides balance".into(),
        hook: "The equals sign is a see-saw, not an arrow to the answer. Both sides have to match."
            .into(),
        idea: vec![
            "The equals sign is the most misread mark in mathematics. It does not mean 'the \
             answer goes here'. It means 'the same amount sits on both sides', like a see-saw \
             that only balances when the two ends weigh the same."
                .into(),
            "So 3 + 4 = 5 + 2 is a perfectly good sentence, and there is no 'answer' hiding in \
             it -- both sides are 7. The bars show it: when the two sides are the same length the \
             see-saw is level, and to fill in a missing number you make the short side reach the \
             long one."
                .into(),
            "Reading equals as balance is what makes algebra possible later. 'Do the same thing \
             to both sides' only means something once you believe the two sides were equal to \
             begin with. A child who gets this now meets a whole subject already friendly."
                .into(),
        ],
        rounds,
        takeaway: "Equals means the same on both sides, not 'the answer next'. Balance the \
                   see-saw: the missing number is whatever makes the short side reach the long one."
            .into(),
    }
}

/// Division that does not come out even -- the remainder, met as the handful
/// that is left when a pile will not split into equal groups. The sequel to
/// `sharing`, which only ever dealt piles that divided perfectly; this is the
/// commoner case in real life, and the one that later forces fractions and
/// decimals into existence.
///
/// The figure is the whole argument, and it works because the dots fill ROW BY
/// ROW: a grid `g` wide, filled with `t` dots, lays out as some number of
/// completely full rows and then one short row at the bottom. Each full row is
/// one whole group of `g`; the short last row is the remainder -- the dots that
/// could not finish another group. The quotient is "how many full rows" and the
/// remainder is "how many stranded in the last one", both countable straight off
/// the picture. Because a remainder is by definition smaller than a group, the
/// last row is always genuinely short, so the picture can never be mistaken for
/// an even division.
///
/// This teaches the "groups of a known size" meaning of division (how many
/// threes in thirteen), which the row-by-row grid shows honestly; the "shared
/// between so many people" meaning is named in the idea, because a grid cannot
/// draw a leftover of that kind without a column-major fill the renderer only
/// does for two rows.
fn remainders(s: &mut Seed) -> Lesson {
    // Every division-with-leftover worth drawing, one case per distinct total so
    // no two rounds share a figure (the grid is sized by the total and the group)
    // or ask the same thing. Group sizes and quotients are kept small enough that
    // the grid is a handful of short rows a child can take in at a glance.
    let mut cases: Vec<(i64, i64, i64, i64)> = Vec::new(); // (total, group, quotient, remainder)
    for g in 2..=5i64 {
        for q in 2..=5i64 {
            for r in 1..g {
                let t = q * g + r;
                if !cases.iter().any(|c| c.0 == t) {
                    cases.push((t, g, q, r));
                }
            }
        }
    }
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (t, g, q, r) = cases[deal[i]];
        // `rows = q + 1`: q full rows of `g`, then one short row holding the `r`
        // left over. Row-major fill makes the full rows complete before the
        // short one begins, which is exactly the picture of "fill the groups,
        // and see what is stranded".
        let fig =
            Some(Visual::Dots { rows: (q + 1) as u32, cols: g as u32, lit: t as u32, pair: false, struck: 0 });
        match i {
            // How many full groups -- count the full rows.
            2 | 4 => rounds.push(Round::numeric(
                s,
                format!("Put {t} into groups of {g}. How many full groups?"),
                fig,
                q,
                &[q + 1, g, (q - 1).max(1)],
                format!(
                    "{q}. Count the full rows \u{2014} each one is a complete group of {g}, and \
                     there are {q} of them. The short last row does not count: it has only {r}, \
                     fewer than the {g} a whole group needs. So {t} makes {q} groups of {g} with \
                     {r} left over."
                ),
            )),
            // Rebuild the total, so the remainder is seen as the bit added back
            // after the even groups -- division undone is multiply-then-add.
            5 => rounds.push(Round::numeric(
                s,
                format!("{q} groups of {g}, and {r} left over. How many in all?"),
                fig,
                t,
                &[q * g, t + 1, q + g],
                format!(
                    "{t}. {q} full groups of {g} is {q} times {g}, which is {}, and then the {r} \
                     left over join back on: {} + {r} = {t}. That is all a remainder is \u{2014} the \
                     handful added back after the equal groups are made.",
                    q * g,
                    q * g
                ),
            )),
            // How many left over -- the remainder itself, the short last row.
            _ => rounds.push(Round::numeric(
                s,
                format!("Put {t} into groups of {g}. How many left over?"),
                fig,
                r,
                &[g, q, r + 1],
                format!(
                    "{r}. The dots fill up row by row, and each full row is a group of {g}. {q} \
                     rows fill completely \u{2014} the {q} full groups \u{2014} and the last row \
                     holds only {r}, not enough to make another group of {g}. Those {r} are the \
                     remainder: what is left when a number will not split evenly."
                ),
            )),
        }
    }
    Lesson {
        slug: "remainders".into(),
        title: "What is left over".into(),
        hook: "Share them out and a few are left over. That leftover has a name: the remainder."
            .into(),
        idea: vec![
            "Not every number splits into equal groups. Try to make groups of the same size and \
             sometimes a few are stranded at the end with nowhere to go \u{2014} too few to start \
             another group. Those leftover ones are called the remainder."
                .into(),
            "The picture fills row by row, and each full row is one whole group. Count the full \
             rows to get the number of groups, and whatever is left in the short last row is the \
             remainder. It is always smaller than a group \u{2014} the moment it reached a full \
             group it would start a new row instead of being left over."
                .into(),
            "This is the everyday kind of division. Seven sweets between two children is three \
             each and one left over; that stubborn last sweet is the remainder, and it is exactly \
             the leftover that fractions and decimals are invented later to share out."
                .into(),
        ],
        rounds,
        takeaway: "A remainder is what is left when a number will not split evenly \u{2014} count \
                   the full rows for the groups, and the short last row is the remainder."
            .into(),
    }
}

/// Counting on -- adding by starting on one number and hopping the rest forward,
/// instead of counting the whole lot from one. The first real arithmetic
/// SHORTCUT, and the moment addition stops being "make both piles and count
/// everything" and starts being something you can do in your head.
///
/// Distinct from the line's other lessons. `hops` reads the line as distance
/// from zero -- every finger starts on zero. `number_track` reads it as order,
/// which number fills a gap. Here the finger starts on a number partway along
/// and the question is where a jump FORWARD lands: start + jump, the thing
/// `altogether` does the slow way by counting both groups from one. The two
/// idea paragraphs name that neighbour on purpose.
///
/// Every answer is a distinct total, so no two rounds ask the same sum. The
/// start is always the bigger of the two numbers and the hop the smaller, which
/// is the lesson's whole point -- counting on from the bigger is fewer hops --
/// so the figure never contradicts the advice the `why` gives.
fn counting_on(s: &mut Seed) -> Lesson {
    // Five distinct totals in the teen range, so every round lands on a
    // different number -- and counting on PAST ten is exactly where the shortcut
    // earns its keep, because counting all from one is longest there. See
    // `Seed::spread`.
    let mut sums = s.spread(11, 18, 5);
    // Five distinct hops. Pairing the biggest hop with the biggest total keeps
    // every start (total minus hop) larger than its hop, so the finger always
    // begins on the bigger number -- the thing the lesson teaches.
    let mut hops = s.spread(2, 6, 5);
    sums.sort_unstable_by(|a, b| b.cmp(a));
    hops.sort_unstable_by(|a, b| b.cmp(a));
    let mut rounds = Vec::new();
    for i in 0..5 {
        let sum = sums[i];
        let hop = hops[i];
        let start = sum - hop;
        let marks = vec![
            Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
            // The bright stone the finger starts on, labelled so a reader sees
            // where to begin; the landing is left unmarked, because counting the
            // hops to it is the whole exercise.
            Mark { at: start as f64, label: start.to_string(), tone: Tone::Key },
        ];
        // A PLACING round since 2026-12-29, and the most natural fit of them
        // all: the landing was already left unmarked because finding it is the
        // whole exercise, and the prompt already asks "where?". So the child
        // now does the hopping with a finger and stops ON the answer, instead of
        // reading off the total and picking it from four buttons. The two old
        // distractors (one hop short, one hop long) were the real counting-on
        // slips -- and placing catches exactly those, because a finger that
        // counts the starting stone or takes one hop too many lands on the wrong
        // tick and slides back. The landing is a whole number inside the window
        // on a line that steps by one, so `Round::place`'s guarantee holds.
        rounds.push(Round::place(
            format!("Start on {start}, hop {hop} \u{2014} where?"),
            // One tick past the landing, so there is always a stone beyond it to
            // not stop on.
            Visual::Line { from: 0.0, to: (sum + 1) as f64, step: 1.0, marks },
            sum as f64,
            format!(
                "{sum}. Your finger is already on {start}, so do NOT start again from one \u{2014} \
                 just hop {hop} forward and count the JUMPS: {start} and {hop} more lands on \
                 {sum}. Counting the whole pile from one would be {sum} counts; counting on is \
                 only {hop}. That is the shortcut, and it is why addition can leave the fingers \
                 and move into the head."
            ),
        ));
    }
    Lesson {
        slug: "counting-on".into(),
        title: "Counting on".into(),
        hook: "Adding 8 and 5? Don't count to thirteen \u{2014} start at 8 and hop five.".into(),
        idea: vec![
            "To add 8 and 5 the slow way is to make eight, make five, push them together and \
             count all thirteen from one. The quick way starts where you already are: your \
             finger is on 8, so hop five more \u{2014} nine, ten, eleven, twelve, thirteen. Five \
             hops instead of thirteen counts. That is COUNTING ON, and it is the first time \
             adding gets faster instead of just bigger."
                .into(),
            "One habit doubles the saving: always count on from the BIGGER number. 2 + 9 and \
             9 + 2 land on the very same stone, but counting on 2 from 9 is two tiny hops while \
             counting on 9 from 2 is nine. Same answer, a quarter of the work. This is the same \
             joining-two-groups that `altogether` did by counting everything \u{2014} only now you \
             keep one group in your head and walk the other one forward along the line."
                .into(),
        ],
        rounds,
        takeaway: "Counting on beats counting all \u{2014} start your finger on the bigger number \
                   and hop the smaller one forward."
            .into(),
    }
}

/// The middle of two numbers -- the first average, met as a place on the line
/// rather than a formula. Walk in from both ends and they meet at the point the
/// same distance from each; that balance point is the mean, and the symmetry
/// idea (every number has a mirror the same distance the other side) hiding in
/// plain sight.
///
/// Distinct from the line's other lessons. `hops` and `number_track` read a
/// single marked place; `counting_on` jumps forward from one number. Here TWO
/// numbers are marked and the question is the tick balanced between them -- a
/// new kind of question for the same picture. The answer is countable: a child
/// steps in from both ends at once and meets in the middle, so nothing depends
/// on knowing the add-and-halve shortcut the idea then reveals.
fn middle(s: &mut Seed) -> Lesson {
    // Five distinct middles from one shuffle, so no two rounds answer the same
    // number. The half-gap is derived from the middle (not drawn afresh), which
    // keeps every start positive and every round a pure function of the seed.
    // See `Seed::spread`.
    let mids = s.spread(6, 15, 5);
    let mut rounds = Vec::new();
    for &mid in mids.iter() {
        let half = 2 + mid % 4; // 2..=5, so the ends never collide with the middle
        let (lo, hi) = (mid - half, mid + half);
        // A PLACING round since 2026-12-29, not a four-button question. The
        // middle is a spot on the line, so the honest way to answer is to put a
        // finger ON it -- which is also what the owner asked for, watching a
        // child tire of tapping one of four. There are no distractors to
        // eliminate: you cannot be right by ruling out, only by finding the
        // place. `Round::place` guarantees `mid` sits on a tick the line really
        // draws (it is a whole number between the ends, and the line steps by
        // one), so the answer can always be touched.
        rounds.push(Round::place(
            format!("Put your finger on the middle of {lo} and {hi}."),
            Visual::Line {
                from: (lo - 1) as f64,
                to: (hi + 1) as f64,
                step: 1.0,
                // Both ends bright and labelled; the middle is left blank on
                // purpose, because finding it is the whole exercise.
                marks: vec![
                    Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Subject },
                    Mark { at: hi as f64, label: hi.to_string(), tone: Tone::Other },
                ],
            },
            mid as f64,
            format!(
                "{mid}. Step in from both ends at the same time \u{2014} {lo} and {hi}, then \
                 {} and {}, and so on \u{2014} and they meet in the middle at {mid}. It sits the \
                 same distance, {half}, from each end. The quick way is the same thing: add the \
                 ends and halve, {lo} + {hi} = {}, and half of {} is {mid}. That halving of the \
                 sum is the AVERAGE, the first one you ever take.",
                lo + 1,
                hi - 1,
                lo + hi,
                lo + hi
            ),
        ));
    }
    Lesson {
        slug: "middle".into(),
        title: "The middle".into(),
        hook: "Where exactly is the middle between 4 and 10? Count in from both ends.".into(),
        idea: vec![
            "The middle of two numbers is the spot that is the same distance from both. Put a \
             finger on each number on the line and walk them toward each other one step at a \
             time; the tick where they meet is the middle. You can see it is fair because \
             neither finger travelled further than the other."
                .into(),
            "There is a quicker way, and it is the same thing: add the two numbers and halve. \
             4 and 10 make 14, and half of 14 is 7 \u{2014} bang in the middle. That halving of \
             the sum is the AVERAGE, which you will later use for a typical height, a mean score, \
             the centre of anything. It is also balance, the idea behind the see-saw in \
             `balance`: the middle is the point where the two sides weigh the same, and every \
             number has a mirror sitting the same distance the other side of it."
                .into(),
        ],
        rounds,
        takeaway: "The middle of two numbers is the same distance from each \u{2014} walk in from \
                   both ends, or add them and halve. That halving is the average."
            .into(),
    }
}

/// Subtraction as the DISTANCE between two numbers, found by counting UP from
/// the smaller -- the second meaning of take-away, and often the easier one.
/// "Fifteen take away thirteen" sounds like work; "how far from thirteen to
/// fifteen" is plainly two. Both are 15 - 13, and seeing that subtraction
/// answers "how far apart?" as well as "how many left?" is what makes
/// change-from-a-pound and "how many more until..." feel like one question.
///
/// Distinct from its neighbours on the line: `counting_on` adds by hopping from
/// a single marked start; `middle` marks both ends and asks the point between.
/// Here both ends are marked and the question is the GAP itself. The answer is
/// countable -- stand on the near end and count the hops to the far one -- so
/// nothing rests on already knowing the take-away fact the lesson is building.
fn difference(s: &mut Seed) -> Lesson {
    // Five distinct gaps from one shuffle, so no two rounds answer the same
    // number. The near end is spaced out per round (a stride of seven dwarfs the
    // small wobble), so every pair of ends is distinct and every start positive.
    // See `Seed::spread`.
    let gaps = s.spread(2, 8, 5);
    let mut rounds = Vec::new();
    for (i, &gap) in gaps.iter().enumerate() {
        let lo = 3 + (i as i64) * 7 + gap % 3;
        let hi = lo + gap;
        rounds.push(Round::numeric(
            s,
            format!("How far from {lo} to {hi}?"),
            Some(Visual::Line {
                from: (lo - 1) as f64,
                to: (hi + 1) as f64,
                step: 1.0,
                // Both ends bright and labelled; the gap between is what the
                // child counts, so nothing in between is marked for them.
                marks: vec![
                    Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Subject },
                    Mark { at: hi as f64, label: hi.to_string(), tone: Tone::Other },
                ],
            }),
            gap,
            // One hop too many and one too few -- the fence-post slip of counting
            // the stone you start on, which is the mistake this lesson exists to
            // head off. Both stay clear of the answer.
            &[gap + 1, gap - 1],
            format!(
                "{gap}. Do not take {lo} away stone by stone \u{2014} stand on {lo} and count \
                 the hops up to {hi}, and there are {gap}. That gap IS {hi} take away {lo}, so \
                 subtraction answers 'how far apart?' every bit as much as 'how many left?'. \
                 Count the JUMPS between the stones, not the stones themselves, or you will be \
                 one out. Counting up from the smaller is usually the easier way to find it."
            ),
        ));
    }
    Lesson {
        slug: "difference".into(),
        title: "How far apart".into(),
        hook: "15 take away 13 sounds hard. How far from 13 to 15? Two. Same sum.".into(),
        idea: vec![
            "Take-away has two meanings and school usually teaches only the first. One is 'start \
             with a pile and remove some' \u{2014} that is counting back. The other is 'how far \
             apart are these two numbers', and you find THAT by counting UP from the smaller to \
             the bigger. Both are the same subtraction: the gap from 13 to 15 is 2, and that is \
             exactly 15 take away 13."
                .into(),
            "Counting up is often far easier than counting back, which is why a shopkeeper gives \
             change that way \u{2014} from 13, hop to 15 is two. It is also where subtraction \
             stops being only about getting smaller: 'how many more do I need', 'how many years \
             until', 'how much taller' are all this same gap on the line, measured from the near \
             end up. This is the mirror of `counting_on` \u{2014} there you hop forward to ADD, \
             here you count the hops to find a DIFFERENCE."
                .into(),
        ],
        rounds,
        takeaway: "Subtraction is the gap between two numbers, not only taking some away \u{2014} \
                   count UP from the smaller and the hops are your answer."
            .into(),
    }
}

/// Adding nine (and its neighbours) by leaning on ten -- the first mental
/// SHORTCUT a child meets, as opposed to a faster count. Nine is one less than
/// ten, and a ten-jump is the easiest move on the whole line because it bumps
/// the tens digit and leaves the ones alone. So to add nine you make the easy
/// ten-jump and step one back; to add eight, step back two; to add eleven, step
/// one forward. The ten does the work every time.
///
/// Distinct from `counting_on`, which hops the addend exactly, stone by stone.
/// Here the point is ONE big easy hop of ten and then a nudge, which is why it
/// sits at level 3 beside place value: the trick only makes sense once a
/// ten-jump is known to leave the ones untouched. The start and the ten-landing
/// are both marked, so the overshoot or undershoot is visible; the answer is
/// left blank, because adjusting to it is the exercise.
fn adding_nine(s: &mut Seed) -> Lesson {
    // Five distinct starts from one shuffle, so no two rounds add to the same
    // number. See `Seed::spread`.
    let starts = s.spread(13, 48, 5);
    // The addend per round: mostly nine and eight (a step back), and one eleven
    // (a step forward) so the lean is seen to work both ways. Fixed, not drawn,
    // so the step-forward mirror is always shown exactly once.
    let addends = [9i64, 8, 9, 8, 11];
    let mut rounds = Vec::new();
    for (i, &start) in starts.iter().enumerate() {
        let add = addends[i];
        let ten = start + 10; // the easy jump always lands here
        let answer = start + add;
        let step = add - 10; // -1 for nine, -2 for eight, +1 for eleven
        rounds.push(Round::numeric(
            s,
            format!("What is {start} add {add}?"),
            Some(Visual::Line {
                from: (start - 1) as f64,
                to: (start + 12) as f64,
                step: 1.0,
                // The start the finger leaves, and the ten-landing it leans on;
                // the true answer is left unmarked, found by nudging from the ten.
                marks: vec![
                    Mark { at: start as f64, label: start.to_string(), tone: Tone::Key },
                    Mark { at: ten as f64, label: ten.to_string(), tone: Tone::Other },
                ],
            }),
            answer,
            // The ten-landing itself (leaned on ten but forgot to nudge) and the
            // wrong-way nudge (stepped the difference the wrong side of ten).
            &[ten, ten - step],
            format!(
                "{answer}. Adding {add} straight off is fiddly, so lean on ten: hop the easy ten \
                 from {start} to {ten} \u{2014} that just bumps the tens and leaves the ones alone \
                 \u{2014} then step {} to land on {answer}. It works because {add} is {} ten, so a \
                 ten-jump and a tiny nudge always beat counting {add} stones one at a time.",
                if step < 0 {
                    format!("{} back", -step)
                } else {
                    format!("{step} forward")
                },
                if add < 10 {
                    format!("{} short of", 10 - add)
                } else {
                    format!("{} past", add - 10)
                },
            ),
        ));
    }
    Lesson {
        slug: "adding-nine".into(),
        title: "Lean on ten".into(),
        hook: "Adding 9 is fiddly; adding 10 is easy. So add 10 and step one back.".into(),
        idea: vec![
            "A ten-jump is the easiest move on the number line: it bumps the tens digit up by one \
             and leaves the ones exactly as they were, so 37 and 10 is 47 with no thinking. When \
             you have to add nine, then, do not count nine stones \u{2014} make the easy ten-jump \
             and step one back, because nine is just one short of ten. 37 and 9: jump to 47, step \
             back to 46."
                .into(),
            "The same lean works for ten's neighbours. Add eight by jumping ten and stepping back \
             two; add eleven by jumping ten and stepping one forward. The ten does the heavy \
             lifting every time and you only ever shuffle a step or two to finish. This is \
             `counting_on` grown up \u{2014} instead of many small hops you take one big easy hop \
             you already know, then nudge \u{2014} and it is why the ten-jumps in `tens_and_ones` \
             pay off far beyond writing numbers down."
                .into(),
        ],
        rounds,
        takeaway: "Hard jumps hide next to easy ones. Add the ten, then step the little \
                   difference \u{2014} back for nine, forward for eleven."
            .into(),
    }
}

/// Division's OTHER question: not "share twelve between three" but "how many
/// threes are in twelve". Partitive sharing (which `sharing` teaches) fixes the
/// number of groups and asks the size of each; grouping fixes the size of each
/// group and asks how many groups there are. Same 12 / 3 = 4, a different story
/// -- and it is the grouping story that makes sense of "how many 50p coins in
/// three pounds", that reads as repeated subtraction (keep taking a group away
/// until none are left), and that leads straight on to remainders and fractions.
///
/// The total is laid out in rows of the group size, so the answer is simply the
/// number of complete rows -- a child who cannot divide counts the groups and is
/// right. Group size and number of groups are always different, so the last
/// round can regroup the same pile a second way and the answer genuinely moves.
fn grouping(s: &mut Seed) -> Lesson {
    // Distinct (groups, size) pairs dealt from one shuffle, so every round shows
    // a different pile and asks a different thing. Unequal on purpose: the last
    // round regroups the SAME total, which is only a new question when the group
    // size and the number of groups differ. See `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (2..=5).flat_map(|g| (2..=6).map(move |e| (g, e))).filter(|(g, e)| g != e).collect();
    let mut deal = s.order(cases.len());
    // The opening round is a COUNTING one: before a child is asked how many
    // GROUPS a pile makes, they touch the whole pile out. Grouping is taking
    // the same group away until none are left, and you cannot tell when none
    // are left unless you first knew how many there were. The smallest pile is
    // pulled to the front so the first count is the gentlest; the other five
    // keep their dealt order, so the regroup round at the end stays distinct.
    // Level 2 is the thinnest track for anything to touch, and `grouping` had
    // only four-button rounds before this.
    let smallest = (0..6)
        .min_by_key(|&k| {
            let (g, e) = cases[deal[k]];
            g * e
        })
        .unwrap();
    deal.swap(0, smallest);
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (g, e) = cases[deal[i]];
        let total = g * e;
        if i == 0 {
            rounds.push(Round::count(
                format!("Touch every one. We are going to bundle these into groups of {e}."),
                Visual::Dots { rows: g as u32, cols: e as u32, lit: total as u32, pair: false, struck: 0 },
                format!(
                    "{total}. Count the whole pile first, because grouping is taking the same \
                     group away until none are left \u{2014} and you cannot tell when none are \
                     left unless you knew how many there were to start. In a moment you will \
                     bundle these {total} into groups of {e} and count the bundles; for now the \
                     job is only to know the pile is {total}."
                ),
            ));
        } else if i == 5 {
            // Regroup the same pile into groups of a different size, so the
            // number of groups is seen to depend on the size you choose, not
            // just on the pile.
            rounds.push(Round::numeric(
                s,
                format!("{total} in groups of {e} is {g}. Now groups of {g}?"),
                Some(Visual::Dots { rows: e as u32, cols: g as u32, lit: total as u32, pair: false, struck: 0 }),
                e,
                &[e + 1, e - 1, g],
                format!(
                    "{e}. It is the very same {total}, cut into groups of {g} this time, and that \
                     makes {e} of them \u{2014} because {g} \u{d7} {e} = {total}. Choose a bigger \
                     group and you get fewer groups; a smaller group, more of them. The pile never \
                     moved; only the way you bundled it did."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("How many groups of {e} in {total}?"),
                Some(Visual::Dots { rows: g as u32, cols: e as u32, lit: total as u32, pair: false, struck: 0 }),
                g,
                &[g + 1, g - 1, e],
                format!(
                    "{g}. Lay the {total} out in rows of {e} and count the rows: {g}. That is the \
                     other face of dividing \u{2014} not 'share {total} out between some' but 'how \
                     many {e}s fit into {total}'. It is really repeated taking-away: {total} take \
                     {e}, and again, and again \u{2014} {g} times until none are left. And it \
                     undoes timesing, because {g} \u{d7} {e} = {total}."
                ),
            ));
        }
    }
    Lesson {
        slug: "grouping".into(),
        title: "How many fit".into(),
        hook: "12 shared between 3 is 4 each. 12 in threes is 4 groups. Same sum, other story."
            .into(),
        idea: vec![
            "Dividing asks two different questions and they are easy to muddle. One is sharing: \
             twelve sweets between three children, how many does each get? The other is grouping: \
             twelve sweets into bags of three, how many bags? Both are twelve divided by three, \
             both come to four \u{2014} but one four is sweets-per-child and the other is a number \
             of bags."
                .into(),
            "Grouping is the one that feels like taking away. To find how many threes are in \
             twelve you can just keep removing a group of three \u{2014} twelve, nine, six, three, \
             none \u{2014} and count that you did it four times. That is why division and \
             repeated subtraction are the same move, and it is the question hiding behind 'how \
             many 50p coins make three pounds' and behind every remainder: group until you cannot \
             make another whole group, and see what, if anything, is left."
                .into(),
        ],
        takeaway: "Dividing has two questions: how many EACH (sharing) and how many GROUPS \
                   (grouping). Grouping is just taking the same group away until none are left."
            .into(),
        rounds,
    }
}

/// A fraction of an AMOUNT -- "a third of twelve" -- which is a splitting job
/// and is exactly division, as opposed to `halves`/`fractions` (a slice of one
/// shape) and `halving` (only ever the half). The bottom number says how many
/// equal groups to cut the pile into; take one and you have a unit fraction;
/// take several and the top number says how many. A third of twelve is twelve
/// cut three ways, which is 12 / 3 -- so a fraction of a number is division in
/// different clothes, and that is the connection a child usually never meets.
///
/// The pile is drawn as `den` equal rows with the taken groups shaded, so the
/// answer is simply the shaded dots -- a child who cannot do it counts them.
/// Sits at level 3 beside `grouping` and `tens_and_ones`: it rests on knowing a
/// pile can be split into equal groups, which `sharing` and `grouping` build.
fn fraction_of(s: &mut Seed) -> Lesson {
    // Distinct (groups, size) pairs dealt from one shuffle, so every round cuts
    // a different pile. The group size is at least two, so no group is a single
    // lonely dot. See `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        (2..=5).flat_map(|d| (2..=6).map(move |e| (d, e))).collect();
    let deal = s.order(cases.len());
    let word = |d: i64| match d {
        2 => "half",
        3 => "third",
        4 => "quarter",
        5 => "fifth",
        _ => "part",
    };
    let mut rounds = Vec::new();
    for i in 0..4 {
        let (den, each) = cases[deal[i]];
        let total = den * each;
        rounds.push(Round::numeric(
            s,
            format!("What is a {} of {total}?", word(den)),
            // `den` rows of `each`, with the first row shaded -- one group out
            // of `den`, which is the answer.
            Some(Visual::Dots { rows: den as u32, cols: each as u32, lit: each as u32, pair: false, struck: 0 }),
            each,
            // The whole pile (took everything), and a miscount either side.
            &[total, each + 1, each - 1],
            format!(
                "{each}. A {} means cut {total} into {den} equal groups and take one \u{2014} the \
                 picture is {den} rows of {each}, with one row shaded, and that row is {each}. The \
                 bottom number {den} is how many groups you make, so a {} of {total} is simply \
                 {total} \u{f7} {den}: a fraction of an amount is division. And the more groups \
                 you cut into the smaller each one is, just like slices of a cake.",
                word(den),
                word(den)
            ),
        ));
    }
    // One non-unit fraction, to show the TOP number doing its job. Guaranteed to
    // find a pile cut into three or more groups, so "two thirds" and friends
    // make sense; it may reuse a pile a unit round used, which is a different
    // question (different answer, different shading) and not a repeat.
    let (den, each) = deal.iter().map(|&k| cases[k]).find(|(d, _)| *d >= 3).unwrap();
    let total = den * each;
    let ans = 2 * each;
    rounds.push(Round::numeric(
        s,
        format!("What is two {}s of {total}?", word(den)),
        // The same `den` rows, now with TWO shaded -- two groups out of `den`.
        Some(Visual::Dots { rows: den as u32, cols: each as u32, lit: ans as u32, pair: false, struck: 0 }),
        ans,
        // One group only (forgot the top number), the whole pile, and a miscount.
        &[each, total, ans + 1],
        format!(
            "{ans}. 'Two {}s' makes the same {den} equal groups and keeps TWO of them: one group \
             is {each}, so two are {ans} \u{2014} the two shaded rows. The bottom number {den} \
             makes the groups; the top number 2 says how many to take. That is the whole of what \
             a fraction says, whether you are cutting a cake or counting out a pile.",
            word(den)
        ),
    ));
    Lesson {
        slug: "fraction-of".into(),
        title: "A share of an amount".into(),
        hook: "Half of 12 is 6. But what is a third of 12? Cut into three, take one.".into(),
        idea: vec![
            "A fraction of an amount is a splitting job. 'A third of 12' means cut 12 into three \
             equal groups and take one group \u{2014} and one group of twelve-split-three-ways is \
             four. Notice what that is: 12 shared three ways is 12 \u{f7} 3. A unit fraction of a \
             number is just division, which is why finding a third is no harder than sharing \
             between three."
                .into(),
            "The top number says how many of those groups to keep. 'Two thirds of 12' makes the \
             same three groups of four and keeps two of them, which is eight. So a fraction reads \
             the same way whether it is a slice of one cake (as in `fractions`) or a share of a \
             countable pile: the bottom number is how many equal groups, the top is how many you \
             take. And the cake's trap survives the move \u{2014} a third of 12 is 4 but a quarter \
             of 12 is only 3, because more groups means smaller groups, even though 4 is the \
             bigger bottom number."
                .into(),
        ],
        rounds,
        takeaway: "A fraction of an amount: the bottom says how many equal groups to cut into, the \
                   top how many to take. A unit fraction is just division you can see."
            .into(),
    }
}

/// Bridging through ten -- the central mental-addition strategy. Crossing ten
/// is the hard part of adding, so you get to ten first: to add 8 and 5, give the
/// 8 the two it needs to make ten, then add the three left over. You never add
/// anything harder than "ten and a bit".
///
/// Distinct from its neighbours. `bonds_to_ten` drills the pairs that make ten;
/// this USES them, as the size of the first step. `counting_on` hops the whole
/// second number one stone at a time; this breaks that number AT ten instead,
/// because "ten and three" is a sum the eyes already know. The figure is a
/// double ten-frame holding the answer, so the first row filling to ten and the
/// rest spilling over is the strategy made visible, and a child counts the lit
/// dots.
fn make_ten(s: &mut Seed) -> Lesson {
    // Distinct (a, b) pairs dealt from one shuffle, so every round adds a
    // different pair. `a` is the number taken up to ten (6..=9), `b` the one
    // split, never larger than `a`, and the pair always crosses ten so the
    // bridge is always needed. See `Seed::spread`.
    let cases: Vec<(i64, i64)> = (6..=9)
        .flat_map(|a| (2..=9).map(move |b| (a, b)))
        .filter(|(a, b)| b <= a && a + b >= 11)
        .collect();
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for i in 0..5 {
        let (a, b) = cases[deal[i]];
        let sum = a + b;
        let need = 10 - a; // what `a` needs to reach ten
        let left = sum - 10; // what is left of `b` after filling the ten
        rounds.push(Round::numeric(
            s,
            format!("What is {a} + {b}?"),
            // A double ten-frame holding the answer: the first row of ten fills,
            // the rest spill into the second row -- a ten and a bit.
            Some(Visual::Dots { rows: 2, cols: 10, lit: sum as u32, pair: false, struck: 0 }),
            sum,
            // Stopped at ten (forgot the leftover), and a miscount above.
            &[10, sum + 1],
            format!(
                "{sum}. {a} needs just {need} more to reach ten, so split the {b} into {need} and \
                 {left}: the {need} finishes the ten, and ten and {left} is {sum}. See it in the \
                 frame \u{2014} the first row fills right up to ten, and only {left} spills into \
                 the second. You never cross ten the hard way; you land ON ten, and then it is \
                 only ten-and-a-bit."
            ),
        ));
    }
    Lesson {
        slug: "make-ten".into(),
        title: "Make ten on the way".into(),
        hook: "8 + 5? Give the 8 two to make ten, then the three left over. Thirteen.".into(),
        idea: vec![
            "Crossing ten is the hard part of adding, and there is a trick that turns it easy: \
             get to ten first. To add 8 and 5, notice 8 needs only 2 to reach ten \u{2014} so \
             split the 5 into 2 and 3. The 2 finishes the ten, and ten and the leftover 3 is 13. \
             You never have to add anything harder than a ten and a few."
                .into(),
            "This is why the pairs that make ten (`bonds_to_ten`) are worth knowing by heart: \
             they tell you at a glance how far each number is from ten, which is the size of that \
             first step. It is a different route from counting on (`counting_on`): instead of \
             hopping the whole second number one stone at a time, you break it at ten, because \
             'ten and three' is a sum your eyes already read without counting. Every hard-looking \
             addition across ten hides an easy ten-and-a-bit once you make the ten."
                .into(),
        ],
        rounds,
        takeaway: "To cross ten, fill ten first: give the bigger number just enough to reach ten, \
                   then add what is left. Ten-and-a-bit is easy."
            .into(),
    }
}

/// Subtraction's bridge: the mirror of `make_ten`. To take 5 from 13 you do not
/// count back five stones; you drop just enough to land ON ten -- here 3, the
/// ones of 13 -- and then take the rest from below ten. 13 take 3 is 10, take 2
/// more is 8. Ten is the easy place to pass through going down, exactly as it is
/// the easy place to build going up.
///
/// Distinct from `take_away` and `count_back` (remove one at a time) and from
/// `difference` (the gap between two numbers): here the METHOD is the lesson --
/// break the number you are taking at ten so you never cross it the hard way. It
/// rests on `make_ten` (the same bridge, going up) and on the bonds to ten
/// (`bonds_to_ten`), which say at a glance how big that first step down is.
///
/// The figure is a ten-frame holding the ANSWER, so a child who does not trust
/// the trick yet counts the dots left and lands on the same number -- and sees
/// it sitting just short of a full row of ten.
fn take_through_ten(s: &mut Seed) -> Lesson {
    // Every (minuend, taken) that genuinely crosses ten: the number taken is
    // bigger than the ones of the minuend, so it cannot come off without passing
    // ten, and what is left is a single digit from 2 to 9. Dealt from one shuffle
    // so no two rounds subtract the same pair. See `Seed::spread`.
    let cases: Vec<(i64, i64)> = (11..=18)
        .flat_map(|m| (2..=9).map(move |t| (m, t)))
        .filter(|&(m, t)| t > m - 10 && (2..=9).contains(&(m - t)))
        .collect();
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for i in 0..5 {
        let (m, t) = cases[deal[i]];
        let left = m - t; // the answer
        let down_to_ten = m - 10; // the ones of the minuend: step one, down to ten
        let below = t - down_to_ten; // step two, below ten
        if i == 4 {
            // Name the move, not the number. The wrong answers carry no digits,
            // so they cannot collide with the right one whatever m and t were.
            rounds.push(Round::worded(
                s,
                format!("Taking {t} from {m}, what is the easy first step?"),
                Some(Visual::Dots { rows: 2, cols: 10, lit: left as u32, pair: false, struck: 0 }),
                format!("drop {down_to_ten} to land on ten"),
                &["take all of it off in one jump", "count back one at a time"],
                format!(
                    "Drop {down_to_ten} first to land exactly on ten, because {down_to_ten} is the \
                     ones of {m}. That leaves {below} still to take, and ten take {below} is {left} \
                     \u{2014} a step below ten your eyes read without counting. Counting back one at \
                     a time reaches the same {left} the slow way, and taking all {t} off at once is \
                     the very crossing-ten you are trying to dodge. Break the {t} at ten and you \
                     never meet the hard number head on."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is {m} take away {t}?"),
                // A double ten-frame holding what is LEFT: count the filled dots,
                // and see the answer sitting just short of a full row of ten.
                Some(Visual::Dots { rows: 2, cols: 10, lit: left as u32, pair: false, struck: 0 }),
                left,
                // Stopped on ten and forgot the rest of the step; and counted the
                // whole pile as if nothing had gone.
                &[10, m],
                format!(
                    "{left}. Do not count back {t} stones \u{2014} drop just enough to land on ten \
                     first. {m} take {down_to_ten} is ten (that {down_to_ten} is the ones of {m}), \
                     and then ten take the last {below} is {left}. The frame shows it \u{2014} {left} \
                     dots left, a whisker short of a full ten. Landing on ten on the way down turns a \
                     hard take-away into an easy ten-and-under."
                ),
            ));
        }
    }
    Lesson {
        slug: "take-through-ten".into(),
        title: "Take away through ten".into(),
        hook: "13 take 5? Drop 3 to land on ten, then 2 more. Eight \u{2014} and you never crossed \
               ten the hard way."
            .into(),
        idea: vec![
            "Crossing ten going DOWN is the hard part of taking away, and the same trick that makes \
             adding across ten easy makes it easy too: stop ON ten on the way. To take 5 from 13, do \
             not count back five \u{2014} notice 13 is just 3 past ten, so drop that 3 first and you \
             are standing on ten. Now there are only 2 left to take, and ten take 2 is 8. You never \
             had to count across ten; you landed on it and stepped down from there."
                .into(),
            "This is `make_ten` read backwards. There you gave the bigger number just enough to \
             BUILD a ten; here you take just enough to LAND on a ten, and both work because ten is \
             the number your eyes know best. It is why the pairs that make ten (`bonds_to_ten`) are \
             worth knowing cold: they tell you in a blink how far a number is from ten, which is the \
             size of that first step. And it is a different route from counting back one stone at a \
             time (`count_back`) \u{2014} one clean step to ten, then one easy step below it, instead \
             of a long nervous shuffle across the hardest number there is."
                .into(),
        ],
        rounds,
        takeaway: "To take away across ten, land on ten first: drop the ones to reach ten, then take \
                   what is left. Ten-and-under is easy."
            .into(),
    }
}

/// Ordinal numbers -- the words for a PLACE in a line (first, second, third),
/// as opposed to the words for HOW MANY there are. A five-year-old who can count
/// a row of ducks does not yet have the words for "the one at the front" or "the
/// third from the left", and the two ideas are genuinely different: "three" is a
/// size that survives any shuffle, "third" is one exact spot that moves the
/// moment the ducks do. This is the first time a number names WHERE rather than
/// HOW MANY, and it is a strand of early number the pool was missing entirely.
///
/// The figure is a row coloured in from the left, so the place a dot sits in is
/// exactly how far you counted to reach it -- the third place is where the third
/// dot you colour lands. That grounds the new words in the counting the child
/// already has (`how_many`), read along an ordered line (`number_track`):
/// position is counting with "which one?" asked on the end instead of "how many?".
fn ordinals(s: &mut Seed) -> Lesson {
    const N: i64 = 8; // a line of eight, long enough that a place past the colour always exists
    // Five distinct places dealt from one shuffle -- four asked as positions, one
    // counted as a quantity. The places run 2..=7 so both neighbours (one before,
    // one after) are real words and there is always an empty dot left to point
    // at. Distinct places give distinct answers, so no two rounds collide even
    // though the position prompts carry no number of their own. See `Seed::spread`.
    let deal = s.spread(2, 7, 5);
    let mut rounds = Vec::new();
    for i in 0..4 {
        let p = deal[i];
        // "Last coloured" lights p dots; "first empty" lights p-1 so the gap
        // begins at the p-th. Two honestly different ordinal questions off the
        // same kind of row -- one names the end of the colour, one the start of
        // the gap -- and both answers are the p-th place.
        let last_coloured = i % 2 == 0;
        let lit = if last_coloured { p } else { p - 1 };
        let fig = Visual::Dots { rows: 1, cols: N as u32, lit: lit as u32, pair: false, struck: 0 };
        let prompt = if last_coloured {
            "Colour the dots from the left. The LAST coloured one is in which place?"
        } else {
            "Colour the dots from the left. The FIRST empty one is in which place?"
        };
        rounds.push(Round::worded(
            s,
            prompt,
            Some(fig),
            ordinal(p),
            &[ordinal(p - 1), ordinal(p + 1)],
            format!(
                "The {} place. Count along from the left: {} coloured means the colour ends at the \
                 {} dot and the empty run starts at the very next one, so either way the place in \
                 question is the {}. 'The {}' is not HOW MANY, it is WHICH ONE -- it names a spot in \
                 the line, and the spot is just how far you counted to reach it.",
                ordinal(p),
                lit,
                ordinal(lit),
                ordinal(p),
                ordinal(p),
            ),
        ));
    }
    // The contrast that is the whole point: the SAME kind of row answers "how
    // many?" with a plain number and "which place?" with an ordinal, and they
    // are different questions about different things.
    let c = deal[4];
    let fig = Visual::Dots { rows: 1, cols: N as u32, lit: c as u32, pair: false, struck: 0 };
    rounds.push(Round::numeric(
        s,
        "How MANY dots are coloured?",
        Some(fig),
        c,
        &[c + 1, c - 1],
        format!(
            "{c}. This time the answer is a plain {c}, not '{}': 'how many' asks for the SIZE of the \
             coloured group, and a size is a counting number with nothing on its end. Those very \
             same {c} dots also make the last one the {} in line -- one picture, but 'how many' and \
             'which place' are two different questions, and only one of them wears a 'th'.",
            ordinal(c),
            ordinal(c),
        ),
    ));
    Lesson {
        slug: "ordinals".into(),
        title: "Which place in the line?".into(),
        hook: "Ducks in a row -- but which one is the THIRD? 'How many' and 'which place' are not \
               the same question."
            .into(),
        idea: vec![
            "Numbers do two jobs. One is counting: three ducks, five fingers, how MANY there are. \
             The other is naming a PLACE in a line: the first duck, the third from the front, the \
             last one. 'Three' is a size you could put in any order; 'third' is one exact spot, and \
             shuffling the ducks changes which one is third without changing how many there are."
                .into(),
            "The two jobs are joined at the hip, which is why the place-words can ride on the \
             counting a child already has (`how_many`). Lay the row out left to right \
             (`number_track`) and colour the dots in one at a time: the THIRD place is simply where \
             the third dot you colour lands. So the place a thing sits in is how far you counted to \
             reach it -- position is counting with 'which one?' asked at the end instead of 'how \
             many?'. First, second, third, fourth, fifth: the counting numbers wearing a hat that \
             says WHERE."
                .into(),
        ],
        rounds,
        takeaway: "'How many' is a size; 'which place' is a spot in the line. The third place is \
                   where you land after counting three -- position is counting, asked a new way."
            .into(),
    }
}

/// The place-word for a counting number, 1 through 8 (the longest row a kid
/// ordinals round draws). Kept small on purpose: nothing here needs "ninth".
fn ordinal(p: i64) -> &'static str {
    match p {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        5 => "fifth",
        6 => "sixth",
        7 => "seventh",
        _ => "eighth",
    }
}

/// Adding THREE numbers by hunting for the pair that makes ten -- the first time
/// a child chooses the ORDER of a sum to make it easy, rather than grinding
/// left to right.
///
/// It stands on two earlier lessons and could not exist without either. From
/// `bonds_to_ten` comes knowing at a glance which two numbers make ten; from
/// `add_in_any_order` comes the licence to add them FIRST even when they are not
/// written next to each other. Distinct from `make_ten`, which bridges a single
/// pair across ten (8 + 5): here the ten is already sitting inside the three
/// numbers, hidden by their order, and the skill is spotting it. The figure is a
/// double ten-frame holding the answer -- the first row fills to ten and the rest
/// spills over -- so a child who does not yet trust the trick can still count
/// every dot and land on the same total.
fn add_three(s: &mut Seed) -> Lesson {
    // Five distinct ten-bonds and five distinct thirds, dealt from two shuffles
    // so no two rounds add the same three numbers. `a` and `b = 10 - a` are the
    // hidden ten; `c` is the leftover, drawn so every total (10 + c) is distinct
    // and fits the twenty-dot frame. The third is written BETWEEN the pair, so
    // the ten is never the first two numbers and the child has to find it. See
    // `Seed::spread`.
    let aa = s.spread(1, 9, 5);
    let cc = s.spread(2, 8, 5);
    let mut rounds = Vec::new();
    for i in 0..5 {
        let a = aa[i];
        let b = 10 - a;
        let c = cc[i];
        let total = a + b + c;
        if i == 4 {
            // Name the strategy, not just the number: which move comes first.
            // Wrong answers carry no digits, so they cannot collide with the
            // right one whatever a, b and c came out as.
            rounds.push(Round::worded(
                s,
                format!("Quick first step for {a} + {c} + {b}?"),
                Some(Visual::Dots { rows: 2, cols: 10, lit: total as u32, pair: false, struck: 0 }),
                format!("spot {a} and {b} \u{2014} they make ten"),
                &["just add left to right", "add the two biggest"],
                format!(
                    "Spot the pair that makes ten first: {a} and {b}. Then it is only ten and {c}, \
                     which is {total} \u{2014} a sum your eyes read without counting. Adding left to right \
                     reaches the same {total} but drags you across ten the hard way, and 'the two \
                     biggest' is a red herring: it is TEN you are hunting for, not the biggest number. \
                     Because order never changes a sum, you are free to take the easy pair first."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is {a} + {c} + {b}?"),
                // A double ten-frame holding the answer: the first row fills to
                // ten, the leftover spills into the second -- ten-and-a-bit.
                Some(Visual::Dots { rows: 2, cols: 10, lit: total as u32, pair: false, struck: 0 }),
                total,
                // Stopped at the ten and forgot the leftover; and a one-off slip.
                &[10, total + 1],
                format!(
                    "{total}. Do not plod left to right \u{2014} look for the pair that makes ten. Here \
                     {a} and {b} make ten, even with the {c} written between them, so add those first: \
                     ten, then {c} more is {total}. The frame shows it \u{2014} the top row fills right up \
                     to ten and only {c} spills below. Hunting for the ten turns three numbers into an \
                     easy ten-and-a-bit."
                ),
            ));
        }
    }
    Lesson {
        slug: "add-three".into(),
        title: "Adding three \u{2014} find a ten".into(),
        hook: "Three numbers to add? Do not plod left to right \u{2014} hunt for the pair that makes \
               ten, and do that bit first."
            .into(),
        idea: vec![
            "When you add three numbers, you do not have to take them in the order they are written. \
             Look first for two that make ten \u{2014} like 7 and 3, or 6 and 4 \u{2014} and add those \
             together first. Now you have a ten, and a ten plus the leftover is easy: 7 + 4 + 3 is not \
             'seven, then eleven, then fourteen', it is 'the 7 and the 3 make ten, and ten and four is \
             fourteen'. The ten was hiding inside the three numbers all along; the skill is seeing it."
                .into(),
            "This leans on two things you already have. Knowing the pairs that make ten by heart \
             (`bonds_to_ten`) is what lets you spot the ten in a blink. And the rule that numbers can \
             be added in any order (`add_in_any_order`) is what makes it allowed to grab that pair \
             first, even when a different number sits between them. It is the same idea as \
             `make_ten`, but turned around: there you SPLIT a number to build a ten; here the ten is \
             already present among the three, waiting to be found. Choosing the easy order is the \
             first real piece of mental arithmetic \u{2014} the moment adding stops being a march and \
             starts being a choice."
                .into(),
        ],
        rounds,
        takeaway: "Adding three numbers, hunt for the pair that makes ten and add it first \u{2014} order \
                   never changes a sum, and ten-and-a-bit is easy."
            .into(),
    }
}

/// The pairs that make TWENTY, on a double ten-frame -- and the quiet discovery
/// that they are the bonds to ten wearing a bigger coat.
///
/// It stands squarely on `bonds_to_ten`: once a child can fill twenty boxes and
/// see that the first ten is already full, "what makes 13 up to 20" is the very
/// same question as "what makes 3 up to 10", and the fact they already know
/// answers it. That is the point of the lesson -- not a second table to learn by
/// heart, but the first one reused. It is the middle rung between `bonds_to_ten`
/// (one frame) and `bonds_to_100` (tens instead of ones), the same move made one
/// coat larger each time. The answer is always countable: the empty boxes are
/// right there in the frame.
fn bonds_to_twenty(s: &mut Seed) -> Lesson {
    // Five distinct 'filled' counts from 11..=16, dealt from one shuffle so no
    // two rounds show the same frame or ask the same pair. Each sits above ten,
    // so the first row is always full and only the second row is still filling --
    // which is the whole insight. See `Seed::spread`.
    let deal = s.spread(11, 16, 5);
    let mut rounds = Vec::new();
    for i in 0..4 {
        let a = deal[i];
        let b = 20 - a; // the empty boxes, and the bond to twenty
        let ones = a - 10; // how far into the SECOND row the filling has reached
        rounds.push(Round::numeric(
            s,
            format!("The frame holds twenty boxes. {a} are filled. How many more to fill all twenty?"),
            // A double ten-frame: the top row fills right up to ten and the rest
            // spills into the second, so {b} empty boxes are left to count.
            Some(Visual::Dots { rows: 2, cols: 10, lit: a as u32, pair: false, struck: 0 }),
            b,
            // Took the filled count for the answer; and a one-off slip.
            &[a, b + 1],
            format!(
                "{b}. Twenty is two full rows of ten. The {a} filled boxes use up the whole top row \
                 and {ones} of the bottom one, so the empty boxes are the rest of the bottom row -- \
                 count them and there are {b}. And here is the trick: {b} is exactly what {ones} needs \
                 to make ten, because the top ten was already full. A pair to twenty is a pair to ten \
                 with a ten sitting in the bank."
            ),
        ));
    }
    // The strategy named, not just the number: a bond to twenty IS a bond to ten
    // once the first ten is full. Worded decoys so nothing can collide with the
    // answer whatever the deal was.
    let a = deal[4];
    let ones = a - 10;
    rounds.push(Round::worded(
        s,
        format!("{a} is one full ten and {ones} more. What is the quick way to see how much more makes twenty?"),
        Some(Visual::Dots { rows: 2, cols: 10, lit: a as u32, pair: false, struck: 0 }),
        format!("ask what {ones} needs to make ten"),
        &["count all twenty empty boxes one by one", format!("add another ten to {a}").as_str()],
        format!(
            "The top ten is already full, so the only row still being filled is the bottom one, where \
             {ones} boxes are in. 'How much more makes twenty?' is therefore the same question as 'how \
             much more makes {ones} up to ten?' -- a bond to ten you already know. You never have to \
             count the whole frame; fill the first ten in your head and finish the second with a fact \
             you have by heart."
        ),
    ));
    Lesson {
        slug: "bonds-to-twenty".into(),
        title: "Pairs that make twenty".into(),
        hook: "You know the pairs that make ten. The pairs that make twenty are the same ones, with a \
               full ten already in the bank."
            .into(),
        idea: vec![
            "Twenty is two tens -- two full rows of ten boxes. A pair that makes twenty is simply two \
             numbers that fill both rows between them, the way a pair that makes ten fills one row \
             (`bonds_to_ten`). Fifteen and five, thirteen and seven, twelve and eight: each pair \
             packs the frame full with nothing spare and nothing missing."
                .into(),
            "The lovely part is that this is not a new table to learn. Once the top row is full, only \
             the bottom row is still filling, so 'what makes thirteen up to twenty' is the very same \
             question as 'what makes three up to ten' -- the answer is seven either way. The bonds to \
             twenty are the bonds to ten wearing a bigger coat, exactly as the bonds to a hundred \
             (`bonds_to_100`) are the same move made in tens. Learn the pairs to ten well and you get \
             the pairs to twenty, and to a hundred, almost for free."
                .into(),
        ],
        rounds,
        takeaway: "Twenty is two tens. Fill the first ten and finishing up to twenty is just a bond to \
                   ten on the second row -- a fact you already know."
            .into(),
    }
}

/// Greatest common divisor, for reducing a fraction to its simplest form.
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Equivalent fractions -- that 2/4 and 1/2 are the SAME amount, counted in
/// different-sized pieces. This is the first time a child meets the idea that
/// two things written differently can be equal, which is the whole of algebra in
/// miniature, and the groundwork for adding fractions later (you cannot add
/// quarters to thirds until you can rename them).
///
/// Distinct from `fractions` (slug for `halves`), which reads a single fraction
/// off a pie and teaches that a bigger bottom means smaller pieces: here two
/// NAMES for one amount are the point. The equivalence is visible -- two of four
/// slices is plainly half the circle -- so nothing rests on already knowing how
/// to cancel.
fn equal_fractions(s: &mut Seed) -> Lesson {
    // Every reducible (total, shaded) on a pie small enough to read, dealt from
    // one shuffle so no two rounds show the same pie. "Reducible" is the whole
    // point: a fraction already in lowest terms has no simpler twin to find.
    let cases: Vec<(i64, i64)> = [4i64, 6, 8, 9, 10]
        .iter()
        .flat_map(|&t| (1..t).map(move |sh| (t, sh)))
        .filter(|&(t, sh)| gcd(sh, t) > 1)
        .collect();
    let deal = s.order(cases.len());
    // Simple fractions to offer as decoys; the right one is the reduced form and
    // any decoy equal in VALUE to it is dropped, so a round never has two right
    // answers dressed differently.
    let candidates: [(i64, i64); 6] = [(1, 2), (1, 3), (2, 3), (1, 4), (3, 4), (1, 5)];
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (total, shaded) = cases[deal[i]];
        let g = gcd(shaded, total);
        let (rn, rd) = (shaded / g, total / g);
        // Decoys: candidate fractions that are NOT the same amount as the answer.
        let order = s.order(candidates.len());
        let decoys: Vec<String> = order
            .iter()
            .map(|&k| candidates[k])
            .filter(|&(n, d)| n * rd != rn * d)
            .take(2)
            .map(|(n, d)| format!("{n}/{d}"))
            .collect();
        let decoy_refs: Vec<&str> = decoys.iter().map(|s| s.as_str()).collect();
        rounds.push(Round::worded(
            s,
            format!("{shaded} of {total} slices are shaded. Which is the same amount?"),
            Some(Visual::Pie { total: total as u32, shaded: shaded as u32 }),
            format!("{rn}/{rd}"),
            &decoy_refs,
            format!(
                "{rn}/{rd}. Look at the circle, not the numbers: {shaded} slices out of {total} \
                 covers exactly the same part of the cake as {rn} out of {rd}, because the slices \
                 were only cut smaller, not taken away. {shaded}/{total} and {rn}/{rd} are two \
                 names for one amount. You get from one to the other by dividing top and bottom by \
                 the same number, here {g}."
            ),
        ));
    }
    Lesson {
        slug: "equal-fractions".into(),
        title: "Same amount, different name".into(),
        hook: "2 slices out of 4 is exactly half. 2/4 and 1/2 are the same amount.".into(),
        idea: vec![
            "Two fractions can look completely different and still mean the same amount. Cut a cake \
             in two and shade one half. Now cut each half in two again, so there are four pieces \
             and two of them are shaded. Nothing about how much cake is shaded changed \u{2014} it \
             is still half \u{2014} so 1/2 and 2/4 are the same amount, just counted in smaller \
             pieces. This is the first time two different-looking things turn out to be equal, \
             which is an idea you will use for the rest of your life in maths."
                .into(),
            "The trick that makes it work: multiply, or divide, the top and the bottom by the same \
             number, and the amount stays put. 1/2 with top and bottom doubled is 2/4; 3/6 with \
             top and bottom both divided by 3 is 1/2. The SIMPLEST name is the one you reach when \
             the top and bottom share no factor left to divide out \u{2014} the fewest, biggest \
             pieces that still show the same amount. Being able to rename a fraction like this is \
             exactly what you will need later to add quarters to thirds: first you make them match."
                .into(),
        ],
        rounds,
        takeaway: "Multiply or divide the top and bottom by the same number and a fraction keeps \
                   its value \u{2014} 1/2, 2/4 and 3/6 are one amount wearing different clothes."
            .into(),
    }
}

/// Comparing fractions by SIZE, and the one thing about them that trips nearly
/// every child: a bigger bottom number means a SMALLER piece. 1/4 is less than
/// 1/2, not more, because cutting the same cake into more pieces makes each piece
/// thinner. A child who has only ever seen bigger numbers mean more reads 1/8 as
/// larger than 1/4 and is wrong for a reason nobody explained. The neighbour it
/// leans on is `pieces`, where one cake first got cut into equal parts, and
/// `equal_fractions`, which renamed a fraction; this one ORDERS them. The figure
/// is a pie cut into the losing fraction's pieces, so the thin sliver is on the
/// screen while the child picks the fatter one.
fn compare_fractions(s: &mut Seed) -> Lesson {
    // Every pair of distinct denominators worth drawing, dealt from one shuffle
    // so no two rounds compare the same two cakes. Readable pies only, so the
    // thin slice is still visibly a slice. See `Seed::spread` for why one deal.
    let dens: &[i64] = &[2, 3, 4, 5, 6, 8];
    let pairs: Vec<(i64, i64)> = dens
        .iter()
        .enumerate()
        .flat_map(|(j, &a)| dens[j + 1..].iter().map(move |&b| (a, b)))
        .collect();
    let deal = s.order(pairs.len());
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (a, b) = pairs[deal[i]];
        // a < b, so 1/a is the FATTER slice (fewer cuts) and 1/b the thinner.
        // Half the rounds ask for the bigger slice and half for the smaller, so
        // the answer is not simply "pick the little number" every time -- and so
        // a child meets the rule from both ends.
        let ask_bigger = i % 2 == 0;
        // The answer, and the fraction whose pie is DRAWN -- always the one that
        // is NOT the answer, so the picture is a help and not a giveaway.
        let (right, shown) = if ask_bigger { (a, b) } else { (b, a) };
        let fig = Some(Visual::Pie { total: shown as u32, shaded: 1 });
        let which = if ask_bigger { "bigger" } else { "smaller" };
        rounds.push(Round::worded(
            s,
            format!("Which is the {which} slice: 1/{a} or 1/{b}?"),
            fig,
            format!("1/{right}"),
            &[&format!("1/{}", if ask_bigger { b } else { a }), "same size"],
            if ask_bigger {
                format!(
                    "1/{a}. Both cakes are the same size, but 1/{a} is cut into fewer pieces, so \
                     each piece is FATTER. The bigger the bottom number the more cuts you make, and \
                     the more cuts, the thinner each slice -- 1/{b} is cut into {b} and is the \
                     skinny sliver on the screen. A bigger bottom means a smaller piece, which is \
                     the exact opposite of what the numbers look like."
                )
            } else {
                format!(
                    "1/{b}. The bottom number counts how many pieces you cut the cake into, and \
                     {b} is more cuts than {a}, so each 1/{b} piece is thinner than a 1/{a} piece. \
                     The picture shows a 1/{a} slice, the fatter one -- 1/{b} would be skinnier \
                     still. More pieces, smaller each: a bigger bottom number means a smaller slice."
                )
            },
        ));
    }
    Lesson {
        slug: "compare-fractions".into(),
        title: "The bigger the bottom, the smaller the piece".into(),
        hook: "Is 1/4 bigger or smaller than 1/2? Cut the cake and look -- smaller.".into(),
        idea: vec![
            "A fraction like 1/4 means one piece of a cake cut into four equal pieces. The bottom \
             number tells you how many pieces the WHOLE cake was cut into, and the top number how \
             many of those pieces you took. For now the top is always one -- a single slice -- so \
             all that changes between 1/2, 1/3, 1/4 and 1/8 is how many pieces the same cake was \
             cut into."
                .into(),
            "Here is the part almost everybody gets wrong at first. With whole numbers, a bigger \
             number means more. With the bottom of a fraction it is the OTHER way round: the bigger \
             the bottom number, the MORE pieces you cut the cake into, and the more pieces, the \
             SMALLER each one. So 1/8 is less than 1/4, and 1/4 is less than 1/2, even though 8 is \
             more than 4 and 4 is more than 2. Look at the slices, not the numbers: more cuts, \
             thinner slice. That is the whole lesson, and it is the thing that makes fractions feel \
             backwards until you have seen the cake."
                .into(),
        ],
        rounds,
        takeaway: "The bottom number is how many pieces the cake was cut into -- more pieces means \
                   each one is smaller. So a bigger bottom number means a SMALLER slice: 1/8 < 1/4 \
                   < 1/2."
            .into(),
    }
}

/// Addition in any order -- the commutative and associative laws, put to work
/// the way a person actually uses them: hunt down the friendly pair and add it
/// FIRST, whatever order the numbers were written in. Distinct from `make_ten`,
/// which bridges a single two-number sum across ten; this is a THREE-number sum
/// where the freedom to re-order is the whole point, so the tens-pair (or the
/// double) is deliberately placed at the ends with the awkward number stranded
/// in the middle, and the child has to move it. Distinct from `fact_families`
/// too, which only observes that a + b = b + a; here the law is spent, not just
/// noticed.
///
/// Every round's figure is the total in a double ten-frame, so a child who does
/// not yet trust the trick can count the dots and check it by hand. The teaching
/// lives in the `why`: order is free, so grab whichever pair is easiest -- two
/// that make ten, or two the same -- and the hard-looking sum falls apart.
fn add_in_any_order(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Four tens-pair rounds, each with a different middle number so no two share
    // an answer, dealt from one shuffle. See `Seed::spread`.
    let ms = s.spread(2, 9, 4);
    for &m in ms.iter() {
        let p = s.between(2, 8);
        let q = 10 - p;
        let sum = 10 + m;
        rounds.push(Round::numeric(
            s,
            format!("What is {p} + {m} + {q}?"),
            // The answer in a double ten-frame: the first row fills right to ten
            // -- which is exactly the {p}-and-{q} pair -- and the {m} spills below.
            Some(Visual::Dots { rows: 2, cols: 10, lit: sum as u32, pair: false, struck: 0 }),
            sum,
            // Stopped at the ten and forgot the middle number, and two miscounts.
            &[10, sum + 1, sum - 1],
            format!(
                "{sum}. You may add in any order, so hunt for the easy pair: {p} and {q} make ten. \
                 Add those two first \u{2014} that is the whole first row filled \u{2014} then the \
                 {m} left over, and ten and {m} is {sum}. The {m} stranded in the middle never had \
                 to be added in the middle; the order is yours to choose."
            ),
        ));
    }
    // One round where the friendly pair is a DOUBLE, not a ten, so the trick
    // reads as 'grab whatever is easiest', not only 'find the ten'. Its sum is
    // held below twelve -- under every tens-pair round above -- so no two rounds
    // can ever share an answer. See `well_formed`.
    let d = s.between(2, 4);
    let dm = s.between(2, 3);
    let dsum = 2 * d + dm;
    rounds.push(Round::numeric(
        s,
        format!("What is {d} + {dm} + {d}?"),
        Some(Visual::Dots { rows: 2, cols: 10, lit: dsum as u32, pair: false, struck: 0 }),
        dsum,
        &[2 * d, dsum + 1, dsum - 1],
        format!(
            "{dsum}. The easy pair here is not a ten \u{2014} it is the two {d}s sitting at the \
             ends. Double {d} is {}, and {} and {dm} is {dsum}. Slide the numbers so the pair you \
             like sits together; the total cannot tell the difference.",
            2 * d,
            2 * d
        ),
    ));
    Lesson {
        slug: "add-in-any-order".into(),
        title: "Add in any order".into(),
        hook: "3 + 8 + 7? Add the 3 and 7 first \u{2014} that is ten \u{2014} then the 8. The order \
               is yours."
            .into(),
        idea: vec![
            "Adding is tipping piles together, and it does not matter which two you pour in first: \
             the heap ends up the same size. So you are allowed to add numbers in whatever order \
             makes the sum easy, and the answer never changes."
                .into(),
            "That freedom is a tool. Look along the numbers for a friendly pair \u{2014} two that \
             make ten, or two the same \u{2014} and add those first. 3 + 8 + 7 looks like work until \
             you notice 3 and 7 make ten; then it is only ten and eight, which is eighteen. The \
             hard-looking middle number was never in the way. You only thought you had to go left \
             to right."
                .into(),
            "This is the same law that lets you check a sum by adding it up backwards, and it is why \
             a long shopping list can be totted up in any order you please: grab the tens, grab the \
             doubles, and mop up whatever is left."
                .into(),
        ],
        rounds,
        takeaway: "Order is free. Hunt for the pair that makes ten (or a double), add it first, and \
                   the rest is ten-and-a-bit."
            .into(),
    }
}

/// Reaching a times-table fact you have not learned by DOUBLING one you have.
/// Four is two twos and eight is two fours, so 4 × 7 is double 2 × 7 and 8 × 7
/// is double again -- a child who knows only the two times table can climb to
/// the fours and eights without memorising a single new fact. Distinct from
/// `doubles`, which doubles a single number and uses near-doubles for ADDITION;
/// here doubling is a multiplication strategy, stacking another copy of the
/// whole block underneath. Distinct from `arrays`, which draws one rectangle as
/// the answer; here the rectangle visibly GROWS, the known block then the same
/// block again, so the doubling is a thing you watch rather than a rule.
///
/// The figure is that growing rectangle: `2 × c` is the top rows, `4 × c` the
/// same again below, so a child can count the dots and see the lower half is a
/// copy of the upper. Kept to small columns so the whole grid stays countable.
fn double_to_multiply(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Each column used once -- spread(2,6,5) is the whole of 2..=6 shuffled --
    // so the four "4 ×" rounds have four different answers. The fifth round
    // climbs one more rung to "8 ×", built from "4 ×". See `Seed::spread`.
    let mut cs = s.spread(2, 6, 5);
    // The opening round is a COUNTING one (added 2026-12-31): before a child is
    // asked to KNOW 4 × c they touch the four-row block out, so the fact starts
    // as something done with a finger -- exactly what the `why` already tells
    // them ("look at the picture, the top two rows and the same again below").
    // The smallest column count is pulled to the front so the count is the
    // gentlest (4 × 2 is eight dots); the rest keep their order, so every figure
    // and answer stays distinct and the 8× round at position 4 is untouched.
    // Level 2 gains another lesson with something to touch, after today's
    // `multiples`, `doubles` and `arrays`.
    let smallest = (0..5).min_by_key(|&k| cs[k]).unwrap();
    cs.swap(0, smallest);
    for (i, &c) in cs.iter().enumerate() {
        if i == 0 {
            rounds.push(Round::count(
                format!("Touch every dot. 4 rows of {c}."),
                Visual::Dots { rows: 4, cols: c as u32, lit: (4 * c) as u32, pair: false, struck: 0 },
                format!(
                    "{}. Four rows of {c}, and 4 \u{00D7} {c} = {}. You counted it rather than \
                     remembering it: the top two rows are 2 \u{00D7} {c} = {}, and the bottom two \
                     are the very same thing again, so four {c}s is just two {c}s counted twice \
                     over. That is the whole trick of this lesson -- double the twos.",
                    4 * c,
                    4 * c,
                    2 * c
                ),
            ));
        } else if i == 4 {
            // One rung higher: eight is two fours, so double again.
            rounds.push(Round::numeric(
                s,
                format!("4 \u{00D7} {c} is {}. What is 8 \u{00D7} {c}?", 4 * c),
                Some(Visual::Dots { rows: 8, cols: c as u32, lit: (8 * c) as u32, pair: false, struck: 0 }),
                8 * c,
                // Forgot to double (left it at 4 ×), tripled instead of doubled,
                // and a miscount.
                &[4 * c, 6 * c, 8 * c + 1],
                format!(
                    "{}. Eight is two fours, so 8 \u{00D7} {c} is double 4 \u{00D7} {c}: double {} \
                     is {}. Each doubling drops another copy of the block underneath \u{2014} the \
                     picture is the {}-dot four-rows, and the same again below. This is how you \
                     climb a table you never learned: 2 \u{00D7} {c}, then double for 4 \u{00D7} {c}, \
                     then double for 8 \u{00D7} {c}.",
                    8 * c,
                    4 * c,
                    8 * c,
                    4 * c
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("2 \u{00D7} {c} is {}. What is 4 \u{00D7} {c}?", 2 * c),
                Some(Visual::Dots { rows: 4, cols: c as u32, lit: (4 * c) as u32, pair: false, struck: 0 }),
                4 * c,
                // Forgot to double, tripled instead, and a miscount.
                &[2 * c, 3 * c, 4 * c + 1],
                format!(
                    "{}. Four is two twos, so 4 \u{00D7} {c} is just 2 \u{00D7} {c} done twice: \
                     double {} and you have {}. Look at the picture \u{2014} the top two rows are \
                     your 2 \u{00D7} {c}, and the bottom two are the very same thing again. You \
                     never needed a new fact, only to double one you already had.",
                    4 * c,
                    2 * c,
                    4 * c
                ),
            ));
        }
    }
    Lesson {
        slug: "double-to-multiply".into(),
        title: "Double your way up".into(),
        hook: "Don't know 8 \u{00D7} 7? You know 2 \u{00D7} 7. Double it, double again: 14, 28, 56."
            .into(),
        idea: vec![
            "A times-table fact you do not know is often two short steps from one you do, and the \
             steps are doublings. If you know 2 \u{00D7} 6 is 12, then 4 \u{00D7} 6 is just double \
             that \u{2014} 24 \u{2014} because four sixes are two sixes counted twice over."
                .into(),
            "Keep going and 8 \u{00D7} 6 is double again: 48. Every doubling stacks another copy of \
             the row-block underneath, which you can watch in the picture as the rectangle growing \
             taller. So the hard-looking fours and eights are only the easy twos, doubled once or \
             twice."
                .into(),
            "It works because multiplying is counting equal rows, and doubling how many rows there \
             are doubles how many dots there are. It is the same reason 20 \u{00D7} 6 is ten times \
             2 \u{00D7} 6: change how many copies you have and the total changes to match."
                .into(),
        ],
        rounds,
        takeaway: "Do not memorise the fours and eights. Double the twos: 4\u{00D7} is \
                   double-double, 8\u{00D7} is double once more."
            .into(),
    }
}

/// Counting in hundreds, and the third place that opens up when you do. Ten ones
/// make a ten and ten tens make a hundred, so counting in hundreds is the same
/// 1, 2, 3 moved one seat along: 100, 200, 300. What a child takes from it is
/// PLACE VALUE -- that a digit is worth whatever its seat says, which is why a
/// whole-hundred hop bumps the hundreds digit and leaves the tens and ones alone,
/// exactly as `adding_nine`'s ten-jump bumps the tens and leaves the ones.
///
/// Distinct from `count_in_tens`, which hops by ten a row at a time for a child
/// still inside the first hundred: this is the hundreds seat and three-digit
/// numbers, the step up into them. The hops are drawn on the line, so the answer
/// is countable and nothing rests on already reading a three-digit number.
fn hundreds(s: &mut Seed) -> Lesson {
    // Six distinct hundreds-counts from one shuffle, so no two rounds hop
    // between the same pair of hundreds. See `Seed::spread`.
    let hs = s.spread(2, 8, 6);
    let mut rounds = Vec::new();
    for (i, &h) in hs.iter().enumerate() {
        let start = h * 100;
        let (a, b, c) = (start, start + 100, start + 200);
        // Three consecutive hundreds on the line; which of the three is the "?"
        // rotates, so the child counts on, fills a gap, then counts back rather
        // than making six of the identical hop.
        let (ask, given1, given2, prompt) = match i % 3 {
            0 => (c, a, b, format!("Counting in hundreds: {a}, {b}, then what?")),
            1 => (b, a, c, format!("Which hundred is missing: {a}, ?, {c}?")),
            _ => (a, b, c, format!("Count back in hundreds from {b}: what is before?")),
        };
        let marks = vec![
            Mark { at: given1 as f64, label: given1.to_string(), tone: Tone::Subject },
            Mark { at: given2 as f64, label: given2.to_string(), tone: Tone::Other },
            Mark { at: ask as f64, label: "?".into(), tone: Tone::Key },
        ];
        // A FILL round since 2026-12-31: the hundred being asked for is already
        // the bright `?` gap on the line, so the child drops the tile that
        // belongs onto the empty stone rather than picking a button -- the same
        // gesture `tens-and-ones`, `number-track` and `multiples` use, and this
        // figure was already drawn for it. Level 3 had only `negatives` and
        // `tens-and-ones` with anything to touch; this makes a third, and keeps
        // chipping at the shelf being almost all four buttons.
        rounds.push(Round::fill(
            s,
            prompt,
            Visual::Line {
                from: (start - 100) as f64,
                to: (start + 300) as f64,
                step: 100.0,
                marks,
            },
            // The hundred not-far-enough and the "moved a ten, not a hundred"
            // slip -- the real near-misses, both clear of the answer and both
            // numbers the hundreds count never lands on.
            &[ask, ask - 100, ask + 10],
            format!(
                "{ask}. Counting in hundreds goes 100, 200, 300 \u{2014} the very same 1, 2, 3 you \
                 already know, just moved one seat along to the hundreds. A whole hundred-hop \
                 bumps only the hundreds digit and leaves the tens and ones sitting at zero, which \
                 is why the jumps on the line are so big and even. That is place value: a digit is \
                 worth whatever its seat says, so the first digit of a three-figure number counts \
                 for the most."
            ),
        ));
    }
    Lesson {
        slug: "hundreds".into(),
        title: "Into the hundreds".into(),
        hook: "100, 200, 300 is just 1, 2, 3 moved up a seat. Count in hundreds.".into(),
        idea: vec![
            "Ten ones make a ten, and ten tens make a hundred \u{2014} a hundred is a square of ten \
             rows of ten. Once you can count in tens, counting in hundreds is the same thing one \
             step bigger: 100, 200, 300, 400. It is the 1, 2, 3, 4 you already know with two zeros \
             stuck on the end, because each hop is a whole hundred at once."
                .into(),
            "That is where three-digit numbers come from, and where PLACE VALUE starts to earn its \
             name. A number like 352 has three seats \u{2014} 3 in the hundreds, 5 in the tens, 2 \
             in the ones \u{2014} and the seat a digit sits in is what says how much it is worth. \
             The 3 in 352 is worth three hundred, far more than the 2, even though 3 and 2 are \
             next-door numbers. Jumping on a whole hundred changes only the hundreds seat, the same \
             way adding a ten (`adding_nine`) changes only the tens and leaves the ones alone."
                .into(),
        ],
        rounds,
        takeaway: "Counting in hundreds is counting 1, 2, 3 in a bigger seat \u{2014} a hundred-hop \
                   changes only the hundreds digit. That seat is what place value means."
            .into(),
    }
}

/// Area, as the thing you can count: how many little squares it takes to cover a
/// shape. The track's first measurement of SPACE rather than of a line
/// (`measuring`) or a line of amounts. It is deliberately the same rectangle of
/// dots as `arrays`, because that is the point -- a times table and an area are
/// one act of counting equal rows, and seeing that is worth more than being told
/// "area = length x width" as a formula. The square neighbour it leans on is
/// `arrays`; the idea it starts is square units, which is where real measuring
/// of surfaces and, later, integration all begin.
fn area(s: &mut Seed) -> Lesson {
    // Each rectangle has a DIFFERENT area, so the six rounds have six different
    // answers and no two can read as the same question -- see `well_formed`.
    // (w, h) is w squares across and h rows down; the areas are
    // 6, 8, 9, 10, 12, 14, 15, 16, 18, 20, 24, 25 -- all distinct, so dealing
    // any six of them gives six distinct answers.
    let cases: &[(i64, i64)] = &[
        (2, 3),
        (2, 4),
        (3, 3),
        (2, 5),
        (3, 4),
        (2, 7),
        (3, 5),
        (4, 4),
        (3, 6),
        (4, 5),
        (4, 6),
        (5, 5),
    ];
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (w, h) = cases[deal[i]];
        let area = w * h;
        let fig = Some(Visual::Dots {
            rows: h as u32,
            cols: w as u32,
            lit: area as u32,
            pair: false,
            struck: 0,
        });
        // The classic area mistakes make the truest distractors: ADDING the
        // sides instead of multiplying, counting the PERIMETER (the distance
        // round the edge) instead of the squares inside, and one row short.
        // Any that collide with the answer or each other are dropped and padded
        // in `Round::numeric`, so `4 x 4` losing its 2(w+h) = 16 twin is safe.
        let wrong = [w + h, 2 * (w + h), area - w];
        if i == 4 {
            // The shortcut round: the squares come in equal rows, so you may
            // multiply instead of counting -- which is the whole reason a
            // rectangle's area IS length times width.
            rounds.push(Round::numeric(
                s,
                format!("{w} in a row, {h} rows. Don't count \u{2014} work it out."),
                fig,
                area,
                &wrong,
                format!(
                    "{area}. You could count all {area} squares, but you do not have to: there are \
                     {w} in every row and {h} rows, so {w} \u{00d7} {h} = {area}. Multiplying is \
                     just a quick way to count squares that come in equal rows \u{2014} and that is \
                     exactly why a rectangle's area is 'across times down'."
                ),
            ));
        } else if i == 5 {
            // The round that makes area its own idea and not a second times
            // table: the same squares can be pushed into a different rectangle,
            // and the amount of covering does not change. The figure stays this
            // rectangle; the point lives in the reason.
            rounds.push(Round::numeric(
                s,
                format!("How many squares cover this {w} by {h}?"),
                fig,
                area,
                &wrong,
                format!(
                    "{area}. Here it is {w} across and {h} down, {w} \u{00d7} {h} = {area} squares \
                     \u{2014} but those same {area} squares would also sit as a different rectangle, \
                     pushed into a new shape with the very same covering. Area counts the squares \
                     INSIDE, not the length of the edge: change the outline, keep the squares, and \
                     the area is unchanged."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("{w} squares across, {h} rows down. How many cover it?"),
                fig,
                area,
                &wrong,
                format!(
                    "{area}. Count one row \u{2014} that is {w} squares \u{2014} and there are {h} \
                     rows just like it, so it is {w} taken {h} times: {w} \u{00d7} {h} = {area}. \
                     That count of little squares is the AREA, the amount of flat space the \
                     rectangle covers, measured in square units you can see."
                ),
            ));
        }
    }
    Lesson {
        slug: "area".into(),
        title: "Area is counting squares".into(),
        hook: "How much space does it cover? Lay little squares on it and count them.".into(),
        idea: vec![
            "Area is how much flat space a shape covers. You measure it by laying equal little \
             squares over the shape and counting them \u{2014} that many SQUARE UNITS is its area. \
             It is the same move as measuring a length by counting equal steps along a ruler \
             (`measuring`), only now the steps cover a surface instead of a line."
                .into(),
            "For a rectangle you need not count one square at a time. They come in equal rows, so \
             the area is just how many are in a row times how many rows \u{2014} across times down. \
             That is the `arrays` rectangle again: a times table and an area are one act of \
             counting equal rows, which is why the same picture answers both."
                .into(),
            "And here is the part worth keeping: the SAME number of squares can be pushed into \
             different rectangles. Twelve squares make a 3-by-4 or a 2-by-6 \u{2014} same area, \
             different shape. Area counts the squares that fill a shape, not the length of its \
             edge, so two shapes that look nothing alike can cover exactly the same amount."
                .into(),
        ],
        rounds,
        takeaway: "Area is the number of unit squares that cover a shape. For a rectangle it is \
                   across times down \u{2014} and the same squares can make different rectangles."
            .into(),
    }
}

/// Perimeter -- the distance all the way round the edge. The partner of `area`,
/// and written to stand against it: area counts the squares INSIDE, perimeter
/// counts the steps AROUND. The `area` lesson already uses the perimeter as a
/// wrong answer and warns against it; this is the lesson that makes it the right
/// answer, so a child learns the two are different measurements of the same box.
fn perimeter(s: &mut Seed) -> Lesson {
    // Six rectangles whose half-perimeters w+h are 5, 6, 7, 8, 9, 10 -- so the
    // perimeters 2(w+h) are 10, 12, 14, 16, 18, 20, all distinct, and no two
    // rounds can read as the same question. See `well_formed`.
    let cases: &[(i64, i64)] = &[(2, 3), (2, 4), (3, 4), (3, 5), (4, 5), (4, 6)];
    let deal = s.order(cases.len());
    let mut rounds = Vec::new();
    for i in 0..6 {
        let (w, h) = cases[deal[i]];
        let per = 2 * (w + h);
        let area = w * h;
        // A SHAPE, since 2026-12-28, and this lesson is why the kind exists.
        // It drew a solid block of dots before, which showed the inside while
        // the question is about the outline -- the exact confusion round four
        // then spends its whole explanation undoing. Now the outline is an
        // outline, every side carries its length, and the renderer draws the
        // edges one at a time so the figure walks the trip the question asks
        // about. The squares are still there, under it, for the round that
        // holds area and perimeter up side by side.
        let rect = |w: i64, h: i64| {
            Some(Visual::Shape {
                pts: vec![(0.0, 0.0), (w as f64, 0.0), (w as f64, h as f64), (0.0, h as f64)],
                sides: vec![w.to_string(), h.to_string(), w.to_string(), h.to_string()],
                folds: Vec::new(),
                grid: true,
                tone: Tone::Subject,
            })
        };
        let fig = rect(w, h);
        // The true mistakes: counting the squares INSIDE (that is the area, the
        // other lesson), going round only ONE of each side (w + h, half the
        // way), and forgetting that the four corner squares each sit on TWO
        // sides. Collisions are dropped and padded in `Round::numeric`.
        let wrong = [area, w + h, per - 2];
        if i == 3 {
            // The round that holds area and perimeter up side by side, because
            // the whole point is that they are different numbers for the same
            // box -- the confusion the `area` lesson flagged, met head on.
            rounds.push(Round::numeric(
                s,
                format!("This box covers {area} squares. How far is it all the way ROUND the edge?"),
                fig,
                per,
                &wrong,
                format!(
                    "{per} steps. Careful \u{2014} {area} is the AREA, the squares filling it in. The \
                     perimeter is the walk around the OUTSIDE: {w} along the top, {w} along the \
                     bottom, {h} up each side, which is {w} + {w} + {h} + {h} = {per}. Same box, two \
                     different measurements: one counts inside, one counts the edge."
                ),
            ));
        } else if i == 2 {
            // The round the seventh figure kind was built for, and one that
            // could not be asked at all while every figure was a rectangle.
            //
            // Cut a corner out of a {w} by {h} box and the perimeter does not
            // change. That is genuinely surprising, it is the moment perimeter
            // stops being a formula and goes back to being a walk, and the
            // only way to see it is to take the walk: the two new edges you
            // detour along are exactly as long as the two bits of the old
            // edges you no longer use.
            let a = 1;
            let b = 1;
            let lost = a * b;
            rounds.push(Round::numeric(
                s,
                format!(
                    "Someone has cut a corner off this {w} by {h} box. How far is it round the edge NOW?"
                ),
                Some(Visual::Shape {
                    pts: vec![
                        (0.0, 0.0),
                        (w as f64, 0.0),
                        (w as f64, (h - b) as f64),
                        ((w - a) as f64, (h - b) as f64),
                        ((w - a) as f64, h as f64),
                        (0.0, h as f64),
                    ],
                    sides: vec![
                        w.to_string(),
                        (h - b).to_string(),
                        a.to_string(),
                        b.to_string(),
                        (w - a).to_string(),
                        h.to_string(),
                    ],
                    folds: Vec::new(),
                    grid: true,
                    tone: Tone::Subject,
                }),
                per,
                &[per - 2 * lost, area - lost, w + h],
                format!(
                    "Still {per} \u{2014} exactly what it was before the corner came off. Walk it and you \
                     can see why: where you used to go straight along, you now go {a} in and {b} along \
                     and {a} back out. Those two little edges are the same length as the two pieces of \
                     the old edges you no longer walk, so the trip is the same length. The AREA did \
                     change \u{2014} there are {lost} fewer squares inside \u{2014} which is the \
                     clearest proof there is that area and perimeter are two different measurements. \
                     Taking a bite out of a shape can shrink one and leave the other alone."
                ),
            ));
        } else if i == 5 {
            // The shortcut, which is where 2 x (length + width) comes from.
            rounds.push(Round::numeric(
                s,
                format!("{w} across and {h} down. What is the distance round the edge?"),
                fig,
                per,
                &wrong,
                format!(
                    "{per}. You could count every step round the outside, but you need not: there is \
                     a top and a bottom of {w} each, and two sides of {h} each, so it is {w} + {w} + \
                     {h} + {h} = {per}. That is the same as 2 \u{00d7} ({w} + {h}) \u{2014} two of 'one \
                     long side plus one short side' \u{2014} which is the quick way to find any \
                     rectangle's perimeter."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("How many steps to walk all the way round this {w} by {h} box?"),
                fig,
                per,
                &wrong,
                format!(
                    "{per} steps. Start at a corner and count the squares along each edge: {w} across \
                     the top, {h} down the side, {w} back along the bottom, {h} up the other side. \
                     {w} + {h} + {w} + {h} = {per}. The perimeter is that whole trip round the OUTSIDE \
                     \u{2014} it says nothing about how many squares are inside."
                ),
            ));
        }
    }
    Lesson {
        slug: "perimeter".into(),
        title: "All the way round".into(),
        hook: "How far is it round the edge of a shape? Walk it, counting your steps.".into(),
        idea: vec![
            "The perimeter is the distance all the way round the outside of a shape \u{2014} the \
             length of the fence you would need to go round a field. You find it by counting the \
             steps along every edge and adding them up, back to where you started."
                .into(),
            "This is the twin of `area`, and the two are forever being muddled, so hold them apart: \
             AREA is the squares that fill a shape IN; PERIMETER is the walk round its EDGE. A box \
             can cover 12 squares and have a perimeter of 14 \u{2014} two different numbers measuring \
             two different things about the very same box."
                .into(),
            "For a rectangle there is a shortcut. It has two long sides the same and two short sides \
             the same, so the perimeter is one of each, doubled: 2 \u{00d7} (across + down). And here \
             is the surprise worth keeping \u{2014} shapes with the SAME perimeter can hold very \
             different areas, which is why a long thin field and a square one can need the same fence \
             yet grow wildly different amounts of grass."
                .into(),
        ],
        rounds,
        takeaway: "Perimeter is the distance round the edge: add up every side, or for a rectangle \
                   take 2 \u{00d7} (across + down). It is not the area \u{2014} edge, not inside."
            .into(),
    }
}

/// Square numbers -- why "squared" is called squared. A number multiplied by
/// ITSELF makes a figure that is a genuine square, n rows of n, and the whole
/// lesson leans on the picture: the answer is the count of a square of dots,
/// visible to anybody who will count it. It builds on `arrays` and `area` (a
/// square IS a rectangle with equal sides) and meets head on the mistake every
/// child makes once -- that 4 squared means 4 doubled.
fn square_numbers(s: &mut Seed) -> Lesson {
    // n from 2 to 7, squares 4, 9, 16, 25, 36, 49 -- all distinct, so the six
    // rounds have six different answers and none can repeat. See `well_formed`.
    let ns: &[i64] = &[2, 3, 4, 5, 6, 7];
    let deal = s.order(ns.len());
    let mut rounds = Vec::new();
    for i in 0..6 {
        let n = ns[deal[i]];
        let sq = n * n;
        // A full n-by-n block: the square the word is named after.
        let fig = Some(Visual::Dots { rows: n as u32, cols: n as u32, lit: (n * n) as u32, pair: false, struck: 0 });
        // The real mistakes: DOUBLING instead of squaring (the big one -- 4
        // squared read as 8), one row too few, and the next square up. Any that
        // collide are dropped and padded in `Round::numeric`.
        let wrong = [2 * n, n * n - n, (n + 1) * (n + 1)];
        if i == 2 {
            // The round that says squaring is not doubling, in as many words,
            // because that is the one error worth spending a round to kill.
            rounds.push(Round::numeric(
                s,
                format!("{n} squared is {n} times {n} \u{2014} NOT {n} + {n}. How many dots?"),
                fig,
                sq,
                &wrong,
                format!(
                    "{sq}. This is the trap: squaring is not doubling. Doubling {n} is {n} + {n} = {}, \
                     just two rows. Squaring {n} is {n} rows OF {n}, the whole block \u{2014} {n} \
                     \u{00d7} {n} = {sq}. The bigger the number, the further apart the two answers \
                     grow, so it is worth getting straight now.",
                    2 * n
                ),
            ));
        } else if i == 5 {
            // The connection to area: a square number is literally the area of
            // a square, which is where the word comes from.
            rounds.push(Round::numeric(
                s,
                format!("A square {n} across and {n} down. How many little squares fill it?"),
                fig,
                sq,
                &wrong,
                format!(
                    "{sq}. That is why we say '{n} SQUARED': the answer is the AREA of a square with \
                     side {n} (`area` again), {n} rows of {n} = {sq}. The number and the shape are the \
                     same thing \u{2014} a square number is exactly the number of tiles that tile a \
                     perfect square, which no other kind of number does."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("{n} rows of {n}. How many dots in the square?"),
                fig,
                sq,
                &wrong,
                format!(
                    "{sq}. Count a row \u{2014} that is {n} \u{2014} and there are {n} rows just like \
                     it, so it is {n} \u{00d7} {n} = {sq}. Because the rows and the columns match, the \
                     dots make a perfect square, and a number you reach this way is called a SQUARE \
                     number."
                ),
            ));
        }
    }
    Lesson {
        slug: "square-numbers".into(),
        title: "Why squared means squared".into(),
        hook: "Multiply a number by itself and the dots make a real square. That is the whole idea.".into(),
        idea: vec![
            "A square number is what you get when you multiply a number by ITSELF: 1, 4, 9, 16, 25, \
             36. They are called square because the dots really do make a square \u{2014} 3 rows of \
             3, 5 rows of 5 \u{2014} with the rows and the columns the same length."
                .into(),
            "The one thing to keep straight: squaring is not doubling. Doubling 5 is 5 + 5 = 10, two \
             rows. Squaring 5 is 5 \u{00d7} 5 = 25, five rows of five. They happen to agree at 2 (2 + \
             2 and 2 \u{00d7} 2 are both 4) and then race apart for ever after \u{2014} which is \
             exactly why that coincidence is such a good trap."
                .into(),
            "This is `area` wearing a different hat. The area of a square with side 4 is 4 \u{00d7} 4 = \
             16, and '4 squared' means the very same sum \u{2014} that is where the word comes from. So \
             a square number is the count of tiles that fill a perfect square exactly, which is a thing \
             no other number can do: you cannot lay 15 tiles into a full square, but you can lay 16."
                .into(),
        ],
        rounds,
        takeaway: "A square number is a number times itself \u{2014} n rows of n, a real square of \
                   dots. It is the area of a square, and it is never the same as doubling."
            .into(),
    }
}

/// Adding and taking ten, as the place-value fact that makes it instant: ten is
/// one whole bundle, a full row of ten, so a jump of ten drops in or lifts out
/// exactly one row and leaves the loose ones -- the ones digit -- untouched.
/// That is why 34 + 10 is 44 and 34 - 10 is 24 with no working at all. Distinct
/// from `count_in_tens` (level 1, chanting 10, 20, 30 up from nothing) and from
/// `adding_nine` (which adds ten and then adjusts by one); this is the clean
/// jump of exactly ten on any two-digit number, and the thing it teaches is
/// that the ones never move.
///
/// The figure is the ANSWER drawn in base ten -- the same bundles-and-loose-ones
/// layout `tens_and_ones`, `borrowing` and `carrying` use -- so a child counts
/// the dots to check, and because the answer shares its ones digit with the
/// start, the last partial row looks identical and only the number of full rows
/// has changed. Level 3: a reader, so the prompt does the asking and the picture
/// makes the unchanged ones visible.
fn add_and_take_ten(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct two-digit starts from one shuffle, so no two rounds jump from the
    // same number. Floored at 13 so taking ten always leaves at least three, and
    // capped at 85 so adding ten stays inside two digits. See `Seed::spread`.
    let ns = s.spread(13, 85, 6);
    for i in 0..6 {
        let n = ns[i];
        let up = i % 2 == 0; // alternate adding and taking, so both are drilled
        let r = if up { n + 10 } else { n - 10 };
        let ones = n % 10;
        // The answer in base ten: full rows of ten are the bundles, the last
        // partial row is the loose ones. `lit = r`, so the picture is exactly r.
        let fig = Visual::Dots {
            rows: (r / 10 + 1) as u32,
            cols: 10,
            lit: r as u32,
            pair: false,
            struck: 0,
        };
        if up {
            rounds.push(Round::numeric(
                s,
                format!("What is {n} add ten?"),
                Some(fig),
                r,
                // Added one not ten, added nine, and jumped the wrong way.
                &[n + 1, n + 9, n - 10],
                format!(
                    "{r}. Adding ten drops one whole new row of ten into the picture \u{2014} count \
                     it and {n} has become {r}. The loose ones at the end never moved, so the ones \
                     digit is still {ones}; only the tens went up by one. That is the whole of \
                     adding ten: a new bundle, the ones left exactly alone."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is {n} take ten?"),
                Some(fig),
                r,
                // Took one not ten, took nine, and jumped the wrong way.
                &[n - 1, n - 9, n + 10],
                format!(
                    "{r}. Taking ten lifts one whole row of ten away \u{2014} {n} becomes {r}. The \
                     loose ones are untouched, so the ones digit is still {ones}; only the tens \
                     dropped by one. Adding or taking ten never disturbs the ones, which is why \
                     you can do it in your head."
                ),
            ));
        }
    }
    Lesson {
        slug: "add-and-take-ten".into(),
        title: "Ten leaves the ones alone".into(),
        hook: "34 + 10 is 44, 34 - 10 is 24 \u{2014} the 4 never budges. Ten moves the tens, \
               nothing else."
            .into(),
        idea: vec![
            "Ten is a whole bundle: a full row of ten dots. So adding ten just drops one more \
             complete row into the picture, and taking ten lifts one away. The loose ones at the \
             end \u{2014} the ones digit \u{2014} are never touched."
                .into(),
            "That is why 34 + 10 is 44 and 34 - 10 is 24 with no working: the 4 ones stay put and \
             only the tens change by one. Once you see it as moving a whole bundle, jumping by ten \
             is the easiest step in arithmetic."
                .into(),
            "It is the same idea that makes a hundred square so handy \u{2014} move straight down a \
             row and you have added ten, because each row is exactly ten along. Adding ten is a \
             step up or down; the sideways position, which is the ones, does not change."
                .into(),
        ],
        rounds,
        takeaway: "Ten is a whole bundle. Add or take ten and only the tens digit moves; the ones \
                   stay exactly where they were."
            .into(),
    }
}

/// Benchmarking a fraction against a half -- the first number sense a child
/// builds about fractions, and the one that stops 3/8 and 5/8 looking equally
/// mysterious. A half is the landmark: a fraction is more than half when the
/// top is more than half the bottom, less when it is less, and the quick test
/// is to double the top and compare it to the bottom. Distinct from `halves`
/// (reading a fraction off a pie) and `compare_fractions` (ranking two of them
/// against each other); here everything is measured against the single most
/// useful reference point, so a child can place any fraction roughly before
/// working out anything exactly.
///
/// The figure is the pie itself, so the answer is something you see rather than
/// compute: more than half the circle coloured, or less. A reader can read the
/// fraction in the prompt (this is level 2), but the judgement is made by eye.
fn more_or_less_than_half(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Even denominators only, so "exactly half" is a real, drawable answer and
    // not a rounding fudge. Every (total, shaded) with the piece strictly inside
    // the whole, dealt from one shuffle so no two rounds show the same pie. See
    // `Seed::spread`.
    let cases: Vec<(i64, i64)> =
        [4i64, 6, 8].iter().flat_map(|&t| (1..t).map(move |sh| (t, sh))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (total, shaded) = cases[deal[i]];
        let half = total / 2;
        // Double the top and compare to the bottom: the test the lesson teaches.
        let (ans, how) = match (shaded * 2).cmp(&total) {
            std::cmp::Ordering::Greater => ("more than half", "more"),
            std::cmp::Ordering::Equal => ("exactly half", "exactly"),
            std::cmp::Ordering::Less => ("less than half", "less"),
        };
        let others: Vec<&str> = ["more than half", "exactly half", "less than half"]
            .into_iter()
            .filter(|&c| c != ans)
            .collect();
        rounds.push(Round::worded(
            s,
            format!("Is {shaded}/{total} more or less than a half?"),
            Some(Visual::Pie { total: total as u32, shaded: shaded as u32 }),
            ans,
            &others,
            format!(
                "{ans}. Half of {total} is {half}, and you have {shaded} shaded \u{2014} {shaded} \
                 is {how} than {half}, so {shaded}/{total} is {ans}. The quick test without the \
                 picture: double the top and compare it to the bottom. {shaded} doubled is {}, \
                 against {total}, which is {how}. A half is the landmark every fraction is worth \
                 measuring against first.",
                shaded * 2
            ),
        ));
    }
    Lesson {
        slug: "half-benchmark".into(),
        title: "More or less than a half".into(),
        hook: "Is 3/8 a lot or a little? Measure it against a half before anything else.".into(),
        idea: vec![
            "A half is the most useful number in all of fractions, because it is the one everybody \
             pictures instantly: half the cake, half the circle coloured in. So the first thing \
             worth asking about any fraction is not its exact size but which side of a half it \
             falls on."
                .into(),
            "The test is quick. A fraction is more than half when its top number is more than half \
             of its bottom number, and less than half when it is less. 3/8 is less than a half, \
             because 3 is less than half of 8; 5/8 is more, because 5 is more than 4. You can see \
             it in the pie without counting a thing \u{2014} is more than the circle coloured, or \
             less?"
                .into(),
            "The trick that needs no halving of odd numbers: double the top and compare it to the \
             bottom. 3/8? Double the 3 to get 6, which is less than 8, so less than half. 5/8? Ten \
             beats 8, so more than half. It is the same comparison, dodged round the awkward step \
             of halving."
                .into(),
            "Once a half is your landmark, fractions stop being a jumble of equal mysteries: 3/8 \
             and 5/8 are no longer both just 'eighths' but one a little under half and the other a \
             little over, which is most of what you need to know to use them."
                .into(),
        ],
        rounds,
        takeaway: "A half is the landmark. Double the top and compare it to the bottom: more means \
                   more than half, less means less."
            .into(),
    }
}

/// A pattern that grows by DOUBLING, not by adding the same amount each time --
/// a child's first taste of the difference between adding and multiplying your
/// way up, which is the difference between plodding and runaway growth. Distinct
/// from `patterns`, where the jump is constant and you find it once; here the
/// jump itself doubles every step, so the numbers climb far faster. Distinct
/// from `doubles`, which doubles a single number; here doubling is applied over
/// and over down a whole sequence, and the point is how fast that runs away --
/// the idea behind the fold-a-paper-to-the-Moon curio.
///
/// The figure is a row of bars, each twice the height of the one before, so the
/// leap is something a child sees rather than a rule they are told: the gap
/// itself grows every step. Whole numbers throughout -- every term is a starting
/// number shifted up by powers of two.
fn doubling_grows(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct starting numbers from one shuffle, so every round shows a
    // different doubling sequence and asks a different next term. See
    // `Seed::spread`.
    let starts = s.spread(1, 6, 6);
    for &a in starts.iter() {
        let t = [a, 2 * a, 4 * a, 8 * a];
        let next = 16 * a;
        let shown = t.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
        rounds.push(Round::numeric(
            s,
            format!("{shown}, ... what comes next?"),
            // Each bar twice the one before -- the doubling made visible.
            Some(Visual::Bars {
                bars: t
                    .iter()
                    .map(|&x| Bar { label: x.to_string(), value: x as f64, tone: Tone::Subject })
                    .collect(),
            }),
            next,
            // Added the last gap (8a + 4a) instead of doubling, added a smaller
            // gap, and stayed put on the last term.
            &[12 * a, 10 * a, 8 * a],
            format!(
                "{next}. Each number is double the one before \u{2014} {}, then {}, {}, {} \u{2014} \
                 so the next is double {}, which is {next}. Watch the bars leap: the gap itself \
                 grows every single step, which is how a doubling pattern tears away from one that \
                 only ever adds the same amount.",
                t[0], t[1], t[2], t[3], t[3]
            ),
        ));
    }
    Lesson {
        slug: "doubling-grows".into(),
        title: "The pattern that doubles".into(),
        hook: "2, 4, 8, 16 \u{2014} don't add, double. This is the pattern that reaches the Moon."
            .into(),
        idea: vec![
            "Some patterns grow by adding the same amount each time, like 3, 6, 9, 12 \u{2014} a \
             steady plod. But look at 2, 4, 8, 16: that one DOUBLES at every step, so the jump \
             itself gets bigger each time and the numbers climb much faster."
                .into(),
            "Each bar in the picture is twice the height of the one before it, so to carry the \
             pattern on you do not add anything \u{2014} you double the last number. 16 doubles to \
             32, then 64, then 128. Always double, never add."
                .into(),
            "And doubling runs away astonishingly fast. Keep doubling a single penny and inside a \
             month it is worth millions; fold a sheet of paper 42 times and it would reach the \
             Moon. That is why 'it only doubles each time' is never small news: adding plods along, \
             but doubling sprints."
                .into(),
        ],
        rounds,
        takeaway: "A doubling pattern grows by multiplying, not adding, so the next number is just \
                   the last one doubled \u{2014} and doubling always outruns adding."
            .into(),
    }
}

/// Zero -- that "none" is a number too, and the hardest one anybody ever had to
/// invent. A four-year-old meets it the first time a hand that held something
/// holds nothing, and the whole lesson is giving that emptiness a name and a
/// place at the start of counting.
///
/// This is a level-1 lesson and obeys the level-1 promise to the letter: the
/// figure IS the question. Most rounds cross a little heap out, one dot at a
/// time, until the row is all crosses -- "all gone" -- and the answer every
/// non-reader can see is none. One round shows a frame with nothing in it at
/// all, because zero is also where you start before you put anything down.
///
/// The crossed-out row is the `struck` field doing exactly the job it was added
/// for on 2026-12-17: a cross needs no English, where a dashed circle alone
/// would read as "one arriving" and say the opposite.
fn zero(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct heap sizes from one shuffle, so no two "all gone" rounds show the
    // same crossed-out row -- different pictures, and distinct distractor sets,
    // so `well_formed` does not read them as the same question. Starting at
    // three keeps every take-away round's choices clear of the {0,1,2} the
    // empty frame uses, so no two rounds collide on their keys either.
    let heaps = s.spread(3, 6, 4);
    for &n in heaps.iter() {
        rounds.push(Round::numeric(
            s,
            "How many are left?",
            // `n` empty circles, all of them crossed out: the heap taken away to
            // nothing. `lit: 0` so none are filled; `struck: n` so every one
            // wears a cross rather than a dash.
            Some(Visual::Dots { rows: 1, cols: n as u32, lit: 0, pair: false, struck: n as u32 }),
            0,
            // `n` is "forgot to take any away", 1 is "surely one is always left".
            // Both are the real wrong idea a child has about zero, and both stay
            // clear of the answer.
            &[n, 1],
            format!(
                "None \u{2014} zero. All {n} are crossed out, so nothing is left, and the number \
                 for nothing is 0. Zero is the one number you cannot point at a pile of, which \
                 is why people counted for thousands of years before anybody wrote it down. But \
                 an empty hand is as real a count as a full one, and giving it a name is what \
                 lets you say how many are left when the answer is none."
            ),
        ));
    }
    // And the empty frame: zero is also where counting starts, before a single
    // thing is put down. A distinct picture (nothing struck, nothing lit) and
    // distinct choices {0,1,2}, so it is its own question.
    rounds.push(Round::numeric(
        s,
        "How many?",
        Some(Visual::Dots { rows: 1, cols: 4, lit: 0, pair: false, struck: 0 }),
        0,
        &[1, 2],
        "None \u{2014} zero. The circles are empty, so there is nothing to count, and nothing \
         has a number of its own: 0. It is the number you start from, the one before one, and \
         the reason counting can begin at all \u{2014} you have zero before you pick up the first.",
    ));
    Lesson {
        slug: "zero".into(),
        title: "None is a number".into(),
        hook: "When it is all gone, how many? That is a number too.".into(),
        idea: vec![
            "Take the last thing out of your hand and your hand is not broken \u{2014} it just \
             holds none. That none has a name, zero, and a shape, 0, and it is a number exactly \
             like one or five."
                .into(),
            "Zero is the hardest number anybody ever invented, and people counted for thousands \
             of years without it. You cannot point at a pile of nothing. But it is the number \
             you start from before you pick anything up, and the answer when you take everything \
             away \u{2014} and without it you could not write ten, which is a one and a nothing \
             standing side by side."
                .into(),
        ],
        rounds,
        takeaway: "Nothing left is still an answer, and its name is zero \u{2014} the number you \
                   start counting from."
            .into(),
    }
}

/// Digits and numbers -- that the written mark is not the amount, and that
/// there are only ten marks to learn. A child who can count to seven does not
/// automatically connect "seven things" with the squiggle 7; this lesson builds
/// that bridge and names the system underneath it. It is the step `place_value`
/// then stands on: once you know a digit is a code for an amount, the column
/// trick has something to be a trick ABOUT.
///
/// Level 2, because it asks a reader to match an amount to its symbol rather
/// than only to count -- but the amount is still shown as dots, so the bridge is
/// built by counting rather than by recall.
fn digits_and_numbers(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct amounts from 0..9 in one shuffle, so every round shows a
    // different ten-frame and asks for a different digit. See `Seed::spread`.
    let amounts = s.spread(0, 9, 5);
    for &n in amounts.iter() {
        // Two neighbouring digits as distractors, both kept inside 0..9 so no
        // choice is "10" -- which is two digits and would muddle the one idea
        // the round is making. `numeric` dedups, but these are already distinct.
        let (w1, w2) = match n {
            0 => (1, 2),
            9 => (8, 7),
            _ => (n + 1, n - 1),
        };
        rounds.push(Round::numeric(
            s,
            "Which digit writes this many?",
            // A ten-frame filled to `n`, so the amount is countable and a full
            // top row is a visible five -- the same figure `subitise` leans on.
            Some(Visual::Dots { rows: 2, cols: 5, lit: n as u32, pair: false, struck: 0 }),
            n,
            &[w1, w2],
            format!(
                "{n}. Count the dots \u{2014} there are {n} \u{2014} and the mark that means {n} is \
                 the digit {n}. The shape is not the {n}-ness: the dots are the number, and the \
                 digit is only its name on paper, a shape everybody agreed on long ago. There \
                 are just ten of these marks, 0 to 9, and every number there is gets written \
                 from the same ten."
            ),
        ));
    }
    Lesson {
        slug: "digits-and-numbers".into(),
        title: "Ten little marks".into(),
        hook: "Only ten symbols, and they write every number there is.".into(),
        idea: vec![
            "Count on your fingers and you run out at ten. But numbers never run out \u{2014} so \
             how do we write the ones past our fingers? The trick is that there are only ten \
             marks, 0 1 2 3 4 5 6 7 8 9, and we reuse them for everything."
                .into(),
            "A digit is not the same thing as a number. The mark 7 is a shape people agreed \
             means this many; count the dots and THAT is the number, the 7 is only its name \
             written down. Learn which mark goes with each amount and you can read and write \
             any number at all, however big \u{2014} because all of them are built from these \
             same ten symbols."
                .into(),
        ],
        rounds,
        takeaway: "There are only ten digits, 0 to 9. Each is a name for an amount, and every \
                   number is written from these ten."
            .into(),
    }
}

/// Negatives -- that below zero is a DIRECTION, not a curiosity. Where
/// `below_zero` meets the phenomenon (a thermometer falling past zero, and which
/// reading is the colder), this meets the STRUCTURE: every number has an
/// opposite, the same distance from zero but on the far side, and taking the
/// opposite twice brings you home. Owing three pounds, three steps back, three
/// floors below the ground -- all the one idea, that a minus sign turns a number
/// round to face the other way.
///
/// Level 3, and it reuses the number line `below_zero` already proved on: the
/// answer is always a mark you can count to, so a child who cannot yet reason
/// about signs can still walk the line and land on it.
fn negatives(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Six distinct magnitudes from one shuffle, so no two rounds mirror the same
    // number -- every figure different, every answer distinct. See `Seed::spread`.
    let mags = s.spread(1, 9, 6);
    for (i, &m) in mags.iter().enumerate() {
        // A window just wide enough to show the number and its mirror, with a
        // tick of air each side so neither sits on the edge. The given number
        // is marked and zero is a quiet landmark in the middle; the opposite is
        // left UNmarked, because finding it is the whole exercise now.
        //
        // A PLACING round since 2026-12-29. The opposite of a number is a place
        // on the line -- the mirror of the given number across zero -- so the
        // truthful way to answer is to put a finger ON it, counting the same
        // distance out the other side. Four buttons let a child be right by
        // elimination without ever locating the mirror; placing cannot be.
        // `Round::place` guarantees the target sits on a drawn tick: it is a
        // whole number inside the window and the line steps by one.
        let line = |given: i64, given_label: String| Visual::Line {
            from: (-(m + 2)) as f64,
            to: (m + 2) as f64,
            step: 1.0,
            marks: vec![
                Mark { at: 0.0, label: "0".into(), tone: Tone::Quiet },
                Mark { at: given as f64, label: given_label, tone: Tone::Other },
            ],
        };
        if i % 2 == 0 {
            // The opposite of a POSITIVE is a negative.
            rounds.push(Round::place(
                format!("Put your finger on the opposite of {m}."),
                line(m, m.to_string()),
                (-m) as f64,
                format!(
                    "\u{2212}{m}. The opposite of a number sits the same distance from zero, but \
                     on the other side \u{2014} so {m} steps RIGHT of zero becomes {m} steps LEFT, \
                     which is \u{2212}{m}. Think of owing {m} pounds, or {m} floors below the ground: \
                     the minus sign does not make the {m} smaller, it turns it round to face the \
                     other way."
                ),
            ));
        } else {
            // ...and the opposite of a NEGATIVE is back to the positive.
            rounds.push(Round::place(
                format!("Put your finger on the opposite of \u{2212}{m}."),
                line(-m, format!("\u{2212}{m}")),
                m as f64,
                format!(
                    "{m}. The opposite of \u{2212}{m} is {m}, because turning round twice leaves you \
                     facing the way you started: zero is the mirror, and {m} and \u{2212}{m} are each \
                     other's reflection. Paying back the {m} pounds you owed leaves you level \u{2014} \
                     the opposite of owing is having."
                ),
            ));
        }
    }
    Lesson {
        slug: "negatives".into(),
        title: "The other side of zero".into(),
        hook: "A minus sign turns a number round to face the other way.".into(),
        idea: vec![
            "Zero is not the end of the number line \u{2014} it is the middle. For every number to \
             the right there is one the same distance to the LEFT, its opposite: 3 and \u{2212}3, 7 \
             and \u{2212}7. The minus sign is the instruction 'the other way'."
                .into(),
            "That is what lets numbers say more than how many. They can say which DIRECTION, or \
             which side of nothing: money owed instead of held, steps back instead of forward, \
             floors below the ground instead of above it. And the opposite of an opposite is the \
             number itself \u{2014} turn round twice and you face where you began \u{2014} which is why \
             the opposite of \u{2212}3 is just 3."
                .into(),
        ],
        rounds,
        takeaway: "Every number has an opposite the same distance from zero on the far side, and a \
                   minus sign is the instruction to face the other way."
            .into(),
    }
}

/// Coordinates: two numbers name a place -- the number line, twice.
///
/// The idea is that a single number names a spot on a LINE, but a spot on the
/// FLAT page needs two: how far across, then how far up. The grid is drawn
/// centred on zero, so the corner the child counts from is the middle cross,
/// and a star sits up-and-right of it. The order is the whole lesson: (3, 2) is
/// not (2, 3), which is why half the rounds are "which pair", with the swapped
/// pair sitting right there as the tempting wrong answer.
fn coordinates(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Six distinct places from one shuffle, so no two rounds draw the same star.
    // Across is dealt from 2..=7 so there is always a step to its LEFT for the
    // "how far across" distractors; up from 1..=6. See `Seed::spread`.
    let xs = s.spread(2, 7, 6);
    let ys = s.spread(1, 6, 6);
    let pts: Vec<(i64, i64)> = (0..6)
        .map(|i| {
            let x = xs[i];
            let mut y = ys[i];
            // Across and up must differ, or the swapped pair (y, x) is the same
            // pair and the "which pair" round has two identical buttons.
            if y == x {
                y = if y == 6 { 1 } else { y + 1 };
            }
            (x, y)
        })
        .collect();

    // The star, and the two legs that reach it: across from the origin, then up.
    // Which leg is the question, and which is given, changes with the round.
    let scene = |x: i64, y: i64, across: (&str, Tone), up: (&str, Tone)| Visual::Plane {
        span: (x.max(y) as f64) + 1.0,
        arrows: vec![
            Arrow {
                from: (0.0, 0.0),
                to: (x as f64, 0.0),
                label: across.0.into(),
                tone: across.1,
            },
            Arrow {
                from: (x as f64, 0.0),
                to: (x as f64, y as f64),
                label: up.0.into(),
                tone: up.1,
            },
        ],
        dots: vec![Dot { at: (x as f64, y as f64), label: "\u{2b50}".into(), tone: Tone::Key }],
        fill: vec![],
    };

    for (i, &(x, y)) in pts.iter().enumerate() {
        match i % 3 {
            // Count one leg: how far ACROSS, with the up-distance given. The
            // answer is the MIDDLE of its three choices (one short, one long),
            // which also keeps it from ever colliding with an "up" round, where
            // the answer is the smallest.
            0 => rounds.push(Round::numeric(
                s,
                format!("\u{2b50} is {y} steps up. How many steps ACROSS to reach it?"),
                Some(scene(x, y, ("?", Tone::Key), (&y.to_string(), Tone::Quiet))),
                x,
                &[x - 1, x + 1],
                format!(
                    "{x}. Start at the middle cross and count the squares along the bottom to get \
                     under the star: {x}. The 'up' part does not change how far ACROSS it is -- \
                     across is one question, up is a different one, and this round only asks the \
                     first. That is the whole reason a place needs TWO numbers and a line needs \
                     only one."
                ),
            )),
            // The other leg: how far UP, with the across-distance given. Answer
            // is the SMALLEST of its choices, so it differs in shape from an
            // "across" round and the two can never read as the same question.
            1 => rounds.push(Round::numeric(
                s,
                format!("\u{2b50} is {x} steps across. How many steps UP to reach it?"),
                Some(scene(x, y, (&x.to_string(), Tone::Quiet), ("?", Tone::Key))),
                y,
                &[y + 1, y + 2],
                format!(
                    "{y}. Now count the squares going UP from the bottom to the star: {y}. Across \
                     tells you which column, up tells you which floor of it -- you need both to \
                     land on one spot, because many places are {x} across and only one of them is \
                     also {y} up."
                ),
            )),
            // Both legs, as a pair -- and the order is the lesson. The swapped
            // pair sits right there as the wrong answer a child reaching for it
            // has to rule out by looking.
            _ => {
                let off = if y == 6 { y - 1 } else { y + 1 };
                rounds.push(Round::worded(
                    s,
                    "Count across first, then up. Which pair of numbers names \u{2b50}?".to_string(),
                    Some(scene(x, y, (&x.to_string(), Tone::Subject), (&y.to_string(), Tone::Other))),
                    format!("({x}, {y})"),
                    &[&format!("({y}, {x})"), &format!("({x}, {off})")],
                    format!(
                        "({x}, {y}): {x} across, then {y} up, always in that order. ({y}, {x}) is \
                         the same two numbers swapped, and it points at a DIFFERENT place -- that \
                         is why the order is agreed in advance and never guessed. The first number \
                         is always the across one, the second always the up one."
                    ),
                ));
            }
        }
    }

    Lesson {
        slug: "coordinates".into(),
        title: "Two numbers for a place".into(),
        hook: "One number finds a spot on a line. A spot on the page needs two.".into(),
        idea: vec![
            "A single number can say where you are on a LINE -- step 3, step 7. But a star on the \
             flat page is not on a line, it is somewhere on a whole field, and one number cannot \
             find it. So you use two: first how far ACROSS from the corner, then how far UP. The \
             two of them written together, like (3, 2), are the star's address."
                .into(),
            "The order is the whole trick, and it is agreed in advance so nobody has to guess: \
             across first, up second. (3, 2) means 3 across and 2 up; (2, 3) means 2 across and 3 \
             up, which is a different place entirely. It is exactly the number line used twice -- \
             once lying down, once standing up -- and from here it grows into graphs, maps, and \
             every picture in mathematics that has two directions in it."
                .into(),
        ],
        rounds,
        takeaway: "A place on the page is named by two numbers -- across, then up -- and swapping \
                   them names a different place, so the order is never guessed."
            .into(),
    }
}

/// A letter for a number: a box standing in for a value you have not found yet.
///
/// The first algebra, and it rests on two things the child already has: a
/// balance that must stay level, and fact families (that 3 + 4 = 7 carries 7 -
/// 4 = 3 inside it). The box □ is the unknown; finding it is undoing the
/// addition. The figure keeps it countable -- the known part is filled in, the
/// box is the outlined dots -- so a child who cannot yet reason it out can still
/// count it, which is how the reasoning gets learned.
fn a_letter_for_a_number(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Six distinct hidden values from one shuffle, so every round's answer
    // differs and no two rounds are the same question. The known part added is
    // dealt from a second shuffle. See `Seed::spread`.
    let boxes = s.spread(1, 6, 6);
    let adds = s.spread(1, 6, 6);

    for i in 0..5 {
        let hidden = boxes[i];
        let a = adds[i];
        let total = hidden + a;
        // A single strip of `total` cells: the known `a` filled in, the box the
        // outlined remainder. Count the outlined dots and you have the box.
        let strip = Visual::Dots { rows: 1, cols: total as u32, lit: a as u32, pair: false, struck: 0 };
        rounds.push(Round::numeric(
            s,
            format!("A box and {a} together make {total}. How many hide in the box?"),
            Some(strip),
            hidden,
            // Adding when you should take away gives total + a; naming the whole
            // total forgets the box is only PART of it. Both are the real slip.
            &[total + a, total],
            format!(
                "{hidden}. The box is a number in hiding, and {a} of the {total} are already \
                 showing -- so the box holds what is left when you take the {a} away: {total} - \
                 {a} = {hidden}. You do NOT add the {a} back on; finding a hidden number means \
                 UNDOING what was done to it, and {a} was added, so you subtract. That undoing is \
                 the whole of early algebra."
            ),
        ));
    }

    // The same box twice -- the point being that one symbol means one number
    // wherever it appears, so two boxes share a value and the total splits in
    // two. Guaranteed even, and the two rows ARE the two boxes.
    let each = boxes[5];
    let total = each * 2;
    rounds.push(Round::numeric(
        s,
        format!("A box plus the SAME box makes {total}. How many in each box?"),
        Some(Visual::Dots { rows: 2, cols: each as u32, lit: total as u32, pair: false, struck: 0 }),
        each,
        // Forgetting to split gives the whole total; one off is a miscount.
        &[total, each + 1],
        format!(
            "{each}. Both boxes are the SAME box, so they hold the SAME number -- that is what a \
             letter or a box promises: one value, everywhere it appears. Two of them make {total}, \
             so each is half: {total} shared into 2 is {each}. The two rows are the two boxes, and \
             they match because they must."
        ),
    ));

    Lesson {
        slug: "a-letter-for-a-number".into(),
        title: "The box that hides a number".into(),
        hook: "Put a box where a number should be, and work out what it must be.".into(),
        idea: vec![
            "Sometimes you do not know a number yet, but you know something it has to do. So you \
             draw a box where it goes -- a box and 3 make 7 -- and the box stands for the number \
             you are about to find. A grown-up writes a letter instead of a box, n or x, but it \
             means exactly the same thing: a number in hiding, with a clue attached."
                .into(),
            "Finding it is UNDOING. If 3 was added to the box to make 7, then taking 3 back off 7 \
             gives the box: 4. That is the whole of early algebra -- the two sides of a balance \
             must stay level, so whatever you do to one you do to the other, and you peel away \
             what was done until the box stands alone. And a box means ONE number wherever it \
             appears: two of the same box make double, so the same box twice making 8 is 4 and 4."
                .into(),
        ],
        rounds,
        takeaway: "A box (or a letter) is a number you have not found yet; you find it by undoing \
                   what was done to it, and the same box always means the same number."
            .into(),
    }
}

/// Place value: the column a digit sits in says how much it is worth, and each
/// column is worth ten times the one to its right.
///
/// `tens-and-ones` teaches that the 4 in 47 means forty; this teaches the SYSTEM
/// that fact is one case of -- that a digit's worth is decided by its column,
/// that each column up is a tenfold jump, and the punchline that falls out:
/// position beats face value, so the 2 in two-hundred outweighs a lone 9. The
/// bars make the tenfold ladder visible -- the hundreds bar dwarfs the ones --
/// which a column of digits never can.
fn place_value(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Six distinct digits from one shuffle, 2..=9: away from 1 so each column's
    // worth is plainly larger, and never 0. See `Seed::spread`.
    let ds = s.spread(2, 9, 6);

    // The same digit in three columns, as three bars growing tenfold. The asked
    // column keeps its length (so it can be read off) but hides its number.
    let worths = |d: i64, ask: usize| -> Visual {
        let cols = [("ones", d), ("tens", d * 10), ("hundreds", d * 100)];
        Visual::Bars {
            bars: cols
                .iter()
                .enumerate()
                .map(|(idx, &(name, val))| {
                    if idx == ask {
                        Bar { label: format!("{d} in the {name} = ?"), value: val as f64, tone: Tone::Key }
                    } else {
                        Bar {
                            label: format!("{d} in the {name} = {val}"),
                            value: val as f64,
                            tone: Tone::Quiet,
                        }
                    }
                })
                .collect(),
        }
    };

    // Four rounds: what a digit is worth in a named column, tens and hundreds by
    // turns. The answer is the digit scaled by the column; the tempting wrong
    // answer is the digit's bare face value, which is the whole misconception.
    for i in 0..4 {
        let d = ds[i];
        if i % 2 == 0 {
            rounds.push(Round::numeric(
                s,
                format!("The digit {d} sits in the TENS column. What is it worth there?"),
                Some(worths(d, 1)),
                d * 10,
                &[d, d * 100],
                format!(
                    "{}. A {d} in the tens column is not {d} -- it is {d} tens, which is {}. The \
                     column is the whole message: the same {d} is worth {d} in the ones, {} in the \
                     tens, {} in the hundreds, ten times more at every step to the LEFT. That \
                     tenfold ladder is how ten symbols write every number there is.",
                    d * 10,
                    d * 10,
                    d * 10,
                    d * 100
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("The digit {d} sits in the HUNDREDS column. What is it worth there?"),
                Some(worths(d, 2)),
                d * 100,
                &[d, d * 10],
                format!(
                    "{}. In the hundreds column a {d} means {d} hundreds: {}. It climbed two \
                     columns from the ones, so it grew tenfold and then tenfold again -- {d}, then \
                     {}, then {}. Every column you move left multiplies the worth by ten, and that \
                     one rule is the entire trick of writing numbers.",
                    d * 100,
                    d * 100,
                    d * 10,
                    d * 100
                ),
            ));
        }
    }

    // Two rounds driving the punchline home: position outranks the digit itself.
    // The SMALLER digit is parked in the higher column, so face value lies and
    // the bar lengths tell the truth.
    let compare = |small: i64, large: i64| Visual::Bars {
        bars: vec![
            Bar { label: format!("the {small}, in the hundreds"), value: (small * 100) as f64, tone: Tone::Key },
            Bar { label: format!("the {large}, in the ones"), value: large as f64, tone: Tone::Other },
        ],
    };
    for &(a, b) in &[(ds[4], ds[5]), (ds[0], ds[1])] {
        let small = a.min(b);
        let large = a.max(b);
        rounds.push(Round::worded(
            s,
            format!(
                "A {small} sits in the hundreds column. A {large} sits in the ones column. Which is \
                 worth MORE?"
            ),
            Some(compare(small, large)),
            format!("the {small}"),
            &[&format!("the {large}"), "they are worth the same"],
            format!(
                "The {small}. It looks smaller, but it is in the hundreds column, so it is worth \
                 {}, while the {large} in the ones is worth only {large}. Where a digit sits beats \
                 how big the digit is -- a small number high up outweighs a big one low down, which \
                 is why you read a number from the LEFT, biggest column first.",
                small * 100
            ),
        ));
    }

    Lesson {
        slug: "place-value".into(),
        title: "The column says how much".into(),
        hook: "The same digit is worth ten times as much one column to the left.".into(),
        idea: vec![
            "We have only ten symbols, 0 to 9, yet we write every number there is. The trick is \
             that a digit's worth is not fixed -- it is decided by the COLUMN it sits in. A 5 in \
             the ones column is five; the same 5 in the tens column is fifty; in the hundreds, \
             five hundred. The digit never changed. Its place did."
                .into(),
            "And the columns climb in a fixed way: each one to the left is worth exactly ten times \
             the one to its right. Ones, tens, hundreds, thousands -- tenfold every step. Two \
             things follow. You can write any size of number by adding columns. And position beats \
             face value: a 2 in the hundreds column, worth two hundred, outweighs a lonely 9 in \
             the ones -- which is why you read a number from the left, from the biggest column \
             down."
                .into(),
        ],
        rounds,
        takeaway: "A digit's worth is its face value times its column, and each column left is \
                   tenfold more -- so where a digit sits matters more than what the digit is."
            .into(),
    }
}

/// Nearer: comparing two DISTANCES rather than two amounts -- the first time
/// "how far" is the question, and the seed of rounding, estimation and measuring.
///
/// A level-1 lesson, so it obeys the no-reading promise: a flag sits on the
/// number line and two numbered dots sit elsewhere, and the answer is the dot
/// whose run of ticks to the flag is shorter. A four-year-old wins by looking --
/// one dot is plainly closer -- or by counting the gaps, so no round is ever
/// unwinnable. It is distinct from `more-or-fewer`, which weighs how BIG two
/// amounts are; here both the size and the comparison are about DISTANCE along
/// the line, which is the idea the ruler, the thermometer and "round to the
/// nearest ten" all stand on.
fn nearer(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five distinct flag positions from one shuffle, kept to 3..=7 so a near dot
    // one step out and a far dot three steps out both stay on the 0..10 line. No
    // two rounds share a flag, so every figure differs and every answer is
    // distinct. See `Seed::spread`.
    let flags = s.spread(3, 7, 5);
    for (i, &f) in flags.iter().enumerate() {
        // The near dot is one step from the flag, the far dot three -- so the
        // nearer is never a toss-up, and the side they sit on alternates so the
        // answer is not always on the same hand.
        let (near, far) = if i % 2 == 0 { (f - 1, f + 3) } else { (f + 1, f - 3) };
        rounds.push(Round::numeric(
            s,
            "Which number is nearer the flag?",
            Some(Visual::Line {
                from: -1.0,
                to: 11.0,
                step: 1.0,
                marks: vec![
                    Mark { at: f as f64, label: "\u{1f6a9}".into(), tone: Tone::Key },
                    Mark { at: near as f64, label: near.to_string(), tone: Tone::Subject },
                    Mark { at: far as f64, label: far.to_string(), tone: Tone::Other },
                ],
            }),
            near,
            // The far dot -- the whole point is not to pick it -- and the flag's
            // own number, the "I picked where the flag is" slip.
            &[far, f],
            format!(
                "{near}. Put a finger on each dot and hop along the line to the flag, counting the \
                 jumps: {near} is only 1 hop away, {far} is 3. Nearer means fewer hops, so {near} \
                 wins -- and notice it is not about which NUMBER is bigger, only about which sits \
                 closer on the line. That is how a ruler and 'round to the nearest ten' both work."
            ),
        ));
    }
    Lesson {
        slug: "nearer".into(),
        title: "Which is nearer?".into(),
        hook: "Not which is bigger -- which is closer along the line.".into(),
        idea: vec![
            "A flag sits somewhere on the number line, and two dots sit elsewhere. The question \
             is not which dot is the bigger number -- it is which one is CLOSER to the flag. Put \
             a finger on a dot and hop stone to stone until you reach the flag; the dot that took \
             fewer hops is the nearer one."
                .into(),
            "This is the first time the question is 'how far', not 'how many', and distance is a \
             new kind of thing to measure. A dot can be a big number and still be close, or a \
             small number and far away -- nearness is about the GAP, not the size. It is the idea \
             underneath a ruler, a thermometer, and rounding a number to the nearest ten: all of \
             them ask which marked spot your number is closest to."
                .into(),
        ],
        rounds,
        takeaway: "Nearer means a shorter run of hops along the line -- a question about the gap, \
                   not about which number is bigger."
            .into(),
    }
}

/// Ordinal number -- first, second, third -- the one kind of number a child
/// meets early and nobody writes a lesson for, because it hides inside
/// counting. The gap it fills: every other counting lesson here asks HOW MANY
/// (the size of a group); this one asks WHICH PLACE (the position of one thing
/// in an order), and the two are muddled constantly because the move to answer
/// both is the same -- counting.
///
/// The figure carries the whole question with no reading. A flag is the finish
/// line, the dots behind it are runners lined up, and one runner wears a star.
/// Counting the runners from the flag to the star gives its PLACE. A four-year-
/// old does exactly that with a finger, which is the level-1 promise, and the
/// tempting wrong answer is built in: the total number of runners. The star can
/// be third while six runners stand in the line, and a child who answers "six"
/// has given the size of the group instead of the position in it -- which is
/// the one confusion this lesson exists to pull apart.
///
/// The star is never the last runner, so its place is never the total, which is
/// what keeps the "how many" slip a genuinely wrong answer rather than an
/// accidental right one. Each round stars a different runner, so no two figures
/// are the same and no two answers agree -- the level-1 rule that a picture
/// which is the whole question cannot have two answers.
fn which_place(s: &mut Seed) -> Lesson {
    let n: i64 = 6;
    // A distinct place for each round, dealt from one shuffle so practise-more
    // re-rolls the order and no two rounds star the same runner. Capped at
    // `n - 1` so the star is never last and its place is never the total.
    let places = s.spread(1, n - 1, 5);
    let ordinal = |p: i64| match p {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        _ => "fifth",
    };
    let mut rounds = Vec::new();
    for &p in places.iter() {
        // The flag (finish line) at 0, then the runners at 1..=n. The starred
        // runner wears a star and is drawn in the subject tone; the rest are
        // plain, unlabelled dots, so nothing but counting tells you the place.
        let mut marks = vec![Mark { at: 0.0, label: "\u{1f6a9}".into(), tone: Tone::Key }];
        for k in 1..=n {
            let star = k == p;
            marks.push(Mark {
                at: k as f64,
                label: if star { "\u{2b50}".into() } else { String::new() },
                tone: if star { Tone::Subject } else { Tone::Quiet },
            });
        }
        let ord = ordinal(p);
        rounds.push(Round::numeric(
            s,
            "Which place did the star come?",
            Some(Visual::Line { from: 0.0, to: (n + 1) as f64, step: 1.0, marks }),
            p,
            // The total -- "I counted all the runners" -- is the slip the whole
            // lesson is about. `p + 1` is the ordinary one-place-out miscount.
            &[n, p + 1],
            format!(
                "{ord} \u{2014} {p}. Start at the flag and count the runners up to the star, \
                 and you land on {p}, so the star came {ord}. That is its PLACE, not how many \
                 runners there are: {n} runners stand in the line, but the star is still only \
                 {ord}. Place counts from the finish and stops at your runner; how many counts \
                 every runner there is."
            ),
        ));
    }
    Lesson {
        slug: "which-place".into(),
        title: "Which place?".into(),
        hook: "First, second, third \u{2014} where in the line, not how many.".into(),
        idea: vec![
            "A flag is the finish line and the dots behind it are runners lined up, with one \
             runner wearing a star. Count the runners from the flag until you reach the star: \
             that number is the place it came \u{2014} first, second, third."
                .into(),
            "This is a new kind of number, and an easy one to muddle. \"How many\" counts a \
             whole group and gives its size; \"which place\" points at one thing in an order \
             and gives its position. The star can be third even when six runners stand in the \
             line, so the two answers come apart \u{2014} and telling them apart is the start \
             of ordinal numbers, of dates and floors and finishing places, and of reading a \
             list by its order rather than by how long it is."
                .into(),
        ],
        rounds,
        takeaway: "A place is where a thing sits in the line, counted from the start \u{2014} \
                   not how many things there are."
            .into(),
    }
}

/// Square root: the side you would need, read back off the area. The exact
/// inverse of `square-numbers` -- that lesson squares a side to get the area;
/// this one undoes it, starting from the block of tiles and asking what side
/// built it.
///
/// The figure is the same perfect n-by-n block, and the answer is the length of
/// one edge -- countable, a child can tell a row. The tempting wrong answer is
/// the AREA itself, the slip of handing back the number you were given; naming
/// that out loud is the point of the lesson, along with the fact that most
/// numbers make no full square at all, which is the crack `not-a-fraction` later
/// prises open.
fn square_root(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Sides 3..=8, dealt distinct, so six different areas and six different
    // answers -- no round can repeat another. Squares run 9..64, a block that
    // fits the grid. See `Seed::spread`.
    let sides: &[i64] = &[3, 4, 5, 6, 7, 8];
    let deal = s.order(sides.len());
    for i in 0..6 {
        let n = sides[deal[i]];
        let sq = n * n;
        let fig = Some(Visual::Dots { rows: n as u32, cols: n as u32, lit: sq as u32, pair: false, struck: 0 });
        // The real slips: handing back the AREA instead of the side, and a
        // miscount of one row. Collisions are dropped in `Round::numeric`.
        let wrong = [sq, n + 1];
        let round = if i == 2 {
            // The round that names the operation: the root undoes the square.
            Round::numeric(
                s,
                format!("{sq} tiles make a perfect square. The side is the square ROOT of {sq} -- what is it?"),
                fig,
                n,
                &wrong,
                format!(
                    "{n}. The square root asks the squaring question backwards: squaring turns a \
                     side into an area, {n} \u{00d7} {n} = {sq}; the root turns the area back into \
                     the side, so the root of {sq} is {n}. It is not {sq} -- that is the area you \
                     started with, the whole block, not one edge of it. Every square has a side, \
                     and finding it from the area is all a square root ever means."
                ),
            )
        } else if i == 5 {
            // The crack: most numbers are not perfect squares at all.
            Round::numeric(
                s,
                format!("A square holds {sq} tiles exactly. How many tiles along each edge?"),
                fig,
                n,
                &wrong,
                format!(
                    "{n}. {sq} is a SQUARE number, so it lays out as a flawless {n}-by-{n} block \
                     with none left over and the side is a whole {n}. Most numbers are not so \
                     tidy: {} tiles will not make any full square, its side falls somewhere \
                     between {n} and {}, and chasing that in-between side is where numbers stranger \
                     than any fraction come from.",
                    sq + 1,
                    n + 1
                ),
            )
        } else {
            Round::numeric(
                s,
                format!("A square is built from {sq} little tiles. How long is one side?"),
                fig,
                n,
                &wrong,
                format!(
                    "{n}. Read one edge of the block: {n} tiles, and because it is a perfect \
                     square there are {n} rows of exactly {n}, so {n} \u{00d7} {n} = {sq} fills \
                     it. The side is {n}, not {sq} -- the {sq} is the whole area, the count of \
                     every tile, while the side is just one row of them."
                ),
            )
        };
        rounds.push(round);
    }
    Lesson {
        slug: "square-root".into(),
        title: "The side, read off the area".into(),
        hook: "Squaring builds an area from a side. The root takes it back.".into(),
        idea: vec![
            "Squaring a number lays it out as a block: a side of 4 makes a 4-by-4 square of 16 \
             tiles. The square root is that sum run backwards -- you are handed the 16 tiles and \
             asked what side they came from. The answer is 4, the length of one edge, which you \
             can read straight off the block by counting a single row."
                .into(),
            "The one slip to guard against is handing back the area you were given: the root of 16 \
             is 4, the SIDE, not 16, the whole block. And a deeper thing hides here -- only special \
             numbers (1, 4, 9, 16, 25...) make a perfect square at all. Fifteen tiles will not form \
             a full square however you push them, so the root of 15 is not a whole number; it sits \
             somewhere between 3 and 4. Those in-between roots turn out to be numbers no fraction \
             can ever name, which is a surprise waiting a few rungs up the ladder."
                .into(),
        ],
        rounds,
        takeaway: "A square root is the side read back off the area -- it undoes squaring -- and \
                   only square numbers have a whole one."
            .into(),
    }
}

/// The average (the mean): add up a handful of amounts and share the total out
/// equally, so one number can stand for the whole group.
///
/// This is `middle` stretched past two numbers -- the middle of two is their
/// average, and the average of any number of them is the same move: add, then
/// share. It leans on `sharing` for the sharing-out half. The figure is bars of
/// different heights, because the average is best seen as LEVELLING: pour from
/// the tall bars into the short ones until they are all the same height, and
/// that height is the average.
///
/// The thing the lesson is careful to teach is what the average HIDES. It need
/// not be any of the real amounts (4, 4, 6, 6 average 5, and nobody is 5), and
/// a single big value can drag it well off what is typical. A child who leaves
/// only knowing "add and share" has half of it; the other half is that the one
/// tidy number is bought by throwing the spread away.
fn average(s: &mut Seed) -> Lesson {
    // Six distinct averages from one shuffle, so no two rounds answer the same
    // number. 4..=9 keeps every bar a countable height and keeps a-3 >= 1 for
    // the widest spread used below. See `Seed::spread`.
    let avgs = s.spread(4, 9, 6);
    let things = ["shells", "stickers", "coins", "berries", "blocks", "conkers"];
    let n = 4i64;
    let mut rounds = Vec::new();
    for (i, &a) in avgs.iter().enumerate() {
        let thing = things[i % things.len()];
        // Four bar heights, always summing to n*a, so the average comes out
        // whole. The shape depends on the round's job.
        let heights: Vec<i64> = match i {
            // "What it hides": the spread is wide and NONE of the bars is the
            // average, so the made-up, in-between nature of it is unmissable.
            2 => vec![a - 3, a - 1, a + 1, a + 3],
            // Backwards: the bars are already level, and the question runs the
            // average the other way -- given the level height, find the total.
            4 => vec![a, a, a, a],
            // An outlier: three tiny bars and one giant, so the one big value is
            // seen to drag the average up away from the typical amount.
            5 => vec![2, 2, 2, n * a - 6],
            // The everyday case: a gentle spread, two bars sitting right on the
            // average so it is not always a number nobody has.
            _ => vec![a - 1, a, a, a + 1],
        };
        let sum: i64 = heights.iter().sum();
        let total = n * a;
        let bars = Visual::Bars {
            bars: heights
                .iter()
                .map(|&h| Bar {
                    label: h.to_string(),
                    value: h as f64,
                    // The levelled, backwards round shows the answer-height
                    // itself, so it is the Key; the rest is the data to average.
                    tone: if i == 4 { Tone::Key } else { Tone::Subject },
                })
                .collect(),
        };
        let (h0, h1, h2, h3) = (heights[0], heights[1], heights[2], heights[3]);
        let round = if i == 2 {
            Round::numeric(
                s,
                format!("What is the average height of these {thing}?"),
                Some(bars),
                a,
                // The tallest bar (picking a value rather than averaging) and
                // the total (forgetting to share). Dedup is in `Round::numeric`.
                &[a + 3, total],
                format!(
                    "{a}. Add the heights \u{2014} {h0} + {h1} + {h2} + {h3} = {sum} \u{2014} then \
                     share that equally between the {n}: {sum} \u{00f7} {n} = {a}. Now look at the \
                     bars: not one of them is actually {a}. The average is a made-up, in-between \
                     number that stands for the group \u{2014} it need not match anybody."
                ),
            )
        } else if i == 4 {
            Round::numeric(
                s,
                format!("These {n} are level at {a}. How many {thing} altogether?"),
                Some(bars),
                total,
                // The level height itself (the slip of giving the average back),
                // and three lots instead of four.
                &[a, 3 * a],
                format!(
                    "{total}. This runs the average backwards. If {n} amounts are level at {a} \
                     each, together they are {n} lots of {a} = {total}. Average times how many \
                     gives the total back \u{2014} the very same fact as {total} shared between \
                     {n} is {a}, read the other way round."
                ),
            )
        } else if i == 5 {
            let big = n * a - 6;
            Round::numeric(
                s,
                format!("What is the average of these {thing}?"),
                Some(bars),
                a,
                // The giant bar, and the value three of them share.
                &[big, 2],
                format!(
                    "{a}. Add them \u{2014} {h0} + {h1} + {h2} + {h3} = {sum} \u{2014} and share \
                     between {n} to get {a}. But three bars are only 2 and one is a giant {big}: \
                     the one big bar dragged the average right up, so here it hides how small the \
                     usual amount is. A single odd value can pull an average a long way."
                ),
            )
        } else {
            Round::numeric(
                s,
                format!("What is the average of these {thing}?"),
                Some(bars),
                a,
                // The total (forgot to share), and one too many (a miscounted
                // share).
                &[total, a + 1],
                format!(
                    "{a}. Add the four heights \u{2014} {h0} + {h1} + {h2} + {h3} = {sum} \u{2014} \
                     then share that equally between the {n}: {sum} \u{00f7} {n} = {a}. The average \
                     is the height every bar would be if you poured from the tall ones into the \
                     short ones until they were all level."
                ),
            )
        };
        rounds.push(round);
    }
    Lesson {
        slug: "average".into(),
        title: "One number for many".into(),
        hook: "Pour from the tall piles into the short ones until they are level. That height is the average.".into(),
        idea: vec![
            "An average is one number that stands in for a whole group. To find it, add up all \
             the amounts and then share the total out equally among them \u{2014} exactly the \
             sharing you already do, except the pile is the total of several different-sized heaps \
             instead of one. The number you get is the height they would all be if you levelled \
             them off."
                .into(),
            "The quick picture is pouring: tip from the tall bars into the short ones until every \
             bar is the same height, and that shared height is the average. The catch \u{2014} and \
             it is the whole point \u{2014} is that the average need not be any of the real \
             amounts: four children with 4, 4, 6 and 6 sweets average 5, and not one of them has \
             5. A single very big value can drag it upwards too, so an average can hide as much as \
             it tells. It is the `middle` of two numbers, stretched to any number of them."
                .into(),
        ],
        rounds,
        takeaway: "An average is add-them-all-and-share \u{2014} one number for the group. It need \
                   not be any real value, and one odd amount can pull it right off the typical."
            .into(),
    }
}

/// Tenths: the first column past the units, and what the decimal point is
/// really marking.
///
/// The number system this sits in (`place_value`) goes up in tens to the left --
/// ones, tens, hundreds, each ten times the last. Tenths is that same ladder
/// taken one rung the OTHER way: the first column to the right of the units is
/// ten times SMALLER, so it counts tenths. 0.3 is three of the ten equal pieces
/// of one. The point is not a full stop; it is the fence between whole ones and
/// parts of one, and the digit just past it says how many tenths. Built on
/// `place_value` and `fractions`, which is why the figure is sometimes a pie cut
/// into ten (the fraction) and sometimes the line from 0 to 1 (the place).
fn tenths(s: &mut Seed) -> Lesson {
    // Six distinct tenths from one shuffle, 1..=9, so no two rounds name or
    // count the same one. See `Seed::spread`.
    let ks = s.spread(1, 9, 6);
    // The line from 0 to 1 in tenths, one tick marked.
    let line = |k: i64, label: &str| Visual::Line {
        from: 0.0,
        to: 1.0,
        step: 0.1,
        marks: vec![Mark { at: k as f64 / 10.0, label: label.into(), tone: Tone::Key }],
    };
    let mut rounds = Vec::new();

    // Name the tenth the arrow lands on.
    let k0 = ks[0];
    rounds.push(Round::worded(
        s,
        "What number is the arrow pointing to?",
        Some(line(k0, "?")),
        format!("0.{k0}"),
        // The bare digit (lost the point) and a tenth of the tenth.
        &[&k0.to_string(), &format!("0.0{k0}")],
        format!(
            "0.{k0}. The arrow sits on the {k0}th tick between 0 and 1, where the whole is cut into \
             ten equal steps. Each step is one tenth, written 0.1, so {k0} steps along is 0.{k0}. It \
             is not {k0} -- that is {k0} WHOLE ones, far off the right of this line, which only \
             reaches 1."
        ),
    ));

    // A pie cut into ten, read as a decimal.
    let k1 = ks[1];
    rounds.push(Round::worded(
        s,
        "Ten equal slices. Write the shaded part as a decimal.",
        Some(Visual::Pie { total: 10, shaded: k1 as u32 }),
        format!("0.{k1}"),
        &[&format!("{k1}/10"), &format!("0.0{k1}")],
        format!(
            "0.{k1}. {k1} of the ten equal slices are shaded, which is {k1} tenths. The fraction \
             {k1}/10 and the decimal 0.{k1} are the very same amount -- the decimal is just the \
             tenths written in a column instead of over a line, so the point does the job the /10 \
             was doing."
        ),
    ));

    // Count the tenths -- the digit past the point IS the count.
    let k2 = ks[2];
    rounds.push(Round::numeric(
        s,
        format!("In 0.{k2}, how many tenths is that?"),
        Some(Visual::Pie { total: 10, shaded: k2 as u32 }),
        k2,
        // A tenth too many and the number read as whole.
        &[k2 + 1, k2 * 10],
        format!(
            "{k2}. The single digit just after the point counts tenths, nothing else, so 0.{k2} is \
             plainly {k2} tenths -- the shaded slices agree. That is the whole trick of the point: \
             the first column past it is the tenths column, exactly as the first column before it \
             is the ones."
        ),
    ));

    // Compare two tenths.
    let (a, b) = (ks[3], ks[4]);
    let big = a.max(b);
    let small = a.min(b);
    rounds.push(Round::worded(
        s,
        format!("Which is larger, 0.{a} or 0.{b}?"),
        Some(Visual::Line {
            from: 0.0,
            to: 1.0,
            step: 0.1,
            marks: vec![
                Mark { at: a as f64 / 10.0, label: format!("0.{a}"), tone: Tone::Subject },
                Mark { at: b as f64 / 10.0, label: format!("0.{b}"), tone: Tone::Other },
            ],
        }),
        format!("0.{big}"),
        &[&format!("0.{small}"), "they are equal"],
        format!(
            "0.{big}. More tenths is further along the line to 1, so 0.{big} sits to the right of \
             0.{small} and is the larger. Comparing tenths is just comparing how many tenths: {big} \
             against {small}. The point does not make a number small or large by itself -- the digit \
             after it is still a plain count."
        ),
    ));

    // Ten tenths make a whole.
    rounds.push(Round::worded(
        s,
        "How many tenths does it take to make one whole?",
        Some(Visual::Pie { total: 10, shaded: 10 }),
        "ten",
        &["one", "a hundred"],
        "Ten. Each tenth is one of ten equal pieces of the whole, so ten of them put the whole back \
         together -- 0.1 ten times is 1. That is why the tenths column only ever holds 0 to 9: a \
         tenth count of ten is not written 0.10, it rolls over into one whole, exactly the way ten \
         ones roll into a ten.",
    ));

    // What the point is really marking.
    rounds.push(Round::worded(
        s,
        "In 3.4, what does the point separate?",
        None,
        "whole ones from parts of one",
        &["tens from ones", "big numbers from small"],
        "The point is the fence between the whole ones on its left and the parts of one on its \
         right. In 3.4 the 3 is three whole ones and the 4 is four tenths, less than a single whole. \
         It is not the gap between tens and ones -- that boundary has no point, it is just the \
         right-hand end of the whole number -- the point only ever marks where ONE is split up.",
    ));

    Lesson {
        slug: "tenths".into(),
        title: "Past the point".into(),
        hook: "The first column after the point is not smaller numbers -- it is tenths of one.".into(),
        idea: vec![
            "You already know the columns climb in tens going left: ones, tens, hundreds, each one \
             ten times the last. Tenths is the same ladder going the other way. One step to the \
             RIGHT of the units is ten times smaller, so it is the tenths column -- one tenth, 0.1, \
             is a single whole cut into ten equal pieces. The digit sitting there simply counts \
             those pieces: 0.3 is three tenths, three of the ten."
                .into(),
            "The decimal point is the part people misread. It is not a full stop and it does not \
             make the number small -- it is the fence between whole ones and parts of one. \
             Everything left of it is whole things; the first place right of it is tenths. So 0.3 \
             is the same amount as the fraction 3/10, written in a column instead of over a line, \
             and ten tenths roll up into one whole exactly as ten ones roll up into a ten. That \
             rolling-over is the whole number system, now working in both directions from the point."
                .into(),
        ],
        rounds,
        takeaway: "The first column past the point is tenths -- one whole cut into ten. The point \
                   is the fence between whole ones and parts of one, and ten tenths make one."
            .into(),
    }
}

/// Factors: what divides a number evenly, seen as the full rectangles it can
/// make -- and why some numbers have many and some have only two.
///
/// This is `arrays` and `grouping` turned into a question about one number:
/// which rectangles can it fill completely? 12 makes 2x6 and 3x4, so 2, 3, 4
/// and 6 are factors; 11 makes nothing but 1x11, so it is prime. The ragged
/// rectangle -- a row left unfinished -- is the picture of "not a factor", and
/// a child can SEE the leftover dot rather than being told about a remainder.
/// It is the doorway to `prime-factors`, which is why primes are named here.
fn factors(s: &mut Seed) -> Lesson {
    // Two distinct per-row counts, so the two array rounds answer different
    // numbers. See `Seed::spread`.
    let qs = s.spread(3, 8, 2);
    let r1 = s.pick(&[2i64, 3]);
    let r2 = s.pick(&[2i64, 3, 4]);
    let (n1, n2) = (r1 * qs[0], r2 * qs[1]);
    let p = s.pick(&[5i64, 7, 11, 13]);
    let rich = s.pick(&[12i64, 18, 24]);
    let mut rounds = Vec::new();

    // Two clean splits: the divisor IS a factor, read off a full rectangle.
    rounds.push(Round::numeric(
        s,
        format!("Share {n1} dots into {r1} equal rows. How many in each?"),
        Some(Visual::Dots { rows: r1 as u32, cols: qs[0] as u32, lit: n1 as u32, pair: false, struck: 0 }),
        qs[0],
        &[qs[0] + 1, n1],
        format!(
            "{}. {r1} rows come out exactly even \u{2014} {r1} \u{00d7} {} = {n1}, no dot left over \
             \u{2014} so {r1} is a FACTOR of {n1}. A factor is just a number that fits {n1} into a \
             full rectangle with nothing ragged, and the side you read off is the other factor.",
            qs[0], qs[0]
        ),
    ));
    rounds.push(Round::numeric(
        s,
        format!("Share {n2} dots into {r2} equal rows. How many in each?"),
        Some(Visual::Dots { rows: r2 as u32, cols: qs[1] as u32, lit: n2 as u32, pair: false, struck: 0 }),
        qs[1],
        &[qs[1] + 1, qs[1] - 1],
        format!(
            "{}. Again the rows fill up evenly, {r2} \u{00d7} {} = {n2}, so {r2} divides {n2} with \
             none left over and is one of its factors. Every full rectangle you can make from a \
             number hands you a pair of its factors at once \u{2014} the two sides.",
            qs[1], qs[1]
        ),
    ));

    // A divisor that fits: YES it is a factor.
    let r3 = s.pick(&[3i64, 5]);
    let q3 = s.pick(&[3i64, 4]);
    let n3 = r3 * q3;
    rounds.push(Round::worded(
        s,
        format!("Can {n3} dots fill {r3} equal rows with none spare?"),
        Some(Visual::Dots { rows: r3 as u32, cols: q3 as u32, lit: n3 as u32, pair: false, struck: 0 }),
        "Yes",
        &["No"],
        format!(
            "Yes. {r3} rows of {q3} is exactly {n3}, a full block with no gap, so {r3} is a factor \
             of {n3}. 'Is it a factor?' is the very same question as 'does it make a full \
             rectangle?' \u{2014} and here it plainly does."
        ),
    ));

    // A divisor that does not fit: the ragged rectangle, one left over.
    let r4 = s.pick(&[3i64, 4]);
    let q4 = s.pick(&[3i64, 4, 5]);
    let n4 = r4 * q4 + 1; // one too many to finish the next column evenly
    rounds.push(Round::worded(
        s,
        format!("Can {n4} dots fill {r4} equal rows with none spare?"),
        Some(Visual::Dots { rows: r4 as u32, cols: (q4 + 1) as u32, lit: n4 as u32, pair: false, struck: 0 }),
        "No -- one is left over",
        &["Yes"],
        format!(
            "No. {n4} dots will not sit in {r4} equal rows \u{2014} you get {q4} in each and one \
             stranded on its own, the gap you can see in the picture. One left over means {r4} does \
             NOT divide {n4} evenly, so {r4} is not a factor of it. A leftover dot is exactly what a \
             remainder is."
        ),
    ));

    // A prime: only the one rectangle.
    rounds.push(Round::worded(
        s,
        format!("{p} dots make only 1 row of {p}. What kind of number is {p}?"),
        Some(Visual::Dots { rows: 1, cols: p as u32, lit: p as u32, pair: false, struck: 0 }),
        "prime",
        &["square", "even"],
        format!(
            "Prime. {p} refuses every rectangle but the single line 1 \u{00d7} {p}, so its only \
             factors are 1 and {p} itself. A number with no factors except 1 and itself is called \
             PRIME, and primes are the lonely bricks that all the other numbers are built from."
        ),
    ));

    // The hook: rich versus lonely.
    let p_str = p.to_string();
    rounds.push(Round::worded(
        s,
        format!("Which has more factors: {rich} or {p}?"),
        Some(Visual::Dots { rows: 1, cols: p as u32, lit: p as u32, pair: false, struck: 0 }),
        rich.to_string(),
        &[p_str.as_str(), "the same"],
        format!(
            "{rich}. {rich} is generous \u{2014} it fills several different rectangles, so it has \
             many factors and is easy to share fairly. {p} is prime: just 1 \u{00d7} {p}, two \
             factors and no more. Numbers rich in factors like {rich} are why a dozen beats eleven \
             for splitting into groups, and why clocks and eggs come in twelves."
        ),
    ));

    Lesson {
        slug: "factors".into(),
        title: "The rectangles a number can make".into(),
        hook: "A factor is a full rectangle with no dot left over. Some numbers make many; a prime makes one.".into(),
        idea: vec![
            "A factor of a number is a number that divides it evenly, with nothing left over. The \
             way to SEE a factor is to try to lay the number out as a full rectangle of dots: 12 \
             dots make a neat 3-by-4 block, so 3 and 4 are both factors of 12. If the rectangle \
             comes out ragged, with a row left unfinished and a dot or two stranded, the number you \
             tried is not a factor \u{2014} that stranded dot is what a remainder really is."
                .into(),
            "Some numbers are rich in factors and some are poor. 12 arranges as 1\u{00d7}12, \
             2\u{00d7}6 and 3\u{00d7}4 \u{2014} six factors in all \u{2014} which is exactly why a \
             dozen is such a handy amount to share. 11 makes only 1\u{00d7}11; it refuses every \
             other rectangle. A number like that, with no factors but 1 and itself, is called \
             PRIME, and primes are the lonely building blocks the richer numbers are made from. \
             This is `multiples` seen from the other end \u{2014} 12 is a multiple of 3, so 3 is a \
             factor of 12 \u{2014} and it is the first step toward splitting any number into the \
             primes it is built from."
                .into(),
        ],
        rounds,
        takeaway: "A factor divides a number with nothing left over \u{2014} a full rectangle of \
                   dots. Rich numbers make many rectangles; a prime makes only one."
            .into(),
    }
}

/// Near doubles: reach a sum you do not know by leaning on a double you do.
///
/// This is the first time a child uses a fact they KNOW to get one they do not,
/// rather than counting from one every time -- the move that turns counting
/// into adding. It rests on `doubles` (the anchor fact) and `counting_on` (the
/// small step past it). 6 + 7 is 6 + 6 and one more; and the lovely cousin,
/// 6 + 8, is a double in disguise, because stepping one down and one up from 7
/// cancels, so 6 + 8 = 7 + 7. The figure is a ten-frame-style pair of rows so
/// the double is visible as two equal rows and the near-double as that same
/// block with a single dot over or under.
fn near_doubles(s: &mut Seed) -> Lesson {
    // Five distinct doubles-bases, so no two rounds lean on the same double and
    // every sum is different. 4..=9 keeps both rows inside a drawable frame. See
    // `Seed::spread`.
    let mut bases = s.spread(4, 9, 5);
    // The opening round is a COUNTING one (added 2026-12-31): before a child is
    // asked to STEP from a double they build one with a finger, touching every
    // dot in a two-row block, so the fact they are about to lean on starts as
    // something counted rather than recalled -- which is the whole move of the
    // lesson. The smallest base is pulled to the front so that count is the
    // gentlest (two rows of four is eight dots); the rest keep their order, so
    // the anchor at position 2 and the disguise at position 4 are untouched and
    // every sum stays distinct (one even count-double, two even doubles, two odd
    // near-doubles -- evens and odds never collide). Level 2 gains another lesson
    // with something to touch, after `multiples`, `doubles`, `arrays` and
    // `double-to-multiply`.
    let smallest = (0..5).min_by_key(|&k| bases[k]).unwrap();
    bases.swap(0, smallest);
    let mut rounds = Vec::new();
    for (i, &n) in bases.iter().enumerate() {
        let dbl = 2 * n;
        match i {
            // Count the double out, finger on every dot. The number landed on IS
            // the double the rest of the lesson leans on.
            0 => rounds.push(Round::count(
                format!("Touch every dot. Two rows of {n}."),
                Visual::Dots { rows: 2, cols: n as u32, lit: dbl as u32, pair: false, struck: 0 },
                format!(
                    "{dbl}. Two equal rows of {n}, counted out: {n} and {n} again is {dbl}. That is \
                     a DOUBLE, and doubles are the sums worth knowing on sight, because so many \
                     others sit right beside one. You built this one by hand; the rounds below take \
                     a double like it and nudge it by one."
                ),
            )),
            // The anchor: the plain double, named as the fact to lean on.
            2 => rounds.push(Round::numeric(
                s,
                format!("What is {n} add {n}?"),
                Some(Visual::Dots { rows: 2, cols: n as u32, lit: dbl as u32, pair: false, struck: 0 }),
                dbl,
                &[dbl + 1, dbl - 2],
                format!(
                    "{dbl}. Two equal rows of {n} \u{2014} a double, and doubles are the sums worth \
                     knowing on sight because so many others sit right beside them. Count one row, \
                     {n}, and it twice is {dbl}. Hold on to this one: the next rounds lean on it."
                ),
            )),
            // The double in disguise: (n-1) + (n+1) = 2n, the two steps cancel.
            4 => rounds.push(Round::numeric(
                s,
                format!("What is {} add {}?", n - 1, n + 1),
                // Top row n-1, bottom row n+1: the frame still holds 2n, one gap
                // up top and one extra below, so the double is hiding in it.
                Some(Visual::Dots { rows: 2, cols: (n + 1) as u32, lit: dbl as u32, pair: false, struck: 0 }),
                dbl,
                &[dbl + 2, dbl - 1],
                format!(
                    "{dbl}. This is a double wearing a disguise: {} is one below {n} and {} is one \
                     above, and the step down cancels the step up, so {} + {} = {n} + {n} = {dbl}. \
                     Whenever two numbers are the same distance either side of a middle one, their \
                     sum is just double that middle.",
                    n - 1,
                    n + 1,
                    n - 1,
                    n + 1
                ),
            )),
            // Near double, one more than the double.
            _ => rounds.push(Round::numeric(
                s,
                format!("What is {n} add {}?", n + 1),
                // 2n+1 dots in a 2-by-(n+1) frame: the double block, plus one.
                Some(Visual::Dots { rows: 2, cols: (n + 1) as u32, lit: (dbl + 1) as u32, pair: false, struck: 0 }),
                dbl + 1,
                // The bare double (forgot the extra one) and one too many.
                &[dbl, dbl + 2],
                format!(
                    "{}. Do not count from one \u{2014} lean on the double. {n} + {n} is {dbl}, and \
                     {n} + {} is just that double with one more on top, so {}. A sum sitting right \
                     next to a double you know is that double and a single step, which is far \
                     quicker and surer than starting over.",
                    dbl + 1,
                    n + 1,
                    dbl + 1
                ),
            )),
        }
    }
    Lesson {
        slug: "near-doubles".into(),
        title: "Lean on a double".into(),
        hook: "You know 6 and 6 is 12. Then 6 and 7 is that, and one more.".into(),
        idea: vec![
            "A near double is a sum that sits right next to one you already know. If 6 + 6 = 12 is \
             in your head, then 6 + 7 is not a fresh sum to work out \u{2014} it is that same 12 with \
             one more on top, so 13. You lean on the double and take one small step, instead of \
             counting all the way up from one."
                .into(),
            "This is the first time you use a fact you KNOW to reach one you do not, which is the \
             move that quietly turns counting into real adding. It has a lovely cousin, too: 6 + 8 \
             is a double in disguise, because stepping one down from 7 and one up from 7 cancel each \
             other out, so 6 + 8 = 7 + 7 = 14. That is exactly why doubles are worth knowing by \
             heart \u{2014} so many other sums are only a nudge away from one."
                .into(),
        ],
        rounds,
        takeaway: "A sum next to a double is that double nudged: 6 + 7 is 6 + 6 and one more. Learn \
                   your doubles and the neighbours come almost free."
            .into(),
    }
}

/// Doubling and halving undo each other -- so halving is just your doubles read
/// backwards.
///
/// `doubles` and `halving` already live on the shelf on their own; what was
/// missing is the lesson that they are a PAIR, the way `fact_families` pairs
/// adding and taking away. The move it teaches -- to halve a number, ask "what
/// doubles to make it?" -- turns halving from a fresh calculation into a lookup
/// of a fact the child already owns, and plants inverse operations early.
fn double_and_halve(s: &mut Seed) -> Lesson {
    // Four distinct starting numbers, one per round, so no two rounds double or
    // halve the same value. 3..=9 keeps both the number and its double countable
    // in two rows. See `Seed::spread`.
    let mut ns = s.spread(3, 9, 4);
    // Pull the smallest to the front so the opening COUNT is the gentlest of the
    // four; the roles below (double, halve, inverse, there-and-back) read the
    // same off any value, so reordering changes only which number opens.
    let smallest = (0..4).min_by_key(|&k| ns[k]).unwrap();
    ns.swap(0, smallest);
    // Two equal rows, every dot filled -- the double of `n`, and the picture of
    // "halve it back to one row".
    let twin = |n: i64| Visual::Dots { rows: 2, cols: n as u32, lit: (2 * n) as u32, pair: false, struck: 0 };
    let mut rounds = Vec::new();

    // 1. Doubling makes a second copy -- opened as a COUNTING round, like its
    // siblings `doubles` and `halving`: before the child is told what doubling
    // DOES, they touch the doubled pile out and land on the answer with their own
    // finger. The figure is the same fully-lit two rows the recall rounds below
    // draw, so counting every dot gives exactly `2a` (what `things()` reads off a
    // 2-by-`a` grid). Level 2 was the thinnest track for anything to touch.
    let a = ns[0];
    rounds.push(Round::count(
        format!("Double {a} is two rows of {a}. Touch every dot."),
        twin(a),
        format!(
            "{}. Doubling {a} means making two {a}s and putting them together \u{2014} two rows of \
             {a}, which is {a} and {a} more, and you just counted it rather than being told: {}. It \
             is not {a}, that is only one row; doubling always grows the number by adding another \
             whole copy of it.",
            2 * a,
            2 * a
        ),
    ));

    // 2. Halving splits into two equal rows.
    let b = ns[1];
    rounds.push(Round::numeric(
        s,
        format!("Half of {}. How many in one row?", 2 * b),
        Some(twin(b)),
        b,
        &[2 * b, b + 1],
        format!(
            "{b}. Halving splits a number into two equal rows, so half of {} is one of those rows: \
             {b}. The picture holds {} dots in two equal rows of {b}. Halving is the opposite of \
             doubling \u{2014} it takes the number back down to a single copy.",
            2 * b,
            2 * b
        ),
    ));

    // 3. The inverse link: a halving is a doubling read backwards.
    let c = ns[2];
    rounds.push(Round::numeric(
        s,
        format!("Half of {}: what number doubles to make {}?", 2 * c, 2 * c),
        Some(twin(c)),
        c,
        &[2 * c, c + 1],
        format!(
            "{c}. To halve {}, ask what number doubles to make {} \u{2014} and {c} does, because \
             {c} and {c} is {}. So half of {} is {c}. That is the whole trick: every halving is a \
             doubling read backwards, so the doubles you know already tell you the halves.",
            2 * c,
            2 * c,
            2 * c,
            2 * c
        ),
    ));

    // 4. Double then halve returns the number you started with.
    let d = ns[3];
    rounds.push(Round::numeric(
        s,
        format!("Double {d} is {}. So half of {} is...?", 2 * d, 2 * d),
        Some(twin(d)),
        d,
        &[2 * d, d - 1],
        format!(
            "{d}. You doubled {d} to get {}, so halving {} simply undoes that and lands back on {d}. \
             Double and then halve always brings you home, because the two are exact opposites \u{2014} \
             one makes a second copy, the other takes it away again.",
            2 * d,
            2 * d
        ),
    ));

    // 5. Name the relationship.
    rounds.push(Round::worded(
        s,
        "Halving a number is the opposite of what?",
        None,
        "doubling it",
        &["adding one to it", "counting it"],
        "Doubling. Halving splits a number into two equal parts, which is exactly the reverse of \
         doubling it into two copies \u{2014} so one undoes the other. It is not adding one, and it \
         is not plain counting; those do not carry you back to where you began the way doubling and \
         halving do.",
    ));

    Lesson {
        slug: "double-and-halve".into(),
        title: "Doubling and halving undo each other".into(),
        hook: "Double six is twelve. Half of twelve is six. They are opposites \u{2014} so to halve, ask what doubles to make it.".into(),
        idea: vec![
            "Doubling means making two of a number, and halving means splitting a number into two \
             equal parts. They are opposites, like a door opening and shutting: double a number and \
             then halve it, and you land right back where you began. Six doubled is twelve, and half \
             of twelve is six again."
                .into(),
            "That is the handy part. You do not have to work a halving out from nothing, because you \
             already know your doubles \u{2014} so to halve a number you just ask 'what did I double \
             to make this?' Half of fourteen? Seven doubled is fourteen, so half of fourteen is \
             seven. Learn your doubles once and every halving comes almost free, read straight off \
             the same facts backwards."
                .into(),
        ],
        rounds,
        takeaway: "Doubling and halving undo each other. To halve a number, think: what doubles to \
                   make it?"
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::day_index;
    use crate::tests_support::well_formed;

    #[test]
    fn two_years_of_kid_lessons_are_all_well_formed() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 730 {
            for &lv in LEVELS {
                well_formed(&lesson(d, lv, 0), d);
            }
        }
    }

    /// "Practise more" re-rolls a lesson, and a re-roll has to clear the same
    /// bar as the day itself: a fresh attempt that repeated a question or drew
    /// an impossible figure would be a dead end dressed up as progress -- which
    /// is the exact thing this feature exists to remove. So a spread of days is
    /// re-rolled several times each and every attempt is held to `well_formed`.
    #[test]
    fn every_practise_attempt_is_well_formed() {
        let start = day_index(2026, 12, 1);
        for d in (start..start + 180).step_by(3) {
            for &lv in LEVELS {
                for attempt in 1..8u32 {
                    well_formed(&lesson(d, lv, attempt), d);
                }
            }
        }
    }

    /// A level with nothing in it is a page with nothing on it.
    #[test]
    fn every_level_can_offer_something() {
        for &lv in LEVELS {
            assert!(pool(lv) >= 3, "level {lv} has only {} lessons", pool(lv));
        }
    }

    /// Level 1 is for somebody who cannot read. The prompt has to be short
    /// enough for a voice to finish it, and the choices have to be numbers --
    /// a worded choice at this level is a reading test wearing a maths hat.
    #[test]
    fn level_one_never_asks_anybody_to_read() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 400 {
            // Every attempt, not only the day itself. "Practise more" re-rolls
            // the numbers, so a re-roll that reintroduced a reading dependency
            // or two rounds sharing a figure would hand a non-reader the exact
            // bug of 2026-12-17 on his second go. The re-roll obeys level 1 too.
            for attempt in 0..5u32 {
                let l = lesson(d, 1, attempt);
                for (i, r) in l.rounds.iter().enumerate() {
                    assert!(
                        r.prompt.split_whitespace().count() <= 6,
                        "{} day {d} attempt {attempt} round {i}: '{}' is too long to say to a four-year-old",
                        l.slug,
                        r.prompt
                    );
                    assert!(
                        r.choices.len() <= 3,
                        "{} round {i}: {} choices is too many at level 1",
                        l.slug,
                        r.choices.len()
                    );
                    for c in &r.choices {
                        assert!(
                            c.chars().all(|ch| ch.is_ascii_digit() || ch == '-'),
                            "{} round {i}: choice '{c}' is a word, not a number",
                            l.slug
                        );
                    }
                    // Something to look at, or there is nothing a non-reader
                    // can answer from. A matching round keeps its figures in
                    // its rows rather than in `visual`, and it brings several,
                    // so it clears this bar from the other direction.
                    assert!(
                        r.visual.is_some() || r.pairs.is_some() || r.aim.is_some(),
                        "{} round {i}: nothing to count",
                        l.slug
                    );
                }

                // **At level 1 the figure IS the question, so one figure cannot
                // have two answers.**
                //
                // This is the bug a four-year-old found on 2026-12-17, and it
                // had shipped. `one_more_one_less` drew "one more than 5" as six
                // circles with five filled, and "one less than 6" as six circles
                // with five filled -- the same picture, because an unlit dot was
                // dashed either way -- and then asked for 6 and for 5. The only
                // thing telling the two rounds apart was the English in the
                // prompt, which is precisely what level 1 promises never to
                // require. He could not have answered either round, and his
                // father sat and explained all six, the opposite of the point.
                //
                // Elsewhere this is a perfectly good figure: a reader who can
                // read is being pointed at different parts of one picture. So
                // the assertion belongs HERE, scoped to the level that forbids
                // reading, and not in `well_formed` -- where it fired on
                // `bell_curve` and `tens_and_ones` for doing something fine.
                //
                // The fix in the lesson was `struck` on `Visual::Dots`: a
                // dashed circle at the end now means one ARRIVING, a crossed-out
                // one means one GONE. A cross needs no language.
                let mut seen: Vec<(String, String)> = Vec::new();
                for (i, r) in l.rounds.iter().enumerate() {
                    let Some(v) = &r.visual else { continue };
                    let mut drawn = String::new();
                    v.json(&mut drawn);
                    // A fill round has no `choices`; its answer is the tile that
                    // fits the gap. Reading it from there keeps this guarantee
                    // biting on fill rounds too -- two fill rounds sharing a
                    // figure but fitting different numbers would be the same
                    // "two answers, one picture" trap a non-reader cannot win.
                    let answer = if let Some(f) = &r.fill {
                        f.pieces.get(f.fits).cloned().unwrap_or_default()
                    } else {
                        r.choices.get(r.answer).cloned().unwrap_or_default()
                    };
                    if let Some((_, other)) = seen.iter().find(|(dr, a)| *dr == drawn && *a != answer) {
                        panic!(
                            "{} day {d} attempt {attempt} round {i}: this figure also appears on \
                             an earlier round that answers {other}, but this one answers {answer}. \
                             At level 1 the child cannot read the prompt, so two rounds sharing a \
                             figure cannot have two answers -- the picture has to say which \
                             question it is.\n  figure: {drawn}",
                            l.slug
                        );
                    }
                    seen.push((drawn, answer));
                }
                // A matching round's rows go into the same ledger, each
                // figure answered by its own label.
                //
                // Not thoroughness for its own sake: `subitise` now draws
                // ten-frames in BOTH shapes in the same lesson — five
                // counted one at a time and four to be joined to numerals —
                // from two separate shuffles that will overlap. A frame of
                // seven answered 7 by one round and labelled 8 by the other is
                // exactly the 2026-12-17 trap, rebuilt inside a single lesson
                // where it would be even harder to spot. This is the line that
                // makes that impossible.
                for (i, r) in l.rounds.iter().enumerate() {
                    let Some(m) = &r.pairs else { continue };
                    for row in &m.pairs {
                        let mut drawn = String::new();
                        row.shows.json(&mut drawn);
                        if let Some((_, other)) =
                            seen.iter().find(|(dr, a)| *dr == drawn && *a != row.label)
                        {
                            panic!(
                                "{} day {d} attempt {attempt} round {i}: a row of this matching \
                                 round is labelled {}, but the same figure is answered {other} \
                                 elsewhere in the lesson. At level 1 the picture has to say \
                                 which question it is.\n  figure: {drawn}",
                                l.slug, row.label
                            );
                        }
                        seen.push((drawn, row.label.clone()));
                    }
                }
            }
        }
    }

    #[test]
    fn the_whole_pool_is_reachable() {
        // **Not eight consecutive days.** A window of POOL days starting on an
        // arbitrary date straddles two cycles, and each cycle has its own
        // shuffle -- so the window legitimately repeats some lessons and omits
        // others. The guarantee is per cycle, and it is proved in `day.rs`.
        // What is checked HERE is the weaker and more useful thing: over a few
        // cycles, every lesson in the pool is actually served by `lesson()`.
        let start = day_index(2026, 12, 1);
        for &lv in LEVELS {
            let n = pool(lv);
            let mut slugs: Vec<String> =
                (start..start + 4 * n as i64).map(|d| lesson(d, lv, 0).slug).collect();
            slugs.sort();
            slugs.dedup();
            assert_eq!(slugs.len(), n, "level {lv}: a lesson is unreachable: {slugs:?}");
        }
    }

    /// A lit count larger than the grid is a figure the page cannot draw.
    #[test]
    fn figures_are_drawable() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 400 {
            for r in LEVELS.iter().flat_map(|&lv| lesson(d, lv, 0).rounds) {
                if let Some(Visual::Dots { rows, cols, lit, .. }) = r.visual {
                    assert!(rows * cols >= lit, "day {d}: {lit} lit in a {rows}x{cols} grid");
                    assert!(rows > 0 && cols > 0, "day {d}: empty grid");
                }
                if let Some(Visual::Pie { total, shaded }) = r.visual {
                    assert!(total > 0 && shaded <= total, "day {d}: {shaded}/{total}");
                }
            }
        }
    }
}
