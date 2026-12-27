# The ladder

*Design, 2026-12-21. Asked for in these words: "the grownup and child, I think
what would make sense is a gradual escalation with the hardness, not just 2
category but like a step by step ladder... i want this to be a common learning
platform".*

---

## What is wrong with what we have

Two tracks — `kid` (three levels) and `grown` (no levels) — and both halves of
that are wrong, in different ways.

**The grown-up pool is not one thing.** It holds 21 lessons that run from *"a
bit is one yes/no answer"* to *"the direction that does not turn"*. A bright
ten-year-old can do `pigeonhole` and `bits` today. `eigenvectors` and
`chain-rule` assume a year of calculus. Serving all 21 in one rotation means
Tuesday is eigenvectors and Wednesday is bits, so there is no sense of getting
anywhere and no way to ever be *ready* for anything. An adult rebuilding from
primary — a real reader of this site — gets handed the hardest thing in the pool
on their first morning and concludes it is not for them.

**And there is a chasm in the middle.** Kid level 3 ends at `area`,
`square-numbers`, `perimeter`. The grown-up pool begins, at its gentlest, at
`triangular-numbers` and `clock-arithmetic`. Between them is everything a
twelve-year-old is actually doing, and the site has none of it. A reader who
outgrows the child track has nowhere to go but a pool that assumes school
finished.

**The deeper fault is the category itself.** "Kid" and "grown-up" is not a
statement about difficulty, it is a statement about *who you are*, and the site
then guesses your mathematics from it. The honest variable is what you can
already do.

---

## The shape instead

**One ladder. The two doors stay, as entrances onto it rather than separate
buildings.**

```
    rung 1   ........  count three things, see which pile is bigger
    rung 2   ........  one more, one less, pairs
      :
    rung 6   ........  tens and ones, sharing, the first fractions
      :
    rung 9   ........  area, remainders, the last digit
      :
    rung 12  ........  the derivative, eigenvectors, the chain rule
```

A learner stands on a rung. The date serves them *that rung's* lesson. Three
right in a row and they step up; three wrong and they step down — which is the
dial that already exists for the kid track, generalised to the whole ladder
instead of three levels of one track.

### What this buys that two categories cannot

1. **Nobody meets a wall or a chasm.** Every step is one step.
2. **A lesson lands where it belongs, not where its audience was assumed to
   be.** `pigeonhole` and `bits` will fall *low*, because they genuinely need
   nothing but counting, and they are a delight. Today they are filed under
   "grown-up" and a ten-year-old never sees them.
3. **"What do I need first?" becomes answerable.** This is the real prize — see
   below.
4. **It is one platform.** The same ladder serves a four-year-old on rung 1 and
   an adult on rung 11, which is what a common learning platform means.

### The two doors do not go away

The doors become **"who is learning?"**, not "kid or grown-up". A household has
two learners; each stands on their own rung of the one ladder. That is already
how the page is used, and it is the part that works — so it is preserved
exactly, and only what is behind it changes.

A child entering starts at rung 1, with no question asked. Everyone else is
placed (below).

---

## How a rung is decided — the part that matters

The tempting way is to write a number next to each lesson. That is eighty
assertions, every one arguable, every one going stale, and a new lesson's number
is a guess.

**So the rung is derived, not asserted.** Each lesson declares what it *assumes
you already know*:

```rust
Lesson {
    slug: "bonds-to-ten",
    needs: &["how-many", "altogether"],
    ...
}
```

and its **depth** is `1 + max(depth of everything it needs)`. A lesson that
needs nothing sits at depth 1.

This is better in four ways that matter:

- **It is checkable.** A test asserts the graph is acyclic and that nothing
  sits at or below something it needs. A hand-written number cannot be checked
  against anything.
- **It maintains itself.** Add a lesson, say what it assumes, and its rung
  computes. No one has to re-sort eighty numbers.
- **It is a fact, not a taste.** "You cannot learn remainders before you can
  share things out" is true about mathematics. "This is a level 3 lesson" is an
  opinion about a reader.
- **It answers the question a teacher answers.** When somebody gets a round
  wrong, the site can name the *exact* earlier lesson the round depended on and
  offer it. Not "try again" — "this one needs *Ten is a team* first, here it
  is." No quiz app does this. It is the difference between testing somebody and
  teaching them.

### Depth is derived; the rung is presented

Derived depths come out lumpy — depth 7 might hold two lessons and depth 8
fourteen. So depth (**derived, checkable**) is grouped into rungs
(**presented, balanced**), with a test that no rung is thinner than four
lessons or fatter than ten. Roughly twelve rungs over eighty lessons.

Grouping is a function of the depths, not a second hand-written list, so adding
a lesson re-balances rather than requiring a decision.

---

## Finding your rung

- **A small child: rung 1, no questions.** Today's behaviour, untouched. A
  four-year-old cannot be asked to self-assess and must not be made to try.
- **Everybody else: a placement that bisects.** Start in the middle of the
  ladder; right goes up, wrong goes down. Six rounds locate you within eighty
  lessons, and it is a lesson-shaped thing rather than a form — same tap, same
  figures, same voice.
- **And always skippable.** "Just start me at the beginning" is one tap, because
  somebody rebuilding from primary on purpose should not have to prove they
  cannot do calculus first.

Nothing is stored on the server. The rung lives in the learner's own
`localStorage`, exactly as the level does now.

---

## What stays true

Everything the site already is:

- **The day still decides.** `(date, rung) -> a lesson` is as pure a function as
  `(date, level)` is. The archive, `?day=`, `?topic=`, practise-more and the
  shared lesson-of-the-day all keep working unchanged.
- **Nothing is stored.** No account, no server-side progress.
- **Rung 1 stays readingless.** The modality change rides *on* the ladder rather
  than beside it: the bottom rungs are pictures because the learners there cannot
  read, and the top rungs are reading sections because those readers can. That
  is a property of a rung, not a separate axis — which is why one ladder can
  carry both readers honestly.
- **The four-year-old's experience does not change.** He starts at rung 1, gets
  pictures, and climbs. Every rule learned from watching him still applies.

---

## The order to build it

| | step | visible? | why here |
|---|---|---|---|
| A | **`needs` on every lesson; derive depth; test acyclicity and no backward edges** | no | the whole design rests on the graph being real. Nothing else can start |
| B | **Depths grouped into named rungs, with a balance test** | no | turns a lumpy derived number into something presentable |
| C | **The ladder replaces levels**: `rung()` for `kidLevel()`, arms by rung | yes | the change the request actually asks for |
| D | **Fill the chasm** — the dozen lessons between primary and the grown-up pool | yes | the ladder will make the gap obvious and measurable. Likely: negative numbers properly, ratio, percentage, powers, simple algebra, the straight line, probability, averages |
| E | **Placement**, six bisecting rounds, skippable | yes | without it an adult still starts at the bottom |
| F | **"What do I need first?"** — a wrong answer offers the prerequisite by name | yes | the payoff. Turns a quiz into teaching |
| G | **The ladder, drawn**, on the front page: you are here, next, and where it leads | yes | somebody should be able to see the whole climb |

A and B are invisible and are most of the work. That is the usual shape of a
change worth making.

### The risk, said plainly

Annotating eighty lessons with prerequisites is exactly the job an unattended
session does *confidently and badly*. The tests catch incoherence — a cycle, a
backward edge, an unbalanced rung — but a graph that is wrong and still acyclic
will pass. So step A goes in batches, each batch printing its derived depths,
and the ordering gets looked at before the ladder is wired to anything a reader
sees.

---

## What step A found, 2026-12-21

Step A is done: eighty lessons annotated, the graph derived, four tests
guarding it. Two things came out of it that were not visible before.

**`bits` sits at depth 1 and `pigeonhole` at depth 2.** Both are filed today
under "for a grown-up", where no ten-year-old will ever meet them. *A bit is one
yes/no answer* assumes nothing whatsoever; *more things than places* assumes only
that you can put one thing next to another. They are two of the most delightful
ideas on the site and they were locked behind a door marked by age. This is the
single clearest vindication of deriving the order instead of asserting it.

**And the first derivation put `derivative` at depth 6 — beside `carrying` and
`hundreds`.** Which is absurd, and was not a fault in the graph. It was the
graph reporting, correctly, that *the things a derivative assumes do not exist
on this site*. Nor do the things `big-o`, `pythagoras`, `dot-product` and
`expected-value` assume. The chasm step D was going to go looking for turned out
to be measurable from the inside the moment the prerequisites were written
down.

So the missing lessons are now **nodes on the ladder with nothing behind them**,
listed in `ladder::TO_BUILD` and marked `<-- TO BUILD` when the order is
printed:

| depth | still to build | what it is |
|---|---|---|
| 5 | `negatives` | below zero as a direction — owing, falling, left of nothing |
| 5 | `coordinates` | two numbers that name a place; the number line, twice |
| 5 | `a-letter-for-a-number` | a box you have not filled in yet; the first algebra |
| 6 | `powers` | repeated multiplying, and why it outruns everything |
| 6 | `average` | one number standing for many, and what it hides |
| 6 | `the-straight-line` | a rule drawn as a picture, read back as a rule |
| 7 | `factors` | what divides evenly, and why 12 has more friends than 11 |
| 8 | `ratio` | two amounts kept in step — recipes, mixing, scaling |
| 8 | `percentage` | a fraction with the bottom agreed, so any two compare |
| 8 | `chance` | how likely, as a fraction of the ways it could go |
| 9 | `rate` | how fast one thing changes per one of another |
| 10 | `slope` | steepness as a number — what a derivative is a question about |

With them named, the ladder is **twelve depths deep** and the top sorts the way
it should: `derivative` at 11, and `chain-rule`, `gradient-descent` and `why-e`
at 12.

**This changes the build order.** A and D are not independent, as the table
above assumed — the ladder cannot be wired to anything a reader sees while
twelve of its rungs have nothing to stand on. **D moves ahead of C.** Twelve
lessons is about two weeks of the daily "at least one lesson" rule, which is
work already committed to; it just now has a list instead of a hunch.

One edge is still too shallow and is left honestly wrong for now:
`dot-product` lands at 6 because it needs only `coordinates` and `area` as
stated. It really wants a `vectors` node. Noted rather than fudged.

---

## Two things asked for on 2026-12-21, later the same day

### Lean hard on the number system

*"focus heavy on the number system"*. It deserves the weight. It is the one
subject here that is genuinely a **system** rather than a bag of techniques, and
the site had it in fragments — tens and ones, hundreds, carrying, the last
digit — with no spine joining them. The spine is the idea that *a number system
is a set of agreements*: how many symbols there are, and what a column is worth.
Change the agreements and you have binary, with none of the arithmetic
changing.

Eleven nodes added, and two of them justify the whole exercise:

- **`prime-factors`** — every number is one bag of primes and no other. This is
  the fundamental theorem of arithmetic, it is the keystone the rest of the
  number system rests on, and it was *entirely absent*.
- **`not-a-fraction`** — root two cannot be written as a fraction, proved, using
  odd and even. A genuine jewel, and reachable from things a child already has.

The rest: `zero` (the hardest number anyone ever invented), `digits-and-numbers`
(the symbol is not the number), `place-value`, `multiples`, `tenths`,
`decimals-and-fractions`, `between-any-two` (name two numbers and there is one
between), `square-root`, `big-numbers`.

### A round you build

*"add the gate designing interaction as well where they can drag and drop and
xor gate and produce the desired output as one of the lesson"*.

Every round on the site is the same shape: a prompt, some buttons, one right.
That is the wrong shape for this. **You cannot learn what a gate is by picking
its name off a list** — you learn it by wiring one up and watching the output
change. So this is the first **construction round**, and it is a second *kind*
of round rather than a new lesson.

Where the line falls, given the rule that mathematics is tested in Rust and the
browser only draws:

- **A gate's semantics are mechanical.** `AND` is `a && b` in any language and
  needs no test — the same category as "draw a circle at cx, cy". The browser
  may evaluate what was built.
- **Whether a puzzle can be solved at all is mathematics**, and it is the one
  thing that can be got badly wrong. A target unreachable from the parts offered
  is crueller than a round with two right answers: the learner tries, fails,
  tries differently, fails, and concludes they are stupid. So Rust **searches
  for a solution** and `every_puzzle_has_an_answer` refuses to ship a puzzle
  without one. Breadth first, so what comes back is the *smallest* solution —
  which is also how we know a puzzle is not accidentally a slog.

The chain, and where the graph put it:

| depth | lesson | |
|---|---|---|
| 1 | `bits` *(exists)* | a bit is one yes/no answer |
| 2 | `and-or-not` | three rules for turning yes and no into yes or no |
| 3 | `xor` | different means yes |
| 4 | **`build-xor`** | **the construction round** — wire XOR from and, or, not |
| 7 | `counting-in-base-two` | the same place-value trick with two symbols |
| 8 | `half-adder` | XOR and one AND gate *is* addition |

**Note how low that is.** Logic gates need no arithmetic whatsoever, only the
idea of yes and no, so the whole chain is reachable by a nine-year-old. Under
the old two-category scheme every one of these would have been filed "for a
grown-up" and no child would have met them. This is the third time the derived
ladder has said something the categories hid.

And the payoff is built in: having wired XOR by hand, you add one AND gate and
**you have built the thing that adds**.

The solver's answer, printed by `cargo test -p lessons the_smallest_xor --
--nocapture`, is the classic and is confirmed minimal:

```
   g0 = a and b
   g1 = a or b
   g2 = not g0
   g3 = g1 and g2        <- "one of them, but not both of them"
```

which is also exactly how you say XOR out loud.

**What is done and what is not.** The data and the guarantee are built and
tested (`lessons/src/build.rs`: the `Build` puzzle, gate semantics, the
solvability search, and a negative test proving the solver reports an impossible
puzzle as impossible rather than claiming success). **The workbench itself — the
dragging, the wires, the live truth table — is not built yet.** That is the next
piece, and it is deliberately the half that was left until the guarantee existed,
because a drag-and-drop puzzle that cannot be solved is the one failure that
would teach a child the wrong lesson about themselves.

---

## One thing deliberately left open

"A common learning platform" could mean *one platform everyone uses* or *a
platform for more than mathematics*. This design reads it as the first, because
that is what the sentence around it is about.

It does not foreclose the second. A subject would be a second ladder, not a
change to this one — the graph, the depths, the rungs and the placement are all
per-subject already. Nothing here needs undoing to add one.

## The shortcut, offered and declined (2026-12-21)

When the prerequisite graph was finished it was clear the ladder could not be
switched on for another three weeks at one lesson a day, because twenty-eight of
its nodes had nothing standing on them. Two paths were put to the owner:

1. **Wire the ladder now** over the eighty lessons that exist, and let a reader
   climbing it walk into the holes.
2. **Fill the holes first**, several lessons a run, and switch the ladder on
   complete.

The owner chose the second — *"follow the optimal path, i check on day 15 with
proper eye"*. So the gate stays shut until `TO_BUILD` is empty, and the dated
run-by-run schedule lives in the brief
(`.claude/skills/daily-maths/SKILL.md`, "The ten runs to 31 December").

This is worth writing down because the temptation will recur on a run that is
behind schedule. **A visible ladder with gaps is worse than no ladder**, and not
by a little: the ladder's entire claim is that if you cannot do a lesson, the
thing you are missing is *named and reachable*. A rung that names a lesson which
does not exist breaks that claim on the first reader who trusts it, and it
breaks it precisely for the reader who most needed it — the one who got the
answer wrong. The two-category split was a guess about the reader; a ladder with
holes would be a promise to the reader that the site cannot keep. The guess was
the better failure.

## What step B found, 2026-12-27

Fourteen rungs over a hundred and twenty-four lessons, derived — no rung is
named by hand and no lesson is placed by hand:

| rung | depths | lessons | built around |
|---|---|---|---|
| 1 | 1–2 | 10 | `how-many` |
| 2 | 2 | 8 | `partners` |
| 3 | 3 | 10 | `arrays` |
| 4 | 3 | 8 | `number-track` |
| 5 | 4 | 10 | `halving` |
| 6 | 4 | 8 | `doubling-grows` |
| 7 | 5 | 10 | `tens-and-ones` |
| 8 | 5–6 | 10 | `bonds-to-100` |
| 9 | 6 | 10 | `pythagoras` |
| 10 | 6–7 | 10 | `nearest-ten` |
| 11 | 7 | 6 | `tenths` |
| 12 | 8 | 10 | `percentage` |
| 13 | 8–9 | 6 | `primes-endless` |
| 14 | 10–12 | 8 | `slope` |

Three things are worth recording.

**A rung is named by its landmark, not by a label.** The obvious move was a
hand-written list of fourteen names, and it was rejected for the same reason a
hand-written difficulty number was: the moment a lesson is added the grouping
shifts and the names quietly describe the wrong thing. So a rung is "built
around" the lesson inside it that the most later lessons rest on — derived,
deterministic, and incapable of going stale. `how-many` carries fourteen
dependents; `altogether` eleven; `arrays` eight. Those are the real landmarks of
this subject and nobody had to decide it.

**A fat depth gets cut inside.** Depth 3 holds eighteen lessons and depth 11
holds one, so rungs cannot simply be depths. Cutting inside a depth is safe by
construction — there are no edges within a depth, because anything needing a
same-depth lesson would itself be a depth lower — and within a depth the order
is by *how much rests on it*, so when a fat depth splits, the load-bearing half
is met first rather than whoever won the alphabet.

**The first version of the invariant test was wrong, and failing it was useful.**
It asserted that a prerequisite sits on a strictly lower *rung*. That fails on
`how-many` and `one-more-one-less`, which share rung 1 because depth 1 holds
only five lessons and has to borrow from depth 2 to be a rung at all. The claim
the ladder actually makes is about **the order a reader meets things in**, so
that is what is now asserted — position in the climb, with rung numbers checked
to be non-decreasing as the weaker half of the same statement. A rung may span
two depths; a prerequisite is then met earlier *within* the rung.
