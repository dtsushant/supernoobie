//! # The ladder — what each lesson assumes you already know
//!
//! See `THE-LADDER.md` for the design and the reasoning. The short version:
//! the site used to sort its lessons into "for a kid" (three levels) and "for a
//! grown-up" (one undifferentiated pile of twenty-one, running from *a bit is
//! one yes/no answer* to *the direction that does not turn*). That is not a
//! difficulty scale, it is a guess about who the reader is. This replaces it
//! with one ladder everybody climbs.
//!
//! ## Why a graph and not a number
//!
//! The tempting way is to write a difficulty number next to each lesson. That
//! is eighty assertions, every one arguable and every one going stale, and a new
//! lesson's number is a guess.
//!
//! So nothing here says how hard a lesson is. Each lesson says only **what it
//! assumes you already know**, and the depth is derived: a lesson that needs
//! nothing sits at depth 1, and everything else sits one below the deepest
//! thing it needs. That is a fact about mathematics rather than an opinion
//! about a reader — "you cannot learn remainders before you can share things
//! out" is checkable in a way that "this is a level 3 lesson" is not.
//!
//! It also buys the thing that makes this a teaching site rather than a quiz:
//! when somebody gets a round wrong, the site can name **the exact earlier
//! lesson that round depended on** and offer it. Not "try again" — "this one
//! needs *Ten is a team* first, here it is."
//!
//! ## One table, on purpose
//!
//! The edges live here, in one list, rather than next to each lesson's own
//! code. Eighty prerequisite declarations scattered across two thousand lines
//! cannot be read as a whole, and the one review this design actually needs is
//! somebody's eye running down the ordering. One table can be read in a minute.
//!
//! ## What is checked
//!
//! - every lesson on either shelf appears here **exactly once**, so a new
//!   lesson cannot be added without saying what it assumes;
//! - nothing here names a lesson that does not exist;
//! - the graph is **acyclic**, so a depth exists at all;
//! - no lesson sits at or below something it needs.
//!
//! A graph that is wrong and still acyclic will pass all four. That is a real
//! limit and the reason `THE-LADDER.md` says this goes in batches with the
//! derived order looked at before anything a reader sees is wired to it.

use std::collections::HashMap;

/// What each lesson assumes. `&[]` means it assumes nothing at all — the floor
/// of the ladder, where counting lives.
///
/// Read top to bottom: it is roughly, though not exactly, the order somebody
/// climbs. Two entries are worth noticing, because they are the whole argument
/// for doing this: `bits` assumes **nothing** and `pigeonhole` assumes only
/// one-to-one matching, yet both are filed today under "for a grown-up", where
/// no ten-year-old will ever meet them.
pub const NEEDS: &[(&str, &[&str])] = &[
    // ---- the floor: you can do these before you can count reliably --------
    ("how-many", &[]),
    ("subitise", &[]),
    ("more-or-fewer", &[]),
    ("matching", &[]),
    ("bits", &[]),
    // ---- what counting immediately lets you do ----------------------------
    // Telling shapes apart by counting their corners -- counting applied to
    // the pointy bits of a polygon, so it assumes only that you can count.
    ("shapes", &["how-many"]),
    // Counting the marks up to the juice is the counting of `how-many` stood on
    // its end, so that is all it assumes. It is NOT built on `measuring`: this
    // way round the levels always land on a whole cup and there is no scale to
    // decode, where `measuring` reads a half-way level and counts on from a
    // numbered mark. Capacity-by-counting comes before measuring-by-subtracting.
    ("how-many-cups", &["how-many"]),
    // Several jugs read against each other, so it needs both the single-jug
    // counting of `how-many-cups` and the pairing of `matching`. Comparing is
    // the harder thing, so it sits above the counting it is built from.
    ("match-the-jugs", &["how-many-cups", "matching"]),
    ("biggest", &["more-or-fewer"]),
    ("nearer", &["how-many", "more-or-fewer"]),
    ("one-more-one-less", &["how-many"]),
    ("pieces", &["how-many"]),
    ("altogether", &["how-many"]),
    ("count-the-lot", &["how-many"]),
    // The cardinality principle: the last number you say IS how many there are.
    // It rests on being able to count at all (`how-many`) and then names the one
    // idea that counting quietly assumes -- so it needs the gesture first and
    // nothing more; everything else about number leans on this in turn.
    ("the-last-number", &["how-many"]),
    // Order-irrelevance: the same pile counted from either end, or in any
    // order, gives the same total -- the last of the five counting principles.
    // It assumes only that you can count at all, which is `how-many`.
    ("start-anywhere", &["how-many"]),
    // A number means the same AMOUNT whatever is counted -- the abstraction
    // principle. It assumes only that you can count at all, which is `how-many`;
    // the corners and cups its rounds also count are instances it shows, not
    // things it needs you to have mastered first.
    ("the-same-number", &["how-many"]),
    // Conservation of number: moving or turning a pile does not change how many
    // are in it. It assumes only that you can count, which is `how-many` -- the
    // whole point is to count the same amount twice, so counting is the one
    // thing it rests on and nothing more.
    ("still-the-same", &["how-many"]),
    // A place in a line -- first, second, third -- is counting applied to
    // order rather than to size, so it assumes only that you can count.
    ("which-place", &["how-many"]),
    ("take-away", &["how-many"]),
    ("fill-the-frame", &["subitise", "how-many"]),
    ("partners", &["matching"]),
    ("pigeonhole", &["matching"]),
    ("hops", &["how-many"]),
    ("count-in-twos", &["how-many"]),
    ("count-on-in-twos", &["count-in-twos", "number-track"]),
    ("count-back-in-twos", &["count-on-in-twos", "count-back"]),
    ("count-in-threes", &["how-many"]),
    ("number-track", &["one-more-one-less"]),
    ("count-back", &["one-more-one-less"]),
    ("ordinals", &["how-many", "number-track"]),
    // Finding a number's place on a line labelled only at its landmarks -- it
    // needs plain counting (`how-many`) and the fixed order of the line that
    // `number-track` teaches, and it turns that order into a sense of distance.
    ("on-the-line", &["how-many", "number-track"]),
    // ---- counting in steps, and the shape of ten --------------------------
    ("count-in-fives", &["count-in-twos"]),
    ("count-in-fours", &["count-in-twos"]),
    ("count-in-tens", &["count-in-twos"]),
    ("how-many-pairs", &["partners", "count-in-twos"]),
    ("odd-even", &["partners"]),
    ("doubles", &["altogether"]),
    ("compare", &["biggest", "how-many"]),
    ("difference", &["take-away", "more-or-fewer"]),
    ("counting-on", &["hops", "altogether"]),
    ("hopping-back", &["count-back", "take-away"]),
    ("add-in-any-order", &["altogether"]),
    ("fact-families", &["altogether", "take-away"]),
    ("bonds-to-ten", &["altogether", "fill-the-frame"]),
    ("teen-numbers", &["count-in-tens", "altogether"]),
    ("halving", &["doubles"]),
    ("double-and-halve", &["doubles", "halving"]),
    ("near-doubles", &["doubles", "counting-on"]),
    ("patterns", &["count-in-twos"]),
    ("doubling-grows", &["doubles"]),
    // ---- arithmetic that has structure in it ------------------------------
    ("make-ten", &["bonds-to-ten", "counting-on"]),
    ("add-three", &["bonds-to-ten", "add-in-any-order"]),
    ("bonds-to-twenty", &["bonds-to-ten", "teen-numbers"]),
    ("bonds-to-100", &["make-ten", "count-in-tens"]),
    ("adding-nine", &["make-ten"]),
    ("take-through-ten", &["make-ten", "count-back"]),
    ("arrays", &["count-in-twos", "altogether"]),
    ("sharing", &["matching", "halving"]),
    ("grouping", &["sharing", "count-in-twos"]),
    ("double-to-multiply", &["doubles", "arrays"]),
    ("multiply-by-ten", &["count-in-tens", "arrays"]),
    ("money", &["count-in-fives", "count-in-tens"]),
    ("balance", &["altogether", "fact-families"]),
    ("middle", &["difference", "halving"]),
    ("tens-and-ones", &["teen-numbers", "count-in-tens"]),
    ("doublings", &["doubling-grows"]),
    // ---- place value, and the first fractions ------------------------------
    ("carrying", &["tens-and-ones", "bonds-to-ten"]),
    ("borrowing", &["tens-and-ones", "take-away"]),
    ("hundreds", &["tens-and-ones"]),
    ("add-and-take-ten", &["tens-and-ones"]),
    ("last-digit", &["tens-and-ones", "count-in-fives"]),
    ("nearest-ten", &["tens-and-ones", "middle"]),
    ("below-zero", &["count-back", "hops"]),
    ("fractions", &["sharing"]),
    ("equal-fractions", &["fractions", "double-to-multiply"]),
    ("compare-fractions", &["fractions", "halving"]),
    ("half-benchmark", &["compare-fractions"]),
    ("fraction-of", &["fractions", "grouping"]),
    ("remainders", &["grouping", "sharing"]),
    ("measuring", &["hops", "difference"]),
    ("reading-a-chart", &["compare", "how-many"]),
    ("area", &["arrays", "multiply-by-ten"]),
    ("perimeter", &["measuring", "altogether"]),
    ("square-numbers", &["arrays", "double-to-multiply"]),
    // ---- ideas that need primary arithmetic finished ------------------------
    ("triangular-numbers", &["add-in-any-order", "square-numbers", "a-letter-for-a-number"]),
    // The first theorem of graph theory: degree sum = twice the edges, so the
    // odd-degree count is even. Leans on parity (`odd-even`) and counts the
    // complete-graph handshakes `triangular-numbers` also reaches.
    ("handshake-lemma", &["odd-even", "triangular-numbers"]),
    ("fibonacci", &["altogether", "patterns", "a-letter-for-a-number"]),
    ("primes-endless", &["grouping", "remainders", "factors"]),
    ("clock-arithmetic", &["remainders"]),
    ("pythagoras", &["square-numbers", "area", "coordinates"]),
    ("expected-value", &["fractions", "doubles", "chance"]),
    ("natural-frequencies", &["expected-value", "percentage"]),
    ("permutations", &["arrays"]),
    ("combinations", &["arrays", "grouping"]),
    ("inclusion-exclusion", &["altogether", "take-away"]),
    ("bell-curve", &["expected-value", "reading-a-chart", "average"]),
    ("big-o", &["doublings", "square-numbers", "powers"]),
    // Adding arrows tip to tail: needs to read a point (coordinates) and to
    // allow components that go the other way (negatives). It is the floor the
    // dot product and complex rotation stand on.
    ("adding-vectors", &["coordinates", "negatives"]),
    ("dot-product", &["area", "coordinates"]),
    ("determinant", &["area", "dot-product"]),
    ("complex-rotation", &["pythagoras", "negatives"]),
    ("matrix-composition", &["dot-product", "determinant"]),
    ("eigenvectors", &["matrix-composition", "determinant"]),
    ("derivative", &["slope", "rate"]),
    // The integral is the derivative run backwards, and is taught as its
    // reverse (the fundamental theorem), so it assumes the derivative.
    ("integral", &["derivative"]),
    ("chain-rule", &["derivative"]),
    ("gradient-descent", &["derivative"]),
    ("why-e", &["doublings", "derivative"]),
    ("taylor-series", &["derivative", "powers"]),
    ("sine-and-cosine", &["coordinates", "pythagoras"]),
    ("fourier", &["sine-and-cosine"]),
    // ---- THE MISSING MIDDLE ------------------------------------------------
    //
    // These are nodes with no lesson behind them yet, and they are the whole
    // point of deriving the ladder rather than asserting it. The first
    // derivation put `derivative` at depth 6, sitting beside `carrying` and
    // `hundreds` -- which is absurd, and was not a fault in the graph. It was
    // the graph reporting, correctly, that the things a derivative actually
    // assumes DO NOT EXIST on this site. Between "area is counting squares" and
    // "a derivative is a slope you can see" there is everything a twelve-year-old
    // does, and we have none of it.
    //
    // So the honest prerequisites are named anyway, and listed in `TO_BUILD`.
    // The ladder is now complete as a design with holes in it, which is a far
    // more useful thing than a ladder that looks complete because its top half
    // was quietly allowed to rest on primary arithmetic.
    ("negatives", &["below-zero", "difference"]),
    ("factors", &["grouping", "arrays"]),
    ("powers", &["square-numbers", "doublings"]),
    ("logarithm", &["powers", "multiply-by-ten"]),
    ("ratio", &["sharing", "equal-fractions"]),
    // A geometric series is a ratio applied over and over (`powers`), its total
    // read off the common `ratio`. The B-side companion to `fourier`.
    ("geometric-decay", &["powers", "ratio"]),
    // A damped oscillation is the pure wave (`sine-and-cosine`) multiplied by a
    // shrinking envelope (`geometric-decay`) -- it needs both. The B-side
    // companion to `fourier`, and the first lesson to point at the Laplace path.
    ("damped-oscillation", &["sine-and-cosine", "geometric-decay"]),
    ("percentage", &["fraction-of", "multiply-by-ten"]),
    ("average", &["sharing", "middle"]),
    // Mean against median: it assumes the mean (the kid `average` lesson's
    // "add and halve") and sets the median beside it.
    ("mean-and-median", &["average"]),
    // Spread: the scatter around the average, so it assumes the average.
    ("spread", &["average"]),
    ("chance", &["fractions", "compare-fractions"]),
    ("coordinates", &["number-track", "measuring"]),
    ("a-letter-for-a-number", &["balance", "fact-families"]),
    ("the-straight-line", &["coordinates", "a-letter-for-a-number"]),
    ("rate", &["ratio", "percentage"]),
    ("slope", &["the-straight-line", "rate"]),
    // ---- THE NUMBER SYSTEM, which the owner asked to lean on hard ----------
    //
    // Asked for on 2026-12-21: "focus heavy on the number system". It deserves
    // the weight -- it is the one subject here that is genuinely a SYSTEM
    // rather than a bag of techniques, and the site had it in fragments: tens
    // and ones, hundreds, carrying, the last digit. What was missing is the
    // spine that makes those fragments one idea -- that a number system is a
    // set of agreements (how many symbols, what a column is worth), and that
    // changing the agreements gives you binary without changing any of the
    // arithmetic.
    //
    // Two things in here are worth the whole exercise. `prime-factors` is the
    // fundamental theorem of arithmetic, which is the keystone the rest of the
    // number system rests on and was entirely absent. And `not-a-fraction` is
    // the proof that root two cannot be written as a fraction -- a genuine
    // jewel, reachable from odd and even, which is to say reachable by a child.
    ("zero", &["how-many", "take-away"]),
    ("digits-and-numbers", &["zero", "how-many"]),
    ("place-value", &["tens-and-ones", "digits-and-numbers"]),
    ("multiples", &["count-in-twos", "arrays"]),
    ("prime-factors", &["factors", "multiples"]),
    ("tenths", &["place-value", "fractions"]),
    ("decimals-and-fractions", &["tenths", "equal-fractions"]),
    ("between-any-two", &["decimals-and-fractions", "compare-fractions"]),
    ("square-root", &["square-numbers", "area"]),
    ("not-a-fraction", &["square-root", "prime-factors", "odd-even"]),
    ("big-numbers", &["place-value", "powers"]),
    // ---- bits, gates, and the thing that adds -------------------------------
    //
    // Also asked for on 2026-12-21: "add the gate designing interaction as well
    // where they can drag and drop and xor gate and produce the desired
    // output". That is a CONSTRUCTION, not a tap, and it is the first of those
    // on the site -- see "A round you build" in THE-LADDER.md.
    //
    // The chain lands where the graph says it should, which is low: logic gates
    // need no arithmetic whatsoever, only the idea of yes and no. `bits` is
    // already at depth 1, so a nine-year-old can reach the whole of this. The
    // payoff at the end is deliberate -- having wired XOR by hand, you add one
    // AND gate and you have built the thing that adds.
    ("and-or-not", &["bits"]),
    ("xor", &["and-or-not"]),
    ("build-xor", &["xor"]),
    ("counting-in-base-two", &["place-value", "bits"]),
    ("half-adder", &["build-xor", "counting-in-base-two"]),
    // Symmetry assumes you can see a shape with edges (perimeter draws the
    // outline the fold runs across) and the idea of a half (halving), which is
    // what a fold makes. Added 2026-12-28, the lesson the Shape renderer's fold
    // lines were built for.
    ("symmetry", &["perimeter", "halving"]),
];

/// Nodes in the ladder that have no lesson behind them yet — **the missing
/// middle**, derived rather than guessed.
///
/// Each line is a lesson that has to be built, and the reason it has to be
/// built is that something above it already exists and is currently resting on
/// nothing. Build these and the top of the ladder stops floating.
///
/// The order to build them in is their own derived depth, which
/// `the_derived_order` prints alongside everything else.
pub const TO_BUILD: &[(&str, &str)] = &[];

/// How deep each lesson sits: 1 for something that assumes nothing, otherwise
/// one more than the deepest thing it assumes.
///
/// `None` if the graph has a cycle, because then no such number exists. The
/// caller is a test; nothing a reader sees depends on this yet.
pub fn depths() -> Option<HashMap<&'static str, u32>> {
    let edges: HashMap<&str, &[&str]> = NEEDS.iter().copied().collect();
    let mut depth: HashMap<&str, u32> = HashMap::new();

    // Longest path from the floor, by repeated relaxation. Eighty nodes and a
    // handful of edges each: the clever algorithm would be a topological sort
    // and it would not be measurably faster, while this one cannot get the
    // order wrong.
    for _ in 0..=NEEDS.len() {
        let mut moved = false;
        for (slug, needs) in NEEDS {
            let d = needs
                .iter()
                .map(|n| depth.get(n).copied().unwrap_or(0))
                .max()
                .unwrap_or(0)
                + 1;
            // An unresolved prerequisite reads as 0, so a lesson is only
            // settled once everything under it is.
            let ready = needs.iter().all(|n| depth.contains_key(n));
            if ready && depth.get(slug).copied() != Some(d) {
                depth.insert(slug, d);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }

    // Anything still unplaced is in, or below, a cycle.
    if depth.len() != edges.len() {
        return None;
    }
    Some(depth)
}

// ---------------------------------------------------------------------------
// Step B: depths grouped into rungs
// ---------------------------------------------------------------------------
//
// A derived depth is the honest number but it is not a presentable one. The
// twelve depths over a hundred and twenty-four lessons come out lumpy -- five
// at the floor, eighteen at depth three, one at depth eleven -- so a reader
// told "you are on depth 3" is being told about a bucket with eighteen things
// in it, and a reader on depth 11 is alone on their rung.
//
// So depth is DERIVED and checkable; the rung is PRESENTED and balanced. The
// grouping is a function of the depths rather than a second hand-written list,
// which is the same decision as the graph itself: add a lesson and the rungs
// re-balance, with nobody re-sorting anything.
//
// Two rules, and they fight each other on purpose:
//
//   * prefer to cut where the depth changes, because a depth boundary is a
//     real boundary -- everything above it genuinely rests on something below;
//   * but never let a rung grow past `MOST`, because a rung is a thing a
//     reader is supposed to be able to see the end of.
//
// When a depth is too fat to be a rung on its own -- depth 3 holds eighteen --
// the cut lands INSIDE it. That is safe, and not merely tolerable: there are no
// edges within a depth, by construction. If two lessons sat at the same depth
// and one needed the other, the one that needed it would be a depth lower. So
// any ordering within a depth keeps the invariant that matters, which
// `no_rung_rests_on_a_rung_above_it` checks directly rather than trusting this
// paragraph.
//
// Within a depth the order is by HOW MUCH RESTS ON IT -- the count of later
// lessons that name it, highest first, slug to break a tie. So when a fat depth
// is split, the load-bearing half is met first, and `place-value` is not
// stranded behind `money` by an accident of the alphabet.

/// The fewest lessons a rung may hold. Thinner than this and the rung is not a
/// stage of a climb, it is a step on a staircase with a missing tread.
pub const FEWEST: usize = 4;

/// The most a rung may hold. A reader should be able to see a rung whole.
pub const MOST: usize = 10;

/// Enough to be worth calling a rung, when a depth boundary offers a cut.
const ENOUGH: usize = 6;

/// One rung of the ladder: a contiguous band of derived depths, balanced.
#[derive(Debug, Clone)]
pub struct Rung {
    /// 1-based, bottom first.
    pub n: u32,
    /// The derived depths this rung covers, lowest and highest.
    pub depths: (u32, u32),
    /// The lesson the rung is built around: the one inside it that the most
    /// later lessons rest on. Derived, so it cannot go stale, and honest --
    /// it says what the rung is ABOUT rather than what somebody once decided
    /// to call it.
    pub landmark: &'static str,
    /// Its lessons, in the order described above.
    pub slugs: Vec<&'static str>,
}

/// How many later lessons name each lesson as a prerequisite.
pub fn dependents() -> HashMap<&'static str, usize> {
    let mut n: HashMap<&str, usize> = NEEDS.iter().map(|(s, _)| (*s, 0)).collect();
    for (_, needs) in NEEDS {
        for d in *needs {
            *n.entry(d).or_insert(0) += 1;
        }
    }
    n
}

/// The ladder as rungs. `None` only when the graph has a cycle, which
/// `depths` would have reported first.
pub fn rungs() -> Option<Vec<Rung>> {
    let depth = depths()?;
    let leaned_on = dependents();

    let mut order: Vec<&'static str> = NEEDS.iter().map(|(s, _)| *s).collect();
    order.sort_by_key(|s| {
        (
            depth[s],
            std::cmp::Reverse(leaned_on.get(s).copied().unwrap_or(0)),
            *s,
        )
    });

    let mut out: Vec<Vec<&'static str>> = Vec::new();
    let mut cur: Vec<&'static str> = Vec::new();
    for (i, slug) in order.iter().enumerate() {
        cur.push(slug);
        let last = i + 1 == order.len();
        let boundary = last || depth[order[i + 1]] != depth[slug];
        if cur.len() >= MOST || (boundary && cur.len() >= ENOUGH) {
            out.push(std::mem::take(&mut cur));
        }
    }
    // Whatever is left over joins the rung below it rather than standing as a
    // stub. Only the top of the ladder can be short, and only because the
    // ladder has a top.
    if !cur.is_empty() {
        match out.last_mut() {
            Some(prev) if prev.len() + cur.len() <= MOST => prev.append(&mut cur),
            _ => out.push(std::mem::take(&mut cur)),
        }
    }

    Some(
        out.into_iter()
            .enumerate()
            .map(|(i, slugs)| {
                let lo = slugs.iter().map(|s| depth[s]).min().unwrap_or(1);
                let hi = slugs.iter().map(|s| depth[s]).max().unwrap_or(1);
                // The first slug is already the most leaned-on of the lowest
                // depth in the rung, which is exactly the landmark wanted.
                let landmark = slugs[0];
                Rung {
                    n: i as u32 + 1,
                    depths: (lo, hi),
                    landmark,
                    slugs,
                }
            })
            .collect(),
    )
}

/// Which rung a lesson is on, 1-based. `None` if it is not on the ladder.
pub fn rung_of(slug: &str) -> Option<u32> {
    rungs()?
        .into_iter()
        .find(|r| r.slugs.iter().any(|s| *s == slug))
        .map(|r| r.n)
}

// ---------------------------------------------------------------------------
// Serving a rung
// ---------------------------------------------------------------------------
//
// With the rungs derived, a rung can do everything a level did, for everybody,
// with one function instead of two. `(day, rung) -> lesson` is as pure as
// `(day, level) -> lesson` was: the archive, `?day=`, `?topic=` and
// practise-more all keep working untouched, because none of them ever depended
// on which POOL a lesson came from.
//
// The pools are what disappear here. A rung draws from every lesson at that
// height regardless of which shelf it was written on, which is the entire
// point: `bits` and `pigeonhole` were locked behind a door marked "grown-up"
// while sitting at depths 1 and 2, and a nine-year-old could not reach them.
// Now the only thing that decides what a reader is offered is what they can
// already do.

/// How many rungs the ladder has today.
pub fn height() -> u32 {
    rungs().map(|r| r.len() as u32).unwrap_or(0)
}

/// The lesson a rung serves on a day, on an attempt.
///
/// `None` only for a rung that does not exist, which a hand-edited URL can ask
/// for; callers clamp rather than show an empty page.
///
/// The salt carries the rung, so two readers a few rungs apart are not walking
/// the same position through different lists and meeting the same shape of
/// thing on the same morning.
pub fn lesson(day: i64, rung: u32, attempt: u32) -> Option<crate::Lesson> {
    let r = rungs()?.into_iter().find(|r| r.n == rung)?;
    let which = crate::day::slot(day, r.slugs.len(), 0x11AD_DE00 ^ ((rung as u64) << 32));
    build_by_slug(r.slugs[which], day, attempt)
}

/// A lesson by slug, from whichever shelf wrote it. The shelves are an
/// implementation detail from here on.
pub fn build_by_slug(slug: &str, day: i64, attempt: u32) -> Option<crate::Lesson> {
    crate::kid::by_slug(slug, day, attempt)
        .or_else(|| crate::grown::by_slug(slug, day, attempt))
}

/// Everything on a rung, as pictures to tap, in the rung's own order — the most
/// leaned-on first. This is "explore by topic" narrowed to what a reader can
/// actually do, which is what the level filter used to do and did badly: it
/// narrowed by who the site guessed you were.
pub fn menu(day: i64, rung: u32) -> Vec<crate::Topic> {
    let Some(r) = rungs().and_then(|rs| rs.into_iter().find(|r| r.n == rung)) else {
        return Vec::new();
    };
    let mut all = crate::kid::shelf(day);
    all.extend(crate::grown::menu(day));
    r.slugs
        .iter()
        .filter_map(|s| all.iter().find(|t| t.slug == *s).cloned())
        .collect()
}

// ---------------------------------------------------------------------------
// The two shelves stop being difficulty and become REGISTER
// ---------------------------------------------------------------------------
//
// Measured on 2026-12-27, once the rungs existed (`the_register_of_each_rung`
// prints it): the reading register already follows the rung almost exactly.
// Rungs 1 to 10 are nine-tenths lessons told for somebody who cannot read;
// rungs 11 to 14 are told for a reader; rungs 13 and 14 have nothing for a
// non-reader at all, and correctly so -- there is no picture-only telling of
// eigenvectors, and pretending otherwise would be a lie told to a four-year-old.
//
// So the kid/grown split is not deleted. It is RE-READ. It was being used as a
// difficulty scale, which it never was; what it actually records is **who the
// prose is written for**. That is a real and permanent property of a lesson,
// it needs no new table, and the ladder now carries the difficulty that the
// split was pretending to carry.
//
// The two registers are not symmetric, and the asymmetry is the whole rule:
//
//   **An adult can read a child's lesson. A child cannot read an adult's.**
//
// So an adult who places low, or who asks to start from the beginning, is
// served the child's telling of `arrays` without ceremony -- simpler prose,
// identical mathematics. A child is NEVER served a reader's telling, because
// they would be handed a wall of words and told it was their lesson. That is
// why `bits` sitting at rung 1 is still not something the child's door may
// serve: the ladder is right that a nine-year-old could do it, and the prose is
// still written for their father.
//
// Which caps the child's door at a derived rung -- `top_for_a_non_reader` --
// rather than at a number somebody chose. Today it is 12. Write a child's
// telling of anything on rung 13 and the cap moves on its own.

/// Is this lesson told for somebody who cannot read?
///
/// Which shelf wrote it is the answer, and now the only thing that shelf means.
pub fn readingless(slug: &str, day: i64) -> bool {
    crate::kid::by_slug(slug, day, 0).is_some()
}

/// The highest rung that can still serve a non-reader, counting from the
/// bottom without a gap. The child's door climbs no further.
///
/// Contiguous on purpose: a reachable rung with nothing on it for a child is a
/// dead end dressed as progress, so the cap is the last rung before the first
/// hole rather than the highest rung that happens to have something.
pub fn top_for_a_non_reader(day: i64) -> u32 {
    let Some(rungs) = rungs() else { return 0 };
    let mut top = 0;
    for r in &rungs {
        if r.slugs.iter().any(|s| readingless(s, day)) {
            top = r.n;
        } else {
            break;
        }
    }
    top
}

/// The lesson a rung serves, told for the reader who asked.
///
/// `non_reader` true serves only a child's telling and `None` if the rung has
/// none -- the caller must clamp to `top_for_a_non_reader`, never fall back,
/// because the fallback would be a page of words handed to somebody who cannot
/// read. False prefers a reader's telling and falls back to the child's, which
/// is always safe: the mathematics is the same and the prose is merely plainer.
pub fn lesson_told(day: i64, rung: u32, attempt: u32, non_reader: bool) -> Option<crate::Lesson> {
    let r = rungs()?.into_iter().find(|r| r.n == rung)?;
    let (pictures, reading): (Vec<&str>, Vec<&str>) =
        r.slugs.iter().partition(|s| readingless(s, day));

    let from: &[&str] = if non_reader {
        &pictures
    } else if reading.is_empty() {
        &pictures
    } else {
        &reading
    };
    if from.is_empty() {
        return None;
    }
    // Salted by register as well as rung, so the two doors of one household do
    // not walk their lists in step and meet the same shape of thing together.
    let salt = 0x11AD_DE00 ^ ((rung as u64) << 32) ^ if non_reader { 0 } else { 0x5EED };
    build_by_slug(from[crate::day::slot(day, from.len(), salt)], day, attempt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{grown, kid};

    fn every_slug(day: i64) -> Vec<String> {
        let mut all: Vec<String> = kid::shelf(day).into_iter().map(|t| t.slug).collect();
        all.extend(grown::menu(day).into_iter().map(|t| t.slug));
        all
    }

    /// Every lesson says what it assumes, exactly once, and assumes only things
    /// that exist.
    ///
    /// This is the test that keeps the table honest as lessons are added: a new
    /// lesson with no entry fails here, which is the only reliable way to stop
    /// the graph quietly rotting into a list of whatever was remembered.
    #[test]
    fn the_table_covers_every_lesson_and_invents_none() {
        let day = crate::day_index(2026, 12, 21);
        let all = every_slug(day);
        let named: Vec<&str> = NEEDS.iter().map(|(s, _)| *s).collect();

        for s in &all {
            assert_eq!(
                named.iter().filter(|n| *n == s).count(),
                1,
                "{s} is a lesson but has no entry in NEEDS (or has more than one) \
                 -- say what it assumes before shipping it"
            );
        }
        let wanted: Vec<&str> = TO_BUILD.iter().map(|(s, _)| *s).collect();
        let exists = |s: &str| all.iter().any(|a| a == s) || wanted.contains(&s);

        for (s, needs) in NEEDS {
            assert!(
                exists(s),
                "NEEDS names {s}, which is neither a lesson nor listed in TO_BUILD"
            );
            for n in *needs {
                // A prerequisite MAY name a lesson that does not exist yet, but
                // only if it is declared in TO_BUILD. That is the difference
                // between an honest hole in the ladder and a typo.
                assert!(
                    exists(n),
                    "{s} says it needs {n}, which is neither a lesson nor in TO_BUILD --                      if it is a real gap add it there, if it is a typo fix it"
                );
            }
        }
        for (s, why) in TO_BUILD {
            assert!(named.contains(s), "TO_BUILD lists {s} but NEEDS does not place it");
            assert!(!why.is_empty(), "TO_BUILD gives no reason for {s}");
            assert!(
                !all.iter().any(|a| a == s),
                "{s} is listed as still to build, but the lesson exists -- take it off TO_BUILD"
            );
        }
    }

    /// The graph is acyclic, so a depth exists, and nothing sits at or below
    /// something it needs.
    #[test]
    fn the_ladder_actually_goes_up() {
        let d = depths().expect(
            "the prerequisite graph has a cycle, so no lesson ordering exists -- \
             two lessons each claim to need the other",
        );
        for (slug, needs) in NEEDS {
            for n in *needs {
                assert!(
                    d[n] < d[slug],
                    "{slug} (depth {}) needs {n} (depth {}), which is not below it",
                    d[slug],
                    d[n]
                );
            }
        }
        // And the floor is not empty: something has to be learnable first.
        assert!(d.values().any(|&v| v == 1), "nothing sits at the bottom of the ladder");
    }

    /// Print the derived order. Not an assertion -- the one review this design
    /// needs is somebody reading the ordering, and this is how they read it.
    ///
    ///     cargo test -p lessons the_derived_order -- --nocapture
    #[test]
    fn the_derived_order() {
        let d = depths().expect("acyclic");
        let mut by: Vec<(u32, &str)> = d.iter().map(|(s, v)| (*v, *s)).collect();
        by.sort();
        let wanted: Vec<&str> = TO_BUILD.iter().map(|(s, _)| *s).collect();
        let mut at = 0;
        for (depth, slug) in by {
            if depth != at {
                println!("\n-- depth {depth} --");
                at = depth;
            }
            // A hole is marked, so reading the order shows where the ladder
            // has a rung drawn and nothing yet to stand on.
            let mark = if wanted.contains(&slug) { "   <-- TO BUILD" } else { "" };
            println!("   {slug}{mark}");
        }
    }
    /// The rungs are balanced, cover everything, and cover it once.
    ///
    /// The balance bound is the whole point of having a rung at all: a derived
    /// depth can hold eighteen lessons or one, and neither is a stage of a
    /// climb. If this fails after lessons were added, the fix is to adjust
    /// `ENOUGH` or the bounds -- never to hand-place a lesson on a rung.
    #[test]
    fn the_rungs_are_balanced() {
        let rungs = rungs().expect("the graph has a cycle");
        let all: Vec<&str> = NEEDS.iter().map(|(s, _)| *s).collect();

        let mut seen: Vec<&str> = Vec::new();
        for r in &rungs {
            assert!(
                r.slugs.len() >= FEWEST,
                "rung {} holds only {} lesson(s) -- too thin to be a stage",
                r.n,
                r.slugs.len()
            );
            assert!(
                r.slugs.len() <= MOST,
                "rung {} holds {} lessons -- too many to see whole",
                r.n,
                r.slugs.len()
            );
            seen.extend(&r.slugs);
        }

        assert_eq!(
            seen.len(),
            all.len(),
            "the rungs hold {} lessons but the ladder has {}",
            seen.len(),
            all.len()
        );
        for s in &all {
            assert_eq!(
                seen.iter().filter(|x| *x == s).count(),
                1,
                "{s} is on no rung, or on more than one"
            );
        }

        // Rungs go up: a rung never starts below where the one under it ended.
        for pair in rungs.windows(2) {
            assert!(
                pair[1].depths.0 >= pair[0].depths.1,
                "rung {} (depths {:?}) starts below rung {} (depths {:?})",
                pair[1].n,
                pair[1].depths,
                pair[0].n,
                pair[0].depths
            );
        }
    }

    /// Nothing rests on anything above it, anywhere in the presented order.
    ///
    /// This is the invariant the whole ladder exists to provide, and the one
    /// that makes "what do I need first?" possible: if a lesson's prerequisite
    /// sat higher up, a reader climbing in order would meet the harder thing
    /// first and the site's offer of help would point UPWARDS, which is worse
    /// than no offer at all.
    ///
    /// It is checked on the POSITION, not on the rung number, because a rung
    /// is allowed to span two depths when the lower one is too thin to stand
    /// alone -- rung 1 covers depths 1 and 2 for exactly that reason, so
    /// `how-many` and `one-more-one-less` share a rung and the prerequisite is
    /// simply met earlier WITHIN it. Checking rung numbers alone first failed
    /// on that pair, which is the test doing its job: the claim being made is
    /// about the order a reader meets things in, so that is what is asserted.
    /// The rung numbers are still checked to be non-decreasing, which is the
    /// weaker half of the same statement and catches a bad partition.
    #[test]
    fn nothing_rests_on_anything_above_it() {
        let rungs = rungs().expect("the graph has a cycle");
        let mut at: HashMap<&str, (u32, usize)> = HashMap::new();
        let mut i = 0usize;
        for r in &rungs {
            for s in &r.slugs {
                at.insert(s, (r.n, i));
                i += 1;
            }
        }
        for (slug, needs) in NEEDS {
            let (mine, pos) = at[slug];
            for n in *needs {
                let (theirs, before) = at[n];
                assert!(
                    before < pos,
                    "{slug} comes before {n} in the climb, but needs it"
                );
                assert!(
                    theirs <= mine,
                    "{slug} is on rung {mine} but needs {n}, which is on rung {theirs}"
                );
            }
        }
    }

    /// Print the ladder as rungs, which is how a human reviews the grouping.
    ///
    ///     cargo test -p lessons the_ladder_as_rungs -- --nocapture
    #[test]
    fn the_ladder_as_rungs() {
        let rungs = rungs().expect("the graph has a cycle");
        let leaned_on = dependents();
        println!();
        for r in &rungs {
            let span = if r.depths.0 == r.depths.1 {
                format!("depth {}", r.depths.0)
            } else {
                format!("depths {}-{}", r.depths.0, r.depths.1)
            };
            println!(
                "-- rung {:>2}  ({}, {} lessons)  around: {}",
                r.n,
                span,
                r.slugs.len(),
                r.landmark
            );
            for s in &r.slugs {
                println!("     {:<26} {} rest on it", s, leaned_on.get(s).copied().unwrap_or(0));
            }
            println!();
        }
        println!("{} rungs, {} lessons", rungs.len(), NEEDS.len());
    }

    /// Every rung can serve a lesson, every day, and serves one of its own.
    ///
    /// This is the test that has to pass before the ladder may be wired to
    /// anything a reader sees. A rung that cannot serve is a reader staring at
    /// an empty page, and a rung that serves somebody else's lesson is the
    /// ladder lying about what it is.
    #[test]
    fn every_rung_serves_its_own_lessons_every_day() {
        let rungs = rungs().expect("the graph has a cycle");
        for r in &rungs {
            for d in 0..40 {
                let day = crate::day_index(2026, 12, 1) + d;
                let l = lesson(day, r.n, 0)
                    .unwrap_or_else(|| panic!("rung {} served nothing on day {day}", r.n));
                assert!(
                    r.slugs.contains(&l.slug.as_str()),
                    "rung {} served {}, which is not on it",
                    r.n,
                    l.slug
                );
                crate::tests_support::well_formed(&l, day);
            }
        }
    }

    /// A rung works through all of its lessons before repeating one.
    ///
    /// Checked on an ALIGNED cycle, not on an arbitrary window: a window of `n`
    /// days starting wherever straddles two cycles, each cycle has its own
    /// shuffle, and the join legitimately repeats. The first draft of this test
    /// ignored that and failed on rung 1 -- the same trap `kid.rs` already had
    /// a note about, which is a good argument for the note being there. The
    /// guarantee is per cycle; what is also checked is the weaker and more
    /// useful thing, that over a few cycles every lesson on the rung is
    /// actually reachable.
    #[test]
    fn a_rung_does_not_repeat_until_it_has_to() {
        let rungs = rungs().expect("the graph has a cycle");
        let anchor = crate::day_index(2026, 12, 1);
        for r in &rungs {
            let n = r.slugs.len() as i64;
            let base = anchor.div_euclid(n) * n;
            let mut seen: Vec<String> =
                (base..base + n).map(|d| lesson(d, r.n, 0).unwrap().slug).collect();
            let order = seen.clone();
            seen.sort();
            seen.dedup();
            assert_eq!(
                seen.len() as i64,
                n,
                "rung {} repeats inside one cycle of {n}: {order:?}",
                r.n
            );

            let mut reachable: Vec<String> = (anchor..anchor + 4 * n)
                .map(|d| lesson(d, r.n, 0).unwrap().slug)
                .collect();
            reachable.sort();
            reachable.dedup();
            assert_eq!(
                reachable.len() as i64,
                n,
                "rung {}: a lesson on it is unreachable",
                r.n
            );
        }
    }

    /// The rung's menu is the rung, in the rung's order, with every tile a real
    /// lesson that the same slug then serves.
    #[test]
    fn the_rung_menu_is_the_rung() {
        let day = crate::day_index(2026, 12, 27);
        for r in &rungs().expect("the graph has a cycle") {
            let menu = menu(day, r.n);
            let got: Vec<&str> = menu.iter().map(|t| t.slug.as_str()).collect();
            assert_eq!(got, r.slugs, "rung {}'s menu is not its lessons", r.n);
            for t in &menu {
                assert!(!t.title.is_empty(), "{} has no title", t.slug);
                let l = build_by_slug(&t.slug, day, 0)
                    .unwrap_or_else(|| panic!("{} is on a menu but serves nothing", t.slug));
                assert_eq!(l.title, t.title, "{} is titled differently inside", t.slug);
            }
        }
        // A rung nobody has is empty rather than wrong.
        assert!(menu(day, 0).is_empty());
        assert!(menu(day, height() + 1).is_empty());
        assert!(lesson(day, height() + 1, 0).is_none());
    }

    /// Which rungs can serve a non-reader, and which cannot.
    ///
    ///     cargo test -p lessons the_register_of_each_rung -- --nocapture
    #[test]
    fn the_register_of_each_rung() {
        let day = crate::day_index(2026, 12, 27);
        let kid: Vec<String> = kid::shelf(day).into_iter().map(|t| t.slug).collect();
        println!();
        for r in &rungs().expect("cycle") {
            let (pic, read): (Vec<&&str>, Vec<&&str>) =
                r.slugs.iter().partition(|s| kid.iter().any(|k| k == **s));
            println!(
                "rung {:>2}: {:>2} for a non-reader, {:>2} for a reader   {}",
                r.n,
                pic.len(),
                read.len(),
                if pic.is_empty() { "<-- NOTHING a child can read" } else { "" }
            );
            if !read.is_empty() {
                println!("          reader-only here: {}", read.iter().map(|s| **s).collect::<Vec<_>>().join(", "));
            }
        }
    }

    /// A child is never handed a reader's lesson, on any rung they can reach,
    /// on any day.
    ///
    /// The most important test on the ladder. Everything else here is about
    /// whether the site is well organised; this one is about whether a
    /// four-year-old is handed a page of words and told it is his lesson.
    #[test]
    fn a_child_is_never_handed_a_readers_lesson() {
        let day0 = crate::day_index(2026, 12, 1);
        let top = top_for_a_non_reader(day0);
        assert!(top >= 10, "the child's ladder has shrunk to {top} rungs");

        // Checked against the kid shelf itself, NOT against `readingless`.
        // Asserting through the same function the code under test uses would
        // make the two agree by construction and prove nothing.
        let told_for_a_child: Vec<String> =
            kid::shelf(day0).into_iter().map(|t| t.slug).collect();

        for rung in 1..=top {
            for d in 0..40 {
                let day = day0 + d;
                let l = lesson_told(day, rung, 0, true)
                    .unwrap_or_else(|| panic!("rung {rung} served a child nothing on {day}"));
                assert!(
                    told_for_a_child.contains(&l.slug),
                    "rung {rung} served a child {}, which is told for a reader",
                    l.slug
                );
                crate::tests_support::well_formed(&l, day);
            }
        }
    }

    /// The child's ladder has no gap in it, and stops where it stops for a
    /// reason: the rung above the cap genuinely has nothing a child can read.
    #[test]
    fn the_childs_ladder_is_contiguous() {
        let day = crate::day_index(2026, 12, 1);
        let top = top_for_a_non_reader(day);
        for rung in 1..=top {
            assert!(
                lesson_told(day, rung, 0, true).is_some(),
                "rung {rung} is under the cap but serves a child nothing"
            );
        }
        if top < height() {
            assert!(
                lesson_told(day, top + 1, 0, true).is_none(),
                "rung {} can serve a child, so the cap should be higher",
                top + 1
            );
        }
    }

    /// An adult can climb the whole ladder, bottom to top, and is served the
    /// child's telling where that is all there is.
    #[test]
    fn an_adult_can_climb_the_whole_ladder() {
        let day0 = crate::day_index(2026, 12, 1);
        for rung in 1..=height() {
            for d in 0..10 {
                let day = day0 + d;
                let l = lesson_told(day, rung, 0, false)
                    .unwrap_or_else(|| panic!("rung {rung} served an adult nothing on {day}"));
                crate::tests_support::well_formed(&l, day);
            }
        }
        // And low down, where no reader's telling exists, it is the child's --
        // which is the asymmetry working, not a bug.
        let low = lesson_told(day0, 3, 0, false).unwrap();
        assert!(readingless(&low.slug, day0));
    }

}
