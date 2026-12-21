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
    ("biggest", &["more-or-fewer"]),
    ("one-more-one-less", &["how-many"]),
    ("pieces", &["how-many"]),
    ("altogether", &["how-many"]),
    ("take-away", &["how-many"]),
    ("fill-the-frame", &["subitise", "how-many"]),
    ("partners", &["matching"]),
    ("pigeonhole", &["matching"]),
    ("hops", &["how-many"]),
    ("count-in-twos", &["how-many"]),
    ("number-track", &["one-more-one-less"]),
    ("count-back", &["one-more-one-less"]),
    // ---- counting in steps, and the shape of ten --------------------------
    ("count-in-fives", &["count-in-twos"]),
    ("count-in-tens", &["count-in-twos"]),
    ("how-many-pairs", &["partners", "count-in-twos"]),
    ("odd-even", &["partners"]),
    ("doubles", &["altogether"]),
    ("compare", &["biggest", "how-many"]),
    ("difference", &["take-away", "more-or-fewer"]),
    ("counting-on", &["hops", "altogether"]),
    ("add-in-any-order", &["altogether"]),
    ("fact-families", &["altogether", "take-away"]),
    ("bonds-to-ten", &["altogether", "fill-the-frame"]),
    ("teen-numbers", &["count-in-tens", "altogether"]),
    ("halving", &["doubles"]),
    ("patterns", &["count-in-twos"]),
    ("doubling-grows", &["doubles"]),
    // ---- arithmetic that has structure in it ------------------------------
    ("make-ten", &["bonds-to-ten", "counting-on"]),
    ("adding-nine", &["make-ten"]),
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
    ("fibonacci", &["altogether", "patterns", "a-letter-for-a-number"]),
    ("primes-endless", &["grouping", "remainders", "factors"]),
    ("clock-arithmetic", &["remainders"]),
    ("pythagoras", &["square-numbers", "area", "coordinates"]),
    ("expected-value", &["fractions", "doubles", "chance"]),
    ("natural-frequencies", &["expected-value", "percentage"]),
    ("bell-curve", &["expected-value", "reading-a-chart", "average"]),
    ("big-o", &["doublings", "square-numbers", "powers"]),
    ("dot-product", &["area", "coordinates"]),
    ("determinant", &["area", "dot-product"]),
    ("complex-rotation", &["pythagoras", "negatives"]),
    ("matrix-composition", &["dot-product", "determinant"]),
    ("eigenvectors", &["matrix-composition", "determinant"]),
    ("derivative", &["slope", "rate"]),
    ("chain-rule", &["derivative"]),
    ("gradient-descent", &["derivative"]),
    ("why-e", &["doublings", "derivative"]),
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
    ("ratio", &["sharing", "equal-fractions"]),
    ("percentage", &["fraction-of", "multiply-by-ten"]),
    ("average", &["sharing", "middle"]),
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
pub const TO_BUILD: &[(&str, &str)] = &[
    ("negatives", "below zero as a direction, not a curiosity -- owing, falling, left of nothing"),
    ("factors", "what divides a number evenly, and why 12 has more friends than 11"),
    ("powers", "repeated multiplying, and why it outruns everything"),
    ("ratio", "two amounts kept in step -- recipes, mixing, scaling a drawing"),
    ("percentage", "a fraction with the bottom agreed in advance, so any two can be compared"),
    ("average", "one number standing for many, and what it hides"),
    ("chance", "how likely, as a fraction of the ways it could go"),
    ("coordinates", "two numbers that name a place -- the number line, twice"),
    ("a-letter-for-a-number", "a box you have not filled in yet; the first algebra"),
    ("the-straight-line", "a rule drawn as a picture, and the picture read back as a rule"),
    ("rate", "how fast one thing changes per one of another"),
    ("slope", "steepness as a number, which is what a derivative is a question about"),
    // ---- the number system, asked for 2026-12-21 ---------------------------
    ("zero", "nothing is a number too, and the hardest one anybody ever invented"),
    ("digits-and-numbers", "ten symbols, endless numbers -- the symbol is not the number"),
    ("place-value", "the column says how much, which is the whole trick"),
    ("multiples", "the numbers you land on when you count in steps"),
    ("prime-factors", "every number is one bag of primes and no other -- the keystone"),
    ("tenths", "a column past the units, and what the point is really marking"),
    ("decimals-and-fractions", "the same number written two ways, and when each is easier"),
    ("between-any-two", "the number line never has a gap; name two and there is one between"),
    ("square-root", "the side you would need, read back off the area"),
    ("not-a-fraction", "root two cannot be written as a fraction -- proved, with odd and even"),
    ("big-numbers", "when the columns run out, count the columns"),
    // ---- bits and gates, asked for 2026-12-21 ------------------------------
    ("and-or-not", "three rules for turning yes and no into yes or no"),
    ("xor", "different means yes -- the one gate that is really a question about sameness"),
    ("build-xor", "BUILD: wire XOR out of and, or and not. The first construction round"),
    ("counting-in-base-two", "the same place-value trick with two symbols instead of ten"),
    ("half-adder", "XOR and one AND gate is addition. You will have built the adder"),
];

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
}
