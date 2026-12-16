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
//! ```
//!
//! ## Why these eight and not eight others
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

use crate::day::{slot, Seed};
use crate::{Arrow, Bar, Dot, Lesson, Mark, Round, Seg, Tone, Visual};

/// How many lessons the grown-up track knows.
pub const POOL: usize = 8;

/// The grown-up lesson for a day.
pub fn lesson(day: i64) -> Lesson {
    let which = slot(day, POOL, 0x9A17_0002);
    let mut s = Seed::new((day as u64).wrapping_mul(0xD1B5_4A32) ^ (which as u64) << 8);
    match which {
        0 => complex_rotation(&mut s),
        1 => the_derivative(&mut s),
        2 => dot_product(&mut s),
        3 => eigenvectors(&mut s),
        4 => natural_frequencies(&mut s),
        5 => determinant(&mut s),
        6 => doublings(&mut s),
        _ => clock_arithmetic(&mut s),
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
            "Forget that anybody called it imaginary. A complex number z = a + bi is a \
             point on the plane, and multiplying BY one does exactly two things: it \
             rotates and it stretches."
                .into(),
            "Write it as r·e^(iθ) and the rule is unmissable. Multiply two together and \
             the r's multiply while the θ's ADD. Length × length, angle + angle. That \
             is the whole of complex multiplication."
                .into(),
            "So i, which has length 1 and angle 90°, is a quarter turn and no stretch. \
             Apply it twice and you have turned 180°, which lands you on −1. That is \
             what i² = −1 means — not a paradox, a fact about turning."
                .into(),
            "This is why a 2D physics engine can be written without any trigonometry: \
             'rotate this by θ' is one multiplication by e^(iθ), and gravity on a tilted \
             slope is g · e^(i·tilt)."
                .into(),
        ],
        rounds,
        takeaway: "Lengths multiply, angles add. Everything else about complex numbers \
                   follows from that."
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
    for i in 0..5 {
        let (name, f, df, dname) = fs[s.between(0, 3) as usize];
        let a = s.between(1, 3) as f64;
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
            "Pick a point on a curve and lay a straight line against it so they touch and \
             agree. The slope of that line is the derivative. That is the definition; \
             everything else is a way of calculating it without drawing."
                .into(),
            "Slope means rise over run: go one step right and see how far you go up. On a \
             straight line that ratio is the same everywhere, which is why a line has one \
             slope and a curve has a different one at every point."
                .into(),
            "The rule that 'the derivative of xⁿ is n·xⁿ⁻¹' is not magic. It comes from \
             asking what happens to (x+h)ⁿ − xⁿ, divided by h, as h shrinks: every term \
             with an h left in it vanishes, and n·xⁿ⁻¹ is what survives."
                .into(),
            "Where the slope is zero the curve has stopped climbing or falling. Finding \
             that point is what 'optimise' means — in a least-squares fit, in training a \
             network, in a lens design."
                .into(),
        ],
        rounds,
        takeaway: "Lay a straight line on the curve and measure its steepness. That is all \
                   a derivative is."
            .into(),
    }
}

/// The dot product, as the amount of one arrow lying along another.
fn dot_product(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        let ax = s.between(-4, 4) as f64;
        let ay = s.between(-4, 4) as f64;
        let bx = s.between(-4, 4) as f64;
        let by = s.between(-4, 4) as f64;
        // Nothing interesting to say about a zero vector, and "the angle
        // between" is undefined for one.
        let (ax, ay) = if ax == 0.0 && ay == 0.0 { (3.0, 1.0) } else { (ax, ay) };
        let (bx, by) = if bx == 0.0 && by == 0.0 { (1.0, 3.0) } else { (bx, by) };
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
            "a · b = aₓbₓ + a_y b_y. Multiply matching components, add them up, get one \
             number. The arithmetic takes a second; the meaning takes a minute and is \
             worth it."
                .into(),
            "It measures how much of a lies along b. Point b straight up and a · b picks \
             out a's height. Make b a unit vector and a · b is exactly the length of a's \
             shadow cast onto b's direction."
                .into(),
            "Which is why a · b = |a||b|cos θ. The cosine is the shadow, the lengths are \
             the scale. And so the SIGN of the dot product tells you which side of a \
             dividing line something is on, with no angle computed at all."
                .into(),
            "That sign test does an enormous amount of work: lighting a surface (is the \
             light in front of it?), culling a triangle (is it facing away?), deciding \
             which side of a plane a point is on. Three different problems, one \
             multiplication and an add."
                .into(),
        ],
        rounds,
        takeaway: "Multiply matching parts and add. Positive means agree, negative means \
                   oppose, zero means perpendicular."
            .into(),
    }
}

/// Eigenvectors: the directions a matrix leaves alone.
fn eigenvectors(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        // Symmetric [[a,b],[b,a]] has eigenvectors (1,1) and (1,-1) with
        // eigenvalues a+b and a-b. Whole numbers, perpendicular, and it is a
        // real example rather than a contrived one: every covariance matrix and
        // every inertia tensor is symmetric.
        let a = s.between(2, 5);
        let b = s.between(1, 3);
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
            "A matrix is a way of moving every point on the plane. Most arrows come out \
             pointing somewhere new. A handful come out pointing EXACTLY as they went in, \
             merely longer or shorter: A v = λ v."
                .into(),
            "Those are the transformation's own natural axes. Writing anything in terms \
             of them makes the matrix trivial — it stops being a mixing-up and becomes \
             'stretch this way by λ₁, that way by λ₂'."
                .into(),
            "And λ decides the long run, because Aⁿv = λⁿv. Under 1 and it decays, over 1 \
             and it explodes, exactly 1 and it persists. That is the same |z| that decides \
             whether a complex iteration spirals in or out, and the same λ that says \
             whether a damped oscillator settles — not an analogy, literally the same \
             number."
                .into(),
            "Symmetric matrices are the good case: real eigenvalues, perpendicular \
             eigenvectors. A point cloud's covariance matrix is symmetric, and its \
             eigenvectors are the directions the data spreads along. That is the whole of \
             principal component analysis."
                .into(),
        ],
        rounds,
        takeaway: "Av = λv. The direction survives, the length scales — and λⁿ decides \
                   what is left in the end."
            .into(),
    }
}

/// Bayes, done the way it should always be taught: in counts.
fn natural_frequencies(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        // Chosen so every count is a whole number: a base of 100,000, a
        // prevalence in per-thousand, and a false-positive rate in whole
        // percent.
        let per_1000 = s.between(1, 5); // prevalence, per thousand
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
        ],
        rounds,
        takeaway: "Rare condition plus a huge healthy population means most positives are \
                   false. Count people, not percentages."
            .into(),
    }
}

/// The determinant as the factor an area is multiplied by.
fn determinant(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        let a = s.between(1, 4);
        let b = s.between(-2, 3);
        let c = s.between(-2, 3);
        let d = s.between(1, 4);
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
            "Feed the unit square — corners (0,0), (1,0), (1,1), (0,1) — through a 2×2 \
             matrix and it comes out as a parallelogram built on the matrix's two \
             columns. The determinant is that parallelogram's area."
                .into(),
            "So det A is the factor every area is multiplied by. det = 3 means everything \
             triples in area; det = 1 means the shape may be turned and sheared but never \
             changes size, which is what a rotation does."
                .into(),
            "A negative determinant means the plane was flipped over as well — the \
             orientation reversed, left hand becoming right hand. The sign is not a \
             nuisance, it is information."
                .into(),
            "And det = 0 means the parallelogram has been squashed flat. Area zero. \
             Everything in the plane has been pressed onto a line, information has been \
             destroyed, and no inverse can exist — which is the real reason you cannot \
             invert a singular matrix."
                .into(),
        ],
        rounds,
        takeaway: "det A is the area factor. Zero means flattened, negative means flipped.".into(),
    }
}

/// Logarithms, met as the number of doublings.
fn doublings(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        let rate = s.pick(&[2i64, 5, 7, 10, 14]); // percent per period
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
        ],
        rounds,
        takeaway: "70 over the rate gives the doubling time. Then count doublings — ten of \
                   them is a thousandfold."
            .into(),
    }
}

/// Modular arithmetic, met as a clock.
fn clock_arithmetic(s: &mut Seed) -> Lesson {
    let mut rounds = Vec::new();
    for i in 0..5 {
        let now = s.between(1, 12);
        let ahead = s.between(20, 300);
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
            "Which is what makes it powerful. The last digit of 7^100 does not need 7^100 \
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::day_index;
    use crate::tests_support::well_formed;

    #[test]
    fn two_years_of_grown_lessons_are_all_well_formed() {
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
