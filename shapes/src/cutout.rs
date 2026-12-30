//! # cutout — a character cut out of coloured paper
//!
//! South Park is animated with construction paper: flat shapes, no shading, a
//! visible edge where the scissors went. That is not a limitation to work
//! around, it is the reason the show could be made at all, and it is the
//! reason a four-year-old can build one of these in a minute.
//!
//! ## Why the character is numbers and not a drawing
//!
//! A freeform drawing tool can make something that is not a character, and
//! then the child has to be told they did it wrong. So this is not a drawing
//! tool. A character is **ten small numbers** — how big the head is, how far
//! apart the eyes are, how long the legs are — and the picture is derived from
//! them. Every knob is therefore a *measurement*, which is the whole point:
//!
//! | knob | what it quietly is |
//! |------|--------------------|
//! | head, body | a ratio, once you have both |
//! | gap | a length, measured between two things |
//! | eyes + gap together | symmetry, because one eye moves both |
//! | stand, reach | proportion against a body you can see |
//!
//! Nobody is told any of that. They are told to make a character who looks
//! like them.
//!
//! ## The guarantee
//!
//! **Every character the knobs can make is a well-formed character.** The
//! ranges are chosen so that no combination puts an eye off the head, leaves
//! the head floating above the body, or cuts a piece out of paper the same
//! colour as what it sits on. `every_character_the_knobs_can_make_is_whole`
//! sweeps the lot and proves it.
//!
//! That is the same rule as the gate puzzles: a toy that can be driven into a
//! broken state teaches a child the wrong lesson about themselves, so the
//! broken states are removed from the toy rather than reported to the child.
//!
//! ## Colour is an index, not a value
//!
//! You cannot choose a shirt the same colour as the sky, because you cannot
//! choose a colour at all — you choose one of eight papers, and the eight were
//! picked to sit apart from each other and from the background. One `u8` per
//! slot, so a whole character is ten bytes and fits in a link.

use plotkit::{Cx, Shape};
use std::f64::consts::TAU;

/// The papers you can cut a character out of.
///
/// Eight, flat, and chosen to stay apart from one another and from the
/// off-white background the game is played on. Index into this; never pass a
/// colour around.
pub const PAPERS: [u32; 8] = [
    0xE4572E, // tomato
    0xF2A541, // marigold
    0xF6E8A1, // straw
    0x4C9F70, // leaf
    0x3D7EA6, // denim
    0x7B4B94, // plum
    0x3A3A3A, // soot
    0xD1577F, // rose
];

/// The ground the character is laid on, so the papers can be checked against
/// it. The page's `--panel`, and the reason this constant exists at all:
/// a shirt the colour of the paper behind it is an invisible shirt, and
/// `no_paper_vanishes_against_the_background` is what noticed.
pub const STAGE: u32 = 0xFFFDF8;

/// The white of an eye. Not one of the [`PAPERS`], because nobody chooses it
/// and because a paper that has to stay near-white cannot also be checked
/// against a near-white stage.
pub const EYE_WHITE: u32 = 0xFBF7F0;

/// Skin papers, kept separate so a face cannot be made of denim by accident
/// and so the list can grow without disturbing shirt colours.
pub const SKINS: [u32; 6] = [
    0xF8D9B0, 0xEFC08A, 0xD8A166, 0xB07844, 0x8A5A33, 0x5E3A21,
];

/// What a piece of paper was cut into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// A circle.
    Round { r: f64 },
    /// An oval: half-width across, half-height up.
    Oval { across: f64, up: f64 },
    /// A slab with rounded corners — bodies, arms, legs, hat brims.
    Slab { across: f64, up: f64, round: f64 },
}

impl Cut {
    /// How far it reaches from its own centre, across and up.
    pub fn reach(self) -> (f64, f64) {
        match self {
            Cut::Round { r } => (r, r),
            Cut::Oval { across, up } => (across, up),
            Cut::Slab { across, up, .. } => (across, up),
        }
    }
}

/// What a piece is, so a failed check can say which piece in plain words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Leg,
    Arm,
    Body,
    Head,
    Eye,
    Pupil,
    Hat,
    Mouth,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Leg => "a leg",
            Role::Arm => "an arm",
            Role::Body => "the body",
            Role::Head => "the head",
            Role::Eye => "an eye",
            Role::Pupil => "a pupil",
            Role::Hat => "the hat",
            Role::Mouth => "the mouth",
        }
    }
}

/// One piece of paper, in the order it was laid down.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub role: Role,
    pub cut: Cut,
    pub at: Cx,
    pub paper: u32,
}

/// How much room a character is allowed, with their feet at `y = 0`.
pub const FLOOR: f64 = 0.0;
pub const CEILING: f64 = 4.0;
pub const WALL: f64 = 1.6;

/// A character, as ten small numbers.
///
/// Every field is a *step*, not a size — the geometry is derived in the
/// `_of` methods below. Storing steps means a slider position and the saved
/// value are the same thing, so a character round-trips through a link
/// exactly rather than approximately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Character {
    /// 0..=8 — how big the head is.
    pub head: u8,
    /// 0..=6 — how big the eyes are.
    pub eyes: u8,
    /// 0..=6 — how far apart they sit.
    pub gap: u8,
    /// 0..=6 — how wide the body is.
    pub body: u8,
    /// 0..=6 — how long the legs are.
    pub stand: u8,
    /// 0..=6 — how long the arms are.
    pub reach: u8,
    /// 0..=4 — 0 is bare-headed.
    pub hat: u8,
    /// Index into [`SKINS`].
    pub skin: u8,
    /// Index into [`PAPERS`].
    pub shirt: u8,
    /// Index into [`PAPERS`].
    pub trouser: u8,
}

/// The top of each knob, in the order [`Character::knobs`] returns them.
pub const TOPS: [u8; 10] = [8, 6, 6, 6, 6, 6, 4, 5, 7, 7];

impl Character {
    /// The one you land on, before you have changed anything.
    pub const fn starter() -> Character {
        Character {
            head: 4,
            eyes: 3,
            gap: 3,
            body: 3,
            stand: 3,
            reach: 3,
            hat: 0,
            skin: 1,
            shirt: 0,
            trouser: 4,
        }
    }

    /// The knobs in a fixed order, for sliders and for saving.
    pub fn knobs(self) -> [u8; 10] {
        [
            self.head,
            self.eyes,
            self.gap,
            self.body,
            self.stand,
            self.reach,
            self.hat,
            self.skin,
            self.shirt,
            self.trouser,
        ]
    }

    /// Rebuild from knobs, clamping anything out of range.
    ///
    /// Clamping rather than refusing is deliberate: a link somebody typed
    /// wrong should still open a character, and the guarantee holds for every
    /// clamped value by construction.
    pub fn from_knobs(k: [u8; 10]) -> Character {
        let c = |i: usize| k[i].min(TOPS[i]);
        Character {
            head: c(0),
            eyes: c(1),
            gap: c(2),
            body: c(3),
            stand: c(4),
            reach: c(5),
            hat: c(6),
            skin: c(7),
            shirt: c(8),
            trouser: c(9),
        }
    }

    /// Ten characters of base-36, which is short enough to live in a link.
    pub fn code(self) -> String {
        self.knobs()
            .iter()
            .map(|n| std::char::from_digit(*n as u32, 36).unwrap_or('0'))
            .collect()
    }

    /// Read a code back. Anything unreadable falls back to the starter's knob,
    /// so a mangled link degrades instead of failing.
    pub fn from_code(s: &str) -> Character {
        let start = Character::starter().knobs();
        let mut k = start;
        for (i, ch) in s.chars().take(10).enumerate() {
            if let Some(d) = ch.to_digit(36) {
                k[i] = d as u8;
            }
        }
        Character::from_knobs(k)
    }

    // ---- the geometry, derived ------------------------------------------

    pub fn head_r(self) -> f64 {
        0.62 + self.head as f64 * 0.045
    }
    pub fn eye_r(self) -> f64 {
        0.11 + self.eyes as f64 * 0.022
    }
    /// Half the distance between the eye centres.
    pub fn eye_x(self) -> f64 {
        let room = self.head_r() - self.eye_r() - 0.06;
        // A fraction of the room there actually is, so a small head cannot
        // push its own eyes off the side. This is where the guarantee is won.
        room * (0.18 + self.gap as f64 * 0.105)
    }
    pub fn body_w(self) -> f64 {
        0.30 + self.body as f64 * 0.055
    }
    pub fn body_h(self) -> f64 {
        0.34
    }
    pub fn leg_h(self) -> f64 {
        0.18 + self.stand as f64 * 0.055
    }
    pub fn arm_w(self) -> f64 {
        0.14 + self.reach as f64 * 0.045
    }

    /// Where the middle of the body sits.
    pub fn body_y(self) -> f64 {
        FLOOR + 2.0 * self.leg_h() + self.body_h()
    }
    /// Where the middle of the head sits. It overlaps the body a little,
    /// because a head balanced exactly on top looks detached.
    pub fn head_y(self) -> f64 {
        self.body_y() + self.body_h() + self.head_r() - 0.10
    }

    /// Where the character's own hand is — which is where a thrown thing
    /// leaves from, and the reason this is in the mechanics and not the paint.
    pub fn hand(self) -> Cx {
        Cx::new(self.body_w() + self.arm_w(), self.body_y() + 0.06)
    }

    /// Where a puff comes out. It matters that this is *behind and below*.
    pub fn vent(self) -> Cx {
        Cx::new(-self.body_w() * 0.6, self.body_y() - self.body_h() * 0.7)
    }

    /// The cloud, frame by frame.
    ///
    /// **Drawn, not simulated.** Each frame is a list of blobs as
    /// `(dx, dy, r)` offset from [`Character::vent`], and the page picks the
    /// frame that matches how old the fart is. The page therefore does no
    /// arithmetic at all -- the same bargain as [`Character::parts`] -- and
    /// the thing it draws is a thing this crate can be asked about and tested
    /// on.
    ///
    /// The cloud drifts BACKWARDS and spreads, because that is where the gas
    /// went and because a cloud in front of the character would read as
    /// something they were flying into. It fades by thinning rather than by
    /// going transparent: a paper cut-out has no opacity, it just gets
    /// smaller.
    pub fn puff_cloud(self, frames: usize) -> Vec<Vec<(f64, f64, f64)>> {
        // Sized off the WHOLE character, not the torso. Scaled off body width
        // the cloud came out the size of a thumbprint and sat entirely behind
        // the hip, where the character hid it -- which is no use at all to a
        // player asking what just happened.
        let scale = self.height().max(0.5) * 0.22;
        // Five blobs, fixed directions, so the cloud is the same cloud every
        // time and a reader can match a picture to a number.
        let seeds: [(f64, f64, f64); 5] =
            [(-1.00, 0.00, 1.00), (-0.80, 0.34, 0.74), (-0.80, -0.34, 0.74), (-0.46, 0.14, 0.56), (-0.46, -0.16, 0.56)];
        (0..frames.max(1))
            .map(|f| {
                let age = f as f64 / frames.max(1) as f64;
                seeds
                    .iter()
                    .map(|&(dx, dy, size)| {
                        // Already clear of them on the first frame, and most
                        // of a character-height away by the last.
                        let travel = scale * (0.6 + 2.4 * age);
                        // Blooms, then thins. The product peaks early, which
                        // is what a puff of gas does.
                        let r = scale * size * (0.5 + 0.7 * age) * (1.0 - age * 0.72);
                        (dx * travel, dy * travel - scale * 0.25 * age, r.max(0.0))
                    })
                    .collect()
            })
            .collect()
    }

    /// How tall they are, floor to the top of the head or hat.
    pub fn height(self) -> f64 {
        let crown = self.head_y() + self.head_r();
        if self.hat == 0 {
            crown
        } else {
            crown + 0.10 + self.hat as f64 * 0.05
        }
    }

    // ---- the paper -------------------------------------------------------

    /// Every piece, back to front, ready to be laid down in order.
    pub fn parts(self) -> Vec<Part> {
        let mut v = Vec::with_capacity(12);
        let trouser = PAPERS[self.trouser as usize % PAPERS.len()];
        let shirt = PAPERS[self.shirt as usize % PAPERS.len()];
        let skin = SKINS[self.skin as usize % SKINS.len()];

        // Legs first: they go behind everything.
        for side in [-1.0, 1.0] {
            v.push(Part {
                role: Role::Leg,
                cut: Cut::Slab {
                    across: self.body_w() * 0.32,
                    up: self.leg_h(),
                    round: 0.05,
                },
                at: Cx::new(side * self.body_w() * 0.46, FLOOR + self.leg_h()),
                paper: trouser,
            });
        }
        // Arms, also behind the body so the shoulder is hidden.
        for side in [-1.0, 1.0] {
            v.push(Part {
                role: Role::Arm,
                cut: Cut::Slab {
                    across: self.arm_w(),
                    up: 0.085,
                    round: 0.07,
                },
                at: Cx::new(
                    side * (self.body_w() + self.arm_w() * 0.72),
                    self.body_y() + 0.06,
                ),
                paper: skin,
            });
        }
        v.push(Part {
            role: Role::Body,
            cut: Cut::Slab {
                across: self.body_w(),
                up: self.body_h(),
                round: 0.10,
            },
            at: Cx::new(0.0, self.body_y()),
            paper: shirt,
        });
        v.push(Part {
            role: Role::Head,
            cut: Cut::Round { r: self.head_r() },
            at: Cx::new(0.0, self.head_y()),
            paper: skin,
        });
        // Eyes: two ovals, mirrored. One number moves both, which is the
        // whole of reflection delivered without the word.
        for side in [-1.0, 1.0] {
            let c = Cx::new(side * self.eye_x(), self.head_y() + self.head_r() * 0.18);
            v.push(Part {
                role: Role::Eye,
                cut: Cut::Oval {
                    across: self.eye_r(),
                    up: self.eye_r() * 1.25,
                },
                at: c,
                paper: EYE_WHITE,
            });
            v.push(Part {
                role: Role::Pupil,
                cut: Cut::Round {
                    r: self.eye_r() * 0.42,
                },
                at: c + Cx::new(side * self.eye_r() * 0.18, -self.eye_r() * 0.1),
                paper: PAPERS[6],
            });
        }
        v.push(Part {
            role: Role::Mouth,
            cut: Cut::Slab {
                across: self.head_r() * 0.30,
                up: 0.022,
                round: 0.02,
            },
            at: Cx::new(0.0, self.head_y() - self.head_r() * 0.42),
            paper: PAPERS[6],
        });
        if self.hat > 0 {
            let brim = self.head_r() * 1.12;
            v.push(Part {
                role: Role::Hat,
                cut: Cut::Slab {
                    across: brim,
                    up: 0.045,
                    round: 0.04,
                },
                at: Cx::new(0.0, self.head_y() + self.head_r() * 0.80),
                paper: PAPERS[(self.hat as usize + 2) % PAPERS.len()],
            });
            v.push(Part {
                role: Role::Hat,
                cut: Cut::Slab {
                    across: brim * 0.70,
                    up: 0.05 + self.hat as f64 * 0.045,
                    round: 0.05,
                },
                at: Cx::new(
                    0.0,
                    self.head_y() + self.head_r() * 0.80 + 0.09 + self.hat as f64 * 0.045,
                ),
                paper: PAPERS[(self.hat as usize + 2) % PAPERS.len()],
            });
        }
        v
    }

    /// The character as curves, for drawing in Rust.
    pub fn shapes(self) -> Vec<(Shape, u32)> {
        self.parts()
            .into_iter()
            .map(|p| (cut_shape(p.cut, p.at), p.paper))
            .collect()
    }

    /// The character as JSON, for drawing in the browser. Same geometry, one
    /// source — the page never works out where a part goes.
    pub fn json(self) -> String {
        let mut s = String::from("{\"code\":\"");
        s.push_str(&self.code());
        s.push_str("\",\"room\":[");
        s.push_str(&format!("{WALL:.4},{FLOOR:.4},{CEILING:.4}"));
        s.push_str("],\"height\":");
        s.push_str(&format!("{:.4}", self.height()));
        s.push_str(",\"vent\":[");
        s.push_str(&format!("{:.4},{:.4}", self.vent().re, self.vent().im));
        s.push_str("],\"puff\":[");
        for (f, frame) in self.puff_cloud(8).iter().enumerate() {
            if f > 0 {
                s.push(',');
            }
            s.push('[');
            for (i, &(dx, dy, r)) in frame.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&format!("[{dx:.4},{dy:.4},{r:.4}]"));
            }
            s.push(']');
        }
        s.push_str("],\"parts\":[");
        for (i, p) in self.parts().iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let (role, shape) = (p.role.name(), p.cut);
            s.push_str("{\"role\":\"");
            s.push_str(role);
            s.push_str("\",\"at\":[");
            s.push_str(&format!("{:.4},{:.4}", p.at.re, p.at.im));
            s.push_str("],\"paper\":\"#");
            s.push_str(&format!("{:06x}", p.paper));
            s.push_str("\",");
            match shape {
                Cut::Round { r } => s.push_str(&format!("\"cut\":\"round\",\"r\":{r:.4}")),
                Cut::Oval { across, up } => s.push_str(&format!(
                    "\"cut\":\"oval\",\"across\":{across:.4},\"up\":{up:.4}"
                )),
                Cut::Slab { across, up, round } => s.push_str(&format!(
                    "\"cut\":\"slab\",\"across\":{across:.4},\"up\":{up:.4},\"round\":{round:.4}"
                )),
            }
            s.push('}');
        }
        s.push_str("]}");
        s
    }

    /// Why this character is not a character, or `None` if it is one.
    ///
    /// Nothing a player can do should ever make this return `Some` — see
    /// `every_character_the_knobs_can_make_is_whole`. It exists so that a
    /// change to the geometry which breaks that gets caught here rather than
    /// on the page.
    pub fn broken(self) -> Option<String> {
        for p in self.parts() {
            let (ax, uy) = p.cut.reach();
            if !(ax.is_finite() && uy.is_finite() && p.at.re.is_finite() && p.at.im.is_finite()) {
                return Some(format!("{} is not a finite shape", p.role.name()));
            }
            if ax <= 0.0 || uy <= 0.0 {
                return Some(format!("{} was cut to nothing", p.role.name()));
            }
            if p.at.im - uy < FLOOR - 1e-9 {
                return Some(format!("{} goes through the floor", p.role.name()));
            }
            if p.at.im + uy > CEILING {
                return Some(format!("{} goes off the top", p.role.name()));
            }
            if p.at.re.abs() + ax > WALL {
                return Some(format!("{} goes off the side", p.role.name()));
            }
        }
        // An eye must sit on the head, with paper to spare all round.
        let d = self.eye_x() + self.eye_r();
        if d > self.head_r() - 0.04 {
            return Some(format!(
                "an eye reaches {d:.3} from the middle of a head only \
                 {:.3} across, so it hangs off the side",
                self.head_r()
            ));
        }
        // The head must touch the body.
        if self.head_y() - self.head_r() > self.body_y() + self.body_h() {
            return Some("the head floats above the body".into());
        }
        // The mouth must be on the face, below the eyes.
        let mouth = self.head_y() - self.head_r() * 0.42;
        let eye_bottom = self.head_y() + self.head_r() * 0.18 - self.eye_r() * 1.25;
        if mouth >= eye_bottom {
            return Some("the mouth is up among the eyes".into());
        }
        None
    }
}

/// Turn one cut into a curve.
pub fn cut_shape(cut: Cut, at: Cx) -> Shape {
    match cut {
        Cut::Round { r } => Shape::param(move |t| at + Cx::polar(r, t), 0.0, TAU, 64),
        Cut::Oval { across, up } => Shape::param(
            move |t| at + Cx::new(across * t.cos(), up * t.sin()),
            0.0,
            TAU,
            64,
        ),
        Cut::Slab { across, up, round } => {
            let r = round.min(across).min(up);
            Shape::param(
                move |t| {
                    // Walk the rounded rectangle as a squashed circle with
                    // flat sides: cheap, closed, and good enough for paper.
                    let (c, s) = (t.cos(), t.sin());
                    let x = (across - r) * c.signum() * c.abs().min(1.0).powf(0.35);
                    let y = (up - r) * s.signum() * s.abs().min(1.0).powf(0.35);
                    at + Cx::new(x + r * c, y + r * s)
                },
                0.0,
                TAU,
                96,
            )
        }
    }
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cloud_always_comes_out_behind() {
        for code in ["0000000000", "8666664577", "4321056123"] {
            for frame in Character::from_code(code).puff_cloud(8) {
                for (dx, _, _) in frame {
                    assert!(dx < 0.0, "{code}: a blob at dx {dx:.3} is in front of them");
                }
            }
        }
    }

    #[test]
    fn the_cloud_spreads_out_and_thins_away() {
        let frames = Character::starter().puff_cloud(10);
        let spread = |f: &Vec<(f64, f64, f64)>| f.iter().map(|b| b.0.abs()).fold(0.0, f64::max);
        let fattest = |f: &Vec<(f64, f64, f64)>| f.iter().map(|b| b.2).fold(0.0, f64::max);
        for pair in frames.windows(2) {
            assert!(spread(&pair[1]) > spread(&pair[0]), "it has to keep moving away");
        }
        assert!(
            fattest(frames.last().unwrap()) < fattest(&frames[frames.len() / 2]),
            "and it has to thin out at the end rather than hang about"
        );
    }

    /// The same sweep the character itself gets. A cloud with a negative
    /// radius draws nothing at all in SVG and says nothing about why.
    #[test]
    fn every_character_blows_a_cloud_that_can_be_drawn() {
        let mut seen = 0;
        for head in 0..=TOPS[0] {
            for body in 0..=TOPS[3] {
                for stand in 0..=TOPS[4] {
                    let mut k = Character::starter().knobs();
                    k[0] = head;
                    k[3] = body;
                    k[4] = stand;
                    for frame in Character::from_knobs(k).puff_cloud(8) {
                        for (dx, dy, r) in frame {
                            assert!(dx.is_finite() && dy.is_finite() && r.is_finite(), "a blob came out as not a number");
                            assert!(r >= 0.0, "a blob has radius {r:.4}");
                            seen += 1;
                        }
                    }
                }
            }
        }
        assert!(seen > 10_000, "only looked at {seen} blobs");
    }


    /// ★ The guarantee. Sweep every knob across its whole range against a
    /// starter body and prove no reachable character is broken. A child
    /// cannot build a wrong one, so they are never told they did.
    #[test]
    fn every_character_the_knobs_can_make_is_whole() {
        let mut checked = 0;
        // Full product over the shape knobs (the colour knobs cannot affect
        // geometry), which is 9*7*7*7*7*7*5 = 540,225 characters.
        for head in 0..=TOPS[0] {
            for eyes in 0..=TOPS[1] {
                for gap in 0..=TOPS[2] {
                    for body in 0..=TOPS[3] {
                        for stand in 0..=TOPS[4] {
                            for reach in 0..=TOPS[5] {
                                for hat in 0..=TOPS[6] {
                                    let c = Character {
                                        head,
                                        eyes,
                                        gap,
                                        body,
                                        stand,
                                        reach,
                                        hat,
                                        ..Character::starter()
                                    };
                                    if let Some(why) = c.broken() {
                                        panic!("{:?} is not a character: {why}", c.knobs());
                                    }
                                    checked += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(checked > 500_000, "only {checked} characters were swept");
    }

    /// A character survives the trip through a link.
    #[test]
    fn a_character_goes_through_a_link_unchanged() {
        for head in 0..=TOPS[0] {
            for skin in 0..=TOPS[7] {
                let c = Character {
                    head,
                    skin,
                    hat: 2,
                    shirt: 5,
                    ..Character::starter()
                };
                let back = Character::from_code(&c.code());
                assert_eq!(c, back, "code {} did not come back", c.code());
            }
        }
    }

    /// A code is short enough to live in a link somebody might type.
    #[test]
    fn a_code_is_ten_characters() {
        assert_eq!(Character::starter().code().len(), 10);
        let big = Character::from_knobs(TOPS);
        assert_eq!(big.code().len(), 10);
        assert_eq!(big.knobs(), TOPS, "the tops must survive their own code");
    }

    /// A mangled link opens a character instead of failing.
    #[test]
    fn a_mangled_link_still_opens_somebody() {
        for s in ["", "zzzzzzzzzz", "!!!", "4336330140000000", "43"] {
            let c = Character::from_code(s);
            assert!(c.broken().is_none(), "{s:?} gave a broken character");
        }
    }

    /// ★ One number moves both eyes, which is what makes a face a face.
    #[test]
    fn the_eyes_are_mirrored_and_one_knob_moves_both() {
        let c = Character::starter();
        let eyes: Vec<Cx> = c
            .parts()
            .iter()
            .filter(|p| p.role == Role::Eye)
            .map(|p| p.at)
            .collect();
        assert_eq!(eyes.len(), 2);
        assert!(
            (eyes[0].re + eyes[1].re).abs() < 1e-12,
            "the eyes are at {} and {}, which are not mirrored",
            eyes[0],
            eyes[1]
        );
        assert!((eyes[0].im - eyes[1].im).abs() < 1e-12, "and not level");
        let wider = Character { gap: 6, ..c };
        let narrow = Character { gap: 0, ..c };
        assert!(wider.eye_x() > narrow.eye_x() * 2.0);
    }

    /// The pieces are laid down back to front, so the face is never buried.
    #[test]
    fn the_face_is_laid_down_after_the_head() {
        let parts = Character::starter().parts();
        let head = parts.iter().position(|p| p.role == Role::Head).unwrap();
        for later in [Role::Eye, Role::Pupil, Role::Mouth] {
            let k = parts.iter().position(|p| p.role == later).unwrap();
            assert!(k > head, "{} is behind the head", later.name());
        }
        for earlier in [Role::Leg, Role::Arm] {
            let k = parts.iter().position(|p| p.role == earlier).unwrap();
            let body = parts.iter().position(|p| p.role == Role::Body).unwrap();
            assert!(k < body, "{} is in front of the body", earlier.name());
        }
    }

    /// A pupil is inside its own eye.
    #[test]
    fn a_pupil_stays_inside_its_eye() {
        for eyes in 0..=TOPS[1] {
            for gap in 0..=TOPS[2] {
                let c = Character {
                    eyes,
                    gap,
                    ..Character::starter()
                };
                let parts = c.parts();
                let es: Vec<&Part> = parts.iter().filter(|p| p.role == Role::Eye).collect();
                let ps: Vec<&Part> = parts.iter().filter(|p| p.role == Role::Pupil).collect();
                for (e, p) in es.iter().zip(ps.iter()) {
                    let (ax, uy) = e.cut.reach();
                    let (pr, _) = p.cut.reach();
                    let d = p.at - e.at;
                    assert!(
                        (d.re / (ax - pr)).powi(2) + (d.im / (uy - pr)).powi(2) <= 1.0,
                        "a pupil sits outside its eye at eyes={eyes} gap={gap}"
                    );
                }
            }
        }
    }

    /// A hat sits on the head, and bare-headed means no hat pieces at all.
    #[test]
    fn a_hat_is_optional_and_sits_on_top() {
        let bare = Character {
            hat: 0,
            ..Character::starter()
        };
        assert!(!bare.parts().iter().any(|p| p.role == Role::Hat));
        for hat in 1..=TOPS[6] {
            let c = Character {
                hat,
                ..Character::starter()
            };
            assert!(c.parts().iter().filter(|p| p.role == Role::Hat).count() == 2);
            assert!(c.height() > bare.height(), "hat {hat} did not add height");
        }
    }

    /// The vent is behind and below, which is the only place it can be.
    #[test]
    fn the_puff_comes_out_the_back() {
        let c = Character::starter();
        assert!(c.vent().re < 0.0, "the vent faces forward");
        assert!(
            c.vent().im < c.body_y(),
            "the vent is above the middle of the body"
        );
        assert!(c.vent().im > FLOOR, "the vent is underground");
    }

    /// The JSON carries every part, and no `NaN` ever reaches the page.
    #[test]
    fn the_json_holds_every_part_and_no_nonsense() {
        for head in 0..=TOPS[0] {
            let c = Character {
                head,
                hat: 1,
                ..Character::starter()
            };
            let j = c.json();
            assert_eq!(
                j.matches("\"role\"").count(),
                c.parts().len(),
                "the json dropped a part"
            );
            assert!(!j.contains("NaN") && !j.contains("inf"), "{j}");
            assert!(j.contains(&c.code()), "the json forgot its own code");
            // The page draws inside this box and must not keep its own copy
            // of it -- that is exactly the mirror that bit `Visual::ticks`.
            assert!(
                j.contains(&format!("\"room\":[{WALL:.4},{FLOOR:.4},{CEILING:.4}]")),
                "the json did not carry the room: {j}"
            );
        }
    }

    /// How far apart two colours look. Crude, but it only has to separate
    /// "obviously different" from "the same thing twice".
    fn apart(a: u32, b: u32) -> f64 {
        let ch = |c: u32, k: u32| ((c >> k) & 255) as f64;
        // Green counts most and blue least, which is roughly how an eye
        // weighs them.
        let (dr, dg, db) = (
            ch(a, 16) - ch(b, 16),
            ch(a, 8) - ch(b, 8),
            ch(a, 0) - ch(b, 0),
        );
        (2.0 * dr * dr + 4.0 * dg * dg + db * db).sqrt()
    }

    /// ★ A shirt the colour of the paper behind it is not a shirt.
    ///
    /// The doc comment on [`PAPERS`] has always claimed they sit apart from
    /// the background; until a screenshot showed white trousers on a white
    /// stage, nothing checked it and the claim was simply false.
    #[test]
    fn no_paper_vanishes_against_the_background() {
        for (i, p) in PAPERS.iter().enumerate() {
            let d = apart(*p, STAGE);
            assert!(
                d > 90.0,
                "paper {i} (#{p:06x}) is only {d:.0} from the stage it is laid on"
            );
        }
        for (i, p) in SKINS.iter().enumerate() {
            let d = apart(*p, STAGE);
            assert!(d > 60.0, "skin {i} (#{p:06x}) is only {d:.0} from the stage");
        }
    }

    /// An eye must show against every skin it can be set in.
    #[test]
    fn an_eye_shows_against_every_skin() {
        for (i, s) in SKINS.iter().enumerate() {
            let d = apart(EYE_WHITE, *s);
            assert!(d > 60.0, "an eye is only {d:.0} from skin {i} (#{s:06x})");
        }
    }

    /// Every paper is distinct, or two slots could collide and vanish.
    #[test]
    fn no_two_papers_are_the_same() {
        for i in 0..PAPERS.len() {
            for j in (i + 1)..PAPERS.len() {
                assert_ne!(PAPERS[i], PAPERS[j], "papers {i} and {j} match");
            }
        }
        for i in 0..SKINS.len() {
            for j in (i + 1)..SKINS.len() {
                assert_ne!(SKINS[i], SKINS[j], "skins {i} and {j} match");
            }
        }
    }
}
