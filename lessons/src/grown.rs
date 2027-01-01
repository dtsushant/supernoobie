//! # grown — for somebody who can already do the arithmetic
//!
//! ## What this track is not
//!
//! It is not harder sums. Somebody who can multiply 47 by 23 gains nothing
//! from being asked to multiply 471 by 236. The gap in an adult's mathematics
//! is almost never the arithmetic — it is that the arithmetic was learned as a
//! procedure and never as a *thing*, so `a · b = |a||b|cos θ` is a formula to
//! be applied rather than a sentence that means something.
//!
//! So every lesson here takes one object and answers the question **what is it
//! actually doing**:
//!
//! ```text
//!     a complex number       a rotation and a stretch, in one multiplication
//!     a derivative           the slope of the tangent, which you can eyeball
//!     a dot product          how much of one arrow lies along another
//!     an eigenvector         the direction a matrix does not turn
//!     a determinant          the factor an area is multiplied by
//!     Bayes                  counting people, not multiplying percentages
//!     a logarithm            how many doublings
//!     a modulus              a clock that comes back round
//!     the chain rule         metres per turn times turns per second
//!     expected value         an average of outcomes, not a forecast
//!     big-O                  which term survives when n grows
//!     pigeonhole             more things than places, so somewhere holds two
//!     a matrix product       one motion after another, read right to left
//!     the bell curve         a counting shape — most ways to land in the middle
//!     gradient descent       feel the slope, step downhill, repeat — no formula
//!     e                      the one base whose growth rate equals its amount
//!     a triangular number    1 to n, folded into pairs that each make the same
//!     Fibonacci              each term the last two added — a rule defined on
//!                            itself, and the golden ratio hiding in the ratios
//!     Pythagoras             the square on the slope equals the two on the
//!                            sides — which is what distance itself is
//! ```
//!
//! ## Why these and not others
//!
//! They are the ones that keep turning up in the rest of this workspace.
//! `plotkit::complex` is the first, `dynamics.rs` the second, `render3.rs` the
//! third and fifth, `eigen.rs` the fourth. Learning them here is not a detour
//! from the graphics and the simulation — it *is* the graphics and the
//! simulation, asked one idea at a time.
//!
//! ## Numbers stay whole wherever they can
//!
//! Not out of timidity: a round whose answer is `6.4823` cannot be checked in
//! your head, so it tests arithmetic rather than understanding, which is
//! exactly the thing this track is not for. The matrices are chosen so their
//! eigenvectors are integer, the curves so their derivatives are, and the
//! disease rates so the counts come out exact.

use crate::day::{attempt_salt, slot, Seed};
use crate::{Aim, Arrow, Bar, Dot, Lesson, Mark, Round, Seg, Tone, Topic, Track, Visual, GRAVITY};

/// How many lessons the grown-up track knows.
pub const POOL: usize = 53;

/// The grown-up lesson for a day, on a given attempt.
///
/// `attempt` is "practise more": 0 is the day as served, and every later
/// attempt re-rolls the *same* lesson with fresh numbers. It is kept out of the
/// `slot` that picks the lesson, so practising stays on the idea just read
/// rather than jumping to another.
pub fn lesson(day: i64, attempt: u32) -> Lesson {
    build(slot(day, POOL, 0x9A17_0002), day, attempt)
}

/// Every topic the grown-up pool can offer today, each with its first figure,
/// for the "explore by topic" menu. The whole pool, since the grown-up track
/// has no levels to narrow it.
pub fn menu(day: i64) -> Vec<Topic> {
    (0..POOL)
        .map(|which| {
            let l = build(which, day, 0);
            Topic {
                slug: l.slug.clone(),
                title: l.title.clone(),
                track: Track::Grown,
                // No levels in this pool: one grown-up reader, one standard.
                level: 0,
                icon: l.rounds.first().and_then(|r| r.visual.clone()),
            }
        })
        .collect()
}

/// Serve one grown-up topic by slug. `None` if no grown lesson owns it, so the
/// caller can fall through to the kid pool. Keyed on the pool index, so a
/// chosen topic matches the day it would have been served on.
pub fn by_slug(slug: &str, day: i64, attempt: u32) -> Option<Lesson> {
    (0..POOL).find_map(|which| {
        (build(which, day, 0).slug == slug).then(|| build(which, day, attempt))
    })
}

/// Build the grown-up lesson at a pool index, on a day, on an attempt.
fn build(which: usize, day: i64, attempt: u32) -> Lesson {
    let mut s = Seed::new(
        (day as u64).wrapping_mul(0xD1B5_4A32) ^ (which as u64) << 8 ^ attempt_salt(attempt),
    );
    match which {
        0 => complex_rotation(&mut s),
        1 => the_derivative(&mut s),
        2 => dot_product(&mut s),
        3 => eigenvectors(&mut s),
        4 => natural_frequencies(&mut s),
        5 => determinant(&mut s),
        6 => doublings(&mut s),
        7 => clock_arithmetic(&mut s),
        8 => chain_rule(&mut s),
        9 => expected_value(&mut s),
        10 => big_o(&mut s),
        11 => pigeonhole(&mut s),
        12 => matrix_composition(&mut s),
        13 => bell_curve(&mut s),
        14 => gradient_descent(&mut s),
        15 => triangular_numbers(&mut s),
        16 => fibonacci(&mut s),
        17 => why_e(&mut s),
        18 => pythagoras(&mut s),
        19 => bits(&mut s),
        20 => primes_endless(&mut s),
        21 => and_or_not(&mut s),
        22 => xor(&mut s),
        23 => build_xor(&mut s),
        24 => powers(&mut s),
        25 => the_straight_line(&mut s),
        26 => big_numbers(&mut s),
        27 => counting_in_base_two(&mut s),
        28 => decimals_and_fractions(&mut s),
        29 => prime_factors(&mut s),
        30 => percentage(&mut s),
        31 => ratio(&mut s),
        32 => chance(&mut s),
        33 => between_any_two(&mut s),
        34 => half_adder(&mut s),
        35 => not_a_fraction(&mut s),
        36 => rate(&mut s),
        37 => slope(&mut s),
        38 => logarithm(&mut s),
        39 => combinations(&mut s),
        40 => inclusion_exclusion(&mut s),
        41 => taylor_series(&mut s),
        42 => sine_and_cosine(&mut s),
        43 => fourier(&mut s),
        44 => permutations(&mut s),
        45 => symmetry(&mut s),
        46 => integral(&mut s),
        47 => mean_and_median(&mut s),
        48 => adding_vectors(&mut s),
        // `spread` stays at its own index so its numbers do not re-roll; the new
        // lesson is appended after it, so no existing index shifts.
        49 => spread(&mut s),
        50 => geometric_decay(&mut s),
        51 => handshake_lemma(&mut s),
        // Appended after handshake_lemma so no existing index shifts and no
        // existing lesson's numbers re-roll. The B side of `sine-and-cosine`.
        52 => damped_oscillation(&mut s),
        _ => spread(&mut s),
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

/// `3 + 2i`, `-i`, `4`. Written the way somebody would write it by hand, which
/// means no `3 + -2i` and no `0 + 1i`.
fn cx(re: f64, im: f64) -> String {
    let r = (re * 1000.0).round() / 1000.0;
    let i = (im * 1000.0).round() / 1000.0;
    let n = |v: f64| {
        if v == v.trunc() {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    };
    match (r == 0.0, i == 0.0) {
        (true, true) => "0".into(),
        (false, true) => n(r),
        (true, false) => match i {
            1.0 => "i".into(),
            -1.0 => "-i".into(),
            _ => format!("{}i", n(i)),
        },
        (false, false) => {
            let mag = match i.abs() {
                1.0 => "i".to_string(),
                v => format!("{}i", n(v)),
            };
            format!("{} {} {}", n(r), if i < 0.0 { "-" } else { "+" }, mag)
        }
    }
}

/// `(3, 2)`.
fn vec2(x: f64, y: f64) -> String {
    let n = |v: f64| {
        let v = (v * 1000.0).round() / 1000.0;
        if v == v.trunc() {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    };
    format!("({}, {})", n(x), n(y))
}

// ---------------------------------------------------------------------------

/// Multiplying by a complex number is a rotation and a scaling, together.
fn complex_rotation(s: &mut Seed) -> Lesson {
    // Multipliers chosen so the answer is exact and the rotation is a quarter,
    // a half or an eighth turn -- angles you can see rather than compute.
    let ws: [(f64, f64, &str); 6] = [
        (0.0, 1.0, "a quarter turn anticlockwise, same length"),
        (0.0, -1.0, "a quarter turn clockwise, same length"),
        (-1.0, 0.0, "a half turn — which is why −1 = i²"),
        (0.0, 2.0, "a quarter turn, and twice as long"),
        (2.0, 0.0, "no turn at all, just twice as long"),
        (1.0, 1.0, "an eighth of a turn, and √2 times as long"),
    ];
    let mut rounds = Vec::new();
    let order = s.order(ws.len());
    for (n, &k) in order.iter().take(5).enumerate() {
        let (wr, wi, meaning) = ws[k];
        let zr = s.between(1, 4) as f64;
        let zi = s.between(-3, 3) as f64;
        // (zr + zi i)(wr + wi i)
        let pr = zr * wr - zi * wi;
        let pi = zr * wi + zi * wr;
        let plane = Visual::Plane {
            span: (zr.abs().max(zi.abs()).max(pr.abs()).max(pi.abs()) + 1.0).max(4.0),
            arrows: vec![
                Arrow {
                    from: (0.0, 0.0),
                    to: (zr, zi),
                    label: format!("z = {}", cx(zr, zi)),
                    tone: Tone::Subject,
                },
                Arrow { from: (0.0, 0.0), to: (pr, pi), label: "z × w".into(), tone: Tone::Key },
            ],
            dots: vec![],
            fill: vec![],
        };
        // The classic wrong answers: turning the other way, and multiplying the
        // parts separately as though i were a label rather than a number.
        //
        // **More candidates than are needed, and the first three DISTINCT ones
        // are taken.** Several of these coincide for particular z and w -- with
        // z = 2 and w = 2 all three of the obvious errors give the same number
        // as the right answer -- which left a round with one button on it. A
        // test caught it on a day eighteen months out.
        //
        // (The first attempt used `.dedup()`, which removes only ADJACENT
        // duplicates and therefore did nothing here. Worth remembering.)
        let candidates = [
            (pr, -pi),                     // turned the wrong way
            (zr * wr, zi * wi),            // parts multiplied separately
            (zr + wr, zi + wi),            // added instead of multiplied
            (-pi, pr),                     // one quarter turn too far
            (pr * 2.0, pi * 2.0),          // right direction, wrong length
            (pi, pr),                      // real and imaginary swapped
        ];
        let right = cx(pr, pi);
        let mut wrong_s: Vec<String> = Vec::new();
        for &(a, b) in &candidates {
            let t = cx(a, b);
            if t != right && !wrong_s.contains(&t) {
                wrong_s.push(t);
            }
            if wrong_s.len() == 3 {
                break;
            }
        }
        let wrong_ref: Vec<&str> = wrong_s.iter().map(|x| x.as_str()).collect();
        rounds.push(Round::worded(
            s,
            format!("Multiply z = {} by w = {}. Where does it land?", cx(zr, zi), cx(wr, wi)),
            Some(plane),
            right.clone(),
            &wrong_ref,
            format!(
                "{}. Multiplying by {} is {}. Lengths multiply and angles ADD — that is \
                 the one sentence. Doing it algebraically, {} × {} = {}, and the i² \
                 turning into −1 is where the rotation comes from.{}",
                cx(pr, pi),
                cx(wr, wi),
                meaning,
                cx(zr, zi),
                cx(wr, wi),
                cx(pr, pi),
                if n == 0 { " Watch the second arrow in the picture." } else { "" }
            ),
        ));
    }
    Lesson {
        slug: "complex-rotation".into(),
        title: "A complex number is a rotation".into(),
        hook: "i is not imaginary. It is a quarter turn, and multiplication is how you \
               apply it."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "Forget that anybody ever called it imaginary. A complex number z = a + bi is \
             simply a point on the plane — a to the right, b up — and the one thing worth \
             knowing is what multiplying BY one does: it rotates and it stretches, nothing \
             else. Every complex number is a 'turn-and-scale' instruction in disguise."
                .into(),
            "Write it as r·e^(iθ) and the rule becomes unmissable. r is its length, θ is its \
             angle. Multiply two of them and the lengths MULTIPLY while the angles ADD: \
             length × length, angle + angle. That single sentence is the whole of complex \
             multiplication, and everything else follows from it."
                .into(),
            "So i, which has length 1 and angle 90°, is a quarter turn and no stretch. Apply \
             it twice — turn 90° then 90° again — and you have turned 180°, which lands you on \
             −1. That is all i² = −1 ever meant: not a paradox to be uneasy about, a plain \
             fact about turning."
                .into(),
            // Where it came from.
            "Where it came from, because the history is the opposite of what people assume. \
             √−1 was not invented to solve x² = −1 — mathematicians were happy to call that \
             unsolvable. It was forced on them by the CUBIC: Cardano and Bombelli in the \
             1500s found that the formula for the real roots of a real cubic sometimes had to \
             travel through √−1 and back to arrive at an honest answer like 4. The quantity \
             that could not exist was doing real work, so it could not be dismissed. Only \
             around 1800 did Wessel, Argand and Gauss supply the picture — the plane — that \
             makes it obvious, and 'imaginary' is a 250-year-old insult that stuck."
                .into(),
            // The neighbour the reader probably half-knows.
            "If this smells like a rotation matrix, it is one. Multiplying by a + bi is \
             exactly applying the 2×2 matrix [[a, −b], [b, a]] to the point — and the \
             determinant of that matrix is a² + b² = |z|², the square of the stretch, which \
             is the determinant lesson agreeing from the other side. So complex numbers are \
             the special rotate-and-scale matrices, written as one number. Their big sibling \
             is the quaternion, which does the same trick for rotations in 3D and is why a \
             full 360° turn is not quite the identity."
                .into(),
            // Why it is worth learning, and where it is used.
            "Why it is worth learning, and where it pays off: 'rotate and scale' is one of \
             the most common things a computation ever has to do, and a complex number does \
             it with a single multiplication and no trigonometry at all. A 2D game or physics \
             engine can spin everything with one multiply by e^(iθ) instead of a tangle of \
             sines and cosines. Alternating-current engineering runs on it — voltage and \
             current are phasors, complex numbers that rotate. And it is the backbone of \
             signal processing and the Fourier transform, where a signal is built from pure \
             rotating phasors e^(iθ); the moment you are comfortable that i is a quarter \
             turn, that enormous subject stops looking like magic."
                .into(),
        ],
        rounds,
        takeaway: "Lengths multiply, angles add — that is all of complex multiplication, and \
                   i is just a quarter turn. It is the rotation matrix [[a,−b],[b,a]] written \
                   as one number, which is why it turns up anywhere something has to rotate: \
                   2D graphics, AC circuits, and the rotating phasors of the Fourier \
                   transform."
            .into(),
    }
}

/// The derivative, read off a picture rather than computed from a rule.
fn the_derivative(s: &mut Seed) -> Lesson {
    // Curves whose derivative is a whole number at whole inputs.
    #[allow(clippy::type_complexity)]
    let fs: [(&str, fn(f64) -> f64, fn(f64) -> f64, &str); 4] = [
        ("x²", |x| x * x, |x| 2.0 * x, "2x"),
        ("x³", |x| x * x * x, |x| 3.0 * x * x, "3x²"),
        ("x²/2", |x| x * x / 2.0, |x| x, "x"),
        ("x³/3", |x| x * x * x / 3.0, |x| x * x, "x²"),
    ];
    let mut rounds = Vec::new();
    let pairs: Vec<(usize, i64)> =
        (0..fs.len()).flat_map(|c| (1..=3).map(move |a| (c, a))).collect();
    let deal = s.order(pairs.len());
    for i in 0..5 {
        // Dealt from a shuffled pool of (curve, point), not drawn afresh each
        // round: drawing independently asked x³ at x = 2 twice in the same
        // lesson, and `well_formed` now refuses that.
        let (ci, ai) = pairs[deal[i]];
        let (name, f, df, dname) = fs[ci];
        let a = ai as f64;
        let slope = df(a);
        let span = 3.5;
        let pts: Vec<(f64, f64)> =
            (0..=80).map(|k| { let x = -span + 2.0 * span * k as f64 / 80.0; (x, f(x)) }).collect();
        // The tangent, drawn as a short segment so the eye can compare it with
        // the curve rather than with the axes.
        let t0 = a - 1.2;
        let t1 = a + 1.2;
        let tangent = Seg {
            from: (t0, f(a) + slope * (t0 - a)),
            to: (t1, f(a) + slope * (t1 - a)),
            label: "tangent".into(),
            tone: Tone::Key,
        };
        let graph = Visual::Graph {
            pts,
            segs: vec![tangent],
            dots: vec![Dot { at: (a, f(a)), label: format!("x = {a}"), tone: Tone::Subject }],
            xlabel: "x".into(),
            ylabel: name.into(),
        };
        if i == 3 {
            rounds.push(Round::worded(
                s,
                format!("For f(x) = {name}, where is the tangent flat?"),
                Some(graph),
                "x = 0",
                &["nowhere", "x = 1", "everywhere"],
                format!(
                    "At x = 0. f'(x) = {dname}, and that is zero only at the origin. A \
                     flat tangent is what 'stationary' means, and it is how every \
                     optimiser on earth finds a minimum: walk until the slope is zero."
                ),
            ));
        } else {
            let wrong = [slope + 1.0, slope + 2.0, f(a)];
            let mut seen = vec![slope];
            let mut wrong_v = Vec::new();
            for w in wrong {
                if !seen.contains(&w) {
                    seen.push(w);
                    wrong_v.push(w as i64);
                }
            }
            // `slope` is whole by construction, so comparing as i64 is exact.
            rounds.push(Round::numeric(
                s,
                format!("f(x) = {name}. What is the slope of the tangent at x = {a}?"),
                Some(graph),
                slope as i64,
                &wrong_v,
                format!(
                    "{}. The derivative of {name} is {dname}, so at x = {a} the slope is \
                     {}. Read it off the picture as a triangle: go one step right along \
                     the tangent and you rise {} — that ratio IS the derivative, and the \
                     formula is only a shortcut for measuring it.",
                    slope as i64,
                    slope as i64,
                    slope as i64
                ),
            ));
        }
    }
    Lesson {
        slug: "derivative".into(),
        title: "A derivative is a slope you can see".into(),
        hook: "Before it is a rule about powers, it is the steepness of a line resting on \
               a curve."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "Pick a point on a curve and lay a straight line against it so they just touch and \
             agree in direction. The slope of that line is the derivative at that point. That \
             is the whole definition — a steepness — and everything else in a calculus course \
             is a way of calculating it without having to draw the line."
                .into(),
            "Slope means rise over run: take one step to the right and see how far you rise. \
             On a straight line that ratio is the same everywhere, which is why a line has a \
             single slope; a curve bends, so it has a different slope at every point, and the \
             derivative is the function that reports it."
                .into(),
            // Where it came from.
            "Where it came from: from two problems that turned out to be one. Newton around \
             1666 was chasing instantaneous velocity — how fast is a thing moving at THIS \
             instant, not over the last hour — and Leibniz around 1675 was chasing the \
             tangent to a curve. They were the same question, both answered by letting a step \
             h shrink towards zero, and the two men fought bitterly for the rest of their \
             lives over who got there first. Leibniz lost the fight and won the notation: the \
             dy/dx you still write is his."
                .into(),
            "That shrinking step is also where the famous rule comes from, so it need not be \
             taken on faith. 'The derivative of xⁿ is n·xⁿ⁻¹' falls straight out of asking \
             what (x+h)ⁿ − xⁿ, divided by h, settles down to as h shrinks: every term that \
             still has an h in it vanishes, and n·xⁿ⁻¹ is simply what is left standing."
                .into(),
            // Why it is worth learning, with the neighbours named.
            "Why it is worth learning: it is the universal language of CHANGE. Anything that \
             varies has a derivative, and the derivative is its rate — position gives \
             velocity, velocity gives acceleration, total cost gives marginal cost, a \
             population gives its growth rate. If a quantity moves, calculus is how you talk \
             about how fast. It also has an exact opposite, the integral, which adds the rate \
             back up into the total — that two-way street is the fundamental theorem of \
             calculus, and it is the reason the subject hangs together."
                .into(),
            // Where it is actually used.
            "And the single most useful thing it does: where the slope is zero, the curve has \
             momentarily stopped climbing or falling — a peak or a valley. So 'find the best' \
             becomes 'find where the derivative is zero', and that one move is how a \
             least-squares line is fitted, how a lens is designed, and how a neural network is \
             trained. The gradient-descent lesson is this idea in motion: it cannot solve for \
             the bottom, so it reads the derivative under its feet and steps downhill until \
             the slope goes flat."
                .into(),
        ],
        rounds,
        takeaway: "Lay a straight line on the curve and measure its steepness — that is a \
                   derivative, the rate at which something changes. Anything that moves has \
                   one, its opposite is the integral, and the spot where it hits zero is how \
                   you find every maximum and minimum there is."
            .into(),
    }
}

/// The integral, as the area under a rate -- the exact reverse of the
/// derivative, and the twin it should be met beside.
///
/// Added 2026-12-29 to fill the most glaring gap in the grown-up pool: the
/// derivative had been here since the start and its opposite was nowhere, even
/// though `the_derivative` ends by naming the integral three times. A calculus
/// shelf with differentiation and no integration is half a staircase.
///
/// The whole-number discipline (rule 3) is what shapes the figures: a steady
/// rate makes a RECTANGLE whose area is rate times time, and a rate rising as
/// 2t makes a TRIANGLE whose area is a² -- both whole at whole inputs, so the
/// answer tests whether the reader sees the area, not whether they can divide.
/// The rate is drawn against time and the total is the area beneath it, which
/// is the one picture that makes "adding up a rate" and "the area of a shape"
/// visibly the same thing.
fn integral(s: &mut Seed) -> Lesson {
    // (kind, p, a): kind 0 is a steady tap pouring p litres a minute for a
    // minutes -- a rectangle of area p*a. kind 1 is a flow rising as 2t litres
    // a minute -- a triangle of area a*a. Every area below is distinct
    // (12,20,14,18,24,16,25,36), so no two dealt rounds can read as the same
    // question, the way `the_derivative` deals its (curve, point) pairs.
    let cases: &[(u8, i64, i64)] = &[
        (0, 3, 4),
        (0, 5, 4),
        (0, 2, 7),
        (0, 6, 3),
        (0, 4, 6),
        (1, 0, 4),
        (1, 0, 5),
        (1, 0, 6),
    ];
    let deal = s.order(cases.len());

    // One renderer for both shapes: a rate against time, the interval drawn
    // from 0 to a so the curve's right-hand end IS the moment the total is
    // taken, with a dashed drop to the axis closing the region off.
    let graph = |kind: u8, p: i64, a: i64| {
        let af = a as f64;
        let rate = move |t: f64| if kind == 0 { p as f64 } else { 2.0 * t };
        let pts: Vec<(f64, f64)> =
            (0..=60).map(|k| { let x = af * k as f64 / 60.0; (x, rate(x)) }).collect();
        let top = rate(af);
        Visual::Graph {
            pts,
            segs: vec![Seg { from: (af, 0.0), to: (af, top), label: "now".into(), tone: Tone::Key }],
            dots: vec![Dot { at: (af, top), label: format!("{a} min"), tone: Tone::Subject }],
            xlabel: "minutes".into(),
            ylabel: "litres a minute".into(),
        }
    };

    let mut rounds = Vec::new();
    for i in 0..5 {
        if i == 3 {
            // The round that says WHY the area is worth reading, over the most
            // famous instance of it -- and the one that names the neighbour.
            let v = 4.0;
            let t = 5.0;
            let speed = Visual::Graph {
                pts: (0..=40).map(|k| (t * k as f64 / 40.0, v)).collect(),
                segs: vec![Seg { from: (t, 0.0), to: (t, v), label: "now".into(), tone: Tone::Key }],
                dots: vec![],
                xlabel: "time".into(),
                ylabel: "speed".into(),
            };
            rounds.push(Round::worded(
                s,
                "A graph shows a car's SPEED against time. What does the area underneath it measure?",
                Some(speed),
                "the distance travelled",
                &["its top speed", "its acceleration", "the time taken"],
                "The distance. Speed is the rate distance piles up, so the distance IS the \
                 speed added up over time -- which on the graph is the area under the line. \
                 This is the exact reverse of the derivative, which turned distance back into \
                 speed by taking a slope; integrating and differentiating undo each other, and \
                 that round trip is the fundamental theorem of calculus.",
            ));
            continue;
        }
        let (kind, p, a) = cases[deal[i]];
        if kind == 0 {
            let area = p * a;
            rounds.push(Round::numeric(
                s,
                format!("A tap pours {p} litres a minute into a tub for {a} minutes. How much water?"),
                Some(graph(kind, p, a)),
                area,
                // Added the two numbers instead of multiplying; read the rate
                // and forgot the time; doubled the rectangle into nothing.
                &[p + a, p, 2 * area],
                format!(
                    "{area} litres. The rate is the height of the line and the time is its \
                     width, so the water is the AREA of the rectangle underneath: {p} \u{00d7} {a} = \
                     {area}. That is an integral in its plainest shape -- a steady rate added up \
                     is simply rate times time -- and it is the rectangle every harder integral \
                     is secretly made of."
                ),
            ));
        } else {
            let area = a * a;
            let toprate = 2 * a;
            rounds.push(Round::numeric(
                s,
                format!(
                    "Water flows in faster and faster: after t minutes the rate is 2t litres a \
                     minute. How much water after {a} minutes?"
                ),
                Some(graph(kind, p, a)),
                area,
                // Treated the rising rate as if it were steady at its peak (the
                // whole rectangle); mistook the final rate for the total; the
                // bare time.
                &[toprate * a, toprate, a],
                format!(
                    "{area} litres. The rate climbs in a straight line from 0 to {toprate}, so \
                     the water is the TRIANGLE under it: half of base {a} times height {toprate}, \
                     which is {area}. A changing rate cannot be multiplied like a steady one -- \
                     you take the area, and for a straight line that area is a triangle. That is \
                     the whole reason the integral has to exist: almost no real rate holds still."
                ),
            ));
        }
    }

    Lesson {
        slug: "integral".into(),
        title: "An integral is an area you add up".into(),
        hook: "Before it is a rule about powers run backwards, it is the area trapped under a \
               curve -- the total you get by adding a rate up over time."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "An integral is an area: the region trapped between a curve and the axis. And it is \
             the same thing as a TOTAL -- the amount you get by adding up a rate over some \
             stretch of time. Those are one idea, because a rate drawn against time makes a \
             shape, and the amount that piled up is exactly the area of that shape."
                .into(),
            // The rectangle-and-triangle core, and why it is not one multiplication.
            "If the rate never changes, the total is just rate times time: a rectangle, height \
             times width. The whole difficulty -- and the whole point -- is that most rates DO \
             change while you are adding them up, so the shape underneath is not a rectangle and \
             no single multiplication will reach it. The integral is the tool for totalling a \
             quantity that is varying as it accumulates."
                .into(),
            // Where it came from.
            "Where it came from: the area problem is older than algebra. Archimedes, around 250 \
             BC, found the area under a parabola by filling it with ever-smaller triangles and \
             summing an infinite row of them -- integration in all but name, eighteen centuries \
             early. What Newton and Leibniz added in the 1600s was the astonishing shortcut: \
             that this ancient area problem is the exact REVERSE of the derivative, so an area \
             can be found by running differentiation backwards instead of summing slivers by \
             hand."
                .into(),
            // Why it is worth learning.
            "Why it is worth learning: it is how you get a total out of a rate, and rates are \
             everywhere. Distance is speed integrated over time; the water in a tub is the \
             inflow integrated; the charge in a battery is the current integrated; the earnings \
             of a changing wage are the wage integrated. Whenever you know how fast something \
             accumulates and want how much has accumulated, the answer is an integral."
                .into(),
            // Where it is actually used -- including the one that surprises people.
            "It is also the hidden engine of probability. The chance a measurement lands in some \
             range is the AREA under the bell curve across that range -- which is why the total \
             area under the whole curve is exactly 1: the measurement lands somewhere, for \
             certain. Areas and volumes, centres of mass, the work done by a force over a \
             distance, the present value of a stream of payments: every one of them is an \
             integral."
                .into(),
            // The neighbour, named and tied in.
            "Its twin is the derivative, and the two should be met together. The derivative \
             takes a total and reports its rate; the integral takes a rate and rebuilds the \
             total. Do one and then the other and you land back where you began -- that round \
             trip is the fundamental theorem of calculus, and it is the reason a subject that \
             looks like two separate tricks is really one idea seen from both ends."
                .into(),
        ],
        takeaway: "An integral is the area under a curve -- and the total you get by adding a \
                   rate up over time. It is the exact reverse of the derivative: a slope turns \
                   a total into a rate, an area turns the rate back into the total."
            .into(),
        rounds,
    }
}

/// Spread -- the second number every dataset needs, after its average. Two sets
/// can share a mean and look nothing alike, and the thing that tells them apart
/// is how far the values sit from that mean.
///
/// Added 2026-12-29 to complete a trio: `mean-and-median` gives a dataset's
/// CENTRE, `bell-curve` gives its SHAPE, and this gives its SPREAD. Built on the
/// Bars renderer with whole-integer data, so the headline answer -- the range,
/// biggest minus smallest -- is exact, and the standard deviation is named and
/// explained as the refined measure the range is a first rough stand-in for
/// (its arithmetic is not whole, so it is taught, not computed, the way
/// `measuring` once handled units).
fn spread(s: &mut Seed) -> Lesson {
    // Five integer values apiece; each set's RANGE (max - min) is distinct
    // across the pool -- 8, 40, 12, 18, 20 -- so two dealt range rounds can
    // never read as the same question.
    let sets: &[[i64; 5]] = &[
        [2, 4, 6, 8, 10],
        [10, 20, 30, 40, 50],
        [4, 8, 10, 12, 16],
        [1, 3, 10, 17, 19],
        [20, 25, 30, 35, 40],
    ];
    let deal = s.order(sets.len());

    let bars = |set: [i64; 5]| {
        let lo = *set.iter().min().unwrap();
        let hi = *set.iter().max().unwrap();
        Visual::Bars {
            bars: set
                .iter()
                .map(|&v| Bar {
                    label: v.to_string(),
                    value: v as f64,
                    // The shortest and tallest carried apart, since the range is
                    // the gap between exactly those two.
                    tone: if v == hi {
                        Tone::Key
                    } else if v == lo {
                        Tone::Other
                    } else {
                        Tone::Subject
                    },
                })
                .collect(),
        }
    };

    let mut rounds = Vec::new();
    for i in 0..5 {
        let set = sets[deal[i]];
        let lo = *set.iter().min().unwrap();
        let hi = *set.iter().max().unwrap();
        let range = hi - lo;
        match i {
            0 | 1 => {
                rounds.push(Round::numeric(
                    s,
                    "The simplest measure of spread is the RANGE: the biggest value take away the smallest. What is it here?",
                    Some(bars(set)),
                    range,
                    // The two ends on their own, and their sum -- the slip of
                    // adding where you should subtract.
                    &[hi, lo, hi + lo],
                    format!(
                        "{range}. The range is {hi} \u{2212} {lo} = {range} -- the whole width the \
                         values are spread across. It is the quickest spread there is, and also \
                         the crudest: it looks only at the two extremes and ignores everything \
                         in between, so one freak value can blow it up. Still, a range of \
                         {range} tells you at a glance that these numbers are not all bunched \
                         together."
                    ),
                ));
            }
            2 => {
                rounds.push(Round::worded(
                    s,
                    "Two groups have the very same average. One is bunched tightly around it, the other scattered far and wide. What tells them apart?",
                    Some(bars(set)),
                    "their spread",
                    &["their average", "their total", "nothing -- they are the same"],
                    "Their spread. The average is the balance point and says nothing about how \
                     far the values wander from it, so two datasets can share a mean and be \
                     completely different animals -- a class where everyone scored near 50 and \
                     a class split between 10s and 90s both average 50. Spread is the second \
                     number you always need: centre tells you WHERE, spread tells you HOW \
                     scattered.",
                ));
            }
            3 => {
                rounds.push(Round::worded(
                    s,
                    "If all five numbers were identical, what would the spread be?",
                    Some(bars(set)),
                    "zero",
                    &["still large", "the average", "impossible to say"],
                    "Zero. Spread measures how far the values sit from their average, so if they \
                     are all the same there is no distance at all -- the range is zero and so is \
                     the standard deviation. Spread only grows as the values pull away from the \
                     middle, which is exactly why it measures disagreement, risk, unreliability: \
                     the things that happen when numbers refuse to sit still.",
                ));
            }
            _ => {
                rounds.push(Round::worded(
                    s,
                    "The usual one-number summary of how far values typically sit from the mean is called the...?",
                    Some(bars(set)),
                    "standard deviation",
                    &["mean", "median", "mode"],
                    "The standard deviation. The range only sees the two extremes; the standard \
                     deviation uses every value -- roughly, the typical distance from the mean -- \
                     so it is the honest measure of spread and the one quoted everywhere. Its \
                     exact arithmetic (square the distances, average them, square-root the \
                     result) is more than this round needs; what matters is that it is ONE \
                     number for the whole scatter, the partner to the mean.",
                ));
            }
        }
    }

    Lesson {
        slug: "spread".into(),
        title: "The average is only half the story".into(),
        hook: "Two sets of numbers can have the very same average and look nothing alike. The \
               difference is their spread."
            .into(),
        idea: vec![
            // What it is.
            "Every set of numbers needs TWO summaries, not one. The average tells you where the \
             middle is; the spread tells you how far the numbers wander from that middle. Quote \
             only the average and you have hidden half of what is going on -- a lake with an \
             average depth of one metre can still drown you where it is four metres deep."
                .into(),
            // The mechanism / two measures.
            "The simplest spread is the RANGE: biggest minus smallest, the whole width the data \
             covers. It is quick but crude, because it looks only at the two extremes and a \
             single freak value can blow it up. The measure that fixes that is the STANDARD \
             DEVIATION -- roughly the typical distance of a value from the mean, using every \
             value rather than just the ends. Both answer the same question: how scattered is \
             this?"
                .into(),
            // Where it came from.
            "Where it came from: from astronomers and surveyors in the early 1800s trying to \
             pin down how much to trust a measurement. Gauss and his contemporaries, averaging \
             repeated observations of the same star, needed a number for how much the readings \
             disagreed with each other -- and that number, the spread of the errors, is what \
             became the standard deviation. Spread was born as a measure of doubt."
                .into(),
            // Why it is worth learning.
            "Why it is worth learning: spread IS risk. Two investments with the same average \
             return are not the same investment if one swings wildly and the other barely \
             moves -- the swing is the spread, and it is the whole of what 'risky' means. Two \
             suppliers with the same average delivery time are not equal if one is reliable and \
             the other is sometimes a week late. Whenever consistency matters, it is the spread \
             you are really asking about, not the average."
                .into(),
            // Where used, and the neighbours.
            "Where it turns up: quality control (a machine making parts to the same average \
             size is useless if the spread is too wide to fit); finance, where spread is called \
             volatility and is priced directly; exam grading; the reliability of anything \
             measured more than once. Its neighbours are already on this shelf: the mean and \
             median, which give the centre this measures the scatter around, and the bell \
             curve, whose WIDTH simply IS the standard deviation -- a narrow bell is small \
             spread, a flat wide one is large."
                .into(),
        ],
        takeaway: "After the average, ask the spread: how far the numbers wander from the \
                   middle. The range (biggest minus smallest) is the quick version; the \
                   standard deviation is the honest one. Same average, different spread, means \
                   a different story -- and in money, spread is just the word risk."
            .into(),
        rounds,
    }
}

/// Mean against median -- the two "averages", and which one is being used to
/// mislead you. The owner asked for exactly this on 2026-12-28: "which average
/// is lying to you? -- mean against median on a salary distribution, where both
/// numbers are true and only one is honest."
///
/// Built 2026-12-29 on the Bars renderer and whole-number data, so the round
/// tests whether the reader sees what each average DOES -- the mean dragged up
/// by one big salary, the median sitting unmoved in the middle -- rather than
/// whether they can divide. The punchline round is the one that matters: double
/// the top earner's pay and the median does not budge, because it never looked
/// at the size of the extreme, only at its position. The kid `average` lesson
/// teaches the mean as "add and halve"; this is its grown-up other half.
fn mean_and_median(s: &mut Seed) -> Lesson {
    // Five salaries in thousands, sorted, the fifth a high earner. Each set has
    // a WHOLE mean (sum divisible by five) and a median -- the middle, index 2
    // -- that differs from it, so the gap between the two is the lesson. One set
    // is dealt per day; distinct medians across the pool are not needed, since a
    // lesson only ever shows one.
    let sets: &[[i64; 5]] = &[
        [16, 18, 20, 22, 84], // median 20, mean 32
        [15, 18, 21, 24, 72], // median 21, mean 30
        [20, 22, 24, 26, 88], // median 24, mean 36
        [14, 19, 23, 24, 80], // median 23, mean 32
        [17, 19, 20, 21, 78], // median 20, mean 31
    ];
    let pick = sets[s.order(sets.len())[0]];
    let median = pick[2];
    let mean = pick.iter().sum::<i64>() / 5;

    let bars = || Visual::Bars {
        bars: pick
            .iter()
            .enumerate()
            .map(|(i, &v)| Bar {
                label: v.to_string(),
                value: v as f64,
                // The one high earner carried apart, so the eye sees the skew
                // before it does any arithmetic.
                tone: if i == 4 { Tone::Key } else { Tone::Subject },
            })
            .collect(),
    };

    let mut rounds = Vec::new();

    rounds.push(Round::numeric(
        s,
        "Five people earn these amounts (in thousands). Line them up in order: what is the one in the MIDDLE?",
        Some(bars()),
        median,
        // Picked the top earner, picked the bottom, or gave the mean.
        &[pick[4], pick[0], mean],
        format!(
            "{median} thousand. That is the MEDIAN -- sort everyone and take the middle \
             person, so two earn more and two earn less. It does not care how big the biggest \
             salary is, only that it is above the middle: the {} up top could be anything and \
             the middle would still be {median}.",
            pick[4]
        ),
    ));

    rounds.push(Round::numeric(
        s,
        "Now add all five up and divide by five. What is the MEAN?",
        Some(bars()),
        mean,
        // The median, the top earner, and the second-top -- the plausible
        // near-misses.
        &[median, pick[4], pick[3]],
        format!(
            "{mean} thousand. That is the MEAN -- pool every salary and share it out equally. \
             Notice it is well above the middle person's {median}: the single big earner of {} \
             is pulling the average up, so the 'average salary' of {mean} is one that four of \
             the five people do not actually make.",
            pick[4]
        ),
    ));

    rounds.push(Round::worded(
        s,
        "Four of the five earn well below the mean. Which average describes a TYPICAL person here?",
        Some(bars()),
        "the median",
        &["the mean", "neither", "both equally"],
        format!(
            "The median. A typical person is a middle person, and the median IS the middle \
             person -- {median} thousand, which four of the five are close to. The mean of \
             {mean} describes a person who does not exist here: it sits in the empty gap \
             between the many who earn little and the one who earns a lot.",
        ),
    ));

    rounds.push(Round::worded(
        s,
        "The top earner's pay now doubles. What happens to the MEDIAN?",
        Some(bars()),
        "it does not change",
        &["it doubles", "it rises a little", "it halves"],
        format!(
            "It does not change -- it is still {median}. The median only asks WHERE the middle \
             is, never how large the extremes are, so the top salary can run off to infinity \
             and the middle person is unmoved. The mean would leap. That is the whole reason \
             the two exist: the median is what you reach for when a few huge values would \
             otherwise drown out everyone else.",
        ),
    ));

    rounds.push(Round::worded(
        s,
        "If instead everyone earned roughly the same, how would the mean and median compare?",
        Some(bars()),
        "almost equal",
        &["still far apart", "the mean much lower", "impossible to say"],
        "Almost equal. The mean and median only split apart when the data is LOPSIDED -- a long \
         tail of a few large (or a few tiny) values pulling the mean toward them. On a \
         symmetric spread they sit on top of each other, which is exactly what happens under a \
         bell curve, where mean and median are the same point. So the distance between the two \
         is itself a measurement: it tells you how skewed the picture is.",
    ));

    Lesson {
        slug: "mean-and-median".into(),
        title: "Which average is lying to you?".into(),
        hook: "Two numbers both called the average, both true -- and on a lopsided set they \
               tell opposite stories."
            .into(),
        idea: vec![
            // What it is.
            "There are two everyday 'averages' and they are not the same. The MEAN is what you \
             get by pooling everything and sharing it out equally -- add the numbers, divide by \
             how many. The MEDIAN is what you get by lining everyone up in order and taking the \
             one in the middle. On friendly data they nearly agree; on lopsided data they can \
             be miles apart, and then the choice of which to quote is really a choice of what \
             story to tell."
                .into(),
            // Why they differ -- the mechanism.
            "The difference is in what each one notices. The mean adds up every value, so one \
             enormous salary pulls it upward in proportion to its size. The median only counts \
             POSITIONS -- who is above the middle and who is below -- so it cannot be dragged \
             by an extreme at all: the biggest value could double or treble and the middle \
             person would not move. That blindness to size is not a flaw; it is the whole point \
             of the median."
                .into(),
            // Where it came from.
            "Where they came from: the mean is ancient, the natural idea of a fair share. The \
             median and the wider family of percentiles were made respectable much later, in \
             the nineteenth century, by Francis Galton and the early statisticians, precisely \
             because the mean was misbehaving on skewed social data like incomes and heights -- \
             they needed an average that the rich tail could not distort."
                .into(),
            // Why it is worth learning.
            "Why it is worth learning: 'the average' is one of the most common ways a true \
             number is used to give a false impression. A company can boast a mean salary of \
             fifty thousand while most of its staff earn thirty, because a handful at the top \
             carry the mean. Knowing to ask 'mean or median?' -- and knowing that the gap \
             between them measures the skew -- is basic defence against being misled by a \
             statistic that is not even wrong."
                .into(),
            // Where it is used, and the neighbour.
            "Where it turns up: incomes and house prices (always quote the median -- a few \
             mansions wreck the mean), the response time of a website (engineers watch the \
             median and the 99th percentile, never the mean, which one slow request can ruin), \
             exam marks, waiting times. And the neighbour to hold onto is the bell curve: it is \
             perfectly symmetric, so under it the mean and median land on the same spot. The \
             moment they separate, you are no longer looking at a bell -- you are looking at \
             something with a tail, and the tail is the story."
                .into(),
        ],
        takeaway: "The mean shares everything out equally and is dragged by extremes; the \
                   median is just the middle person and ignores how big the extremes are. When \
                   they disagree, the data is skewed -- and whoever picked which one to show \
                   you chose the story."
            .into(),
        rounds,
    }
}

/// Adding vectors, tip to tail -- an arrow is a size and a direction, and two
/// of them add by walking one then the other.
///
/// Added 2026-12-29. The grown-up track's stated destination is simulation --
/// the owner's own words, "make a rotating engine, push a boulder off a cliff
/// with proper force application" -- and every one of those is built on adding
/// vectors: a net force is the sum of the forces on a thing. The pool had the
/// dot product (how much one arrow lies along another) and complex numbers as
/// arrows that rotate, but not the first fact of all: how two arrows add. This
/// is that floor.
///
/// Whole-integer components throughout, drawn on the plane the determinant and
/// complex-rotation lessons already use, with the second arrow carried tip to
/// tail from the first so the triangle -- and the resultant closing it -- is the
/// figure rather than a caption. The answer is a point, written (x, y) the way
/// `complex_rotation` writes a complex number, so the round cannot be passed by
/// arithmetic on one coordinate alone.
fn adding_vectors(s: &mut Seed) -> Lesson {
    // (ax, ay, bx, by) with small integer parts and DISTINCT sums, so no two
    // rounds can read as the same question -- the sums are (3,4) (5,3) (3,3)
    // (5,4) (4,4) (5,5) (5,2) (3,5), all different.
    let cases: &[(i64, i64, i64, i64)] = &[
        (2, 1, 1, 3),
        (2, 2, 3, 1),
        (1, 4, 2, -1),
        (3, 1, 2, 3),
        (3, 2, 1, 2),
        (4, 1, 1, 4),
        (2, 3, 3, -1),
        (1, 1, 2, 4),
    ];
    let deal = s.order(cases.len());

    // A point as the plane lesson writes it, so "(3, -1)" not "3 + -1".
    let vec2 = |x: i64, y: i64| format!("({x}, {y})");

    let mut rounds = Vec::new();
    for i in 0..5 {
        let (ax, ay, bx, by) = cases[deal[i]];
        let (sx, sy) = (ax + bx, ay + by);
        let span = [ax, ay, bx, by, sx, sy, ax + bx]
            .iter()
            .map(|v| v.unsigned_abs() as f64)
            .fold(4.0_f64, f64::max)
            + 1.0;
        let plane = Visual::Plane {
            span,
            arrows: vec![
                Arrow {
                    from: (0.0, 0.0),
                    to: (ax as f64, ay as f64),
                    label: format!("a = {}", vec2(ax, ay)),
                    tone: Tone::Subject,
                },
                // b carried tip-to-tail from the head of a, so the walk is the
                // picture: start at a, then go along b.
                Arrow {
                    from: (ax as f64, ay as f64),
                    to: (sx as f64, sy as f64),
                    label: format!("b = {}", vec2(bx, by)),
                    tone: Tone::Other,
                },
                Arrow {
                    from: (0.0, 0.0),
                    to: (sx as f64, sy as f64),
                    label: "a + b".into(),
                    tone: Tone::Key,
                },
            ],
            dots: vec![],
            fill: vec![],
        };

        if i == 3 {
            // Commutativity, seen as a shape rather than asserted: walk a-then-b
            // or b-then-a and the two routes are the two sides of one
            // parallelogram, meeting at the same far corner.
            rounds.push(Round::worded(
                s,
                "Would walking b first and then a land you anywhere different?",
                Some(plane),
                "no -- the same point",
                &["yes, somewhere else", "only if a = b", "only if both point up"],
                "No -- you arrive at the very same corner. Walking a then b, or b then a, \
                 traces the two different sides of one parallelogram to its far corner, so \
                 a + b = b + a. Order never matters when you ADD vectors (it very much does \
                 when you multiply or rotate them), and that is why a pile of forces on an \
                 object can be totted up in any order you like.",
            ));
            continue;
        }

        let right = vec2(sx, sy);
        // The real slips: subtracted instead of added, swapped the across- and
        // up-totals, or doubled the result. First three distinct take the slots,
        // the way `complex_rotation` guards against a round with one button.
        let candidates = [
            vec2(ax - bx, ay - by),
            vec2(sy, sx),
            vec2(ax * bx, ay * by),
            vec2(2 * sx, 2 * sy),
            vec2(bx + ax, by - ay),
        ];
        let mut wrong_s: Vec<String> = Vec::new();
        for c in candidates {
            if c != right && !wrong_s.contains(&c) {
                wrong_s.push(c);
            }
            if wrong_s.len() == 3 {
                break;
            }
        }
        let wrong_ref: Vec<&str> = wrong_s.iter().map(|x| x.as_str()).collect();
        rounds.push(Round::worded(
            s,
            format!("Walk a = {} and then b = {}, tip to tail. Where do you end up?", vec2(ax, ay), vec2(bx, by)),
            Some(plane),
            right.clone(),
            &wrong_ref,
            format!(
                "{right}. Lay b's tail on a's head and the far end is the sum. You do it one \
                 direction at a time: the across-parts add, {ax} + {bx} = {sx}, and the \
                 up-parts add, {ay} + {by} = {sy}, with no crossing-over between them. That \
                 independence is the whole convenience of coordinates -- a two-dimensional \
                 problem is just two one-dimensional ones stacked."
            ),
        ));
    }

    // THE ROUND YOU DO RATHER THAN ANSWER, added 2026-12-29, and it goes
    // FIRST -- `rounds.insert(0, ..)` rather than `push`.
    //
    // Settled by the owner on 2026-12-27: a lesson must open with something
    // to touch. Reaching it by `push` meant six paragraphs and five questions
    // before a reader got to do anything, which is the exact shape of the
    // complaint on 29 Dec -- "close to no human will want to read". Cross the
    // gap first; the prose explains what you just felt.
    //
    // Everything above this asks you to recognise a sum. This asks you to USE
    // one, and never says the word. A launch velocity is an arrow: the push is
    // fixed, so all you are choosing is which way it points -- and the across
    // part and the up part trade against each other, which is the previous
    // rounds' "the two directions never interfere" turned into something that
    // can be felt. Aim flat and you have speed but no time in the air. Aim
    // steep and you have time but are going nowhere. The best is the middle,
    // and nobody is told that.
    //
    // The gap is derived from the push so it moves with the day, and
    // `well_formed` refuses it unless there is an angle that gets across AND
    // an angle that does not.
    {
        let speed = 8.0 + (s.between(0, 5) as f64);
        let best = speed * speed / GRAVITY;
        // Between a third and three fifths of the best throw: always
        // crossable, never crossable by accident.
        let gap = best * (0.34 + 0.05 * s.between(0, 5) as f64);
        rounds.insert(0, Round::aiming(
            format!(
                "Across the gap. You are pushed off at {speed:.0} metres a second -- that part \
                 is fixed. All you choose is which way it points."
            ),
            Aim { gap, speed, puff: 0.0 },
            format!(
                "The push is an arrow of fixed length, and aiming it only decides how much of \
                 it is ACROSS and how much is UP. Flat gives you speed with no time to use \
                 it; steep gives you time with nowhere to go. Distance is the two multiplied \
                 together, so the furthest throw is the one that splits the arrow evenly -- \
                 45 degrees, where the across-part and the up-part are the same size. That is \
                 why {:.0} and {:.0} degrees land on exactly the same spot: they are the same \
                 two numbers swapped over.",
                30.0,
                60.0
            ),
        ));
    }

    // THE SECOND GAP, and the reason the first one exists.
    //
    // Round 0 lets them find 45. This one is too wide for 45, or for any
    // angle at all -- `well_formed` refuses it unless aiming alone fails --
    // so there is nothing to do but use the fart. And a fart aimed downwards
    // pushes you UP, which buys hang time and does not touch how fast you are
    // already going across. So the best angle is no longer 45: a flatter
    // throw keeps more speed across the page for the extra time to spend.
    //
    // That is the lesson's own claim -- the across-part and the up-part do
    // not interfere -- turned into something that can only be found by doing
    // it. BUT the gap got wider, THEREFORE you need the fart, AND BECAUSE the
    // fart only buys time, flat is suddenly better than 45.
    {
        let speed = 8.0 + (s.between(0, 4) as f64);
        // The fart scales with the push, which keeps every one of these rounds
        // the same SHAPE however the day's numbers fall: with `p` a fixed
        // fraction of `v`, the ratio of the puffed throw to the plain one does
        // not depend on `v` at all.
        let puff = speed * (0.50 + 0.03 * s.between(0, 3) as f64);
        let plain = speed * speed / GRAVITY;
        // Wide enough that aiming alone fails, AND that aiming flat-out fails
        // even with the fart -- so what wins is a band in the middle rather
        // than "go as flat as the dial allows".
        let gap = plain * 1.28;
        rounds.insert(
            1,
            Round::aiming(
                "Wider. No angle gets you over this one -- but you have one fart, and a \
                 fart pushes you UP. You cannot let it go on the way up, so tap at the top.",
                Aim { gap, speed, puff },
                "A fart aimed down pushes you up, and up buys TIME. It does not change how \
                 fast you are going across the page -- nothing does, once you have left the \
                 ledge -- so the extra distance is just your across-speed multiplied by the \
                 extra hanging about. Two things follow. The best MOMENT is the very top: \
                 what a puff buys depends on how fast you are still going up, so from the \
                 top it is worth the most of any moment you are allowed. And the best ANGLE \
                 is no longer 45 -- a flatter throw keeps more across-speed for that extra \
                 time to spend, so you want to be flatter than you would without the fart. \
                 The two directions never interfere, and this is what that actually buys \
                 you.",
            ),
        );
    }

    Lesson {
        slug: "adding-vectors".into(),
        title: "Two arrows add tip to tail".into(),
        hook: "A vector is an arrow -- a size and a direction. Add two by walking one, then \
               the other."
            .into(),
        idea: vec![
            // What it is.
            "A vector is an arrow: it carries a size AND a direction, which a plain number \
             cannot. Draw it from a starting point to an ending point. To add two vectors you \
             walk the first, then -- without turning the page -- walk the second starting from \
             where the first ended. The single arrow from your start to your finish is the \
             sum. That is 'tip to tail', and it is the whole operation."
                .into(),
            // Why tip-to-tail is the same as adding the parts.
            "In coordinates it is even simpler: add the across-parts, and separately add the \
             up-parts. (2, 1) + (1, 3) = (3, 4). The two directions never interfere, because \
             going three steps east and then four north gets you to the same place in either \
             order -- so a two-dimensional sum is really just two ordinary sums done side by \
             side. The tip-to-tail triangle and the coordinate arithmetic are the same fact \
             drawn two ways."
                .into(),
            // Where it came from.
            "Where it came from: from physics needing to combine things that have direction. \
             Through the 1800s Hamilton, Grassmann and finally Gibbs and Heaviside built the \
             vector notation we use now, precisely so that forces, velocities and \
             displacements could be added on paper the way they plainly combine in the world -- \
             two tugboats pulling at an angle produce one resultant pull, and nobody could \
             write that down cleanly before."
                .into(),
            // Why it is worth learning.
            "Why it is worth learning: direction is everywhere, and directed things do not add \
             like numbers. Two forces of 3 and 4 can total anything from 1 to 7 depending on \
             the angle between them -- only 7 if they point the same way, only 1 if they \
             oppose. The vector sum is the one tool that gets the answer right at every angle, \
             and 'what is the net force?' is the question all of mechanics turns on."
                .into(),
            // Where used, and the neighbours.
            "Where it turns up: the net force on anything (the boulder on the cliff edge is a \
             race between gravity pulling down and your push -- added as vectors); a \
             projectile's velocity split into its across and up parts; every position and move \
             in a game or a graphics engine; a plane's true course, which is its heading plus \
             the wind. Its close neighbours are already on this shelf: a complex number is a \
             point in the plane you add in exactly this way, and the dot product is the OTHER \
             thing you can do with two arrows -- not add them, but measure how much they point \
             together."
                .into(),
        ],
        takeaway: "A vector is an arrow with size and direction. Add two by laying the second's \
                   tail on the first's head -- or, in coordinates, add the across-parts and the \
                   up-parts separately. Directions do not add like plain numbers, and this is \
                   how they do."
            .into(),
        rounds,
    }
}

/// The dot product, as the amount of one arrow lying along another.
fn dot_product(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. The earlier fix
    // shuffled only a's x-component and drew the other three fresh, which was
    // not enough -- the rule-8 key the tests build STRIPS SIGNS, so two rounds
    // read as the same question whenever their four components agree in
    // MAGNITUDE, whatever the signs or the dot product. (It surfaced the day the
    // pool grew and the day-shuffle lined up a = (1, -2), b = (0, -2) against
    // a = (-1, -2), b = (0, -2): same magnitudes, same "broadly agree", one
    // repeated round.) So the pool is keyed on magnitudes and dealt distinct;
    // signs are added afterwards, which keeps the directions -- and the dot
    // product's sign, the whole point of the angle rounds -- varied. Both axes
    // of each vector cannot be zero, because ax and bx start at one. See
    // `Seed::spread`.
    let mags: Vec<(i64, i64, i64, i64)> = (1..=4)
        .flat_map(|axm| {
            (0..=4).flat_map(move |aym| {
                (1..=4).flat_map(move |bxm| (0..=4).map(move |bym| (axm, aym, bxm, bym)))
            })
        })
        .collect();
    let deal = s.order(mags.len());
    for i in 0..5 {
        let (axm, aym, bxm, bym) = mags[deal[i]];
        // A sign for each component, kept at +1 where the magnitude is zero so a
        // "-0" never reaches a label.
        let sign = |m: i64, s: &mut Seed| if m == 0 { 1 } else { s.pick(&[-1i64, 1]) };
        let ax = (axm * sign(axm, s)) as f64;
        let ay = (aym * sign(aym, s)) as f64;
        let bx = (bxm * sign(bxm, s)) as f64;
        let by = (bym * sign(bym, s)) as f64;
        let d = ax * bx + ay * by;
        let plane = Visual::Plane {
            span: 5.0,
            arrows: vec![
                Arrow { from: (0.0, 0.0), to: (ax, ay), label: format!("a = {}", vec2(ax, ay)), tone: Tone::Subject },
                Arrow { from: (0.0, 0.0), to: (bx, by), label: format!("b = {}", vec2(bx, by)), tone: Tone::Other },
            ],
            dots: vec![],
            fill: vec![],
        };
        if i == 2 || i == 4 {
            let word = if d > 0.0 {
                "less than 90° — they broadly agree"
            } else if d < 0.0 {
                "more than 90° — they broadly disagree"
            } else {
                "exactly 90° — they are perpendicular"
            };
            rounds.push(Round::worded(
                s,
                format!("a = {} and b = {}. What is the angle between them?", vec2(ax, ay), vec2(bx, by)),
                Some(plane),
                word,
                &match d.partial_cmp(&0.0).unwrap() {
                    std::cmp::Ordering::Greater => ["more than 90° — they broadly disagree", "exactly 90° — they are perpendicular"],
                    std::cmp::Ordering::Less => ["less than 90° — they broadly agree", "exactly 90° — they are perpendicular"],
                    std::cmp::Ordering::Equal => ["less than 90° — they broadly agree", "more than 90° — they broadly disagree"],
                },
                format!(
                    "a · b = ({ax})({bx}) + ({ay})({by}) = {}. You do not need the angle \
                     itself — the SIGN is the answer. Positive means the arrows lean the \
                     same way, negative means opposite, zero means perpendicular. That \
                     single sign test is how a renderer decides a face is pointing away \
                     from the camera and throws half the mesh away.",
                    d as i64
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("What is a · b, for a = {} and b = {}?", vec2(ax, ay), vec2(bx, by)),
                Some(plane),
                d as i64,
                &[d as i64 + 1, (ax * bx) as i64 - 1, (ax * by + ay * bx) as i64 + 2],
                format!(
                    "({ax})({bx}) + ({ay})({by}) = {}. Multiply matching components and \
                     add. What it MEANS: how much of a points along b, times how long b \
                     is. If b were a unit vector it would be the length of a's shadow on \
                     it.",
                    d as i64
                ),
            ));
        }
    }
    Lesson {
        slug: "dot-product".into(),
        title: "The dot product is a shadow".into(),
        hook: "One number that says how much two directions agree — and its sign is \
               usually the whole answer."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "a · b = aₓbₓ + a_y b_y. Multiply matching components, add them up, and you get \
             one number out of two arrows. The arithmetic takes a second; what the number \
             MEANS takes a minute and is the whole point. It is a measure of how much the two \
             directions agree."
                .into(),
            "More precisely it measures how much of a lies along b — a's shadow on b. Point b \
             straight up and a · b picks out a's height. Make b a unit arrow (length 1) and \
             a · b is exactly the length of the shadow a casts onto b's direction. That is \
             why a · b = |a| |b| cos θ: the cosine is the shadow, the two lengths are the \
             scale."
                .into(),
            // Where it came from, and the sibling the reader half-knows.
            "Where it came from: from physics wanting to say 'work = force times the distance \
             moved IN THE FORCE'S DIRECTION', which is a dot product and nothing else. In the \
             1880s Gibbs and Heaviside took the old quaternion product apart into two clean \
             halves — the dot product, which measures how much two arrows ALIGN (a cosine), \
             and its sibling the cross product, which measures how much they are PERPENDICULAR \
             (a sine, and the parallelogram area from the determinant lesson). Dot for \
             agreement, cross for turning: if you know one you are halfway to the other."
                .into(),
            // Why it is worth learning — the honest answer.
            "Why it is worth learning: it is the cheapest possible answer to 'do these two \
             directions agree?' — one multiply-add, no trigonometry — and most of the time you \
             do not even need the number, only its SIGN. Positive means the arrows lean the \
             same way, negative means opposite, zero means perpendicular. A single sign test, \
             computed without ever finding the angle, decides which side of a line a point \
             falls on. It is the atom of 'how similar', and once you see it you start seeing \
             it everywhere."
                .into(),
            // Where it is actually used — concretely.
            "And it is everywhere. A renderer lights a surface by dotting the light direction \
             with the surface normal (is the light in front?), and culls a triangle by \
             dotting with the view direction (is it facing away?) — half the mesh thrown out \
             by the sign of one dot product. A search engine or a recommender scores how well \
             two things match by the 'cosine similarity' of their feature vectors, which is a \
             dot product. And every single entry of a matrix product A B is the dot product of \
             a row with a column — so the matrix-composition lesson is really this one, done \
             many times at once."
                .into(),
        ],
        rounds,
        takeaway: "Multiply matching parts and add: positive means the directions agree, \
                   negative means they oppose, zero means perpendicular. It is a's shadow on \
                   b, it is the cheapest 'how aligned are these', and its sign alone settles \
                   most questions without ever finding the angle."
            .into(),
    }
}

/// Eigenvectors: the directions a matrix leaves alone.
fn eigenvectors(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from a shuffled pool, so two rounds cannot land on the same matrix
    // and ask the same thing about it. Independent draws did exactly that.
    let cases: Vec<(i64, i64)> = (2..=5).flat_map(|a| (1..=3).map(move |b| (a, b))).collect();
    let deal = s.order(cases.len());
    for i in 0..5 {
        // Symmetric [[a,b],[b,a]] has eigenvectors (1,1) and (1,-1) with
        // eigenvalues a+b and a-b. Whole numbers, perpendicular, and it is a
        // real example rather than a contrived one: every covariance matrix and
        // every inertia tensor is symmetric.
        let (a, b) = cases[deal[i]];
        let vplus = (1.0, 1.0);
        // The other eigenvector, (1, -1), is named in the text of one round
        // rather than drawn: four arrows on one set of squared paper is already
        // as much as the picture carries.
        let lam_plus = a + b;
        let lam_minus = a - b;
        let other = (2.0, 1.0);
        let other_img = (a as f64 * 2.0 + b as f64, b as f64 * 2.0 + a as f64);
        let plane = Visual::Plane {
            span: (lam_plus as f64 + 1.0).max(6.0),
            arrows: vec![
                Arrow { from: (0.0, 0.0), to: vplus, label: "(1, 1)".into(), tone: Tone::Subject },
                Arrow {
                    from: (0.0, 0.0),
                    to: (lam_plus as f64, lam_plus as f64),
                    label: format!("A(1,1) = ({lam_plus}, {lam_plus})"),
                    tone: Tone::Key,
                },
                Arrow { from: (0.0, 0.0), to: other, label: "(2, 1)".into(), tone: Tone::Other },
                Arrow {
                    from: (0.0, 0.0),
                    to: other_img,
                    label: format!("A(2,1) = {}", vec2(other_img.0, other_img.1)),
                    tone: Tone::Quiet,
                },
            ],
            dots: vec![],
            fill: vec![],
        };
        match i {
            0 | 3 => rounds.push(Round::worded(
                s,
                format!(
                    "A = [[{a}, {b}], [{b}, {a}]]. Which of these comes back out pointing \
                     the same way it went in?"
                ),
                Some(plane),
                "(1, 1)",
                &["(2, 1)", "(1, 0)", "(3, 1)"],
                format!(
                    "(1, 1). A(1,1) = ({}, {}) = {lam_plus} × (1,1) — same direction, \
                     {lam_plus} times longer. (2,1) comes out as {}, which points \
                     somewhere else entirely; look at the two pale arrows in the picture. \
                     A direction that survives is an eigenvector, and the factor it is \
                     stretched by is its eigenvalue.",
                    lam_plus,
                    lam_plus,
                    vec2(other_img.0, other_img.1)
                ),
            )),
            1 => rounds.push(Round::numeric(
                s,
                format!("A = [[{a}, {b}], [{b}, {a}]]. By how much does it stretch (1, 1)?"),
                Some(plane),
                lam_plus,
                &[lam_minus, lam_plus + 1, a],
                format!(
                    "{lam_plus}. Each row of A dotted with (1,1) gives {a} + {b} = \
                     {lam_plus}, so A(1,1) = {lam_plus}(1,1). λ = {lam_plus} is the \
                     eigenvalue, and |λ| is what decides the long run: repeat the matrix \
                     n times and this direction grows as {lam_plus}ⁿ."
                ),
            )),
            2 => rounds.push(Round::worded(
                s,
                format!(
                    "A = [[{a}, {b}], [{b}, {a}]] has (1,1) as one eigenvector. What is \
                     the other one?"
                ),
                Some(plane),
                "(1, −1)",
                &["(1, 2)", "(0, 1)", "(2, 2)"],
                format!(
                    "(1, −1), with eigenvalue {a} − {b} = {lam_minus}. Notice it is \
                     perpendicular to (1,1). That is not luck: a SYMMETRIC matrix always \
                     has real eigenvalues and perpendicular eigenvectors — the spectral \
                     theorem — and both of the symmetric matrices worth knowing (a \
                     covariance matrix, an inertia tensor) inherit it."
                ),
            )),
            _ => rounds.push(Round::worded(
                s,
                format!(
                    "Apply A = [[{a}, {b}], [{b}, {a}]] over and over to a random arrow. \
                     What happens to its direction?"
                ),
                Some(plane),
                "it swings round towards (1, 1) and stays",
                &[
                    "it spirals indefinitely",
                    "it keeps the direction it started with",
                    "it shrinks to nothing",
                ],
                format!(
                    "It lines up with (1,1). Write the arrow as a mix of the two \
                     eigenvectors: one part is multiplied by {lam_plus} each time and the \
                     other by {lam_minus}, so after n steps their ratio has changed by \
                     ({lam_plus}/{lam_minus})ⁿ and the bigger one swamps the other. That \
                     is power iteration, and it is the cheapest eigenvector algorithm \
                     there is: multiply, renormalise, repeat."
                ),
            )),
        }
    }
    Lesson {
        slug: "eigenvectors".into(),
        title: "The direction that does not turn".into(),
        hook: "A matrix moves every arrow somewhere else. A few come out pointing exactly \
               as they went in."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "A matrix is a way of moving every point on the plane. Most arrows come out \
             pointing somewhere new. A handful come out pointing EXACTLY as they went in, \
             merely longer or shorter — the matrix does not turn them at all, it just scales \
             them. Those special directions are the eigenvectors, and the scale factor each \
             one is stretched by is its eigenvalue: A v = λ v. That short equation is the \
             whole definition."
                .into(),
            "Those directions are the transformation's own natural axes. Describe anything in \
             terms of them and the matrix stops being a mixing-up and becomes something \
             trivial: 'stretch this way by λ₁, that way by λ₂'. The hard part of a matrix is \
             that it rotates and shears all at once; its eigenvectors are the frame in which \
             it does neither."
                .into(),
            // Where it came from, and the neighbour the reader already has.
            "Where it came from: from spinning things. Euler, working out how a rigid body \
             tumbles in the 1750s, found that every object has three special axes it can spin \
             about cleanly without wobbling — the principal axes — and those are exactly the \
             eigenvectors of its inertia tensor. The German 'eigen' means 'its own', and that \
             is the right word: these are the directions that belong to the matrix itself. \
             You find them through the neighbour you already met — set det(A − λI) = 0, the \
             determinant being zero exactly when A − λI crushes a direction to nothing, and \
             solve for λ. Eigenvalues are a determinant hunting for the λ that makes space \
             collapse."
                .into(),
            // Why it is worth learning — the honest answer.
            "Why it is worth learning: because it is the one tool that tames repetition. \
             Almost everything that changes over time changes by having the same linear step \
             applied again and again, and Aⁿv is a nightmare to compute directly — but on an \
             eigenvector it is just λⁿv. So λ decides the entire long run: under 1 and it \
             decays away, over 1 and it blows up, exactly 1 and it persists for ever. That is \
             the same |z| that decides whether a complex iteration spirals in or out and the \
             same λ that says whether a damped oscillator settles — not an analogy, literally \
             the same number. Learn eigenvectors and 'what happens in the end' becomes a \
             question you answer by looking at a handful of numbers instead of simulating."
                .into(),
            // Where it is actually used — concretely.
            "And where it actually turns up. The directions a cloud of data spreads along are \
             the eigenvectors of its covariance matrix — that is the whole of principal \
             component analysis, the standard way to squeeze many measurements down to a few. \
             Google's original PageRank is the dominant eigenvector of the web's link matrix. \
             The notes a guitar string or a bridge can ring at are the eigenvectors of its \
             stiffness — resonance is an eigenvalue, and the Tacoma Narrows bridge tore itself \
             apart on one. And whether an equilibrium is stable comes down to the sign of the \
             eigenvalues of the system near it."
                .into(),
            // The good case, kept because the rounds lean on it.
            "One case is especially kind: a SYMMETRIC matrix — one equal to its own mirror \
             across the diagonal — always has real eigenvalues and perpendicular eigenvectors \
             (the spectral theorem). It is not a rare case either: a covariance matrix and an \
             inertia tensor are both symmetric, so the two places eigenvectors matter most \
             hand you clean perpendicular axes for free. The rounds below use exactly this \
             shape."
                .into(),
        ],
        rounds,
        takeaway: "Av = λv: the direction survives, the length scales. λⁿ decides what is \
                   left in the end — which is why eigenvectors are how you read the long-run \
                   behaviour of anything that repeats, from PCA to PageRank to a ringing \
                   bridge, and you find them by solving det(A − λI) = 0."
            .into(),
    }
}

/// Bayes, done the way it should always be taught: in counts.
fn natural_frequencies(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let prevs = s.spread(1, 5, 5);
    for i in 0..5 {
        // Chosen so every count is a whole number: a base of 100,000, a
        // prevalence in per-thousand, and a false-positive rate in whole
        // percent.
        let per_1000 = prevs[i]; // prevalence, per thousand
        let fp_pct = s.between(1, 5); // false positives, percent
        let base = 100_000i64;
        let ill = base * per_1000 / 1000;
        let well = base - ill;
        let true_pos = ill; // a test that never misses, to keep the point clean
        let false_pos = well * fp_pct / 100;
        let all_pos = true_pos + false_pos;
        let pct = (100.0 * true_pos as f64 / all_pos as f64).round() as i64;
        let bars = vec![
            Bar { label: format!("really ill, positive: {true_pos}"), value: true_pos as f64, tone: Tone::Key },
            Bar { label: format!("perfectly well, positive: {false_pos}"), value: false_pos as f64, tone: Tone::Other },
        ];
        if i == 1 || i == 4 {
            rounds.push(Round::numeric(
                s,
                format!(
                    "{per_1000} in 1000 have the disease. The test never misses a real \
                     case, but calls {fp_pct}% of healthy people positive. Out of 100 \
                     positive results, how many are really ill? (nearest whole percent)"
                ),
                Some(Visual::Bars { bars }),
                pct,
                &[100 - fp_pct, 100, 100 - pct + 7],
                format!(
                    "{pct}%. Take 100,000 people: {ill} are ill and all test positive; \
                     {well} are well and {fp_pct}% of them — {false_pos} people — test \
                     positive anyway. So {all_pos} positives, of whom {true_pos} are \
                     genuinely ill. The test's accuracy is not the answer; the number of \
                     healthy people is, because there are so many more of them."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!(
                    "100,000 people. {per_1000} in 1000 are ill. The test flags every ill \
                     person, and {fp_pct}% of the healthy ones too. How many positive \
                     results are there altogether?"
                ),
                Some(Visual::Bars { bars }),
                all_pos,
                &[ill, false_pos, all_pos + ill],
                format!(
                    "{all_pos}. {true_pos} true positives plus {false_pos} false ones. \
                     Writing it as counts rather than probabilities is the entire trick — \
                     the same question posed as 'P(ill | positive)' with percentages is \
                     got wrong by most doctors, and right by most people when it is \
                     posed as people."
                ),
            ));
        }
    }
    Lesson {
        slug: "natural-frequencies".into(),
        title: "Why a positive test is usually wrong".into(),
        hook: "A 99% accurate test for a rare disease gets it wrong most of the time it \
               says yes."
            .into(),
        idea: vec![
            "Here is the question that defeats almost everybody, doctors included. A \
             disease affects 1 in 1000. A test never misses a real case, but wrongly \
             flags 1% of healthy people. Your test comes back positive. What are the \
             odds you are ill?"
                .into(),
            "The instinct says 99%. The answer is about 9%. Not because the test is bad — \
             because healthy people vastly outnumber ill ones, so even a small percentage \
             of a huge group beats all of a tiny one."
                .into(),
            "The fix is to stop using percentages and start counting people. Out of \
             100,000: 100 are ill and test positive. 99,900 are healthy, and 1% of them — \
             999 people — test positive too. That is 1,099 positives, of whom 100 are \
             genuinely ill. 100/1099 ≈ 9%."
                .into(),
            "Same arithmetic, same Bayes theorem, nothing simplified. The only change is \
             counting whole people instead of multiplying fractions — and that change \
             takes the error rate on this question from about 85% down to about 10%."
                .into(),
            "The theorem is old — Thomas Bayes wrote it and Richard Price published it after \
             his death in 1763 — but the discovery that it stops fooling people the moment you \
             pose it as counts of people rather than percentages is recent: Gerd Gigerenzer \
             showed it with doctors in the 1990s. The neighbour, then, is Bayes's rule itself; \
             'natural frequencies' is not a different theorem, only the humane way to say the \
             same one."
                .into(),
        ],
        rounds,
        takeaway: "Rare condition plus a huge healthy population means most positives are \
                   false. Count people, not percentages."
            .into(),
    }
}

/// The determinant as the factor an area is multiplied by.
///
/// **This is the rule-10 template.** On 2026-12-17 the owner answered a
/// determinant round correctly and still said, in his own words, that he "had
/// no idea where how and why of it and why it is necessary to learn at all and
/// its application." A correct lesson that leaves "why would anyone learn this"
/// unanswered has taught a trick, not an idea. So the `idea` here is written as
/// a proper short reading section and carries four things no grown-up lesson may
/// now skip -- what it is in plain language, where it came from, why it is worth
/// learning, and where it is actually used -- and it names the neighbour the
/// reader probably half-knows already (the cross product, which he reached for
/// unprompted and was right to). The rest of the grown-up pool is meant to copy
/// this shape.
fn determinant(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // The WHOLE matrix is dealt from one shuffle, not just `b`. Drawing `a`, `c`
    // and `d` afresh each round let two rounds come out as [[3, 1], [-2, 2]] and
    // [[3, -1], [2, 2]] -- different matrices, but the same determinant, the
    // same choices and (signs stripped) the same digits, which `well_formed`
    // rightly reads as the same question asked twice. See `Seed::spread` and
    // rule 8.
    //
    // Deduping the pool by each matrix's UNSIGNED signature is what makes the
    // guarantee hold: the digit-key the test builds ignores signs, so two
    // matrices that differ only in where a minus sits are the same question to
    // it, and only one of each such pair is allowed into the deal. `det == 0`
    // is left to the degenerate round below, so the scale-area rounds never
    // claim a shape was scaled to nothing.
    let pool: Vec<(i64, i64, i64, i64)> = {
        let mut seen = std::collections::BTreeSet::new();
        let mut v = Vec::new();
        for a in 1i64..=4 {
            for b in -2i64..=3 {
                for c in -2i64..=3 {
                    for d in 1i64..=4 {
                        if a * d - b * c != 0 && seen.insert((a.abs(), b.abs(), c.abs(), d.abs())) {
                            v.push((a, b, c, d));
                        }
                    }
                }
            }
        }
        v
    };
    let deal = s.order(pool.len());
    for i in 0..5 {
        let (a, b, c, d) = pool[deal[i]];
        let det = a * d - b * c;
        // The image of the unit square: the parallelogram on the two columns.
        let fill = vec![
            Dot { at: (0.0, 0.0), label: String::new(), tone: Tone::Quiet },
            Dot { at: (a as f64, c as f64), label: String::new(), tone: Tone::Quiet },
            Dot { at: ((a + b) as f64, (c + d) as f64), label: String::new(), tone: Tone::Quiet },
            Dot { at: (b as f64, d as f64), label: String::new(), tone: Tone::Quiet },
        ];
        let plane = Visual::Plane {
            span: 7.0,
            arrows: vec![
                Arrow { from: (0.0, 0.0), to: (a as f64, c as f64), label: format!("({a}, {c})"), tone: Tone::Subject },
                Arrow { from: (0.0, 0.0), to: (b as f64, d as f64), label: format!("({b}, {d})"), tone: Tone::Other },
            ],
            dots: vec![],
            fill,
        };
        if i == 3 {
            // The degenerate case, which is the one worth understanding.
            let k = s.between(2, 3);
            rounds.push(Round::numeric(
                s,
                format!(
                    "A = [[{a}, {}], [{c}, {}]] — the second column is {k} times the \
                     first. What is det A?",
                    a * k,
                    c * k
                ),
                Some(Visual::Plane {
                    span: 7.0,
                    arrows: vec![
                        Arrow { from: (0.0, 0.0), to: (a as f64, c as f64), label: format!("({a}, {c})"), tone: Tone::Subject },
                        Arrow { from: (0.0, 0.0), to: ((a * k) as f64, (c * k) as f64), label: "the same direction".into(), tone: Tone::Other },
                    ],
                    dots: vec![],
                    fill: vec![],
                }),
                0,
                &[a * k, k, a * c * k],
                format!(
                    "Zero. Both columns point the same way, so the parallelogram has been \
                     squashed onto a line and has no area at all. A zero determinant means \
                     the matrix collapses the plane — and a collapse cannot be undone, \
                     which is exactly why a matrix with det = 0 has no inverse. 'Singular' \
                     and 'flattens space' are the same statement."
                ),
            ));
        } else {
            rounds.push(Round::numeric(
                s,
                format!("A = [[{a}, {b}], [{c}, {d}]]. By what factor does it scale area?"),
                Some(plane),
                det.abs(),
                &[a * d, det.abs() + 1, (a * d + b * c).abs() + 2],
                format!(
                    "{}. det A = ({a})({d}) − ({b})({c}) = {det}, and the area factor is \
                     its size. The shaded parallelogram IS the unit square after A has \
                     acted on it — one square unit in, {} out.{}",
                    det.abs(),
                    det.abs(),
                    if det < 0 {
                        " The determinant is negative here, which means A also flipped the \
                         plane over — orientation reversed. In a renderer that flip is \
                         what makes a reflected scene need its backface culling inverted."
                    } else {
                        ""
                    }
                ),
            ));
        }
    }
    Lesson {
        slug: "determinant".into(),
        title: "The determinant is an area".into(),
        hook: "ad − bc looks like a formula to memorise. It is the size of a \
               parallelogram."
            .into(),
        idea: vec![
            // What it is, in plain language, before any notation.
            "Start with what it actually is, before the formula. A 2×2 matrix takes the \
             plane and stretches, rotates and shears it. Feed in the unit square — the little \
             square with corners (0,0), (1,0), (1,1), (0,1) — and it comes out as a \
             parallelogram built on the matrix's two columns. The determinant is the AREA of \
             that parallelogram. That is the whole idea; ad − bc is just how you compute it."
                .into(),
            "So det A is the factor every area is multiplied by. det = 3 means the matrix \
             triples every area; det = 1 means it may turn or shear a shape but never changes \
             its size, which is exactly what a rotation does. One square unit goes in, det A \
             square units come out — and the same number works for any shape, not just the \
             square, because any shape is made of tiny squares and every one of them is scaled \
             by the same factor."
                .into(),
            // Where it comes from.
            "Where it came from: not from geometry at all, but from trying to solve \
             simultaneous equations. Leibniz in the 1680s and Seki in Japan at almost the same \
             time noticed that the same combination ad − bc kept deciding whether a pair of \
             equations had a clean answer, and by 1750 Cramer had built his rule for solving \
             systems directly out of it. The area picture came later; the number was first \
             spotted as the thing that tells you whether a problem is solvable."
                .into(),
            // The neighbour the reader probably half-knows already.
            "If this feels like the cross product, that is not a coincidence — it is the same \
             thing. The cross product a × b of two 3D vectors has a length equal to the area of \
             the parallelogram they span, and for two vectors lying flat in the plane that \
             length is exactly ad − bc. The 2×2 determinant IS the scalar cross product, and \
             the 3×3 determinant is the volume of the box three vectors span (the 'scalar \
             triple product'). If you already trust that a × b measures an area, you already \
             trust the determinant."
                .into(),
            // Why it is worth learning — the honest answer.
            "Why it is worth learning, honestly: it is the one number that tells you whether a \
             transformation can be undone. det A = 0 means areas were scaled to nothing — the \
             plane was crushed onto a line, two different points were forced to land on the \
             same place, and no rule could ever pull them back apart. That is why 'det ≠ 0' is \
             the fine print under almost every useful result in linear algebra: a matrix has an \
             inverse exactly when det ≠ 0, a system of equations has one clean solution exactly \
             when det ≠ 0, and the eigenvalues are found by solving det(A − λI) = 0. Learn the \
             determinant and all of those stop being separate facts to memorise."
                .into(),
            // Where it is actually used — concretely, not 'in engineering'.
            "And where it actually turns up, concretely. Change variables inside an integral — \
             from x, y to polar coordinates, say — and the determinant of the Jacobian is the \
             factor that stretches each little patch of area, which is where the extra r in \
             ∫ r dr dθ comes from. Ask whether three points lie on one straight line, and the \
             answer is a determinant being zero (the triangle they make has no area). Ask a \
             graphics card whether a triangle faces towards you or away, and it checks the sign \
             of a determinant. Each of these is the same question — did area survive, and which \
             way up — wearing different clothes."
                .into(),
            // The sign, and the zero case, kept because they are the payoff of the rounds.
            "Two details the rounds will show you. A NEGATIVE determinant means the plane was \
             also flipped over — orientation reversed, a left hand turned into a right hand — \
             so the sign is not a nuisance, it is information about whether space was mirrored. \
             And det = 0, the flattened case, is worth dwelling on: it is the boundary between \
             the matrices that can be undone and the ones that have thrown information away for \
             good. 'Singular', 'has no inverse' and 'flattens space' are three names for one \
             situation."
                .into(),
        ],
        rounds,
        takeaway: "det A is the area factor: 3 triples every area, 1 keeps it, negative flips \
                   the plane over, zero crushes it flat. Zero is the important one — it is \
                   exactly when the matrix cannot be undone, which is why 'det ≠ 0' is the \
                   condition behind inverses, unique solutions and eigenvalues."
            .into(),
    }
}

/// Logarithms, met as the number of doublings.
fn doublings(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Five rates, five rounds, one shuffle: every round gets a different one.
    // Picking per round repeated a rate and with it the whole question.
    let rates = [2i64, 5, 7, 10, 14];
    let deal = s.order(rates.len());
    for i in 0..5 {
        let rate = rates[deal[i]]; // percent per period
        let years = 70 / rate;
        let pts: Vec<(f64, f64)> = (0..=60)
            .map(|k| {
                let t = k as f64 * (years as f64 * 4.0) / 60.0;
                (t, (1.0 + rate as f64 / 100.0).powf(t))
            })
            .collect();
        let graph = Visual::Graph {
            pts,
            segs: vec![],
            dots: (1..=3)
                .map(|m| Dot {
                    at: ((m * years) as f64, (1 << m) as f64),
                    label: format!("×{}", 1 << m),
                    tone: Tone::Key,
                })
                .collect(),
            xlabel: "periods".into(),
            ylabel: "× the start".into(),
        };
        match i {
            1 => rounds.push(Round::numeric(
                s,
                format!("Something grows {rate}% a year. Roughly how many years to double?"),
                Some(graph),
                years,
                &[rate, years + 5, 100 / rate],
                format!(
                    "About {years}. The rule of 70: divide 70 by the percentage rate. It \
                     works because doubling needs ln 2 ≈ 0.693 of continuous growth, and \
                     at {rate}% a year that takes 0.693/0.{rate:02} ≈ {years} years. The \
                     70 is ln 2 × 100, rounded to something you can divide in your head."
                ),
            )),
            3 => rounds.push(Round::numeric(
                s,
                format!(
                    "At {rate}% a year, how many times bigger is it after {} years?",
                    years * 3
                ),
                Some(graph),
                8,
                &[3, 6, 2 * 3],
                format!(
                    "Eight times. {} years is three doubling periods, and three doublings \
                     is 2 × 2 × 2 = 8 — not 3 × 2 = 6. Growth compounds: each doubling \
                     acts on what the last one left, which is why the answer to 'how many \
                     times bigger' is always a power and never a product.",
                    years * 3
                ),
            )),
            4 => rounds.push(Round::worded(
                s,
                "What does log₂(1000) ≈ 10 actually say?".to_string(),
                Some(graph),
                "doubling ten times gets you to about a thousand",
                &[
                    "a thousand doublings gets you to ten",
                    "ten is a thousandth of the way there",
                    "a thousand divided by two, ten times",
                ],
                "A logarithm answers 'how many doublings?'. 2¹⁰ = 1024, so log₂(1000) ≈ \
                 10. This is the most useful number in computing: ten doublings is a \
                 thousand, twenty is a million, thirty is a billion. It is also why \
                 binary search over a billion items takes thirty steps."
                    .to_string(),
            )),
            _ => rounds.push(Round::numeric(
                s,
                format!(
                    "Something doubles every {years} periods. After how many periods is \
                     it 16 times bigger?"
                ),
                Some(graph),
                years * 4,
                &[years * 16, years * 8, years * 2],
                format!(
                    "{}. 16 is 2⁴, so that is four doublings at {years} periods each. \
                     Turning 'how many times bigger' into 'how many doublings' is exactly \
                     what a logarithm does, and it turns multiplying into adding — which \
                     is why slide rules worked and why log-scale graphs make exponential \
                     growth into a straight line.",
                    years * 4
                ),
            )),
        }
    }
    Lesson {
        slug: "doublings".into(),
        title: "Count the doublings".into(),
        hook: "A logarithm is not an operation. It is the answer to 'how many doublings?'".into(),
        idea: vec![
            "Anything growing by a fixed percentage doubles in a fixed time, no matter \
             where you start measuring from. 7% a year doubles in about ten years, from \
             £100 or from £100,000."
                .into(),
            "The rule of 70: divide 70 by the percentage and you have the doubling time. \
             7% → 10 years. 2% → 35 years. 10% → 7 years. The 70 is 100 × ln 2, which is \
             69.3, rounded to something divisible."
                .into(),
            "Then count doublings instead of multiplying. Three doublings is ×8, not ×6. \
             Ten doublings is about ×1000. Twenty is a million. Thirty is a billion. Those \
             four facts cover most of the quantitative reasoning anybody ever needs to do \
             quickly."
                .into(),
            "A logarithm just reads that backwards: 'how many doublings got me here?'. \
             log₂(1000) ≈ 10. And because doublings ADD while sizes MULTIPLY, a log turns \
             multiplication into addition — the trick behind slide rules, decibels, pH, \
             and every graph where exponential growth comes out as a straight line."
                .into(),
            "That reversal is the whole reason the thing was invented. In 1614 John Napier \
             published logarithms for no other purpose than to turn the endless \
             multiplication that was drowning astronomers and navigators into addition they \
             could do by hand — three centuries before a computer, this was the computer. \
             And the neighbour a logarithm undoes is the one you already know: raising to a \
             power. 2⁴ = 16 doubles four times; log₂(16) = 4 asks how many doublings — so a \
             log is exponentiation read backwards, which is why the two never travel apart."
                .into(),
        ],
        rounds,
        takeaway: "70 over the rate gives the doubling time. Then count doublings — ten of \
                   them is a thousandfold."
            .into(),
    }
}

/// Powers: repeated multiplication, and why it outruns every other way of
/// growing. The neighbour `doublings` is the special case base-two; this is the
/// general engine, and the inverse `doublings` already named is the logarithm.
fn powers(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct exact powers, dealt once so no two rounds share an answer. Each
    // is small enough to read off a graph yet already far past its base × exponent.
    let cases: [(i64, i64); 4] = [(2, 5), (3, 3), (2, 8), (5, 3)];
    let deal = s.order(cases.len());
    // The curve b^x up to the exponent asked, with the answer sitting as a dot
    // high above the line it climbed -- the picture of "outruns everything".
    let curve = |b: i64, e: i64| -> Visual {
        let pts: Vec<(f64, f64)> =
            (0..=60).map(|k| { let x = k as f64 * e as f64 / 60.0; (x, (b as f64).powf(x)) }).collect();
        Visual::Graph {
            pts,
            segs: vec![],
            dots: vec![Dot {
                at: (e as f64, (b as f64).powi(e as i32) as f64),
                label: format!("{b}^{e} = {}", b.pow(e as u32)),
                tone: Tone::Key,
            }],
            xlabel: "times multiplied".into(),
            ylabel: "size".into(),
        }
    };

    for i in 0..4 {
        let (b, e) = cases[deal[i]];
        let val = b.pow(e as u32);
        let prompt = if i == 0 {
            // The trap, named: a power is not the base times the exponent.
            format!("{b}^{e} is {b} multiplied by itself {e} times -- NOT {b} \u{00d7} {e}. What is it?")
        } else {
            format!("What is {b}^{e}?")
        };
        rounds.push(Round::numeric(
            s,
            prompt,
            Some(curve(b, e)),
            val,
            // The error that defines the topic -- base times exponent -- then one
            // fewer multiplication, then just past the answer.
            &[b * e, b.pow((e - 1) as u32), val + 1],
            format!(
                "{val}. The little {e} counts the MULTIPLICATIONS, not a second number to \
                 multiply by: {b}^{e} is {b} \u{00d7} {b} \u{00d7} {b}... {e} times over, which is \
                 {val}, while {b} \u{00d7} {e} is only {}. Each extra step multiplies the whole \
                 running total again, so the answer does not climb by a fixed amount -- it climbs \
                 by a fixed FACTOR, and that is the difference between walking and taking off.",
                b * e
            ),
        ));
    }

    // The payoff round: exponential beats polynomial, eventually and for ever.
    rounds.push(Round::worded(
        s,
        "Let n grow without stopping. Which ends up vastly larger, n\u{00b2} or 2\u{207f}?".to_string(),
        Some(curve(2, 6)),
        "2\u{207f} -- doubling",
        &["n\u{00b2} -- squaring", "they keep pace for ever"],
        "2\u{207f}, and it is not close. Squaring makes n rows of n; doubling multiplies the whole \
         total again at every step. They happen to tie at n = 4 (16 either way) and from there 2\u{207f} \
         pulls away without limit -- at n = 20 squaring gives 400 and doubling gives over a million. \
         ANY power of n is overtaken by ANY exponential in the end, which is exactly why an \
         algorithm that takes 2\u{207f} steps is hopeless at a size where one taking n\u{00b2} is merely slow."
            .to_string(),
    ));

    Lesson {
        slug: "powers".into(),
        title: "Repeated multiplying, and why it runs away".into(),
        hook: "A power is multiplication's own multiplication -- and it outruns everything.".into(),
        idea: vec![
            "A power b^n is just b multiplied by itself n times: 2^5 is 2\u{00d7}2\u{00d7}2\u{00d7}2\u{00d7}2 = \
             32. The small raised number, the exponent, is not something you multiply BY -- it \
             COUNTS the multiplications. That one distinction is the whole topic, and the \
             commonest mistake is reading 2^5 as 2\u{00d7}5 = 10, which is off by a factor of three \
             already and grows wronger every step."
                .into(),
            "The idea is far older than the notation. Doubling grains on the squares of a \
             chessboard -- a power of two per square -- was a puzzle a thousand years ago, and the \
             answer, more wheat than the world grows, was the point. The compact way we write it, \
             the raised exponent, is Descartes', from 1637; before that people wrote the word or \
             the letters out in full, which is part of why the subject looked harder than it is."
                .into(),
            "It is worth learning because repeated multiplying runs away from repeated adding so \
             fast that it governs almost everything that compounds. Addition grows by a fixed \
             AMOUNT each step; a power grows by a fixed FACTOR, and a fixed factor means the \
             increase itself keeps increasing. That is why a power eventually overtakes any \
             multiple, any square, any polynomial at all -- slowly at first, then all at once, \
             the shape every runaway process on earth shares."
                .into(),
            "So it turns up wherever something feeds on its own size: money at compound interest, \
             a population, a rumour, the transistors on a chip doubling every couple of years. It \
             runs backwards too -- radioactivity and a cooling cup of coffee are powers with a \
             factor below one, halving instead of doubling. And it sets the ceiling in computing, \
             where an algorithm costing 2^n steps is beaten by the problem long before one costing \
             n^2 breaks a sweat. The neighbour you already know is the staircase it sits on: adding \
             repeatedly is multiplying, multiplying repeatedly is raising to a power -- each floor \
             is the one below done over and over. And read the other way, 'how many multiplications \
             got me here?' is the logarithm, which is why a power and a log never travel apart."
                .into(),
        ],
        rounds,
        takeaway: "A power counts multiplications, not a thing to multiply by -- and because it \
                   grows by a factor rather than an amount, it outruns every polynomial in the end."
            .into(),
    }
}

/// The straight line y = mx + c: a rule drawn as a picture, and the picture
/// read back as a rule.
///
/// This is the hinge between arithmetic and calculus, which is why it sits
/// where it does on the ladder (above `coordinates` and `a-letter-for-a-number`
/// and below `slope`). The whole of it is two numbers: m, how much y climbs for
/// each step in x, and c, where the line sits when x is zero. Every round reads
/// one of those off the picture or runs the rule forwards to a value, and the
/// last two rounds carry the point that makes it worth a grown-up's time: a
/// line is the one shape with a CONSTANT rate of change, and every smooth curve
/// becomes one if you look closely enough -- which is the derivative waiting a
/// few rungs up.
fn the_straight_line(s: &mut Seed) -> Lesson {
    // Distinct lines dealt once, integer slope and intercept, so every reading
    // and every evaluation comes out whole. See `Seed::order`.
    let lines: [(i64, i64); 4] = [(2, 1), (3, 2), (2, 3), (3, 1)];
    let deal = s.order(lines.len());
    let xmax = 6.0;
    // The line y = m x + c, sampled across the window, with the crossing point
    // always dotted. `triangle` adds a one-across rise-of-m step; `mark` adds a
    // question dot at a chosen x. The crossing dot never shows its value, so a
    // round that ASKS for the crossing has not already answered itself.
    let fig = |m: i64, c: i64, triangle: bool, mark: Option<i64>, cross_key: bool| -> Visual {
        let y = |x: f64| m as f64 * x + c as f64;
        let pts: Vec<(f64, f64)> =
            (0..=60).map(|k| { let x = k as f64 * xmax / 60.0; (x, y(x)) }).collect();
        let mut segs = Vec::new();
        if triangle {
            segs.push(Seg {
                from: (1.0, y(1.0)),
                to: (2.0, y(1.0)),
                label: "1 across".into(),
                tone: Tone::Quiet,
            });
            segs.push(Seg {
                from: (2.0, y(1.0)),
                to: (2.0, y(2.0)),
                label: "? up".into(),
                tone: Tone::Key,
            });
        }
        let mut dots = vec![Dot {
            at: (0.0, c as f64),
            label: if cross_key { "?".into() } else { "crosses here".into() },
            tone: if cross_key { Tone::Key } else { Tone::Other },
        }];
        if let Some(x0) = mark {
            dots.push(Dot {
                at: (x0 as f64, y(x0 as f64)),
                label: format!("x = {x0}"),
                tone: Tone::Key,
            });
        }
        Visual::Graph { pts, segs, dots, xlabel: "x".into(), ylabel: "y".into() }
    };

    let (ma, ca) = lines[deal[0]];
    let (mb, cb) = lines[deal[1]];
    let (mc, cc) = lines[deal[2]];
    let x0 = 4i64;
    let mut rounds = Vec::new();

    // Read the slope off the picture.
    rounds.push(Round::numeric(
        s,
        "Take one step to the right along this line. How far does it climb?",
        Some(fig(ma, ca, true, None, false)),
        ma,
        // The crossing value (read the wrong feature) and one too steep.
        &[ca, ma + 1],
        format!(
            "{ma}. The slope m is exactly this: the climb for one step right, the same the whole \
             way along because the line is straight. Here each step right lifts the line by {ma}, \
             so m = {ma}. It is a RATE -- {ma} of y for every 1 of x -- which is why the slope and \
             'per' always mean the same thing: miles per hour, pounds per kilo, y per x."
        ),
    ));

    // Read the intercept off the picture.
    rounds.push(Round::numeric(
        s,
        "Where does the line cross the up-axis, where x = 0?",
        Some(fig(mb, cb, false, None, true)),
        cb,
        // The slope (the other number) and one off.
        &[mb, cb + 1],
        format!(
            "{cb}. The intercept c is where the line is when x is nothing yet -- its starting \
             height, the value of y before a single step is taken. Reading y = mx + c at x = 0 \
             kills the mx term and leaves c, so the line crosses at {cb}. m tilts the line; c \
             slides the whole thing up or down without changing its steepness at all."
        ),
    ));

    // Run the rule forward to a value.
    let val = mc * x0 + cc;
    rounds.push(Round::numeric(
        s,
        format!("This line is the rule y = {mc}x + {cc}. What is y when x = {x0}?"),
        Some(fig(mc, cc, false, Some(x0), false)),
        val,
        // Forgot the +c, and used x = 1.
        &[mc * x0, mc + cc],
        format!(
            "{val}. Reading the picture back as a rule: start at the intercept {cc}, then add the \
             slope {mc} once for each step right. By x = {x0} that is {mc} added {x0} times -- \
             {mc}\u{00d7}{x0} = {} -- on top of the {cc}, giving {val}. The dot on the line sits at \
             exactly that height, which is what it means for the graph and the equation to be the \
             same thing.",
            mc * x0
        ),
    ));

    // What a slope of zero means -- the constant line.
    rounds.push(Round::worded(
        s,
        "A line has slope m = 0. What does that say about y?",
        Some(fig(0, 3, false, None, false)),
        "y never changes -- it stays flat",
        &["y falls steadily", "y is always zero", "the line is vertical"],
        "A slope of zero is no climb per step, so y holds the same value forever -- a flat, \
         horizontal line at height c. It is not the same as y being zero (that is only the one line \
         sitting on the axis), and it is the opposite of vertical, which is a slope so steep it has \
         no number at all. Zero slope is the picture of a quantity that does not depend on x.",
    ));

    // The payoff: a line is the local shape of everything smooth.
    let curve: Vec<(f64, f64)> =
        (0..=60).map(|k| { let x = k as f64 * xmax / 60.0; (x, 0.25 * (x - 3.0) * (x - 3.0) + 1.0) }).collect();
    rounds.push(Round::worded(
        s,
        "Zoom in on any smooth curve until a tiny piece fills the view. What do you see?",
        Some(Visual::Graph {
            pts: curve,
            // A short straight piece laid along the curve near x = 4.
            segs: vec![Seg {
                from: (3.5, 0.25 * 0.25 + 1.0),
                to: (4.5, 0.25 * 2.25 + 1.0),
                label: "looks straight".into(),
                tone: Tone::Key,
            }],
            dots: vec![],
            xlabel: "x".into(),
            ylabel: "y".into(),
        }),
        "a straight line",
        &["a sharper curve", "a single point", "a vertical drop"],
        "Zoomed in far enough, every smooth curve is indistinguishable from a straight line -- its \
         bends only show at a distance. That local line is the tangent, and its slope is the \
         derivative: the curve's rate of change AT that point, borrowed from the one shape whose \
         rate never changes. This is why the straight line is the whole foundation of calculus -- \
         the hard thing is understood by pretending, locally, that it is the easy thing.",
    ));

    Lesson {
        slug: "the-straight-line".into(),
        title: "The straight line, both ways".into(),
        hook: "Two numbers draw it: how fast it climbs, and where it starts. Read either off the picture.".into(),
        idea: vec![
            "A straight line is the graph of the simplest possible relationship between two \
             quantities: y = mx + c. It says start at c, and for every single step you take to the \
             right, climb by a fixed amount m. Because that amount never changes, the picture comes \
             out perfectly straight -- a line is precisely a rule with a CONSTANT rate of change, \
             and that is the only kind of rule a line can draw. The two numbers are everything: m \
             is the slope, how steep, and c is the intercept, the height it crosses at when x is \
             zero."
                .into(),
            "The idea came from fusing two subjects that had been separate for two thousand years. \
             Descartes and Fermat, around 1637, laid a grid over the plane so that every point got \
             a pair of numbers and every curve got an equation -- geometry became algebra and back. \
             The line, the simplest shape Euclid drew with a straightedge, turned out to be the \
             simplest equation too, y = mx + c, and the fact that the simplest picture and the \
             simplest rule are the same object is not a coincidence; it is the whole power of \
             coordinates."
                .into(),
            "It is worth learning because a constant rate of change is the first thing anyone \
             should check for, and because the straight line is the measuring stick for everything \
             that is not straight. Half the quantities in ordinary life are linear -- a fixed charge \
             plus a rate -- and reading m and c straight off a graph tells you the rate and the \
             starting point without any algebra. The deeper reason is that the line is the LOCAL \
             shape of every smooth curve: zoom in and the bends vanish, leaving a line whose slope \
             is the derivative. Understand the straight line and you have the key to the curved one."
                .into(),
            "So it is everywhere a thing changes at a steady rate: a taxi fare of a flat fee plus so \
             much a mile, converting Celsius to Fahrenheit (F = 1.8C + 32, a line), distance under \
             constant speed, a line of best fit through scattered data, supply and demand near a \
             price. The neighbour you already half-know is proportion: y = mx with no c is direct \
             proportion -- double x, double y -- and the full straight line is just proportion given \
             a head start of c. And the one it points forward to is the derivative, which is nothing \
             but the slope of a line, measured on a curve."
                .into(),
        ],
        rounds,
        takeaway: "A straight line is y = mx + c: a constant rate m from a starting height c. Read \
                   them off the picture or run them forward -- and every smooth curve is one up close."
            .into(),
    }
}

/// Big numbers: when the columns run out of names, count the columns.
///
/// This is `place_value` continued past where the names stop, using `powers`:
/// a number is written as a lead between one and ten times 10 to some power,
/// and that power is simply how many columns along the lead has been shifted.
/// The lesson's one idea is that a number's SIZE lives in its exponent, not its
/// digits -- so you compare magnitudes by comparing exponents and multiply by
/// adding them.
///
/// The figure is a staircase of the powers of ten, drawn with each bar's HEIGHT
/// equal to the exponent rather than the value -- because 10^6 drawn to true
/// scale beside 10^0 is a tower next to an invisible speck. Height-as-exponent
/// is the logarithm, and the logarithm is exactly the thing the lesson is
/// teaching you to read: the size of a number is how tall its column-count is.
fn big_numbers(s: &mut Seed) -> Lesson {
    // Three distinct exponents dealt once, for the naming rounds. 2..=9 keeps
    // them readable and keeps the staircase a sensible height. See `Seed::spread`.
    let es = s.spread(2, 9, 3);
    let hi = (*es.iter().max().unwrap()).max(8);
    // The staircase of powers of ten up to `hi`, with some rungs lit. Height is
    // the exponent (the log), so each step up is a tenfold jump in the real
    // value -- the picture of "size is the column-count".
    let ladder = |keys: &[i64]| -> Visual {
        Visual::Bars {
            bars: (0..=hi)
                .map(|k| Bar {
                    label: format!("10^{k}"),
                    // +1 so 10^0 is a visible rung rather than a flat line.
                    value: (k + 1) as f64,
                    tone: if keys.contains(&k) { Tone::Key } else { Tone::Quiet },
                })
                .collect(),
        }
    };
    let mut rounds = Vec::new();

    // Count the zeros behind a power of ten.
    let e0 = es[0];
    rounds.push(Round::numeric(
        s,
        format!("Write 10^{e0} out in full. How many zeros follow the 1?"),
        Some(ladder(&[e0])),
        e0,
        // One too many, and the exponent read as the whole value.
        &[e0 + 1, e0 * 10],
        format!(
            "{e0}. A power of ten is a 1 with that many zeros, because each step up the staircase \
             multiplies by ten and tacks on one more zero: 10^{e0} is 1 followed by {e0} zeros. The \
             exponent and the zero-count are the same number, and both are just how many columns \
             past the units the 1 has climbed."
        ),
    ));

    // Read an exponent off a written-out number.
    let e1 = es[1];
    rounds.push(Round::numeric(
        s,
        format!("A 7 followed by {e1} zeros is 7 \u{00d7} 10^(what)?"),
        Some(ladder(&[e1])),
        e1,
        &[e1 + 1, e1 - 1],
        format!(
            "{e1}. Scientific notation splits a number into a lead between 1 and 10 and a power of \
             ten: the 7 is the lead, and the {e1} zeros mean it has been shifted {e1} columns up, so \
             it is 7 \u{00d7} 10^{e1}. The power carries the SIZE and the lead carries the precision \
             -- which is the whole point of writing it this way."
        ),
    ));

    // Multiply by adding exponents.
    rounds.push(Round::numeric(
        s,
        "A thousand times a hundred thousand: 10^3 \u{00d7} 10^5 = 10^(what)?",
        Some(ladder(&[3, 5, 8])),
        8,
        // Multiplied the exponents, and the thousand alone.
        &[15, 3],
        "8. Multiplying powers of ten just ADDS the exponents: 10^3 \u{00d7} 10^5 = 10^(3+5) = 10^8, \
         because three columns up then five more columns up is eight columns up. This is why \
         scientific notation makes arithmetic on huge numbers easy -- the hard multiplication \
         becomes an easy addition of the column-counts, which is exactly what a logarithm does.",
    ));

    // Orders of magnitude apart.
    rounds.push(Round::worded(
        s,
        "How many times bigger is 10^8 than 10^5?",
        Some(ladder(&[5, 8])),
        "10^3 -- a thousand",
        &["10^13", "3 times", "10^40"],
        "10^3, a thousand. Dividing powers of ten SUBTRACTS the exponents: 10^8 \u{00f7} 10^5 = \
         10^(8\u{2212}5) = 10^3. The gap between two numbers' exponents is how many orders of \
         magnitude apart they are -- three here -- and each order is one rung of the staircase, one \
         factor of ten. It is not merely 3 times, nor 13 columns; it is the difference of the \
         exponents.",
    ));

    // What the exponent is really counting.
    rounds.push(Round::worded(
        s,
        "In 6 \u{00d7} 10^23, what does the 23 tell you?",
        Some(ladder(&[0])),
        "how many columns the 6 is shifted up",
        &["how many sixes to add", "the number of digits that are 6", "23 added to 6"],
        "The exponent counts the COLUMNS -- it says the 6 has been shifted 23 places up from the \
         units, making a number with 24 digits. It is not 23 sixes added, nor 6 + 23; it is the \
         size, written as a column-count instead of a wall of zeros. That is the whole trick: when \
         the names run out past thousand, million, billion, you stop naming columns and start \
         counting them.",
    ));

    Lesson {
        slug: "big-numbers".into(),
        title: "When the columns run out, count the columns".into(),
        hook: "A billion has no more digits worth reading -- what matters is how many columns, and that is the exponent.".into(),
        idea: vec![
            "Past a few thousand, the digits of a number stop telling you much and its SIZE is \
             carried almost entirely by how many columns it has. Scientific notation makes that \
             explicit: write the number as a lead between 1 and 10 times a power of ten, like \
             6 \u{00d7} 10^23, and the exponent is simply how many columns the lead has been shifted \
             up from the units. It is place value carried on past the point where thousand, million \
             and billion run out of names -- when you cannot name the column, you count it instead."
                .into(),
            "The need is ancient. Archimedes, in the Sand-Reckoner, set out to prove that the \
             number of grains of sand needed to fill the universe was not infinite, and had to \
             invent a way of naming numbers far beyond anything Greek had words for. Astronomers \
             measuring the distance to the stars and, later, physicists measuring the size of an \
             atom hit the same wall from both ends -- numbers too large and too small to write with \
             zeros -- and the compact a \u{00d7} 10^n grew up with the science that needed it."
                .into(),
            "It is worth learning because it moves a number's size out of its digits and into a \
             single exponent you can reason with. Two numbers are compared by their exponents \
             first; a thousand and a billion differ by 10^3 against 10^9, six orders of magnitude, \
             and that gap is the whole story long before any digit matters. Better still, \
             multiplying becomes adding: 10^3 \u{00d7} 10^5 = 10^8, because column-counts simply \
             sum. That one fact is why a slide rule worked and why the logarithm, which is this \
             exponent read on its own, is the tool for everything that spans many scales."
                .into(),
            "So it is the native language of every quantity that ranges over many scales: the \
             physical constants (the speed of light near 3 \u{00d7} 10^8 metres a second, Avogadro's \
             6 \u{00d7} 10^23), the kilo-, mega-, giga- and tera- of computing, each a thousandfold \
             step of 10^3, and the log scales for earthquakes, sound and acidity where one step is \
             one order of magnitude. The neighbour you already know is `powers` -- this is just the \
             powers of ten put to work -- and behind it `place_value`, since every column you have \
             ever written is itself the next power of ten."
                .into(),
        ],
        rounds,
        takeaway: "A big number's size lives in its exponent, not its digits: 10^n is n columns up. \
                   Compare numbers by their exponents, and multiply them by adding exponents."
            .into(),
    }
}

/// Counting in base two: the same place-value trick with two symbols instead
/// of ten.
///
/// This leans on `place_value` (columns, each worth a fixed factor more than
/// the one to its right) and `bits` (a single yes/no). Base two is just place
/// value with the factor set to two and only the symbols 0 and 1 allowed, so
/// every column is a power of two -- 1, 2, 4, 8, 16 -- and a number is the sum
/// of the columns that are switched on. The point the lesson carries is that
/// there is nothing special about ten: a number SYSTEM is only an agreement
/// about how many symbols and what a column is worth, and changing the
/// agreement changes none of the arithmetic.
fn counting_in_base_two(s: &mut Seed) -> Lesson {
    // Two distinct 4-bit values, away from 0 and 15 so several columns are in
    // play. See `Seed::spread`.
    let vs = s.spread(5, 14, 2);
    let bin = |v: i64, nbits: u32| -> String {
        (0..nbits).rev().map(|k| if (v >> k) & 1 == 1 { '1' } else { '0' }).collect()
    };
    // The place columns, high to low, lit where the bit is on. Values are the
    // place worths themselves (8, 4, 2, 1) -- small enough to draw to scale, so
    // the doubling from right to left is visible in the bar heights.
    let cols = |v: i64, nbits: u32| -> Visual {
        Visual::Bars {
            bars: (0..nbits)
                .rev()
                .map(|k| {
                    let place = 1i64 << k;
                    let on = (v >> k) & 1 == 1;
                    Bar {
                        label: place.to_string(),
                        value: place as f64,
                        tone: if on { Tone::Key } else { Tone::Quiet },
                    }
                })
                .collect(),
        }
    };
    let mut rounds = Vec::new();

    // Binary -> decimal: add the lit columns.
    let v1 = vs[0];
    let b1 = bin(v1, 4);
    rounds.push(Round::numeric(
        s,
        format!("In base two, what number is {b1}?"),
        Some(cols(v1, 4)),
        v1,
        // Read as base ten, and one off.
        &[b1.parse::<i64>().unwrap_or(v1 + 7), v1 + 1],
        format!(
            "{v1}. The columns in base two are worth 8, 4, 2, 1 \u{2014} each twice the one to its \
             right \u{2014} and you add up the ones that are switched on: {b1} lights {}, which sum \
             to {v1}. It is place value exactly as in base ten, only the column factor is two, so a \
             1 means 'this power of two is present' and a 0 means it is not.",
            {
                let lit: Vec<String> =
                    (0..4).rev().filter(|k| (v1 >> k) & 1 == 1).map(|k| (1i64 << k).to_string()).collect();
                lit.join(" + ")
            }
        ),
    ));

    // Decimal -> binary: which columns do you need?
    let v2 = vs[1];
    let b2 = bin(v2, 4);
    rounds.push(Round::worded(
        s,
        format!("Write {v2} in base two, using the 8-4-2-1 columns."),
        Some(cols(v2, 4)),
        b2.clone(),
        &[bin(v2, 5).as_str(), bin(if v2 >= 8 { v2 - 1 } else { v2 + 1 }, 4).as_str()],
        format!(
            "{b2}. Take the biggest column that fits and keep going down: {}. Switch those columns \
             on and the rest off and you have {b2}. Every whole number lands on exactly one pattern \
             of on-and-off columns, which is the same uniqueness that base ten has \u{2014} one \
             number, one way to write it.",
            {
                let mut parts = Vec::new();
                let mut rem = v2;
                for k in (0..4).rev() {
                    let place = 1i64 << k;
                    if (v2 >> k) & 1 == 1 {
                        parts.push(format!("{place} fits into {rem}"));
                        rem -= place;
                    }
                }
                parts.join(", then ")
            }
        ),
    ));

    // The rollover: counting up, what follows 111?
    rounds.push(Round::worded(
        s,
        "Counting up in base two, what comes right after 111?",
        Some(cols(0b111, 4)),
        "1000",
        &["112", "121", "1111"],
        "1000. With only two symbols a column fills up at one, so adding one to 111 carries again \
         and again: the three columns roll over and a new 8-column opens, giving 1000 (which is \
         eight). There is no digit '2' to reach for, exactly as base ten has no single digit for \
         ten and rolls 9 over into 10.",
    ));

    // Each column is a doubling.
    rounds.push(Round::worded(
        s,
        "In base two, each column is worth how much, compared to the one on its right?",
        Some(cols(0b1010, 4)),
        "twice as much",
        &["ten times as much", "one more", "the same"],
        "Twice. The column factor in base two is 2, so the places go 1, 2, 4, 8, 16, each double \
         the last, just as base ten's places go 1, 10, 100, each ten times the last. That single \
         choice of factor is the whole difference between the two systems; everything else about \
         how the columns work is identical.",
    ));

    // Why a machine counts this way.
    rounds.push(Round::worded(
        s,
        "Why do computers count in base two rather than ten?",
        Some(cols(0b1, 2)),
        "a wire is either on or off -- two reliable states",
        &[
            "two is a faster number to add",
            "they cannot store the digit nine",
            "base ten was patented",
        ],
        "Because the hardware has two reliable states and no natural third: a wire carrying current \
         or not, a switch open or shut. Pinning each column to one of two values is error-resistant \
         in a way that trying to hold ten distinct voltages is not, and base two needs exactly two \
         symbols. The arithmetic is unchanged -- which is the real lesson: ten was never special, \
         it is just the base our ten fingers chose.",
    ));

    Lesson {
        slug: "counting-in-base-two".into(),
        title: "Base two -- the same trick, two symbols".into(),
        hook: "Ten was never special. Keep every rule of place value, allow only 0 and 1, and the columns go 1, 2, 4, 8.".into(),
        idea: vec![
            "Base two is ordinary place value with one setting changed. In base ten each column is \
             worth ten times the one to its right and you have ten symbols, 0 to 9. In base two each \
             column is worth TWO times the one to its right and you have just two symbols, 0 and 1. \
             So the columns are the powers of two -- 1, 2, 4, 8, 16 -- and a number is simply the \
             sum of the columns that are switched on: 1011 means 8 + 2 + 1, which is eleven. Nothing \
             else about how counting works has changed at all."
                .into(),
            "The idea was written down in full by Leibniz in 1703, who was delighted to find that \
             arithmetic needed only two symbols and saw something almost philosophical in making \
             everything out of 1 and 0. But the deeper point is older and plainer: a positional \
             number system is nothing but an agreement about how many symbols to allow and what a \
             column is worth. Pick ten and you get the everyday numerals; pick two and you get \
             binary; pick sixteen and you get the hex a programmer reads. The choice is a convention, \
             not a law of arithmetic."
                .into(),
            "It is worth learning because it separates the number from the way it is written, which \
             is one of the quiet turning points in understanding mathematics. Eleven is eleven \
             whether you write it 11 or 1011 or B; the symbols are a costume. Once that clicks, \
             'carrying' stops being a rule about the digit nine and becomes the general fact that a \
             column rolls over whenever it fills up -- at ten in base ten, at two in base two -- and \
             the same long addition you already know works in any base without a single new idea."
                .into(),
            "And it is the native tongue of every computer ever built, because a machine stores a \
             number as a row of switches, each on or off -- one bit per column. Text, images, sound \
             and this very page are binary underneath; hexadecimal is only binary read four columns \
             at a time; and the error-correcting codes that keep a disc or a signal honest are built \
             on which binary columns are set. The neighbour you already know is `place_value`, which \
             this simply re-bases, and below it `bits`, since each column here is exactly one bit -- \
             a single yes or no."
                .into(),
        ],
        rounds,
        takeaway: "Base two is place value with two symbols and columns that double -- 1, 2, 4, 8. \
                   The number is the costume's wearer, not the costume: ten was never special."
            .into(),
    }
}

/// Modular arithmetic, met as a clock.
fn clock_arithmetic(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Dealt from one shuffle, not drawn afresh each round: independent draws
    // agree with themselves often enough to repeat a question. See
    // `Seed::spread`.
    let aheads = s.spread(20, 300, 5);
    for i in 0..5 {
        let now = s.between(1, 12);
        let ahead = aheads[i];
        let then = ((now + ahead - 1) % 12) + 1;
        let line = Visual::Line {
            from: 0.0,
            to: 12.0,
            step: 1.0,
            marks: vec![
                Mark { at: now as f64, label: format!("now {now}"), tone: Tone::Subject },
                Mark { at: then as f64, label: "?".into(), tone: Tone::Key },
            ],
        };
        match i {
            2 => {
                let b = s.pick(&[2i64, 3, 7, 8, 9]);
                let n = s.between(2, 12);
                // Last digit of b^n: the cycle of b mod 10.
                let mut last = 1i64;
                for _ in 0..n {
                    last = last * b % 10;
                }
                rounds.push(Round::numeric(
                    s,
                    format!("What is the last digit of {b}^{n}?"),
                    Some(Visual::Line {
                        from: 0.0,
                        to: 10.0,
                        step: 1.0,
                        marks: vec![Mark { at: last as f64, label: "?".into(), tone: Tone::Key }],
                    }),
                    last,
                    &[(last + 1) % 10, (last + 3) % 10, (last + 7) % 10],
                    format!(
                        "{last}. You never need the whole number: the last digit only \
                         depends on the last digit of what came before, so work mod 10 and \
                         the powers of {b} run round a short cycle. {b}^{n} has {} digits; \
                         the question has four.",
                        ((n as f64) * (b as f64).log10()).floor() as i64 + 1
                    ),
                ));
            }
            4 => rounds.push(Round::worded(
                s,
                "Why does casting out nines catch most arithmetic slips?".to_string(),
                None,
                "a number and its digit sum leave the same remainder mod 9",
                &[
                    "nine is the largest single digit",
                    "every number is divisible by nine eventually",
                    "it only works for multiplication",
                ],
                "Because 10 ≡ 1 (mod 9), so every power of ten is also ≡ 1, and a number \
                 is congruent to the sum of its digits. Add or multiply two numbers and \
                 the remainders must agree — if they do not, you have made a mistake. It \
                 cannot catch a transposition (the digits sum the same), which is exactly \
                 why modern checksums use mod 97 or mod 11 instead."
                    .to_string(),
            )),
            _ => rounds.push(Round::numeric(
                s,
                format!("It is {now} o'clock. What time is it {ahead} hours later?"),
                Some(line),
                then,
                &[(then % 12) + 1, ((then + 2) % 12) + 1, ((then + 5) % 12) + 1],
                format!(
                    "{then} o'clock. {now} + {ahead} = {}, and on a 12-hour clock only the \
                     remainder matters: {} ÷ 12 leaves {}. Everything that comes back \
                     round — hours, days of the week, angles, bytes overflowing — is this \
                     same arithmetic.",
                    now + ahead,
                    now + ahead,
                    (now + ahead) % 12
                ),
            )),
        }
    }
    Lesson {
        slug: "clock-arithmetic".into(),
        title: "Arithmetic that comes back round".into(),
        hook: "On a clock, 9 + 5 = 2. That is not a mistake, it is a different and \
               extremely useful number system."
            .into(),
        idea: vec![
            "Nine o'clock plus five hours is two o'clock. Nobody finds this confusing, and \
             it is the whole of modular arithmetic: count normally, and when you run past \
             twelve, carry on from one."
                .into(),
            "Written properly: 14 ≡ 2 (mod 12). Two numbers are congruent when they leave \
             the same remainder. The remainder is the only thing that survives, so you can \
             throw the rest away as early as you like."
                .into(),
            "That ≡ notation is Gauss's, from his Disquisitiones Arithmeticae of 1801, \
             written in his twenties; he gave the subject its sign and its name and most of \
             number theory has used them since. But the idea is already familiar: the \
             neighbour you know is the humble remainder. 'Seven divided by three is two, \
             remainder one' is a sentence every child learns, and modular arithmetic is just \
             the decision to keep that remainder and throw the quotient away. Everything else \
             is consequences."
                .into(),
            "That is what makes it powerful. The last digit of 7^100 does not need 7^100 \
             computing — last digits only depend on last digits, so work mod 10 and the \
             answer falls out of a cycle four long."
                .into(),
            "And it is everywhere once you look: days of the week, angles wrapping at 360°, \
             an unsigned byte rolling over at 256, the check digit on a bank account, every \
             hash table, and the whole of public-key cryptography."
                .into(),
        ],
        rounds,
        takeaway: "Keep the remainder and discard the rest. Anything that wraps is \
                   arithmetic mod something."
            .into(),
    }
}


/// The chain rule, as the conversion of units it actually is.
///
/// Almost everybody is taught `(f(g(x)))' = f'(g(x)) g'(x)` as a thing to do to
/// a bracket, and so the rule arrives with no reason attached and the inner
/// derivative gets forgotten about once a week forever. But it is just
/// cancelling units: metres per turn times turns per second is metres per
/// second, and `dy/du · du/dx = dy/dx` is the same sentence with the `du`
/// cancelling the way the `turn` does.
fn chain_rule(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // (a, b, x0) for the symbolic rounds, dealt from a shuffled pool so no two
    // of them differentiate the same bracket at the same point.
    //
    // `a` starts at 2 and `b` at 1 on purpose. With a = 1 the inner rate is
    // invisible and the round stops being about the chain rule at all; with
    // a*x0 + b = 0 the slope is zero and every distractor collapses onto it.
    let cases: Vec<(i64, i64, i64)> = (2..=3)
        .flat_map(|a| (1..=3).flat_map(move |b| (0..=1).map(move |x| (a, b, x))))
        .collect();
    let deal = s.order(cases.len());
    for i in 0..6 {
        match i {
            // Units first, before a single derivative. If the rule is obvious
            // in metres it has a chance of staying obvious in symbols.
            0 => {
                let per_turn = s.between(2, 7);
                let turns = s.between(2, 9);
                let bars = vec![
                    Bar {
                        label: format!("metres per wheel turn: {per_turn}"),
                        value: per_turn as f64,
                        tone: Tone::Subject,
                    },
                    Bar {
                        label: format!("wheel turns per pedal turn: {turns}"),
                        value: turns as f64,
                        tone: Tone::Other,
                    },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "A bike goes {per_turn} m for each wheel turn, and the wheel turns \
                         {turns} times for each turn of the pedals. Metres per pedal turn?"
                    ),
                    Some(Visual::Bars { bars }),
                    per_turn * turns,
                    &[per_turn + turns, turns, per_turn],
                    format!(
                        "{}. Multiply the rates: {per_turn} m/turn \u{00D7} {turns} turn/pedal \
                         = {} m/pedal. The word 'turn' cancels, top and bottom, which is the \
                         only thing the chain rule has ever done. Write it dy/du \u{00B7} du/dx \
                         = dy/dx and the cancelling du is the cancelling 'turn'.",
                        per_turn * turns,
                        per_turn * turns
                    ),
                ));
            }
            // A three-link chain, so nobody thinks the rule is about two things.
            1 => {
                let a = s.between(2, 6);
                let b = s.between(2, 5);
                let c = s.between(2, 4);
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "You earn {a} per hour, work {b} hours a day and {c} days a week. \
                         How much a week?"
                    ),
                    None,
                    a * b * c,
                    &[a + b + c, a * b, b * c],
                    format!(
                        "{}. Three rates multiplied, and the units queue up: per hour \
                         \u{00D7} hours per day \u{00D7} days per week = per week. The chain \
                         rule is not a rule for two functions. It is a rule for as many as \
                         you like, and you can read off how many links there are by \
                         counting the units that have to cancel.",
                        a * b * c
                    ),
                ));
            }
            // The mistake round, stated as a mistake. Naming the error out loud
            // is worth more than another correct example.
            4 => {
                let p = s.between(2, 4);
                rounds.push(Round::worded(
                    s,
                    format!(
                        "f(x) = (x\u{00B2} + 1)^{p}. Somebody writes f'(x) = {p}(x\u{00B2} + 1)^{}. \
                         What did they leave out?",
                        p - 1
                    ),
                    None,
                    "the 2x from inside the bracket",
                    &[
                        "nothing, that is right",
                        "a minus sign",
                        "they should have expanded first",
                    ],
                    format!(
                        "The inner derivative. f'(x) = {p}(x\u{00B2} + 1)^{} \u{00B7} 2x. Here is \
                         the check that catches it every time: if the bracket held plain x \
                         instead of x\u{00B2}, the inner rate would be 1 and the factor would be \
                         invisible \u{2014} which is exactly why it gets forgotten. Ask 'how \
                         fast is the inside changing?' and the answer is never allowed to be \
                         nothing.",
                        p - 1
                    ),
                ));
            }
            // The symbolic rounds, with the curve and its tangent drawn so the
            // number has something to be the slope OF.
            _ => {
                let (a, b, x0) = cases[deal[i]];
                let inner = a * x0 + b;
                let slope = 2 * inner * a;
                let f = |x: f64| (a as f64 * x + b as f64).powi(2);
                let pts: Vec<(f64, f64)> =
                    (0..=60).map(|k| { let x = -1.0 + 3.0 * k as f64 / 60.0; (x, f(x)) }).collect();
                let x0f = x0 as f64;
                // A short tangent. Long enough to read its direction against the
                // curve, short enough not to set the scale of the picture.
                let w = 0.4;
                let tangent = Seg {
                    from: (x0f - w, f(x0f) - slope as f64 * w),
                    to: (x0f + w, f(x0f) + slope as f64 * w),
                    label: "tangent".into(),
                    tone: Tone::Key,
                };
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "f(x) = ({a}x + {b})\u{00B2}. What is f'({x0})?"
                    ),
                    Some(Visual::Graph {
                        pts,
                        segs: vec![tangent],
                        dots: vec![Dot {
                            at: (x0f, f(x0f)),
                            label: format!("x = {x0}"),
                            tone: Tone::Subject,
                        }],
                        xlabel: "x".into(),
                        ylabel: format!("({a}x + {b})\u{00B2}"),
                    }),
                    slope,
                    &[2 * inner, slope + a, inner * inner],
                    format!(
                        "{slope}. Two links: the squaring gives 2 \u{00D7} (inside) = {}, and \
                         the inside changes at {a} per unit of x. Multiply: {} \u{00D7} {a} = \
                         {slope}. Leaving off the {a} is the standard slip, and it is the \
                         difference between a slope of {} and a slope of {slope} \u{2014} look \
                         at how steep the dashed line is and judge which is believable.",
                        2 * inner,
                        2 * inner,
                        2 * inner
                    ),
                ));
            }
        }
    }
    Lesson {
        slug: "chain-rule".into(),
        title: "A rate of a rate".into(),
        hook: "Metres per turn times turns per second. That is the whole chain rule."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "A bike goes 3 metres for every turn of the wheel. The wheel turns 5 times for \
             every turn of the pedals. So each pedal turn moves you 15 metres — you just \
             multiplied the two rates. Nobody needs calculus for that, and it is already the \
             entire chain rule: when one thing drives a second that drives a third, the rates \
             multiply."
                .into(),
            // Where it came from.
            "Written out it is dy/du \u{00B7} du/dx = dy/dx, and the du cancels exactly the way \
             'per turn' cancelled above. That cancelling is not an accident: Leibniz designed \
             the dy/dx notation in the 1680s precisely so the bookkeeping would be visible, \
             so that the chain rule would look like what it is — ordinary fractions \
             multiplying and a middle unit dropping out. The notation is doing the \
             remembering for you."
                .into(),
            // Why it is worth learning, and where it is used -- the neighbour.
            "Why it is worth learning is easy to undersell, because the real reason is \
             enormous: almost nothing depends on its ultimate cause directly. Output depends \
             on a hidden layer that depends on another layer that depends, eventually, on an \
             input — a long chain of 'depends on' — and the chain rule is the ONLY way to find \
             how the far end responds to a nudge at the near end. That is backpropagation: \
             training a neural network is the chain rule run backwards through millions of \
             nested functions, handing each knob its share of the blame for the error so \
             gradient descent knows which way to step. The derivative lesson finds the slope, \
             gradient descent walks down it, and the chain rule is how the slope is computed \
             at all when the function is deep."
                .into(),
            // The characteristic mistake, kept as the payoff of the rounds.
            "And it tells you what the famous mistake is. Differentiating (x\u{00B2} + 1)\u{00B3} \
             as 3(x\u{00B2} + 1)\u{00B2} forgets to ask how fast the INSIDE is moving. If the \
             inside were plain x it would move at rate 1 and that factor would be invisible — \
             so the slip survives only because the easy case hides it, which is exactly why it \
             is worth meeting head-on."
                .into(),
        ],
        rounds,
        takeaway: "Ask how fast the outside changes per unit of inside, then how fast the \
                   inside changes, and multiply — the middle unit cancels. Chained through \
                   many layers and run backwards, that is backpropagation, which is how every \
                   neural network learns."
            .into(),
    }
}

/// Expected value, and the two things everybody gets wrong about it.
///
/// The first is that a bet "worth" its price is a good bet. The second is that
/// the expected value is what you expect to happen, when very often it is a
/// number that cannot happen at all.
///
/// Counts again rather than probabilities, for the same reason as the Bayes
/// lesson: "37 spins, 36 back" is arithmetic anybody can audit, and
/// "E = 36/37" is a formula to be trusted.
fn expected_value(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..6 {
        match i {
            // The house edge, in money, over a run that makes the numbers whole.
            0 | 3 => {
                let slots = if i == 0 { 37 } else { 38 };
                let pays = 35;
                let plays = slots;
                let staked = plays;
                let back = pays + 1;
                let bars = vec![
                    Bar {
                        label: format!("staked over {plays} spins: {staked}"),
                        value: staked as f64,
                        tone: Tone::Subject,
                    },
                    Bar {
                        label: format!("paid back: {back}"),
                        value: back as f64,
                        tone: Tone::Other,
                    },
                ];
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "A roulette wheel has {slots} pockets. A single-number bet pays \
                         {pays} to 1. You stake 1 on the same number for {plays} spins and \
                         it comes up exactly once. How much are you down?"
                    ),
                    Some(Visual::Bars { bars }),
                    staked - back,
                    &[0, pays, staked],
                    format!(
                        "{}. You staked {staked} and got {back} back \u{2014} the {pays} \
                         winnings plus your stake. The wheel has {slots} pockets but pays as \
                         though it had {back}, and that gap IS the house edge: {}% of \
                         everything staked, forever, with no need to cheat and no bad luck \
                         required.",
                        staked - back,
                        (100.0 * (staked - back) as f64 / staked as f64 * 10.0).round() / 10.0
                    ),
                ));
            }
            // The expected value of a die, in pence so it stays whole.
            1 => {
                let per = s.pick(&[10i64, 20, 100]);
                let ev = per * 21 / 6;
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "You roll one die and win {per} pence times the number shown. \
                         What is one roll worth, on average, in pence?"
                    ),
                    Some(Visual::Bars {
                        bars: (1..=6)
                            .map(|n| Bar {
                                label: format!("roll {n}: {}p", per * n),
                                value: (per * n) as f64,
                                tone: if n == 3 || n == 4 { Tone::Key } else { Tone::Subject },
                            })
                            .collect(),
                    }),
                    ev,
                    &[per * 3, per * 6, per],
                    format!(
                        "{ev}p. Add the six payouts and share them out: \
                         (1+2+3+4+5+6) \u{00D7} {per} \u{00F7} 6 = 21 \u{00D7} {per} \u{00F7} 6 = \
                         {ev}. Expected value is just the average of what happens, weighted \
                         by how often it happens \u{2014} and with a fair die every outcome \
                         weighs the same, so it is an ordinary average."
                    ),
                ));
            }
            // The value that cannot occur. This is the round that matters.
            2 => {
                rounds.push(Round::worded(
                    s,
                    "A die pays 1 pound per spot. Its expected value is 3.50. \
                     How often do you win exactly 3.50?",
                    None,
                    "never",
                    &["about a third of the time", "one roll in six", "most rolls"],
                    "Never \u{2014} there is no half-spot on a die. This is the thing the \
                     name gets wrong: an expected value is not a value you should expect. \
                     It is the long-run average, and the long run is made of outcomes none \
                     of which need resemble it. The average British household has 1.7 \
                     children and not one of them is a real household.",
                ));
            }
            // Insurance: the same arithmetic, deliberately accepted.
            4 => {
                rounds.push(Round::worded(
                    s,
                    "Insurance always has a negative expected value for you \u{2014} the \
                     insurer has costs and wants a profit. So why buy it?",
                    None,
                    "because losing everything is worse than losing a little, many times over",
                    &[
                        "because the expected value is actually positive",
                        "because insurers calculate it wrong",
                        "there is no good reason",
                    ],
                    "Because pounds are not worth the same to you in every state of the \
                     world. The thousandth pound of your savings is spending money; the one \
                     that stops your house being unrebuilt is not. Expected value adds \
                     pounds as if they were interchangeable, and when they are not, the bet \
                     with the better expected value can be the worse decision. That is why \
                     'maximise expected value' is advice and not a law.",
                ));
            }
            // The lottery, where the edge is not subtle.
            _ => {
                let prize = s.pick(&[2i64, 4, 10]);
                let chance = 14_000_000i64;
                let tickets = chance / 1_000_000;
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "A lottery pays {prize} million and your chance is 1 in 14 million. \
                         Buying 14 million tickets at 1 each costs 14 million. \
                         How many million do you expect back?"
                    ),
                    None,
                    prize,
                    &[tickets, chance, prize * 2],
                    format!(
                        "{prize} million \u{2014} one winning ticket, once. You spent 14 \
                         million to collect {prize}, so every pound staked returns about \
                         {}p. The arithmetic is not close and it is not hidden; the ticket \
                         is bought for the three days of imagining, which is a real thing to \
                         buy but is not an investment.",
                        prize * 100 / 14
                    ),
                ));
            }
        }
    }
    Lesson {
        slug: "expected-value".into(),
        title: "A fair bet is usually a bad one".into(),
        hook: "What a gamble is worth, and why the number often cannot happen.".into(),
        idea: vec![
            "Expected value is the average of every outcome, weighted by how often it \
             happens. For a die paying a pound a spot: (1+2+3+4+5+6) \u{00F7} 6 = 3.50. \
             That is all the formula says."
                .into(),
            "The neighbour you already know is the plain average, and expected value IS \
             that average \u{2014} each outcome weighted by its probability instead of \
             everything counted once. A fair die weights the six faces equally, so it \
             collapses straight back to the ordinary (1+\u{2026}+6) \u{00F7} 6; weight the \
             outcomes unequally and you have the general case. It is the oldest idea in \
             probability: in 1654 a gambler's puzzle \u{2014} how to split the pot of a game \
             broken off early \u{2014} passed between Pascal and Fermat in a few letters, and \
             the answer they built, each outcome's value times its chance, founded the whole \
             subject. Huygens printed it three years later and named it expectatio, the \
             expectation."
                .into(),
            "Now the first trap. 3.50 is not an amount you can win — there is no half \
             spot. The expected value is a long-run average and need not be a possible \
             outcome at all. Treating it as what will happen is how people are surprised \
             by things that were always going to happen."
                .into(),
            "And the second. Roulette pays 35 to 1 on a wheel with 37 pockets. Stake a \
             pound 37 times and you win once: 36 back out of 37 in. No cheating, no bad \
             run — the edge is in the paytable, in plain sight, and it is the entire \
             business. Any game that stays open has one."
                .into(),
            "And it is not really about casinos \u{2014} it is the arithmetic of every \
             decision made under uncertainty. An insurance premium is the expected loss plus \
             a margin, which is why insurers can be confident over millions of policies while \
             no single customer is predictable. A firm pricing a warranty, a doctor weighing \
             a treatment, an investor sizing a bet are all doing the same three steps: list \
             the outcomes, weight each by its chance, add."
                .into(),
        ],
        rounds,
        takeaway: "Work out what a bet is worth before taking it \u{2014} and remember the \
                   answer is an average, not a forecast."
            .into(),
    }
}

/// Big-O, which is a statement about what survives as n grows and not a
/// statement about speed.
///
/// The usual presentation hands over a table of growth rates to memorise and
/// so produces people who can say "quicksort is O(n log n)" and cannot say why
/// an O(n^2) sort might be the right choice for twenty items. The point here is
/// the crossover: constants decide small inputs, exponents decide large ones,
/// and knowing which regime you are in is the only reason to care.
fn big_o(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // A linear-with-big-constant algorithm against a quadratic one. They cross
    // at n = k, and the crossover is the whole lesson.
    let k = s.pick(&[50i64, 100, 200]);
    let graph = || {
        let kf = k as f64;
        let pts: Vec<(f64, f64)> =
            (0..=60).map(|i| { let n = 2.0 * kf * i as f64 / 60.0; (n, n * n) }).collect();
        Visual::Graph {
            pts,
            segs: vec![Seg {
                from: (0.0, 0.0),
                to: (2.0 * kf, kf * 2.0 * kf),
                label: format!("{k}n"),
                tone: Tone::Other,
            }],
            dots: vec![Dot { at: (kf, kf * kf), label: format!("n = {k}"), tone: Tone::Key }],
            xlabel: "n".into(),
            ylabel: "steps".into(),
        }
    };
    for i in 0..6 {
        match i {
            // Small n, where the constant wins. Deliberately FIRST, because
            // the received wisdom is the other way round.
            0 => {
                let n = k / 10;
                // Bound, not inlined: a `format!` inside the `&[&str]` would be
                // a borrow of a temporary that dies before the call.
                let linear = format!("the {k}n one");
                rounds.push(Round::worded(
                    s,
                    format!(
                        "One algorithm takes n\u{00B2} steps, another takes {k}n. \
                         Which is quicker on {n} items?"
                    ),
                    Some(graph()),
                    "the n\u{00B2} one",
                    &[linear.as_str(), "they are the same", "it depends on the machine"],
                    format!(
                        "n\u{00B2} wins: {} steps against {}. For small inputs the constant is \
                         everything and the exponent is irrelevant, which is why real sort \
                         routines switch to insertion sort below about sixteen elements. \
                         Big-O says nothing whatever about this case \u{2014} it is a claim \
                         about the limit, and {n} is not near the limit.",
                        n * n,
                        k * n
                    ),
                ));
            }
            // The crossover itself.
            1 => {
                rounds.push(Round::numeric(
                    s,
                    format!("n\u{00B2} steps against {k}n steps. At what n do they tie?"),
                    Some(graph()),
                    k,
                    &[k * k, k / 2, 2 * k],
                    format!(
                        "n = {k}. Set n\u{00B2} = {k}n and divide by n: n = {k}. Below that the \
                         quadratic is faster, above it the linear one is, and the gap then \
                         grows without limit. Every big-O claim comes with a crossover like \
                         this one, usually unstated, and it is the number you actually need \
                         when choosing."
                    ),
                ));
            }
            // Large n, where the exponent wins and nothing else matters.
            2 => {
                let n = k * 100;
                rounds.push(Round::worded(
                    s,
                    format!(
                        "Same two algorithms: n\u{00B2} steps and {k}n steps. \
                         Now n is {n}. Which is quicker?"
                    ),
                    Some(graph()),
                    format!("the {k}n one"),
                    &["the n\u{00B2} one", "they are the same", "neither will finish"],
                    format!(
                        "{k}n, by a factor of 100. {} steps against {}. The constant {k} has \
                         not changed and no longer matters: past the crossover the exponent \
                         eats everything. That asymmetry \u{2014} constants matter below, \
                         exponents matter above \u{2014} is exactly what big-O was invented to \
                         record.",
                        k * n,
                        n * n
                    ),
                ));
            }
            // Doubling, which is how you feel a growth rate rather than read it.
            3 => {
                rounds.push(Round::numeric(
                    s,
                    "An O(n\u{00B2}) job takes 10 seconds on 1000 records. \
                     Roughly how long on 2000?",
                    None,
                    40,
                    &[20, 10, 80],
                    "About 40 seconds. Doubling n multiplies n\u{00B2} by four, because \
                     (2n)\u{00B2} = 4n\u{00B2}. This is the practical form of the whole subject: \
                     never mind the formula, just ask what happens when the input doubles. \
                     Linear doubles, quadratic quadruples, and O(2^n) squares \u{2014} which \
                     is why the last one is a wall and not a slope.",
                ));
            }
            // n log n versus n^2 at a realistic size.
            4 => {
                rounds.push(Round::numeric(
                    s,
                    "Sorting a million records: n\u{00B2} is 10\u{00B9}\u{00B2} steps. \
                     n log\u{2082} n is about 20 million. How many times faster is the second?",
                    None,
                    50_000,
                    &[20, 1_000_000, 500],
                    "Fifty thousand times. 10\u{00B9}\u{00B2} \u{00F7} (2 \u{00D7} 10\u{2077}) = \
                     5 \u{00D7} 10\u{2074}. At a billion steps a second that is a quarter of an \
                     hour against two milliseconds. This single gap is why sorting was worth \
                     decades of research, and why 'it is only a factor of log n' is a phrase \
                     to be suspicious of \u{2014} log n is small, but it is multiplying n, and \
                     n is a million.",
                ));
            }
            // What the notation actually asserts.
            _ => {
                rounds.push(Round::worded(
                    s,
                    "An algorithm is O(n\u{00B2}). What has actually been claimed?",
                    None,
                    "that past some size it grows no faster than a multiple of n\u{00B2}",
                    &[
                        "that it takes exactly n\u{00B2} steps",
                        "that it is slow",
                        "that it is faster than an O(n\u{00B3}) one",
                    ],
                    "An upper bound on growth, past some unstated size, up to an unstated \
                     constant. Three things are therefore NOT claimed: not the actual step \
                     count, not that it is slow, and not that it beats an O(n\u{00B3}) \
                     algorithm on your data \u{2014} that one needs the crossover, and the \
                     notation threw the crossover away on purpose. It is a coarse tool, and \
                     the coarseness is the feature: it survives a change of machine.",
                ));
            }
        }
    }
    Lesson {
        slug: "big-o".into(),
        title: "What dominates".into(),
        hook: "Not how fast it is. What survives when n gets big.".into(),
        idea: vec![
            "Big-O throws away constants and keeps the fastest-growing term, so 3n\u{00B2} + \
             500n + 90000 is O(n\u{00B2}). That looks like vandalism until you notice what \
             it buys: the answer no longer depends on the machine, the language or the \
             compiler, so it is still true in ten years."
                .into(),
            // Where it came from -- and the neighbour, the ladder of growth rates.
            "It did not start in computing. Bachmann and Landau introduced the O notation in \
             the 1890s to talk about how error terms in number theory grow, and Knuth borrowed \
             it for algorithms in the 1970s because it answered the one question that outlives \
             the hardware. What it gives you is a LADDER of growth rates to place an algorithm \
             on \u{2014} constant, then log n, then n, then n log n, then n\u{00B2}, then \
             2\u{207F} \u{2014} and the rungs are exactly the territory of the other lessons \
             here: log n is the doublings lesson read backwards, and 2\u{207F} is the \
             doublings lesson going forwards, the growth that outruns everything."
                .into(),
            "What it throws away matters too. An O(n\u{00B2}) routine can beat an O(n log n) \
             one for every input you will ever have, if its constant is small enough. \
             Quicksort implementations switch to insertion sort for short runs for exactly \
             this reason, and that is not a hack — it is the crossover being respected."
                .into(),
            "So the useful question is never 'what is the big-O'. It is 'where is the \
             crossover, and which side of it am I on'. Below it, measure. Above it, the \
             exponent has already decided and no amount of optimising the constant will \
             save you."
                .into(),
        ],
        rounds,
        takeaway: "Constants decide small inputs, exponents decide large ones. Find the \
                   crossover and you know which fact you need."
            .into(),
    }
}

/// The pigeonhole principle: if there are more things than places to put them,
/// some place holds two.
///
/// Worth a lesson because of what it is an example OF. It proves that something
/// exists without constructing it, without measuring anything and without any
/// chance of being wrong — and most people meet nothing like that between
/// school geometry and never. It is also the cheapest tool in combinatorics and
/// the one that keeps solving problems that look like they need statistics.
fn pigeonhole(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // The tightest possible packing: every box holding one, and the first
    // forced to hold two. That picture IS the proof, so it is worth drawing.
    //
    // `Dots` cannot draw it. `Dots` lights a PREFIX of the grid, so `n + 1` in
    // an n-by-2 grid comes out as full rows followed by empty ones -- which is
    // the one arrangement the principle says you cannot be stuck with. Bars can
    // say it, one bar per box.
    let packed = |labels: &[String]| Visual::Bars {
        bars: labels
            .iter()
            .enumerate()
            .map(|(k, l)| Bar {
                label: l.clone(),
                value: if k == 0 { 2.0 } else { 1.0 },
                tone: if k == 0 { Tone::Key } else { Tone::Subject },
            })
            .collect(),
    };
    for i in 0..6 {
        match i {
            // The bare statement, with the picture, so there is nothing to take
            // on trust later.
            0 => {
                let holes = s.between(3, 6);
                let birds = holes + 1;
                rounds.push(Round::worded(
                    s,
                    format!(
                        "{birds} birds settle into {holes} boxes. What is certainly true?"
                    ),
                    Some(packed(
                        &(1..=holes).map(|k| format!("box {k}")).collect::<Vec<_>>(),
                    )),
                    "some box holds at least two",
                    &[
                        "every box holds at least one",
                        "some box is empty",
                        "nothing is certain without knowing how they chose",
                    ],
                    format!(
                        "Some box holds at least two. Try to avoid it: give every box one \
                         bird and you have placed {holes}, with one bird still in your hand \
                         and nowhere new to put it. Note what is NOT claimed \u{2014} not \
                         which box, not that any box is empty, not that two boxes are \
                         crowded. Only that one of them is, and that much cannot fail."
                    ),
                ));
            }
            // Months, the standard first application.
            1 => {
                // Never 13: a distractor equal to the answer is silently
                // dropped, and the round would lose a choice for nothing.
                let people = s.between(14, 20);
                let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep",
                              "Oct", "Nov", "Dec"];
                rounds.push(Round::numeric(
                    s,
                    "How many people must be in a room before two of them certainly \
                     share a birth MONTH?",
                    Some(packed(
                        &months.iter().map(|m| m.to_string()).collect::<Vec<_>>(),
                    )),
                    13,
                    &[12, 24, people],
                    "13. Twelve months are twelve boxes; the thirteenth person has to join \
                     somebody. With twelve people it can just be avoided \u{2014} one per \
                     month \u{2014} so twelve is not enough and thirteen cannot fail. Notice \
                     the answer does not depend on which months are popular; an uneven \
                     spread only makes a collision happen sooner.",
                ));
            }
            // Socks: the same principle, asked backwards, which is where it
            // becomes a tool rather than a curiosity.
            2 => {
                let colours = s.between(2, 5);
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "A dark drawer holds plenty of socks in {colours} colours. \
                         How many must you take to be SURE of a matching pair?"
                    ),
                    Some(packed(
                        &(1..=colours).map(|k| format!("colour {k}")).collect::<Vec<_>>(),
                    )),
                    colours + 1,
                    &[colours, 2, colours * 2],
                    format!(
                        "{}. Colours are the boxes, socks are the birds. {colours} socks \
                         might be one of each \u{2014} unlucky but possible \u{2014} and the \
                         next one must repeat a colour. The reason this is worth knowing is \
                         that 'how many to be sure' questions look like probability and are \
                         not: there is no chance in the answer at all.",
                        colours + 1
                    ),
                ));
            }
            // The one that convinces people, because the conclusion sounds false.
            3 => {
                rounds.push(Round::worded(
                    s,
                    "A head has at most about 200,000 hairs. London has about 9 million \
                     people. What follows?",
                    None,
                    "at least 45 Londoners have exactly the same number of hairs",
                    &[
                        "probably two do, but it cannot be proved",
                        "nothing, hair counts are not evenly spread",
                        "only that two are close",
                    ],
                    "At least 45, and it is a proof rather than a likelihood. There are \
                     200,001 possible hair counts (zero included) and 9 million people; \
                     9,000,000 \u{00F7} 200,001 is more than 44, so some count is shared by \
                     45 people at least. Nobody has counted a single hair and the conclusion \
                     is not in doubt. That is the pigeonhole principle earning its keep: \
                     existence without construction.",
                ));
            }
            // The generalised form, as a number.
            4 => {
                let things = s.pick(&[100i64, 500, 1000]);
                let boxes = s.pick(&[7i64, 9, 11]);
                let least = (things + boxes - 1) / boxes;
                rounds.push(Round::numeric(
                    s,
                    format!(
                        "{things} letters are sorted into {boxes} pigeonholes. \
                         What is the largest number you can GUARANTEE is in some one hole?"
                    ),
                    None,
                    least,
                    &[things / boxes, boxes, things - boxes],
                    format!(
                        "{least}. If every hole held {} or fewer, the total could be at most \
                         {} \u{2014} short of {things}. So some hole has {least}. That is the \
                         general rule: divide and round UP, which is why the plain division \
                         {things} \u{00F7} {boxes} = {} is the classic wrong answer here \
                         whenever it does not come out exactly.",
                        least - 1,
                        (least - 1) * boxes,
                        things / boxes
                    ),
                ));
            }
            // What makes it a proof, which is the part worth taking away.
            _ => {
                rounds.push(Round::worded(
                    s,
                    "Why is the pigeonhole principle a proof and not a strong hunch?",
                    None,
                    "because the only way to avoid a collision is to fill every box once, \
                     and there are not enough boxes",
                    &[
                        "because the odds against are overwhelming",
                        "because things spread out evenly in practice",
                        "it is not a proof, strictly",
                    ],
                    "Because the alternative is enumerated and found impossible. Avoiding a \
                     repeat means at most one per box; at most one per box means at most as \
                     many things as boxes; there are more things than boxes. No step is \
                     probabilistic and none can be made to fail by an awkward example. This \
                     is worth more than the principle itself: a proof is a demonstration \
                     that the alternatives have run out, which is a different kind of \
                     confidence from a very good bet.",
                ));
            }
        }
    }
    Lesson {
        slug: "pigeonhole".into(),
        title: "More things than places".into(),
        hook: "Prove something exists without finding it, or measuring anything.".into(),
        idea: vec![
            "Thirteen birds, twelve boxes. Some box has two in it. There is no cleverness \
             here and no chance involved: give each box one bird and you run out of boxes \
             with a bird still in hand."
                .into(),
            "The general form divides and rounds up. 100 letters into 7 pigeonholes: if \
             every hole held 14 or fewer there could be at most 98 letters, so some hole \
             holds 15. Note that the plain division, 100 \u{00F7} 7, is the wrong answer — \
             this is about a guarantee, so it always rounds the other way."
                .into(),
            "What makes it worth a lesson is the kind of statement it produces. At least 45 \
             Londoners have exactly the same number of hairs on their head. Nobody has \
             counted anybody's hair, nobody will, and the claim is not a likelihood — it \
             is certain, because 9 million into 200,001 possible counts leaves no room for \
             it to be otherwise. Existence, with no construction and no measurement."
                .into(),
            "It is old and it has a name. Dirichlet used it around 1834 and called it the \
             Schubfachprinzip — the drawer principle: more socks than colours and two must \
             match. The neighbour it sharpens is the plain average. Nine million people \
             across 200,001 possible counts average about 45 to a count, and all pigeonhole \
             does is turn 'about 45 on average' into 'at least 45, guaranteed'. That is why \
             a hash table with more keys than buckets must have a collision, and why no \
             compressor can shrink every file — there are fewer short names than there are \
             things to name, so something always has to collide."
                .into(),
        ],
        rounds,
        takeaway: "More things than places means somewhere holds two. Divide and round up \
                   for the general case \u{2014} and notice you proved it without looking."
            .into(),
    }
}

/// Matrix multiplication as composition: AB means "do B, then A", and the
/// product matrix is where that combined motion sends the two basis arrows.
///
/// The row-times-column drill is handed over as a ritual with the meaning
/// rubbed off, so people can multiply two matrices and cannot say what the
/// answer is FOR. It is a composition of functions, read right to left exactly
/// like f(g(x)), and every entry of the product is one coordinate of where a
/// basis arrow has been sent. The matrices are quarter turns, flips and
/// doubles -- 0, ±1 and ±2 entries -- so every landing point is a lattice
/// point you can read straight off the squared paper.
fn matrix_composition(s: &mut Seed) -> Lesson {
    // Apply a matrix [a, b, c, d] (row-major) to a vector.
    let apply = |m: [i64; 4], v: (i64, i64)| (m[0] * v.0 + m[1] * v.1, m[2] * v.0 + m[3] * v.1);

    // A turn and a flip, chosen by the day. Both have 0/±1 entries, so every
    // product and every image is a whole lattice point -- and a rotation and a
    // reflection never commute, which is exactly what makes round 2 honest.
    let turn_left = s.coin();
    let rot: [i64; 4] = if turn_left { [0, -1, 1, 0] } else { [0, 1, -1, 0] };
    let rot_name = if turn_left { "a quarter turn left" } else { "a quarter turn right" };
    let flip_x = s.coin();
    let flip: [i64; 4] = if flip_x { [-1, 0, 0, 1] } else { [1, 0, 0, -1] };
    let flip_name = if flip_x { "a flip left-to-right" } else { "a flip top-to-bottom" };

    // A vector off both axes, each coordinate at least two from zero. That
    // keeps its digits clear of the "(1, 0)" round 3 asks about -- so the two
    // can never read as the same question -- and keeps every landing inside a
    // small picture. Both coordinates non-zero also guarantees AB v and BA v
    // actually differ, which is the whole of round 2.
    let v = (s.pick(&[-3i64, -2, 2, 3]), s.pick(&[-3i64, -2, 2, 3]));
    let bv = apply(flip, v); // B first
    let abv = apply(rot, bv); // then A
    let span = ([v.0, v.1, bv.0, bv.1, abv.0, abv.1].iter().map(|c| c.abs()).max().unwrap() + 1)
        .max(4) as f64;

    // The composition, drawn as two hops: v, then where B puts it, then where
    // A puts that. The same picture serves the concept round and the compute
    // round, which is fair -- they are two questions about one motion.
    let scene = Visual::Plane {
        span,
        arrows: vec![
            Arrow {
                from: (0.0, 0.0),
                to: (v.0 as f64, v.1 as f64),
                label: format!("v = {}", vec2(v.0 as f64, v.1 as f64)),
                tone: Tone::Subject,
            },
            Arrow {
                from: (0.0, 0.0),
                to: (bv.0 as f64, bv.1 as f64),
                label: "after B".into(),
                tone: Tone::Other,
            },
            Arrow {
                from: (0.0, 0.0),
                to: (abv.0 as f64, abv.1 as f64),
                label: "after A".into(),
                tone: Tone::Key,
            },
        ],
        dots: vec![],
        fill: vec![],
    };

    let mut rounds = Vec::new();

    // Which one acts first. The single most common thing people get backwards,
    // so it comes before any arithmetic.
    rounds.push(Round::worded(
        s,
        "To work out A B applied to a vector, which matrix acts on the vector first?"
            .to_string(),
        Some(scene.clone()),
        "B — the one on the right, nearest the vector",
        &[
            "A — the one on the left",
            "neither; A B and B A are the same",
            "both at once, then you add the two results",
        ],
        "The right-hand one. (A B)v means A(B v): B acts first and hands its result to A, \
         exactly the way f(g(x)) feeds g's output into f. Matrix products read right to \
         left, and reading them left to right is the commonest slip there is — follow the \
         picture, v goes to 'after B' and only then to 'after A'.",
    ));

    // Carry it through to a number. Two hops, visibly, not one leap.
    let candidates = [
        apply(flip, apply(rot, v)), // did A first by mistake
        bv,                         // stopped after B
        apply(rot, v),              // did A only, forgot B
        (-abv.0, -abv.1),           // a sign slip
        (abv.1, abv.0),             // coordinates swapped
    ];
    let right_s = vec2(abv.0 as f64, abv.1 as f64);
    let mut wrong_s: Vec<String> = Vec::new();
    for &(a, b) in &candidates {
        let t = vec2(a as f64, b as f64);
        if t != right_s && !wrong_s.contains(&t) {
            wrong_s.push(t);
        }
        if wrong_s.len() == 3 {
            break;
        }
    }
    let wrong_ref: Vec<&str> = wrong_s.iter().map(|x| x.as_str()).collect();
    rounds.push(Round::worded(
        s,
        format!(
            "Take v = {}. Apply {flip_name} (call it B), then {rot_name} (call it A). \
             Where does v land?",
            vec2(v.0 as f64, v.1 as f64)
        ),
        Some(scene.clone()),
        right_s.clone(),
        &wrong_ref,
        format!(
            "{right_s}. Do it in two hops: B sends v to {}, then A sends that to {right_s}. \
             That is (A B)v = A(B v), the matrix nearest the vector going first. Multiplying \
             the two matrices into one just bottles those two hops into a single motion you \
             can reuse without redoing them.",
            vec2(bv.0 as f64, bv.1 as f64)
        ),
    ));

    // Order matters. The same two moves, swapped, land somewhere else.
    let ba = apply(flip, apply(rot, v)); // flip after rot = B A applied to v
    rounds.push(Round::worded(
        s,
        format!(
            "You just did {flip_name} then {rot_name} and landed on {}. Do them the other \
             way round — {rot_name} first, then {flip_name}. Same place?",
            vec2(abv.0 as f64, abv.1 as f64)
        ),
        None,
        "no — you land somewhere else; the order matters",
        &[
            "yes — matrix multiplication always commutes",
            "yes, because these two happen to commute",
            "the length changes but not the direction",
        ],
        format!(
            "No. The other order lands on {} instead of {}. A B and B A are different \
             motions in general: a turn-then-flip is not a flip-then-turn, and you can feel \
             it with your hand. That is why the side you multiply a matrix on is never a \
             free choice, and why 'A B = B A' is a thing to prove, not to assume.",
            vec2(ba.0 as f64, ba.1 as f64),
            vec2(abv.0 as f64, abv.1 as f64)
        ),
    ));

    // Where the numbers in a matrix come from: the images of the basis arrows.
    let e_img = apply(rot, (1, 0));
    let col_right = vec2(e_img.0 as f64, e_img.1 as f64);
    let col_cands = [(-e_img.0, -e_img.1), (1, 0), (e_img.1, e_img.0), (0, 0)];
    let mut col_wrong: Vec<String> = Vec::new();
    for &(a, b) in &col_cands {
        let t = vec2(a as f64, b as f64);
        if t != col_right && !col_wrong.contains(&t) {
            col_wrong.push(t);
        }
        if col_wrong.len() == 3 {
            break;
        }
    }
    let col_ref: Vec<&str> = col_wrong.iter().map(|x| x.as_str()).collect();
    rounds.push(Round::worded(
        s,
        format!("Where does {rot_name} send the arrow (1, 0)?"),
        Some(Visual::Plane {
            span: 2.0,
            arrows: vec![
                Arrow {
                    from: (0.0, 0.0),
                    to: (1.0, 0.0),
                    label: "(1, 0)".into(),
                    tone: Tone::Subject,
                },
                Arrow {
                    from: (0.0, 0.0),
                    to: (e_img.0 as f64, e_img.1 as f64),
                    label: col_right.clone(),
                    tone: Tone::Key,
                },
            ],
            dots: vec![],
            fill: vec![],
        }),
        col_right.clone(),
        &col_ref,
        format!(
            "{col_right}. The columns of a matrix are nothing but where it sends the basis \
             arrows: {rot_name} takes (1, 0) to {col_right}, so that pair IS its first \
             column, and where it takes (0, 1) is the second. Build a matrix by asking where \
             the two unit arrows go — the row-times-column rule is just reading those answers \
             back off."
        ),
    ));

    // The one case that does commute, and why — a bridge to the complex lesson.
    rounds.push(Round::worded(
        s,
        "Do a quarter turn, then another quarter turn the same way. What single motion is \
         that?"
            .to_string(),
        None,
        "a half turn",
        &["a full turn, back to the start", "no turn at all", "still just a quarter turn"],
        "A half turn. Composing rotations ADDS their angles, so 90° then 90° is 180° — the \
         matrix [[−1, 0], [0, −1]], which is −1 times the identity. That is i² = −1 from the \
         complex-number lesson wearing matrix clothes. Rotations are the exception that does \
         commute, precisely because adding angles does not care about order; the moment a \
         flip joins in, order starts to matter again.",
    ));

    // The mechanical rule, shown to be the same thing coordinate by coordinate.
    let (a, b, c, d) = (s.between(1, 3), s.between(1, 3), s.between(1, 3), s.between(1, 3));
    let tl = a * c + b * d;
    rounds.push(Round::numeric(
        s,
        format!(
            "The top-left entry of a product A B is the first ROW of A dotted with the first \
             COLUMN of B. If A's first row is ({a}, {b}) and B's first column is ({c}, {d}), \
             what is that entry?"
        ),
        None,
        tl,
        &[a * c, b * d, a * d + b * c],
        format!(
            "{tl}. ({a})({c}) + ({b})({d}) = {tl}. That multiply-and-add is the whole \
             row-times-column rule, and it is not arbitrary: it is the first coordinate of \
             where B's basis arrow ends up after A has acted. Each of the four entries of \
             A B is one such dot product — four coordinates of two landing points, nothing \
             more."
        ),
    ));

    Lesson {
        slug: "matrix-composition".into(),
        title: "Multiplying matrices is doing one after another".into(),
        hook: "Row times column is a ritual with the meaning rubbed off. Here it is: one \
               motion, then another."
            .into(),
        idea: vec![
            "A matrix is a way of moving the plane — the eigenvector and determinant lessons \
             both leaned on that. Multiply two of them and you get the single move that does \
             one and then the other. That is all matrix multiplication is: composition, the \
             same word as f(g(x)) — the neighbour you already met in school as 'a function of \
             a function'."
                .into(),
            "That is also where the strange rule comes from. Arthur Cayley, in his 1858 \
             Memoir on the Theory of Matrices, DEFINED the product this way on purpose: he \
             wanted 'do B, then A' to come out as a single matrix, and the row-times-column \
             drill is simply what you must do to make the two agree. The rule was \
             reverse-engineered from composition, not the other way round."
                .into(),
            "And it reads the same backwards way. A B applied to a vector means A(B v): the \
             matrix on the RIGHT, nearest the vector, acts first. Writing it the other way is \
             the commonest slip there is, and it is not harmless, because order changes the \
             answer."
                .into(),
            "A quarter turn then a flip does not land where a flip then a quarter turn does: \
             A B ≠ B A. Turns among themselves are the one well-behaved exception, because \
             composing rotations simply adds their angles and addition does not care which \
             came first."
                .into(),
            "The row-times-column drill falls straight out of this. The columns of a matrix \
             are where it sends the unit arrows (1, 0) and (0, 1); to compose, follow each \
             arrow through B and then through A, and each coordinate of each landing is one \
             row dotted with one column. The ritual is bookkeeping for 'where do the basis \
             arrows go'."
                .into(),
        ],
        rounds,
        takeaway: "A B means do B, then A. The product's columns are where the basis arrows \
                   end up — and because order changes that, A B and B A are usually different."
            .into(),
    }
}

/// The bell curve, met as a counting problem rather than a formula with a π in
/// it. Flip n coins: every one of the 2^n head-and-tail sequences is equally
/// likely, but the NUMBER of heads is not, because many sequences share a count
/// and the middle counts have the most. Those pile sizes are the binomial row
/// 1, 4, 6, 4, 1 — a tent that smooths into the normal distribution as n grows.
///
/// Whole numbers throughout: the bars are counts of arrangements, not
/// probabilities, so nothing on the page is a decimal. The point to land is
/// that heights, exam marks and measurement errors are bells for the SAME
/// reason the piles are — there are vastly more ways for many small independent
/// pushes to cancel near the middle than to line up at an extreme. That is the
/// central limit theorem with the mystery taken out, and it is pure counting.
fn bell_curve(s: &mut Seed) -> Lesson {
    // Four coins or six. Both give a clear tent with small whole-number bars;
    // six is a touch smoother, four a touch starker. Fixed per day, like every
    // other choice here, so a named date replays exactly.
    let n: usize = s.pick(&[4usize, 6]);
    let total: i64 = 1i64 << n; // 2^n sequences, all equally likely
    let mid = n / 2;

    // Pascal's triangle, one row at a time. Row n is the count of sequences
    // with 0, 1, ... n heads, and it is symmetric because heads and tails are
    // interchangeable.
    let row: Vec<i64> = {
        let mut r = vec![1i64];
        for _ in 0..n {
            let mut next = vec![1i64];
            for w in r.windows(2) {
                next.push(w[0] + w[1]);
            }
            next.push(1);
            r = next;
        }
        r
    };
    let peak = row[mid];
    let row_str = row.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", ");

    // The row as bars, with one count lit so the eye lands where the round is
    // asking. A count of heads reads as a label; the bar's height is how many
    // orders produce it, which is the whole figure.
    let bell = |hi: usize| -> Visual {
        Visual::Bars {
            bars: row
                .iter()
                .enumerate()
                .map(|(k, &c)| Bar {
                    label: if k == 1 { "1 head".to_string() } else { format!("{k} heads") },
                    value: c as f64,
                    tone: if k == hi { Tone::Key } else { Tone::Subject },
                })
                .collect(),
        }
    };

    let mut rounds = Vec::new();

    // 1. The hump. Why is the middle the tallest bar?
    rounds.push(Round::numeric(
        s,
        format!("Flip {n} coins. Of the {total} equally likely results, how many show exactly {mid} heads?"),
        Some(bell(mid)),
        peak,
        &[total / (n as i64 + 1), row[mid - 1], mid as i64],
        format!(
            "{peak}. There are {peak} different orders that give exactly {mid} heads \u{2014} \
             more than for any other count, which is why that bar is the tallest. The number \
             of heads is not equally likely even though each individual sequence is: the \
             middle simply has the most sequences landing in it."
        ),
    ));

    // 2. The extreme. One way, and that is the point.
    rounds.push(Round::numeric(
        s,
        format!("How many of those {total} results are all {n} heads?"),
        Some(bell(n)),
        1,
        &[n as i64, 2, mid as i64 + 1],
        format!(
            "Exactly one: the single sequence with every coin a head. All-heads is rare not \
             because anything forbids it but because there is precisely ONE order that \
             produces it, against {peak} for the middle. Rarity at the edges is a fact about \
             counting arrangements, nothing more."
        ),
    ));

    // 3. Most likely, in words -- and the trap that "equally likely" hides.
    rounds.push(Round::worded(
        s,
        "What is the most likely number of heads?",
        Some(bell(mid)),
        format!("{mid} heads"),
        &[&format!("{n} heads"), "0 heads", "they are all equally likely"],
        format!(
            "{mid} heads \u{2014} the tallest bar, dead centre. 'All equally likely' is the \
             trap: each SEQUENCE is equally likely, but the number of heads is not, because \
             {mid} heads can be reached {peak} ways and {n} heads only one. Equal odds per \
             sequence become very unequal odds per count."
        ),
    ));

    // 4. Symmetry. One head is as likely as (n-1) heads.
    rounds.push(Round::numeric(
        s,
        "Getting 1 head is exactly as likely as getting how many heads?",
        Some(bell(1)),
        n as i64 - 1,
        &[1, n as i64, mid as i64],
        format!(
            "{} heads. The picture is a mirror: the bar for 1 head is the same height as the \
             bar for {} heads, because picking which 1 of {n} coins is the head is the same \
             count as picking which 1 is the tail. Heads and tails are interchangeable, so \
             the shape is symmetric about its middle.",
            n - 1,
            n - 1
        ),
    ));

    // 5. How many sequences in all -- the 2^n that the bars are sorted from.
    rounds.push(Round::numeric(
        s,
        format!("How many equally likely sequences are there in all, from {n} coins?"),
        Some(bell(mid)),
        total,
        &[total / 2, 2 * n as i64, n as i64 + 1],
        format!(
            "2 to the power {n} = {total}. Each extra coin doubles the count of sequences \u{2014} \
             2, then 4, then 8 \u{2014} and every one of the {total} is equally likely. The bell \
             is just those {total} sequences sorted into piles by their number of heads: the \
             pile sizes {row_str} are the bar heights."
        ),
    ));

    // 6. The payoff: why heights and errors are bells too.
    rounds.push(Round::worded(
        s,
        "Add up many independent coin flips \u{2014} or dice, or small measurement errors \u{2014} \
         and the totals pile into a bell. Why?",
        Some(bell(mid)),
        "because far more ways land near the middle than at the extremes",
        &[
            "because a law of nature prefers the middle, with no deeper reason",
            "because each flip is secretly biased toward the average",
            "because the flips quietly influence one another",
        ],
        format!(
            "Because the middle can be reached in overwhelmingly more ways: {peak} against 1 \
             here, and the gap explodes as you add more coins. Nothing coordinates the flips \
             and nothing is biased \u{2014} it is pure counting. That is the central limit \
             theorem in a sentence: a sum of many small independent things is a bell because \
             the middle is where the combinations crowd."
        ),
    ));

    Lesson {
        slug: "bell-curve".into(),
        title: "The bell curve is a counting shape".into(),
        hook: "Why heights, exam marks and errors are all the same curve \u{2014} and it has \
               nothing to do with π."
            .into(),
        idea: vec![
            format!(
                "Flip a coin {n} times and write the heads and tails in order. There are \
                 {total} such sequences and every one is equally likely \u{2014} HHHH is exactly \
                 as likely as HTHT. That part surprises nobody."
            ),
            format!(
                "But the NUMBER of heads is a different story. There is one way to get zero \
                 heads and one to get all {n}, while there are {peak} ways to get {mid}. Sort \
                 the {total} sequences into piles by head count and the pile sizes are \
                 {row_str} \u{2014} thin at the ends, fat in the middle."
            ),
            "Those pile sizes are the bars, and that tent is the bell curve in miniature. Add \
             more coins and it grows smoother and rounder, and in the limit it is exactly the \
             normal distribution \u{2014} the same curve that fits heights, exam marks and \
             measurement errors."
                .into(),
            "That limit is not a modern computer's discovery. Abraham de Moivre found it in \
             1733 from this very question \u{2014} coin after coin \u{2014} and wrote down the \
             bell as the shape the piles approach. Gauss later reached for the same curve to \
             model the errors in his astronomy, which is why it carries his name; and its \
             close neighbour is Pascal's triangle, whose rows ARE these pile sizes before you \
             smooth them."
                .into(),
            "And the punchline: those are bells for the SAME reason the piles are. Each is a \
             sum of many small independent pushes, and there are vastly more ways for the \
             pushes to cancel out near the middle than to all line up at an extreme. The bell \
             is not a law handed down \u{2014} it is counting."
                .into(),
        ],
        rounds,
        takeaway: "A bell is where the combinations crowd: sums of many small independent \
                   things cluster in the middle because that is where the most arrangements \
                   are."
            .into(),
    }
}

/// Gradient descent -- finding the bottom of a valley by feeling the slope and
/// stepping downhill, with no formula for where the bottom is.
///
/// The object is the one move a learning machine makes billions of times: read
/// the slope under your feet, take a step proportional to it, repeat. The
/// whole-number trick is a quarter-of-the-slope step on the bowl `x^2`, which
/// sends every position to half of itself -- so the ball visits 16, 8, 4, 2, 1,
/// the gaps halving as the ground flattens. The shrinking step is not a tweak
/// anybody added: it falls out of the slope going to zero at the bottom, and it
/// is why the method settles instead of rattling.
fn gradient_descent(s: &mut Seed) -> Lesson {
    // Fixed per day so a named date replays exactly. Both starts halve cleanly.
    let start = s.pick(&[16i64, 32]);
    let p = |k: u32| start >> k; // the ball's position after k steps: start / 2^k

    // The descent as a number line: the bottom at zero, and the ball's landings
    // bunching up towards it as the steps shrink. `last` labels the final mark,
    // so one round can hide it behind a "?" while the others name it.
    let descent = |last: String| -> Visual {
        let mut marks = vec![Mark { at: 0.0, label: "bottom".into(), tone: Tone::Quiet }];
        for k in 0..4u32 {
            marks.push(Mark { at: p(k) as f64, label: p(k).to_string(), tone: Tone::Subject });
        }
        marks.push(Mark { at: p(4) as f64, label: last, tone: Tone::Key });
        Visual::Line { from: -2.0, to: (start + 2) as f64, step: 1.0, marks }
    };

    let mut rounds = Vec::new();

    // 1. Which way is downhill -- the sign of the slope, read as a direction.
    rounds.push(Round::worded(
        s,
        format!("The ball rests at {start} on the bowl y = x squared, whose bottom is 0. Which way does the slope send it?"),
        Some(Visual::Line {
            from: -2.0,
            to: (start + 2) as f64,
            step: 1.0,
            marks: vec![
                Mark { at: start as f64, label: "ball".into(), tone: Tone::Subject },
                Mark { at: 0.0, label: "bottom".into(), tone: Tone::Key },
            ],
        }),
        "left, towards the bottom",
        &["right, away from the bottom", "neither -- it stays put"],
        "Left. On the right-hand wall of the bowl the ground climbs to the right, so the slope \
         is positive and downhill is the other way. Gradient descent always steps AGAINST the \
         slope -- that minus sign is the whole idea, and it is what carries the ball towards \
         the bottom whichever side it starts on."
            .to_string(),
    ));

    // 2. The step is a quarter of the slope, so it is big where the bowl is steep.
    rounds.push(Round::numeric(
        s,
        format!(
            "Each step is a quarter of the slope under the ball. At {} the slope is {}. How far does it step?",
            p(1),
            2 * p(1)
        ),
        Some(descent(p(4).to_string())),
        p(2),
        &[p(1), p(3), start],
        format!(
            "A quarter of {} is {}. The step is tied to the slope, so where the bowl is steep \
             the ball takes a long stride and where it flattens it takes a short one. That one \
             rule -- step proportional to slope -- is the entire method, and it is why the ball \
             slows down all by itself as it arrives.",
            2 * p(1),
            p(2)
        ),
    ));

    // 3. The sequence, and that it approaches without arriving.
    rounds.push(Round::numeric(
        s,
        format!("Starting at {start}, the ball lands on {}, then {}, then {}. Where next?", p(1), p(2), p(3)),
        Some(descent("?".into())),
        p(4),
        &[0, p(3), p(3) + 1],
        format!(
            "{}. Each step is half the distance still to go, so every landing is halfway to the \
             bottom from the last: {}, {}, {}, {}. The ball closes in on 0 by ever-smaller \
             steps -- it never lands exactly on it, it just gets close enough to stop mattering.",
            p(4),
            p(1),
            p(2),
            p(3),
            p(4)
        ),
    ));

    // 4. Why it settles rather than overshoots -- the slope vanishing at the bottom.
    rounds.push(Round::worded(
        s,
        "As the ball closes in on the bottom, the steps it takes...",
        Some(descent(p(4).to_string())),
        "get smaller, because the slope is flattening",
        &["get bigger, because it is picking up speed", "stay exactly the same size"],
        "They shrink. The step is a quarter of the slope, and the slope of a bowl flattens to \
         nothing at the very bottom -- so the nearer the ball gets, the gentler its steps, and \
         it eases to a halt instead of shooting past. Nobody told it to slow down; the \
         vanishing slope does that for free."
            .to_string(),
    ));

    // 5. Overshoot -- the one knob that has to be right.
    rounds.push(Round::worded(
        s,
        "Now make each step the WHOLE slope, not a quarter. What happens?",
        Some(Visual::Line {
            from: -(start + 2) as f64,
            to: (start + 2) as f64,
            step: 1.0,
            marks: vec![
                Mark { at: start as f64, label: start.to_string(), tone: Tone::Subject },
                Mark { at: -start as f64, label: format!("-{start}"), tone: Tone::Other },
                Mark { at: 0.0, label: "bottom".into(), tone: Tone::Key },
            ],
        }),
        format!("it jumps clean over the bottom to -{start} and bounces for ever"),
        &["it lands right on the bottom in one go", "it slows down just the same"],
        format!(
            "It overshoots. A full-slope step from {start} is {}, which lands on -{start} -- the \
             same distance from the bottom, on the far wall -- and the next step throws it \
             straight back to {start}. Too big a step does not merely slow the arrival, it \
             destroys it. The size of the step, the 'learning rate', is the one knob that has \
             to be set with care.",
            2 * start
        ),
    ));

    // 6. The payoff: this is how a model learns.
    rounds.push(Round::worded(
        s,
        "A model learning from data has no formula for its best settings -- millions of numbers. How does it find them?",
        Some(descent(p(4).to_string())),
        "it reads the slope of its error and steps downhill, over and over",
        &[
            "it tries every possible combination and keeps the best",
            "it solves one equation and reads off the answer",
        ],
        "It rolls downhill. There is no formula to solve, so a neural network does exactly what \
         you just did by hand: measure the slope of its error, take a step against it, and \
         repeat -- billions of times, across millions of dimensions instead of this one. \
         Gradient descent is the engine underneath essentially all of modern machine learning."
            .to_string(),
    ));

    Lesson {
        slug: "gradient-descent".into(),
        title: "Rolling downhill".into(),
        hook: "How a machine finds the bottom of a valley it has no map of -- the same way water does."
            .into(),
        idea: vec![
            "To find the lowest point of a valley you do not need a map of it. Stand on the \
             slope, feel which way is downhill, and take a step -- a long one where it is steep, \
             a short one where it is gentle. Then do it again. That is gradient descent, and it \
             is almost embarrassingly simple."
                .into(),
            "The slope you feel is the neighbour you already know: the derivative. Where the \
             derivative is zero the ground is flat, which is where valleys sit -- so hunting \
             the bottom is hunting a zero of the slope. Augustin-Louis Cauchy wrote the method \
             down in 1847, to solve astronomy equations too tangled to attack head-on, and it \
             sat as a minor trick for a century until a machine that had to tune millions of \
             knobs at once gave it the only job big enough to need it."
                .into(),
            "The cleverness is that the step is tied to the slope. Far from the bottom the \
             ground is steep, so the strides are long and progress is quick; near the bottom it \
             flattens, the strides shorten on their own, and the ball eases to a stop instead of \
             overshooting. On the bowl here each step is a quarter of the slope, which sends 16 \
             to 8 to 4 to 2 -- halving the distance left every time."
                .into(),
            "Get the step size wrong, though, and it falls apart: too big, and the ball leaps \
             clean over the bottom and climbs the far wall, further out with every bounce. The \
             single number that sets the step -- the 'learning rate' -- is the one knob that has \
             to be chosen with care."
                .into(),
            "And this is no toy. A neural network has no formula for its best settings, only \
             millions of knobs and a measure of how wrong it currently is. It finds the bottom \
             the one way left open to it: read the slope of that error, step downhill, repeat. \
             What you can do by hand on a single bowl is the whole engine of machine learning, \
             run in millions of dimensions at once."
                .into(),
        ],
        rounds,
        takeaway: "To minimise something you cannot solve, follow its slope downhill in steps \
                   proportional to the steepness. The steps shrink to nothing as you near the \
                   bottom -- unless they are too big, in which case you never arrive at all."
            .into(),
    }
}

/// Triangular numbers: why 1 + 2 + ... + n is n(n+1)/2, met as the pairing trick
/// rather than a formula handed down. The first grown-up lesson from the
/// "sequences and series" corner the pool was missing, and it carries a proof in
/// one sentence -- fold the row and every pair makes the same total -- which is
/// as much the "geometry and proof" gap as the series one.
///
/// The figure is the sum made visible: a staircase of bars 1, 2, ..., n, whose
/// total length IS the answer. The Bars renderer draws at most eight, so n stays
/// in 4..=8 -- which also keeps the answer a tidy whole number and the staircase
/// readable rather than a smear.
///
/// The neighbour named is the plain average, the same one `expected_value`
/// leans on: the mean of 1..n is the middle value (n+1)/2, and a sum is just the
/// average times how many there are. It also reaches forward to `big_o` -- the
/// same n(n+1)/2 is how many times a `for i { for j < i }` double loop runs, the
/// triangle of work behind an O(n^2) -- and to `bell_curve`, since these are the
/// second diagonal of Pascal's triangle.
/// Pythagoras' theorem, met as a statement about AREAS rather than a formula to
/// plug numbers into -- the square drawn on the longest side of a right triangle
/// has exactly the same area as the two squares on the shorter sides added. It
/// is the grown-up track's first piece of geometry and its first proof, and it
/// fills a gap the pool had: all algebra, calculus and probability, no shape.
///
/// The figure is the right triangle itself, drawn on squared paper with the two
/// legs along the grid and the hypotenuse across them, the right angle shaded.
/// Every round uses an integer Pythagorean triple -- (3,4,5), (5,12,13) and
/// their kin -- so the slope comes out whole and the answer can be checked in
/// the head, which is the whole track's rule.
///
/// The neighbour named is the dot product, already a lesson: the length of a
/// vector is the square root of the vector dotted with itself, so |v|^2 = v . v
/// is Pythagoras wearing algebra's clothes. Where it reaches: it is not really
/// about triangles at all but about DISTANCE -- the straight-line distance
/// between two points is the hypotenuse of the triangle their coordinates make,
/// so the distance formula IS this theorem, and it is how a screen, a map or a
/// physics engine measures how far anything is from anything.
fn pythagoras(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Integer triples, deal five distinct ones from one shuffle so no two rounds
    // draw the same triangle or share an answer. Legs are kept to sixteen so the
    // triangle fills the grid without the span running away. Each is a genuine
    // right triangle: 3^2 + 4^2 = 5^2 and so on.
    let pool: [(i64, i64, i64); 6] =
        [(3, 4, 5), (6, 8, 10), (9, 12, 15), (5, 12, 13), (8, 15, 17), (12, 16, 20)];
    let deal = s.order(pool.len());
    // The right triangle: horizontal leg `a`, vertical leg `b`, hypotenuse
    // across. The shaded fill is the triangle itself, so the figure reads as a
    // shape with an area and not just three lines.
    let tri = |a: i64, b: i64, al: String, bl: String, cl: String, ct: Tone| Visual::Plane {
        span: (a.max(b) as f64) + 1.0,
        arrows: vec![
            Arrow { from: (0.0, 0.0), to: (a as f64, 0.0), label: al, tone: Tone::Subject },
            Arrow { from: (a as f64, 0.0), to: (a as f64, b as f64), label: bl, tone: Tone::Other },
            Arrow { from: (0.0, 0.0), to: (a as f64, b as f64), label: cl, tone: ct },
        ],
        dots: vec![],
        fill: vec![
            Dot { at: (0.0, 0.0), label: String::new(), tone: Tone::Quiet },
            Dot { at: (a as f64, 0.0), label: String::new(), tone: Tone::Quiet },
            Dot { at: (a as f64, b as f64), label: String::new(), tone: Tone::Quiet },
        ],
    };
    for i in 0..5 {
        let (a, b, c) = pool[deal[i]];
        let (a2, b2, c2) = (a * a, b * b, c * c);
        match i {
            // The square on the slope, as an area -- the theorem said straight.
            2 => rounds.push(Round::numeric(
                s,
                format!("The squares on the sides are {a2} and {b2}. The square on the slope?"),
                Some(tri(a, b, format!("{a}"), format!("{b}"), "?".into(), Tone::Key)),
                c2,
                // Squaring the sum of the sides instead of summing the squares;
                // mistaking the slope's LENGTH for its square; and one off.
                &[(a + b) * (a + b), c, c2 + 1],
                format!(
                    "{c2}. That IS the theorem: the square on the longest side equals the two \
                     squares on the other sides added, so {a2} + {b2} = {c2}. Not the sides \
                     added and squared -- {a} + {b} all squared would be {}, which double-counts \
                     the corner. It is the AREAS that add, which is why the picture is squares \
                     and not just lengths.",
                    (a + b) * (a + b)
                ),
            )),
            // A missing leg: the theorem run backwards, which is subtraction.
            3 => rounds.push(Round::numeric(
                s,
                format!("The slope is {c} and one side is {a}. The other side?"),
                Some(tri(a, b, format!("{a}"), "?".into(), format!("{c}"), Tone::Subject)),
                b,
                // Subtracting the sides instead of the squares -- the commonest
                // slip -- then the known side, then one off.
                &[c - a, a, b + 1],
                format!(
                    "{b}. Run it backwards: the square on the slope is {c2}, take off the square \
                     on the known side, {a2}, and {c2} - {a2} = {b2} is left -- so the side is \
                     the root of {b2}, which is {b}. Note it is NOT {c} - {a} = {}; you take the \
                     squares away from each other, never the sides. Lengths do not subtract that \
                     way, areas do.",
                    c - a
                ),
            )),
            // Distance between two points -- the theorem's real job, recast in
            // coordinates, which is the bridge to everything it is used for.
            4 => rounds.push(Round::numeric(
                s,
                format!("A point is {a} across and {b} up. How far away is it?"),
                Some(Visual::Plane {
                    span: (a.max(b) as f64) + 1.0,
                    arrows: vec![
                        Arrow { from: (0.0, 0.0), to: (a as f64, 0.0), label: format!("{a}"), tone: Tone::Subject },
                        Arrow { from: (a as f64, 0.0), to: (a as f64, b as f64), label: format!("{b}"), tone: Tone::Other },
                        Arrow { from: (0.0, 0.0), to: (a as f64, b as f64), label: "?".into(), tone: Tone::Key },
                    ],
                    dots: vec![Dot { at: (a as f64, b as f64), label: format!("({a}, {b})"), tone: Tone::Key }],
                    fill: vec![],
                }),
                c,
                // Adding the two moves as if the path were straight along the
                // grid; the longer leg alone; one off.
                &[a + b, b, c + 1],
                format!(
                    "{c}. Going {a} across and {b} up makes a right triangle whose slope is the \
                     straight-line distance, so it is {c} -- not {} as the crow would have to \
                     fly if it followed the streets. This is the distance formula exactly: the \
                     distance between two points is the square root of the across-gap squared \
                     plus the up-gap squared. Pythagoras is really a statement about how far \
                     apart things are.",
                    a + b
                ),
            )),
            // The hypotenuse from the two legs -- the plain forward question.
            _ => rounds.push(Round::numeric(
                s,
                format!("The two sides are {a} and {b}. How long is the slope?"),
                Some(tri(a, b, format!("{a}"), format!("{b}"), "?".into(), Tone::Key)),
                c,
                // Adding the legs -- the mistake the whole theorem exists to
                // correct -- the longer leg, and one off.
                &[a + b, b, c + 1],
                format!(
                    "{c}. The slope is never the two sides added: {a} + {b} would be {}, and the \
                     slope is shorter than going along both sides. Square each side and add -- \
                     {a2} + {b2} = {c2} -- then take the square root, and {c2} is {c} squared, so \
                     the slope is {c}. Squaring is what stops you being able to just add the \
                     lengths.",
                    a + b
                ),
            )),
        }
    }
    Lesson {
        slug: "pythagoras".into(),
        title: "The square on the slope".into(),
        hook: "a^2 + b^2 = c^2 is not a formula to plug into -- it is three squares, and \
               two of them fill the third."
            .into(),
        idea: vec![
            "Start with the picture, because the picture is the theorem. Take a right-angled \
             triangle -- one corner a perfect square corner -- and draw a square outwards on \
             each of its three sides. Pythagoras' theorem says the big square, the one on the \
             longest side, has exactly the same area as the other two squares added together. \
             That is all it says. The famous a^2 + b^2 = c^2 is just that sentence written \
             short: a^2 is the area of the square on side a, and the areas add."
                .into(),
            "It is one of the oldest things in mathematics. It carries the name of Pythagoras \
             and his school, around 550 BC, but the Babylonians had tables of these triangles \
             a thousand years earlier, and Egyptian rope-stretchers made a right angle on \
             purpose by knotting a loop into twelve equal parts and pulling it taut as a \
             3-4-5 triangle. People knew the 3-4-5 fact as a building trick long before anyone \
             proved it held for every right triangle."
                .into(),
            "Why learn it, honestly? Because it is what distance IS. The theorem looks like a \
             fact about triangles, but its real content is that the two directions you can \
             move -- across and up -- combine into a single straight-line distance, and it \
             tells you exactly how. Every time something has to know how far apart two points \
             are, this is the machine underneath, and there is no cheaper or more honest way \
             to get a straight-line distance out of sideways and upways amounts."
                .into(),
            "So where it turns up is: everywhere there are coordinates. The distance between \
             two points on a map or a screen is the square root of the across-gap squared plus \
             the up-gap squared -- the distance formula, which is this theorem with the \
             triangle's corner slid to one of the points. The length of a vector is the same \
             sum under a root. The neighbour you may already know is the dot product: the \
             length of a vector v is the square root of v dotted with itself, so |v|^2 = v . v \
             is Pythagoras in disguise, and the two lessons are one idea. Add a third squared \
             term and it measures distance in 3D space, which is how a game or a physics engine \
             knows how far your character is from a wall."
                .into(),
            "And there is a proof you can see in one glance, which is worth more than the \
             formula. Take four copies of the triangle and pack them into a big square with \
             the slopes facing inward: the hole left in the middle is a square on the slope, \
             area c^2. Now slide the same four triangles into the corners instead, and the \
             empty space splits into two squares, one of area a^2 and one of area b^2. Same \
             big square, same four triangles removed, so the leftover area has not changed -- \
             c^2 where it was one hole, a^2 + b^2 where it was two. That is not a calculation; \
             it is just noticing that moving the pieces did not change what was left."
                .into(),
        ],
        rounds,
        takeaway: "Draw squares on the three sides of a right triangle and the two smaller \
                   ones fill the largest: a^2 + b^2 = c^2. Read as areas it is a theorem about \
                   distance -- the straight-line gap between two points -- and it is the same \
                   fact as |v|^2 = v . v."
            .into(),
    }
}

fn triangular_numbers(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    // Distinct row-counts from one shuffle, so no two rounds sum the same
    // staircase or share an answer. Capped at eight because the Bars renderer
    // draws no more, and started at four so the pairing has something to pair.
    // See `Seed::spread`.
    let ns = s.spread(4, 8, 5);
    for &n in ns.iter() {
        let total = n * (n + 1) / 2;
        // The staircase: a bar of each height 1..=n, so the figure's whole
        // length is the sum being asked for and can be read off by eye.
        let bars = (1..=n)
            .map(|k| Bar { label: k.to_string(), value: k as f64, tone: Tone::Subject })
            .collect();
        rounds.push(Round::numeric(
            s,
            format!("1 + 2 + ... + {n} = ?"),
            Some(Visual::Bars { bars }),
            total,
            // `n * (n + 1)` forgot to halve -- the commonest slip, and the whole
            // point of the pairing. `n * n` is the square somebody reaches for
            // when they half-remember "n-something". Both stay clear of the
            // answer for every n in range.
            &[n * (n + 1), n * n],
            format!(
                "{total}. Do not add them one at a time -- fold the row. Pair the 1 with the \
                 {n}, the 2 with the {}, and so on inward: every pair sums to {}, and there \
                 are {n} numbers, so {} pairs. That is {} \u{00d7} {} = {} counted as {n} \
                 lots of {} and halved -- n(n+1)/2. The staircase of bars says the same \
                 thing: tip a second copy upside down on top and the two make a clean \
                 {n}-by-{} rectangle, which is why you halve it.",
                n - 1,
                n + 1,
                n,
                n,
                n + 1,
                n * (n + 1),
                n + 1,
                n + 1
            ),
        ));
    }
    Lesson {
        slug: "triangular-numbers".into(),
        title: "Adding 1 to n, all at once".into(),
        hook: "1 + 2 + ... + 100 in seconds, with no adding -- just fold the row in half.".into(),
        idea: vec![
            "Start with what the number is. Add up the first few counting numbers -- \
             1 + 2 + 3 + 4 = 10 -- and you get a triangular number, so called because \
             that many dots stack into a neat triangle: one on top, then two, then three. \
             The question is how to add the whole row 1 + 2 + ... + n without grinding \
             through it a term at a time."
                .into(),
            "The trick is to fold the row in half. Write 1, 2, 3, ..., n, then pair the \
             smallest with the largest: 1 with n, 2 with (n-1), 3 with (n-2). Every pair \
             adds to the same thing, n+1 -- as one end climbs the other drops to match -- \
             and there are n numbers, so n/2 such pairs. The total is therefore n/2 copies \
             of (n+1), which is the formula n(n+1)/2. It is not a rule to memorise; it is \
             just the pairing, written down."
                .into(),
            "That is also where the story usually starts. The tale -- probably polished in \
             the retelling -- is that a schoolmaster set the ten-year-old Carl Friedrich \
             Gauss to add 1 to 100 to keep him quiet, and he wrote 5050 almost at once: \
             fifty pairs, each making 101. Whether or not it happened quite like that, the \
             pairing is real and it closes the sum for any n in one line."
                .into(),
            "The neighbour you already know is the plain average. The numbers 1 to n are \
             evenly spaced, so their average is just the middle value, (n+1)/2 -- and a sum \
             is nothing but the average times how many there are: (n+1)/2 \u{00d7} n, the \
             same n(n+1)/2. Any evenly spaced run adds up the same way, average times count, \
             which is the whole of what an arithmetic series is. Learn this one and you can \
             add 7 + 10 + 13 + ... just as fast."
                .into(),
            "And it turns up far from sums. It counts handshakes: n people each shake the \
             other n-1 hands, but every shake was counted twice, so there are n(n-1)/2 of \
             them -- a triangular number -- which is also the number of edges joining n dots \
             on a complete graph. It is how many times a double loop 'for i, for j below i' \
             runs, the triangle of work that makes such code O(n^2) -- the big-O lesson's \
             n^2 wearing its exact coefficient. And these same numbers are the second \
             diagonal of Pascal's triangle, so the counting lesson and the bell curve are \
             looking at the same row from a different side."
                .into(),
        ],
        rounds,
        takeaway: "To add an evenly spaced run, pair the ends: each pair is the same total, \
                   so the sum is the average times the count. For 1 to n that is n(n+1)/2 -- \
                   the triangular numbers, which also count handshakes, edges and the work in \
                   a double loop."
            .into(),
    }
}

/// The Fibonacci sequence, met as what it actually is -- a recurrence, a rule
/// that defines each term out of the two before it -- rather than a piece of
/// numerology. The second lesson from the sequences corner, and a deliberate
/// companion to `triangular_numbers`: that one had a closed formula you could
/// jump straight to, this one has none worth using, so the only way forward is
/// to build it up step by step, which is the whole idea of a recurrence.
///
/// The figure is the sequence growing: a staircase of bars showing the first
/// few terms, each visibly the sum of the two to its left, with the next one
/// asked for. The Bars renderer draws at most eight, so the window stays short,
/// which is plenty -- the pattern is clear by the third bar.
///
/// The neighbour named is the golden ratio: divide each term by the one before
/// and the ratios close in on it. Where it reaches: it is the plainest example
/// of a thing defined in terms of itself, the same shape as recursion in code;
/// it falls out of growth that adds a layer each season, which is why it shows
/// in pinecones and sunflowers; and it is the worst case of Euclid's gcd, the
/// input that makes that ancient algorithm take the most steps.
fn fibonacci(s: &mut Seed) -> Lesson {
    // The sequence, far enough to show six terms and ask the seventh.
    let fib = [1i64, 1, 2, 3, 5, 8, 13];
    let mut rounds = Vec::new();
    // Distinct window-lengths from one shuffle, so every round shows a different
    // number of bars and asks for a different term -- no two rounds the same.
    // Two is the shortest window the rule can be stated over (1 and 1), six the
    // most the Bars renderer will draw before the next term. See `Seed::spread`.
    let ks = s.spread(2, 6, 5);
    for &k in ks.iter() {
        let k = k as usize;
        let next = fib[k];
        let last = fib[k - 1];
        // The terms so far, as a growing staircase. The answer is the next step
        // up, which the reader builds by adding the top two bars.
        let bars = fib[..k]
            .iter()
            .map(|&t| Bar { label: t.to_string(), value: t as f64, tone: Tone::Subject })
            .collect();
        rounds.push(Round::numeric(
            s,
            "What is the next number?",
            Some(Visual::Bars { bars }),
            next,
            // `last` took the last term and forgot to add the one before it;
            // `next + last` ran on one step too far. Both are the real slips, and
            // both stay clear of the answer for every window.
            &[last, next + last],
            format!(
                "{next}. Add the last two: {} + {last} = {next}. That is the entire rule -- \
                 every term is the sum of the two before it, and the sequence 1, 1, 2, 3, 5, \
                 8, 13 is nothing but that rule applied over and over. There is no shortcut \
                 formula worth using here; a term only exists once the two beneath it do, \
                 which is exactly what makes this a recurrence -- a rule written in terms of \
                 itself.",
                fib[k - 2]
            ),
        ));
    }
    Lesson {
        slug: "fibonacci".into(),
        title: "Each number is the last two added".into(),
        hook: "1, 1, 2, 3, 5, 8, 13 -- no pattern to spot, just a rule: add the last two."
            .into(),
        idea: vec![
            "Start with the rule, because the rule is the whole thing. Write 1 and 1, then \
             each new number is the sum of the two before it: 1+1 is 2, 1+2 is 3, 2+3 is 5, \
             3+5 is 8, and on -- 1, 1, 2, 3, 5, 8, 13, 21. There is nothing to spot and \
             nothing to memorise; if you know the last two numbers you can always make the \
             next, and that is all there is to it."
                .into(),
            "A rule that defines each step out of the steps before it is called a \
             recurrence, and this is the cleanest example there is. Unlike the triangular \
             numbers, there is no tidy formula you would actually use to leap straight to \
             the hundredth term -- you build it. That is not a weakness; it is the same shape \
             as recursion in a computer program, where a thing is defined by a smaller copy \
             of itself, and meeting it here in seven small numbers makes that idea concrete \
             before it ever looks intimidating."
                .into(),
            "The name is Leonardo of Pisa, nicknamed Fibonacci, who wrote the sequence down \
             in his Liber Abaci of 1202 as a toy puzzle about breeding rabbits. The rabbits \
             did not matter; the same book did something that changed Europe, which was to \
             argue for the Hindu-Arabic numerals -- the 0 to 9 and place value you are \
             reading this in -- over Roman numerals. The sequence is the part with his name \
             on it, but the numerals were the gift."
                .into(),
            "Here is the surprise, and the neighbour you may half-know. Divide each term by \
             the one before it -- 2/1, 3/2, 5/3, 8/5, 13/8 -- and those ratios, 2, 1.5, \
             1.667, 1.6, 1.625, close in on a single number, about 1.618, the golden ratio \
             usually written with the Greek letter phi. It is the number equal to one plus \
             its own reciprocal, and it is what the ratios of ANY add-the-last-two sequence \
             settle on, whatever two numbers you start from."
                .into(),
            "And it is not mysticism that it appears in nature. Count the spirals on a \
             pinecone, a pineapple or a sunflower head and they come in Fibonacci numbers -- \
             not by magic but because growth that lays down one new part at a time, each \
             turned from the last by the golden angle, packs the seeds most evenly, and that \
             turning is the golden ratio at work. The same sequence is also the worst case \
             of Euclid's two-thousand-year-old algorithm for the greatest common divisor: \
             feed it two neighbouring Fibonacci numbers and it takes more steps than any \
             other pair that size, which is the first thing anyone proved about how long an \
             algorithm can run."
                .into(),
        ],
        rounds,
        takeaway: "Each term is the last two added -- a rule defined on itself, which is what \
                   a recurrence is. The ratios of neighbours close in on the golden ratio, \
                   and that is why the sequence turns up wherever things grow a layer at a \
                   time."
            .into(),
    }
}

/// `e`, as the one base whose growth rate equals the amount present -- the
/// number hiding inside every process that grows or decays in proportion to its
/// own size. The neighbour the reader half-knows is the derivative: e is the
/// base that makes `eˣ` its own derivative, so the slope of the curve equals its
/// height at every point, and that is exactly what the figure shows.
///
/// The figure is `the_derivative`'s, reused on purpose: the curve `y = eˣ` with
/// a short tangent laid against it. Here the point is not how to find the slope
/// but that the slope you read off IS the height of the curve beneath it --
/// draw it at any x and the triangle's rise matches the curve's level. Each
/// round lays the tangent at a different place, so no two figures are the same.
///
/// The rounds are worded rather than numeric, like `the_derivative`'s stationary
/// round: `eˣ` is irrational everywhere, so a numeric answer would be the
/// `6.4823` this track refuses. What is whole and checkable is the IDEA -- which
/// function is its own derivative, what continuous compounding tends to, where
/// proportional change shows up -- so that is what is asked.
fn why_e(s: &mut Seed) -> Lesson {
    // The curve y = e^x, sampled once and shared by every round. Over this
    // window e^x runs from about 0.14 to about 9, so the picture is tall enough
    // to read a slope off and never off the canvas.
    let span_lo = -2.0;
    let span_hi = 2.2;
    let curve: Vec<(f64, f64)> =
        (0..=80).map(|k| { let x = span_lo + (span_hi - span_lo) * k as f64 / 80.0; (x, x.exp()) }).collect();

    // A tangent at x = a, drawn as a short segment so the eye compares it with
    // the curve, not the axes. Its slope is e^a -- which is also the height of
    // the curve at a, and that coincidence is the whole lesson.
    let tangent_fig = |a: f64| -> Visual {
        let h = a.exp();
        let d = 0.9;
        Visual::Graph {
            pts: curve.clone(),
            segs: vec![Seg {
                from: (a - d, h - h * d),
                to: (a + d, h + h * d),
                label: "slope = height".into(),
                tone: Tone::Key,
            }],
            dots: vec![Dot { at: (a, h), label: format!("x = {a}"), tone: Tone::Subject }],
            xlabel: "x".into(),
            ylabel: "eˣ".into(),
        }
    };
    // The bare curve with a point marked, for the rounds that are about where e
    // comes from rather than about the slope.
    let point_fig = |a: f64| -> Visual {
        Visual::Graph {
            pts: curve.clone(),
            segs: vec![],
            dots: vec![Dot { at: (a, a.exp()), label: format!("x = {a}"), tone: Tone::Subject }],
            xlabel: "x".into(),
            ylabel: "eˣ".into(),
        }
    };

    // Distinct tangent points, so the two slope rounds draw different figures.
    let spots = s.spread(0, 2, 2);
    let mut rounds = Vec::new();

    // 1. Read the slope off the tangent -- it is the curve's own height.
    rounds.push(Round::worded(
        s,
        "Read the tangent's steepness off the picture. What does it equal?",
        Some(tangent_fig(spots[0] as f64)),
        "the height of the curve here",
        &["1, everywhere", "0, everywhere", "the x-value"],
        "The height. This is the one curve whose steepness, at every point, is exactly how \
         high it already is -- lay the tangent anywhere and its rise matches the level of the \
         curve beneath it. A thing whose rate of growth equals its current size is growing \
         exponentially, and e is the base that makes that literally true.",
    ));

    // 2. So e^x is its own derivative -- name the neighbour.
    rounds.push(Round::worded(
        s,
        "Because its slope always equals its height, eˣ is its own...?",
        Some(tangent_fig(spots[1] as f64)),
        "derivative",
        &["inverse", "logarithm", "reciprocal"],
        "Derivative. Differentiate eˣ and you get eˣ back, untouched -- it is the only function \
         (bar multiples of it) that does this, which is why it is the natural solution to \
         'the rate of change is proportional to the amount', the commonest equation in all of \
         science. Every other base grows too, but picks up an awkward constant; e is the one \
         that makes the constant 1.",
    ));

    // 3. Where it comes from: continuous compounding.
    rounds.push(Round::worded(
        s,
        "£1 at 100% a year, compounded in ever-finer slices, tends towards £...?",
        Some(point_fig(1.0)),
        "about 2.72",
        &["exactly 2", "exactly 3", "infinity"],
        "About 2.72, which is e. A year at 100% paid once doubles your pound; paid as two lots \
         of 50% it makes 2.25; monthly, 2.61; by the instant, it piles up to 2.71828... and no \
         further. Bernoulli hit this ceiling chasing compound interest in 1683, and Euler later \
         named the number e -- it is what 'as often as possible' converges to, not infinity.",
    ));

    // 4. Where it shows up: proportional decay.
    rounds.push(Round::worded(
        s,
        "A hot drink loses heat fastest at the moment it is...?",
        Some(point_fig(0.0)),
        "hottest",
        &["coldest", "lukewarm", "always the same rate"],
        "Hottest. The bigger the gap to room temperature, the faster heat leaves -- the rate is \
         proportional to the amount left, so the gap shrinks by the same FRACTION each minute, \
         not the same number of degrees. That is exponential decay, an e curve read backwards, \
         and the same shape governs radioactivity, a draining capacitor and a drug clearing the \
         blood. Newton wrote the cooling law in 1701.",
    ));

    // 5. Pin the number, apart from its famous cousins.
    rounds.push(Round::worded(
        s,
        "e is about 2.718. Which of these is a DIFFERENT famous constant?",
        Some(point_fig(2.0)),
        "3.14159, which is π",
        &["2.71828, the same number", "a rounding of e", "just e written longer"],
        "π ≈ 3.14159 is the circle constant and has nothing to do with e's growth -- they are \
         different numbers that turn up in different places. e ≈ 2.71828 is the growth constant; \
         the golden ratio φ ≈ 1.618 is a third. They get confused because all three are endless, \
         non-repeating decimals, but each answers its own question, and e's question is 'what \
         does proportional growth settle on?'.",
    ));

    Lesson {
        slug: "why-e".into(),
        title: "Why e keeps turning up".into(),
        hook: "Before it is a button on the calculator, e is the one number that describes \
               anything growing at a rate set by its own size."
            .into(),
        idea: vec![
            // What it is, in plain language.
            "e is a number, about 2.718, and like π it never ends and never repeats. But where π \
             is about circles, e is about GROWTH: it is the one base for which the curve y = eˣ \
             rises, at every single point, exactly as steeply as it is tall. Slope equals height, \
             everywhere. That one sentence is the whole of e; the rest is consequences."
                .into(),
            "Why that matters: a quantity whose rate of change equals its current size is the \
             definition of growing (or shrinking) in PROPORTION to itself, and that describes an \
             enormous share of the world -- money earning interest on the interest, a population \
             breeding in proportion to its numbers, anything where 'more of it makes more of it'. \
             All of them are the same curve, and e is the number at its heart."
                .into(),
            // Where it came from.
            "Where it came from: compound interest, around 1683. Jacob Bernoulli asked what happens \
             to £1 at 100% a year if you compound it more and more often -- twice a year, monthly, \
             daily, by the second. Each refinement earns a little interest-on-the-interest sooner, \
             so the total climbs: 2, then 2.25, then 2.61, then 2.71... but it does not run away. It \
             piles up against a ceiling of 2.71828..., and that ceiling is e. Euler gave it the \
             letter and proved most of what we know about it in the 1700s."
                .into(),
            // Why it is worth learning, with the neighbour named.
            "Why it is worth learning, and where it meets the DERIVATIVE you may already know: eˣ is \
             the unique function (up to a scale factor) that is its own derivative. Differentiate \
             it and nothing changes. That is not a curiosity -- it is why e is unavoidable, because \
             the simplest and most common differential equation in all of science, 'the rate of \
             change is proportional to the amount present', is solved by an e curve and by nothing \
             else. Any other base would work too but drag along an ugly constant; e is precisely \
             the base that makes that constant 1, which is what 'natural' means in natural logarithm."
                .into(),
            // Where it is actually used.
            "Where it actually turns up: radioactive half-lives, a capacitor discharging, a hot drink \
             cooling, a drug clearing the bloodstream, continuously compounded returns, the bell \
             curve's eˣ² -- all exponential, all e. And through Euler's formula e^(iθ) it reaches \
             the complex-rotation lesson too: the same number that governs growth along a line \
             governs turning around a circle, once the exponent is allowed to be imaginary. A \
             number that started as a banker's rounding error ties interest, decay, probability and \
             rotation into one knot."
                .into(),
        ],
        rounds,
        takeaway: "e ≈ 2.718 is the base whose curve is as steep as it is tall at every point, so \
                   eˣ is its own derivative. That makes it the natural language of anything that \
                   grows or decays in proportion to its own size -- interest, populations, cooling, \
                   radioactivity -- and Euler's formula carries it on to rotation as well."
            .into(),
    }
}

/// A bit -- the amount of information in one yes/no answer, and why everything
/// digital has a size. The pool is arithmetic, geometry and calculus heavy and
/// had nothing from information theory at all; this is that missing area, and
/// its whole machinery is the logarithm the reader already met, read base two.
///
/// Whole numbers throughout: k bits tell apart exactly 2^k things, and the
/// questions needed to find one of n is the smallest k with 2^k >= n. The
/// figure is a doubling ladder -- one more bit, twice as many outcomes -- with
/// the bar for the round's own case picked out, the way `reading_a_chart` points
/// at the bar it means.
fn bits(s: &mut Seed) -> Lesson {
    // Three distinct bit counts in 2..=5, so the ladder (which runs to 5 bits)
    // can point at every forward case, and no two of these rounds ask the same
    // power of two. See `Seed::spread`.
    let ks = s.spread(2, 5, 3);
    let (b1, b2, b3) = (ks[0], ks[1], ks[2]);
    let pow = |k: i64| 1i64 << k; // 2^k, all on the ladder for k in 2..=5

    // The doubling ladder: k bits distinguish 2^k things. `hi` is the OUTCOME
    // count to pick out in the answer colour; a value off the ladder (the big
    // backward cases) highlights nothing, which is right.
    let ladder = |hi: i64| {
        Visual::Bars {
            bars: (1..=5)
                .map(|k| Bar {
                    label: format!("{k}"),
                    value: pow(k) as f64,
                    tone: if pow(k) == hi { Tone::Key } else { Tone::Subject },
                })
                .collect(),
        }
    };

    let rounds = vec![
        // Forward: k answers split the field in half k times, so 2^k survive.
        Round::numeric(
            s,
            format!("You may ask {b1} yes/no questions. How many things can you tell apart?"),
            Some(ladder(pow(b1))),
            pow(b1),
            // Added instead of doubled; one rung short; one rung long.
            &[2 * b1, pow(b1 - 1), pow(b1 + 1)],
            format!(
                "{}. Each yes/no answer HALVES what is left, so {b1} of them cut the field in \
                 half {b1} times -- and halving {b1} times means the start was 2 multiplied by \
                 itself {b1} times, 2^{b1} = {}. Not {b1} times two: doubling, not adding, is \
                 the whole difference between information and counting.",
                pow(b1),
                pow(b1)
            ),
        ),
        // A second forward case, so the doubling is seen to be a rule, not a one-off.
        Round::numeric(
            s,
            format!("And with {b2} yes/no questions?"),
            Some(ladder(pow(b2))),
            pow(b2),
            &[2 * b2, pow(b2 - 1), pow(b2 + 1)],
            format!(
                "{}. One more bit than {b1} would DOUBLE the reach; one fewer would halve it. \
                 That is the shape of the whole subject: information adds while possibilities \
                 multiply, because a bit is a question and each question doubles the field you \
                 can resolve. {b2} bits reach 2^{b2} = {}.",
                pow(b2),
                pow(b2)
            ),
        ),
        // Backward, exact power: invert the doubling to read off the bit count.
        Round::numeric(
            s,
            format!("How many yes/no questions pin down one of {} things?", pow(b3)),
            Some(ladder(pow(b3))),
            b3,
            &[b3 - 1, b3 + 1, pow(b3) / 2],
            format!(
                "{b3}. Going backwards: how many times do you halve {} to reach a single \
                 survivor? {b3} times, because {} = 2^{b3}. That count is the logarithm base two \
                 -- bits ARE log\u{2082}, the logarithm lesson wearing its most practical hat -- \
                 and it is the floor nothing clever can beat.",
                pow(b3),
                pow(b3)
            ),
        ),
        // Backward, NOT a power: the smallest k with 2^k >= n. Rounding up is the
        // whole point, and the usual stumble.
        Round::numeric(
            s,
            "How many yes/no questions to find one of 1000 things?".to_string(),
            Some(ladder(1000)),
            10,
            &[9, 100, 500],
            "10. Nine bits reach 2\u{2079} = 512, which is too few, so you must round UP to ten: \
             2\u{00B9}\u{2070} = 1024, comfortably past 1000. You never ask half a question, so \
             the answer is always the next whole bit above the log -- which is why a thousand \
             things, and a kilobyte, both sit at ten bits, and why file sizes climb in steps."
                .to_string(),
        ),
        // The engine itself, in one line: each answer multiplies the resolvable
        // field by two. Says in words what every other round did in numbers.
        Round::numeric(
            s,
            "Each extra yes/no answer multiplies the things you can tell apart by how much?"
                .to_string(),
            Some(ladder(-1)),
            2,
            &[1, 10, 100],
            "2. One more bit means one more halving of your uncertainty, which doubles the \
             number of outcomes you can still separate -- the ladder in the figure, each rung \
             twice the one below. Two is the base of the whole subject because a question has \
             two answers; ask in threes and the base would be three.",
        ),
    ];

    Lesson {
        slug: "bits".into(),
        title: "A bit is one yes/no answer".into(),
        hook: "Twenty questions finds anyone on Earth. That is not luck -- it is a logarithm."
            .into(),
        idea: vec![
            "A bit is the information in a single yes/no answer: the amount that halves how much \
             you do not know. Ask one good question and the field of possibilities is cut in \
             two; ask another and it halves again. So k bits tell apart 2^k things, and running \
             it the other way, telling one of n things apart needs log\u{2082}n questions. That \
             is the entire idea -- a unit for how much you have learned, measured in halvings."
                .into(),
            "It came from Claude Shannon's 1948 paper A Mathematical Theory of Communication, \
             which more or less invented the subject in one go. Before it, 'information' was a \
             vague word; Shannon gave it a unit -- the bit, short for binary digit, a name \
             suggested by John Tukey -- and turned how much a message tells you into something \
             you can add up and do arithmetic with. It is one of the few times a whole field \
             of mathematics has a clear birthday."
                .into(),
            "It is worth learning because it is the floor under everything digital, and a floor \
             no cleverness gets below. You cannot identify one of a million things with fewer \
             than twenty yes/no answers, however you phrase them, because a million is just \
             under 2\u{00B2}\u{2070}. That same count is why binary search takes about log\u{2082}n \
             steps, why a password's strength is counted in bits, and why a file has a size at \
             all: its contents, measured in halvings, cannot be squeezed below their information."
                .into(),
            "It is used wherever certainty is bought with questions. Compression (ZIP, Huffman \
             coding) packs a file down toward its bit count and no further; a network's capacity \
             is quoted in bits per second; search and sorting costs are log\u{2082}n because each \
             comparison is one bit; entropy in physics and the 'surprise' a machine-learning \
             model minimises are the same quantity again. The neighbour you already know is the \
             logarithm -- a bit is nothing more exotic than log base two -- and the doubling \
             lesson, run in reverse."
                .into(),
        ],
        rounds,
        takeaway: "A bit is one yes/no answer, and it HALVES your uncertainty -- so k bits tell \
                   apart 2^k things and finding one of n needs log\u{2082}n questions, always \
                   rounded up to the next whole question. It is the logarithm, read base two, \
                   and the reason everything digital has a size."
            .into(),
    }
}

/// `[2, 3, 5]` as the text "2, 3, 5", for a prompt that lists a few primes.
fn join(xs: &[i64]) -> String {
    xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
}

/// Euclid's proof that the primes never run out -- the grown-up track's first
/// pure PROOF, which is a whole missing area the pools have been short on.
///
/// The thing worth carrying away is not the fact but the MOVE: assume there are
/// only finitely many, multiply them all and add one, and the number you get is
/// one above a multiple of every prime you have -- so none of them divides it,
/// and its prime factors must be new. The famous subtlety, which this lesson is
/// careful never to fudge, is that that number need not itself be prime; it only
/// has to have a prime factor outside the list. Small lists (2, 3, 5, 7) are
/// chosen because there the number happens to be prime and the dots stay
/// countable, but the `why` and idea state the general claim exactly.
fn primes_endless(s: &mut Seed) -> Lesson {
    // The first k primes, for a handful of small k. N = (their product) + 1 is
    // genuinely prime for every one of these, so "its new prime factor is itself"
    // is honest here -- and 30031 = 59 x 509, the first k where N is composite,
    // is handled in prose rather than asked, so no round ever claims N is always
    // prime. Dealt distinct per round so no two rounds build the same N.
    let cases: [(&[i64], i64); 4] = [
        (&[2, 3], 7),
        (&[2, 3, 5], 31),
        (&[2, 3, 5, 7], 211),
        (&[2, 3, 5, 7, 11], 2311),
    ];
    // Round 1 is always the smallest list, so its N (7) is small enough to show
    // as a countable row of dots and to make a readable menu picture. The three
    // larger lists feed the later rounds, shuffled so two re-rolls differ.
    let big: Vec<usize> = s.order(3).iter().map(|&i| i + 1).collect();
    let mut rounds = Vec::new();

    // Round 1: the construction, with the answer countable as dots so "one above
    // a multiple of everything" is something you can see rather than take on faith.
    let (list1, n1) = cases[0];
    let prod1: i64 = list1.iter().product();
    rounds.push(Round::numeric(
        s,
        format!(
            "Pretend {} are ALL the primes. Multiply them and add one: what is N?",
            join(list1)
        ),
        Some(Visual::Dots {
            rows: 1,
            cols: n1 as u32,
            lit: n1 as u32,
            pair: false,
            struck: 0,
        }),
        n1,
        &[prod1, n1 + 1],
        format!(
            "N = {prod1} + 1 = {n1}. The point of the +1 is that N now sits exactly one above a \
             multiple of every prime on the list, so dividing N by any of them leaves remainder \
             1. N has been built on purpose to dodge all of them."
        ),
    ));

    // Round 2: the remainder, which is the whole mechanism in one number.
    let (list2, n2) = cases[big[0]];
    let p2 = list2[list2.len() - 1];
    rounds.push(Round::numeric(
        s,
        format!("N = {n2} was built from {}. What is {n2} divided by {p2}, as a remainder?", join(list2)),
        None,
        1,
        &[0, p2 - 1],
        format!(
            "Remainder 1. {n2} is a multiple of {p2} plus one -- that is how it was made -- so {p2} \
             cannot divide it evenly. The same is true of every other prime on the list, which is \
             the point: N escapes all of them at once."
        ),
    ));

    // Round 3: so how many listed primes divide N? None -- a count, so it stays
    // numeric and the answer is unarguable.
    let (list3, n3) = cases[big[1]];
    rounds.push(Round::numeric(
        s,
        format!("Of the primes {}, how many divide N = {n3}?", join(list3)),
        None,
        0,
        &[1, list3.len() as i64],
        format!(
            "None -- zero of them. Every prime on the list leaves remainder 1 when it divides \
             {n3}, so not one of them goes in evenly. Whatever {n3} breaks down into, those \
             factors are not on the list we started with."
        ),
    ));

    // Round 4: the inference. Worded, because the lesson IS this sentence, and
    // the common wrong idea (that N must itself be prime) is offered and refused.
    rounds.push(Round::worded(
        s,
        "N is divisible by none of the known primes. So N must...",
        None,
        "have a prime factor not on the list",
        &["itself always be prime", "be a perfect square"],
        "A new prime, necessarily. Every whole number is a product of primes; N's prime factors \
         cannot be any on the list (those all leave remainder 1), so at least one is brand new. \
         Note it need NOT be that N is prime -- for 2x3x5x7x11x13 + 1 = 30031 = 59 x 509, N is \
         composite -- but its factors 59 and 509 are still new primes, and that is all the proof \
         needs.",
    ));

    // Round 5: the conclusion, generalised to any finite list.
    rounds.push(Round::worded(
        s,
        "This works for ANY finite list of primes. So the primes are...",
        None,
        "infinitely many",
        &["exactly 168 of them", "unknown in number"],
        "Endless. Hand over any finite list, however long, and the same construction manufactures \
         a prime you missed -- so no finite list can be complete, and there is no largest prime. \
         That is a proof by contradiction: we assumed 'finitely many' and the assumption built \
         its own counterexample.",
    ));

    Lesson {
        slug: "primes-endless".into(),
        title: "The primes never run out".into(),
        hook: "There is no largest prime -- and a line of schoolboy arithmetic proves it.".into(),
        idea: vec![
            "Start with what a prime is and what is being claimed. The primes -- 2, 3, 5, 7, 11, \
             13, ... -- are the multiplicative atoms: every whole number above 1 is a product of \
             primes in exactly one way, so they are the periodic table of arithmetic. The claim \
             here is that this table has no last entry. However far out you go, there is always \
             another prime, and the gaps between them never close the list off."
                .into(),
            "The proof is one move, and it is the thing to remember. Suppose the primes DID run \
             out, so you could write them all on a card: p1, p2, up to pn. Multiply the whole card \
             together and add one -- call it N = p1 x p2 x ... x pn + 1. Now N is one more than a \
             multiple of every prime on the card, so dividing N by any of them leaves remainder 1: \
             none of them divides N. But N, like every number, is built from primes -- so N's prime \
             factors are primes that were NOT on the card. The card was supposed to be complete, \
             and it wasn't. The assumption destroyed itself."
                .into(),
            "Where it came from: Euclid, around 300 BC, in Book IX of the Elements -- one of the \
             oldest arguments in mathematics still taught verbatim, because nobody has found a \
             cleaner one in twenty-three centuries. It is worth meeting the famous trap, too: N is \
             not always prime. 2x3x5x7x11x13 + 1 = 30031 looks prime and is actually 59 x 509 -- \
             but 59 and 509 are new primes all the same, so the proof survives intact. Euclid only \
             ever claimed N has a new prime FACTOR, never that N is prime; the careless retelling \
             claims the latter and is wrong."
                .into(),
            "Why it is worth learning, and where it is used. First, it is the model proof by \
             contradiction -- the same shape as the proof that root 2 is irrational, the neighbour \
             you have probably met: assume the opposite of what you want, follow it honestly, and \
             watch it collapse. Learn the move here on friendly numbers and you own it everywhere. \
             Second, the endlessness of primes is load-bearing: RSA, the encryption behind https \
             and online payments, works by picking two enormous primes and multiplying them, and \
             it only has somewhere to pick FROM because the primes never thin out to nothing. A \
             fact proved by a child's arithmetic in 300 BC is what lets you buy something safely \
             today."
                .into(),
        ],
        rounds,
        takeaway: "To prove the primes are endless, assume they aren't, multiply your whole list \
                   and add one: the result dodges every prime you had, so a new one must exist. \
                   The number need not be prime -- only its factors need be new."
            .into(),
    }
}

/// The three rules every digital thing is built out of: AND, OR, NOT.
///
/// `bits` (depth 1) says what a yes/no answer IS; this says what you can DO with
/// two of them. It is the second rung of the gate chain the owner asked for on
/// 2026-12-21, and the graph puts it low on purpose -- combining yes and no
/// needs no arithmetic at all, so a nine-year-old reaches it. No figure: a gate
/// is a rule small enough to hold in a sentence, and the four-row truth table
/// lives in the prompts and the `why` where it can be read rather than squinted
/// at. The workbench picture is saved for `build-xor`, where there is something
/// to drag.
fn and_or_not(_s: &mut Seed) -> Lesson {
    // The rules are fixed truths, not numbers to re-roll, so there is nothing
    // to seed. Every round is here every day -- which is right: AND is AND on a
    // Tuesday. The order the choices appear in is still shuffled per round by
    // `worded`/`numeric`, so the answer is not always in the same place.
    let s = _s;
    let rounds = vec![
        // How many of the four input pairs each rule says yes to. The four pairs
        // -- no-no, no-yes, yes-no, yes-yes -- ARE the gate, so counting them is
        // the whole definition said as a number.
        Round::numeric(
            s,
            "AND is yes only when BOTH inputs are yes. Of the four input pairs \
             (no-no, no-yes, yes-no, yes-yes), how many does AND answer yes to?",
            None,
            1,
            &[0, 2, 4],
            "Just 1 -- the last pair, yes-yes. AND is the strict one: it wants every input to \
             be yes before it will say yes itself, so three of the four pairs get a no. That is \
             why AND is how you ask 'is EVERYTHING true?' -- logged in AND password correct AND \
             not locked out.",
        ),
        // OR, the generous one. Answer differs from the AND round, so the two are
        // not the same question wearing different words.
        Round::numeric(
            s,
            "OR is yes when AT LEAST ONE input is yes. Of the same four pairs, how many does \
             OR answer yes to?",
            None,
            3,
            &[1, 2, 4],
            "3 -- every pair except no-no. OR is the generous one: one yes anywhere is enough, \
             and only when both inputs are no does it give no. Note it also says yes to yes-yes \
             -- this is the 'inclusive' or of mathematics, not the 'one or the other' of a menu, \
             which is a different rule with its own name (see XOR).",
        ),
        // Reading a single row off AND. Output rounds answer yes/no, and the two
        // have opposite answers so their keys differ.
        Round::worded(
            s,
            "You wire up an AND gate. One input is yes, the other is no. What comes out?",
            None,
            "no",
            &["yes"],
            "No. AND needs BOTH to be yes, and here one of them is no, so the whole thing is no \
             -- a single no vetoes an AND. One cold tap and one hot tap does not make a warm \
             AND; it makes a no. This is the row 'yes-no' of the table, and it reads the same \
             the other way round: no-yes is no too.",
        ),
        // The same row off OR: opposite answer, so the reader sees the two rules
        // disagree on the identical inputs, which is the point of there being
        // two rules.
        Round::worded(
            s,
            "Now wire the SAME two inputs -- one yes, one no -- into an OR gate instead. What \
             comes out?",
            None,
            "yes",
            &["no"],
            "Yes. Same two inputs, opposite answer: OR only needs one yes and it has one. That \
             the two gates give different answers to the identical inputs is the whole reason \
             there is more than one gate -- each is a different question about the same two bits.",
        ),
        // NOT, the one-input rule. Worded three-way so its key is distinct again.
        Round::worded(
            s,
            "One of the three rules takes a SINGLE input and turns yes into no and no into yes. \
             Which is it?",
            None,
            "NOT",
            &["AND", "OR"],
            "NOT -- the flip. It is the only one of the three that takes one input rather than \
             two, and all it does is reverse it: yes becomes no, no becomes yes. Tiny, but you \
             cannot do without it -- without NOT you can never turn a yes into a no, and half of \
             every useful circuit is saying 'when this is NOT true'.",
        ),
        // Completeness, the idea that makes the lesson matter rather than just
        // listing three gates. Worded three-way, distinct answer from the NOT
        // round.
        Round::worded(
            s,
            "How many of these three rules do you need to build EVERY possible yes/no machine, \
             however complicated?",
            None,
            "all three, and three is enough",
            &["you need a fourth, special one", "just AND and OR"],
            "All three -- and, remarkably, three is enough for anything. Any rule you can write \
             down about yes and no, with any number of inputs, is some arrangement of ANDs, ORs \
             and NOTs. That is why a computer needs no other kind of logic: it is AND, OR and \
             NOT, wired up by the million. The next lesson builds a fourth useful gate out of \
             exactly these three.",
        ),
    ];

    Lesson {
        slug: "and-or-not".into(),
        title: "Three rules for yes and no".into(),
        hook: "A computer has no idea what a number is. Everything it does is built from three \
               rules for turning yes and no into yes or no."
            .into(),
        idea: vec![
            "A gate is a rule that takes yes/no inputs and gives one yes/no answer. There are \
             three you need. AND says yes only when every input is yes -- the strict one. OR \
             says yes when at least one input is yes -- the generous one. NOT takes a single \
             input and flips it, yes to no and no to yes. That is the whole vocabulary: with two \
             inputs there are exactly four cases to check -- no-no, no-yes, yes-no, yes-yes -- \
             and a gate is just which of those four it says yes to."
                .into(),
            "Where it came from: George Boole, in 1854, wrote a book called The Laws of Thought \
             arguing that reasoning itself -- 'this AND that', 'either this OR that', 'NOT this' \
             -- could be done as algebra, with yes and no in place of numbers. For eighty years \
             it was a philosophical curiosity. Then in 1937 a young Claude Shannon (the same \
             Shannon as in `bits`) realised Boole's algebra described exactly what a network of \
             electrical switches does, and the master's thesis saying so became the foundation \
             of every digital circuit built since."
                .into(),
            "Why it is worth learning: these three rules are COMPLETE. Any yes/no rule you can \
             imagine -- however many inputs, however tangled -- is some combination of AND, OR \
             and NOT and nothing else. That is a genuine theorem, not a slogan, and it is why a \
             machine that can only do these three can in principle compute anything computable. \
             Understanding a computer bottoms out here: underneath the apps and the numbers and \
             the pictures, it is these three rules, repeated at enormous speed and scale."
                .into(),
            "Where it is used: every line of a circuit, and every condition you have ever \
             written -- `if logged_in AND password_ok`, `if weekend OR holiday`, `if NOT \
             cancelled` -- is these gates. Database searches, spreadsheet filters, and the \
             permission checks that decide what you are allowed to see are all AND/OR/NOT over \
             yes/no facts. The neighbour you already know is the ordinary English and, or and not \
             -- and, one step further out, the intersection, union and complement of sets, which \
             are the very same three rules asked about collections of things instead of bits."
                .into(),
        ],
        rounds,
        takeaway: "Three gates are the whole alphabet of logic: AND (yes only if ALL inputs are \
                   yes), OR (yes if ANY input is yes), NOT (flip one input). Every yes/no machine \
                   ever built, up to a whole computer, is these three wired together."
            .into(),
    }
}

/// XOR: yes when the two inputs DIFFER. The third rung of the gate chain, and
/// the one with a jewel in it -- XOR is its own undo, which is the whole of the
/// simplest cipher there is. Still no workbench; that is `build-xor` next.
fn xor(_s: &mut Seed) -> Lesson {
    let s = _s;
    let rounds = vec![
        // The two defining rows, opposite answers so their keys differ: same
        // inputs -> no, different inputs -> yes.
        Round::worded(
            s,
            "XOR answers yes when its two inputs are DIFFERENT. The inputs are yes and yes -- \
             the same. What comes out?",
            None,
            "no",
            &["yes"],
            "No. The two inputs are the same (both yes), and XOR only says yes when they DIFFER, \
             so matching inputs give no. It is easiest to read XOR as a question about sameness: \
             'are these two bits different?' -- and here the honest answer is no, they are not.",
        ),
        Round::worded(
            s,
            "Now the inputs are yes and no -- different. What does XOR give?",
            None,
            "yes",
            &["no"],
            "Yes. The inputs disagree, and disagreement is exactly what XOR reports. Compare it \
             with ordinary OR: OR would say yes here too, but OR ALSO says yes to yes-yes, where \
             XOR says no. That single row -- yes-yes -- is the whole difference between 'at least \
             one' (OR) and 'exactly one' (XOR).",
        ),
        // How many of the four pairs. Between OR's three and AND's one, which
        // places XOR for anyone who did the previous lesson.
        Round::numeric(
            s,
            "Of the four input pairs (no-no, no-yes, yes-no, yes-yes), how many does XOR answer \
             yes to?",
            None,
            2,
            &[1, 3, 4],
            "2 -- the two 'mixed' pairs, no-yes and yes-no, where the inputs differ. It says no \
             to no-no and no to yes-yes, the two 'matching' pairs. So XOR sits neatly between \
             AND (yes to 1 pair) and OR (yes to 3): it is OR minus the one case where both are \
             yes, which is why it is called the EXCLUSIVE or -- it excludes 'both'.",
        ),
        // The jewel: XOR is its own inverse. This is the thing worth carrying
        // away, and the reason XOR earns a lesson rather than a footnote.
        Round::worded(
            s,
            "Start with a bit a. XOR it with b, then XOR the result with b AGAIN. What do you \
             have?",
            None,
            "a, back exactly as it started",
            &["b", "always yes", "always no"],
            "You get a back, unchanged. XORing with the same thing twice undoes itself -- the \
             second XOR cancels the first. That one property is the whole of the simplest cipher \
             there is: XOR your message with a secret key to scramble it, XOR the scramble with \
             the same key to read it. Encrypting and decrypting are the identical operation.",
        ),
        // What question XOR really asks -- naming the idea, distinct worded set.
        Round::worded(
            s,
            "In one plain question, what is XOR actually asking about its two inputs?",
            None,
            "are they different?",
            &["are they both yes?", "is either one yes?", "are they both no?"],
            "'Are they different?' -- that is XOR in four words. 'Are they both yes?' is AND; \
             'is either one yes?' is OR; XOR is the odd-one-out detector. Because 'different' \
             means an odd number of yeses among two bits, XOR is also the PARITY of the inputs, \
             which is how it ends up checking for errors and, with one AND gate added, doing the \
             carry-free part of addition.",
        ),
    ];

    Lesson {
        slug: "xor".into(),
        title: "Different means yes".into(),
        hook: "There is a fourth gate worth a name of its own: it says yes exactly when its two \
               inputs disagree -- and it is its own undo, which is a whole cipher in one rule."
            .into(),
        idea: vec![
            "XOR -- 'exclusive or' -- is the gate that says yes when its two inputs are \
             DIFFERENT, and no when they are the same. One yes and one no gives yes; two yeses \
             or two nos give no. The cleanest way to hold it is as a question rather than a \
             rule: XOR asks 'are these two bits different?'. It is 'or, but not both' -- the OR \
             you did last lesson, with the one awkward case (both yes) taken back out, which is \
             why it is called exclusive."
                .into(),
            "Where it came from: the ambiguity it fixes is older than computers. Everyday 'or' \
             is slippery -- 'tea or coffee?' means one or the other, but 'is it raining or \
             cold?' allows both -- and logicians since Boole separated the two readings into \
             inclusive or (OR) and exclusive or (XOR), giving the exclusive one the symbol \u{2295}, \
             a plus inside a circle. The circle-plus is a clue: XOR really is a kind of addition, \
             which the last round and the next lesson make good on."
                .into(),
            "Why it is worth learning: XOR has a property no other gate has -- it is its own \
             inverse. Apply it twice with the same value and you are back where you began, \
             because 'different from different' lands you home. That single fact is \
             disproportionately useful: it is the entire idea behind the one-time pad (the only \
             cipher proven unbreakable), behind the parity bit that catches a flipped bit in \
             stored or transmitted data, and behind the trick for swapping two values without a \
             spare box to hold one."
                .into(),
            "Where it is used: XOR ciphers and key-stream encryption; the parity and checksum \
             bits in disks, memory and network packets (RAID storage can rebuild a lost drive \
             purely by XOR); Gray code, where neighbouring numbers differ by one bit; and -- the \
             one this chain is heading for -- binary addition, whose 'sum' digit is just the XOR \
             of the two bits being added. The neighbours you already know are the ordinary \
             exclusive 'or' of English and the 'not equal' test (!=) you have met in arithmetic: \
             XOR is not-equal, asked of two bits."
                .into(),
        ],
        rounds,
        takeaway: "XOR is yes when the two inputs DIFFER -- 'or, but not both'. It is its own \
                   undo (XOR twice with the same bit and you are back), which makes it the heart \
                   of the simplest cipher, of parity checks, and of binary addition's sum bit."
            .into(),
    }
}

/// The first CONSTRUCTION on the site: wire XOR out of AND, OR and NOT.
///
/// `and-or-not` and `xor` were taps -- read the rule, pick the answer. This one
/// cannot be, and that is the whole point: you do not understand a gate by
/// naming it, you understand it by building it and watching the output change.
/// Asked for by the owner on 2026-12-21 ("add the gate designing interaction
/// where they can drag and drop and xor gate and produce the desired output").
///
/// The puzzle and its solvability come from `build::xor_from_basics`; the
/// browser gives the learner a bench and checks what they assemble. The two
/// tap rounds before it hand the reader the recipe in pieces ("at least one,
/// but not both") so the construction is a dawning rather than a guess, and the
/// round after it is the payoff the whole chain was heading for -- add one AND
/// gate and the thing you built is the thing that adds.
fn build_xor(_s: &mut Seed) -> Lesson {
    let s = _s;
    let rounds = vec![
        // Setup 1: OR catches "at least one"; what must come back out to reach
        // "exactly one".
        Round::worded(
            s,
            "Your bench has AND, OR and NOT but no XOR. XOR must say yes when exactly ONE input \
             is yes. '(a OR b)' already says yes to 'at least one'. What must you take back out?",
            None,
            "the case where BOTH are yes",
            &["the case where NEITHER is yes", "nothing -- OR already is XOR"],
            "The case where both are yes. OR says yes to three pairs -- no-yes, yes-no AND \
             yes-yes -- but XOR wants only the two 'mixed' ones, so the single pair to remove is \
             yes-yes. 'At least one, but not both' is XOR in words, and it is about to become XOR \
             in wire.",
        ),
        // Setup 2: the "not both" piece, named as a circuit.
        Round::worded(
            s,
            "Which little circuit is yes in every case EXCEPT when both inputs are yes -- the \
             'not both' you need?",
            None,
            "NOT (a AND b)",
            &["a AND b", "NOT a, then NOT b", "a OR b"],
            "NOT (a AND b). 'a AND b' is yes only for the both-yes pair, so flipping it with NOT \
             gives yes everywhere EXCEPT both-yes -- exactly the veto you want. AND it with \
             '(a OR b)' and you keep 'at least one' only when it is 'not both': that AND of the \
             two pieces is XOR, and building it is the next round.",
        ),
        // The construction itself. The puzzle, the bench, the live truth table
        // all live in the browser; the guarantee that the bench can reach the
        // target lives in `build.rs`.
        Round::construct(
            "Wire it up. You have AND, OR, NOT and a second AND. Make the output say yes only \
             when the two inputs DIFFER -- then watch the truth table go green.",
            crate::build::xor_from_basics(),
            "Done -- and you built XOR, you did not look it up. The smallest answer is four gates: \
             g0 = a AND b, g1 = a OR b, g2 = NOT g0, and g3 = g1 AND g2 as the output. Read g3 \
             aloud and it is the sentence from the last two rounds: 'at least one (g1), but not \
             both (g2)'. There is no XOR part in a real processor either -- it is wired from \
             these three, exactly like this.",
        ),
        // The payoff: one AND gate short of an adder.
        Round::worded(
            s,
            "You have just built XOR -- which happens to be the SUM digit when you add two bits \
             (0+0=0, 0+1=1, 1+1=0 carry 1). Add one AND gate across the same two inputs to catch \
             that carry. What have you built?",
            None,
            "a one-bit adder",
            &["a bigger XOR", "nothing new", "a way to store a bit"],
            "A one-bit adder -- a 'half adder'. XOR gives the sum digit (1+1 is 0, carry the 1) \
             and a single AND gives the carry (1 only when both are 1). Those two gates side by \
             side ARE binary addition of two bits, and stacking them is how every processor on \
             Earth adds. Having wired XOR by hand, you are one gate from the thing that adds.",
        ),
    ];

    Lesson {
        slug: "build-xor".into(),
        title: "Build XOR with your own hands".into(),
        hook: "A basic chip has no XOR gate. So build one -- from AND, OR and NOT -- and you will \
               be one gate away from the circuit that adds."
            .into(),
        idea: vec![
            "This is not a question with buttons -- it is a bench. XOR ('yes when the two inputs \
             differ') is not one of the three basic gates, so you make it out of them. The \
             recipe is the sentence you say out loud for XOR: 'at least one, but not both'. 'At \
             least one' is a OR b. 'Not both' is NOT (a AND b). AND those two together and you \
             have XOR -- four gates in all. Place them on the bench, wire each gate's inputs, and \
             the truth table below updates as you go; when it matches 'different', you have \
             built it."
                .into(),
            "Where it comes from: this is composition, the idea under all of engineering -- that \
             a behaviour you do not have a part for is assembled from parts you do. It is Boole's \
             algebra and Shannon's switches again (see `and-or-not`), now put to work: a famous \
             result says AND, OR and NOT are 'functionally complete', meaning every possible \
             yes/no behaviour, XOR included, can be built from just those three. You are not \
             taking that on faith in this lesson -- you are doing it, once, by hand."
                .into(),
            "Why it is worth learning: because building a thing teaches what naming it cannot. \
             You can recite 'XOR is yes when inputs differ' and still not feel why; wire it from \
             an OR, an AND and a NOT and the definition stops being a fact and becomes a shape \
             you made. It is also the honest picture of how computers are built -- not from \
             thousands of special-purpose parts, but from a tiny handful of gate types, repeated \
             and composed by the billion. Understanding one small composition is understanding \
             the method."
                .into(),
            "Where it is used: this exact four-gate circuit lives inside the arithmetic unit of \
             every processor, because XOR is the sum bit of binary addition -- which the last \
             round makes good on by adding a single AND for the carry, giving a 'half adder', the \
             literal first brick of the thing that adds. XOR built this way also underlies parity \
             and error-checking hardware and the simplest ciphers. The neighbour you already \
             have is the plain sentence 'or, but not both': here you watch those five words turn \
             into a circuit, which is as close as mathematics comes to seeing an idea made solid."
                .into(),
        ],
        rounds,
        takeaway: "XOR is not a basic gate -- you build it: (a OR b) AND NOT (a AND b), which is \
                   just 'at least one, but not both' turned into wire. Add one AND for the carry \
                   and you have a one-bit adder, the first brick of every processor."
            .into(),
    }
}

/// The payoff of the whole gate chain: XOR and one AND, side by side, ARE the
/// circuit that adds two bits.
///
/// Sits above `build-xor` (you have now wired XOR by hand) and
/// `counting-in-base-two` (you know 1 + 1 is '10', a sum digit and a carry). It
/// is deliberately NOT a construction round: a half adder has TWO outputs, and
/// the `Build` workbench targets one, so the construction showcase stays in
/// `build-xor` and this lesson does the thing that round could not -- read the
/// two output columns side by side and watch them turn out to be two gates you
/// already own. That reading is the teaching; buttons are the right shape for it.
fn half_adder(_s: &mut Seed) -> Lesson {
    let s = _s;
    let rounds = vec![
        // The problem that forces a second output: 1 + 1 overflows one bit.
        Round::numeric(
            s,
            "Add two single bits. The biggest total is 1 + 1. Written as an ordinary number, what \
             is that total?",
            None,
            2,
            &[1, 0, 11],
            "2 -- and that is the whole problem in one line. A single bit can only say 0 or 1, but \
             1 + 1 is 2, which in binary is '10': it does not fit in one digit. So adding two bits \
             needs TWO output bits -- a units digit (the 'sum') and a carry into the next column. \
             A half adder is exactly the circuit that produces both.",
        ),
        // Output column 1: the sum digit. 0,1,1,0 -- which is XOR.
        Round::worded(
            s,
            "Write the UNITS digit of each total: 0+0 gives 0, 0+1 gives 1, 1+0 gives 1, 1+1 gives \
             0 (carry the 1). That column -- 0, 1, 1, 0 -- is which gate you have already met?",
            None,
            "XOR",
            &["AND", "OR", "NOT"],
            "XOR. The units digit is 0, 1, 1, 0 -- yes exactly when the two inputs DIFFER, which \
             is XOR to the letter. That is why the last lesson called XOR the 'sum bit': adding two \
             bits and ignoring the carry IS asking 'are they different?'. The XOR you wired by hand \
             in the previous lesson is already half of this adder.",
        ),
        // Output column 2: the carry digit. 0,0,0,1 -- which is AND.
        Round::worded(
            s,
            "Now the CARRY digit: a carry happens only when both bits are 1, so that column is 0, \
             0, 0, 1. Which gate gives exactly that?",
            None,
            "AND",
            &["OR", "XOR", "NOT"],
            "AND. A carry is produced only by 1 + 1, i.e. only when BOTH inputs are yes -- 0, 0, \
             0, 1 -- and that is AND exactly. So the second output needs nothing clever: one AND \
             gate across the same two inputs. The sum is XOR, the carry is AND, read off the two \
             columns of the very same truth table.",
        ),
        // Put it together: what a half adder IS.
        Round::worded(
            s,
            "So what is a half adder, in parts?",
            None,
            "one XOR for the sum and one AND for the carry, both reading the same two bits",
            &[
                "two XOR gates, one after the other",
                "an AND gate feeding into an OR gate",
                "a single XOR gate and nothing else",
            ],
            "An XOR and an AND, side by side on the same two inputs -- the XOR gives the sum digit, \
             the AND gives the carry. That is it: two gates you now understand completely, placed \
             next to each other, and the pair ADDS two bits. The thing that adds is not mysterious \
             hardware; it is XOR and AND, which is why this chain was worth climbing.",
        ),
        // Why "half", and the ladder to full binary addition.
        Round::worded(
            s,
            "It is called a HALF adder. What can it NOT do, that a 'full' adder can?",
            None,
            "accept a carry coming IN from the column before it",
            &[
                "add numbers larger than 2",
                "work with more than two gates",
                "produce a carry of its own",
            ],
            "It cannot take a carry IN. Adding real binary numbers goes column by column, and every \
             column past the first receives a carry from the one below -- so it has THREE inputs, \
             not two. A 'full' adder is two half adders plus an OR, and chaining one full adder per \
             column lets you add numbers of any size. Every processor on Earth adds exactly this \
             way: a row of these, carrying.",
        ),
    ];

    Lesson {
        slug: "half-adder".into(),
        title: "The circuit that adds".into(),
        hook: "You wired XOR by hand last lesson. Put one AND gate beside it and you have built the \
               thing that adds -- the half adder every computer's arithmetic is stacked from."
            .into(),
        idea: vec![
            "A half adder is the smallest circuit that adds, and it answers one question: what do \
             you get when you add two single bits? The totals are 0, 1, 1, and -- for 1 + 1 -- two, \
             which in binary is '10'. Two does not fit in one bit, so the answer needs TWO output \
             bits: a units digit (the 'sum') and a carry into the next column. Write the sum column \
             out -- 0, 1, 1, 0 -- and it is XOR; write the carry column -- 0, 0, 0, 1 -- and it is \
             AND. A half adder is just those two gates reading the same two inputs at once."
                .into(),
            "Where it comes from: this is binary column addition, the schoolroom 'carry the one' \
             done in base two, built out of logic. Shannon's 1937 insight (see `and-or-not`) was \
             that arithmetic and logic are the same subject -- that a switch circuit can compute a \
             sum -- and the half adder is the cleanest possible demonstration of it. It is the \
             bridge from `counting-in-base-two`, where you learned 1 + 1 is '10', to a piece of \
             hardware that produces that '10' on two wires."
                .into(),
            "Why it is worth learning: because it dissolves the mystery of how a machine does \
             sums. A computer feels like it must contain some special adding essence; it does not. \
             It contains XOR and AND -- gates you can now draw -- wired so the output bits spell the \
             answer. Understanding the half adder is understanding that a processor is logic \
             repeated, not arithmetic hidden. It is also where 'why does it carry?' finally has a \
             mechanical answer: the carry wire is literally an AND gate noticing both bits were 1."
                .into(),
            "Where it is used: the arithmetic logic unit (ALU) of every CPU and GPU is stacks of \
             these. One half adder plus a way to take a carry IN makes a FULL adder -- two half \
             adders and an OR -- and a row of full adders, each passing its carry to the next, adds \
             two whole binary numbers of any width. That ripple of carries is how 32- and 64-bit \
             addition physically happens. The neighbour you already have is column addition with \
             'carry the one': a half adder is one column of it, and the carry you were taught to \
             write above the next column is this AND gate's output wire."
                .into(),
        ],
        rounds,
        takeaway: "Adding two bits needs two outputs: the sum (0,1,1,0 -- that is XOR) and the \
                   carry (0,0,0,1 -- that is AND). An XOR and an AND side by side ARE a half adder. \
                   Give it a carry-in and chain one per column, and you have built binary addition \
                   itself."
            .into(),
    }
}

/// Decimals and fractions: the same number, written two ways.
///
/// Leans on `tenths` (the first columns past the point) and `equal_fractions`
/// (3/4 = 6/8 -- one number wears many fractions). The idea it carries is that a
/// decimal is only a fraction whose denominator is a power of ten, so the two
/// notations are interchangeable -- and that WHICH fractions terminate is a
/// question about the prime factors of the denominator, the thread tying this to
/// `prime_factors`.
fn decimals_and_fractions(s: &mut Seed) -> Lesson {
    // Fractions in lowest terms whose denominators are built only from 2s and
    // 5s -- the primes of ten -- so every one STOPS as an exact decimal. Dealt
    // distinct so the convert-forwards and convert-back rounds never coincide.
    let fracs: [(i64, i64, &str); 8] = [
        (1, 4, "0.25"),
        (3, 4, "0.75"),
        (1, 5, "0.2"),
        (2, 5, "0.4"),
        (3, 5, "0.6"),
        (4, 5, "0.8"),
        (1, 8, "0.125"),
        (3, 8, "0.375"),
    ];
    let idx = s.spread(0, fracs.len() as i64 - 1, 2);
    // A decimal over its plain power of ten, unreduced: "0.6" -> "6/10".
    let over_ten = |dec: &str| -> String {
        let places = dec.split('.').nth(1).map(|t| t.len()).unwrap_or(1) as u32;
        let num: i64 = dec.trim_start_matches("0.").parse().unwrap_or(0);
        format!("{num}/{}", 10i64.pow(places))
    };
    let mut rounds = Vec::new();

    // 1. Fraction -> decimal, the share shown as a pie.
    let (n0, d0, dec0) = fracs[idx[0] as usize];
    rounds.push(Round::worded(
        s,
        format!("Write the fraction {n0}/{d0} as a decimal."),
        Some(Visual::Pie { total: d0 as u32, shaded: n0 as u32 }),
        dec0,
        // Digits jammed round a point, and the reciprocal read off by mistake.
        &[&format!("0.{n0}{d0}"), &format!("0.{d0}")],
        format!(
            "{dec0}. A decimal is nothing but a fraction whose bottom is ten, a hundred or a \
             thousand -- so to convert {n0}/{d0} you rewrite it with a power of ten underneath and \
             read the digits off past the point: {n0}/{d0} = {dec0}. The pie shows the identical \
             {n0} of {d0} parts; the decimal just writes that share in place-value columns instead \
             of over a line."
        ),
    ));

    // 2. Decimal -> fraction in lowest terms.
    let (n1, d1, dec1) = fracs[idx[1] as usize];
    rounds.push(Round::worded(
        s,
        format!("Write the decimal {dec1} as a fraction in its lowest terms."),
        Some(Visual::Pie { total: d1 as u32, shaded: n1 as u32 }),
        format!("{n1}/{d1}"),
        &[&over_ten(dec1), &format!("{d1}/{n1}")],
        format!(
            "{n1}/{d1}. Read the decimal as exactly what it says -- {dec1} is {over} -- then cancel \
             to lowest terms, which is {n1}/{d1}. The unreduced {over} names the same number but \
             not in its plainest form, and flipping it to {d1}/{n1} would be a different number \
             altogether. Every terminating decimal is a fraction in disguise; reducing just finds \
             its real name.",
            over = over_ten(dec1)
        ),
    ));

    // 3. Comparison -- easy once both wear the same clothes.
    let cmp: [(&str, f64, i64, i64, &str, &str); 4] = [
        ("0.5", 0.5, 2, 5, "0.4", "0.5"),
        ("0.3", 0.3, 1, 4, "0.25", "0.3"),
        ("0.7", 0.7, 3, 4, "0.75", "3/4"),
        ("0.2", 0.2, 1, 4, "0.25", "1/4"),
    ];
    let (dstr, dval, cn, cd, fdec, bigger) = cmp[s.between(0, cmp.len() as i64 - 1) as usize];
    let loser = if bigger == dstr { format!("{cn}/{cd}") } else { dstr.to_string() };
    rounds.push(Round::worded(
        s,
        format!("Which is larger, {dstr} or {cn}/{cd}?"),
        Some(Visual::Line {
            from: 0.0,
            to: 1.0,
            step: 0.1,
            marks: vec![
                Mark { at: dval, label: dstr.into(), tone: Tone::Subject },
                Mark { at: cn as f64 / cd as f64, label: format!("{cn}/{cd}"), tone: Tone::Other },
            ],
        }),
        bigger,
        &[loser.as_str(), "they are equal"],
        format!(
            "{bigger}. You cannot compare a decimal against a fraction while they wear different \
             clothes, so convert one: {cn}/{cd} is {fdec}. Now it is plain, because {bigger} sits \
             further along the line towards 1. Deciding which of two numbers is bigger is exactly \
             the job decimals are built for -- line the digits up past the point and read them left \
             to right."
        ),
    ));

    // 4. Terminating vs repeating -- a question about the denominator's primes.
    let reps: [(i64, i64, &str); 4] = [
        (1, 3, "0.333..."),
        (2, 3, "0.666..."),
        (1, 6, "0.1666..."),
        (1, 9, "0.111..."),
    ];
    let (rn, rd, rdec) = reps[s.between(0, reps.len() as i64 - 1) as usize];
    let term = ["1/4", "1/5", "1/8", "3/4"];
    let to = s.order(term.len());
    rounds.push(Round::worded(
        s,
        "Which of these does NOT stop -- its decimal runs on for ever?",
        Some(Visual::Pie { total: rd as u32, shaded: rn as u32 }),
        format!("{rn}/{rd}"),
        &[term[to[0]], term[to[1]]],
        format!(
            "{rn}/{rd}. A fraction terminates as a decimal exactly when its denominator, in lowest \
             terms, is built only from 2s and 5s -- the primes hiding inside ten. {rd} has a factor \
             of 3, which ten has not, so {rn}/{rd} = {rdec} and the digits never settle. The other \
             two have denominators of only 2s and 5s, so they stop. Which fractions terminate is \
             really a question about PRIME FACTORS."
        ),
    ));

    // 5. When each notation is the right tool.
    rounds.push(Round::worded(
        s,
        "Which job is a fraction better at than a decimal?",
        None,
        "splitting one thing into three exact equal parts",
        &[
            "seeing at a glance which of two amounts is bigger",
            "lining numbers up in columns to add them",
        ],
        "Splitting into thirds. A third is exactly 1/3 as a fraction, but only ever 0.333... as a \
         decimal -- the decimal cannot write it without rounding, so for exact shares and ratios \
         the fraction is the honest tool. Decimals win the other two jobs: comparing sizes and \
         adding in columns both want the digits lined up past a point, which is precisely what a \
         decimal gives you.",
    ));

    Lesson {
        slug: "decimals-and-fractions".into(),
        title: "Two ways to write one number".into(),
        hook: "0.75 and 3/4 are not close -- they are the SAME number in two notations. One is built for comparing, the other for staying exact.".into(),
        idea: vec![
            "A decimal and a fraction can be the very same number wearing different clothes. 0.75 \
             is three quarters, 0.5 is one half, 0.2 is one fifth. The key that makes converting \
             easy is this: a decimal is just a fraction whose denominator is a power of ten -- 0.75 \
             means 75/100 -- written in place-value columns to the right of the point instead of \
             stacked over a line. So a fraction becomes a decimal by rewriting it with ten, a \
             hundred or a thousand underneath; a decimal becomes a fraction by reading what it \
             literally says and cancelling to lowest terms."
                .into(),
            "The notation is far younger than the fractions it rewrites. Fractions are ancient -- \
             Egyptian scribes were writing them four thousand years ago -- but the decimal point \
             waited until 1585, when the Flemish engineer Simon Stevin argued in a short book, \
             De Thiende ('The Tenth'), that carrying place value PAST the units would make everyday \
             calculation far easier. He was right: within a century the point had taken over \
             arithmetic, banking and science, because it let people add and compare fractional \
             amounts with the very same column method they already used for whole numbers."
                .into(),
            "It is worth learning because the two forms are good at different things, and knowing \
             which to reach for is half of using them well. Decimals line up in columns, so \
             comparing them is reading digits left to right and adding them is the ordinary column \
             method -- which is why money and measurement are written as decimals. Fractions stay \
             exact: 1/3 is precisely a third, where 0.333... can only be rounded. And there is a \
             deep fact underneath -- a fraction in lowest terms stops as a decimal exactly when its \
             denominator is built only from the primes 2 and 5 (the primes inside ten), and \
             otherwise repeats for ever. That is why 1/2, 1/4, 1/5 and 1/8 terminate and 1/3 and \
             1/7 do not."
                .into(),
            "You meet both forms daily: prices and distances as decimals (3.75, 1.5 metres), recipe \
             amounts and odds as fractions (2/3 of a cup, a 1/4 chance), scientific measurements as \
             decimals times a power of ten. A computer stores decimals in binary and cannot hold \
             0.1 exactly, for the same reason you cannot hold 1/3 in base ten -- which is where the \
             tiny rounding errors in money software come from. The neighbours you already have are \
             `tenths`, the first column past the point, and `equal_fractions`, since 3/4, 6/8 and \
             0.75 are all one number; and which fractions terminate belongs to `prime_factors`."
                .into(),
        ],
        rounds,
        takeaway: "A decimal is a fraction whose denominator is a power of ten, so the two are \
                   interchangeable. Reach for decimals to compare and to add, for fractions to \
                   stay exact."
            .into(),
    }
}

/// Prime factors: every number is one unique bag of primes.
///
/// The Fundamental Theorem of Arithmetic. Built on `factors` (what divides a
/// number evenly) and `multiples`, and the neighbour of `primes_endless` -- but
/// a different claim from it: that one says the primes never RUN OUT, this says
/// every number is one specific PRODUCT of them and no other. The bag of primes
/// is the number's fingerprint, and divisibility, highest common factor, lowest
/// common multiple and "is it a square" all read straight off it.
fn prime_factors(s: &mut Seed) -> Lesson {
    // Composites with their prime bags, and two tempting "stopped too early"
    // groupings that still multiply to the number but leave a composite in. Two
    // dealt distinct, so the break-it-down and build-it-up rounds differ.
    let comps: [(i64, &[i64], &str, &str); 8] = [
        (12, &[2, 2, 3], "2 \u{00d7} 6", "3 \u{00d7} 4"),
        (18, &[2, 3, 3], "2 \u{00d7} 9", "3 \u{00d7} 6"),
        (20, &[2, 2, 5], "4 \u{00d7} 5", "2 \u{00d7} 10"),
        (30, &[2, 3, 5], "5 \u{00d7} 6", "3 \u{00d7} 10"),
        (24, &[2, 2, 2, 3], "3 \u{00d7} 8", "4 \u{00d7} 6"),
        (28, &[2, 2, 7], "4 \u{00d7} 7", "2 \u{00d7} 14"),
        (45, &[3, 3, 5], "5 \u{00d7} 9", "3 \u{00d7} 15"),
        (50, &[2, 5, 5], "5 \u{00d7} 10", "2 \u{00d7} 25"),
    ];
    let prod_str = |ps: &[i64]| ps.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(" \u{00d7} ");
    // A prime bag drawn as bars -- one bar per prime, its height the prime.
    let bag = |ps: &[i64]| Visual::Bars {
        bars: ps.iter().map(|&p| Bar { label: p.to_string(), value: p as f64, tone: Tone::Subject }).collect(),
    };
    let ci = s.spread(0, comps.len() as i64 - 1, 2);
    let mut rounds = Vec::new();

    // 1. Break a number all the way down to primes.
    let (n0, ps0, early_a, early_b) = comps[ci[0] as usize];
    rounds.push(Round::worded(
        s,
        format!("Break {n0} all the way down into a product of PRIMES."),
        // A plain block of n, so the number is a quantity before it is a puzzle.
        Some(Visual::Dots { rows: (n0 / 10 + 1) as u32, cols: 10, lit: n0 as u32, pair: false, struck: 0 }),
        prod_str(ps0),
        &[early_a, early_b],
        format!(
            "{}. Keep splitting any factor that is not prime until none are left: {early_a} is a \
             start, but 6 is still 2 \u{00d7} 3, and {early_b} hides a composite too. Only \
             {} is all the way down -- every factor there is prime and divides no further. That \
             fully-broken-down form is what 'prime factorisation' means.",
            prod_str(ps0),
            prod_str(ps0)
        ),
    ));

    // 2. Uniqueness -- the Fundamental Theorem, in one count.
    rounds.push(Round::numeric(
        s,
        format!("You found {n0} = {}. In how many OTHER ways can {n0} be written as a product of primes, ignoring the order?", prod_str(ps0)),
        None,
        0,
        &[1, 2],
        format!(
            "None -- zero. Every whole number above 1 has exactly ONE prime factorisation, order \
             aside: that is the Fundamental Theorem of Arithmetic. {n0} is {} and nothing else; you \
             cannot reach it from any other bag of primes. This uniqueness is what makes the prime \
             bag a reliable fingerprint for a number.",
            prod_str(ps0)
        ),
    ));

    // 3. Build the number back from a given bag.
    let (n1, ps1, _, _) = comps[ci[1] as usize];
    let sum1: i64 = ps1.iter().sum();
    let partial1 = n1 / ps1[ps1.len() - 1];
    rounds.push(Round::numeric(
        s,
        format!("Which number has exactly this bag of primes, {}?", prod_str(ps1)),
        Some(bag(ps1)),
        n1,
        // Added the primes instead of multiplying, and left one prime out.
        &[sum1, partial1],
        format!(
            "{n1}. A prime bag is read by MULTIPLYING its contents, not adding them: \
             {} = {n1}. Adding would give {sum1}, and leaving a prime out gives {partial1} -- both \
             the wrong number. The bag and the number determine each other exactly, each the plain \
             statement of the other.",
            prod_str(ps1)
        ),
    ));

    // 4. Divisibility reads straight off the bag.
    let div: [(i64, &[i64], i64, i64, i64); 4] = [
        (36, &[2, 2, 3, 3], 9, 8, 7),
        (100, &[2, 2, 5, 5], 25, 8, 3),
        (24, &[2, 2, 2, 3], 8, 9, 5),
        (60, &[2, 2, 3, 5], 15, 8, 7),
    ];
    let (m, mps, ok, too, absent) = div[s.between(0, div.len() as i64 - 1) as usize];
    rounds.push(Round::numeric(
        s,
        format!("Here {m} = {}. Which of these is a factor of {m}?", prod_str(mps)),
        Some(bag(mps)),
        ok,
        &[too, absent],
        format!(
            "{ok}. One number divides another exactly when its own prime bag fits INSIDE the \
             other's. {m}'s bag is {}, and {ok}'s primes all sit inside it, so it divides cleanly. \
             {too} does not -- it needs more of a prime than {m} carries -- and {absent} is a prime \
             not in the bag at all. No dividing needed: you just check whether the bag fits.",
            prod_str(mps)
        ),
    ));

    // 5. Where the uniqueness earns its keep.
    rounds.push(Round::worded(
        s,
        "Multiplying two huge primes is instant; finding them again from the product is effectively impossible. That one-way gap is the basis of...",
        None,
        "the encryption that protects online payments",
        &["a faster way to multiply large numbers", "the rounding error in decimals"],
        "Public-key encryption -- RSA. Because a number has exactly ONE prime factorisation, a \
         product of two 300-digit primes hides exactly one pair to find, and no known method finds \
         it in any reasonable time. So the product can be made public while the primes stay secret, \
         which is what secures https and card payments. A fact about bags of primes is quietly \
         guarding your money.",
    ));

    Lesson {
        slug: "prime-factors".into(),
        title: "Every number is one bag of primes".into(),
        hook: "12 is 2 x 2 x 3 -- and there is no other bag of primes that makes 12. That uniqueness is the number's fingerprint.".into(),
        idea: vec![
            "The primes -- 2, 3, 5, 7, 11, ... -- are the numbers that divide by nothing but 1 and \
             themselves, and they are the building blocks of every other number. Take any whole \
             number above 1 and keep splitting it: 12 is 2 \u{00d7} 6, and 6 is 2 \u{00d7} 3, so 12 \
             is 2 \u{00d7} 2 \u{00d7} 3. The remarkable part is not that this can be done but that \
             it comes out the SAME every time, whichever way you start splitting -- there is exactly \
             one bag of primes for each number, and no other. That is the Fundamental Theorem of \
             Arithmetic, and it is why the primes deserve to be called the atoms of arithmetic: \
             every number is one specific molecule."
                .into(),
            "The fact is so natural it was used for two thousand years before anyone thought to \
             prove it. Euclid, around 300 BC, had all the pieces; but it was Gauss, in his \
             Disquisitiones Arithmeticae of 1801, who stated and proved uniqueness cleanly and made \
             it a theorem rather than an unspoken assumption. Why bother proving the obvious? \
             Because in the century after Gauss, mathematicians built other number systems where \
             unique factorisation FAILS -- where a number genuinely does break into primes two \
             different ways -- and only then did it become clear how much ordinary arithmetic had \
             been quietly leaning on the fact that ours does not."
                .into(),
            "It is worth learning because the prime bag is a number's fingerprint, and once you \
             have it a pile of separate skills collapse into one. Whether a divides b is just \
             'does a's bag fit inside b's'. The highest common factor of two numbers is the primes \
             their bags share; the lowest common multiple is the primes their bags together need. \
             Whether a number is a perfect square is whether every prime in its bag appears an even \
             number of times. Each of these is usually taught as its own trick; through prime \
             factors they are one idea looked at from different sides."
                .into(),
            "Where it is used: reducing a fraction (cancel the primes top and bottom share), finding \
             a common denominator (the lowest common multiple), and modular arithmetic all run on \
             it -- but the showpiece is cryptography. RSA, the encryption behind https and card \
             payments, multiplies two enormous primes to get a public number, trusting that nobody \
             can factor it back in a lifetime; the uniqueness guarantees there is exactly one pair \
             to find, and the difficulty of finding it is the lock. The neighbours you already have \
             are `factors` and `multiples`, the two this is built from, and `primes_endless`, which \
             promises the atoms this relies on never run out."
                .into(),
        ],
        rounds,
        takeaway: "Every number above 1 is one unique bag of primes -- the Fundamental Theorem of \
                   Arithmetic. Find the bag and divisibility, HCF, LCM and squareness all read \
                   straight off it."
            .into(),
    }
}

/// Percentage: a fraction with its denominator fixed at 100, so any two compare.
///
/// Built on `fraction_of` (a percentage of a quantity is a fraction of it) and
/// `multiply_by_ten` (10% is a tenth, the mental anchor). The idea it carries is
/// that agreeing on one denominator -- a hundred -- is what makes otherwise
/// incommensurable fractions directly comparable, which is the whole reason
/// scores, rates and chances are quoted this way. Neighbour of
/// `decimals_and_fractions`: 30% = 0.3 = 3/10 are one number, three ways.
fn percentage(s: &mut Seed) -> Lesson {
    // 1. Fraction -> percent, read off a pie. (num, den, right, wrong, wrong).
    let f1: [(i64, i64, &str, &str, &str); 8] = [
        (1, 4, "25%", "14%", "40%"),
        (3, 4, "75%", "34%", "50%"),
        (2, 5, "40%", "25%", "45%"),
        (3, 5, "60%", "35%", "65%"),
        (4, 5, "80%", "45%", "85%"),
        (1, 2, "50%", "12%", "25%"),
        (3, 10, "30%", "13%", "35%"),
        (7, 10, "70%", "17%", "75%"),
    ];
    let (n1, d1, p1, p1a, p1b) = f1[s.between(0, f1.len() as i64 - 1) as usize];
    let mut rounds = Vec::new();
    rounds.push(Round::worded(
        s,
        format!("Write the fraction {n1}/{d1} as a percentage."),
        Some(Visual::Pie { total: d1 as u32, shaded: n1 as u32 }),
        p1,
        &[p1a, p1b],
        format!(
            "{p1}. A percentage is a fraction with its bottom rewritten as 100, so you scale {n1}/{d1} \
             up until the denominator is a hundred: {n1}/{d1} = {p1} means {} out of every 100. The \
             pie is the same {n1} of {d1} parts; 'per cent' just insists on expressing that share out \
             of a hundred so it can be set beside any other.",
            p1.trim_end_matches('%')
        ),
    ));

    // 2. "x out of y" -> percent, the awkward denominator made common.
    let f2: [(i64, i64, &str, &str, &str); 6] = [
        (15, 50, "30%", "15%", "35%"),
        (13, 25, "52%", "26%", "50%"),
        (3, 20, "15%", "23%", "20%"),
        (9, 20, "45%", "29%", "50%"),
        (40, 50, "80%", "45%", "90%"),
        (12, 25, "48%", "37%", "50%"),
    ];
    let (pt, wh, p2, p2a, p2b) = f2[s.between(0, f2.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("{pt} out of {wh} -- as a percentage?"),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: format!("{pt}"), value: pt as f64, tone: Tone::Key },
                Bar { label: format!("of {wh}"), value: wh as f64, tone: Tone::Quiet },
            ],
        }),
        p2,
        &[p2a, p2b],
        format!(
            "{p2}. To turn '{pt} out of {wh}' into a percentage, scale the fraction so its bottom is \
             100: {pt}/{wh} = {}/100 = {p2}. The denominator {wh} is awkward to compare against \
             anything else, which is exactly the problem percentages solve -- rewrite every fraction \
             over the same hundred and they line up on one scale.",
            p2.trim_end_matches('%')
        ),
    ));

    // 3. A percent OF a quantity.
    let f3: [(i64, i64, i64); 7] = [
        (20, 40, 8),
        (25, 60, 15),
        (30, 50, 15),
        (40, 45, 18),
        (10, 70, 7),
        (60, 20, 12),
        (75, 8, 6),
    ];
    let (pc, qty, res) = f3[s.between(0, f3.len() as i64 - 1) as usize];
    rounds.push(Round::numeric(
        s,
        format!("What is {pc}% of {qty}?"),
        // The percent located on the 0-to-100 scale it names.
        Some(Visual::Line {
            from: 0.0,
            to: 100.0,
            step: 10.0,
            marks: vec![Mark { at: pc as f64, label: format!("{pc}%"), tone: Tone::Key }],
        }),
        res,
        // Read the percent as the answer, and took the rest instead of the part.
        &[pc, qty - res],
        format!(
            "{res}. '{pc}% of {qty}' means the fraction {pc}/100 of {qty}, so multiply: {qty} \u{00d7} \
             {pc} \u{00f7} 100 = {res}. A percentage of an amount is just a FRACTION of it with the \
             denominator fixed at a hundred -- which is why 10% is the easy anchor (a tenth) and the \
             rest can be built from it. It is not {pc} itself; that is the rate, not the amount."
        ),
    ));

    // 4. The payoff: percentages make unlike fractions comparable.
    let f4: [(i64, i64, i64, i64, i64, i64, &str); 4] = [
        (17, 20, 42, 50, 85, 84, "17 out of 20"),
        (9, 10, 44, 50, 90, 88, "9 out of 10"),
        (3, 4, 7, 10, 75, 70, "3 out of 4"),
        (19, 25, 15, 20, 76, 75, "19 out of 25"),
    ];
    let (a, b, c, d, apct, cpct, winner) = f4[s.between(0, f4.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("Which is the better score: {a} out of {b}, or {c} out of {d}?"),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: format!("{a}/{b}"), value: apct as f64, tone: Tone::Subject },
                Bar { label: format!("{c}/{d}"), value: cpct as f64, tone: Tone::Other },
            ],
        }),
        winner,
        &[&format!("{c} out of {d}"), "they are the same"],
        format!(
            "{winner}. You cannot compare {a}/{b} and {c}/{d} directly -- the denominators differ -- \
             so put both over a hundred: {a}/{b} is {apct}% and {c}/{d} is {cpct}%. Now the taller \
             bar is plain. THIS is what percentages are for: a fraction out of 20 and one out of 50 \
             are incommensurable until a shared denominator of 100 lays them on the same ruler."
        ),
    ));

    // 5. What the word means.
    rounds.push(Round::worded(
        s,
        "The word 'per cent' means...",
        None,
        "out of a hundred",
        &["out of a thousand", "a hundred times as much"],
        "Out of a hundred -- 'per cent' is Latin for 'by the hundred', and the % sign is a worn-down \
         way of writing /100. So 30% is simply 30/100: not out of a thousand, and certainly not a \
         hundred times bigger. Fixing the denominator at a hundred is the entire idea, and the name \
         says it outright.",
    ));

    Lesson {
        slug: "percentage".into(),
        title: "A fraction with the bottom agreed in advance".into(),
        hook: "17 out of 20 or 42 out of 50? You cannot tell -- until both are out of a hundred. 85% beats 84%.".into(),
        idea: vec![
            "A percentage is a fraction whose denominator has been fixed at 100. 'Per cent' is Latin \
             for 'by the hundred', so 30% means 30/100 -- which is 0.3, which is three tenths: one \
             number, three costumes. Fixing the bottom number is the whole trick. A pile of fractions \
             with different denominators cannot be eyeballed against each other; rewrite every one of \
             them out of the same hundred and they drop onto a single scale where the larger is \
             simply the larger."
                .into(),
            "The idea grew out of commerce. Roman taxes were sometimes levied in hundredths, and it \
             was medieval and Renaissance Italian merchants and bankers -- computing interest, which \
             was naturally quoted 'per hundred' because the sums came in hundreds -- who made the \
             habit universal. The % sign itself is a worn-down abbreviation of 'per cento'. It is a \
             near cousin of the decimal point: both extend place value into fractions, and a \
             percentage is really just a decimal that has agreed always to use hundredths."
                .into(),
            "It is worth learning because comparison is the thing fractions are worst at and \
             percentages are best at. Is 17 out of 20 better than 42 out of 50? The denominators 20 \
             and 50 give no help, but 85% against 84% settles it instantly. That is why exam marks, \
             battery levels, interest rates, discounts, opinion polls and nutrition labels are all \
             quoted as percentages: a hundred is small enough to picture and large enough to be \
             precise to the whole number, and a shared scale makes otherwise incommensurable \
             fractions directly comparable."
                .into(),
            "You meet it everywhere money or proportion appears: a 20%-off sale, VAT added on, the \
             interest on a loan (compound interest is just a percentage applied again and again), a \
             30% chance of rain (30/100), a poll moving by three percentage points. One trap is worth \
             carrying away: a 50% rise followed by a 50% fall does NOT return you to the start, \
             because \u{00d7}1.5 then \u{00d7}0.5 is \u{00d7}0.75 -- percentages of different amounts \
             are not the same size. The neighbours you already have are `fraction_of` (a percentage \
             of an amount is a fraction of it) and `multiply_by_ten` (10% is a tenth, the anchor for \
             doing percentages in your head), and `decimals_and_fractions`, since 30% = 0.3 = 3/10."
                .into(),
        ],
        rounds,
        takeaway: "A percentage is a fraction with its denominator fixed at 100 -- 'per hundred'. \
                   Fixing the bottom puts every fraction on one scale, which is what makes any two \
                   directly comparable."
            .into(),
    }
}

/// Ratio: two amounts kept in step, compared by division not difference.
///
/// Built on `sharing` (dividing into parts) and `equal_fractions` (equivalent
/// ratios are equal fractions). The idea it carries is that a ratio is a
/// RELATIONSHIP, unchanged when both sides scale together -- and that it is
/// part-to-part, which is the one thing that separates it from a fraction and
/// the source of the commonest mistake. Next door to `percentage` (a ratio with
/// its second part fixed at 100) and the thing `rate` is built from.
fn ratio(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();

    // 1. Equivalent ratios -- scale both sides by the same number.
    let eq: [(i64, i64, i64); 6] = [
        (2, 3, 2),
        (3, 4, 2),
        (2, 5, 3),
        (3, 5, 2),
        (4, 5, 2),
        (1, 4, 3),
    ];
    let (ea, eb, ek) = eq[s.between(0, eq.len() as i64 - 1) as usize];
    rounds.push(Round::numeric(
        s,
        format!("{ea}:{eb} is the same ratio as {}:?", ea * ek),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: format!("{ea}"), value: ea as f64, tone: Tone::Subject },
                Bar { label: format!("{eb}"), value: eb as f64, tone: Tone::Other },
            ],
        }),
        eb * ek,
        // Copied the left side, and off by the scale.
        &[ea * ek, eb * ek - 1],
        format!(
            "{}. A ratio is unchanged when you multiply BOTH sides by the same number, because it \
             measures how the two amounts stand relative to each other, not their sizes. The left \
             went from {ea} to {} -- times {ek} -- so the right must do the same: {eb} \u{00d7} {ek} \
             = {}. That is exactly why {ea}:{eb}, {}:{} and beyond are all one ratio.",
            eb * ek,
            ea * ek,
            eb * ek,
            ea * ek,
            eb * ek
        ),
    ));

    // 2. Share a total in a ratio.
    let sh: [(i64, i64, i64); 7] = [
        (20, 2, 3),
        (24, 1, 2),
        (25, 2, 3),
        (30, 2, 3),
        (18, 1, 2),
        (20, 1, 4),
        (28, 3, 4),
    ];
    let (tot, sa, sb) = sh[s.between(0, sh.len() as i64 - 1) as usize];
    let part = tot / (sa + sb);
    let larger = sb * part;
    let smaller = sa * part;
    rounds.push(Round::numeric(
        s,
        format!("Share {tot} in the ratio {sa}:{sb}. How big is the LARGER share?"),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: format!("{sa}"), value: sa as f64, tone: Tone::Other },
                Bar { label: format!("{sb}"), value: sb as f64, tone: Tone::Subject },
            ],
        }),
        larger,
        // Split evenly (ignored the ratio), and gave the smaller share.
        &[smaller, larger - sa],
        format!(
            "{larger}. The ratio {sa}:{sb} cuts {tot} into {sa} + {sb} = {} equal parts, so one part \
             is {tot} \u{00f7} {} = {part}. The larger share is {sb} of those parts: {sb} \u{00d7} \
             {part} = {larger} (the smaller is {smaller}, and together they make {tot}). Sharing in a \
             ratio is just sharing into UNEQUAL parts -- count the parts first.",
            sa + sb,
            sa + sb
        ),
    ));

    // 3. Scaling, in step -- the recipe.
    let rc: [(i64, i64, i64); 5] = [
        (2, 3, 6),
        (4, 6, 2),
        (3, 2, 9),
        (2, 5, 8),
        (5, 2, 10),
    ];
    let (p0, eggs, p1) = rc[s.between(0, rc.len() as i64 - 1) as usize];
    let need = eggs * p1 / p0;
    rounds.push(Round::numeric(
        s,
        format!("A recipe for {p0} people needs {eggs} eggs. How many eggs for {p1} people?"),
        None,
        need,
        // Added the extra people, and scaled the wrong thing.
        &[eggs + (p1 - p0), eggs * p1],
        format!(
            "{need}. Feeding {p1} instead of {p0} is scaling by {p1} \u{00f7} {p0} = {}, and to keep \
             the recipe tasting the same EVERYTHING scales by that factor in step: {eggs} \u{00d7} {} \
             = {need} eggs. You do not add on the extra mouths ({eggs} + {} would be wrong) -- a \
             ratio multiplies, it does not add.",
            p1 / p0,
            p1 / p0,
            p1 - p0
        ),
    ));

    // 4. Part-to-part vs part-to-whole -- the classic trap.
    let pw: [(i64, i64); 6] = [(2, 3), (1, 3), (3, 5), (2, 5), (1, 4), (3, 4)];
    let (ba, gi) = pw[s.between(0, pw.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("In a class the ratio of boys to girls is {ba}:{gi}. What fraction of the class is boys?"),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: "boys".into(), value: ba as f64, tone: Tone::Subject },
                Bar { label: "girls".into(), value: gi as f64, tone: Tone::Other },
            ],
        }),
        format!("{ba}/{}", ba + gi),
        // The ratio read as a fraction (the trap), and the girls' fraction.
        &[&format!("{ba}/{gi}"), &format!("{gi}/{}", ba + gi)],
        format!(
            "{ba}/{}. A ratio is part-to-PART: {ba}:{gi} says boys to girls, so the whole class is \
             {ba} + {gi} = {} parts and boys are {ba} of them -- {ba}/{}. The tempting {ba}/{gi} is \
             the ratio written as a fraction, which answers 'boys compared to girls', a different \
             question. Keeping part-to-part apart from part-to-whole is the single commonest slip \
             with ratios.",
            ba + gi,
            ba + gi,
            ba + gi
        ),
    ));

    // 5. What actually stays fixed when a ratio scales.
    rounds.push(Round::worded(
        s,
        "Why are 2:3 and 10:15 the same ratio?",
        None,
        "both sides were multiplied by the same number",
        &["the difference between the sides is equal", "five was added to each side"],
        "Because 10:15 is 2:3 with both sides times 5, and multiplying both sides by one number \
         leaves a ratio unchanged. It is NOT that the differences match (3\u{2212}2 = 1 but \
         15\u{2212}10 = 5) nor that the same amount was added -- a ratio is about dividing, not \
         subtracting, so what must stay constant is the FACTOR between the sides, not the gap.",
    ));

    Lesson {
        slug: "ratio".into(),
        title: "Two amounts kept in step".into(),
        hook: "2:3 is not two things and three things -- it is a relationship that survives doubling, trebling, scaling to any size.".into(),
        idea: vec![
            "A ratio compares two quantities by DIVISION rather than difference. 2:3 means that for \
             every 2 of the first there are 3 of the second -- and the heart of it is that this \
             survives scaling: 2:3, 4:6 and 10:15 are all one and the same ratio, because both sides \
             were multiplied by the same number and their relationship did not change. That is the \
             whole idea in a sentence: a ratio is about how two amounts stand relative to each other, \
             so it stays fixed while their actual sizes change together."
                .into(),
            "It is one of the oldest pieces of mathematics, older than algebra and older than a \
             usable notation for fractions. The Greeks reasoned almost entirely in ratios -- the \
             whole of Book V of Euclid's Elements is a theory of ratio and proportion, built because \
             'numbers' then meant whole numbers and a ratio was how you spoke of 'twice as much' or \
             'three parts to two' without them. Pythagoras found music hiding in it: pluck a string, \
             then halve it, and the two notes are an octave apart -- a ratio of 2:1 -- while 3:2 is a \
             perfect fifth. Consonance is simple ratio, which is as pure as applied mathematics gets."
                .into(),
            "It is worth learning because 'keep two things in step' is one of the most reused shapes \
             in all of practical life, and a ratio is the exact tool for it: scaling a recipe up for \
             more guests, reading a map drawn at 1:50000, mixing paint or concrete, gearing a \
             bicycle, converting currency, recognising similar triangles. Every one is the same move \
             -- hold the ratio fixed and let the sizes grow. And the part-to-part nature heads off \
             the commonest error: boys to girls 2:3 means boys are 2/5 of the class, never 2/3."
                .into(),
            "You meet it as map and model scales, screen aspect ratios (16:9), gear and lever ratios, \
             betting odds, the financial ratios that describe a company, and the 'unitary method' you \
             use to compare shop prices. Two neighbours sharpen it: a percentage is just a ratio with \
             its second part pinned at 100 (so it can be compared with any other), and a `rate` -- \
             which this unlocks -- is a ratio between quantities in DIFFERENT units, like miles per \
             hour. The ones you already have are `sharing`, since dividing in a ratio is sharing into \
             unequal parts, and `equal_fractions`, since equivalent ratios are equal fractions wearing \
             a colon."
                .into(),
        ],
        rounds,
        takeaway: "A ratio compares two amounts by division and stays the same when both sides scale \
                   by one number. It is part-to-part -- keep that clear of part-to-whole, or 2:3 \
                   becomes a wrong 2/3."
            .into(),
    }
}

fn chance(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();

    // 1. The definition: favourable outcomes over all EQUALLY LIKELY outcomes.
    //    Fractions are pre-reduced in the table so the lesson needs no gcd and
    //    every answer is a whole, clean fraction (rule 3).
    let spin: [(i64, i64, &str, &str, &str); 6] = [
        // total, shaded, answer, trap "shaded:rest", trap "the complement"
        (6, 2, "1/3", "2/4", "4/6"),
        (4, 1, "1/4", "1/3", "3/4"),
        (8, 2, "1/4", "2/6", "6/8"),
        (10, 2, "1/5", "2/8", "8/10"),
        (9, 3, "1/3", "3/6", "6/9"),
        (6, 1, "1/6", "1/5", "5/6"),
    ];
    let (tot, fav, ans, t1, t2) = spin[s.between(0, spin.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("A fair spinner has {tot} equal parts and {fav} are shaded. How likely is it to stop on a shaded part?"),
        Some(Visual::Pie { total: tot as u32, shaded: fav as u32 }),
        ans,
        &[t1, t2],
        format!(
            "{ans}. Every part is equally likely, so the chance is just how many parts count as a win \
             over how many parts there are in all: {fav} out of {tot}, which is {ans}. That fraction \
             IS the definition of chance -- favourable outcomes over EQUALLY LIKELY outcomes. {t1} \
             compares shaded to unshaded, which is a ratio and not a chance; {t2} is the chance of the \
             OTHER thing happening, landing on an unshaded part."
        ),
    ));

    // 2. The complement -- the chance of the thing NOT happening.
    let comp: [(i64, i64, &str, &str, &str); 6] = [
        // total, shaded, answer=NOT shaded, trap "forgot to complement", trap "shaded:rest"
        (5, 2, "3/5", "2/5", "2/3"),
        (8, 3, "5/8", "3/8", "3/5"),
        (10, 3, "7/10", "3/10", "3/7"),
        (7, 2, "5/7", "2/7", "2/5"),
        (9, 4, "5/9", "4/9", "4/5"),
        (8, 1, "7/8", "1/8", "1/7"),
    ];
    let (ct, cf, cans, c1, c2) = comp[s.between(0, comp.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("That same spinner now has {ct} equal parts with {cf} shaded. How likely is it to stop on a part that is NOT shaded?"),
        Some(Visual::Pie { total: ct as u32, shaded: cf as u32 }),
        cans,
        &[c1, c2],
        format!(
            "{cans}. One part out of every {ct} either is shaded or is not, and nothing else can \
             happen, so the two chances must add to a whole: {c1} land on shaded, which leaves {cans} \
             for the rest. This is the complement rule -- the chance of NOT is one minus the chance \
             of yes -- and it is the quickest way to count the hard case by counting the easy one and \
             taking it off the whole."
        ),
    ));

    // 3. The heart of the brief: a chance is a fraction of the WAYS it can go.
    //    Two coins have four equally likely ways, not three outcomes.
    let coin: [(&str, &str, &str, &str); 3] = [
        // event, answer, trap "three head-counts counted equal", trap other
        ("exactly one head", "1/2", "1/3", "1/4"),
        ("two heads", "1/4", "1/3", "1/2"),
        ("at least one head", "3/4", "2/3", "1/2"),
    ];
    let (ev, vans, v1, v2) = coin[s.between(0, coin.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("Flip two coins. The ways they can land are HH, HT, TH, TT. How likely is {ev}?"),
        None,
        vans,
        &[v1, v2],
        format!(
            "{vans}. The trick is to count the equally likely WAYS, and there are four: HH, HT, TH, TT. \
             Write them out and the answer reads straight off -- {ev} happens in the matching ways out \
             of all four. The classic slip is {v1}: it treats 'none, one, two heads' as three equal \
             outcomes, but one head happens TWO ways (HT and TH) and so is twice as likely as two \
             heads. Listing the ways is what keeps you honest."
        ),
    ));

    // 4. The trap the brief warns against by name: "two outcomes" is not "two
    //    EQUALLY LIKELY outcomes". A correct-feeling 1/2 that is simply wrong.
    rounds.push(Round::worded(
        s,
        "A penalty is either scored or missed -- two outcomes. Does that make the chance of scoring 1/2?",
        None,
        "no -- the two outcomes are not equally likely",
        &["yes -- there are exactly two outcomes", "yes -- one of the two must happen"],
        "No. Favourable-over-total only works when the outcomes are EQUALLY LIKELY, and scoring a \
         penalty is not a coin flip -- a good taker scores far more than half. 'Two outcomes' is not \
         'two equally likely outcomes', and forgetting that is the single commonest error in all of \
         probability: the chance of rain is not 1/2 because 'it rains or it doesn't', and a lottery \
         is not 1/2 because 'you win or you don't'.",
    ));

    // 5. The scale itself: chance lives in [0, 1], 0 impossible, 1 certain.
    let scale: [(&str, &str, &str); 2] = [
        ("every ball in the bag is red", "1 -- it is certain", "0 -- it is impossible"),
        ("no ball in the bag is red", "0 -- it is impossible", "1 -- it is certain"),
    ];
    let (sit, sans, sother) = scale[s.between(0, scale.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("A bag holds balls and {sit}. How likely is it that the ball you pull out is red?"),
        None,
        sans,
        &["1/2 -- it could go either way", sother],
        format!(
            "{sans}. Chance is a number from 0 to 1 and nothing outside it: 0 means it can never \
             happen, 1 means it must, and everything in between is a fraction of the ways. Here the \
             outcome is forced, so there is no 'either way' about it -- 1/2 is the answer only when \
             two things really are equally likely, which is exactly what is NOT true when the bag \
             leaves you no choice."
        ),
    ));

    Lesson {
        slug: "chance".into(),
        title: "How likely, as a fraction".into(),
        hook: "Chance is not a feeling. It is a number between 0 and 1 -- the fraction of the ways something could happen out of all the equally likely ways it could go.".into(),
        idea: vec![
            "The chance of something is a number that measures how likely it is, on a scale from 0 \
             (it cannot happen) to 1 (it is certain). When the possible outcomes are EQUALLY LIKELY, \
             that number is a plain fraction: how many outcomes count as the thing you want, over how \
             many outcomes there are in all. A fair die shows a six in 1 of its 6 equally likely \
             faces, so the chance is 1/6. The three words doing all the work are 'equally likely' -- \
             get the list of equally likely ways right and the chance is just counting; get it wrong \
             and every answer after is wrong too."
                .into(),
            "It began at the gaming table. In 1654 two Frenchmen, Blaise Pascal and Pierre de Fermat, \
             exchanged letters over a gambler's puzzle -- the 'problem of points': if a game of chance \
             is stopped early, how should the stakes be split between the players given the score so \
             far? Girolamo Cardano, a compulsive gambler, had already written on dice a century \
             before. Out of that correspondence grew the whole mathematics of uncertainty, which is a \
             striking thing: the tool we now use for insurance, medicine and physics was invented to \
             settle a bet fairly."
                .into(),
            "It is worth learning because it is the only honest language for anything that has not \
             happened yet. Almost nothing in life is certain, and the alternative to probability is \
             not certainty -- it is vague words like 'likely' and 'probably' that two people read \
             differently. A chance pins the vagueness to a number you can compare, add and act on. It \
             is also the best defence there is against being fooled: the gambler sure a red is 'due' \
             after six blacks, the headline that doubles a tiny risk, the 'it's 50/50, it either \
             happens or it doesn't' -- all of them are probability done wrong, and you cannot spot \
             wrong until you know right."
                .into(),
            "You meet it everywhere a forecast is made: the 70% chance of rain, the premium an insurer \
             charges, how much to trust a medical test that is '95% accurate', the odds on a bet, the \
             sampling that passes or fails a factory batch, and the deep down of quantum mechanics, \
             where a chance is all nature will tell you. Its nearest neighbour you already hold is the \
             `fraction` -- a chance simply IS a fraction, of favourable ways over all ways -- and \
             `compare_fractions` is how you say one event is likelier than another. Weight each \
             outcome by its chance and add, and you have `expected_value`, the average of what has not \
             happened yet."
                .into(),
        ],
        rounds,
        takeaway: "Chance is favourable outcomes over EQUALLY LIKELY outcomes, a number from 0 \
                   (impossible) to 1 (certain). Count the ways it can go -- two coins have four ways, \
                   not three -- and never assume 1/2 just because there are two outcomes."
            .into(),
    }
}

fn between_any_two(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();

    // 1. The midpoint of two whole numbers an even gap apart -- averaging, and
    //    the answer is a whole number so the figure can be read straight off.
    let mids: [(i64, i64); 6] = [(4, 6), (10, 14), (6, 10), (20, 30), (8, 12), (14, 20)];
    let (a, b) = mids[s.between(0, mids.len() as i64 - 1) as usize];
    let mid = (a + b) / 2;
    // A PLACING round since 2026-12-29, spreading the place gesture onto this
    // lesson as the round-shape plan asks. The fit is exact: only the two ends
    // are marked, the midpoint is left blank, and the whole question is "where
    // does it sit?" -- so the reader now DRAGS a finger to the balance point
    // and feels it land equidistant, rather than reading the answer off four
    // buttons. The old distractors (added instead of averaged, the gap itself,
    // one short) survive in the `why`, and placing catches exactly them: a
    // finger at a + b is off the end, at b - a is nowhere near the middle, and
    // one short slides back. The midpoint of an even gap is a whole number on a
    // line that steps by one and spans at most fifteen ticks, so it is always
    // one the renderer draws and `Round::place`'s guarantee holds.
    rounds.push(Round::place(
        format!("What number sits exactly halfway between {a} and {b}?"),
        Visual::Line {
            from: (a - 2) as f64,
            to: (b + 2) as f64,
            step: 1.0,
            marks: vec![
                Mark { at: a as f64, label: format!("{a}"), tone: Tone::Subject },
                Mark { at: b as f64, label: format!("{b}"), tone: Tone::Other },
            ],
        },
        mid as f64,
        format!(
            "{mid}. Halfway between two numbers is their average: add them and halve, ({a} + {b}) \u{00f7} \
             2 = {mid}. It is the balance point -- exactly as far above {a} as it is below {b}, both {} \
             away. That midpoint is the key to the whole idea here, because you can take it between \
             ANY two numbers, however close.",
            mid - a
        ),
    ));

    // 2. The jewel: even two neighbouring whole numbers have something between.
    let adj: [i64; 6] = [7, 3, 5, 12, 9, 25];
    let n = adj[s.between(0, adj.len() as i64 - 1) as usize];
    rounds.push(Round::worded(
        s,
        format!("Is there a number between {n} and {}, or are they right next to each other?", n + 1),
        None,
        format!("yes -- {n}.5 sits between them"),
        &[
            "no -- they are neighbours with nothing between",
            "only if you are allowed to count backwards",
        ],
        format!(
            "Yes -- {n}.5 is between them, and so are {n}.1, {n}.9, {n}.37 and endlessly more. Whole \
             numbers have a 'next one', which is what fools people: {} does follow {n} in COUNTING. \
             But the number line is not a row of beads -- between any two points on it there is always \
             more line, and so always another number. 'Next to each other' is a fact about counting, \
             not about numbers.",
            n + 1
        ),
    ));

    // 3. Go finer: between two decimals a tenth apart, their midpoint is a
    //    hundredth. The point is you can always subdivide again.
    let dec: [i64; 6] = [3, 6, 1, 8, 4, 7];
    let d = dec[s.between(0, dec.len() as i64 - 1) as usize];
    let upper = format!("0.{}", d + 1);
    rounds.push(Round::worded(
        s,
        format!("Name a number between 0.{d} and 0.{}.", d + 1),
        Some(Visual::Line {
            from: 0.0,
            to: 1.0,
            step: 0.1,
            marks: vec![
                Mark { at: d as f64 / 10.0, label: format!("0.{d}"), tone: Tone::Subject },
                Mark { at: (d + 1) as f64 / 10.0, label: upper.clone(), tone: Tone::Other },
            ],
        }),
        format!("0.{d}5"),
        &[upper.as_str(), "there is no room for one"],
        format!(
            "0.{d}5 is halfway between them, and the move never stops: between 0.{d} and 0.{d}5 lies \
             0.{d}25, and so on for ever. Every time two numbers look adjacent you can go one decimal \
             place finer and find room between them. This is what 'the number line has no gaps' means \
             -- you can always zoom in again."
        ),
    ));

    // 4. The consequence worth the whole lesson: there is no smallest positive
    //    number, because you can always halve.
    rounds.push(Round::worded(
        s,
        "What is the SMALLEST number bigger than zero?",
        None,
        "there isn't one -- whatever you pick, half of it is smaller",
        &["a tiny decimal, 0.000...1", "the smallest fraction there is"],
        "There is no smallest positive number. Name any candidate, however tiny, and half of it is \
         smaller and still bigger than zero -- so your candidate was not the smallest after all. \
         '0.000...1' is not a number (the dots never end, so the final 1 never arrives), and there is \
         no 'smallest fraction' for the same reason. This is the deep difference between counting \
         numbers, which have a next one, and the number line, which does not.",
    ));

    // 5. The engine behind all of it: the midpoint is the average.
    rounds.push(Round::worded(
        s,
        "Given any two different numbers, how do you always find one that lies between them?",
        None,
        "take their average -- add them and halve",
        &["take their difference", "add one to the smaller"],
        "Average them: (a + b) \u{00f7} 2 lands exactly between any two numbers a and b, because it \
         is as far above one as below the other. 'Add one to the smaller' only works for whole \
         numbers and fails the moment they are closer than 1 apart; the difference b \u{2212} a is the \
         GAP, not a number inside it. The average is the one move that never fails, which is precisely \
         why no two numbers can ever be truly adjacent.",
    ));

    Lesson {
        slug: "between-any-two".into(),
        title: "No gaps, and no next number".into(),
        hook: "Name any two different numbers and there is always one between them -- their average -- so unlike counting, the number line has no 'next' number and no smallest step.".into(),
        idea: vec![
            "Between any two different numbers there is always a third: their average, which sits \
             exactly halfway. And since you can do it again to the two halves, and again, there are \
             in fact infinitely many numbers between any two you name -- even between 0.1 and 0.2, \
             even between a number and one a billionth larger. This property has a name, DENSITY, and \
             it is the thing that makes the number line a continuous line rather than a row of \
             separate beads. Its sharpest consequence: there is no 'next' number after a given one, \
             and no smallest number bigger than zero, because whatever you propose, its half is \
             smaller still."
                .into(),
            "The idea is old and was genuinely disturbing. Zeno of Elea, around 450 BC, built \
             paradoxes on it -- to cross a room you must first cross half, then half of what is left, \
             for ever -- and the Greeks' discovery that a square's diagonal could not be written as a \
             ratio of whole numbers forced them to admit the line held more than fractions. It took \
             until the 19th century and Dedekind and Cantor to pin down exactly what a 'real number' \
             is and to show that even the dense rationals leave gaps the irrationals fill. The \
             innocent question 'is there a number between these two?' runs straight into the \
             foundations of mathematics."
                .into(),
            "It is worth learning because it is the exact border between the discrete and the \
             continuous -- between things you count and things you measure -- and almost every \
             confusion about infinity, limits and precision lives on that border. Once you see that \
             there is no next real number, you stop asking what comes 'just after' 0.999..., you \
             understand why a measurement always has more decimal places waiting, and you have the \
             intuition that calculus is built on: you can get as close as you like to a value without \
             any smallest step standing in the way."
                .into(),
            "You meet it whenever 'how precise?' has no final answer: a length is 3cm, or 3.1, or \
             3.14, as far as your instrument reaches. It is why computers, which store numbers in \
             finitely many bits, CANNOT hold every number on the line and must round -- the source of \
             floating-point error. It underlies the limits at the heart of calculus and the smooth \
             curves of a probability density. Its nearest neighbour you already hold is the `average`: \
             the midpoint is nothing but the average of the two endpoints. And `decimals_and_fractions` \
             is where you first saw that you can always write one more place."
                .into(),
        ],
        rounds,
        takeaway: "Between any two numbers lies their average, so there are infinitely many between \
                   any two -- the line is dense. That is why there is no next number and no smallest \
                   step above zero."
            .into(),
    }
}

/// The jewel of the number system: a PROOF that root two is not any fraction.
///
/// Sits above `square-root` (what root two is), `prime-factors` (every number is
/// one unique bag of primes) and `odd-even` (an odd number squared is odd) --
/// and it is reachable from exactly those, which is to say reachable by a bright
/// child, which is the whole reason it is worth having. It is the oldest proof
/// by contradiction there is: assume root two IS a fraction in lowest terms, and
/// watch the assumption destroy itself. The spine is the odd-even lever; the
/// closing round names the prime-factor view, the neighbour the reader now has.
fn not_a_fraction(s: &mut Seed) -> Lesson {
    // One seed-varied grounding fact so the lesson re-rolls like the rest: an
    // odd number, to make "odd squared is odd" concrete before the proof leans
    // on it. The proof itself is about root two and cannot move.
    let odds: [i64; 5] = [3, 5, 7, 9, 11];
    let n = odds[s.between(0, odds.len() as i64 - 1) as usize];

    let rounds = vec![
        // 1. The lever the whole proof turns on: parity survives squaring.
        Round::worded(
            s,
            format!(
                "First the one fact the proof needs. Take an ODD number, say {n}. Is {n} \u{00d7} {n} = {} \
                 odd or even?",
                n * n
            ),
            None,
            "odd",
            &["even", "it depends on the number"],
            format!(
                "Odd. An odd number times an odd number is always odd -- {n} \u{00d7} {n} = {}, and 3\u{00d7}3=9, \
                 5\u{00d7}5=25, all odd. Turn that around and you have the lever for everything below: if a \
                 square comes out EVEN, the number that was squared cannot have been odd, so it must \
                 have been even. 'Even square \u{21d2} even root' is the single fact the proof uses, twice.",
                n * n
            ),
        ),
        // 2. Set up the contradiction: assume it IS a fraction, lowest terms.
        Round::worded(
            s,
            "Now suppose, to see what breaks, that \u{221a}2 CAN be written as a fraction p/q, already \
             cancelled down to lowest terms (p and q share no common factor). Square both sides: \
             2 = p\u{00b2}/q\u{00b2}, so p\u{00b2} = 2q\u{00b2}. What does that tell you about p\u{00b2}?",
            None,
            "it is even -- it is 2 times something",
            &["it is odd", "it must be a prime"],
            "p\u{00b2} = 2q\u{00b2} is two times a whole number, so p\u{00b2} is even. The whole method is this: we do \
             not know \u{221a}2 is a fraction -- we are ASSUMING it, and following the assumption until it \
             contradicts itself. That is proof by contradiction, and the Greeks' name for it, \
             reductio ad absurdum, is literally 'reduction to the absurd'.",
        ),
        // 3. First use of the lever: p is even, so p = 2k.
        Round::worded(
            s,
            "p\u{00b2} is even. By the fact from the first round, what must p itself be?",
            None,
            "even, so we can write p = 2k",
            &["odd", "either odd or even"],
            "p is even. An odd p would give an odd p\u{00b2} (round one), but p\u{00b2} is even -- so p is even, and \
             every even number is 2 times something: p = 2k. We have squeezed real information out of \
             the assumption. Now substitute it back and the same lever fires a second time.",
        ),
        // 4. Second use: q is even too -- and that is the absurdity.
        Round::worded(
            s,
            "Put p = 2k into p\u{00b2} = 2q\u{00b2}: that gives 4k\u{00b2} = 2q\u{00b2}, so q\u{00b2} = 2k\u{00b2}. So q is even as well. \
             Both p and q are even -- but what did we SAY about p/q at the start?",
            None,
            "that it was in lowest terms -- yet both being even means they share a factor 2",
            &[
                "that p was bigger than q",
                "nothing we can check now",
            ],
            "There it is. q\u{00b2} = 2k\u{00b2} is even, so q is even -- by the very same lever. But we chose p/q in \
             LOWEST terms, with no common factor, and we have just shown both are divisible by 2. The \
             assumption has contradicted itself: it cannot be true. (It is really infinite descent -- \
             cancel the 2 and you could run the argument again, for ever, which no whole numbers allow.)",
        ),
        // 5. The conclusion, and the prime-factor view that is the neighbour.
        Round::worded(
            s,
            "So what has been proved about \u{221a}2?",
            None,
            "it cannot be written as any fraction of whole numbers -- it is irrational",
            &[
                "that \u{221a}2 is exactly 1.41",
                "that \u{221a}2 is a fraction with very large numbers",
            ],
            "\u{221a}2 is irrational: NO fraction of whole numbers equals it, so its decimal 1.41421356... \
             runs for ever without repeating. The neighbour you now hold makes it even starker -- by \
             prime factors, a square has every prime an EVEN number of times, so p\u{00b2} and q\u{00b2} both do; \
             but p\u{00b2} = 2q\u{00b2} gives p\u{00b2} one EXTRA factor of 2, an odd count against an even one. Same \
             contradiction, seen through the fundamental theorem. This discovery reputedly horrified \
             the Pythagoreans, who had believed every length was a ratio of whole numbers.",
        ),
    ];

    Lesson {
        slug: "not-a-fraction".into(),
        title: "The number that is no fraction".into(),
        hook: "The diagonal of a 1-by-1 square is \u{221a}2 -- a real, drawable length. Yet no fraction of \
               whole numbers equals it, and you can PROVE that in five steps a child can follow."
            .into(),
        idea: vec![
            "\u{221a}2 is the number that, times itself, makes 2 -- the length of the diagonal of a unit \
             square, so it is as real as any ruler. The astonishing claim is that it is not a fraction: \
             there are no whole numbers p and q with p/q = \u{221a}2, however large you let them be. A number \
             that is a ratio of whole numbers is called RATIONAL; \u{221a}2 is the first and simplest number \
             shown to be IRRATIONAL, meaning 'not a ratio'. Its decimal, 1.41421356..., therefore never \
             ends and never falls into a repeating block -- because a repeating or terminating decimal \
             is exactly what a fraction gives."
                .into(),
            "Where it comes from: this is one of the oldest theorems in mathematics, from the Pythagorean \
             school around 500 BC, and it was a genuine crisis. Their creed was that number -- meaning \
             whole numbers and their ratios -- was the fabric of reality, and here was a length, sitting \
             in the simplest square imaginable, that no ratio could name. Legend has it the man who let \
             the secret out, Hippasus, was drowned for it. The proof you just walked is essentially the \
             one Euclid wrote down in the Elements, Book X -- reductio ad absurdum, assume-and-destroy."
                .into(),
            "Why it is worth learning: not for \u{221a}2 itself but for the SHAPE of the argument, which is the \
             most important move in mathematics. You cannot check infinitely many fractions one by one \
             to show none works; instead you assume one does, in lowest terms, and force the assumption \
             to contradict itself. That is proof by contradiction, and once you have felt it here you \
             have the tool that proves the primes never run out, that some infinities are bigger than \
             others, and that some problems no program can ever solve. It is also the honest answer to \
             'is every number a fraction?' -- no, and most are not."
                .into(),
            "Where it is used: irrational numbers are not exotic -- they are the rule, and the fractions \
             are the rare exceptions. \u{221a}2 is the paper-size ratio (A4 folded in half is another A-sheet \
             precisely because its sides are in ratio \u{221a}2 : 1), the diagonal of every square screen and \
             tile, and the step between musical semitones is \u{221a}[12]{2}. The neighbour you already have is \
             `prime-factors`: the cleanest version of this proof counts the prime 2 on each side of \
             p\u{00b2} = 2q\u{00b2} and finds an even count forced to equal an odd one -- the fundamental theorem of \
             arithmetic doing the work. `square-root` is where \u{221a}2 came from; this is why it will not sit \
             still as a fraction."
                .into(),
        ],
        rounds,
        takeaway: "Assume \u{221a}2 = p/q in lowest terms; then p\u{00b2} = 2q\u{00b2} forces both p and q even, so they \
                   shared a factor after all -- a contradiction. \u{221a}2 is irrational: no fraction equals it, \
                   and its decimal never ends or repeats. The lever is 'even square \u{21d2} even root'."
            .into(),
    }
}

/// A rate: a ratio between quantities in DIFFERENT units, reduced to 'per one'.
///
/// Sits above `ratio` (which compares like with like and ends by naming this as
/// the thing it unlocks) and `percentage` (a ratio with its second part pinned
/// at 100). The one idea is 'per ONE': fix the second quantity at a single unit
/// -- one hour, one kilo, one minute -- and a single number then stands for the
/// whole relationship, which is what makes miles-per-hour comparable and
/// scalable. The closing round is the bridge the derivative is built on: a
/// steady rate drawn against time is a straight line whose steepness IS the rate,
/// so `slope` (next on the ladder) and `the_derivative` are this idea made
/// geometric. Rounds are mostly numeric with whole-number per-one values; the
/// first carries a Bars figure so the two rates can be compared by length.
fn rate(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();

    // 1. The core move: reduce two different totals to 'per one' and compare.
    //    The figure shows the per-one values as bars, so the comparison the
    //    prompt asks for is the comparison the eye can make.
    let cmp: [(i64, i64, i64, i64); 5] = [
        // (miles_a, hours_a, miles_b, hours_b) -- both speeds whole, b faster.
        (150, 3, 120, 2),
        (120, 3, 90, 2),
        (200, 4, 180, 3),
        (160, 4, 150, 3),
        (100, 5, 90, 3),
    ];
    let (ma, ha, mb, hb) = cmp[s.between(0, cmp.len() as i64 - 1) as usize];
    let va = ma / ha;
    let vb = mb / hb;
    rounds.push(Round::numeric(
        s,
        format!("Car A does {ma} miles in {ha} hours, car B {mb} in {hb}. Faster, in mph?"),
        Some(Visual::Bars {
            bars: vec![
                Bar { label: format!("A {va}"), value: va as f64, tone: Tone::Other },
                Bar { label: format!("B {vb}"), value: vb as f64, tone: Tone::Subject },
            ],
        }),
        vb,
        // The slower car, and the raw mile totals that tempt before you divide.
        &[va, (va + vb) / 2],
        format!(
            "{vb}. Different distances over different times cannot be compared head to head -- until \
             you reduce each to PER ONE HOUR. A is {ma} \u{00f7} {ha} = {va} mph, B is {mb} \u{00f7} {hb} = {vb} \
             mph, and now the bars line up: B is faster. That is the whole move of a rate -- pin the \
             second quantity at one, and a single number speaks for the lot.",
        ),
    ));

    // 2. The unit rate itself, from a total.
    let ur: [(i64, i64); 6] = [(24, 4), (36, 6), (30, 5), (42, 6), (40, 8), (27, 3)];
    let (vol, min) = ur[s.between(0, ur.len() as i64 - 1) as usize];
    let per = vol / min;
    rounds.push(Round::numeric(
        s,
        format!("A tap fills {vol} litres in {min} minutes. Litres per minute?"),
        None,
        per,
        &[vol + min, vol - min],
        format!(
            "{per}. 'Per minute' means FOR ONE minute, so divide the {vol} litres by the {min} minutes: \
             {vol} \u{00f7} {min} = {per}. Dividing is how you get to 'per one', and once you have the \
             per-one figure the rate is captured in a single number -- it no longer matters that the \
             measurement happened to take {min} minutes.",
        ),
    ));

    // 3. A rate multiplies to predict -- the add-vs-multiply trap again.
    let future = per * (min + 2);
    rounds.push(Round::numeric(
        s,
        format!("At {per} litres per minute, how many litres in {} minutes?", min + 2),
        None,
        future,
        // Added the minutes on, and forgot to scale at all.
        &[per + (min + 2), per],
        format!(
            "{future}. A rate MULTIPLIES: {per} litres for each of the {} minutes is {per} \u{00d7} {} = \
             {future}. You do not add the minutes on ({per} + {} would be wrong) -- 'per one' times the \
             number of ones is the whole point, which is exactly the scaling you met in `ratio`, now \
             across two different units.",
            min + 2,
            min + 2,
            min + 2,
        ),
    ));

    // 4. What makes a rate a rate -- unlike units -- distinct worded set.
    rounds.push(Round::worded(
        s,
        "What separates a rate from an ordinary ratio?",
        None,
        "it compares two DIFFERENT kinds of thing -- miles against hours",
        &[
            "its two sides are always equal",
            "it can only use whole numbers",
        ],
        "A ratio compares like with like (boys to girls, both people); a rate compares UNLIKE units -- \
         miles per hour, pounds per kilo, beats per minute -- and fixes the second at one so a single \
         number carries the relationship. That 'per' is the signature of a rate, and it is why speed, \
         price and density are each just one number rather than a pair.",
    ));

    // 5. The bridge to slope and the derivative -- name the neighbour.
    rounds.push(Round::worded(
        s,
        "A steady rate, drawn as distance against time, is what shape?",
        None,
        "a straight line -- and the rate is its steepness",
        &[
            "a curve that bends steeper and steeper",
            "a flat, horizontal line",
        ],
        "A straight line. A constant rate adds the same distance every hour, so equal steps across give \
         equal steps up -- which is a straight line, and its steepness (rise per one across) IS the \
         rate. This is the doorway to calculus: when the rate itself changes moment to moment the line \
         bends into a curve, and the rate right now becomes the steepness of the tangent there. That \
         steepness is `slope`, and measuring it on a curve is what a derivative does -- so a rate is \
         the plain-language ancestor of both.",
    ));

    Lesson {
        slug: "rate".into(),
        title: "Per one".into(),
        hook: "Miles per hour, pounds per kilo, beats per minute -- a rate pins the second thing at ONE \
               so a single number can speak for the whole relationship."
            .into(),
        idea: vec![
            "A rate is a ratio between two quantities measured in DIFFERENT units -- distance and time, \
             money and weight, drips and minutes -- boiled down to 'per one' of the second. 'Sixty \
             miles per hour' does not describe a particular journey; it says that FOR EACH ONE hour, \
             sixty miles go by. Fixing the second quantity at a single unit is the whole trick, because \
             it turns a relationship between two changing amounts into one fixed number you can compare, \
             scale and reason with. Get the per-one figure by dividing, and use it by multiplying."
                .into(),
            "The idea is old wherever trade and motion are. Merchants have always needed a price per \
             measure to compare a big sack with a small one, and the study of motion turned on it: \
             Nicole Oresme in the 14th century, and Galileo decisively in the 17th, treated speed as \
             distance per time and drew it against time, which is the picture the last round points at. \
             The word itself is from the Latin 'rata', a reckoned amount -- the same root as 'ratio' and \
             'ration', because a rate is a ratio you have settled down to a single unit."
                .into(),
            "It is worth learning because 'per one' is the universal way to make unlike things \
             comparable, and almost every number in public life is secretly a rate: speed limits, wages, \
             interest, inflation, mortality, fuel economy, exchange rates, a heartbeat. Miss the 'per \
             one' and you compare raw totals and get fooled -- the bigger shop bill is not the dearer \
             shop, the longer drive is not the faster car. More deeply, a rate is the first form of the \
             single most important idea in calculus: a rate of CHANGE. Grasp 'per one' here and the \
             derivative later is not a new idea, only a sharper one."
                .into(),
            "You meet rates as speed (mph, m/s), unit prices (the small print on a supermarket shelf), \
             density (people per square kilometre), flow (litres per minute), wages (pounds per hour), \
             interest and exchange rates, dosage (mg per kg), and every 'miles per gallon' comparison. \
             The neighbour you already hold is `ratio`, which ends by naming this as what it unlocks: a \
             rate is a ratio across different units. `percentage` is its cousin, a ratio pinned at 100 \
             rather than at 1. And it opens straight onto `slope` and `the_derivative`, where a rate \
             becomes the steepness of a line -- or, on a curve, of its tangent."
                .into(),
        ],
        rounds,
        takeaway: "A rate is a ratio across different units, reduced to 'per one': divide to find it, \
                   multiply to use it. It makes unlike things comparable, and drawn against time a \
                   steady rate is a straight line whose steepness is the rate -- the seed of the \
                   derivative."
            .into(),
    }
}

/// Slope: steepness written as a single number, rise divided by run.
///
/// The last node off `ladder::TO_BUILD`, and the rung between `the_straight_line`
/// and `the_derivative`. Where `the_straight_line` reads a line's slope off the
/// picture as 'one step right, how far up', this lesson is the NUMBER itself:
/// measured as rise \u{00f7} run between any two points, the same wherever you measure
/// it on a line (which is why one number describes the whole line), signed by
/// direction, and -- on a curve -- the thing 'the slope at a point' means, which
/// is exactly the question a derivative answers. It leans on `rate`: a slope is a
/// rate, y per one x. Figures use the Graph renderer with a rise/run triangle.
fn slope(s: &mut Seed) -> Lesson {
    // A line through two whole points, with the rise/run triangle drawn between
    // them and a dot on each. Integer m keeps every rise, run and slope whole.
    let fig = |m: i64, c: i64, x1: i64, x2: i64, xmax: f64| -> Visual {
        let y = |x: f64| m as f64 * x + c as f64;
        let pts: Vec<(f64, f64)> =
            (0..=60).map(|k| { let x = k as f64 * xmax / 60.0; (x, y(x)) }).collect();
        let (a, b) = (x1 as f64, x2 as f64);
        let run = x2 - x1;
        let rise = m * run;
        let segs = vec![
            Seg { from: (a, y(a)), to: (b, y(a)), label: format!("{run} across"), tone: Tone::Quiet },
            Seg { from: (b, y(a)), to: (b, y(b)), label: format!("{rise} up"), tone: Tone::Key },
        ];
        let dots = vec![
            Dot { at: (a, y(a)), label: "A".into(), tone: Tone::Subject },
            Dot { at: (b, y(b)), label: "B".into(), tone: Tone::Subject },
        ];
        Visual::Graph { pts, segs, dots, xlabel: "x".into(), ylabel: "y".into() }
    };

    // Distinct whole slopes dealt once, so no two rounds show the same climb.
    let ms = s.spread(2, 5, 4);
    let mut rounds = Vec::new();

    // 1. The definition: rise divided by run.
    let m1 = ms[0];
    let run1 = 2i64;
    let rise1 = m1 * run1;
    rounds.push(Round::numeric(
        s,
        format!("From A to B the line rises {rise1} over a run of {run1}. The slope?"),
        Some(fig(m1, 1, 1, 1 + run1, 6.0)),
        m1,
        // Forgot to divide (quoted the rise), and added instead of divided.
        &[rise1, rise1 + run1],
        format!(
            "{m1}. Slope is rise \u{00f7} run -- the climb divided by the distance sideways that bought \
             it: {rise1} \u{00f7} {run1} = {m1}. It answers 'how much y for one x', so it is a RATE (see \
             `rate`), y per one x. Quoting the rise alone ({rise1}) forgets that climbing {rise1} over a \
             long run is gentler than climbing it over a short one -- which is the whole reason you \
             divide."
        ),
    ));

    // 2. Measured over a different stretch of the SAME line -- still the same.
    let run2 = 3i64;
    let rise2 = m1 * run2;
    rounds.push(Round::numeric(
        s,
        "Measure the SAME line over a longer stretch. What slope now?",
        Some(fig(m1, 1, 2, 2 + run2, 6.0)),
        m1,
        // The new rise (fell for the bigger number), and one off.
        &[rise2, m1 + 1],
        format!(
            "{m1} -- unchanged. Over a run of {run2} the line now rises {rise2}, and {rise2} \u{00f7} {run2} \
             is still {m1}. Rise and run both grow together, so their ratio does not move: that is \
             precisely why ONE number can describe a whole straight line. Steepness is a property of \
             the line, not of which two points you happened to pick."
        ),
    ));

    // 3. Direction is the sign of the slope -- a downhill line.
    rounds.push(Round::worded(
        s,
        "This line heads downhill as x increases. Its slope is...?",
        Some(fig(-2, 12, 1, 4, 5.0)),
        "negative -- below zero",
        &["still positive", "zero", "undefined"],
        "Negative. Going right, the line goes DOWN, so the rise is negative and rise \u{00f7} run comes \
         out below zero. The sign of the slope is just its direction: uphill is positive, downhill \
         negative, flat is zero, and a vertical line has no slope at all (a run of zero, and you \
         cannot divide by zero). The number carries both how steep AND which way.",
    ));

    // 4. Slope as a real gradient -- the rate reading, whole answer.
    let along = 20i64;
    let up = along / 5;
    rounds.push(Round::numeric(
        s,
        format!("A ramp climbs 1 for every 5 along -- a slope of 1 in 5. Over {along} along, how far up?"),
        Some(fig(1, 0, 0, along, along as f64)),
        up,
        // Multiplied by 5 instead of dividing, and read the run as the answer.
        &[along * 5, along],
        format!(
            "{up}. 'One in five' IS a slope -- rise \u{00f7} run = 1/5 -- so it is a rate of 1 up per 5 \
             along. Over {along} along it climbs {along} \u{00d7} 1/5 = {up}. Road signs saying '20%' or '1 \
             in 5' are quoting exactly this number; a slope is steepness turned into a figure you can \
             compare between one hill and another without standing on either."
        ),
    ));

    // 5. The bridge: slope at a point on a curve = the derivative's question.
    let curve: Vec<(f64, f64)> =
        (0..=60).map(|k| { let x = k as f64 * 6.0 / 60.0; (x, 0.25 * (x - 3.0) * (x - 3.0) + 1.0) }).collect();
    rounds.push(Round::worded(
        s,
        "A curve bends, so its steepness changes. What is 'the slope AT a point'?",
        Some(Visual::Graph {
            pts: curve,
            segs: vec![Seg {
                from: (3.0, 0.25 * 4.0 + 1.0 - 0.25 * 2.0),
                to: (5.0, 0.25 * 4.0 + 1.0 + 0.25 * 2.0),
                label: "tangent".into(),
                tone: Tone::Key,
            }],
            dots: vec![Dot { at: (4.0, 0.25 * 1.0 + 1.0), label: "here".into(), tone: Tone::Subject }],
            xlabel: "x".into(),
            ylabel: "y".into(),
        }),
        "the slope of the straight line that just touches there -- the tangent",
        &[
            "the height of the curve at that point",
            "the curve's largest value",
            "always zero on a curve",
        ],
        "The slope at a point is the slope of the TANGENT -- the straight line that grazes the curve \
         there, matching its steepness for an instant. A curve has no single slope, but every point \
         has one, and finding that number for every point is exactly what a derivative does. So slope \
         is the question and the derivative is the answer-for-all-points: a rate of change read off a \
         shape that will not sit still. The neighbours you now hold are `the_straight_line`, `rate`, \
         and next `the_derivative`.",
    ));

    Lesson {
        slug: "slope".into(),
        title: "Steepness as a number".into(),
        hook: "Rise divided by run: one number that says both how steep a line is and which way it \
               tilts -- and the exact question a derivative asks of a curve."
            .into(),
        idea: vec![
            "Slope is steepness written as a single number: the rise divided by the run, how far the \
             line climbs for how far it travels sideways. Two points are all you need -- take the \
             change in y and divide by the change in x. The dividing is the heart of it: climbing 6 \
             over a run of 2 is steep (slope 3), while the same 6 over a run of 12 is gentle (slope \
             1/2), so the rise alone tells you nothing until you say what distance bought it. On a \
             straight line this number is the same wherever you measure it, which is exactly why one \
             number can stand for the whole line."
                .into(),
            "The idea is as old as building and surveying -- a Roman aqueduct held a slope of a foot \
             or two per thousand so the water ran but did not scour, and the Egyptians had a word, the \
             'seked', for the run per unit of rise of a pyramid's face. The sign came later and matters: \
             a positive slope climbs to the right, a negative one falls, zero is flat, and a vertical \
             line has no slope at all because its run is zero and nothing may be divided by zero. The \
             word is literally geometry's version of `rate` -- rise per run is y per x, the same 'per \
             one' move made visible as a tilt."
                .into(),
            "It is worth learning because slope is where rate becomes geometry, and geometry is where \
             calculus lives. Once steepness is a number you can compare hills, roads and trends without \
             standing on them, you can say precisely what 'twice as steep' means, and -- the real prize \
             -- you can ask the question a whole branch of mathematics answers: a straight line has one \
             slope, but what is the slope of a CURVE, whose steepness changes at every point? Holding \
             slope clearly is the difference between the derivative later being a new idea and its being \
             obviously the only sensible question to ask."
                .into(),
            "You meet it as the gradient on a road sign (a '1 in 5' or '20%' hill is a slope), the \
             pitch of a roof and a wheelchair ramp's legal limit, the grade of a railway, the steepness \
             of any trend line on a chart (sales per month, cost per unit), and the fall a drain or \
             aqueduct needs to run. Its nearest neighbour is `rate` -- a slope is a rate, y per one x, \
             drawn as a tilt -- and `the_straight_line`, where you read this slope straight off the \
             graph. It opens directly onto `the_derivative`, which is nothing but the slope of a curve, \
             measured point by point."
                .into(),
        ],
        rounds,
        takeaway: "Slope = rise \u{00f7} run: one number for steepness, the same everywhere on a straight \
                   line, signed by direction (up positive, down negative, flat zero, vertical none). It \
                   is a rate drawn as a tilt -- and the slope of a curve at a point, the tangent's \
                   slope, is what a derivative measures."
            .into(),
    }
}

/// The Taylor series: a curved function rewritten as an ordinary polynomial.
///
/// This sits directly on top of `the_derivative` and `powers`, and it is the
/// idea that makes a derivative pay off: once you can read the slope of a curve
/// at a point, you can also read its bend, and the bend of its bend, and a
/// Taylor series is simply that whole stack of derivatives reassembled into the
/// function it came from. The tangent line is the first term; each further term
/// is a power divided by a factorial, tuned so it fixes one more derivative and
/// disturbs none of the lower ones.
///
/// Numbers stay whole: the figure anchors on e^x around zero (tangent `y = 1 +
/// x`), and the questions ask for a count of coefficients, a factorial, or a
/// yes/no about termination -- never a value of the series itself, which would
/// be the `6.4823` kind of answer this track refuses. The factorial round deals
/// its power from one `spread`, so "practise more" re-rolls which denominator is
/// asked for without ever repeating it inside a single sitting.
fn taylor_series(s: &mut Seed) -> Lesson {
    // e^x and its tangent at 0 (y = 1 + x), the curve just touching the line.
    // e^x is the canonical example -- its own derivative, so its series is the
    // cleanest there is -- and the picture a reader should carry is a straight
    // line grazing a curve that then peels away from it.
    let fig = || -> Visual {
        let pts: Vec<(f64, f64)> = (0..=60)
            .map(|k| {
                let x = -1.5 + k as f64 * 3.0 / 60.0;
                (x, x.exp())
            })
            .collect();
        Visual::Graph {
            pts,
            segs: vec![Seg {
                from: (-1.5, 1.0 + -1.5),
                to: (1.5, 1.0 + 1.5),
                label: "tangent: 1 + x".into(),
                tone: Tone::Key,
            }],
            dots: vec![Dot { at: (0.0, 1.0), label: "here".into(), tone: Tone::Subject }],
            xlabel: "x".into(),
            ylabel: "y".into(),
        }
    };

    // Two distinct powers for the factorial round, dealt once so practising
    // re-rolls the denominator asked for without repeating it. Only the first is
    // asked; the second keeps the deal honest and leaves room to grow the round.
    let powers = s.spread(3, 6, 2);
    let n = powers[0];
    let fact = |k: i64| (1..=k).product::<i64>();

    let mut rounds = Vec::new();

    // 1. The first approximation IS the tangent line.
    rounds.push(Round::worded(
        s,
        "Near a point, a smooth curve is almost a straight line. Which straight line matches it best?",
        Some(fig()),
        "the tangent -- the line through the point with the curve's own slope",
        &[
            "a flat line at the curve's height there",
            "the line from the origin out to the point",
            "the steepest line you can draw through the point",
        ],
        "The tangent. It is the only line that agrees with the curve on two things at once -- where it \
         is AND how fast it is climbing -- so for a moment either side of the point the two are almost \
         the same. That is the first and crudest Taylor approximation: f(x) \u{2248} f(0) + f'(0)x, value \
         plus slope. You already met this as the slope of a curve in `the_derivative`; a Taylor series \
         is what happens when you refuse to stop at the straight line.",
    ));

    // 2. Each coefficient buys one matched derivative -- count them.
    rounds.push(Round::numeric(
        s,
        "A straight line is fixed by 2 numbers -- a height and a slope. A parabola, bent to hug the \
         curve more closely, is fixed by how many?",
        Some(fig()),
        3,
        // Thought bending adds nothing (still a line's two), and over-counted.
        &[2, 4],
        "Three: a height, a slope, and now a bend. Every number you are allowed to choose lets the \
         approximation match one more thing about the curve at the point -- the parabola's extra \
         coefficient pins the SECOND derivative, the curvature, which a straight line cannot touch. A \
         polynomial of degree n carries n+1 coefficients and so can match the value and the first n \
         derivatives exactly. Adding terms is adding agreement.",
    ));

    // 3. Where the dividing comes from: the factorial under each power.
    let terms = "1, x, x\u{00b2}/2, x\u{00b3}/6, x\u{2074}/24, \u{2026}";
    rounds.push(Round::numeric(
        s,
        format!(
            "Written around zero the terms run {terms} -- each power x\u{1D4F} sits over k!. What number \
             sits under x to the {n}?"
        ),
        None,
        fact(n),
        // k squared (a common wrong guess for the denominator) and one factorial
        // short. Both stay clear of k! and of each other for every n in 3..=6.
        &[n * n, fact(n - 1)],
        format!(
            "{}. The denominator is {n}! = {} -- the factorial, not the square. It is there for one \
             exact reason: differentiating x to the {n} exactly {n} times produces {n}! as a leftover \
             factor, so dividing by {n}! cancels it and leaves that term contributing precisely 1 to the \
             {n}th derivative and 0 to every other. Each term is tuned to fix a single derivative and \
             leave its neighbours alone -- that is the whole trick, and why the series is built from \
             powers over factorials rather than powers alone.",
            fact(n),
            fact(n),
        ),
    ));

    // 4. For a polynomial the series terminates -- it gives the polynomial back.
    rounds.push(Round::worded(
        s,
        "Run this on a function that is ALREADY a polynomial, say x\u{00b3} + 2x + 1. What comes out?",
        None,
        "the same polynomial back -- the series simply stops",
        &[
            "an endless series anyway",
            "a different, simpler polynomial",
            "always just the number 1",
        ],
        "The same polynomial, and then nothing. A cubic's fourth derivative and every one after it is \
         zero, so every term past x\u{00b3} is zero and the 'series' has only four terms. The sum is \
         endless only for genuinely curved functions -- e\u{02E3}, sin, log -- whose derivatives never \
         die out. So a polynomial is its own Taylor series: the machine does not approximate it, it \
         reproduces it. That is the sense in which Taylor turns EVERY smooth function into 'a polynomial, \
         possibly an infinitely long one'.",
    ));

    // 5. Why it is worth it, and where it is actually used.
    rounds.push(Round::worded(
        s,
        "Why rewrite e\u{02E3} or sin x as this endless polynomial in the first place?",
        None,
        "a machine can only add and multiply -- a polynomial is how it computes them at all",
        &[
            "to make easy functions look harder",
            "because polynomials are always exactly equal",
            "it is a trick that only works for e\u{02E3}",
        ],
        "Because adding and multiplying is all a processor can really do, and a polynomial is nothing \
         but adds and multiplies. Your calculator finds sin(0.1), e, and ln 2 by summing a handful of \
         Taylor terms -- there is no other route to them. Physics leans on the FIRST term alone: 'for \
         small angles sin \u{03B8} \u{2248} \u{03B8}' is just Taylor stopped after one step, and it is \
         what makes a pendulum solvable. The neighbour you already half-know is `the_derivative`: a \
         Taylor series is a function's entire stack of derivatives at one point, folded back up into the \
         function -- and e\u{02E3} from `why_e`, being its own derivative, has the tidiest series of all.",
    ));

    Lesson {
        slug: "taylor-series".into(),
        title: "Any curve is a polynomial in disguise".into(),
        hook: "Start with the tangent line, then add a term for each further wrinkle: a Taylor series \
               rebuilds a curved function from its derivatives at a single point, and turns sin and \
               e\u{02E3} into sums a machine can add up."
            .into(),
        idea: vec![
            "A Taylor series rewrites a curved function as an ordinary polynomial -- an endless sum like \
             1 + x + x\u{00b2}/2 + x\u{00b3}/6 + \u{2026} -- chosen so that at one point it agrees with \
             the function on everything: the same value, the same slope, the same bend, and so on for \
             every derivative. Begin with the tangent line, which already matches the value and the \
             slope. It is straight and the curve is not, so add an x\u{00b2} term to match the curvature; \
             it is still not quite right, so add an x\u{00b3} term for the next wrinkle. Each term fixes \
             one more derivative and leaves the ones below it untouched, and with enough terms the \
             polynomial and the function are, near that point, the same curve."
                .into(),
            "Approximating a curve by its tangent is old, but Brook Taylor wrote the general series down \
             in 1715; the around-zero case is often named for Colin Maclaurin, and it was Lagrange and \
             Cauchy who later pinned down exactly when the infinite sum truly equals the function rather \
             than merely resembling it. The division by k! is the mechanism's heart: differentiating \
             x\u{1D4F} k times leaves a factor of k! behind, so dividing each power by its factorial makes \
             that term contribute exactly 1 to its own derivative and 0 to all the others -- which is why \
             the terms are powers over factorials and not powers alone."
                .into(),
            "It is worth learning because it is how the smooth functions of calculus become computable \
             and comparable at all. 'What is sin(0.1)?' is a question no amount of triangle-drawing \
             answers, and Taylor turns it into a sum you could add up by hand. It is also the honest \
             content of every 'for small x, f(x) \u{2248} f(0) + f'(0)x' in physics and engineering: that \
             approximation is just the first two Taylor terms, and the series tells you precisely what \
             you discarded and how big the error can be. Hold this clearly and a great deal of applied \
             mathematics stops being a bag of named approximations and becomes one idea, stopped early."
                .into(),
            "You meet it wherever a smooth function has to be evaluated or tamed: a calculator and every \
             maths library computing sin, cos, e\u{02E3}, ln from a few Taylor terms; the small-angle \
             approximation that makes a pendulum solvable; the linearisations behind control systems, \
             orbits and economics; and the error terms that put the bars on a numerical answer. The \
             neighbour you already half-know is `the_derivative` -- a Taylor series is nothing but a \
             function's whole stack of derivatives at one point, reassembled into the function -- and \
             `why_e`, since e\u{02E3} is its own derivative and therefore has the cleanest series of all, \
             every term a plain power over a factorial."
                .into(),
        ],
        rounds,
        takeaway: "A Taylor series rebuilds a curved function from its derivatives at one point -- the \
                   tangent first, then a power-over-factorial term for each further wrinkle -- which is \
                   how sin, e\u{02E3} and the rest become polynomials a machine can actually add up."
            .into(),
    }
}

/// Sine and cosine, read off a circle rather than a triangle.
///
/// The site referenced sines and cosines in `dot_product` and `complex_rotation`
/// but never taught them, and the owner named "trigonometry as circles rather
/// than triangles" as a missing area outright. This is that lesson, and it is
/// deliberately the circle picture, not the SOH-CAH-TOA one: a point goes round
/// a circle of radius 1, its height above the middle IS the sine of the angle
/// and its distance across IS the cosine. The right triangle a textbook draws is
/// just this picture with the radius as its hypotenuse -- which is why
/// sin\u{00b2} + cos\u{00b2} = 1 is nothing but Pythagoras on a radius of 1.
///
/// It sits on `coordinates` (height and across are a point's two coordinates)
/// and `pythagoras` (the identity), and it opens the door to Fourier later --
/// the fact that a circle, unrolled, is a wave is the whole reason sine outgrew
/// triangles. Every answer is a whole number read off a cardinal point of the
/// circle (0, 1, -1), never a value needing a table or calculator.
fn sine_and_cosine(s: &mut Seed) -> Lesson {
    use std::f64::consts::TAU;
    // A point on the unit circle, with the circle sketched as a ring of faint
    // dots and the radius drawn to the point. The height and across LEGS are
    // added only for a slanted point: on a cardinal point one leg has zero
    // length, and a zero-length arrow has no direction to draw -- exactly the
    // NaN the figure checker exists to catch.
    let circ = |px: f64, py: f64, legs: bool| -> Visual {
        let rim: Vec<Dot> = (0..24)
            .map(|i| {
                let a = i as f64 * TAU / 24.0;
                Dot { at: (a.cos(), a.sin()), label: String::new(), tone: Tone::Quiet }
            })
            .collect();
        let mut arrows = vec![Arrow {
            from: (0.0, 0.0),
            to: (px, py),
            label: "radius 1".into(),
            tone: Tone::Subject,
        }];
        if legs {
            arrows.push(Arrow {
                from: (px, 0.0),
                to: (px, py),
                label: "height = sin".into(),
                tone: Tone::Key,
            });
            arrows.push(Arrow {
                from: (0.0, 0.0),
                to: (px, 0.0),
                label: "across = cos".into(),
                tone: Tone::Other,
            });
        }
        Visual::Plane {
            span: 1.6,
            arrows,
            dots: vec![Dot { at: (px, py), label: "P".into(), tone: Tone::Subject }],
            fill: rim,
        }
    };

    let mut rounds = Vec::new();

    // 1. What sine actually IS -- the height of a point on the circle.
    rounds.push(Round::worded(
        s,
        "A point sits on a circle of radius 1. What does the SINE of its angle measure?",
        Some(circ(0.6, 0.8, true)),
        "how high the point is above the middle",
        &[
            "how far the point has travelled around the rim",
            "the length of the radius",
            "the angle itself, counted in degrees",
        ],
        "The sine is the HEIGHT of the point above the middle line, and the cosine is how far ACROSS it \
         is -- the point's two coordinates, nothing more. The right-angled triangle in a textbook is \
         just this picture with the radius as its sloping side, so sine and cosine were never really \
         about triangles; they are about going round. Seeing them as a point's `coordinates` is the \
         whole shift this lesson is for.",
    ));

    // 2. At the top, the height is the whole radius: sin = 1, its largest ever.
    rounds.push(Round::numeric(
        s,
        "The point has gone a quarter of the way round, to the very top. How high is it above the \
         middle -- its sine?",
        Some(circ(0.0, 1.0, false)),
        1,
        // Thought the top means zero height, and doubled the radius.
        &[0, 2],
        "One. At the top the point is a full radius up, so its height equals the radius: sin = 1. That \
         is the largest a sine is ever allowed to be, because nothing on a circle of radius 1 can sit \
         higher than 1 above the middle. A quarter turn is the 90\u{00b0} you know; here it is simply \
         'straight up', and the number is just the height.",
    ));

    // 3. Out to the left, the across is one radius in the NEGATIVE direction.
    rounds.push(Round::numeric(
        s,
        "Now the point is halfway round, out to the far left. How far ACROSS from the middle is it -- \
         its cosine?",
        Some(circ(-1.0, 0.0, false)),
        -1,
        // Forgot the sign (left is negative), and confused it with the height.
        &[1, 0],
        "Minus one. Cosine is the sideways coordinate, and on the far left the point is one whole radius \
         to the LEFT of the middle -- so cos = -1, the minus meaning 'left' exactly as it does on a \
         number line. Its height there is 0. Round the circle the pair (across, up) = (cos, sin) walks \
         (1,0) \u{2192} (0,1) \u{2192} (-1,0) \u{2192} (0,-1) and home, which is the whole of where the \
         signs come from.",
    ));

    // 4. sin^2 + cos^2 = 1 -- Pythagoras on a radius of 1.
    rounds.push(Round::numeric(
        s,
        "Back at a slanted point: its height is sin, its across is cos, and the radius is 1. What is \
         sin\u{00b2} + cos\u{00b2}?",
        Some(circ(0.6, 0.8, true)),
        1,
        // Thought the squares cancel to 0, and added the two radii to 2.
        &[0, 2],
        "One, always -- for every angle there is. The height and the across are the two short sides of \
         a right triangle whose sloping side is the radius, so by `pythagoras` their squares add to the \
         radius squared: sin\u{00b2} + cos\u{00b2} = 1\u{00b2} = 1. This single identity is the backbone \
         of all trigonometry, and it is not a new fact to memorise -- it is Pythagoras standing on a \
         circle of radius 1.",
    ));

    // 5. Round and round makes a wave -- why sine describes everything cyclic.
    let wave: Vec<(f64, f64)> = (0..=120)
        .map(|k| {
            let turns = k as f64 * 2.0 / 120.0;
            (turns, (turns * TAU).sin())
        })
        .collect();
    rounds.push(Round::worded(
        s,
        "As the point keeps going round and round, what does its height do over time?",
        Some(Visual::Graph {
            pts: wave,
            segs: vec![],
            dots: vec![Dot { at: (0.25, 1.0), label: "top".into(), tone: Tone::Key }],
            xlabel: "turns".into(),
            ylabel: "height (sin)".into(),
        }),
        "rises and falls, over and over -- it traces a wave",
        &[
            "climbs higher and higher without stopping",
            "settles down onto a single value",
            "jumps about with no pattern",
        ],
        "It makes a wave. Going round once, the height runs 0 \u{2192} 1 \u{2192} 0 \u{2192} -1 \u{2192} 0 \
         and then repeats every full turn; drawn against the angle, that is the sine wave itself. This is \
         why sine is the natural language of everything that cycles -- a plucked string and the sound it \
         makes, the tides, a child on a swing, the alternating voltage in the wall, a light wave. A \
         circle unrolled is a wave, and that one fact is why trigonometry grew far past the triangle it \
         started in, and how any repeating signal can be built from sines added together.",
    ));

    Lesson {
        slug: "sine-and-cosine".into(),
        title: "Sine and cosine, read off a circle".into(),
        hook: "Walk a point round a circle of radius 1: its height is the sine of the angle and its \
               across is the cosine. Trigonometry is about going round, not about triangles."
            .into(),
        idea: vec![
            "Draw a circle of radius 1 and send a point walking around its rim. At any moment the point \
             has two coordinates: how far ACROSS the middle it is, and how high ABOVE the middle. That \
             across-value is called the cosine of the angle turned, and that height is the sine -- and \
             that is the whole definition. No triangle required: sine and cosine are just the two \
             coordinates of a point going round a circle. The right-angled triangle a textbook leads \
             with is only this same picture with the radius drawn in as its sloping side, which is why \
             the two pictures never disagree."
                .into(),
            "The triangle version came first -- Greek and Indian and Islamic astronomers built tables of \
             chords and half-chords to predict where the stars and planets would be, and our word 'sine' \
             is a chain of mistranslations of the Sanskrit jya, a bowstring. The circle picture is the \
             deeper one and was understood much later: once you let the angle run past a right angle and \
             keep going round, the triangle breaks down but the point on the circle does not, and the \
             sine simply goes negative below the middle. The sign is not an extra rule; it is just which \
             side of the middle the point is on, read exactly like a `coordinates` axis."
                .into(),
            "It is worth learning because the circle view is the one that scales. Stuck on triangles, \
             sine is a lookup for surveying and nothing more. Seen as a point going round, sine and \
             cosine become the mathematics of ROTATION and of everything that repeats, and the one \
             identity you ever truly need -- sin\u{00b2} + cos\u{00b2} = 1 -- stops being a formula to \
             memorise and becomes `pythagoras` on a radius of 1, obvious the moment you see the triangle \
             inside the circle. Hold it this way and rotations, waves and oscillations are one subject \
             rather than three."
                .into(),
            "You meet it anywhere something turns or repeats: a point rotated about the origin lands at \
             (cos\u{03B8}, sin\u{03B8}) times its distance, which is the engine under `complex_rotation` \
             and every spinning thing a computer draws; the alternating current in the wall is literally \
             a sine in time; sound, light, radio, tides, springs and pendulums are all described by \
             sines, and the astonishing fact that ANY repeating signal is a sum of them is what makes \
             music compression and signal processing possible. Its nearest neighbours here are \
             `coordinates` -- sine and cosine ARE coordinates -- and `pythagoras`, which is their one \
             unbreakable relationship."
                .into(),
        ],
        rounds,
        takeaway: "Sine is the height and cosine the across of a point on a circle of radius 1, so \
                   sin\u{00b2} + cos\u{00b2} = 1 is just Pythagoras -- and a point going round traces the \
                   sine wave, which is why sine describes everything that rotates or repeats."
            .into(),
    }
}

/// Fourier: any repeating wave, however jagged, is a sum of plain sine waves.
///
/// This is the lesson that `sine_and_cosine` was reaching toward when it said "a
/// circle unrolled is a wave, and any repeating signal can be built from sines
/// added together." Here that offhand remark becomes the whole subject: a
/// complicated wave is turned into a short shopping list -- which frequencies are
/// present and how much of each -- and that list is what a graphic equaliser
/// slides, what an MP3 prunes, and what a spectrum analyser draws. The figure
/// adds a fundamental and its third harmonic and shows the bumpier wave they make
/// together, so "sum of sines" is something the eye sees rather than takes on
/// trust. Answers stay whole: harmonics are integer multiples, heights add, and
/// the square wave keeps only the odd ones.
fn fourier(s: &mut Seed) -> Lesson {
    use std::f64::consts::TAU;
    // A fundamental plus a third of its third harmonic -- the first two terms of
    // a square wave, so the smooth sine already shows a hint of a flat top. Every
    // sample is a finite sum of sines, so no coordinate can be anything but a
    // number on the canvas.
    let sum_wave = || -> Visual {
        let pts: Vec<(f64, f64)> = (0..=120)
            .map(|k| {
                let x = k as f64 / 120.0;
                (x, (TAU * x).sin() + (3.0 * TAU * x).sin() / 3.0)
            })
            .collect();
        Visual::Graph { pts, segs: vec![], dots: vec![], xlabel: "time".into(), ylabel: "height".into() }
    };
    // One pure ingredient, repeating `cycles` times across the window.
    let pure = |cycles: f64| -> Visual {
        let pts: Vec<(f64, f64)> = (0..=120)
            .map(|k| {
                let x = k as f64 / 120.0;
                (x, (cycles * TAU * x).sin())
            })
            .collect();
        Visual::Graph { pts, segs: vec![], dots: vec![], xlabel: "time".into(), ylabel: "height".into() }
    };

    let mut rounds = Vec::new();

    // 1. What it actually is -- the claim itself, before any computing.
    rounds.push(Round::worded(
        s,
        "Fourier's claim in 1807, which his examiners refused to believe: this jagged repeating wave \
         is secretly \u{2014}",
        Some(sum_wave()),
        "a sum of plain sine waves added together",
        &[
            "a single sine wave stretched out of shape",
            "beyond describing with sines at all",
            "just a straight line bent at the corners",
        ],
        "A sum of pure sine waves. Fourier said that ANY repeating wave, however square-cornered or \
         spiky, can be built by adding together plain `sine-and-cosine` waves of different speeds and \
         heights -- and the rough-looking wave here is only a slow sine plus a smaller, faster one. \
         The committee judging him (Lagrange among them) thought it absurd that smooth sines could ever \
         make a sharp corner. They were almost right -- it takes infinitely many -- but the claim held.",
    ));

    // 2. The ingredients are whole-number multiples of the fundamental: harmonics.
    rounds.push(Round::numeric(
        s,
        "A wave's frequency is how many times it repeats each second. This ingredient fits TWO full \
         waves where the slow fundamental fits one. If the fundamental is 100 Hz, this one's frequency \
         is?",
        Some(pure(2.0)),
        200,
        // Split the difference; and halved instead of doubled.
        &[150, 50],
        "200 Hz. The ingredients of a repeating wave are never at just any frequency -- they are whole \
         multiples of the fundamental: 100, 200, 300, ... These are the harmonics, and it is why a \
         plucked string sounds like one note and not a smear. Two waves in the time the fundamental \
         makes one means twice the frequency, so 2 \u{00d7} 100 = 200.",
    ));

    // 3. You build the wave by adding the ingredients' HEIGHTS, instant by instant.
    rounds.push(Round::numeric(
        s,
        "You make the combined wave by adding the ingredients point by point. At one instant the slow \
         ingredient is at height 4 and the fast one at height 1. How high is the combined wave there?",
        Some(sum_wave()),
        5,
        // Ignored the small one; and subtracted instead of added.
        &[4, 3],
        "5. 'A sum of sines' is meant utterly literally: at every instant you add the heights of all \
         the ingredients, and 4 + 1 = 5. Add a slow wave and a fast one this way and the fast one \
         puts ripples on the slow one's back -- which is how a handful of smooth sines builds a wave \
         with bumps and, eventually, corners. Nothing subtler than adding is going on.",
    ));

    // 4. Two separate dials: amplitude is loudness, frequency is pitch.
    rounds.push(Round::worded(
        s,
        "Multiply the height of every ingredient by the same amount but leave all the frequencies \
         exactly as they were. For a sound, what changes?",
        None,
        "it gets louder, and the pitch stays the same",
        &[
            "the pitch rises",
            "it plays back faster",
            "nothing you could hear changes",
        ],
        "Louder, same pitch. The ingredient list has two separate dials: how MUCH of each frequency \
         (the amplitude) is loudness, and WHICH frequencies are present is pitch. Scaling every height \
         turns the volume up without moving a single note. Having the wave as a list of frequencies is \
         exactly what lets you touch one without disturbing the other -- which the raw wiggling wave \
         does not let you do.",
    ));

    // 5. Where it is used -- the transform IS the list, and everything acts on it.
    rounds.push(Round::worded(
        s,
        "An MP3 shrinks a song by throwing away the quiet high-frequency ingredients your ear would \
         not miss. What has it turned the raw wave into, so that it can?",
        None,
        "a list of how much of each frequency is present",
        &[
            "a shorter copy of the same wave",
            "a picture of the waveform",
            "a recording played back faster",
        ],
        "Into its list of frequencies -- that list is the Fourier transform, and it is what almost \
         everything useful acts on. MP3 and JPEG drop the ingredients you will not notice; a graphic \
         equaliser slides them up and down; you kill a 50 Hz mains hum by deleting one entry; a tuner \
         reads the loudest one. Jobs that are hopeless on the tangled wave are a glance down the list, \
         which is the entire reason the transform earns its keep.",
    ));

    // 6. The square wave: only the ODD harmonics, and the corners need infinitely many.
    rounds.push(Round::numeric(
        s,
        "A square wave is built from only the ODD harmonics: the 1st, 3rd, 5th, ... -- the 2nd and 4th \
         are left out entirely. Which harmonic is added next, after the 5th?",
        Some(sum_wave()),
        7,
        // The missing even ones -- the trap the rule exists to rule out.
        &[6, 8],
        "7 -- the odd ones march 1, 3, 5, 7, 9, with every even harmonic contributing exactly nothing \
         to a square wave. Add more of them and the corners get sharper; a perfectly square corner \
         would take infinitely many, which is the precise sense in which Fourier's examiners were \
         right that smooth sines can only ever approach a true corner, never quite sit on it.",
    ));

    Lesson {
        slug: "fourier".into(),
        title: "Any wave is a sum of pure ones".into(),
        hook: "However jagged a repeating wave looks, it is only a stack of plain sine waves added \
               together -- and finding which ones is how sound, images and signals are tamed."
            .into(),
        idea: vec![
            "Take any wave that repeats -- a vowel you hold, a note on a cello, the wobble of a bridge. \
             However complicated its shape, Fourier's theorem says it is nothing more than a sum of \
             plain `sine-and-cosine` waves, each at a whole-number multiple of the base frequency (the \
             harmonics) and each with its own height. Hand back the right frequencies with the right \
             heights, add them instant by instant, and the original wave reassembles exactly. The \
             jaggedness was never a different kind of thing from a sine; it was just a lot of sines at \
             once."
                .into(),
            "The idea arrived through physics, not pure mathematics. Joseph Fourier, around 1807, was \
             working out how heat spreads through a metal bar, and found he could solve it if he was \
             allowed to write the starting temperature -- even one with a sharp step in it -- as a sum \
             of sines. The committee judging the work, Lagrange among them, did not believe smooth \
             sines could ever add up to a corner, and withheld their full approval. It took most of a \
             century to make the claim watertight, and the loose ends (when exactly the sum equals the \
             wave) grew into whole branches of analysis."
                .into(),
            "It is worth learning because it is a change of coordinates for reality. A wave written out \
             in time is a tangle; the SAME wave written as a list of 'how much at each frequency' is \
             often simple, and the two are just two views of one object. Operations that are brutal in \
             the first view are trivial in the second: smoothing, sharpening, filtering out a noise, \
             even solving the heat and wave equations, all become arithmetic on the list. Learn to move \
             between the wave and its spectrum and a surprising amount of engineering stops being hard."
                .into(),
            "You meet it anywhere a signal is stored, cleaned or compressed. MP3 and JPEG throw away \
             the frequency ingredients a human will not notice; a graphic equaliser is the list with a \
             slider on each entry; noise-cancelling headphones and the removal of a mains hum are one \
             deleted frequency; MRI scanners and crystallography read structure straight out of a \
             transform. Its nearest neighbour here is `sine-and-cosine`, the pure wave it is all built \
             from -- Fourier is just the discovery that those pure waves are enough to build everything \
             else."
                .into(),
        ],
        rounds,
        takeaway: "Any repeating wave is a sum of pure sine waves at whole-multiple frequencies; listing \
                   how much of each -- the Fourier transform -- turns a tangled signal into something you \
                   can filter, compress and understand."
            .into(),
    }
}

/// The logarithm: a power read backwards. `powers` asks "what is ten to the
/// third?" and answers 1000; the logarithm asks the reverse -- "ten to WHAT
/// power is 1000?" -- and answers 3. So the log of a number is simply the
/// exponent, the count of tens multiplied together, and the whole subject is
/// that one swap of what is given for what is wanted.
///
/// It sits a rung above `powers` because it is literally its inverse, and it
/// leans on place value (`multiply-by-ten`): the base-ten ladder a child climbs
/// writing 10, 100, 1000 IS a logarithm, one step per zero. The figure draws
/// that ladder -- numbers ten and a thousand apart made into evenly spaced
/// heights -- because seeing the runaway range squeezed flat is the fastest way
/// to feel what a log does. Every answer is a whole exponent, so nothing here
/// needs a table or a calculator.
fn logarithm(s: &mut Seed) -> Lesson {
    // A ladder of the powers of a base: the label is the number, the HEIGHT is
    // its logarithm -- the exponent. `mark` tones the rungs a round leans on, so
    // the figure can point at the operands without pre-answering the step the
    // prose is asking the reader to take.
    let ladder = |base: i64, rungs: i64, mark: &[i64]| -> Visual {
        let mut v = 1i64;
        let bars = (1..=rungs)
            .map(|e| {
                v *= base;
                Bar {
                    label: v.to_string(),
                    value: e as f64,
                    tone: if mark.contains(&e) { Tone::Key } else { Tone::Subject },
                }
            })
            .collect();
        Visual::Bars { bars }
    };

    let mut rounds = Vec::new();

    // Read a logarithm straight off the base-ten ladder: the height IS the log.
    rounds.push(Round::numeric(
        s,
        "Each step up this ladder multiplies by ten. What height does 1000 reach?",
        Some(ladder(10, 5, &[3])),
        3,
        // Counted the digits (1000 has four) instead of the tens; and one short.
        &[4, 2],
        "3, because 1000 is 10\u{00d7}10\u{00d7}10 -- three tens multiplied -- and the logarithm is \
         exactly that count. log\u{2081}\u{2080}(1000) = 3 says 'ten to the third power is a \
         thousand'. It is the same as the number of zeros here only because the base is ten; what \
         it really counts is the multiplications, not the noughts.",
    ));

    // The defining trick, and the whole reason logs were invented: a log turns
    // multiplying into adding. The ladder stops at 10000 so 100000 is OFF it --
    // the reader has to extend by ADDING the heights, not read the answer off.
    rounds.push(Round::numeric(
        s,
        "100 sits at height 2 and 1000 at height 3. Multiply them -- 100 \u{00d7} 1000 -- and the \
         result lands at what height?",
        Some(ladder(10, 4, &[2, 3])),
        5,
        // Multiplied the heights instead of adding them; and read just one.
        &[6, 2],
        "5. This is the whole point of logarithms: multiplying the numbers ADDS their heights. \
         100\u{00d7}1000 = 100000, which is ten to the fifth, and 2 + 3 = 5. Napier built logs in \
         1614 for exactly this -- to turn every hard multiplication into an easy addition -- and it \
         is why a slide rule multiplies by sliding two scales past each other and reading off a sum.",
    ));

    // Base two: the same idea, and the bridge to information.
    rounds.push(Round::numeric(
        s,
        "Now each step is a DOUBLING, not a tenfold. How many doublings climb from 1 up to 32?",
        Some(ladder(2, 6, &[5])),
        5,
        // One too many (counted 1 as a rung) and one too few.
        &[6, 4],
        "5: 1\u{2192}2\u{2192}4\u{2192}8\u{2192}16\u{2192}32 is five doublings, so log\u{2082}(32) = 5. \
         Read the base and the answer changes but not the idea -- the log is still the count of \
         factors. Base two is the natural one for computing: log\u{2082} of a number is how many bits \
         it takes to write, which is why `bits` and `counting-in-base-two` are this lesson in binary.",
    ));

    // Where it is used, and why the compression matters.
    rounds.push(Round::worded(
        s,
        "The Richter scale is this base-ten ladder. A quake releasing 1000 times the energy of \
         another sits how far above it?",
        Some(ladder(10, 5, &[3])),
        "3 points higher",
        &["1000 points higher", "1 point higher"],
        "3 points, because 1000 is three tens multiplied and the scale counts those tens, not the \
         energy itself. That is why a magnitude 7 is not 'a bit worse' than a 4 but a thousand times \
         the release. The same squeeze lets decibels, pH and stellar magnitude put enormous ranges on \
         a scale you can actually read -- a logarithm is a ruler for things that grow by multiplying.",
    ));

    // The why, stated plainly: what a log scale really represents.
    rounds.push(Round::worded(
        s,
        "Why do loudness, earthquakes and musical pitch all get measured on a log scale?",
        Some(ladder(2, 6, &[])),
        "because equal steps mean multiplying by the same factor",
        &[
            "because equal steps mean adding the same amount",
            "because the raw numbers are too big to write down",
        ],
        "Because our senses respond to ratios, not raw amounts: a sound feels 'one step' louder when \
         its intensity multiplies, and an octave up is a doubling of frequency, not a fixed number of \
         hertz added. A log scale makes equal steps equal MULTIPLYINGS, which is how nature scales, \
         so it matches how we actually perceive the world. The log is the bridge between multiplying \
         (how things grow) and adding (how we count), which is the same service `powers` names from \
         the other side.",
    ));

    Lesson {
        slug: "logarithm".into(),
        title: "The power, read backwards".into(),
        hook: "A log asks a power's question in reverse: ten to WHAT makes a thousand? Three. That \
               count of tens is the whole idea."
            .into(),
        idea: vec![
            "A logarithm is a power read backwards. Raising to a power starts with the exponent and \
             finds the number: ten to the third is a thousand. The logarithm starts with the number \
             and finds the exponent: 'ten to what power is a thousand?' -- three, written \
             log\u{2081}\u{2080}(1000) = 3. That is all a log ever is, the exponent that produced the \
             number, the answer to 'how many of the base, multiplied together, got me here?'. Fix the \
             base and a power and a logarithm are the same fact looked at from its two ends, which is \
             why neither makes sense without the other."
                .into(),
            "The idea arrived as a labour-saving device. In 1614 John Napier published tables of \
             logarithms so that astronomers and navigators -- drowning in long multiplications and \
             divisions of many-figure numbers -- could look each number's log up, ADD instead of \
             multiply, and look the answer back out. For three hundred years, until the pocket \
             calculator, that was simply how serious arithmetic was done, and the slide rule is a log \
             table made of two sliding sticks: line up lengths that stand for logs and you read off a \
             product as a sum of distances."
                .into(),
            "It is worth learning because it is the inverse of the runaway thing. `powers` grow by a \
             fixed factor and sprint out of sight; the logarithm is the scale that walks back in step \
             with them, turning a range of 1 to a billion into a tidy 0 to 9. That single move -- \
             multiplying becomes adding, a factor becomes a step -- is what tames exponential data onto \
             a graph you can read, and it is why 'log n' is the cost of any method that halves its \
             problem each time, the quiet reason binary search and a balanced tree are fast."
                .into(),
            "So it turns up wherever quantities span huge ranges or are sensed multiplicatively: the \
             decibel for sound, the Richter scale for earthquakes, pH for acidity, stellar magnitude \
             for brightness, the octave for pitch (a doubling of frequency), and the time for money at \
             compound interest to double. In computing, log\u{2082} of a number is the count of bits it \
             takes to store -- the same lesson in base two. Its nearest neighbour is `powers`, which it \
             simply undoes; stand them side by side and 'raise to a power' and 'take a logarithm' are \
             the forward and reverse of one journey."
                .into(),
        ],
        rounds,
        takeaway: "A logarithm is the exponent: log_b(x) answers 'the base to what power is x?'. It is \
                   the inverse of a power, it turns multiplying into adding, and it is the natural scale \
                   for anything -- sound, quakes, bits, growth -- that moves by factors rather than by \
                   fixed amounts."
            .into(),
    }
}

/// `n choose k`, exact. The running product is a binomial coefficient at every
/// step, so each division is whole -- no factorials big enough to overflow for
/// the small rows a lesson draws.
fn choose(n: i64, k: i64) -> i64 {
    if k < 0 || k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut c = 1i64;
    for i in 0..k {
        c = c * (n - i) / (i + 1);
    }
    c
}

/// Combinations -- "n choose k", the number of ways to pick k things from n when
/// the order of the picking does not matter. The gap it fills: the pool could
/// count arrangements (a permutation is multiplication) but had no lesson on the
/// far commoner question, where a hand of cards is the same hand however it is
/// dealt and a committee is the same committee whoever was named first. The
/// whole idea is one correction: count the ORDERED ways, then divide out the
/// orderings you were never asked to distinguish.
///
/// The figure is a row of Pascal's triangle drawn as bars -- the k-th bar is
/// C(n,k) tall -- so the symmetric hump that `bell_curve` is built from is on
/// screen from the first round, and "choose 3 from 6" is literally the tallest
/// bar. It leans on `arrays` (arranging is multiplying) and `grouping` (dividing
/// out the duplicates), and every answer is a small whole number read off or
/// checked by hand.
fn combinations(s: &mut Seed) -> Lesson {
    // A row of Pascal's triangle as bars: bar j is C(n,j) tall and labelled with
    // j, the size of the group you are choosing. `mark` tones the entries a round
    // is pointing at, Key, without hiding the rest of the hump they sit in.
    let pascal = |n: i64, mark: &[i64]| -> Visual {
        let bars = (0..=n)
            .map(|j| Bar {
                label: j.to_string(),
                value: choose(n, j) as f64,
                tone: if mark.contains(&j) { Tone::Key } else { Tone::Subject },
            })
            .collect();
        Visual::Bars { bars }
    };

    let mut rounds = Vec::new();

    // Start with the smallest case where order mattering is visible: pairs.
    rounds.push(Round::numeric(
        s,
        "In how many ways can you choose 2 people from 4 to sit together?",
        Some(pascal(4, &[2])),
        6,
        // The ordered count (4\u{00d7}3, forgot that a pair is one pair either way),
        // and a naive 4\u{00d7}2.
        &[12, 8],
        "6. There are 4 choices for one seat and 3 for the other, which is 12 ORDERED pairs -- but \
         'Ann then Bob' and 'Bob then Ann' are the same two people sitting together, so every pair \
         got counted twice. Divide the 12 by the 2 orderings and you get 6. That single division, \
         ordered-count over the orderings you do not care about, is the whole of 'choosing'.",
    ));

    // Make the division by k! explicit, with k = 3.
    rounds.push(Round::numeric(
        s,
        "Out of 5 players, how many different teams of 3 can you pick (a team is the same team \
         whoever was chosen first)?",
        Some(pascal(5, &[3])),
        10,
        // The ordered line-up 5\u{00d7}4\u{00d7}3, and a plausible near-miss.
        &[60, 15],
        "10. Picking them in order gives 5\u{00d7}4\u{00d7}3 = 60 line-ups, but a team of 3 can itself \
         be ordered 3\u{00d7}2\u{00d7}1 = 6 ways, and all 6 are the SAME team. So divide: 60 \u{00f7} 6 \
         = 10. In general 'n choose k' is the ordered count n\u{00d7}(n-1)\u{00d7}\u{2026} down k terms, \
         divided by k! -- arrange, then unarrange exactly the part you did not want to see.",
    ));

    // The peak of the row -- and the explicit bridge to the bell curve.
    rounds.push(Round::numeric(
        s,
        "This is a row of Pascal's triangle. How many ways are there to choose 3 things from 6 -- the \
         tallest bar?",
        Some(pascal(6, &[3])),
        20,
        // Ordered count 6\u{00d7}5\u{00d7}4, and one just off the peak.
        &[120, 18],
        "20. It is 6\u{00d7}5\u{00d7}4 \u{00f7} 3! = 120 \u{00f7} 6 = 20, and it is the tallest bar \
         because the middle is where the most groups live. This is the very '20 ways to get 3 heads \
         in 6 tosses' that `bell_curve` is made of: the heights of a binomial are these choose-counts, \
         which is why the curve humps in the middle and thins at the edges.",
    ));

    // Symmetry, as reasoning rather than a remembered fact.
    rounds.push(Round::worded(
        s,
        "Choosing 2 from 6 and choosing 4 from 6 both give 15. Why is that no coincidence?",
        Some(pascal(6, &[2, 4])),
        "every group of 2 you take leaves a group of 4 behind, so the choices pair up exactly",
        &[
            "because 2 and 4 happen to add up to 6",
            "a coincidence for small numbers that stops for larger ones",
        ],
        "Every time you choose 2 to keep, you have AT THE SAME TIME chosen the 4 to leave -- each \
         selection of 2 is matched one-to-one with a selection of 4, so there must be exactly as many \
         of each. That is C(n,k) = C(n,n-k), the mirror symmetry you can see in the row, and it is why \
         a long computation of 'choose 98 from 100' is really the easy 'choose 2 from 100'.",
    ));

    // Why it is worth knowing, and where it lives.
    rounds.push(Round::worded(
        s,
        "These row entries 1, 4, 6, 4, 1 are not only a counting curiosity. What else are they?",
        Some(pascal(4, &[])),
        "the coefficients when you multiply (a + b) out four times",
        &[
            "the first four square numbers",
            "a pattern with no use outside games of chance",
        ],
        "They are the binomial coefficients: (a+b)\u{2074} = a\u{2074} + 4a\u{00b3}b + 6a\u{00b2}b\u{00b2} \
         + 4ab\u{00b3} + b\u{2074}, and the 1, 4, 6, 4, 1 are exactly '4 choose 0, 1, 2, 3, 4' -- because \
         each term counts how many ways to pick b from the four brackets. That is why choosing turns up \
         everywhere from the bell curve and `chance` to error-correcting codes: whenever something can \
         happen in several indistinguishable ways, this is the count of them.",
    ));

    Lesson {
        slug: "combinations".into(),
        title: "Choosing, when order does not matter".into(),
        hook: "A hand of five cards is the same hand however it is dealt. Counting things that do not \
               care about order is its own arithmetic -- and the shape of the bell curve."
            .into(),
        idea: vec![
            "'n choose k' is the number of ways to pick k things out of n when the order you pick them \
             in does not matter. It is the quieter twin of arranging. Arranging cares about order -- \
             three runners finishing gold, silver, bronze is a different result from bronze, silver, \
             gold -- and you count arrangements by plain multiplication: 5 ways for first, 4 for \
             second, 3 for third. Choosing throws that order away: a team, a hand of cards, a committee \
             is the same whoever was named first. So you count the ordered ways and then DIVIDE by the \
             number of orderings you were never asked to tell apart. Written out that is n!/(k!(n-k)!), \
             but the sentence matters more than the symbols: arrange everything, then unarrange the \
             part you did not care about."
                .into(),
            "The triangle of these numbers is ancient -- Pingala in India wrote about it over two \
             thousand years ago, and it carries the names of al-Karaji, Omar Khayyam, and Yang Hui long \
             before Pascal. What Pascal added, in a famous 1654 exchange of letters with Fermat over how \
             to fairly split the stakes of an interrupted gambling game, was to tie this counting to \
             chance -- and in doing so the two of them founded probability theory. The rule that builds \
             the triangle, each number the sum of the two above it, is itself a piece of reasoning: a \
             group of k from n either does or does not contain the last item, and those two cases are \
             the two numbers overhead."
                .into(),
            "It is worth learning because an enormous fraction of 'how likely' questions are really \
             'how many ways' questions wearing a disguise, and the ways are combinations. You cannot \
             work out the chance of a flush, or of exactly three heads in ten tosses, or of two people \
             in a room sharing a birthday, without counting selections -- and once you can count them, \
             the probability is just that count over the total. The coefficients you get are the same \
             numbers that appear when you multiply out (a+b) raised to a power, so choosing is also the \
             engine of the binomial theorem; algebra and probability turn out to be counting the same \
             thing."
                .into(),
            "So it shows up wherever outcomes come in indistinguishable bundles: the odds in poker and \
             the lottery, the binomial distribution and every bell curve built from it, how many teams \
             or committees or subsets a set has, the number of paths through a grid, and the design of \
             error-correcting codes. Its nearest neighbour is the permutation -- arranging, where order \
             DOES matter -- and a combination is simply a permutation with the k! orderings divided \
             out; stand them together and the whole subject is that one division. From there it opens \
             straight onto `bell_curve`, whose heights are these counts, and `chance`, where they \
             become probabilities."
                .into(),
        ],
        rounds,
        takeaway: "'n choose k' counts selections where order is ignored: take the ordered count and \
                   divide by the k! reorderings, giving n!/(k!(n-k)!). These are Pascal's triangle and \
                   the binomial coefficients, they are symmetric because choosing k also chooses the \
                   n-k left behind, and they turn 'how likely' into 'how many ways' -- the counting \
                   underneath the bell curve."
            .into(),
    }
}

/// `n!`, exact. Small by design -- the largest a lesson draws is 6! = 720 -- so
/// there is no overflow and no need for anything cleverer than a product. 0! is
/// 1, the empty product, which is the whole point of one of the rounds.
fn fact(n: i64) -> i64 {
    (1..=n.max(0)).product::<i64>().max(1)
}

/// Permutations -- arranging, where order matters -- and the factorial that
/// counts them. This is the twin `combinations` leaned on but never taught in its
/// own right: that lesson treats "a permutation is just multiplication" as the
/// stepping stone to choosing, and this one gives the arranging its due. The
/// whole idea is one product: n choices for the first slot, n-1 for the next, on
/// down to 1, which is n!. Arranging k of n stops the product after k terms;
/// dividing by k! to forget the order is exactly how you cross back to a
/// combination, so the two lessons are the two directions of one door.
///
/// The figure is the factorial itself drawn as bars, 1! up to 6!, so the
/// runaway growth -- 720 towering over 1, 2, 6 -- is on screen as the reason
/// "just try all the orders" is hopeless. Every answer is a small whole number.
fn permutations(s: &mut Seed) -> Lesson {
    // The factorials as bars: bar n is n! tall, labelled with n. `mark` tones the
    // one a round is pointing at. The range is the teaching -- 6! = 720 dwarfs the
    // rest -- so it is left unflattened on purpose.
    let facts = |up_to: i64, mark: &[i64]| -> Visual {
        let bars = (1..=up_to)
            .map(|n| Bar {
                label: n.to_string(),
                value: fact(n) as f64,
                tone: if mark.contains(&n) { Tone::Key } else { Tone::Subject },
            })
            .collect();
        Visual::Bars { bars }
    };

    let mut rounds = Vec::new();

    // 1. The smallest arrangement you can feel: order 3 distinct things.
    rounds.push(Round::numeric(
        s,
        "In how many different ORDERS can 3 distinct books stand on a shelf?",
        Some(facts(6, &[3])),
        6,
        // Just the count of books, and 3 squared.
        &[3, 9],
        "6. Pick any of the 3 books for the left slot, either of the remaining 2 for the middle, and \
         the last one is forced: 3 \u{00d7} 2 \u{00d7} 1 = 6. That running-down product is what the \
         exclamation mark means -- 3! = 6 -- and it is the number of ways to put distinct things in \
         order. Order is the whole point here: ABC and CBA are different shelves.",
    ));

    // 2. 4! = 24 -- the growth is already outrunning intuition.
    rounds.push(Round::numeric(
        s,
        "Four people take four chairs in a row. How many different seatings are there?",
        Some(facts(6, &[4])),
        24,
        // 4 squared, and 4 doubled.
        &[16, 8],
        "24. Four choices for the first chair, 3 for the next, then 2, then 1: 4! = 4 \u{00d7} 3 \u{00d7} \
         2 \u{00d7} 1 = 24. Notice how fast it climbs -- adding one more person did not add a little, it \
         MULTIPLIED by 4. Factorials outrun every power and every exponential you will meet, which is \
         exactly why 'just try all the orderings' stops being possible almost at once.",
    ));

    // 3. Why n! -- the reasoning, not the symbol.
    rounds.push(Round::worded(
        s,
        "Why does arranging n distinct things in a row always come to n factorial?",
        Some(facts(6, &[])),
        "n choices for the first place, n-1 for the next, down to 1 -- all multiplied",
        &[
            "you add the whole numbers from 1 up to n",
            "n multiplied by itself n times",
        ],
        "Because each slot you fill uses one thing up. There are n candidates for the first place; \
         whichever you pick, n-1 are left for the second; n-2 for the third, and so on until a single \
         thing is forced into the last place. Multiply those independent choices together and you get \
         n \u{00d7} (n-1) \u{00d7} \u{2026} \u{00d7} 1 = n!. Adding would count something, but not \
         arrangements; and n-to-the-n would let things repeat, which arranging distinct items never \
         does.",
    ));

    // 4. Arrange k of n -- the ordered count that choosing later divides down.
    rounds.push(Round::numeric(
        s,
        "From 5 runners, how many different gold-silver-bronze podiums are possible (the order on the \
         podium matters)?",
        Some(facts(6, &[])),
        60,
        // The unordered TEAM count C(5,3), and 5 cubed.
        &[10, 125],
        "60. You are arranging 3 of the 5, so the product simply stops after three terms: 5 \u{00d7} 4 \
         \u{00d7} 3 = 60. In factorial form that is 5!/(5-3)! = 120/2. This is the ordered count -- \
         and if you stopped caring WHICH medal each runner got, you would divide by the 3! = 6 orders a \
         fixed trio can stand in and land on 10, which is `combinations`. Arranging is the first step; \
         choosing is arranging with the order divided back out.",
    ));

    // 5. The neighbour, made explicit: what the division in 'choose' removes.
    rounds.push(Round::worded(
        s,
        "A gold-silver-bronze podium of 3 from 5 has 60 possibilities, but a TEAM of 3 from 5 has only \
         10. What did dividing the 60 by 6 throw away?",
        Some(facts(6, &[3])),
        "the 3! = 6 orders the same three people can be arranged in",
        &[
            "two of the five runners, who could not be on the team",
            "the slower half of the possible podiums",
        ],
        "The 6 = 3! different orders that one single team of three can line up in. The podium cares \
         about order, so it counts each trio 6 times, once per arrangement; a team does not, so you \
         divide those 6 out and 60 becomes 10. That is the exact seam between this lesson and \
         `combinations`: a combination is a permutation with the orderings you do not care about \
         divided away, nothing more.",
    ));

    // 6. 0! = 1 -- not a convention from nowhere, but the empty arrangement.
    rounds.push(Round::numeric(
        s,
        "How many ways are there to arrange ZERO things -- to lay out an empty shelf?",
        Some(facts(6, &[])),
        1,
        // The tempting 'none', and a stray 2.
        &[0, 2],
        "1. There is exactly one way to arrange nothing: the empty arrangement, where you do nothing \
         and are done. That is why 0! = 1, and it is not a rule invented to be tidy -- it is what keeps \
         every formula working, since n!/(n-k)! with k = n must give n! itself, which forces 0! = 1. An \
         empty product is 1 for the same reason an empty sum is 0: it is the starting value that \
         changes nothing.",
    ));

    Lesson {
        slug: "permutations".into(),
        title: "Arranging, when order matters".into(),
        hook: "Three books have six orders, four have twenty-four, ten have over three million. \
               Counting arrangements is one running-down product -- the factorial -- and it explodes."
            .into(),
        idea: vec![
            "A permutation is an arrangement: a way of putting distinct things in order, where changing \
             the order makes it a different arrangement. The number of ways to order n distinct things \
             is n factorial, written n!, which means n \u{00d7} (n-1) \u{00d7} \u{2026} \u{00d7} 2 \
             \u{00d7} 1 -- you have n choices for the first place, one fewer for each place after, and \
             you multiply them. If you only want to arrange k of the n, you stop the product after k \
             terms, which is n!/(n-k)!. That is the whole machinery, and the sentence carries it: fill \
             the slots one at a time, multiplying the choices as you go."
                .into(),
            "People have counted arrangements for a very long time -- Indian mathematicians stated the \
             factorial rule over a thousand years ago, and English church bell-ringers spent the 1600s \
             ringing the permutations of their bells in 'change ringing', working through the orderings \
             so as never to repeat one. The compact notation came late: the exclamation mark for \
             factorial was introduced by Christian Kramp in 1808, chiefly to save a printer from setting \
             the long product by hand."
                .into(),
            "It is worth learning because 'in how many ways can this be ordered' is the base question \
             under a startling amount of probability and computing, and because its answer grows faster \
             than almost anything else you will meet. Factorial growth outpaces every power and even the \
             exponential, which is precisely why checking all the orderings of a problem -- all the \
             routes a delivery van could take, all the ways to sort a list -- is hopeless past quite \
             small sizes, and why cleverer methods had to be invented. Knowing a count is n! is often \
             the proof that brute force will never finish."
                .into(),
            "You meet it wherever order is the thing being counted: the 52! \u{2248} 8\u{00d7}10\u{2076}\u{2077} \
             orders of a shuffled deck (so large that a truly shuffled deck has almost certainly never \
             existed before), the number of routes in the travelling-salesman problem, the n! possible \
             inputs that force sorting to take at least about n log n comparisons, the arrangements that \
             anagrams and seating plans and tournament schedules count. Its nearest neighbour here is \
             `combinations` -- choosing, where order is ignored -- which is simply a permutation with \
             the unwanted orderings divided out, so the two are one idea read in two directions."
                .into(),
        ],
        rounds,
        takeaway: "Arranging n distinct things in order has n! = n \u{00d7} (n-1) \u{00d7} \u{2026} \u{00d7} 1 \
                   ways; arranging k of them stops the product at k terms. Order matters here, it explodes \
                   faster than any power, and dividing those orders back out is exactly how you reach a \
                   combination."
            .into(),
    }
}

/// Why a bouncing ball stops -- a sum of infinitely many terms that still comes
/// to a finite total. This is the B side of the whole engine, stated at
/// schoolroom size: `fourier` is everything you can DRAW (rotations stacked up),
/// and this is the first taste of everything that MOVES and then settles -- a
/// bounce, a plucked string, a wobbling spring, the damped oscillator in
/// `physics/oscillator.rs`. Each loses a fixed fraction of its height or energy
/// per cycle, which is a geometric series, and a geometric series with ratio
/// under one has a finite sum. That finiteness is the reason a real thing
/// settles in finite time rather than ringing for ever.
///
/// Kept to ratio 1/2 for most of it, because halving is the fraction a reader
/// already owns (and the kid track's `halving` is its neighbour), and because
/// the totals then come out whole: a series starting at `a` with ratio 1/2 sums
/// to exactly `2a`. One general round at ratio 1/3 shows the formula the
/// halving hides, S = a / (1 - r). Every answer is a whole number, every figure
/// is bars or a pie -- no curve to sample, so nothing here can hide a NaN.
fn geometric_decay(s: &mut Seed) -> Lesson {
    // One starting height for the day -- 16, 32 or 64 cm -- so the halves stay
    // whole six steps down and the totals are whole. Dealt from the day, like
    // everything here; no round repeats because each asks a different question
    // of it.
    let h0 = 1i64 << s.between(4, 6);
    // A bar label without a trailing `.0`. The only non-integer height anywhere
    // is the deliberate 0.5 in the "for ever" figure, which this renders as
    // "0.5"; every other value is whole by construction.
    let trim = |v: f64| if v == v.trunc() { format!("{}", v as i64) } else { format!("{v}") };
    let bars = |vs: &[f64]| Visual::Bars {
        bars: vs.iter().map(|&v| Bar { label: trim(v), value: v, tone: Tone::Subject }).collect(),
    };
    let mut rounds = Vec::new();

    // 1. The first four bounces added up -- a FINITE partial sum, and visibly
    //    short of where it is heading. Shown as four falling bars.
    let four: Vec<f64> = (0..4).map(|k| h0 as f64 / (1i64 << k) as f64).collect();
    let partial = h0 + h0 / 2 + h0 / 4 + h0 / 8;
    rounds.push(Round::numeric(
        s,
        "Each bounce reaches half the height of the last. How high do the first four reach added together?",
        Some(bars(&four)),
        partial,
        // The forever-total (jumping ahead) and one bounce short.
        &[2 * h0, partial - h0 / 4],
        format!(
            "{partial}. {h0} + {} + {} + {} = {partial}. Notice it is creeping UP towards \
             something but has not got there: four bounces reach {partial}, and however many \
             more you add the total never passes {}. That ceiling it is sneaking up on is the \
             next round.",
            h0 / 2,
            h0 / 4,
            h0 / 8,
            2 * h0
        ),
    ));

    // 2. The same sum, but FOR EVER. The surprise: infinitely many bounces,
    //    finite total. Six bars now, trailing off towards nothing.
    let many: Vec<f64> = (0..6).map(|k| h0 as f64 / (1i64 << k) as f64).collect();
    rounds.push(Round::numeric(
        s,
        "The bounces go on for ever, each half the last. What do ALL of them add to?",
        Some(bars(&many)),
        2 * h0,
        &[partial, 4 * h0],
        format!(
            "{}. This is the surprise worth keeping: you add on for ever and still land on a \
             finite number. Each term halves the GAP left up to {}, so the running total closes \
             that gap without ever overshooting it -- {} after four bounces, then {}, then {}, \
             homing in on {}. A shrinking-by-half pile sums to exactly twice its first term.",
            2 * h0,
            2 * h0,
            partial,
            partial + h0 / 16,
            partial + h0 / 16 + h0 / 32,
            2 * h0
        ),
    ));

    // 3. The cleanest case of all, on a pie: a half, then half the gap, then
    //    half again -- 1/2 + 1/4 + 1/8 + ... = one whole. The figure shows the
    //    first three terms, 7/8, already nearly there.
    rounds.push(Round::numeric(
        s,
        "Shade half a pie, then half of what is left, then half of that, for ever. How many whole pies get filled?",
        Some(Visual::Pie { total: 8, shaded: 7 }),
        1,
        &[0, 2],
        "One, exactly. Half plus a quarter plus an eighth is already seven eighths -- the slice \
         shown -- and each new term is half of the sliver still blank, so the blank part halves \
         and halves and shuts to nothing. It does not stop a hair short of a whole pie and it \
         does not spill into a second: the total is exactly 1. This is Zeno's old paradox -- to \
         cross a room you must first cross half, then half the rest, for ever, so motion looks \
         impossible -- answered. The infinitely many steps are real; their lengths add to a \
         finite distance, and you arrive.",
    ));

    // 4. The physical one, and the point of the whole lesson: the ball travels
    //    a finite distance and STOPS, though it bounces for ever. Bars of the
    //    peaks it reaches.
    let peaks: Vec<f64> = (1..5).map(|k| h0 as f64 / (1i64 << k) as f64).collect();
    rounds.push(Round::numeric(
        s,
        format!(
            "A ball dropped from {h0} cm rebounds to half its height each bounce, for ever. How far does it travel in total?"
        ),
        Some(bars(&peaks)),
        3 * h0,
        &[2 * h0, 4 * h0],
        format!(
            "{}. It falls {h0}, then every bounce goes UP to a peak and back DOWN the same \
             distance -- twice each peak -- and the peaks {}, {}, {}, ... are a halving series \
             summing to {h0}, so the up-and-down adds {}. Total {h0} + {} = {}. The ball bounces \
             infinitely many times and travels a finite distance, and because the TIME of each \
             bounce is a shrinking series too, it all happens in finite time: the ball genuinely \
             comes to rest. That is damping -- lose a fixed fraction each cycle and you settle -- \
             and it is the same reason a plucked string goes quiet and a pushed swing dies down.",
            3 * h0,
            h0 / 2,
            h0 / 4,
            h0 / 8,
            2 * h0,
            2 * h0,
            3 * h0
        ),
    ));

    // 5. A different ratio, to show the formula the halving case hides. Ratio
    //    1/3, first term 18 or 36, both summing whole.
    let a = 18 * s.between(1, 2);
    let sum = 3 * a / 2;
    rounds.push(Round::numeric(
        s,
        format!("{a} + {} + {} + ..., each a THIRD of the one before. What is the total?", a / 3, a / 9),
        Some(bars(&[a as f64, (a / 3) as f64, (a / 9) as f64])),
        sum,
        &[a + a / 3 + a / 9, 2 * a],
        format!(
            "{sum}. The rule for any such sum is S = a \u{00f7} (1 - r), the first term divided \
             by one-minus-the-ratio: here {a} \u{00f7} (1 - 1/3) = {a} \u{00f7} (2/3) = {sum}. A \
             smaller ratio settles faster and lands nearer the first term -- a third shrinks so \
             quickly that three terms already reach {}, almost all of {sum}. Halving was the \
             same formula with r = 1/2, where 1 - r is also 1/2, so the total came to twice the \
             first term.",
            a + a / 3 + a / 9
        ),
    ));

    Lesson {
        slug: "geometric-decay".into(),
        title: "Why a bouncing ball stops".into(),
        hook: "Add a half, then a quarter, then an eighth, for ever, and you get exactly one -- \
               not infinity. That finite total is why a bouncing ball actually comes to rest."
            .into(),
        idea: vec![
            "A geometric series adds a pile of numbers where each is the same fraction of the \
             one before -- halve, halve, halve. If that fraction (the ratio) is less than one, \
             the terms shrink towards nothing fast enough that even infinitely many of them add \
             to a FINITE total, not infinity. That is the one surprising fact, and everything \
             else is a consequence of it."
                .into(),
            "It comes down to us from Zeno of Elea, about 450 BC, as a paradox meant to prove \
             motion impossible: to cross a room you must first cross half of it, then half of \
             what remains, then half again, for ever -- infinitely many steps, so (he argued) \
             you can never arrive. The hole in it waited two thousand years for the limit to be \
             made precise: those infinitely many steps have lengths 1/2 + 1/4 + 1/8 + ... that \
             add to exactly 1, a finite distance, so of course you arrive. The paradox was the \
             first time anyone noticed that an endless sum can be finite."
                .into(),
            "The total has a formula worth knowing, S = a / (1 - r): the first term divided by \
             one minus the ratio. Halving (r = 1/2) gives S = 2a, twice the first term; a third \
             (r = 1/3) gives three-halves of it. The intuition under the formula is that each \
             term pays off a fixed fraction of the GAP still remaining up to the total, so the \
             running sum closes on S and never passes it. Worth learning because it is the \
             honest answer to 'how can something happen infinitely often and still end' -- a \
             question that turns up the moment anything decays."
                .into(),
            "And it turns up everywhere things settle. A bounce keeps a fixed fraction of its \
             height, a plucked string a fixed fraction of its loudness, a wobbling spring a fixed \
             fraction of its energy each swing -- geometric decay every time -- so although the \
             idealised maths says they move for ever, the total distance and the total time are \
             finite sums and the thing comes to rest. The same series is radioactive half-life, \
             compound interest run backwards, and why halving a sorted list to search it is so \
             fast. It is the plain-arithmetic shadow of the damped oscillator in the engine here; \
             its continuous cousin is the exponential (`why-e`), which is this made smooth, and \
             the neighbour a reader already half-knows is `halving` -- this is halving asked to \
             keep going for ever."
                .into(),
        ],
        rounds,
        takeaway: "A geometric series with ratio under one has a finite total, a / (1 - r), \
                   however many terms you add. That is why everything that loses a fixed fraction \
                   each step -- a bounce, a note, a spring -- settles in finite time instead of \
                   going on for ever."
            .into(),
    }
}

/// The handshake lemma -- the first theorem of graph theory, and the whole of
/// a missing AREA (graphs and networks) opened at its front door. A graph is
/// dots joined by lines; a dot's DEGREE is how many lines touch it; and adding
/// up every degree always gives an even number, because each line has two ends
/// and is counted once at each. The famous consequence: at any party, an EVEN
/// number of people shook an odd number of hands.
///
/// It earns a lesson for three reasons. It is a whole area the shelf had
/// nothing on -- the brief named "graphs and networks" as missing explicitly.
/// It is the cleanest example of DOUBLE COUNTING, the proof technique of
/// counting one thing two ways and setting the answers equal, which turns up
/// everywhere from combinatorics to physics. And its parity argument proves
/// impossibility -- five people cannot each shake exactly three hands, because
/// 5 x 3 = 15 is odd and no sum of degrees can be odd -- which is a kind of
/// certainty arithmetic alone rarely gives.
///
/// The figure is bars: one bar per person, its height their handshake count.
/// Safe integer heights, no curve to sample. The degree sequences drawn are all
/// genuinely realisable as graphs (checked by hand), so the picture never
/// claims a party that could not happen -- the shape-lesson rule that a figure
/// must not quietly lie, applied to a bar chart.
fn handshake_lemma(s: &mut Seed) -> Lesson {
    let bars = |ds: &[i64], odd_key: bool| Visual::Bars {
        bars: ds
            .iter()
            .map(|&d| Bar {
                label: d.to_string(),
                value: d as f64,
                // When the lesson is about ODD degrees, the odd bars are the
                // subject and the even ones recede -- tone carries the meaning,
                // not a colour chosen by hand.
                tone: if odd_key && d % 2 == 1 { Tone::Key } else { Tone::Subject },
            })
            .collect(),
    };
    let mut rounds = Vec::new();

    // A realisable four-person party: A-B,A-C,A-D,B-C -> degrees 3,2,2,1, four
    // handshakes. Fixed, because it is the worked example the lemma is read off.
    let party = [3i64, 2, 2, 1];
    let total = party.iter().sum::<i64>(); // 8

    // 1. Add the degrees. The answer is even, and that is the whole point.
    rounds.push(Round::numeric(
        s,
        "Each bar is one person and how many hands they shook. Add all the counts up -- what do you get?",
        Some(bars(&party, false)),
        total,
        // Odd distractors on purpose: the lesson is that this total can NEVER be
        // odd, so the wrong answers are the ones a careless count might give.
        &[total - 1, total + 1],
        format!(
            "{total}. Add them: 3 + 2 + 2 + 1 = {total}, an even number -- and it was never \
             going to be anything else. Every handshake joins TWO people, so it is counted once \
             on each of their tallies; the grand total counts every handshake exactly twice, so \
             it is twice a whole number, which is even. This is double counting: the same \
             handshakes, tallied two ways."
        ),
    ));

    // 2. So the number of handshakes is half the total.
    rounds.push(Round::numeric(
        s,
        "So how many handshakes actually happened at this party?",
        Some(bars(&party, false)),
        total / 2,
        &[total, 2],
        format!(
            "{}. Each handshake added one to TWO people's counts, so the {total} is twice the \
             real number of handshakes -- halve it, {} = {}. Counting a thing by counting its \
             ends, then dividing by the ends-per-thing, is a move you will make again and again; \
             here a handshake has two ends, so you divide by two.",
            total / 2,
            total,
            total / 2
        ),
    ));

    // 3. The famous consequence: an even number of people shook an odd number
    //    of hands. A realisable five-person party with degrees 3,3,2,1,1 -- the
    //    odd ones (3,3,1,1) coloured as the subject.
    let party2 = [3i64, 3, 2, 1, 1];
    let odd_count = party2.iter().filter(|d| *d % 2 == 1).count() as i64; // 4
    rounds.push(Round::numeric(
        s,
        "How many of these people shook an ODD number of hands?",
        Some(bars(&party2, true)),
        odd_count,
        // Odd distractors again: the count of odd-shakers is itself always even,
        // so an odd answer is exactly the trap.
        &[odd_count - 1, odd_count + 1],
        format!(
            "{odd_count} -- the four coloured bars, 3, 3, 1 and 1. And notice it is EVEN, which \
             is the lemma's famous half: the odd counts have to pair up, because the total of all \
             counts is even and the even bars contribute nothing to its oddness, so the odd bars \
             must come in an even number to keep the sum even. You can never find a party where \
             an odd number of people shook an odd number of hands."
        ),
    ));

    // 4. The complete party, varying with the day: everyone shakes everyone.
    //    Links to the neighbour, `triangular-numbers`.
    let n = 5 + s.between(0, 1); // 5 or 6
    let complete = vec![n - 1; n as usize];
    let shakes = n * (n - 1) / 2;
    rounds.push(Round::numeric(
        s,
        format!("Now {n} people, and everyone shakes everyone else exactly once. How many handshakes in all?"),
        Some(bars(&complete, false)),
        shakes,
        // The degree sum (n(n-1)) is the trap -- forgetting to halve.
        &[n * (n - 1), n],
        format!(
            "{shakes}. Each of the {n} people shakes the other {}, so every bar is {} and the \
             counts add to {}. Halve it for the handshakes: {} \u{00f7} 2 = {shakes}. That is the \
             {n}th triangular number -- the same count as `triangular-numbers` reaches by adding \
             1 + 2 + ... + {}, because the {}th person arriving shakes the {} already there.",
            n - 1,
            n - 1,
            n * (n - 1),
            n * (n - 1),
            n - 1,
            n,
            n - 1
        ),
    ));

    // 5. The ring -- everyone shakes exactly two, their neighbours -- which is
    //    also Euler's one-stroke condition. The "where used" round.
    rounds.push(Round::numeric(
        s,
        format!("{n} people stand in a ring; each shakes only their two neighbours. How many handshakes?"),
        Some(bars(&vec![2i64; n as usize], false)),
        n,
        &[2 * n, n - 1],
        format!(
            "{n}. Everyone has degree two, so the counts add to {}, and halving gives {n} \
             handshakes -- one per gap in the ring. Every dot having an EVEN degree is exactly \
             Euler's condition for drawing a shape in one unbroken stroke that ends where it \
             began, the question he answered about the seven bridges of K\u{00f6}nigsberg in \
             1736 -- the moment graph theory was born.",
            2 * n
        ),
    ));

    Lesson {
        slug: "handshake-lemma".into(),
        title: "Counting handshakes twice".into(),
        hook: "Add up how many hands everyone at a party shook, and you always get an even \
               number -- and that one fact is the whole front door to graph theory."
            .into(),
        idea: vec![
            "Draw people as dots and handshakes as lines between them -- that picture is a GRAPH, \
             and the number of lines meeting a dot is its DEGREE, how many hands that person \
             shook. The handshake lemma says: add up every dot's degree and the total is always \
             even. It is a fact about any network at all -- friendships, roads, wires, atoms in a \
             molecule -- not just parties."
                .into(),
            "It was first noticed by Euler in 1736, over the puzzle of whether you could walk the \
             seven bridges of Königsberg crossing each exactly once. He turned the map into dots \
             and lines, and in solving it invented graph theory and the first stirrings of \
             topology. The handshake lemma is the very first thing that falls out of looking at \
             the world that way."
                .into(),
            "The reason to learn it is the reason it is true: every line has two ends, so when \
             you add up all the degrees you count each line exactly twice -- the total is twice \
             the number of lines, hence even. That trick, counting one thing two different ways \
             and setting the answers equal, is called double counting, and it is one of the most \
             powerful moves in all of mathematics; this is its cleanest first example."
                .into(),
            "From the lemma falls a surprising certainty: an even number of people always shook \
             an odd number of hands, and five people can NEVER each shake exactly three (that \
             would total fifteen, an odd number, which no sum of degrees can be). It is used to \
             decide whether a shape can be drawn without lifting the pen (all degrees even, or \
             exactly two odd), to check networks and molecular valence, and to prove things \
             impossible by parity. Its nearest neighbours here are `triangular-numbers` -- which \
             counts the handshakes when everyone shakes everyone -- and `odd-even`, the parity it \
             turns on."
                .into(),
        ],
        rounds,
        takeaway: "Every connection has two ends, so the degrees in any network add to twice the \
                   number of connections -- always even. Hence an even number of people shook an \
                   odd number of hands, and some parties are simply impossible."
            .into(),
    }
}

/// Damped oscillation -- the B side of `sine-and-cosine`, and the reason
/// everything that wobbles eventually stops.
///
/// `sine-and-cosine` draws the pure wave: a point going round a circle for
/// ever, the A side, the clock that never stops. Nothing real does that. Pluck
/// a string, push a swing once, knock a glass -- it wobbles, and each wobble is
/// smaller than the last. To describe that you take the pure wave and multiply
/// it by a shrinking factor, which is `geometric-decay` made smooth. The wave
/// gives the wobble, the decay gives the fading, and the product is the shape of
/// almost everything that moves and then settles.
///
/// This is the lesson the owner's own foundation points at: the package already
/// holds `physics::oscillator` as omega and zeta, and the stated path is complex
/// numbers -> Fourier -> Laplace. Giving the exponent a real part -- so the
/// point spirals IN as well as round -- is exactly the step the Laplace
/// transform is for, and it is the difference between describing things that
/// merely repeat and things that settle.
///
/// Numbers stay whole: the envelope halves over equal stretches of time, so
/// every height asked for comes out of 16, 8, 4, 2, 1.
fn damped_oscillation(s: &mut Seed) -> Lesson {
    use std::f64::consts::TAU;

    // A pure, undamped sine: the A side, drawn so the reader sees what "does
    // not fade" looks like before being asked to fade it.
    let pure: Vec<(f64, f64)> = (0..=140)
        .map(|k| {
            let t = k as f64 * 6.0 / 140.0;
            (t, (t * TAU).sin())
        })
        .collect();

    // A decaying sine: the wobble inside a shrinking envelope. Finite and
    // inside [-1, 1] everywhere, so the figure checker's NaN/off-canvas sweep
    // has nothing to catch.
    let damped: Vec<(f64, f64)> = (0..=140)
        .map(|k| {
            let t = k as f64 * 6.0 / 140.0;
            (t, (-0.55 * t).exp() * (t * TAU).sin())
        })
        .collect();

    // An overdamped return: so much damping there is no wobble at all, just a
    // smooth easing back to rest -- the door closer of round 4.
    let creep: Vec<(f64, f64)> = (0..=140)
        .map(|k| {
            let t = k as f64 * 6.0 / 140.0;
            (t, (-1.3 * t).exp())
        })
        .collect();

    let mut rounds = Vec::new();

    // 1. What damping IS: the pure wave has to be shrunk over time.
    rounds.push(Round::worded(
        s,
        "This is a pure sine wave -- it repeats for ever at the same size. A plucked guitar string \
         does NOT. What has to be done to the wave to describe a note that fades away?",
        Some(Visual::Graph {
            pts: pure,
            segs: vec![],
            dots: vec![],
            xlabel: "time".into(),
            ylabel: "height".into(),
        }),
        "multiply it by a factor that shrinks as time goes on",
        &[
            "speed the wave up so it finishes sooner",
            "add a second, taller wave on top of it",
            "shift the whole wave upward",
        ],
        "You multiply it by a shrinking factor -- an envelope. The wave on its own sets the PITCH \
         (how fast it wobbles) and never changes size; laying a factor over it that gets smaller \
         with time makes each swing smaller than the last, which is fading. Speeding it up only \
         raises the pitch, and adding or shifting changes the shape but never makes it die away. A \
         damped oscillation is exactly this product: a wobble living inside a shrinking envelope.",
    ));

    // 2. The envelope is geometric decay -- same proportion each equal time.
    rounds.push(Round::numeric(
        s,
        "The envelope loses the same FRACTION of its height in every second: 16 mm, then 8, then 4. \
         What is it after the next second?",
        Some(Visual::Bars {
            bars: vec![
                Bar { label: "0 s".into(), value: 16.0, tone: Tone::Subject },
                Bar { label: "1 s".into(), value: 8.0, tone: Tone::Subject },
                Bar { label: "2 s".into(), value: 4.0, tone: Tone::Subject },
            ],
        }),
        2,
        // Thought it drops by a fixed amount to zero, subtracted 4 to 0,
        // subtracted 1, or rounded down to nothing.
        &[0, 3, 1],
        "Two. It is halving -- losing the same PROPORTION each second, not the same amount -- so 4 \
         becomes 2, and the one after is 1. This is `geometric-decay` made smooth: over any equal \
         stretch of time the height shrinks by the same factor, which is what the letter e is for \
         (see `why-e`). Subtracting a fixed amount would hit zero and stop; a proportion never \
         quite reaches zero, which is why a ringing note fades but in theory never fully ends.",
    ));

    // 3. Put wobble and envelope together: the damped wave. What shape?
    rounds.push(Round::worded(
        s,
        "Here is the height of a struck tuning fork over time -- the wobble and the shrinking \
         envelope together. What is its shape?",
        Some(Visual::Graph {
            pts: damped,
            segs: vec![],
            dots: vec![Dot { at: (0.25, 0.86), label: "1st peak".into(), tone: Tone::Key }],
            xlabel: "time".into(),
            ylabel: "height".into(),
        }),
        "a wave whose swings get smaller and smaller, fading toward the middle",
        &[
            "a wave whose swings get bigger and bigger",
            "a wave that stays exactly the same size for ever",
            "a straight line sloping steadily downward",
        ],
        "A shrinking wave. The wobble is the pure sine -- same rate the whole time, so the pitch \
         never changes -- and the fade is the envelope pulling every peak closer to the middle \
         line. This single picture is the honest model of a plucked string, a struck bell, a swing \
         given one push, and a needle settling on a reading. Its nearest neighbour is \
         `sine-and-cosine`: a damped oscillation IS that wave, with a `geometric-decay` laid over \
         it.",
    ));

    // 4. Too much damping kills the wobble -- the door closer.
    rounds.push(Round::worded(
        s,
        "A door closer is a spring with a LOT of damping. When you let the door go, what does it \
         do?",
        Some(Visual::Graph {
            pts: creep,
            segs: vec![],
            dots: vec![],
            xlabel: "time".into(),
            ylabel: "door angle".into(),
        }),
        "eases shut once, without swinging back and forth",
        &[
            "swings open and shut many times before stopping",
            "slams shut and bounces back open",
            "stays exactly where you let it go",
        ],
        "It eases shut once and does not swing. Enough damping kills the wobble entirely -- the \
         height just creeps back to rest, never crossing the middle, which engineers call \
         overdamped. Too LITTLE damping and the door would swing back and forth many times; this is \
         the trade-off every designer tunes, and it is set by one number, the damping, not by the \
         spring. The wobble rate is the wave; the damping decides how fast -- or whether -- it \
         dies.",
    ));

    // 5. The application that names the whole idea: same spring, different damping.
    rounds.push(Round::worded(
        s,
        "Two cars hit the same bump. One settles in a single smooth dip; the other bounces up and \
         down five times. What is different between them?",
        None,
        "how much damping their shock absorbers have",
        &[
            "how fast the cars were being driven",
            "the size of the bump in the road",
            "the stiffness of the springs only",
        ],
        "The damping. Both cars have much the same spring, so they wobble at much the same rate -- \
         what differs is how fast that wobble fades. A shock absorber IS the damping; a worn one is \
         a spring that has lost it, which is why an old car floats and bounces down the road long \
         after the bump. Get the damping right and one bump gives one dip; this is why 'damped \
         oscillation' is not a curiosity but the thing the whole of `physics::oscillator` is built \
         to get right -- the B side of `sine-and-cosine`, everything that moves and then settles.",
    ));

    Lesson {
        slug: "damped-oscillation".into(),
        title: "Why everything that wobbles, settles".into(),
        hook: "A pure sine wave repeats for ever; a real plucked string fades. Lay a shrinking \
               factor over the wave and you have the shape of almost everything that moves and \
               then stops."
            .into(),
        idea: vec![
            "A sine wave on its own repeats for ever at the same height -- it is the clock that \
             never stops, the A side of this whole subject. Nothing real behaves like that. Pluck a \
             string, push a swing once, knock a wine glass with a spoon: it wobbles, and each \
             wobble is smaller than the one before, until it is still. To describe that you take \
             the pure wave and multiply it by a factor that shrinks as time goes on -- a decay. The \
             wave gives the wobble and sets the pitch; the shrinking factor gives the fading. The \
             product is a damped oscillation: a wiggle living inside a shrinking envelope."
                .into(),
            "Where it comes from is the prettiest part. The pure wave is a point going round a \
             circle -- the (cos, sin) pair `sine-and-cosine` draws. Give the thing turning it an \
             extra, inward pull and the point does not just go round, it spirals IN toward the \
             middle as it turns. That one addition -- a real part on the exponent, alongside the \
             turning part -- is the whole step from mathematics that describes things which merely \
             repeat to mathematics that describes things which settle, and it is exactly what the \
             Laplace transform is built on. The shrinking factor itself is `geometric-decay` made \
             smooth: instead of halving in discrete steps it shrinks by the same proportion in \
             every equal stretch of time, which is the one thing the letter e exists to say."
                .into(),
            "It is worth learning because it is the honest model of the world, where the \
             frictionless one is a lie. A perfect pendulum and a lossless circuit live only on \
             paper; every real spring, bell, bridge and circuit leaks energy, and the rate it leaks \
             -- the damping -- decides everything you actually care about. A lot of damping and a \
             thing settles quickly and cleanly, like a good car over a bump; a little and it rings \
             for a long time, like a bell; too little on a bridge and it sways until it falls. \
             Engineers almost never choose whether a thing oscillates -- the spring decides that -- \
             they choose how fast the oscillation dies, and that choice is this one number."
                .into(),
            "You meet it everywhere something is struck, plucked or knocked and then left alone: a \
             guitar string and the note fading after it, a car's shock absorbers tuned so one bump \
             is one dip and not a bounce down the road, the RLC circuit that tunes a radio, a \
             skyscraper's mass damper steadying it in the wind, a kitchen scale's needle settling \
             on a weight. Its nearest neighbour here is `sine-and-cosine` -- a damped oscillation \
             IS that wave with a shrinking factor over it -- and `geometric-decay`, which is that \
             shrinking factor drawn on its own. Put the two together and you have the B side of the \
             engine under this whole site: the A side is everything you can draw, the B side is \
             everything that moves."
                .into(),
        ],
        rounds,
        takeaway: "A damped oscillation is a pure sine wave multiplied by a shrinking envelope: the \
                   wave sets the pitch, the envelope fades it. One number -- the damping -- decides \
                   whether a thing rings, settles cleanly, or never wobbles at all, which is why it \
                   is the honest model of every real spring, string and circuit."
            .into(),
    }
}

/// Symmetry -- the lesson the seventh figure kind was built for.
///
/// `Visual::Shape` arrived on 2026-12-28 with a `folds` field that drew and
/// that nothing used; the brief named symmetry as the lesson it was waiting
/// for, twice. This is it. A line of symmetry is a fold that lands the shape
/// exactly on itself, and counting them is the doorway a schoolchild has to
/// the single most reusable idea in mathematics and physics: what stays the
/// same when something moves.
///
/// Why grown rather than kid: the answer -- how many folds match -- is not
/// visible in the figure the way a kid lesson requires (you have to IMAGINE
/// the fold), so it belongs on the track that asks you to see the idea rather
/// than count it off the page. The rounds lean on the real misconceptions: a
/// rectangle's diagonals are not symmetry lines, and a line through a vertex
/// and the opposite edge is ONE line, not two.
///
/// The question figures carry no fold lines -- drawing them would hand over
/// the answer -- except the first, which shows a square's four folds so the
/// word "symmetry line" has a picture before it is asked about.
fn symmetry(s: &mut Seed) -> Lesson {
    // A regular n-gon, corners in order, radius 4, nudged so none sits at a
    // silly angle. Pure f64 trig from std -- no dependency, like everything
    // here. `well_drawn` guarantees it is convex and has an inside; a regular
    // polygon always is.
    let regular = |n: i64| -> Vec<(f64, f64)> {
        let r = 4.0;
        // Start at the top for an even n (flat-ish bottom), point-up for odd.
        let start = std::f64::consts::FRAC_PI_2;
        (0..n)
            .map(|k| {
                let a = start + 2.0 * std::f64::consts::PI * (k as f64) / (n as f64);
                (r * a.cos(), r * a.sin())
            })
            .collect()
    };
    let shape = |pts: Vec<(f64, f64)>, folds: Vec<Seg>| -> Visual {
        Visual::Shape { pts, sides: Vec::new(), folds, grid: false, tone: Tone::Subject }
    };
    let fold = |from: (f64, f64), to: (f64, f64)| Seg { from, to, label: String::new(), tone: Tone::Key };

    let mut rounds = Vec::new();

    // 1. The intro, and the only figure that shows its folds. A square with its
    //    four symmetry lines drawn, so "a line of symmetry" has a picture before
    //    it is ever asked for. Here the answer IS on the page -- count the
    //    dashed lines -- which is the point: this round defines the word.
    let sq = vec![(0.0, 0.0), (6.0, 0.0), (6.0, 6.0), (0.0, 6.0)];
    let sq_folds = vec![
        fold((3.0, 0.0), (3.0, 6.0)),
        fold((0.0, 3.0), (6.0, 3.0)),
        fold((0.0, 0.0), (6.0, 6.0)),
        fold((6.0, 0.0), (0.0, 6.0)),
    ];
    rounds.push(Round::numeric(
        s,
        "Each dashed line folds this square so the two halves land exactly on each other. How many are there?",
        Some(shape(sq, sq_folds)),
        4,
        &[2, 6],
        "Four. A square folds onto itself across its vertical midline, its horizontal midline, and \
         each of its two diagonals -- four different folds, each one a line of symmetry. That is all \
         a line of symmetry is: a crease where the shape lands back on itself, a mirror the shape \
         does not notice. Every other round hides these lines, because the skill is seeing them \
         without being shown.",
    ));

    // The rest: no folds drawn. Each is one shape with a distinct count, so no
    // two rounds are the same question. Dealt once, in a shuffled order, so the
    // sequence moves with the day without any round repeating.
    let rect = vec![(0.0, 0.0), (6.0, 0.0), (6.0, 3.0), (0.0, 3.0)];
    // Tall and narrow, and that is not decoration.
    //
    // This was (0,0),(4,0),(2,3.2) until a screenshot of the matching round
    // put it next to the equilateral: sides of 4, 3.77 and 3.77 \u{2014} a six
    // per cent difference nobody can see. Shown alone it made the choice round
    // unfair too, because a shape that LOOKS equilateral makes the distractor
    // 3 a perfectly good answer to "how many lines of symmetry". Base 3.6
    // against equal sides of 5.9 cannot be mistaken for anything.
    //
    // Worth stating as a rule: `well_formed` refuses two rows that are the
    // SAME figure, and nothing in Rust can refuse two that merely LOOK the
    // same. That is a judgement, and it needs a human or a screenshot.
    let iso = vec![(0.0, 0.0), (3.6, 0.0), (1.8, 5.6)];
    // The same triangle again for the matching round at the end: `iso` itself
    // is moved into `rest` below.
    let iso2 = iso.clone();
    let rest: Vec<(Visual, i64, Vec<i64>, String)> = vec![
        (
            shape(rect, Vec::new()),
            2,
            vec![4, 1],
            "Two. A (non-square) rectangle folds onto itself across the vertical midline and the \
             horizontal midline -- and that is all. The diagonals are the trap: fold a long \
             rectangle along a diagonal and a long side lands across a short side, so the halves do \
             NOT match. Only a square, with all sides equal, has diagonals that are symmetry lines. \
             So a rectangle has two, not four."
                .into(),
        ),
        (
            shape(regular(3), Vec::new()),
            3,
            vec![6, 1],
            "Three. An equilateral triangle has one symmetry line through each corner, running to the \
             midpoint of the opposite side -- three corners, three lines. The tempting answer is six, \
             from counting a line through a corner and a line to the opposite edge as two different \
             things: they are the same line. Count lines, not ends."
                .into(),
        ),
        (
            shape(iso, Vec::new()),
            1,
            vec![3, 0],
            "One. This triangle has two equal sides and a different third, so it folds onto itself in \
             exactly one way: down the middle, from the apex to the midpoint of the base. It is not \
             three (that is the equilateral triangle, where all three sides match) and not zero -- a \
             shape with a pair of equal sides always has the one fold between them. The number of \
             symmetry lines is a fingerprint of how regular a shape is."
                .into(),
        ),
        (
            shape(regular(5), Vec::new()),
            5,
            vec![10, 4],
            "Five. A regular pentagon has one symmetry line through each corner to the middle of the \
             opposite side: five corners, five lines. A regular n-sided shape has exactly n lines of \
             symmetry -- the count equals the number of sides. Ten is the double-counting error again \
             (each line has two ends); four is simply a miscount."
                .into(),
        ),
        (
            shape(regular(6), Vec::new()),
            6,
            vec![3, 12],
            "Six. A regular hexagon has six: three run corner-to-opposite-corner and three run \
             edge-midpoint-to-edge-midpoint, which is why it is easy to see only three of them. A \
             regular n-gon has n lines of symmetry, so a hexagon has six, a heptagon seven, and a \
             circle -- the limit -- has infinitely many, which is exactly what makes it the most \
             symmetric shape of all."
                .into(),
        ),
    ];
    for i in s.order(rest.len()) {
        let (visual, right, wrong, why) = &rest[i];
        rounds.push(Round::numeric(
            s,
            "How many lines of symmetry does this shape have -- folds where the two halves land exactly on each other?",
            Some(visual.clone()),
            *right,
            wrong,
            why.clone(),
        ));
    }

    // The last round: four shapes and four counts, joined up.
    //
    // The owner asked for the grown-up half of the two shapes his son likes,
    // and this is matching's first appearance on the grown track \u{2014} which is
    // also the test of whether the round shape was built right. It is a table
    // of four shapes and a prompt; no new engine, no new figure kind, nothing
    // in `lib.rs` touched. If adding the second one had cost more than that,
    // the design would have been wrong.
    //
    // Three triangles and a rectangle, on purpose. The three triangles look
    // alike at a glance and have ZERO, ONE and THREE folds, so the round
    // cannot be answered by shape-recognition \u{2014} you have to look for the
    // fold in each one. And the rectangle is the trap this lesson names out
    // loud: it has two, not the four its diagonals suggest.
    //
    // The zero is the one nobody has met yet. Every round above has an answer
    // of at least one, so a reader has quietly learned that a fold always
    // exists; the 3-4-5 triangle is where that stops being true. Making the
    // surprise a row in a matching table rather than its own question is the
    // point of the shape: it is discovered by elimination, which is a better
    // way to meet "none" than being asked for it.
    let scalene = vec![(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)];
    let eq = regular(3);
    let rect2 = vec![(0.0, 0.0), (6.0, 0.0), (6.0, 3.0), (0.0, 3.0)];
    let sym_rows: Vec<(Visual, &str)> = vec![
        (shape(scalene, Vec::new()), "0"),
        (shape(iso2, Vec::new()), "1"),
        (shape(rect2, Vec::new()), "2"),
        (shape(eq, Vec::new()), "3"),
    ];
    rounds.push(Round::matching(
        s,
        "Join each shape to its number of lines of symmetry.",
        &sym_rows,
        "Zero, one, two, three. The three triangles are the whole point: they look alike and they \
         are not alike. The 3-4-5 right triangle has three different side lengths, so there is no \
         fold anywhere that lands it on itself \u{2014} zero, and zero is a real answer, which is \
         easy to forget after a page of shapes that all had one. The isosceles has two equal sides \
         and therefore exactly one fold, down the middle between them. The equilateral has three \
         equal sides and three folds. So the count is reading off how many ways the shape repeats \
         itself, and 'how regular is this?' has a number. The rectangle is the trap: two, not four, \
         because folding a long rectangle along a diagonal lays a long side across a short one. \
         Done side by side rather than one at a time, this is the first look at a classification \
         \u{2014} shapes sorted by their symmetry group rather than by what they are called, \
         which is exactly the move Klein's Erlangen programme made for the whole of geometry.",
    ));

    Lesson {
        slug: "symmetry".into(),
        title: "Folding a shape onto itself".into(),
        hook: "A line of symmetry is a fold where the two halves land exactly on each other. Counting \
               them is the first step into the deepest idea in mathematics: what stays the same when \
               things move."
            .into(),
        idea: vec![
            "A line of symmetry is a fold that lands a shape exactly on itself -- a crease where one \
             half is the mirror of the other. More generally, a symmetry is ANY motion that leaves a \
             thing looking unchanged: a flip across a line, or a turn about a point. A square has four \
             symmetry lines and also looks the same after a quarter turn; an equilateral triangle has \
             three lines and a third turn. The quiet surprise is that these motions combine -- do one \
             flip then another and the result is a turn -- and that every one of them can be undone. A \
             set of moves you can combine and reverse is a GROUP, and the symmetries of any shape form \
             one."
                .into(),
            "People decorated with symmetry for thousands of years -- friezes, tilings, the seventeen \
             wallpaper patterns -- long before anyone studied it as mathematics. That came in the \
             1800s, when Evariste Galois, working out which equations can be solved by a formula, \
             found that the answer lived not in the equation but in the symmetries of its solutions; \
             and Felix Klein, in his 1872 Erlangen programme, proposed that a geometry simply IS its \
             group of symmetries -- the properties worth studying are the ones its motions leave \
             unchanged. Symmetry stopped being a decoration and became the organising idea."
                .into(),
            "It is worth learning because symmetry is the precise form of 'what stays the same when \
             something changes', and that turns out to be the most powerful question in science. Its \
             sharpest statement is Noether's theorem (1918): every continuous symmetry of the laws of \
             physics is a conservation law. Because the laws do not change from place to place, \
             momentum is conserved; because they do not change over time, energy is conserved. \
             Conservation of energy is not a separate fact bolted on -- it is the symmetry of time, \
             read as arithmetic. Learn to see symmetry and you are learning to see what is protected."
                .into(),
            "You meet it everywhere structure is preserved: crystallography classifies every crystal \
             by its symmetry group (there are exactly 230 in three dimensions), chemistry reads a \
             molecule's spectrum off its symmetries, particle physics builds its whole Standard Model \
             on 'gauge' symmetries, and error-correcting codes and Rubik's-cube solutions are group \
             theory in disguise. Its nearest neighbour here is the plain reflections and rotations you \
             already know from a mirror and a turntable, and the regular polygons from school -- this \
             lesson just counts them carefully and names what counting them is the start of."
                .into(),
        ],
        rounds,
        takeaway: "A line of symmetry is a fold that lands a shape on itself; a regular n-sided shape has \
                   n of them, a rectangle has two (never the diagonals), an isosceles triangle one. Counting \
                   these flips and turns -- moves you can combine and undo -- is the first step into group \
                   theory, and through Noether into why energy is conserved."
            .into(),
    }
}

/// Inclusion-exclusion -- counting "A or B" when the two groups overlap. The gap
/// it fills: `and_or_not` names union and intersection as logic, and `chance`
/// uses the addition rule, but nothing on the site COUNTS a union, and the one
/// correction it needs -- subtract the overlap, because adding the groups counts
/// the shared part twice -- is the counting skeleton under both. One idea: to
/// count everyone in A or B, add the two sizes, then take the overlap back out
/// once.
///
/// The figure cuts the union into its three disjoint pieces as bars -- only-A,
/// both, only-B -- so the thing being double-counted is the middle bar you can
/// point at, and the answer is just the three heights added. Every count is a
/// small whole number; it leans on `altogether` (adding the groups) and
/// `take_away` (subtracting the overlap).
fn inclusion_exclusion(s: &mut Seed) -> Lesson {
    // The union split into the three parts that do not overlap: only-A, both,
    // only-B. Their heights add to |A or B|, and the shared middle -- the part
    // adding the two groups counts twice -- is toned Key.
    let split = |only_a: i64, both: i64, only_b: i64| -> Visual {
        Visual::Bars {
            bars: vec![
                Bar { label: "only first".into(), value: only_a as f64, tone: Tone::Subject },
                Bar { label: "both".into(), value: both as f64, tone: Tone::Key },
                Bar { label: "only second".into(), value: only_b as f64, tone: Tone::Other },
            ],
        }
    };

    let mut rounds = Vec::new();

    // The basic correction: add, then subtract the overlap once.
    rounds.push(Round::numeric(
        s,
        "20 people like tea, 15 like coffee, and 8 like BOTH. How many like at least one of them?",
        Some(split(12, 8, 7)),
        27,
        // Forgot the overlap entirely (just added); and added the overlap a third
        // time instead of subtracting it.
        &[35, 43],
        "27. Adding 20 + 15 = 35 counts the 8 who like both ONCE in the tea pile and again in the \
         coffee pile -- twice over. Subtract that 8 back out once and you get 27. In symbols \
         |A \u{222a} B| = |A| + |B| \u{2212} |A \u{2229} B|: add the parts, then remove the double-counted \
         middle. The bars show it -- 12 only-tea, 8 both, 7 only-coffee, which add straight to 27.",
    ));

    // A second instance, so the rule is seen not just read.
    rounds.push(Round::numeric(
        s,
        "In a class, 18 play football and 12 play chess; 5 play both. How many play at least one?",
        Some(split(13, 5, 7)),
        25,
        // Added without correcting; and subtracted twice.
        &[30, 20],
        "25. 18 + 12 = 30, but the 5 who do both are in each of those counts, so they are counted \
         twice -- take the 5 out once to get 25. Not twice: the overlap was double-counted, not \
         triple-counted, so it comes out exactly one time. |A \u{222a} B| = 18 + 12 \u{2212} 5 = 25.",
    ));

    // Run the formula backwards to find the overlap -- the same rule, rearranged.
    rounds.push(Round::numeric(
        s,
        "14 pupils own a cat, 9 own a dog, and 20 own at least one of the two. How many own BOTH?",
        Some(split(11, 3, 6)),
        3,
        // |A|+|B| (ignored the union figure); and |union|-one-group only.
        &[23, 6],
        "3. The same rule read in reverse: 14 + 9 = 23 counts the both-owners twice, and the true \
         total of distinct owners is 20, so the extra 23 \u{2212} 20 = 3 IS the overlap. Rearranging \
         |A \u{222a} B| = |A| + |B| \u{2212} |A \u{2229} B| gives |A \u{2229} B| = |A| + |B| \u{2212} \
         |A \u{222a} B| -- whenever three of the four counts are known, the fourth drops out.",
    ));

    // Why the subtraction is forced, as reasoning rather than a recipe.
    rounds.push(Round::worded(
        s,
        "Why can you not simply add the two group sizes to count how many are in one group or the \
         other?",
        Some(split(9, 4, 6)),
        "anyone in both groups gets counted once in each, so adding counts them twice",
        &[
            "because the two groups are usually different sizes",
            "you can, as long as both groups are small enough",
        ],
        "Because the overlap belongs to both groups, so plain addition lists each shared member \
         twice -- once under A, once under B. Size has nothing to do with it; a single person in \
         both is already one too many. The fix is to subtract the overlap exactly once, which is why \
         the rule is called inclusion-exclusion: include everything, then exclude what you \
         double-counted. If the groups do not overlap at all, the overlap is zero and plain adding \
         was right all along.",
    ));

    // Where the same skeleton turns up.
    rounds.push(Round::worded(
        s,
        "This 'add the parts, subtract the overlap' rule is the counting skeleton of which everyday \
         formula?",
        Some(split(10, 5, 8)),
        "the probability rule P(A or B) = P(A) + P(B) \u{2212} P(A and B)",
        &[
            "the rule for independent chances, P(A and B) = P(A) \u{00d7} P(B)",
            "the order of operations, brackets before multiplying",
        ],
        "The addition rule for probability is inclusion-exclusion with the counts turned into \
         fractions of the whole: the chance of A or B is the chance of A plus the chance of B minus \
         the chance of both, for exactly the same reason -- the overlap would otherwise be counted \
         twice. The same idea sweeps far wider: a database counting rows matching one condition OR \
         another, a survey with people in several categories, and the sieve that counts how many \
         numbers up to n dodge every small prime. Its logical neighbour is the OR of `and_or_not` \
         (union is OR), and its probabilistic one is `chance`.",
    ));

    Lesson {
        slug: "inclusion-exclusion".into(),
        title: "Counting 'A or B' when they overlap".into(),
        hook: "20 like tea, 15 like coffee -- but not 35 like one or the other, because some like \
               both and you just counted them twice."
            .into(),
        idea: vec![
            "Inclusion-exclusion is the rule for counting how many things are in one group OR \
             another when the groups can share members. The naive move -- add the two sizes -- is \
             wrong the moment they overlap, because anyone who belongs to both has been counted once \
             in each group, so they appear twice in the sum. The correction is a single subtraction: \
             add the two sizes, then take the overlap back out once. Written down it is \
             |A \u{222a} B| = |A| + |B| \u{2212} |A \u{2229} B|, but the sentence is the thing to keep -- \
             include both groups whole, then exclude the part you double-counted. If the groups never \
             overlap, that shared part is zero and the rule collapses back to plain addition, which is \
             the special case people wrongly assume always holds."
                .into(),
            "The picture behind it is the Venn diagram, two overlapping circles that John Venn drew in \
             1880 to make exactly this visible: the lens where the circles cross is the piece the two \
             counts share. The idea does not stop at two groups. For three it becomes add the three, \
             subtract the three pairwise overlaps, then ADD the triple overlap back -- the \
             corrections alternate in and out, which is where the long name comes from, and the \
             pattern runs on for any number of sets. That alternating sieve was put on a firm footing \
             by de Moivre and Legendre as a way of counting what is left after you strike out several \
             overlapping families."
                .into(),
            "It is worth learning because overlapping groups are the normal case, not a special one, \
             and almost every attempt to count 'how many altogether' across categories goes wrong in \
             precisely this way. It is the counting that sits underneath the addition rule of \
             probability -- P(A or B) = P(A) + P(B) \u{2212} P(A and B) is this exact rule with the \
             counts written as fractions of the whole -- so understanding it once fixes a whole class \
             of probability mistakes at their root. Rearranged, it also lets you find a hidden overlap \
             from three totals you can measure, which is how surveys recover 'how many do both' \
             without asking."
                .into(),
            "So it turns up wherever things fall into categories that are not tidy and separate: a \
             database counting records that match one condition or another, a survey where people tick \
             several boxes, the count of how many numbers up to a million are divisible by 2 or 3 or 5, \
             the sieve of Eratosthenes made quantitative, and the derangement count of how many ways \
             nothing lands in its own place. Its nearest neighbour on this site is the OR of \
             `and_or_not` -- a union is an OR, and this counts it -- with `chance` on the probability \
             side, where the very same subtraction keeps the overlap from being counted twice."
                .into(),
        ],
        rounds,
        takeaway: "To count A or B, add the two sizes and subtract the overlap once: \
                   |A \u{222a} B| = |A| + |B| \u{2212} |A \u{2229} B|, because adding alone counts the \
                   shared members twice. Rearrange it to find a hidden overlap, extend it with \
                   alternating signs for more groups, and recognise it as the counting skeleton of \
                   probability's addition rule."
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::day_index;
    use crate::tests_support::well_formed;

    #[test]
    fn two_years_of_grown_lessons_are_all_well_formed() {
        let start = day_index(2026, 12, 1);
        for d in start..start + 730 {
            well_formed(&lesson(d, 0), d);
        }
    }

    /// "Practise more" re-rolls a grown-up lesson too, and a re-roll must clear
    /// the same bar as the day. A spread of days is re-rolled several times.
    #[test]
    fn every_practise_attempt_is_well_formed() {
        let start = day_index(2026, 12, 1);
        for d in (start..start + 360).step_by(3) {
            for attempt in 1..8u32 {
                well_formed(&lesson(d, attempt), d);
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
        let mut slugs: Vec<String> =
            (start..start + 4 * POOL as i64).map(|d| lesson(d, 0).slug).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), POOL, "a lesson is unreachable: {slugs:?}");
    }

    /// Rule 10, made a rule rather than a resolution.
    ///
    /// On 2026-12-17 the owner answered a `determinant` round correctly and
    /// still could not say where the idea came from, why it was worth learning,
    /// or where it is used -- "a correct lesson that leaves 'why would anyone
    /// learn this' unanswered has taught a trick, not an idea." So `determinant`
    /// was rewritten as a proper reading section carrying four things no grown-up
    /// lesson may skip -- what it is in plain language, where it came from, why it
    /// is worth learning, where it is used -- and the rest of the pool was made to
    /// copy that shape over the following sessions.
    ///
    /// That is content, and a test cannot read for sense: it cannot tell whether
    /// a paragraph truly explains where an idea came from. What it CAN do is make
    /// the specific regression that started all this impossible -- a grown-up
    /// lesson that reverts to two thin paragraphs of "what it is and how to
    /// compute it". Four parts need room: at least four paragraphs, and a reading
    /// section's worth of prose rather than a quiz's rubric. The whole pool clears
    /// this comfortably today (the thinnest is well past it); the floor exists so
    /// that a future lesson written in a hurry cannot quietly fall back below the
    /// bar the owner drew by hand.
    #[test]
    fn every_grown_lesson_is_a_reading_section_not_a_rubric() {
        let start = day_index(2026, 12, 1);
        // A window of POOL days from an arbitrary date straddles two shuffles
        // and so misses some lessons -- see `the_whole_pool_is_reachable`, which
        // sweeps a few cycles for the same reason. Do likewise and check each
        // lesson once, the first day it turns up.
        let mut checked: Vec<String> = Vec::new();
        for d in start..start + 4 * POOL as i64 {
            let l = lesson(d, 0);
            if checked.contains(&l.slug) {
                continue;
            }
            assert!(
                l.idea.len() >= 4,
                "{} has only {} idea paragraphs: rule 10 wants what it is, where it came \
                 from, why to learn it, and where it is used -- that does not fit in fewer \
                 than four",
                l.slug,
                l.idea.len()
            );
            let prose: usize = l.idea.iter().map(|p| p.chars().count()).sum();
            assert!(
                prose >= 600,
                "{}'s reading section is only {prose} characters -- the owner asked for \
                 substantial teaching, not a longer `why`. A grown-up lesson that short has \
                 almost certainly dropped the origin, the motivation or the uses",
                l.slug
            );
            checked.push(l.slug);
        }
        assert_eq!(checked.len(), POOL, "not every lesson was reached in one cycle");
    }

    #[test]
    fn complex_numbers_read_the_way_a_person_writes_them() {
        assert_eq!(cx(0.0, 1.0), "i");
        assert_eq!(cx(0.0, -1.0), "-i");
        assert_eq!(cx(3.0, 0.0), "3");
        assert_eq!(cx(0.0, 0.0), "0");
        assert_eq!(cx(3.0, -2.0), "3 - 2i");
        assert_eq!(cx(3.0, 1.0), "3 + i");
        assert_eq!(cx(-1.0, 2.0), "-1 + 2i");
    }
}
