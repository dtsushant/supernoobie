//! # A round you build, instead of a round you pick
//!
//! Every round on the site until now has been the same shape: a prompt, some
//! buttons, one of them right. That is a fine shape and it is the wrong one for
//! some ideas. You cannot learn what a logic gate *is* by picking its name off
//! a list — you learn it by wiring one up and watching the output change.
//!
//! Asked for on 2026-12-21: *"add the gate designing interaction as well where
//! they can drag and drop and xor gate and produce the desired output"*. This
//! is the data behind that: the puzzle, and the checking of it.
//!
//! ## What stays in Rust and what does not
//!
//! The site's rule is that the mathematics is tested in Rust and the browser
//! only draws and counts taps. A construction round bends that, because the
//! browser now has to *evaluate* what was built. The line drawn here:
//!
//! - **The semantics of a gate are mechanical**, in the same category as "draw
//!   a circle at cx, cy". AND is `a && b` in any language and needs no test.
//!   The browser may evaluate.
//! - **Whether a puzzle is solvable at all is mathematics**, and it is the one
//!   thing that can be got badly wrong. A puzzle whose target cannot be
//!   reached from the parts offered is the construction-round equivalent of a
//!   round with two right answers, except crueller: the learner tries, fails,
//!   tries differently, fails, and concludes they are stupid. So Rust
//!   **searches for a solution** and the test refuses to ship a puzzle without
//!   one.
//!
//! That is the whole design. The browser gets a workbench and a target; the
//! guarantee that the workbench can reach the target comes from here.

/// A gate the learner can be given to work with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    And,
    Or,
    Not,
    Xor,
}

impl Part {
    pub fn key(self) -> &'static str {
        match self {
            Part::And => "and",
            Part::Or => "or",
            Part::Not => "not",
            Part::Xor => "xor",
        }
    }

    /// How many wires go in. `Not` takes one; the rest take two.
    pub fn arity(self) -> usize {
        match self {
            Part::Not => 1,
            _ => 2,
        }
    }

    fn apply(self, a: bool, b: bool) -> bool {
        match self {
            Part::And => a && b,
            Part::Or => a || b,
            Part::Not => !a,
            Part::Xor => a != b,
        }
    }
}

/// Where one of a gate's inputs comes from.
#[derive(Clone, Copy, Debug)]
pub enum Src {
    /// One of the puzzle's own inputs.
    In(usize),
    /// The output of an earlier gate. Earlier, always, which is what makes a
    /// circuit built this way incapable of containing a loop.
    Of(usize),
}

/// One gate, placed and wired.
#[derive(Clone, Copy, Debug)]
pub struct Wired {
    pub part: Part,
    pub a: Src,
    pub b: Src,
}

/// A construction round: what you are given, and what it has to do.
#[derive(Clone, Debug)]
pub struct Build {
    /// How many inputs the puzzle has. Two, for every gate puzzle here — a
    /// truth table with four rows is one a child can hold in their head.
    pub inputs: usize,
    /// The gates on the bench. Repeats are allowed and meaningful: `[And, Or,
    /// Not, And]` says you may use two ANDs.
    pub parts: Vec<Part>,
    /// The output wanted, one bit per input combination, in counting order —
    /// for two inputs: 00, 01, 10, 11.
    pub target: Vec<bool>,
    /// What that output is called, for the prompt and the explanation.
    pub name: String,
}

impl Build {
    /// Every combination of inputs, in counting order.
    pub fn rows(&self) -> Vec<Vec<bool>> {
        (0..(1usize << self.inputs))
            .map(|n| (0..self.inputs).map(|i| n >> (self.inputs - 1 - i) & 1 == 1).collect())
            .collect()
    }

    /// Run a wiring and report what comes out, row by row.
    ///
    /// The last gate is the output. A wiring that reaches back to a gate that
    /// does not exist yet evaluates as `false` rather than panicking, because
    /// this is also what checks a half-finished circuit sent by a browser.
    pub fn run(&self, wiring: &[Wired]) -> Vec<bool> {
        self.rows()
            .iter()
            .map(|row| {
                let mut out: Vec<bool> = Vec::with_capacity(wiring.len());
                for g in wiring {
                    let pick = |s: Src, out: &Vec<bool>| match s {
                        Src::In(i) => row.get(i).copied().unwrap_or(false),
                        Src::Of(i) => out.get(i).copied().unwrap_or(false),
                    };
                    let a = pick(g.a, &out);
                    let b = if g.part.arity() == 2 { pick(g.b, &out) } else { false };
                    out.push(g.part.apply(a, b));
                }
                out.last().copied().unwrap_or(false)
            })
            .collect()
    }

    /// Find a wiring of the given parts that hits the target, if one exists.
    ///
    /// Breadth first over the number of gates, so the answer that comes back is
    /// the *smallest* one — which is what the explanation should quote, and
    /// also how we know a puzzle is not accidentally a slog.
    ///
    /// Brute force on purpose. The search space for four gates and two inputs
    /// is about a million wirings, which a test walks in under a second, and a
    /// clever search would be a second thing to be wrong.
    pub fn solve(&self) -> Option<Vec<Wired>> {
        for n in 1..=self.parts.len() {
            if let Some(found) = self.search(&mut Vec::with_capacity(n), n) {
                return Some(found);
            }
        }
        None
    }

    fn search(&self, sofar: &mut Vec<Wired>, want: usize) -> Option<Vec<Wired>> {
        if sofar.len() == want {
            return (self.run(sofar) == self.target).then(|| sofar.clone());
        }
        // Which parts are still on the bench: a part may be used once per copy
        // of it in `parts`, which is what makes "you have two ANDs" mean
        // something.
        let mut left = self.parts.clone();
        for g in sofar.iter() {
            if let Some(at) = left.iter().position(|p| *p == g.part) {
                left.remove(at);
            }
        }
        let mut kinds: Vec<Part> = Vec::new();
        for p in left {
            if !kinds.contains(&p) {
                kinds.push(p);
            }
        }

        let srcs: Vec<Src> = (0..self.inputs)
            .map(Src::In)
            .chain((0..sofar.len()).map(Src::Of))
            .collect();

        for part in kinds {
            for &a in &srcs {
                if part.arity() == 1 {
                    sofar.push(Wired { part, a, b: a });
                    if let Some(f) = self.search(sofar, want) {
                        return Some(f);
                    }
                    sofar.pop();
                    continue;
                }
                for &b in &srcs {
                    sofar.push(Wired { part, a, b });
                    if let Some(f) = self.search(sofar, want) {
                        return Some(f);
                    }
                    sofar.pop();
                }
            }
        }
        None
    }

    pub fn json(&self, out: &mut String) {
        out.push_str(&format!("{{\"inputs\":{}", self.inputs));
        out.push_str(",\"parts\":[");
        for (i, p) in self.parts.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("\"{}\"", p.key()));
        }
        out.push_str("],\"target\":[");
        for (i, t) in self.target.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(if *t { "true" } else { "false" });
        }
        out.push(']');
        out.push_str(",\"name\":");
        crate::quote(&self.name, out);
        out.push('}');
    }
}

/// The classic: XOR out of and, or and not.
///
/// `(a OR b) AND NOT(a AND b)` — "one of them, but not both of them", which is
/// also exactly how you say XOR out loud. Four gates, and the solver confirms
/// four is the fewest with this bench.
pub fn xor_from_basics() -> Build {
    Build {
        inputs: 2,
        parts: vec![Part::And, Part::Or, Part::Not, Part::And],
        target: vec![false, true, true, false],
        name: "different".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The test that matters.** A puzzle whose target cannot be reached from
    /// the parts offered is crueller than a round with two right answers: the
    /// learner tries, fails, tries differently, fails, and concludes they are
    /// stupid. So every puzzle the site ships must be shown to have an answer.
    #[test]
    fn every_puzzle_has_an_answer() {
        let p = xor_from_basics();
        let found = p.solve().expect(
            "the XOR puzzle cannot be solved with the parts it offers -- \
             this is the one bug a construction round must never ship",
        );
        assert_eq!(p.run(&found), p.target, "the solver returned a wiring that does not work");
        assert!(
            found.len() <= p.parts.len(),
            "the solution uses more gates than the bench holds"
        );
    }

    /// A target that genuinely cannot be built says so, rather than hanging or
    /// claiming success. Without this the test above proves nothing: a solver
    /// that returned something for every input would pass it too.
    #[test]
    fn an_impossible_puzzle_is_reported_as_impossible() {
        // NOT alone cannot see both inputs, so it cannot produce "different".
        let p = Build {
            inputs: 2,
            parts: vec![Part::Not],
            target: vec![false, true, true, false],
            name: "different".into(),
        };
        assert!(p.solve().is_none(), "claimed to build XOR out of one NOT gate");
    }

    /// The four gates mean what they are called, checked against hand-written
    /// truth tables rather than against each other.
    #[test]
    fn the_gates_are_the_gates() {
        let b = Build { inputs: 2, parts: vec![], target: vec![], name: String::new() };
        let one = |part: Part| b.run(&[Wired { part, a: Src::In(0), b: Src::In(1) }]);
        assert_eq!(one(Part::And), vec![false, false, false, true]);
        assert_eq!(one(Part::Or), vec![false, true, true, true]);
        assert_eq!(one(Part::Xor), vec![false, true, true, false]);
        // NOT ignores its second wire, and follows the first.
        assert_eq!(one(Part::Not), vec![true, true, false, false]);
    }

    /// Rows come out in counting order, which is the order the page will draw
    /// the truth table in and the order `target` is written in. Getting this
    /// backwards would silently mirror every puzzle.
    #[test]
    fn the_rows_count_up() {
        let b = Build { inputs: 2, parts: vec![], target: vec![], name: String::new() };
        assert_eq!(
            b.rows(),
            vec![
                vec![false, false],
                vec![false, true],
                vec![true, false],
                vec![true, true]
            ]
        );
    }
}

#[cfg(test)]
mod show {
    use super::*;

    /// Print the smallest wiring the solver finds, so the lesson's explanation
    /// can quote a solution that is known to work rather than one somebody
    /// remembered.
    ///
    ///     cargo test -p lessons the_smallest_xor -- --nocapture
    #[test]
    fn the_smallest_xor() {
        let p = xor_from_basics();
        let w = p.solve().expect("solvable");
        println!("\nXOR in {} gates:", w.len());
        let name = |s: Src| match s {
            Src::In(0) => "a".to_string(),
            Src::In(1) => "b".to_string(),
            Src::In(i) => format!("in{i}"),
            Src::Of(i) => format!("g{i}"),
        };
        for (i, g) in w.iter().enumerate() {
            if g.part.arity() == 1 {
                println!("   g{i} = {} {}", g.part.key(), name(g.a));
            } else {
                println!("   g{i} = {} {} {}", name(g.a), g.part.key(), name(g.b));
            }
        }
        println!("   out = g{}\n", w.len() - 1);
    }
}
