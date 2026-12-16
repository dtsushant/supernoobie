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

use crate::day::{slot, Seed};
use crate::{Bar, Lesson, Mark, Round, Tone, Visual};

/// How many lessons the kid track knows. Keep this honest — it is what makes
/// the cycle cover everything.
pub const POOL: usize = 8;

/// The kid lesson for a day.
pub fn lesson(day: i64) -> Lesson {
    // A salt distinct from the grown-up pool's, so the two tracks turn over on
    // different days. Changing both at midnight makes the site feel like it
    // has one lesson rather than two.
    let which = slot(day, POOL, 0x4B1D_0001);
    let mut s = Seed::new((day as u64).wrapping_mul(0x9E37_79B9) ^ which as u64);
    match which {
        0 => bonds_to_ten(&mut s),
        1 => doubles(&mut s),
        2 => arrays(&mut s),
        3 => odd_and_even(&mut s),
        4 => halves(&mut s),
        5 => patterns(&mut s),
        6 => compare(&mut s),
        _ => tens_and_ones(&mut s),
    }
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
            Some(Visual::Dots { rows: 2, cols: 5, lit: a as u32, pair: false }),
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
                    pair: true,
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
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is double {n}?"),
                Some(Visual::Dots { rows: 2, cols: n as u32, lit: (2 * n) as u32, pair: true }),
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

/// Multiplication as a rectangle, which is what it actually is.
fn arrays(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..6 {
        let r = s.between(2, 6);
        let c = s.between(2, 7);
        let right = r * c;
        if i == 4 {
            // The commutative round. The point of drawing it as a rectangle is
            // that turning the page is the proof.
            rounds.push(Round::numeric(
                s,
                format!("{r} rows of {c} is {right}. What is {c} rows of {r}?"),
                Some(Visual::Dots {
                    rows: c as u32,
                    cols: r as u32,
                    lit: right as u32,
                    pair: false,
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
                    pair: false,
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
    for i in 0..6 {
        let n = s.between(3, 17);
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
                    pair: true,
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
        } else {
            rounds.push(Round::worded(
                s,
                format!("Pair up {n} dots. Odd or even?"),
                Some(Visual::Dots {
                    rows: 2,
                    cols: ((n + 1) / 2) as u32,
                    lit: n as u32,
                    pair: true,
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
    for i in 0..6 {
        let total = s.pick(&sizes);
        let shaded = s.between(1, total - 1);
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
                format!("{shaded} slices out of {total} are shaded. How many are NOT shaded?"),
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

/// Patterns on a number line — the first step towards algebra.
fn patterns(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..6 {
        let step = s.pick(&[2i64, 3, 4, 5, 10]);
        let start = s.between(0, 5);
        let terms: Vec<i64> = (0..4).map(|k| start + k * step).collect();
        if i == 5 {
            // Backwards, because a pattern that only ever goes up is half a
            // pattern, and counting back is where subtraction lives.
            let hi = start + 5 * step;
            let back: Vec<i64> = (0..4).map(|k| hi - k * step).collect();
            let shown = back.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
            let right = hi - 4 * step;
            rounds.push(Round::numeric(
                s,
                format!("Going backwards now: {shown}, ... what comes next?"),
                Some(Visual::Line {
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
                }),
                right,
                &[right - step, right + step, right + 1],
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
            rounds.push(Round::numeric(
                s,
                format!("{shown}, ... what comes next?"),
                Some(Visual::Line {
                    from: (start - step) as f64,
                    to: (right + step) as f64,
                    step: step as f64,
                    marks,
                }),
                right,
                &[right + step, right + step + 1, right + 1],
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
    for i in 0..6 {
        let a = s.between(4, 40);
        let b = s.apart(4, 40, &[a]);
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
    for i in 0..6 {
        let n = s.between(11, 99);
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
                    pair: false,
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
            rounds.push(Round::numeric(
                s,
                format!("What is {n} + {add}?"),
                Some(Visual::Line {
                    from: (n - 2) as f64,
                    to: (n + add + 2) as f64,
                    step: 1.0,
                    marks: vec![
                        Mark { at: n as f64, label: n.to_string(), tone: Tone::Subject },
                        Mark { at: (n + add) as f64, label: "?".into(), tone: Tone::Key },
                    ],
                }),
                n + add,
                &[n + add + 10, n + add + 1, n + add + 2],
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
                    pair: false,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::day_index;
    use crate::tests_support::well_formed;

    #[test]
    fn two_years_of_kid_lessons_are_all_well_formed() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 730 {
            well_formed(&lesson(d), d);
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
        let mut slugs: Vec<String> =
            (start..start + 4 * POOL as i64).map(|d| lesson(d).slug).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), POOL, "a lesson is unreachable: {slugs:?}");
    }

    /// A lit count larger than the grid is a figure the page cannot draw.
    #[test]
    fn figures_are_drawable() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 400 {
            for r in lesson(d).rounds {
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
