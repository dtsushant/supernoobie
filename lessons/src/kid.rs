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
pub const POOL: usize = 12;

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
        7 => tens_and_ones(&mut s),
        8 => sharing(&mut s),
        9 => money(&mut s),
        10 => nearest_ten(&mut s),
        _ => below_zero(&mut s),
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
    // Every rectangle worth drawing, shuffled once and dealt from. Drawing the
    // sides independently each round gave "3 rows of 2" twice in one lesson.
    let cases: Vec<(i64, i64)> = (2..=6).flat_map(|r| (2..=7).map(move |c| (r, c))).collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (r, c) = cases[deal[i]];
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
    let deal = s.order(cases.len());
    for i in 0..6 {
        let (people, each) = cases[deal[i]];
        let total = people * each;
        let thing = things[i % things.len()];
        if i == 4 {
            // Backwards. Division and multiplication are one picture read two
            // ways, and the way to show that is to ask the same picture twice.
            rounds.push(Round::numeric(
                s,
                format!("{people} children each got {each} {thing}. How many were there to share?"),
                Some(Visual::Dots {
                    rows: people as u32,
                    cols: each as u32,
                    lit: total as u32,
                    pair: false,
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
                    pair: false,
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
                    pair: false,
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
            let far = if off < 5 { lo + 10 } else { lo };
            let marks = vec![
                Mark { at: lo as f64, label: lo.to_string(), tone: Tone::Other },
                Mark { at: n as f64, label: format!("{n}"), tone: Tone::Subject },
                Mark { at: (lo + 10) as f64, label: (lo + 10).to_string(), tone: Tone::Other },
            ];
            rounds.push(Round::numeric(
                s,
                format!("Is {n} nearer to {lo} or to {}?", lo + 10),
                Some(Visual::Line {
                    from: (lo - 2) as f64,
                    to: (lo + 12) as f64,
                    step: 1.0,
                    marks,
                }),
                near,
                &[far, n, near + 10],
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
                let marks = vec![
                    Mark { at: start as f64, label: format!("{start} now"), tone: Tone::Other },
                    Mark { at: end as f64, label: "?".into(), tone: Tone::Key },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "It is {start} degrees. Overnight it falls {fall} degrees. \
                         What is it in the morning?"
                    ),
                    Some(Visual::Line {
                        from: (end - 2) as f64,
                        to: (start + 2) as f64,
                        step: 1.0,
                        marks,
                    }),
                    end,
                    &[fall - start, start + fall, -start],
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
                let marks = vec![
                    Mark { at: start as f64, label: format!("{start} now"), tone: Tone::Other },
                    Mark { at: end as f64, label: "?".into(), tone: Tone::Key },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "It is {start} degrees. By lunchtime it has risen {rise} degrees. \
                         How warm is it?"
                    ),
                    Some(Visual::Line {
                        from: (start - 2) as f64,
                        to: (end + 2) as f64,
                        step: 1.0,
                        marks,
                    }),
                    end,
                    &[start + rise + 1, rise, -start - rise],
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
                let marks = vec![
                    Mark { at: start as f64, label: format!("floor {start}"), tone: Tone::Other },
                    Mark { at: 0.0, label: "ground".into(), tone: Tone::Quiet },
                    Mark { at: end as f64, label: "?".into(), tone: Tone::Key },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "A lift is on floor {start} and goes down {down} floors. \
                         Where is it?"
                    ),
                    Some(Visual::Line {
                        from: (end - 1) as f64,
                        to: (start + 1) as f64,
                        step: 1.0,
                        marks,
                    }),
                    end,
                    &[down - start, start + down, 0],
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
